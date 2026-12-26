//! Ligalar va mavsumlar (TZ 18-bo'lim).
//!
//! - Har o'yin turi (Bura, Durak) uchun alohida Elo reyting, boshlanishi 1000.
//! - Faqat odamlar o'rtasidagi tikishli o'yin hisoblanadi. G'oliblar
//!   yutqazganlarning har biriga qarshi bir juftlik sifatida hisoblanadi.
//! - Bir juftlik bir kunda `PAIR_DAILY_LIMIT` tadan ortiq o'yinda reyting
//!   olmaydi: bir odamning ikki hisobi bilan «o'ynab» ko'tarishga qarshi.
//! - Mavsum 4 hafta. Yangi mavsumda reyting 1000 ga yarim yo'l qaytadi.
//!   Mavsum yopilganda kamida `MIN_GAMES` o'yin o'ynaganlar ligasiga qarab
//!   tanga oladi, birinchi uchtalik qo'shimcha oladi.

use std::collections::HashMap;

use serde::Serialize;

use crate::bank::{pg_credit, Bank, BankError, Store};

pub const START_RATING: i32 = 1000;
pub const K_FACTOR: f64 = 32.0;
pub const PAIR_DAILY_LIMIT: i32 = 5;
/// Mavsum mukofoti uchun eng kam o'yin.
pub const MIN_GAMES: i32 = 5;
/// Birinchi mavsum boshlanishi: 2026-12-21 (dushanba) 00:00 UTC.
pub const SEASON_EPOCH: u64 = 1_797_811_200;
pub const SEASON_SECS: u64 = 28 * 86_400;
pub const GAMES: [&str; 2] = ["bura", "durak"];
/// Mavsum oxirida 1-, 2-, 3-o'rin qo'shimcha mukofoti.
pub const TOP_BONUS: [i64; 3] = [10_000, 5_000, 2_500];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum League {
    Bronze,
    Silver,
    Gold,
    Platinum,
    Diamond,
    Master,
}

impl League {
    pub fn of(rating: i32) -> League {
        match rating {
            ..1100 => League::Bronze,
            1100..1200 => League::Silver,
            1200..1300 => League::Gold,
            1300..1400 => League::Platinum,
            1400..1550 => League::Diamond,
            _ => League::Master,
        }
    }

    /// Mavsum oxiridagi mukofot.
    pub fn reward(self) -> i64 {
        match self {
            League::Bronze => 0,
            League::Silver => 1_000,
            League::Gold => 2_500,
            League::Platinum => 5_000,
            League::Diamond => 10_000,
            League::Master => 20_000,
        }
    }
}

/// Ligalar jadvali: nomi, pastki chegarasi, mukofoti (mijoz ko'rsatadi).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LeagueInfo {
    pub league: League,
    pub from: i32,
    pub reward: i64,
}

pub fn leagues() -> Vec<LeagueInfo> {
    [
        (League::Bronze, 0),
        (League::Silver, 1100),
        (League::Gold, 1200),
        (League::Platinum, 1300),
        (League::Diamond, 1400),
        (League::Master, 1550),
    ]
    .into_iter()
    .map(|(league, from)| LeagueInfo { league, from, reward: league.reward() })
    .collect()
}

/// Joriy mavsum raqami (1 dan) va tugashiga qolgan soniya.
pub fn season_at(now: u64) -> (i32, u64) {
    let since = now.saturating_sub(SEASON_EPOCH);
    let n = since / SEASON_SECS;
    ((n + 1) as i32, SEASON_SECS - since % SEASON_SECS)
}

/// Yangi mavsumdagi boshlang'ich reyting: o'tgan mavsumdan yarim yo'l 1000 ga.
pub fn carry_over(prev: Option<i32>) -> i32 {
    prev.map_or(START_RATING, |r| START_RATING + (r - START_RATING) / 2)
}

fn expected(a: i32, b: i32) -> f64 {
    1.0 / (1.0 + 10f64.powf(f64::from(b - a) / 400.0))
}

