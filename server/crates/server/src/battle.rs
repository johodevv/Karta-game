//! Viloyatlar jangi: o'yinchi viloyatini tanlaydi, stoldagi har g'alabasi viloyatiga bitta
//! ochko beradi. Muddat tugaganda eng ko'p ochko yiqqan viloyat yutadi: uning eng zo'r `TOP_N`
//! o'yinchisi katta sovrin, maxsus karta orqasi va uzoq oltin a'zolik, g'alabasi bor qolganlari
//! kichikroq sovrin va qisqa oltin a'zolik oladi.
//!
//! - Jangni ega admin paneldan boshlaydi, bir vaqtda faqat bitta jang bo'ladi.
//! - Bot bilan mashq hisoblanmaydi. Bir juftlik kuniga ko'pi bilan `PAIR_DAILY` marta ochko beradi:
//!   bir odam ikki hisob bilan viloyatini ko'tarib yubormaydi. Hamma AI birgalikda bitta raqib (`AI`):
//!   ulardan ham kuniga shuncha ochko olinadi.
//! - Viloyat birinchi ochkogacha o'zgartiriladi, keyin jang oxirigacha o'sha.
//! - Sovrinlar bir martalik kalit bilan yoziladi: server o'chib yonsa ham ikki marta berilmaydi.
//!
//! Sovrin o'yin tangasi, pulga almashtirilmaydi.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::bank::{day_of, pg_credit, unix_now, Bank, BankError, Store};
use crate::friends::Start;
use crate::hub::Hub;
use crate::protocol::{ApiError, ErrorCode, ServerMsg};
use crate::telegram::{thousands, Lang, Telegram};

/// Katta sovrin oladigan o'yinchilar soni va buning uchun eng kam g'alaba.
pub const TOP_N: usize = 5;
pub const MIN_WINS: i32 = 10;
/// Bir juftlikning bir kunda hisobga olinadigan o'yinlari.
pub const PAIR_DAILY: i32 = 5;
/// `battle_pairs` da AI raqibning o'rni (Telegram raqami 0 bo'lmaydi).
pub const AI: i64 = 0;
/// Jang davomiyligi (kun).
pub const DAYS: [i64; 4] = [3, 7, 15, 30];
pub const MAX_PRIZE: i64 = 10_000_000;
/// Eng zo'rlarga beriladigan, sotilmaydigan karta orqasi.
pub const ITEM: &str = "back:toj";
/// Sovrindagi oltin a'zolik (kun): eng zo'rlarga va g'olib viloyatning qolganlariga.
pub const GOLD_TOP: i32 = 30;
pub const GOLD_ALL: i32 = 7;
/// Tugagan jang natijasi shuncha soniya ko'rinib turadi.
const SHOW_AFTER: i64 = 3 * 86_400;
/// Joriy jang shuncha vaqt eslab qolinadi (boshqa server nusxasi boshlagan bo'lishi mumkin).
const FRESH: Duration = Duration::from_secs(60);

#[derive(Debug, PartialEq, Eq)]
pub struct Region {
    pub id: &'static str,
    pub uz: &'static str,
    pub ru: &'static str,
    pub en: &'static str,
}

const fn region(id: &'static str, uz: &'static str, ru: &'static str, en: &'static str) -> Region {
    Region { id, uz, ru, en }
}

/// 12 viloyat, Qoraqalpog'iston va Toshkent shahri. Nomlar Mini App'dagi `rg_<id>` bilan bir xil.
pub static REGIONS: [Region; 14] = [
    region("andijon", "Andijon", "Андижан", "Andijan"),
    region("buxoro", "Buxoro", "Бухара", "Bukhara"),
    region("fargona", "Farg‘ona", "Фергана", "Fergana"),
    region("jizzax", "Jizzax", "Джизак", "Jizzakh"),
    region("namangan", "Namangan", "Наманган", "Namangan"),
    region("navoiy", "Navoiy", "Навои", "Navoi"),
    region("qashqadaryo", "Qashqadaryo", "Кашкадарья", "Kashkadarya"),
    region("qoraqalpoq", "Qoraqalpog‘iston", "Каракалпакстан", "Karakalpakstan"),
    region("samarqand", "Samarqand", "Самарканд", "Samarkand"),
    region("sirdaryo", "Sirdaryo", "Сырдарья", "Syrdarya"),
    region("surxondaryo", "Surxondaryo", "Сурхандарья", "Surkhandarya"),
    region("toshkent", "Toshkent viloyati", "Ташкентская обл.", "Tashkent region"),
    region("toshkent_sh", "Toshkent shahri", "г. Ташкент", "Tashkent city"),
    region("xorazm", "Xorazm", "Хорезм", "Khorezm"),
];

/// Shu nomdagi viloyat.
pub fn find_region(id: &str) -> Option<&'static Region> {
    REGIONS.iter().find(|r| r.id == id)
}

impl Region {
    pub fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Uz => self.uz,
            Lang::Ru => self.ru,
            Lang::En => self.en,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Battle {
    pub id: i32,
    pub starts_at: i64,
    pub ends_at: i64,
    pub top_prize: i64,
    pub all_prize: i64,
    pub closed_at: Option<i64>,
    pub winner: Option<String>,
}

type BattleRow = (i32, i64, i64, i64, i64, Option<i64>, Option<String>);

fn battle_from(r: BattleRow) -> Battle {
    Battle { id: r.0, starts_at: r.1, ends_at: r.2, top_prize: r.3, all_prize: r.4, closed_at: r.5, winner: r.6 }
}

/// Hozir jang ketyaptimi: bot salomiga shu yoziladi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BattleNow {
    /// Baza hali javob bermadi.
    #[default]
    Unknown,
    Off,
    /// Qolgan kun va g'olib viloyatga beriladigan tangalar.
    On {
        days: i64,
        top_prize: i64,
        all_prize: i64,
    },
}

