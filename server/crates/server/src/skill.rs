//! AI kuchi har odamga moslanadi: yangi o'yinchi bilan sodda, yutgan sari kuchliroq o'ynaydi. Kuch 0-100,
//! Bura va Durak uchun alohida saqlanadi. AI hech qachon raqib kartasini ko'rmaydi, faqat ko'proq yoki
//! kamroq o'ylaydi.

use serde::{Deserialize, Serialize};

use crate::bank::{Bank, BankError, Store};
use crate::progress::level_of;
use crate::protocol::GameKind;

/// Birinchi marta kirgan odam bilan boshlanadigan kuch.
pub const NEW: i32 = 10;
/// Tajribali odam bilan birinchi uchrashuvda bundan kuchli boshlanmaydi.
const FIRST_MAX: i32 = 70;
pub const MAX: i32 = 100;
/// «Juda oson»da yangi odam bilan: ko'p adashadi.
const LOWEST: i32 = -20;

/// AI bilan hali o'ynamagan odam: odamlar bilan o'yinlaridagi darajasi va reytingidan.
fn first(xp: i64, rating: Option<i32>) -> i32 {
    let level = level_of(xp).min(20) as i32;
    (NEW + 5 * (level - 1) + (rating.unwrap_or(1_000) - 1_000).max(0) / 5).min(FIRST_MAX)
}

/// Ega admin panelda tanlagan umumiy kuch: odamga moslangan kuchni yuqoriga yoki pastga suradi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Power {
    Easiest = 1,
    Easy,
    /// Faqat odamga moslanadi.
    #[default]
    Normal,
    Strong,
    /// Kim bilan bo'lsa ham bor kuchi bilan.
    Max,
}

impl Power {
    pub const ALL: [Power; 5] = [Power::Easiest, Power::Easy, Power::Normal, Power::Strong, Power::Max];

    pub fn from_code(n: i64) -> Power {
        Power::ALL.into_iter().find(|p| i64::from(p.code()) == n).unwrap_or_default()
    }

    pub fn code(self) -> u8 {
        self as u8
    }

    /// Amaldagi kuch. Katta tikishdagi eng past kuch ham shuncha suriladi.
    pub fn play(self, skill: i32, stake: u32) -> i32 {
        let shift = match self {
            Power::Easiest => -30,
            Power::Easy => -15,
            Power::Normal => 0,
            Power::Strong => 25,
            Power::Max => return MAX,
        };
        (skill.clamp(0, MAX).max(floor(stake)) + shift).clamp(LOWEST, MAX)
    }

    /// Odam yutsa AI qancha kuchayadi, yutqazsa qancha pasayadi. Odam yutadigan ulush shu ikkisidan chiqadi:
    /// 3/4, 3/5, 1/3, 1/5. `Max`da o'rganilmaydi, keyin qaytarilsa odamning o'z kuchi joyida turadi.
    fn steps(self) -> (i32, i32) {
        match self {
            Power::Easiest => (4, 12),
            Power::Easy => (6, 9),
            Power::Normal => (10, 5),
            Power::Strong => (12, 3),
            Power::Max => (0, 0),
        }
    }
}

/// O'yindan keyingi kuch. `players`: stoldagilar soni; ko'pchilik stolda yutqazish tabiiyroq, shuning uchun
/// kamroq pasaytiradi. Odatda o'yinchi ikki kishilik o'yinlarning uchdan birini yutadigan joyda to'xtaydi.
pub fn after(power: Power, skill: i32, won: bool, players: usize) -> i32 {
    let (up, down) = power.steps();
    let step = if won { up } else { -down / (players.max(2) as i32 - 1) };
    (skill + step).clamp(0, MAX)
}

/// Katta tikishda AI shundan sodda o'ynamaydi: egasining tangasi tavakkal qilinmaydi.
pub fn floor(stake: u32) -> i32 {
    match stake {
        1_000_000.. => MAX,
        100_000.. => 70,
        10_000.. => 40,
        _ => 0,
    }
}

fn key(game: GameKind) -> &'static str {
    match game {
        GameKind::Bura => "bura",
        GameKind::Durak => "durak",
    }
}