/// Reyting o'zgarishlari. `pairs` — hisobga olinadigan (g'olib, yutqazgan)
/// juftliklar. Har o'yinchi uchun o'zgarish uning juftliklari bo'yicha
/// o'rtacha olinadi, shunda ko'p kishilik o'yin bitta o'yindan og'ir bo'lmaydi.
pub fn elo(ratings: &HashMap<i64, i32>, pairs: &[(i64, i64)]) -> HashMap<i64, i32> {
    let mut sum: HashMap<i64, f64> = HashMap::new();
    let mut count: HashMap<i64, u32> = HashMap::new();
    for &(w, l) in pairs {
        let (rw, rl) = (ratings[&w], ratings[&l]);
        let gain = K_FACTOR * (1.0 - expected(rw, rl));
        *sum.entry(w).or_default() += gain;
        *sum.entry(l).or_default() -= gain;
        *count.entry(w).or_default() += 1;
        *count.entry(l).or_default() += 1;
    }
    sum.into_iter().map(|(p, s)| (p, (s / f64::from(count[&p])).round() as i32)).collect()
}

/// Barcha (g'olib, yutqazgan) juftliklar.
pub fn all_pairs(winners: &[i64], losers: &[i64]) -> Vec<(i64, i64)> {
    winners.iter().flat_map(|&w| losers.iter().map(move |&l| (w, l))).collect()
}

/// Juftlik kaliti: kichik raqam birinchi.
fn pair_key(a: i64, b: i64) -> (i64, i64) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// O'yindan keyingi reyting o'zgarishi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RatingChange {
    pub player: i64,
    pub game: String,
    pub old: i32,
    pub new: i32,
    pub league: League,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BoardRow {
    pub rank: i64,
    pub id: i64,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Oltin a'zo.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gold: bool,
    pub rating: i32,
    pub games: i32,
    pub wins: i32,
    pub league: League,
}

/// Mavsum mukofoti: o'yinchi, o'yin turi, miqdor.
pub type SeasonReward = (i64, String, i64);

/// Mavsum yakunida kim qancha oladi. `rows`: (o'yinchi, reyting, o'yinlar),
/// reyting bo'yicha kamayish tartibida.
pub fn season_rewards(rows: &[(i64, i32, i32)]) -> Vec<(i64, i64)> {
    let eligible: Vec<&(i64, i32, i32)> = rows.iter().filter(|r| r.2 >= MIN_GAMES).collect();
    eligible
        .iter()
        .enumerate()
        .map(|(i, r)| (r.0, League::of(r.1).reward() + TOP_BONUS.get(i).copied().unwrap_or(0)))
        .filter(|r| r.1 > 0)
        .collect()
}

/// (o'yinchi, o'yin turi, mavsum).
type RatingKey = (i64, String, i32);

/// Xotiradagi daftar uchun liga ma'lumotlari.
#[derive(Default)]
pub(crate) struct MemLeague {
    /// (o'yinchi, o'yin, mavsum) → (reyting, eng yuqori, o'yinlar, g'alabalar)
    pub(crate) ratings: HashMap<RatingKey, (i32, i32, i32, i32)>,
    pairs: HashMap<(i32, String, i64, i64), i32>,
    closed: Vec<i32>,
}

/// Fon vazifasi: tugagan mavsumlarni yopadi. Bazaga faqat server ishga tushganda va mavsum almashganda
/// murojaat qilinadi: har 10 daqiqada so'ralsa Neon hech qachon uxlamaydi va bepul limiti oy oxirigacha yetmaydi.
pub async fn season_worker(bank: Bank) {
    let mut every = tokio::time::interval(std::time::Duration::from_secs(600));
    let mut closed_before = 0;
    loop {
        every.tick().await;
        let now = crate::bank::unix_now() as u64;
        let (season, _) = season_at(now);
        if season == closed_before {
            continue;
        }
        match bank.close_seasons(now).await {
            Ok(r) => {
                closed_before = season;
                if !r.is_empty() {
                    tracing::info!(rewards = r.len(), "mavsum mukofotlari berildi");
                }
            }
            Err(e) => tracing::warn!(error = ?e, "mavsumni yopib bo'lmadi"),
        }
    }
}