impl Battle {
    pub fn running(&self, now: i64) -> bool {
        self.closed_at.is_none() && now < self.ends_at
    }
    fn due(&self, now: i64) -> bool {
        self.closed_at.is_none() && now >= self.ends_at
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RegionScore {
    pub id: String,
    pub wins: i64,
    pub players: i64,
}

/// O'yinchining jangdagi holati. `place`: o'z viloyati ichidagi o'rni (g'alabasi bo'lmasa 0).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleMe {
    pub region: String,
    pub wins: i32,
    pub place: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleTop {
    pub id: i64,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    pub wins: i32,
}

/// Mini App'dagi jang ekrani.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleView {
    pub id: i32,
    pub days: i64,
    /// Tugagan jangda 0.
    pub ends_in_s: i64,
    pub finished: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<String>,
    pub top_prize: i64,
    pub all_prize: i64,
    pub top_n: usize,
    pub min_wins: i32,
    pub item: &'static str,
    /// Sovrindagi oltin a'zolik (kun).
    pub gold_top: i32,
    pub gold_all: i32,
    /// Hamma viloyat, kuchlisi birinchi.
    pub regions: Vec<RegionScore>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub me: Option<BattleMe>,
    /// Oldingi jangda tanlagan viloyatim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// `top` qaysi viloyatniki: tugagan jangda g'olibniki, bo'lmasa meniki.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_of: Option<String>,
    pub top: Vec<BattleTop>,
}

/// O'yin g'olibi va uning jangdagi hisobi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scored {
    pub player: i64,
    /// `None`: hali viloyat tanlamagan.
    pub region: Option<String>,
    pub wins: i32,
    /// Shu o'yin ochko berdimi. Viloyati bor, lekin `false`: shu raqiblar bilan bugungi
    /// `PAIR_DAILY` ta o'yin hisoblab bo'lingan.
    pub counted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattlePrize {
    pub player: i64,
    pub amount: i64,
    /// Eng zo'rlardan: maxsus karta orqasi ham beriladi.
    pub top: bool,
    /// Berilgan oltin a'zolik (kun).
    pub gold: i32,
    pub balance: i64,
}

/// Yopilgan jang: g'olib viloyat va berilgan sovrinlar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closed {
    pub winner: Option<String>,
    pub prizes: Vec<BattlePrize>,
}

/// Jadval tartibi: ochko ko'p, teng bo'lsa unga oldin yetgan, keyin nom bo'yicha.
/// `got`: viloyat → (ochko, o'yinchilar, oxirgi ochko vaqti).
fn standings(got: &HashMap<String, (i64, i64, i64)>) -> Vec<RegionScore> {
    let mut v: Vec<(RegionScore, i64)> = REGIONS
        .iter()
        .map(|r| {
            let (wins, players, last) = got.get(r.id).copied().unwrap_or_default();
            (RegionScore { id: r.id.into(), wins, players }, last)
        })
        .collect();
    v.sort_by(|(a, x), (b, y)| b.wins.cmp(&a.wins).then(x.cmp(y)).then(a.id.cmp(&b.id)));
    v.into_iter().map(|x| x.0).collect()
}

/// G'olib viloyat o'yinchilariga sovrin. `rows`: (o'yinchi, g'alaba), kuchlisi birinchi.
fn prizes(rows: &[(i64, i32)], top_prize: i64, all_prize: i64) -> Vec<(i64, i64, bool)> {
    rows.iter()
        .filter(|r| r.1 > 0)
        .enumerate()
        .map(|(i, &(p, wins))| {
            let top = i < TOP_N && wins >= MIN_WINS;
            (p, if top { top_prize.max(all_prize) } else { all_prize }, top)
        })
        .collect()
}

fn gold_days(top: bool) -> i32 {
    if top {
        GOLD_TOP
    } else {
        GOLD_ALL
    }
}

fn pair_key(a: i64, b: i64) -> (i64, i64) {
    (a.min(b), a.max(b))
}

// ---------- xotiradagi daftar ----------

struct MemRow {
    region: String,
    wins: i32,
    last_win: i64,
}

#[derive(Default)]
pub(crate) struct MemBattles {
    list: Vec<Battle>,
    rows: HashMap<(i32, i64), MemRow>,
    pairs: HashMap<(i32, i64, i64, i64), i32>,
}

impl MemBattles {
    fn open(&mut self, id: i32, now: i64) -> Option<&mut Battle> {
        self.list.iter_mut().find(|b| b.id == id && b.running(now))
    }
    fn ranked(&self, id: i32, region: &str) -> Vec<(i64, i32)> {
        let mut v: Vec<(i64, i32, i64)> = self
            .rows
            .iter()
            .filter(|((b, _), r)| *b == id && r.region == region)
            .map(|((_, p), r)| (*p, r.wins, r.last_win))
            .collect();
        v.sort_by_key(|&(p, wins, last)| (-wins, last, p));
        v.into_iter().map(|x| (x.0, x.1)).collect()
    }
    fn scores(&self, id: i32) -> Vec<RegionScore> {
        let mut got: HashMap<String, (i64, i64, i64)> = HashMap::new();
        for r in self.rows.iter().filter(|((b, _), _)| *b == id).map(|x| x.1) {
            let e = got.entry(r.region.clone()).or_default();
            *e = (e.0 + i64::from(r.wins), e.1 + 1, e.2.max(r.last_win));
        }
        standings(&got)
    }
}

