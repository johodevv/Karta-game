//! Admin panel uchun batafsil ma'lumot: hozir qaysi stollarda kim o'ynayapti (xotiradan, bazasiz) va
//! kunlar, o'yin turlari, eng faol o'yinchilar bo'yicha hisob.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use crate::admin::GameRecord;
use crate::bank::{unix_now, Bank, BankError, Store, DAY, DAY_SHIFT};
use crate::protocol::{Stage, TableSettings};

/// Necha kunlik jadval, nechta oxirgi o'yin va nechta faol o'yinchi ko'rsatiladi.
const DAYS: i64 = 7;
const RECENT: usize = 30;
const TOP: usize = 10;

/// Stoldagi bitta o'rin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LiveSeat {
    pub name: String,
    /// Telegram raqami; AI va mashq botida yo'q.
    pub id: Option<i64>,
    pub ai: bool,
    pub online: bool,
    pub left: bool,
}

/// Hozir ochiq stol. Kartalar bu yerga hech qachon kirmaydi.
#[derive(Clone, Debug, Serialize)]
pub struct LiveTable {
    pub code: String,
    #[serde(flatten)]
    pub settings: TableSettings,
    pub stage: Stage,
    pub open_s: u64,
    pub tour: bool,
    pub seats: Vec<Option<LiveSeat>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LivePerson {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct DayStat {
    /// Kun boshi (Toshkent), Unix soniyada.
    pub day: i64,
    /// Yangi kelganlar va tikishga o'ynagan odamlar.
    pub fresh: i64,
    pub played: i64,
    pub games: i64,
    pub staked: i64,
    pub with_ai: i64,
    pub commission: i64,
    pub ai_profit: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct KindStat {
    pub game: String,
    pub mode: String,
    pub games: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct TopPlayer {
    pub id: i64,
    pub name: String,
    pub username: Option<String>,
    /// Shu davrda tikishga o'ynagan o'yinlari va hozirgi tangasi.
    pub games: i64,
    pub balance: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct PastGame {
    pub at: i64,
    pub game: String,
    pub mode: String,
    pub stake: i64,
    pub who: String,
    pub won: String,
    pub ai_profit: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Insight {
    pub days: Vec<DayStat>,
    pub kinds: Vec<KindStat>,
    pub top: Vec<TopPlayer>,
    pub recent: Vec<PastGame>,
}

fn day_start(at: i64) -> i64 {
    let (day, shift) = (DAY as i64, DAY_SHIFT as i64);
    (at + shift).div_euclid(day) * day - shift
}

impl Bank {
    /// Oxirgi `DAYS` kun (bugun ham kiradi).
    pub async fn insight(&self) -> Result<Insight, BankError> {
        let since = day_start(unix_now()) - (DAYS - 1) * DAY as i64;
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut days: BTreeMap<i64, (DayStat, HashSet<i64>)> = (0..DAYS)
                    .map(|i| since + i * DAY as i64)
                    .map(|day| (day, (DayStat { day, ..DayStat::default() }, HashSet::new())))
                    .collect();
                for p in m.players.values() {
                    if let Some(d) = days.get_mut(&day_start(p.created)) {
                        d.0.fresh += 1;
                    }
                }
                let mut top: HashMap<i64, i64> = HashMap::new();
                for (p, e) in m.ledger.iter().filter(|(_, e)| e.kind == "stake") {
                    if let (Some(p), Some(d)) = (p, days.get_mut(&day_start(e.at))) {
                        d.1.insert(*p);
                        *top.entry(*p).or_default() += 1;
                    }
                }
                let mut kinds: BTreeMap<(String, String), i64> = BTreeMap::new();
                for (g, at) in m.admin.games() {
                    let Some((d, _)) = days.get_mut(&day_start(*at)) else { continue };
                    d.games += 1;
                    d.staked += i64::from(g.stake > 0);
                    d.with_ai += i64::from(g.ai > 0);
                    d.commission += g.commission;
                    d.ai_profit += g.ai_profit;
                    *kinds.entry((g.game.clone(), g.mode.clone())).or_default() += 1;
                }
                let mut top: Vec<TopPlayer> = top
                    .into_iter()
                    .filter_map(|(id, games)| {
                        let p = m.players.get(&id)?;
                        let (name, username) = (p.name.clone(), p.username.clone());
                        Some(TopPlayer { id, name, username, games, balance: m.balances_of(id) })
                    })
                    .collect();
                top.sort_by_key(|p| (-p.games, p.id));
                top.truncate(TOP);
                let past = |(g, at): &(GameRecord, i64)| PastGame {
                    at: *at,
                    game: g.game.clone(),
                    mode: g.mode.clone(),
                    stake: g.stake,
                    who: g.who.clone(),
                    won: g.won.clone(),
                    ai_profit: g.ai_profit,
                };
                let mut kinds: Vec<KindStat> =
                    kinds.into_iter().map(|((game, mode), games)| KindStat { game, mode, games }).collect();
                kinds.sort_by_key(|k| -k.games);
                Ok(Insight {
                    days: days.into_values().rev().map(|(d, who)| DayStat { played: who.len() as i64, ..d }).collect(),
                    kinds,
                    top,
                    recent: m.admin.games().iter().rev().filter(|g| g.0.mode != "bot").take(RECENT).map(past).collect(),
                })
            }
            Store::Pg(pool) => {
                let days = sqlx::query_as(
                    "with d as (select $1::bigint + i * 86400 as day from generate_series(0, $2::bigint - 1) i),
                       p as (select $1::bigint + floor((extract(epoch from created_at) - $1) / 86400)::bigint * 86400 as day,
                                    count(*) as n
                             from players where created_at >= to_timestamp($1::bigint) group by 1),
                       s as (select $1::bigint + floor((extract(epoch from created_at) - $1) / 86400)::bigint * 86400 as day,
                                    count(distinct player_id) as n
                             from ledger where kind = 'stake' and created_at >= to_timestamp($1::bigint) group by 1),
                       g as (select $1::bigint + floor((extract(epoch from finished_at) - $1) / 86400)::bigint * 86400 as day,
                                    count(*) as games, count(*) filter (where stake > 0) as staked,
                                    count(*) filter (where ai > 0) as with_ai,
                                    sum(commission)::bigint as commission, sum(ai_profit)::bigint as ai_profit
                             from games where finished_at >= to_timestamp($1::bigint) group by 1)
                     select d.day, coalesce(p.n, 0) as fresh, coalesce(s.n, 0) as played, coalesce(g.games, 0) as games,
                            coalesce(g.staked, 0) as staked, coalesce(g.with_ai, 0) as with_ai,
                            coalesce(g.commission, 0) as commission, coalesce(g.ai_profit, 0) as ai_profit
                     from d left join p using (day) left join s using (day) left join g using (day)
                     order by d.day desc",
                )
                .bind(since)
                .bind(DAYS)
                .fetch_all(pool)
                .await?;
                let kinds = sqlx::query_as(
                    "select game, mode, count(*) as games from games where finished_at >= to_timestamp($1::bigint)
                     group by 1, 2 order by 3 desc",
                )
                .bind(since)
                .fetch_all(pool)
                .await?;
                let top = sqlx::query_as(
                    "select p.id, p.name, p.username, l.games, coalesce(w.balance, 0) as balance
                     from (select player_id, count(*) as games from ledger
                           where kind = 'stake' and created_at >= to_timestamp($1::bigint)
                           group by 1 order by 2 desc, 1 limit $2) l
                     join players p on p.id = l.player_id left join wallets w on w.player_id = p.id
                     order by l.games desc, p.id",
                )
                .bind(since)
                .bind(TOP as i64)
                .fetch_all(pool)
                .await?;
                let recent = sqlx::query_as(
                    "select extract(epoch from finished_at)::bigint as at, game, mode, stake, who, won, ai_profit
                     from games where mode <> 'bot' order by finished_at desc limit $1",
                )
                .bind(RECENT as i64)
                .fetch_all(pool)
                .await?;
                Ok(Insight { days, kinds, top, recent })
            }
        }
    }
}