impl Bank {
    /// Tikishli o'yin natijasini reytingga yozish. Durang yoki bitta
    /// tomon bo'lmasa hech narsa qilinmaydi.
    pub async fn rate_game(
        &self,
        game: &str,
        winners: &[i64],
        losers: &[i64],
        now: u64,
    ) -> Result<Vec<RatingChange>, BankError> {
        if winners.is_empty() || losers.is_empty() || !GAMES.contains(&game) {
            return Ok(Vec::new());
        }
        let (season, _) = season_at(now);
        let day = (now / 86_400) as i32;
        let mut players: Vec<i64> = winners.iter().chain(losers).copied().collect();
        players.sort_unstable();
        players.dedup();
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let lg = &mut m.league;
                let mut ratings = HashMap::new();
                for &p in &players {
                    let prev = lg.ratings.get(&(p, game.to_string(), season - 1)).map(|r| r.0);
                    let row = lg.ratings.entry((p, game.to_string(), season)).or_insert_with(|| {
                        let r = carry_over(prev);
                        (r, r, 0, 0)
                    });
                    ratings.insert(p, row.0);
                }
                let mut counted = Vec::new();
                for (w, l) in all_pairs(winners, losers) {
                    let (a, b) = pair_key(w, l);
                    let n = lg.pairs.entry((day, game.to_string(), a, b)).or_default();
                    *n += 1;
                    if *n <= PAIR_DAILY_LIMIT {
                        counted.push((w, l));
                    }
                }
                let deltas = elo(&ratings, &counted);
                let mut out = Vec::new();
                for (&p, &d) in &deltas {
                    let row = lg.ratings.get_mut(&(p, game.to_string(), season)).expect("bor");
                    let old = row.0;
                    row.0 += d;
                    row.1 = row.1.max(row.0);
                    row.2 += 1;
                    row.3 += i32::from(winners.contains(&p));
                    out.push(RatingChange { player: p, game: game.into(), old, new: row.0, league: League::of(row.0) });
                }
                out.sort_by_key(|c| c.player);
                Ok(out)
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let mut ratings = HashMap::new();
                for &p in &players {
                    let prev: Option<i32> = sqlx::query_scalar(
                        "select rating from ratings where player_id = $1 and game = $2 and season = $3",
                    )
                    .bind(p)
                    .bind(game)
                    .bind(season - 1)
                    .fetch_optional(&mut *tx)
                    .await?;
                    let start = carry_over(prev);
                    let r: i32 = sqlx::query_scalar(
                        "insert into ratings (player_id, game, season, rating, peak) values ($1, $2, $3, $4, $4)
                         on conflict (player_id, game, season) do update set updated_at = now()
                         returning rating",
                    )
                    .bind(p)
                    .bind(game)
                    .bind(season)
                    .bind(start)
                    .fetch_one(&mut *tx)
                    .await?;
                    ratings.insert(p, r);
                }
                let mut counted = Vec::new();
                for (w, l) in all_pairs(winners, losers) {
                    let (a, b) = pair_key(w, l);
                    let n: i32 = sqlx::query_scalar(
                        "insert into rating_pairs (day, game, a, b, n) values ($1, $2, $3, $4, 1)
                         on conflict (day, game, a, b) do update set n = rating_pairs.n + 1
                         returning n",
                    )
                    .bind(day)
                    .bind(game)
                    .bind(a)
                    .bind(b)
                    .fetch_one(&mut *tx)
                    .await?;
                    if n <= PAIR_DAILY_LIMIT {
                        counted.push((w, l));
                    }
                }
                let deltas = elo(&ratings, &counted);
                let mut out = Vec::new();
                let mut ids: Vec<&i64> = deltas.keys().collect();
                ids.sort_unstable();
                for &p in ids {
                    let d = deltas[&p];
                    let new: i32 = sqlx::query_scalar(
                        "update ratings set rating = rating + $4, peak = greatest(peak, rating + $4),
                            games = games + 1, wins = wins + $5, updated_at = now()
                         where player_id = $1 and game = $2 and season = $3 returning rating",
                    )
                    .bind(p)
                    .bind(game)
                    .bind(season)
                    .bind(d)
                    .bind(i32::from(winners.contains(&p)))
                    .fetch_one(&mut *tx)
                    .await?;
                    out.push(RatingChange { player: p, game: game.into(), old: new - d, new, league: League::of(new) });
                }
                tx.commit().await?;
                Ok(out)
            }
        }
    }

    /// Mavsum reyting jadvali (kamida bitta o'yin o'ynaganlar).
    pub async fn leaderboard(&self, game: &str, season: i32, limit: i64) -> Result<Vec<BoardRow>, BankError> {
        type Row = (i64, String, Option<String>, bool, i32, i32, i32);
        let rows: Vec<Row> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut v: Vec<Row> = m
                    .league
                    .ratings
                    .iter()
                    .filter(|((_, g, s), r)| g == game && *s == season && r.2 > 0)
                    .map(|((p, _, _), r)| {
                        let now = crate::bank::unix_now();
                        let (name, photo, gold) = m
                            .players
                            .get(p)
                            .map_or_else(Default::default, |x| (x.name.clone(), x.photo.clone(), x.gold_until > now));
                        (*p, name, photo, gold, r.0, r.2, r.3)
                    })
                    .collect();
                v.sort_by_key(|r| (-r.4, r.0));
                v.truncate(limit as usize);
                v
            }
            Store::Pg(pool) => {
                sqlx::query_as(
                    "select r.player_id, p.name, p.photo, coalesce(p.gold_until > now(), false), r.rating, r.games, r.wins from ratings r
                     join players p on p.id = r.player_id
                     where r.game = $1 and r.season = $2 and r.games > 0
                     order by r.rating desc, r.player_id limit $3",
                )
                .bind(game)
                .bind(season)
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
        };
        Ok(rows
            .into_iter()
            .enumerate()
            .map(|(i, (id, name, photo, gold, rating, games, wins))| BoardRow {
                rank: i as i64 + 1,
                id,
                name,
                photo,
                gold,
                rating,
                games,
                wins,
                league: League::of(rating),
            })
            .collect())
    }

    /// O'yinchining mavsumdagi o'rni. Hali o'ynamagan bo'lsa o'tgan
    /// mavsumdan qolgan boshlang'ich reyting, o'rin `None`.
    pub async fn my_rating(&self, player: i64, game: &str, season: i32) -> Result<BoardRow, BankError> {
        let (row, prev): (Option<(i32, i32, i32)>, Option<i32>) = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let get = |s| m.league.ratings.get(&(player, game.to_string(), s)).copied();
                (get(season).map(|r| (r.0, r.2, r.3)), get(season - 1).map(|r| r.0))
            }
            Store::Pg(pool) => {
                let row = sqlx::query_as(
                    "select rating, games, wins from ratings where player_id = $1 and game = $2 and season = $3",
                )
                .bind(player)
                .bind(game)
                .bind(season)
                .fetch_optional(pool)
                .await?;
                let prev =
                    sqlx::query_scalar("select rating from ratings where player_id = $1 and game = $2 and season = $3")
                        .bind(player)
                        .bind(game)
                        .bind(season - 1)
                        .fetch_optional(pool)
                        .await?;
                (row, prev)
            }
        };
        let (rating, games, wins) = row.unwrap_or((carry_over(prev), 0, 0));
        let rank = if games > 0 {
            let above: i64 = match &self.store {
                Store::Memory(m) => {
                    let m = m.lock().expect("qulf");
                    m.league
                        .ratings
                        .iter()
                        .filter(|((p, g, s), r)| {
                            g == game && *s == season && r.2 > 0 && (r.0 > rating || (r.0 == rating && *p < player))
                        })
                        .count() as i64
                }
                Store::Pg(pool) => {
                    sqlx::query_scalar(
                        "select count(*) from ratings where game = $1 and season = $2 and games > 0
                           and (rating > $3 or (rating = $3 and player_id < $4))",
                    )
                    .bind(game)
                    .bind(season)
                    .bind(rating)
                    .bind(player)
                    .fetch_one(pool)
                    .await?
                }
            };
            above + 1
        } else {
            0
        };
        let league = League::of(rating);
        Ok(BoardRow { rank, id: player, name: String::new(), photo: None, gold: false, rating, games, wins, league })
    }

    /// Tugagan, hali yopilmagan mavsumlarni yopib, mukofot berish. Bir necha
    /// server nusxasi chaqirsa ham har mavsum bir marta yopiladi.
    pub async fn close_seasons(&self, now: u64) -> Result<Vec<SeasonReward>, BankError> {
        let (current, _) = season_at(now);
        let mut out = Vec::new();
        // Oxirgi bir necha mavsumni tekshirish yetadi: server uzoq o'chib turmaydi.
        for season in (current - 3).max(1)..current {
            match &self.store {
                Store::Memory(m) => {
                    let mut m = m.lock().expect("qulf");
                    if m.league.closed.contains(&season) {
                        continue;
                    }
                    m.league.closed.push(season);
                    for game in GAMES {
                        let mut rows: Vec<(i64, i32, i32)> = m
                            .league
                            .ratings
                            .iter()
                            .filter(|((_, g, s), _)| g == game && *s == season)
                            .map(|((p, _, _), r)| (*p, r.0, r.2))
                            .collect();
                        rows.sort_by_key(|r| (-r.1, r.0));
                        for (p, amount) in season_rewards(&rows) {
                            let key = format!("season:{season}:{game}:{p}");
                            if m.credit(&key, "season", Some(p), amount, None)?.is_some() {
                                out.push((p, game.to_string(), amount));
                            }
                        }
                    }
                }
                Store::Pg(pool) => {
                    let mut tx = pool.begin().await?;
                    let fresh: Option<i32> =
                        sqlx::query_scalar("insert into seasons (id) values ($1) on conflict do nothing returning id")
                            .bind(season)
                            .fetch_optional(&mut *tx)
                            .await?;
                    if fresh.is_none() {
                        continue;
                    }
                    for game in GAMES {
                        let rows: Vec<(i64, i32, i32)> = sqlx::query_as(
                            "select player_id, rating, games from ratings where game = $1 and season = $2
                             order by rating desc, player_id",
                        )
                        .bind(game)
                        .bind(season)
                        .fetch_all(&mut *tx)
                        .await?;
                        for (p, amount) in season_rewards(&rows) {
                            let key = format!("season:{season}:{game}:{p}");
                            if pg_credit(&mut tx, &key, "season", Some(p), amount, None).await?.is_some() {
                                out.push((p, game.to_string(), amount));
                            }
                        }
                    }
                    tx.commit().await?;
                    tracing::info!(season, rewards = out.len(), "mavsum yopildi");
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leagues_by_rating() {
        assert_eq!(League::of(900), League::Bronze);
        assert_eq!(League::of(1100), League::Silver);
        assert_eq!(League::of(1299), League::Gold);
        assert_eq!(League::of(1400), League::Diamond);
        assert_eq!(League::of(1550), League::Master);
        assert_eq!(leagues().len(), 6);
    }

    #[test]
    fn seasons_are_four_weeks() {
        assert_eq!(season_at(SEASON_EPOCH), (1, SEASON_SECS));
        assert_eq!(season_at(SEASON_EPOCH + SEASON_SECS - 1).0, 1);
        assert_eq!(season_at(SEASON_EPOCH + SEASON_SECS), (2, SEASON_SECS));
        assert_eq!(season_at(0).0, 1, "boshlanishdan oldin ham 1-mavsum");
        assert_eq!(carry_over(None), 1000);
        assert_eq!(carry_over(Some(1300)), 1150);
        assert_eq!(carry_over(Some(900)), 950);
    }

    #[test]
    fn elo_is_zero_sum_and_favours_upsets() {
        let r: HashMap<i64, i32> = [(1, 1000), (2, 1000)].into();
        let d = elo(&r, &[(1, 2)]);
        assert_eq!((d[&1], d[&2]), (16, -16));
        let r: HashMap<i64, i32> = [(1, 1000), (2, 1400)].into();
        let upset = elo(&r, &[(1, 2)]);
        assert!(upset[&1] > 25, "kuchsizning g'alabasi ko'p ball beradi");
        let expected = elo(&r, &[(2, 1)]);
        assert!(expected[&2] < 7);
        // 4 kishi: 3 g'olib, 1 yutqazgan. Yutqazgan 3 juftlikning o'rtachasini oladi.
        let r: HashMap<i64, i32> = [(1, 1000), (2, 1000), (3, 1000), (4, 1000)].into();
        let d = elo(&r, &all_pairs(&[1, 2, 3], &[4]));
        assert_eq!((d[&1], d[&4]), (16, -16));
    }

    #[test]
    fn rewards_need_games_and_pay_top_three() {
        let rows = [(1, 1600, 30), (2, 1500, 2), (3, 1250, 9), (4, 1180, 5), (5, 1000, 50)];
        let r = season_rewards(&rows);
        assert_eq!(r, vec![(1, 20_000 + 10_000), (3, 2_500 + 5_000), (4, 1_000 + 2_500)]);
    }
}