impl Bank {
    /// Oxirgi (bekor qilinmagan) jang.
    pub async fn battle_latest(&self) -> Result<Option<Battle>, BankError> {
        Ok(match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").battles.list.last().cloned(),
            Store::Pg(pool) => sqlx::query_as::<_, BattleRow>(
                "select id, starts_at, ends_at, top_prize, all_prize, closed_at, winner
                 from battles where not cancelled order by id desc limit 1",
            )
            .fetch_optional(pool)
            .await?
            .map(battle_from),
        })
    }

    /// Yangi jang. Ochiq jang bor bo'lsa `None`.
    pub async fn battle_start(
        &self,
        by: i64,
        days: i64,
        top_prize: i64,
        all_prize: i64,
        now: i64,
    ) -> Result<Option<Battle>, BankError> {
        let ends_at = now + days * 86_400;
        match &self.store {
            Store::Memory(m) => {
                let m = &mut m.lock().expect("qulf").battles;
                if m.list.iter().any(|b| b.closed_at.is_none()) {
                    return Ok(None);
                }
                // Bekor qilingan jangning qatorlari yangisiga aralashmasin: raqamlar takrorlanmaydi.
                let id = 1 + m.rows.keys().map(|k| k.0).chain(m.list.iter().map(|b| b.id)).max().unwrap_or(0);
                let b = Battle { id, starts_at: now, ends_at, top_prize, all_prize, closed_at: None, winner: None };
                m.list.push(b.clone());
                Ok(Some(b))
            }
            Store::Pg(pool) => Ok(sqlx::query_as::<_, BattleRow>(
                "insert into battles (starts_at, ends_at, top_prize, all_prize, created_by)
                 values ($1, $2, $3, $4, $5) on conflict do nothing
                 returning id, starts_at, ends_at, top_prize, all_prize, closed_at, winner",
            )
            .bind(now)
            .bind(ends_at)
            .bind(top_prize)
            .bind(all_prize)
            .bind(by)
            .fetch_optional(pool)
            .await?
            .map(battle_from)),
        }
    }

    /// Jangni sovrinsiz to'xtatish. Qaytadi: ochiq jang bormidi.
    pub async fn battle_cancel(&self, id: i32, now: i64) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = &mut m.lock().expect("qulf").battles;
                let before = m.list.len();
                m.list.retain(|b| b.id != id || b.closed_at.is_some());
                Ok(m.list.len() < before)
            }
            Store::Pg(pool) => {
                let r = sqlx::query(
                    "update battles set closed_at = $2, cancelled = true where id = $1 and closed_at is null",
                )
                .bind(id)
                .bind(now)
                .execute(pool)
                .await?;
                Ok(r.rows_affected() > 0)
            }
        }
    }

    /// Viloyat tanlash. Birinchi ochkogacha almashtirsa bo'ladi. Qaytadi: amaldagi viloyat,
    /// jang ochiq bo'lmasa `None`.
    pub async fn battle_join(
        &self,
        id: i32,
        player: i64,
        region: &'static str,
        now: i64,
    ) -> Result<Option<String>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = &mut m.lock().expect("qulf").battles;
                if m.open(id, now).is_none() {
                    return Ok(None);
                }
                let r = m.rows.entry((id, player)).or_insert_with(|| MemRow {
                    region: region.into(),
                    wins: 0,
                    last_win: 0,
                });
                if r.wins == 0 {
                    r.region = region.into();
                }
                Ok(Some(r.region.clone()))
            }
            Store::Pg(pool) => Ok(sqlx::query_scalar(
                "insert into battle_players (battle_id, player_id, region)
                 select id, $2, $3 from battles where id = $1 and closed_at is null and ends_at > $4
                 on conflict (battle_id, player_id) do update
                    set region = case when battle_players.wins = 0 then excluded.region else battle_players.region end
                 returning region",
            )
            .bind(id)
            .bind(player)
            .bind(region)
            .bind(now)
            .fetch_optional(pool)
            .await?),
        }
    }

    /// O'yin tugadi: g'oliblarning viloyatiga ochko. Jang ochiq bo'lmasa bo'sh ro'yxat.
    pub async fn battle_score(
        &self,
        id: i32,
        winners: &[i64],
        losers: &[i64],
        now: i64,
    ) -> Result<Vec<Scored>, BankError> {
        let mut out = Vec::new();
        if winners.is_empty() || losers.is_empty() {
            return Ok(out);
        }
        let day = day_of(now.max(0) as u64);
        // Tartib doim bir xil: bir vaqtda tugagan ikki o'yin bir-birini qulflab qolmaydi.
        let mut winners = winners.to_vec();
        winners.sort_unstable();
        let mut losers = losers.to_vec();
        losers.sort_unstable();
        match &self.store {
            Store::Memory(m) => {
                let m = &mut m.lock().expect("qulf").battles;
                if m.open(id, now).is_none() {
                    return Ok(out);
                }
                for w in winners {
                    let Some(r) = m.rows.get_mut(&(id, w)) else {
                        out.push(Scored { player: w, region: None, wins: 0, counted: false });
                        continue;
                    };
                    let mut counted = false;
                    for &l in &losers {
                        let (a, b) = pair_key(w, l);
                        let n = m.pairs.entry((id, day, a, b)).or_default();
                        *n += 1;
                        counted |= *n <= PAIR_DAILY;
                    }
                    if counted {
                        r.wins += 1;
                        r.last_win = now;
                    }
                    out.push(Scored { player: w, region: Some(r.region.clone()), wins: r.wins, counted });
                }
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                // Jang shu payt yopilayotgan bo'lsa kutiladi: ochko yo to'liq kiradi, yo umuman kirmaydi.
                let open: Option<i32> = sqlx::query_scalar(
                    "select id from battles where id = $1 and closed_at is null and ends_at > $2 for share",
                )
                .bind(id)
                .bind(now)
                .fetch_optional(&mut *tx)
                .await?;
                if open.is_none() {
                    return Ok(out);
                }
                for w in winners {
                    let joined: Option<(String, i32)> = sqlx::query_as(
                        "select region, wins from battle_players where battle_id = $1 and player_id = $2",
                    )
                    .bind(id)
                    .bind(w)
                    .fetch_optional(&mut *tx)
                    .await?;
                    let Some((region, wins)) = joined else {
                        out.push(Scored { player: w, region: None, wins: 0, counted: false });
                        continue;
                    };
                    let mut counted = false;
                    for &l in &losers {
                        let (a, b) = pair_key(w, l);
                        let n: i32 = sqlx::query_scalar(
                            "insert into battle_pairs (battle_id, day, a, b, n) values ($1, $2, $3, $4, 1)
                             on conflict (battle_id, day, a, b) do update set n = battle_pairs.n + 1 returning n",
                        )
                        .bind(id)
                        .bind(day as i32)
                        .bind(a)
                        .bind(b)
                        .fetch_one(&mut *tx)
                        .await?;
                        counted |= n <= PAIR_DAILY;
                    }
                    let (region, wins) = if counted {
                        sqlx::query_as(
                            "update battle_players set wins = wins + 1, last_win = $3
                             where battle_id = $1 and player_id = $2 returning region, wins",
                        )
                        .bind(id)
                        .bind(w)
                        .bind(now)
                        .fetch_one(&mut *tx)
                        .await?
                    } else {
                        (region, wins)
                    };
                    out.push(Scored { player: w, region: Some(region), wins, counted });
                }
                tx.commit().await?;
            }
        }
        Ok(out)
    }

    /// Viloyatlar jadvali: hammasi, kuchlisi birinchi.
    pub async fn battle_regions(&self, id: i32) -> Result<Vec<RegionScore>, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").battles.scores(id)),
            Store::Pg(pool) => {
                let rows: Vec<(String, i64, i64, i64)> = sqlx::query_as(
                    "select region, sum(wins)::bigint, count(*)::bigint, max(last_win)::bigint
                     from battle_players where battle_id = $1 group by region",
                )
                .bind(id)
                .fetch_all(pool)
                .await?;
                Ok(standings(&rows.into_iter().map(|r| (r.0, (r.1, r.2, r.3))).collect()))
            }
        }
    }

    pub async fn battle_me(&self, id: i32, player: i64) -> Result<Option<BattleMe>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = &m.lock().expect("qulf").battles;
                Ok(m.rows.get(&(id, player)).map(|r| {
                    let place = m.ranked(id, &r.region).iter().position(|x| x.0 == player).map_or(0, |i| i as i64 + 1);
                    BattleMe { region: r.region.clone(), wins: r.wins, place: if r.wins > 0 { place } else { 0 } }
                }))
            }
            Store::Pg(pool) => {
                let row: Option<(String, i32, i64)> = sqlx::query_as(
                    "select m.region, m.wins, (select count(*) from battle_players o
                        where o.battle_id = m.battle_id and o.region = m.region
                          and (o.wins > m.wins or (o.wins = m.wins and (o.last_win, o.player_id) < (m.last_win, m.player_id))))
                     from battle_players m where m.battle_id = $1 and m.player_id = $2",
                )
                .bind(id)
                .bind(player)
                .fetch_optional(pool)
                .await?;
                Ok(row.map(|(region, wins, above)| BattleMe {
                    region,
                    wins,
                    place: if wins > 0 { above + 1 } else { 0 },
                }))
            }
        }
    }

    /// Viloyatning eng zo'r o'yinchilari (kamida bitta g'alabasi bor).
    pub async fn battle_top(&self, id: i32, region: &str, limit: i64) -> Result<Vec<BattleTop>, BankError> {
        let rows: Vec<(i64, String, Option<String>, i32)> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                m.battles
                    .ranked(id, region)
                    .into_iter()
                    .filter(|r| r.1 > 0)
                    .take(limit as usize)
                    .map(|(p, wins)| {
                        let (name, photo) =
                            m.players.get(&p).map_or_else(Default::default, |x| (x.name.clone(), x.photo.clone()));
                        (p, name, photo, wins)
                    })
                    .collect()
            }
            Store::Pg(pool) => sqlx::query_as(
                "select b.player_id, p.name, p.photo, b.wins from battle_players b join players p on p.id = b.player_id
                     where b.battle_id = $1 and b.region = $2 and b.wins > 0
                     order by b.wins desc, b.last_win, b.player_id limit $3",
            )
            .bind(id)
            .bind(region)
            .bind(limit)
            .fetch_all(pool)
            .await?,
        };
        Ok(rows.into_iter().map(|(id, name, photo, wins)| BattleTop { id, name, photo, wins }).collect())
    }

    /// Oldingi jangda tanlagan viloyati (yangisida taklif qilinadi).
    async fn battle_last_region(&self, id: i32, player: i64) -> Result<Option<String>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = &m.lock().expect("qulf").battles;
                let last = m.rows.iter().filter(|((b, p), _)| *p == player && *b < id).max_by_key(|x| x.0 .0);
                Ok(last.map(|x| x.1.region.clone()))
            }
            Store::Pg(pool) => Ok(sqlx::query_scalar(
                "select region from battle_players where player_id = $2 and battle_id < $1 order by battle_id desc limit 1",
            )
            .bind(id)
            .bind(player)
            .fetch_optional(pool)
            .await?),
        }
    }

    /// Muddati tugagan jangni yopib, g'olib viloyatga sovrin berish. Bir marta bajariladi:
    /// boshqa nusxa yopib bo'lgan bo'lsa `None`.
    pub async fn battle_close(&self, id: i32, now: i64) -> Result<Option<Closed>, BankError> {
        let key = |p: i64| format!("battle:{id}:{p}");
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let Some(b) = m.battles.list.iter().find(|b| b.id == id && b.due(now)).cloned() else {
                    return Ok(None);
                };
                let winner = m.battles.scores(id).first().filter(|r| r.wins > 0).map(|r| r.id.clone());
                let rows = winner.as_deref().map(|r| m.battles.ranked(id, r)).unwrap_or_default();
                let mut out = Vec::new();
                for (player, amount, top) in prizes(&rows, b.top_prize, b.all_prize) {
                    let balance = m.credit(&key(player), "battle", Some(player), amount, None)?.unwrap_or(0);
                    if top {
                        m.progress.items.insert((player, ITEM.to_string()));
                    }
                    let gold = gold_days(top);
                    if let Some(p) = m.players.get_mut(&player) {
                        p.gold_until = p.gold_until.max(now) + i64::from(gold) * 86_400;
                    }
                    out.push(BattlePrize { player, amount, top, gold, balance });
                }
                let b = m.battles.list.iter_mut().find(|b| b.id == id).expect("bor");
                b.closed_at = Some(now);
                b.winner.clone_from(&winner);
                Ok(Some(Closed { winner, prizes: out }))
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let b: Option<BattleRow> = sqlx::query_as(
                    "select id, starts_at, ends_at, top_prize, all_prize, closed_at, winner
                     from battles where id = $1 and closed_at is null and ends_at <= $2 for update",
                )
                .bind(id)
                .bind(now)
                .fetch_optional(&mut *tx)
                .await?;
                let Some(b) = b.map(battle_from) else { return Ok(None) };
                let rows: Vec<(String, i64, i64, i64)> = sqlx::query_as(
                    "select region, sum(wins)::bigint, count(*)::bigint, max(last_win)::bigint
                     from battle_players where battle_id = $1 group by region",
                )
                .bind(id)
                .fetch_all(&mut *tx)
                .await?;
                let table = standings(&rows.into_iter().map(|r| (r.0, (r.1, r.2, r.3))).collect());
                let winner = table.first().filter(|r| r.wins > 0).map(|r| r.id.clone());
                let mut out = Vec::new();
                if let Some(region) = &winner {
                    let rows: Vec<(i64, i32)> = sqlx::query_as(
                        "select player_id, wins from battle_players where battle_id = $1 and region = $2 and wins > 0
                         order by wins desc, last_win, player_id",
                    )
                    .bind(id)
                    .bind(region)
                    .fetch_all(&mut *tx)
                    .await?;
                    // Hamyoni yo'q bitta yozuv ham butun yakunni to'xtatib qo'ymasin.
                    let ids: Vec<i64> = rows.iter().map(|r| r.0).collect();
                    sqlx::query("insert into wallets (player_id) select unnest($1::bigint[]) on conflict do nothing")
                        .bind(&ids)
                        .execute(&mut *tx)
                        .await?;
                    for (player, amount, top) in prizes(&rows, b.top_prize, b.all_prize) {
                        let balance =
                            pg_credit(&mut tx, &key(player), "battle", Some(player), amount, None).await?.unwrap_or(0);
                        if top {
                            sqlx::query("insert into items (player_id, item) values ($1, $2) on conflict do nothing")
                                .bind(player)
                                .bind(ITEM)
                                .execute(&mut *tx)
                                .await?;
                        }
                        let gold = gold_days(top);
                        sqlx::query(
                            "update players set gold_until = greatest(gold_until, to_timestamp($3::bigint)) + make_interval(days => $2)
                             where id = $1",
                        )
                        .bind(player)
                        .bind(gold)
                        .bind(now)
                        .execute(&mut *tx)
                        .await?;
                        out.push(BattlePrize { player, amount, top, gold, balance });
                    }
                }
                sqlx::query("update battles set closed_at = $2, winner = $3 where id = $1")
                    .bind(id)
                    .bind(now)
                    .bind(&winner)
                    .execute(&mut *tx)
                    .await?;
                tx.commit().await?;
                Ok(Some(Closed { winner, prizes: out }))
            }
        }
    }
}