impl Bank {
    /// Har bir odam uchun AI kuchi. Bazada yo'q odam yangi hisoblanadi.
    pub async fn ai_skill(&self, ids: &[i64], game: GameKind) -> Result<Vec<(i64, i32)>, BankError> {
        let game = key(game);
        let found: Vec<(i64, i32)> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                ids.iter().filter_map(|&id| Some((id, *m.ai_skill.get(&(id, game))?))).collect()
            }
            Store::Pg(pool) => {
                let rows: Vec<(i64, Option<i32>, i64, Option<i32>)> = sqlx::query_as(
                    "select p.id, s.skill, p.xp,
                            (select max(r.rating) from ratings r where r.player_id = p.id and r.game = $2)
                     from players p left join ai_skill s on s.player_id = p.id and s.game = $2
                     where p.id = any($1)",
                )
                .bind(ids)
                .bind(game)
                .fetch_all(pool)
                .await?;
                rows.into_iter().map(|(id, s, xp, rating)| (id, s.unwrap_or_else(|| first(xp, rating)))).collect()
            }
        };
        let of = |id: i64| found.iter().find(|f| f.0 == id).map_or(NEW, |f| f.1);
        Ok(ids.iter().map(|&id| (id, of(id))).collect())
    }

    /// AI bilan o'yin tugadi: oxirigacha o'ynagan har odamning kuchi yangilanadi.
    pub async fn ai_met(
        &self,
        power: Power,
        game: GameKind,
        players: usize,
        met: &[(i64, bool)],
    ) -> Result<(), BankError> {
        if power == Power::Max {
            return Ok(());
        }
        let ids: Vec<i64> = met.iter().map(|m| m.0).collect();
        for ((id, skill), &(_, won)) in self.ai_skill(&ids, game).await?.into_iter().zip(met) {
            let skill = after(power, skill, won, players);
            match &self.store {
                Store::Memory(m) => {
                    m.lock().expect("qulf").ai_skill.insert((id, key(game)), skill);
                }
                Store::Pg(pool) => {
                    sqlx::query(
                        "insert into ai_skill (player_id, game, skill, games) values ($1, $2, $3, 1)
                         on conflict (player_id, game) do update
                         set skill = excluded.skill, games = ai_skill.games + 1, updated_at = now()",
                    )
                    .bind(id)
                    .bind(key(game))
                    .bind(skill)
                    .execute(pool)
                    .await?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_follows_the_player() {
        assert_eq!((first(0, None), first(0, Some(900))), (NEW, NEW));
        assert!(first(1_000, Some(1_100)) > first(300, None) && first(1_000_000, Some(3_000)) == FIRST_MAX);
        let after = |s, won, players| after(Power::Normal, s, won, players);
        assert_eq!((after(10, true, 2), after(10, false, 2), after(10, false, 4)), (20, 5, 9));
        assert_eq!((after(98, true, 2), after(2, false, 2)), (100, 0));
        // Ketma-ket o'ynagan odam: teng yutib-yutqazsa ham AI asta-sekin kuchayadi.
        let s = (0..20).fold(NEW, |s, i| after(s, i % 2 == 0, 2));
        assert!((55..=65).contains(&s), "{s}");
        assert_eq!([500, 10_000, 100_000, 5_000_000].map(floor), [0, 40, 70, 100]);
    }

    #[test]
    fn owner_makes_it_weaker_or_stronger() {
        for (skill, stake, plays) in [
            (NEW, 500, [-20, -5, 10, 35, 100]),
            (60, 500, [30, 45, 60, 85, 100]),
            (NEW, 1_000_000, [70, 85, 100, 100, 100]),
        ] {
            assert_eq!(Power::ALL.map(|p| p.play(skill, stake)), plays, "{skill} {stake}");
        }
        for p in Power::ALL {
            assert_eq!(Power::from_code(p.code().into()), p);
        }
        assert_eq!((Power::from_code(0), Power::from_code(9)), (Power::Normal, Power::Normal));
        // Har darajada odam yutadigan ulush: kuchi 100 dan oshmaydigan, 0 dan tushmaydigan joyda turib qoladi.
        for (p, wins, of) in [(Power::Easiest, 3, 4), (Power::Easy, 3, 5), (Power::Normal, 1, 3), (Power::Strong, 1, 5)]
        {
            let s = (0..of).fold(50, |s, i| after(p, s, i < wins, 2));
            assert_eq!(s, 50, "{p:?}");
        }
        assert_eq!((after(Power::Max, 50, true, 2), after(Power::Max, 50, false, 2)), (50, 50));
    }
}
