//! AI kuchi har odamga moslanadi: yangi o'yinchi bilan sodda, yutgan sari kuchliroq o'ynaydi. Kuch 0-100,
//! Bura va Durak uchun alohida saqlanadi. AI hech qachon raqib kartasini ko'rmaydi, faqat ko'proq yoki
//! kamroq o'ylaydi.

use crate::bank::{Bank, BankError, Store};
use crate::progress::level_of;
use crate::protocol::GameKind;

/// Birinchi marta kirgan odam bilan boshlanadigan kuch.
pub const NEW: i32 = 10;
/// Tajribali odam bilan birinchi uchrashuvda bundan kuchli boshlanmaydi.
const FIRST_MAX: i32 = 70;
pub const MAX: i32 = 100;

/// AI bilan hali o'ynamagan odam: odamlar bilan o'yinlaridagi darajasi va reytingidan.
fn first(xp: i64, rating: Option<i32>) -> i32 {
    let level = level_of(xp).min(20) as i32;
    (NEW + 5 * (level - 1) + (rating.unwrap_or(1_000) - 1_000).max(0) / 5).min(FIRST_MAX)
}

/// O'yindan keyingi kuch. `players`: stoldagilar soni; ko'pchilik stolda yutqazish tabiiyroq, shuning uchun
/// kamroq pasaytiradi. O'yinchi ikki kishilik o'yinlarning taxminan uchdan birini yutadigan joyda to'xtaydi.
pub fn after(skill: i32, won: bool, players: usize) -> i32 {
    let step = if won { 10 } else { -5 / (players.max(2) as i32 - 1) };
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
    pub async fn ai_met(&self, game: GameKind, players: usize, met: &[(i64, bool)]) -> Result<(), BankError> {
        let ids: Vec<i64> = met.iter().map(|m| m.0).collect();
        for ((id, skill), &(_, won)) in self.ai_skill(&ids, game).await?.into_iter().zip(met) {
            let skill = after(skill, won, players);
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
        assert_eq!((after(10, true, 2), after(10, false, 2), after(10, false, 4)), (20, 5, 9));
        assert_eq!((after(98, true, 2), after(2, false, 2)), (100, 0));
        // Ketma-ket o'ynagan odam: teng yutib-yutqazsa ham AI asta-sekin kuchayadi.
        let s = (0..20).fold(NEW, |s, i| after(s, i % 2 == 0, 2));
        assert!((55..=65).contains(&s), "{s}");
        assert_eq!([500, 10_000, 100_000, 5_000_000].map(floor), [0, 40, 70, 100]);
    }
}