// ---------- xizmat ----------

/// Joriy jang, ochko yozish va yakun. Jang yo'q paytda bazaga deyarli murojaat qilmaydi.
pub struct Battles {
    bank: Bank,
    hub: Arc<Hub>,
    telegram: Option<Arc<Telegram>>,
    /// Oxirgi jang va u qachon o'qilgani.
    seen: Mutex<Option<(Option<Battle>, Instant)>>,
}

fn not_running() -> ApiError {
    ApiError::new(ErrorCode::NotFound, "hozir jang yo'q")
}

impl Battles {
    pub fn new(bank: Bank, hub: Arc<Hub>, telegram: Option<Arc<Telegram>>) -> Arc<Battles> {
        Arc::new(Battles { bank, hub, telegram, seen: Mutex::default() })
    }

    fn cached(&self) -> Option<(Option<Battle>, Instant)> {
        self.seen.lock().expect("qulf").clone()
    }
    fn keep(&self, b: Option<Battle>) {
        *self.seen.lock().expect("qulf") = Some((b, Instant::now()));
    }
    /// Eslab qolingan jang eskirdi: keyingi so'rovda bazadan qayta o'qiladi.
    pub fn forget(&self) {
        *self.seen.lock().expect("qulf") = None;
    }

    async fn latest(&self) -> Result<Option<Battle>, BankError> {
        if let Some((b, at)) = self.cached() {
            if at.elapsed() < FRESH {
                return Ok(b);
            }
        }
        let b = self.bank.battle_latest().await?;
        self.keep(b.clone());
        Ok(b)
    }

