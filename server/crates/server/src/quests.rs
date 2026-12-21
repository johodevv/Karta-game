//! Kundalik vazifalar: har kuni Toshkent vaqti bilan 00:00 da yangilanadi.
//!
//! O'yin tugaganda hisoblar oshadi (bot bilan o'yin ham sanaladi, mukofot kuniga
//! bir marta bo'lgani uchun cheklangan). Shart bajarilgach o'yinchi mukofotni
//! o'zi oladi: `quest` yozuvi, kalit `quest:<o'yinchi>:<kun>:<vazifa>`.
//! Miqdorlar sinov uchun, egasi bilan kelishiladi.

use std::collections::HashMap;

use serde::Serialize;

use crate::bank::{day_of, pg_credit, Bank, BankError, Store, DAY, DAY_SHIFT};

/// Nima sanaladi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Metric {
    Games,
    Wins,
    BuraWins,
    DurakWins,
    Online,
    /// Boshqa vazifalardan nechtasi bajarilgan.
    All,
}

pub struct QuestDef {
    pub id: &'static str,
    metric: Metric,
    pub goal: i32,
    pub reward: i64,
}

pub static QUESTS: [QuestDef; 6] = [
    QuestDef { id: "play3", metric: Metric::Games, goal: 3, reward: 300 },
    QuestDef { id: "win3", metric: Metric::Wins, goal: 3, reward: 1_000 },
    QuestDef { id: "bura1", metric: Metric::BuraWins, goal: 1, reward: 300 },
    QuestDef { id: "durak1", metric: Metric::DurakWins, goal: 1, reward: 300 },
    QuestDef { id: "online1", metric: Metric::Online, goal: 1, reward: 500 },
    QuestDef { id: "all", metric: Metric::All, goal: 5, reward: 1_000 },
];

/// Bir kunlik hisoblar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    games: i32,
    wins: i32,
    bura_wins: i32,
    durak_wins: i32,
    online: i32,
}

impl Counts {
    fn get(&self, m: Metric) -> i32 {
        match m {
            Metric::Games => self.games,
            Metric::Wins => self.wins,
            Metric::BuraWins => self.bura_wins,
            Metric::DurakWins => self.durak_wins,
            Metric::Online => self.online,
            Metric::All => {
                QUESTS.iter().filter(|q| q.metric != Metric::All && self.get(q.metric) >= q.goal).count() as i32
            }
        }
    }

    fn reached(&self, q: &QuestDef) -> bool {
        self.get(q.metric) >= q.goal
    }
}

/// Tugagan o'yin: kim uchun qanday hisob qo'shiladi.
#[derive(Clone, Copy, Debug)]
pub struct GameDone {
    pub bura: bool,
    pub won: bool,
    /// Stolda kamida ikki odam bo'lgan.
    pub online: bool,
}

impl GameDone {
    fn delta(&self) -> Counts {
        let w = i32::from(self.won);
        Counts {
            games: 1,
            wins: w,
            bura_wins: if self.bura { w } else { 0 },
            durak_wins: if self.bura { 0 } else { w },
            online: i32::from(self.online),
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Quest {
    pub id: &'static str,
    pub goal: i32,
    pub progress: i32,
    pub reward: i64,
    /// Mukofot olingan.
    pub claimed: bool,
}

#[derive(Default)]
pub(crate) struct MemQuests {
    pub(crate) days: HashMap<(i64, i64), Counts>,
}

fn quest_key(player: i64, day: i64, id: &str) -> String {
    format!("quest:{player}:{day}:{id}")
}

/// Keyingi yangilanishgacha soniyalar.
pub fn reset_in(now: u64) -> u64 {
    DAY - (now + DAY_SHIFT) % DAY
}

impl Bank {
    async fn quest_counts(&self, player: i64, day: i64) -> Result<Counts, BankError> {
        match &self.store {
            Store::Memory(m) => {
                Ok(m.lock().expect("qulf").quests.days.get(&(player, day)).copied().unwrap_or_default())
            }
            Store::Pg(pool) => {
                let row: Option<(i32, i32, i32, i32, i32)> = sqlx::query_as(
                    "select games, wins, bura_wins, durak_wins, online from quest_days where player_id = $1 and day = $2",
                )
                .bind(player)
                .bind(day as i32)
                .fetch_optional(pool)
                .await?;
                Ok(row.map_or_else(Counts::default, |r| Counts {
                    games: r.0,
                    wins: r.1,
                    bura_wins: r.2,
                    durak_wins: r.3,
                    online: r.4,
                }))
            }
        }
    }

    /// O'yin natijasini bugungi hisobga qo'shish. Qaytadi: shu o'yin bilan
    /// bajarilgan vazifalar.
    pub async fn quest_game(&self, player: i64, g: GameDone, now: u64) -> Result<Vec<&'static str>, BankError> {
        let day = day_of(now);
        let d = g.delta();
        let after = match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let c = m.quests.days.entry((player, day)).or_default();
                c.games += d.games;
                c.wins += d.wins;
                c.bura_wins += d.bura_wins;
                c.durak_wins += d.durak_wins;
                c.online += d.online;
                *c
            }
            Store::Pg(pool) => {
                let r: (i32, i32, i32, i32, i32) = sqlx::query_as(
                    "insert into quest_days as q (player_id, day, games, wins, bura_wins, durak_wins, online)
                     values ($1, $2, $3, $4, $5, $6, $7)
                     on conflict (player_id, day) do update set
                       games = q.games + excluded.games, wins = q.wins + excluded.wins,
                       bura_wins = q.bura_wins + excluded.bura_wins,
                       durak_wins = q.durak_wins + excluded.durak_wins, online = q.online + excluded.online
                     returning games, wins, bura_wins, durak_wins, online",
                )
                .bind(player)
                .bind(day as i32)
                .bind(d.games)
                .bind(d.wins)
                .bind(d.bura_wins)
                .bind(d.durak_wins)
                .bind(d.online)
                .fetch_one(pool)
                .await?;
                Counts { games: r.0, wins: r.1, bura_wins: r.2, durak_wins: r.3, online: r.4 }
            }
        };
        let before = Counts {
            games: after.games - d.games,
            wins: after.wins - d.wins,
            bura_wins: after.bura_wins - d.bura_wins,
            durak_wins: after.durak_wins - d.durak_wins,
            online: after.online - d.online,
        };
        Ok(QUESTS.iter().filter(|q| after.reached(q) && !before.reached(q)).map(|q| q.id).collect())
    }