    /// Bot salomi uchun jang holati.
    pub async fn now(&self) -> BattleNow {
        let now = unix_now();
        match self.latest().await {
            Ok(Some(b)) if b.running(now) => BattleNow::On {
                days: (b.ends_at - now + 86_399) / 86_400,
                top_prize: b.top_prize,
                all_prize: b.all_prize,
            },
            Ok(_) => BattleNow::Off,
            Err(_) => BattleNow::Unknown,
        }
    }

    /// Jang ekrani. Jang yo'q (yoki natijasi eskirgan) bo'lsa `None`.
    pub async fn view(&self, player: i64) -> Result<Option<BattleView>, BankError> {
        let now = unix_now();
        let Some(b) = self.latest().await? else { return Ok(None) };
        if b.closed_at.is_some_and(|at| now - at > SHOW_AFTER) {
            return Ok(None);
        }
        let me = self.bank.battle_me(b.id, player).await?;
        let last = if me.is_none() { self.bank.battle_last_region(b.id, player).await? } else { None };
        let top_of = b.winner.clone().or_else(|| me.as_ref().map(|m| m.region.clone()));
        let top = match &top_of {
            Some(r) => self.bank.battle_top(b.id, r, 10).await?,
            None => Vec::new(),
        };
        Ok(Some(BattleView {
            id: b.id,
            days: (b.ends_at - b.starts_at) / 86_400,
            ends_in_s: (b.ends_at - now).max(0),
            finished: b.closed_at.is_some(),
            winner: b.winner,
            top_prize: b.top_prize,
            all_prize: b.all_prize,
            top_n: TOP_N,
            min_wins: MIN_WINS,
            item: ITEM,
            gold_top: GOLD_TOP,
            gold_all: GOLD_ALL,
            regions: self.bank.battle_regions(b.id).await?,
            me,
            last,
            top_of,
            top,
        }))
    }

    pub async fn start(&self, by: i64, days: i64, top_prize: i64, all_prize: i64) -> Result<(), ApiError> {
        let sum = 0..=MAX_PRIZE;
        if !DAYS.contains(&days) || !sum.contains(&top_prize) || !sum.contains(&all_prize) {
            return Err(ApiError::new(ErrorCode::BadRequest, "muddat yoki sovrin noto'g'ri"));
        }
        // Muddati o'tgan jang hali yopilmagan bo'lsa avval u yakunlanadi.
        self.forget();
        self.close_due().await?;
        let Some(b) = self.bank.battle_start(by, days, top_prize, all_prize, unix_now()).await? else {
            return Err(ApiError::new(ErrorCode::Started, "jang allaqachon ketyapti"));
        };
        tracing::info!(by, battle = b.id, days, top_prize, all_prize, "viloyatlar jangi boshlandi");
        self.keep(Some(b));
        Ok(())
    }

    pub async fn cancel(&self, by: i64) -> Result<(), ApiError> {
        self.forget();
        let b = self.latest().await?.filter(|b| b.closed_at.is_none()).ok_or_else(not_running)?;
        let done = self.bank.battle_cancel(b.id, unix_now()).await?;
        self.forget();
        if !done {
            return Err(not_running());
        }
        tracing::info!(by, battle = b.id, "viloyatlar jangi to'xtatildi");
        Ok(())
    }

    pub async fn join(&self, player: i64, region: &str) -> Result<(), ApiError> {
        let r = find_region(region).ok_or_else(|| ApiError::new(ErrorCode::BadRequest, "bunday viloyat yo'q"))?;
        let b = self.latest().await?.ok_or_else(not_running)?;
        self.bank.battle_join(b.id, player, r.id, unix_now()).await?.ok_or_else(not_running)?;
        Ok(())
    }

    /// Odamlar o'rtasidagi o'yin tugadi (`outcome`: o'yinchi va yutganmi).
    /// `ai_lost`: yutqazganlar orasida AI bor.
    pub async fn game_over(&self, outcome: &[(i64, bool)], ai_lost: bool) {
        let side = |won: bool| outcome.iter().filter(|o| o.1 == won).map(|o| o.0).collect::<Vec<i64>>();
        let (winners, mut losers) = (side(true), side(false));
        // Odam ham yutqazgan bo'lsa chegara o'sha odam bilan hisoblanadi.
        if losers.is_empty() && ai_lost {
            losers.push(AI);
        }
        if winners.is_empty() || losers.is_empty() {
            return;
        }
        if let Err(e) = self.score(&winners, &losers).await {
            tracing::warn!(error = ?e, "jang ochkosi yozilmadi");
        }
    }

    async fn score(&self, winners: &[i64], losers: &[i64]) -> Result<(), BankError> {
        let now = unix_now();
        let Some(b) = self.latest().await?.filter(|b| b.running(now)) else { return Ok(()) };
        let scored = self.bank.battle_score(b.id, winners, losers, now).await?;
        if !scored.iter().any(|s| self.hub.is_online(s.player)) {
            return Ok(());
        }
        let table = self.bank.battle_regions(b.id).await?;
        for s in scored {
            let at = s.region.as_ref().and_then(|r| table.iter().position(|x| &x.id == r));
            self.hub.send(
                s.player,
                &ServerMsg::BattleWin {
                    region: s.region,
                    wins: s.wins,
                    place: at.map_or(0, |i| i + 1),
                    total: at.map_or(0, |i| table[i].wins),
                    counted: s.counted,
                },
            );
        }
        Ok(())
    }