    /// Bugungi vazifalar va keyingi yangilanishgacha soniyalar.
    pub async fn quests(&self, player: i64, now: u64) -> Result<(Vec<Quest>, u64), BankError> {
        let day = day_of(now);
        let c = self.quest_counts(player, day).await?;
        let keys: Vec<String> = QUESTS.iter().map(|q| quest_key(player, day, q.id)).collect();
        let claimed: Vec<bool> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                keys.iter().map(|k| m.keys.contains(k)).collect()
            }
            Store::Pg(pool) => {
                let found: Vec<String> = sqlx::query_scalar("select key from ledger where key = any($1)")
                    .bind(&keys)
                    .fetch_all(pool)
                    .await?;
                keys.iter().map(|k| found.contains(k)).collect()
            }
        };
        let list = QUESTS
            .iter()
            .zip(claimed)
            .map(|(q, claimed)| Quest {
                id: q.id,
                goal: q.goal,
                progress: c.get(q.metric).min(q.goal),
                reward: q.reward,
                claimed,
            })
            .collect();
        Ok((list, reset_in(now)))
    }

    /// Bajarilgan, lekin olinmagan vazifalar soni.
    pub async fn quests_ready(&self, player: i64, now: u64) -> Result<usize, BankError> {
        let (list, _) = self.quests(player, now).await?;
        Ok(list.iter().filter(|q| !q.claimed && q.progress >= q.goal).count())
    }

    /// Mukofotni olish. Qaytadi: (mukofot, yangi balans) yoki `None`
    /// (shart bajarilmagan yoki bugun olingan).
    pub async fn claim_quest(&self, player: i64, id: &str, now: u64) -> Result<Option<(i64, i64)>, BankError> {
        let q = QUESTS.iter().find(|q| q.id == id).ok_or(BankError::NotFound)?;
        let day = day_of(now);
        if !self.quest_counts(player, day).await?.reached(q) {
            return Ok(None);
        }
        let key = quest_key(player, day, q.id);
        let balance = match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").credit(&key, "quest", Some(player), q.reward, None)?,
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let b = pg_credit(&mut tx, &key, "quest", Some(player), q.reward, None).await?;
                tx.commit().await?;
                b
            }
        };
        Ok(balance.map(|b| (q.reward, b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_counts_other_quests() {
        let c = Counts { games: 3, wins: 3, bura_wins: 2, durak_wins: 1, online: 0 };
        assert_eq!(c.get(Metric::All), 4);
        let c = Counts { online: 1, ..c };
        assert!(c.reached(&QUESTS[5]));
    }

    #[test]
    fn reset_follows_tashkent_midnight() {
        // 19:00 UTC = 00:00 Toshkent.
        let midnight = 20_000 * DAY + 19 * 3_600;
        assert_eq!(reset_in(midnight), DAY);
        assert_eq!(reset_in(midnight - 60), 60);
        assert_eq!(day_of(midnight), day_of(midnight - 60) + 1);
    }
}