    /// Muddati tugagan jangni yopish va g'oliblarga aytish.
    pub async fn close_due(&self) -> Result<(), BankError> {
        let now = unix_now();
        let Some(b) = self.latest().await?.filter(|b| b.due(now)) else { return Ok(()) };
        let closed = self.bank.battle_close(b.id, now).await?;
        self.forget();
        let Some(closed) = closed else { return Ok(()) };
        tracing::info!(battle = b.id, winner = ?closed.winner, prizes = closed.prizes.len(), "viloyatlar jangi tugadi");
        let Some(region) = closed.winner.as_deref().and_then(find_region) else { return Ok(()) };
        let mut away = Vec::new();
        for p in closed.prizes {
            let msg = ServerMsg::BattlePrize {
                region: region.id,
                reward: p.amount,
                top: p.top,
                gold: p.gold,
                balance: p.balance,
            };
            if !self.hub.send(p.player, &msg) {
                away.push(p);
            }
        }
        if let Some(tg) = self.telegram.clone() {
            tokio::spawn(tell_winners(self.bank.clone(), tg, region, away));
        }
        Ok(())
    }
}

/// Ilovada bo'lmagan g'oliblarga bot xabari.
async fn tell_winners(bank: Bank, tg: Arc<Telegram>, region: &'static Region, list: Vec<BattlePrize>) {
    for p in list {
        let Ok(Some((lang, _))) = bank.contact(p.player).await else { continue };
        let lang = Lang::from_code(lang.as_deref());
        let (name, coins) = (region.name(lang), thousands(p.amount));
        let (mut text, button) = match lang {
            Lang::Uz => (format!("🏆 {name} viloyatlar jangida yutdi! Sovringiz:\n"), "⚔️ Natijalar"),
            Lang::Ru => (format!("🏆 {name}: победа в битве областей! Ваш приз:\n"), "⚔️ Итоги"),
            Lang::En => (format!("🏆 {name} won the battle of regions! Your prize:\n"), "⚔️ Results"),
        };
        if p.amount > 0 {
            text += &match lang {
                Lang::Uz => format!("\n🪙 {coins} tanga"),
                Lang::Ru => format!("\n🪙 {coins} монет"),
                Lang::En => format!("\n🪙 {coins} coins"),
            };
        }
        if p.top {
            text += match lang {
                Lang::Uz => "\n🃏 «Toj» karta orqasi: siz eng zo‘r beshlikdasiz!",
                Lang::Ru => "\n🃏 Рубашка «Корона»: вы в пятёрке лучших!",
                Lang::En => "\n🃏 The “Crown” card back: you are in the top five!",
            };
        }
        text += &match lang {
            Lang::Uz => format!("\n👑 Oltin a’zolik: {} kun", p.gold),
            Lang::Ru => format!("\n👑 Золотой статус на {} дн.", p.gold),
            Lang::En => format!("\n👑 Gold membership: {} days", p.gold),
        };
        let link = Start { battle: true, ..Start::default() };
        if let Err(e) = tg.send_app_message(p.player, &text, button, &link).await {
            tracing::debug!(error = %e, "jang xabari yuborilmadi");
        }
        // Telegram sekundiga 30 tadan ortiq xabarni qabul qilmaydi.
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
}

/// Fon vazifasi: jang muddati tugaganda yopadi. Ketayotgan jang bo'lmasa bazaga murojaat qilmaydi,
/// shuning uchun Neon uxlay oladi.
pub async fn worker(battles: Arc<Battles>) {
    let mut every = tokio::time::interval(Duration::from_secs(20));
    let mut started = false;
    loop {
        every.tick().await;
        let due = battles.cached().is_some_and(|(b, _)| b.is_some_and(|b| b.due(unix_now())));
        if started && !due {
            continue;
        }
        match battles.close_due().await {
            Ok(()) => started = true,
            Err(e) => tracing::warn!(error = ?e, "jang holati o'qilmadi yoki yopilmadi"),
        }
    }
}

/// G'olib viloyat sovrinlari. Tangasiz boshlangan jangda oltin a'zolik aytiladi.
pub fn prize_lines(lang: Lang, top_prize: i64, all_prize: i64) -> String {
    let prize = |coins: i64, gold: i32| match lang {
        Lang::Uz if coins > 0 => format!("{} tangadan", thousands(coins)),
        Lang::Uz => format!("{gold} kun Oltin a’zolik"),
        Lang::Ru if coins > 0 => format!("по {} монет", thousands(coins)),
        Lang::Ru => format!("золотой статус, дней: {gold}"),
        Lang::En if coins > 0 => format!("{} coins each", thousands(coins)),
        Lang::En => format!("{gold} days of Gold membership"),
    };
    let (top, rest) = (prize(top_prize, GOLD_TOP), prize(all_prize, GOLD_ALL));
    match lang {
        Lang::Uz => format!(
            "G‘olib viloyatga sovrin:\n\
             🏆 TOP {TOP_N} (kamida {MIN_WINS} g‘alaba): {top}\n🪙 G‘alabasi bor qolganlarga: {rest}"
        ),
        Lang::Ru => format!(
            "Призы победившей области:\n\
             🏆 ТОП {TOP_N} (от {MIN_WINS} побед): {top}\n🪙 Остальным с победами: {rest}"
        ),
        Lang::En => format!(
            "Prizes for the winning region:\n\
             🏆 TOP {TOP_N} ({MIN_WINS}+ wins): {top}\n🪙 Others with a win: {rest}"
        ),
    }
}

/// `/viloyat` javobi.
pub fn battle_text(lang: Lang, view: Option<&BattleView>) -> String {
    let Some(v) = view else {
        return match lang {
            Lang::Uz => "⚔️ Viloyatlar jangi\n\nHozir jang yo‘q. Yangisi boshlansa, shu yerda ko‘rinadi.",
            Lang::Ru => "⚔️ Битва областей\n\nСейчас битвы нет. Новая появится здесь.",
            Lang::En => "⚔️ Battle of regions\n\nThere is no battle right now. The next one will show up here.",
        }
        .into();
    };
    let name = |id: &str| find_region(id).map_or("", |r| r.name(lang));
    let mut out = String::from(match lang {
        Lang::Uz => "⚔️ Viloyatlar jangi\n\n",
        Lang::Ru => "⚔️ Битва областей\n\n",
        Lang::En => "⚔️ Battle of regions\n\n",
    });
    let ranked = v.regions.iter().filter(|r| r.wins > 0);
    for (i, r) in ranked.enumerate() {
        let place = ["🥇", "🥈", "🥉"].get(i).map_or_else(|| format!("{}.", i + 1), |m| m.to_string());
        out.push_str(&format!("{place} {} — {}\n", name(&r.id), r.wins));
    }
    if v.regions.iter().all(|r| r.wins == 0) {
        out.push_str(match lang {
            Lang::Uz => "Hali hech kim ochko olmadi. Birinchi bo‘ling!\n",
            Lang::Ru => "Очков пока нет ни у кого. Будьте первыми!\n",
            Lang::En => "No points yet. Be the first!\n",
        });
    }
    if v.finished {
        let w = v.winner.as_deref().map(name).unwrap_or_default();
        out.push_str(&match lang {
            _ if w.is_empty() => String::new(),
            Lang::Uz => format!("\n🏆 Jang tugadi, g‘olib: {w}"),
            Lang::Ru => format!("\n🏆 Битва окончена, победа: {w}"),
            Lang::En => format!("\n🏆 The battle is over, the winner is {w}"),
        });
        return out;
    }
    let days = (v.ends_in_s + 86_399) / 86_400;
    out.push_str(&format!("\n{}\n", prize_lines(lang, v.top_prize, v.all_prize)));
    out.push_str(&match lang {
        Lang::Uz => format!("\n⏳ {days} kun qoldi"),
        Lang::Ru => format!("\n⏳ Осталось дней: {days}"),
        Lang::En => format!("\n⏳ Days left: {days}"),
    });
    out.push_str(&match (lang, &v.me) {
        (Lang::Uz, Some(m)) => format!("\n👤 Siz: {}, {} ta g‘alaba", name(&m.region), m.wins),
        (Lang::Ru, Some(m)) => format!("\n👤 Вы: {}, побед: {}", name(&m.region), m.wins),
        (Lang::En, Some(m)) => format!("\n👤 You: {}, wins: {}", name(&m.region), m.wins),
        (Lang::Uz, None) => "\n👤 Viloyatingizni tanlang: yutsangiz, unga 1 ochko!".into(),
        (Lang::Ru, None) => "\n👤 Выберите свою область: победа даёт ей 1 очко!".into(),
        (Lang::En, None) => "\n👤 Pick your region: win a game and it gets 1 point!".into(),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fourteen_different_regions() {
        let ids: std::collections::HashSet<_> = REGIONS.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), 14);
        assert!(find_region("samarqand").is_some() && find_region("mars").is_none());
    }

    #[test]
    fn ties_go_to_whoever_got_there_first() {
        let got = HashMap::from([
            ("buxoro".to_string(), (7, 2, 500)),
            ("xorazm".to_string(), (7, 1, 400)),
            ("navoiy".to_string(), (9, 1, 900)),
        ]);
        let t = standings(&got);
        let top: Vec<&str> = t.iter().take(3).map(|r| r.id.as_str()).collect();
        assert_eq!(top, ["navoiy", "xorazm", "buxoro"]);
        assert_eq!((t.len(), t[13].wins), (14, 0));
    }

    #[test]
    fn prizes_go_to_five_best_and_other_winners() {
        let rows = [(1, 40), (2, 30), (3, 12), (4, 10), (5, 9), (6, 9), (7, 1), (8, 0)];
        let p = prizes(&rows, 100, 10);
        assert_eq!(p.iter().filter(|x| x.2).map(|x| x.0).collect::<Vec<_>>(), [1, 2, 3, 4], "kamida 10 g'alaba");
        assert_eq!(p.iter().map(|x| x.1).sum::<i64>(), 4 * 100 + 3 * 10);
        assert!(!p.iter().any(|x| x.0 == 8), "g'alabasi yo'q odam olmaydi");
        let many: Vec<(i64, i32)> = (1..=7).map(|i| (i, 50)).collect();
        assert_eq!(prizes(&many, 100, 10).iter().filter(|x| x.2).count(), TOP_N);
        assert!(prizes(&[], 100, 10).is_empty());
    }

    fn view() -> BattleView {
        BattleView {
            id: 1,
            days: 15,
            ends_in_s: 86_400 * 3 + 5,
            finished: false,
            winner: None,
            top_prize: 100,
            all_prize: 10,
            top_n: TOP_N,
            min_wins: MIN_WINS,
            item: ITEM,
            gold_top: GOLD_TOP,
            gold_all: GOLD_ALL,
            regions: standings(&HashMap::from([("samarqand".to_string(), (12, 3, 5))])),
            me: Some(BattleMe { region: "samarqand".into(), wins: 4, place: 1 }),
            last: None,
            top_of: None,
            top: Vec::new(),
        }
    }

    #[test]
    fn bot_answer_names_leader_and_me() {
        let mut v = view();
        let t = battle_text(Lang::Uz, Some(&v));
        assert!(t.contains("🥇 Samarqand — 12") && !t.contains("Buxoro"), "{t}");
        assert!(t.contains("4 kun qoldi") && t.contains("Siz: Samarqand, 4 ta"), "{t}");
        assert!(t.contains("TOP 5 (kamida 10 g‘alaba): 100 tangadan") && t.contains("qolganlarga: 10 tangadan"), "{t}");
        v.finished = true;
        v.winner = Some("samarqand".into());
        let t = battle_text(Lang::Ru, Some(&v));
        assert!(t.contains("победа: Самарканд") && !t.contains("Призы"), "{t}");
        assert!(battle_text(Lang::En, None).contains("no battle"));
    }
}
