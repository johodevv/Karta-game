//! Do'stlar: taklif havolasi, ikkala tomonga mukofot, do'stlar reytingi,
//! o'zaro hisob va o'yinchi kartochkasi.
//!
//! - Taklif: `ref_<raqam>` havolasi (yoki stol taklifidagi `join_KOD_<raqam>`).
//!   Faqat hali bironta o'yin o'ynamagan odam taklif qilingan hisoblanadi, bir marta.
//!   Ikki yangi o'yinchi bir-birini «taklif» qilib ikki marta mukofot ololmaydi.
//! - Mukofot havola bosilganda emas, o'ynagandan keyin ikkalasiga beriladi (`friend` yozuvi):
//!   birinchi o'yindan keyin `REF_FIRST`, `REF_GOAL` ta o'yindan keyin qolgani. Kalitlar bir
//!   martalik: `ref1:<do'st>`, `ref1new:<do'st>`, `ref:<do'st>`, `refnew:<do'st>`,
//!   `refstep:<taklif qilgan>:<n>`.
//! - Do'stlik taklifdan va yopiq stolda birga o'ynashdan paydo bo'ladi.
//!
//! Tanga pulga almashtirilmaydi. Miqdorlar sinov uchun, egasi bilan kelishiladi.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::bank::{day_of, pg_credit, unix_now, Bank, BankError, Store, DAY, DAY_SHIFT};
use crate::league::{League, START_RATING};
use crate::progress::level_of;

/// Taklif qilingan do'st shuncha o'yinni oxirigacha o'ynasa mukofot beriladi.
pub const REF_GOAL: i32 = 3;
/// Har bir do'st uchun ikkala tomonga, hammasi.
pub const REF_REWARD: i64 = 3_000;
/// Shundan birinchi o'yindan keyin beriladigani.
pub const REF_FIRST: i64 = 1_000;

/// Bosqich mukofoti: `n` ta do'st o'ynagach qo'shimcha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RefStep {
    pub n: i64,
    pub coins: i64,
    /// Faqat shu yo'l bilan olinadigan bezak.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<&'static str>,
}

pub static REF_STEPS: [RefStep; 4] = [
    RefStep { n: 3, coins: 5_000, item: None },
    RefStep { n: 5, coins: 10_000, item: Some("back:dost") },
    RefStep { n: 10, coins: 25_000, item: None },
    RefStep { n: 20, coins: 50_000, item: Some("table:kumush") },
];

/// Oltin a'zolik: har `GOLD_EVERY` ta o'ynagan do'st uchun `GOLD_DAYS` kun. Beradigani: oltin ramka
/// (hamma ko'radi) va kunlik sovg'a `GOLD_DAILY` barobar. O'yinda ustunlik bermaydi, sotilmaydi.
pub const GOLD_EVERY: i64 = 5;
pub const GOLD_DAYS: i32 = 30;
pub const GOLD_DAILY: i64 = 2;

/// Oltin a'zolikkacha yig'ilgan do'stlar: `🟡🟡⚪⚪⚪ 2/5`.
pub fn gold_dots(count: i64) -> String {
    let n = count.rem_euclid(GOLD_EVERY);
    format!("{}{} {n}/{GOLD_EVERY}", "🟡".repeat(n as usize), "⚪".repeat((GOLD_EVERY - n) as usize))
}

/// Bundan eski takliflar eslatilmaydi.
const IDLE_REF_MAX: i64 = 7 * DAY as i64;
/// Do'stlar ro'yxatida ko'rsatiladigan eng ko'p odam.
const MAX_FRIENDS: i64 = 50;
/// Takliflar reytingi: oxirgi necha kun va nechta odam.
pub const REF_TOP_DAYS: i64 = 30;
const REF_TOP: i64 = 20;

/// Mini App havolasidagi qiymat: `join_AB12CD`, `join_AB12CD_15`, `tour_ABCD2345_15`, `ref_15`,
/// `viloyat_15` (viloyatlar jangi), `friends` (do'stlar ekrani).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Start {
    pub join: Option<String>,
    pub tour: Option<String>,
    /// Havolani yuborgan o'yinchi.
    pub inviter: Option<i64>,
    /// Do'stlar ekrani ochilsin.
    pub friends: bool,
    /// Viloyatlar jangi ekrani ochilsin.
    pub battle: bool,
    /// Onlayn stollar ro'yxati ochilsin.
    pub online: bool,
}

impl Start {
    /// Shu havolaning `start` / `startapp` qiymati. Bo'sh havolada `None`.
    pub fn payload(&self) -> Option<String> {
        let who = self.inviter.map(|id| format!("_{id}")).unwrap_or_default();
        match (&self.join, &self.tour, self.inviter) {
            (Some(code), _, _) => Some(format!("join_{code}{who}")),
            (None, Some(id), _) => Some(format!("tour_{id}{who}")),
            (None, None, _) if self.battle => Some(format!("viloyat{who}")),
            (None, None, Some(id)) => Some(format!("ref_{id}")),
            (None, None, None) => self.friends.then(|| "friends".to_string()),
        }
    }
}

pub fn parse_start(raw: &str) -> Start {
    let id = |s: &str| s.parse::<i64>().ok().filter(|&n| n != 0);
    let pair = |s: &str| match s.split_once('_') {
        Some((a, b)) => (a.to_string(), id(b)),
        None => (s.to_string(), None),
    };
    if let Some(rest) = raw.strip_prefix("ref_") {
        return Start { inviter: id(rest), ..Start::default() };
    }
    if let Some(rest) = raw.strip_prefix("join_") {
        let (code, inviter) = pair(rest);
        return Start { join: crate::registry::normalize_code(&code), inviter, ..Start::default() };
    }
    if let Some(rest) = raw.strip_prefix("tour_") {
        let (tour, inviter) = pair(rest);
        return Start { tour: crate::tour::normalize_id(&tour), inviter, ..Start::default() };
    }
    if let Some(rest) = raw.strip_prefix("viloyat_") {
        return Start { battle: true, inviter: id(rest), ..Start::default() };
    }
    Start { friends: raw == "friends", battle: raw == "viloyat", ..Start::default() }
}

/// Hafta raqami: dushanba 00:00 (Toshkent) dan. 1970-01-01 payshanba edi.
pub fn week_of(now: u64) -> i32 {
    ((day_of(now) + 3).div_euclid(7)) as i32
}

/// Yangi haftagacha soniyalar.
pub fn week_left(now: u64) -> u64 {
    let since = (now + DAY_SHIFT + 3 * DAY) % (7 * DAY);
    7 * DAY - since
}

/// Bitta o'yinning haftalik ochkosi: odamlar bilan o'yin qimmatroq.
pub fn week_points(won: bool, online: bool) -> i32 {
    match (online, won) {
        (true, true) => 3,
        (true, false) => 1,
        (false, true) => 1,
        (false, false) => 0,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Person {
    pub id: i64,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
}

/// Meni kim taklif qilgan va mukofotgacha nechta o'yin qolgan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RefProgress {
    pub from: Person,
    pub games: i32,
    pub goal: i32,
    /// Hali olinmagan tanga va shundan keyingi o'yindan so'ng beriladigani (olingan bo'lsa 0).
    pub reward: i64,
    pub first: i64,
}

/// Do'stlar reytingidagi qator. O'zim ham shu ro'yxatda (`me`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FriendRow {
    #[serde(flatten)]
    pub who: Person,
    pub level: u32,
    /// Shu haftadagi ochko.
    pub points: i32,
    /// Mening u bilan o'yindagi g'alabalarim va uning g'alabalari.
    pub wins: i32,
    pub losses: i32,
    pub online: bool,
    pub me: bool,
}

/// Hozir ilovada turgan odam: o'yinga chaqirish ro'yxati.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OnlinePerson {
    #[serde(flatten)]
    pub who: Person,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gold: bool,
    /// Ikkala o'yindagi eng yuqori reytingi.
    pub rating: i32,
    pub league: League,
    /// Odamlar bilan o'ynayapti.
    pub busy: bool,
}

/// Eng ko'p do'st olib kelganlar (oxirgi `REF_TOP_DAYS` kun).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InviterRow {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gold: bool,
    pub count: i64,
    pub me: bool,
}

/// Havolam bilan kirgan, lekin hali yetarli o'ynamagan do'st.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PendingRef {
    #[serde(flatten)]
    pub who: Person,
    pub games: i32,
    /// Hali berilmagan mukofot.
    pub left: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FriendsView {
    pub goal: i32,
    pub reward: i64,
    pub first: i64,
    pub steps: Vec<RefStep>,
    /// Oltin a'zolik: har nechta do'stga va necha kun.
    pub gold_every: i64,
    pub gold_days: i32,
    /// Mukofoti berilgan do'stlar soni.
    pub invited: i64,
    pub pending: Vec<PendingRef>,
    pub list: Vec<FriendRow>,
    pub week_left_s: u64,
    pub inviters: Vec<InviterRow>,
    /// Meni o'yinga chaqirish mumkin.
    pub calls: bool,
}

/// O'yindan keyingi umumiy hisob.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct GameStats {
    pub games: i32,
    pub wins: i32,
    /// Ketma-ket g'alaba.
    pub streak: i32,
    pub best: i32,
    /// Shu o'yin uchun haftalik ochko.
    pub points: i32,
}

/// Taklif qilingan do'st yana bir o'yin o'ynadi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefGame {
    pub inviter: i64,
    pub games: i32,
    /// Birinchi qism hozir berildi: do'st va taklif qilganning yangi balanslari.
    pub first: Option<(i64, i64)>,
    /// Shart bajarildi: mukofotlar berildi.
    pub paid: Option<RefPaid>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefPaid {
    /// Hozir har biriga berilgan tanga (bosqichlarsiz).
    pub coins: i64,
    pub invitee_balance: i64,
    pub inviter_balance: i64,
    /// Taklif qilganning o'ynagan do'stlari soni.
    pub count: i64,
    /// Shu do'st bilan ochilgan bosqichlar.
    pub steps: Vec<RefStep>,
    /// Shu do'st bilan oltin a'zolik berildi (yoki uzaydi).
    pub gold: bool,
}

/// Stoldagi raqib haqida qisqa ma'lumot (avatari bosilganda).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerCard {
    #[serde(flatten)]
    pub who: Person,
    pub level: u32,
    pub games: i32,
    pub wins: i32,
    pub best: i32,
    pub league: crate::league::League,
    pub rating: i32,
    /// Men va u: g'alabalar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<(i32, i32)>,
}

#[derive(Clone, Debug)]
pub(crate) struct MemRef {
    inviter: i64,
    games: i32,
    first: bool,
    paid: bool,
    paid_at: i64,
    at: i64,
    nudged: Option<i64>,
}

/// Mukofotning hali berilmagan qismi.
fn left(first: bool) -> i64 {
    REF_REWARD - if first { REF_FIRST } else { 0 }
}

/// Havola bilan kirib, hali o'ynamagan do'stlar: taklif qilganga bitta eslatma.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdleRefs {
    pub inviter: i64,
    pub lang: Option<String>,
    pub names: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MemPair {
    a_wins: i32,
    b_wins: i32,
    last: i64,
}

/// Haftalik ro'yxat: (ism, ochko) va so'ragan odamning (o'rni, ochkosi).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WeekTop {
    pub rows: Vec<(String, i32)>,
    pub me: Option<(i64, i32)>,
}

#[derive(Default)]
pub(crate) struct MemFriends {
    refs: HashMap<i64, MemRef>,
    pairs: HashMap<(i64, i64), MemPair>,
    week: HashMap<(i64, i32), i32>,
    stats: HashMap<i64, GameStats>,
    pub(crate) no_calls: HashSet<i64>,
}

impl MemFriends {
    /// Taklif bilan kelganlar va mukofoti berilganlar soni.
    pub(crate) fn invited(&self) -> (i64, i64) {
        (self.refs.len() as i64, self.refs.values().filter(|r| r.paid).count() as i64)
    }

    /// Oxirigacha o'ynagan o'yinlari.
    pub(crate) fn games(&self, player: i64) -> i32 {
        self.stats.get(&player).map_or(0, |s| s.games)
    }
}

fn key(a: i64, b: i64) -> (i64, i64) {
    (a.min(b), a.max(b))
}

/// Hisobni `me` tomonidan ko'rish.
fn side(me: i64, other: i64, a_wins: i32, b_wins: i32) -> (i32, i32) {
    if me < other {
        (a_wins, b_wins)
    } else {
        (b_wins, a_wins)
    }
}

type FriendSql = (i64, String, Option<String>, i64, i32, i32, i32);

impl Bank {
    pub async fn person(&self, id: i64) -> Result<Option<Person>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                Ok(m.players.get(&id).map(|p| Person { id, name: p.name.clone(), photo: p.photo.clone() }))
            }
            Store::Pg(pool) => {
                let row: Option<(String, Option<String>)> =
                    sqlx::query_as("select name, photo from players where id = $1")
                        .bind(id)
                        .fetch_optional(pool)
                        .await?;
                Ok(row.map(|(name, photo)| Person { id, name, photo }))
            }
        }
    }

    /// Xabar yuborish uchun: o'yinchi tili va chaqiruvga ruxsati.
    pub async fn contact(&self, id: i64) -> Result<Option<(Option<String>, bool)>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                Ok(m.players.get(&id).map(|p| (p.lang.clone(), !m.friends.no_calls.contains(&id))))
            }
            Store::Pg(pool) => Ok(sqlx::query_as("select lang, calls from players where id = $1")
                .bind(id)
                .fetch_optional(pool)
                .await?),
        }
    }

    pub async fn set_calls(&self, id: i64, on: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if on {
                    m.friends.no_calls.remove(&id);
                } else {
                    m.friends.no_calls.insert(id);
                }
            }
            Store::Pg(pool) => {
                sqlx::query("update players set calls = $2 where id = $1").bind(id).bind(on).execute(pool).await?;
            }
        }
        Ok(())
    }

    /// Havola orqali kirish: do'st bo'lishadi; hali o'ynamagan bo'lsa taklif ham yoziladi.
    /// Qaytadi: yangi taklif yozildimi.
    pub async fn refer(&self, invitee: i64, inviter: i64) -> Result<bool, BankError> {
        if invitee == inviter {
            return Ok(false);
        }
        let (a, b) = key(invitee, inviter);
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if !m.players.contains_key(&inviter) || !m.players.contains_key(&invitee) {
                    return Ok(false);
                }
                let at = unix_now();
                m.friends.pairs.entry((a, b)).or_insert(MemPair { last: at, ..MemPair::default() });
                let played = m.friends.stats.get(&invitee).is_some_and(|s| s.games > 0);
                let back = m.friends.refs.get(&inviter).is_some_and(|r| r.inviter == invitee);
                if played || back || m.friends.refs.contains_key(&invitee) {
                    return Ok(false);
                }
                m.friends.refs.insert(
                    invitee,
                    MemRef { inviter, games: 0, first: false, paid: false, paid_at: 0, at, nudged: None },
                );
                Ok(true)
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let known: Option<i64> = sqlx::query_scalar("select id from players where id = $1")
                    .bind(inviter)
                    .fetch_optional(&mut *tx)
                    .await?;
                if known.is_none() {
                    return Ok(false);
                }
                sqlx::query("insert into friends (a, b) values ($1, $2) on conflict do nothing")
                    .bind(a)
                    .bind(b)
                    .execute(&mut *tx)
                    .await?;
                let fresh = sqlx::query_scalar::<_, i64>(
                    "insert into referrals (invitee, inviter)
                     select $1, $2 from players p where p.id = $1 and p.games = 0
                        and not exists (select 1 from referrals r where r.invitee = $2 and r.inviter = $1)
                     on conflict do nothing returning invitee",
                )
                .bind(invitee)
                .bind(inviter)
                .fetch_optional(&mut *tx)
                .await?
                .is_some();
                tx.commit().await?;
                Ok(fresh)
            }
        }
    }

    /// Havolam bilan kelib, shartni bajargan do'stlar soni.
    pub async fn ref_count(&self, inviter: i64) -> Result<i64, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                Ok(m.friends.refs.values().filter(|r| r.inviter == inviter && r.paid).count() as i64)
            }
            Store::Pg(pool) => {
                Ok(sqlx::query_scalar("select count(*) from referrals where inviter = $1 and rewarded_at is not null")
                    .bind(inviter)
                    .fetch_one(pool)
                    .await?)
            }
        }
    }

    /// Mukofoti hali berilmagan taklif (men — taklif qilingan odam).
    pub async fn my_ref(&self, invitee: i64) -> Result<Option<RefProgress>, BankError> {
        let row: Option<(i64, i32, bool)> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                m.friends.refs.get(&invitee).filter(|r| !r.paid).map(|r| (r.inviter, r.games, r.first))
            }
            Store::Pg(pool) => {
                sqlx::query_as(
                    "select inviter, games, first_at is not null from referrals
                     where invitee = $1 and rewarded_at is null",
                )
                .bind(invitee)
                .fetch_optional(pool)
                .await?
            }
        };
        let Some((inviter, games, first)) = row else { return Ok(None) };
        Ok(self.person(inviter).await?.map(|from| RefProgress {
            from,
            games,
            goal: REF_GOAL,
            reward: left(first),
            first: if first { 0 } else { REF_FIRST },
        }))
    }

    /// Taklif qilingan do'st bitta o'yinni oxirigacha o'ynadi. Birinchisidan keyin ikkala tomonga
    /// `REF_FIRST`, shart bajarilsa qolgani va taklif qilganga bosqich mukofotlari beriladi.
    /// Bosqichli mukofotdan oldin 1–2 o'yin o'ynab qo'yganlar birinchi qismni keyingi o'yinda oladi.
    pub async fn ref_game(&self, invitee: i64) -> Result<Option<RefGame>, BankError> {
        let (give, take) = (format!("ref:{invitee}"), format!("refnew:{invitee}"));
        let (give1, take1) = (format!("ref1:{invitee}"), format!("ref1new:{invitee}"));
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let Some(r) = m.friends.refs.get_mut(&invitee).filter(|r| !r.paid) else { return Ok(None) };
                r.games += 1;
                let (inviter, games) = (r.inviter, r.games);
                let had = std::mem::replace(&mut r.first, true);
                if games < REF_GOAL {
                    if had {
                        return Ok(Some(RefGame { inviter, games, first: None, paid: None }));
                    }
                    m.credit(&take1, "friend", Some(invitee), REF_FIRST, None)?;
                    m.credit(&give1, "friend", Some(inviter), REF_FIRST, None)?;
                    let first = Some((m.balances_of(invitee), m.balances_of(inviter)));
                    return Ok(Some(RefGame { inviter, games, first, paid: None }));
                }
                r.paid = true;
                r.paid_at = unix_now();
                let coins = left(had);
                m.credit(&take, "friend", Some(invitee), coins, None)?;
                m.credit(&give, "friend", Some(inviter), coins, None)?;
                let count = m.friends.refs.values().filter(|r| r.inviter == inviter && r.paid).count() as i64;
                let mut steps = Vec::new();
                for s in REF_STEPS.iter().filter(|s| s.n <= count) {
                    let k = format!("refstep:{inviter}:{}", s.n);
                    if m.credit(&k, "friend", Some(inviter), s.coins, None)?.is_some() {
                        if let Some(item) = s.item {
                            m.progress.items.insert((inviter, item.to_string()));
                        }
                        steps.push(*s);
                    }
                }
                let gold = count % GOLD_EVERY == 0;
                if let Some(p) = m.players.get_mut(&inviter).filter(|_| gold) {
                    p.gold_until = p.gold_until.max(unix_now()) + i64::from(GOLD_DAYS) * 86_400;
                }
                let paid = RefPaid {
                    coins,
                    invitee_balance: m.balances_of(invitee),
                    inviter_balance: m.balances_of(inviter),
                    count,
                    steps,
                    gold,
                };
                Ok(Some(RefGame { inviter, games, first: None, paid: Some(paid) }))
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let row: Option<(i64, i32, bool)> = sqlx::query_as(
                    "update referrals set games = games + 1 where invitee = $1 and rewarded_at is null
                     returning inviter, games, first_at is not null",
                )
                .bind(invitee)
                .fetch_optional(&mut *tx)
                .await?;
                let Some((inviter, games, had)) = row else { return Ok(None) };
                if games < REF_GOAL && had {
                    tx.commit().await?;
                    return Ok(Some(RefGame { inviter, games, first: None, paid: None }));
                }
                // Ikki do'st bir vaqtda shartni bajarsa bosqich hisobi adashmasin: hamyonlar navbat bilan.
                let mut ids = [invitee, inviter];
                ids.sort_unstable();
                sqlx::query("select 1 from wallets where player_id = any($1) order by player_id for update")
                    .bind(&ids[..])
                    .execute(&mut *tx)
                    .await?;
                let balance = "select balance from wallets where player_id = $1";
                sqlx::query("update referrals set first_at = coalesce(first_at, now()) where invitee = $1")
                    .bind(invitee)
                    .execute(&mut *tx)
                    .await?;
                if games < REF_GOAL {
                    pg_credit(&mut tx, &take1, "friend", Some(invitee), REF_FIRST, None).await?;
                    pg_credit(&mut tx, &give1, "friend", Some(inviter), REF_FIRST, None).await?;
                    let new = sqlx::query_scalar(balance).bind(invitee).fetch_one(&mut *tx).await?;
                    let old = sqlx::query_scalar(balance).bind(inviter).fetch_one(&mut *tx).await?;
                    tx.commit().await?;
                    return Ok(Some(RefGame { inviter, games, first: Some((new, old)), paid: None }));
                }
                sqlx::query("update referrals set rewarded_at = now() where invitee = $1")
                    .bind(invitee)
                    .execute(&mut *tx)
                    .await?;
                let coins = left(had);
                pg_credit(&mut tx, &take, "friend", Some(invitee), coins, None).await?;
                pg_credit(&mut tx, &give, "friend", Some(inviter), coins, None).await?;
                let count: i64 =
                    sqlx::query_scalar("select count(*) from referrals where inviter = $1 and rewarded_at is not null")
                        .bind(inviter)
                        .fetch_one(&mut *tx)
                        .await?;
                let mut steps = Vec::new();
                for s in REF_STEPS.iter().filter(|s| s.n <= count) {
                    let k = format!("refstep:{inviter}:{}", s.n);
                    if pg_credit(&mut tx, &k, "friend", Some(inviter), s.coins, None).await?.is_some() {
                        if let Some(item) = s.item {
                            sqlx::query("insert into items (player_id, item) values ($1, $2) on conflict do nothing")
                                .bind(inviter)
                                .bind(item)
                                .execute(&mut *tx)
                                .await?;
                        }
                        steps.push(*s);
                    }
                }
                let gold = count % GOLD_EVERY == 0;
                if gold {
                    sqlx::query(
                        "update players set gold_until = greatest(gold_until, now()) + make_interval(days => $2) where id = $1",
                    )
                    .bind(inviter)
                    .bind(GOLD_DAYS)
                    .execute(&mut *tx)
                    .await?;
                }
                let invitee_balance = sqlx::query_scalar(balance).bind(invitee).fetch_one(&mut *tx).await?;
                let inviter_balance = sqlx::query_scalar(balance).bind(inviter).fetch_one(&mut *tx).await?;
                tx.commit().await?;
                let paid = RefPaid { coins, invitee_balance, inviter_balance, count, steps, gold };
                Ok(Some(RefGame { inviter, games, first: None, paid: Some(paid) }))
            }
        }
    }

    /// Havola bilan kirganiga `wait` soniya bo'lgan, lekin hali o'ynamagan do'stlar. Har bir do'st bir marta
    /// qaytadi (darhol belgilanadi), bitta taklif qilganga esa `gap` soniyada ko'pi bilan bitta eslatma.
    /// `busy`: hozir ilovada turganlar, ularga keyinroq. «Menga yozmang» degan va botni to'xtatganlar o'tkaziladi.
    pub async fn claim_idle_refs(&self, wait: i64, gap: i64, busy: &[i64]) -> Result<Vec<IdleRefs>, BankError> {
        let rows: Vec<(i64, Option<String>, String)> = match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let now = unix_now();
                let told: HashSet<i64> = (m.friends.refs.values())
                    .filter(|r| r.nudged.is_some_and(|t| t > now - gap))
                    .map(|r| r.inviter)
                    .collect();
                let mut due: Vec<(i64, i64)> = (m.friends.refs.iter())
                    .filter(|(id, r)| {
                        r.nudged.is_none()
                            && r.games == 0
                            && !r.paid
                            && m.friends.games(**id) == 0
                            && r.at <= now - wait
                            && r.at > now - IDLE_REF_MAX
                            && !busy.contains(&r.inviter)
                            && !told.contains(&r.inviter)
                            && !m
                                .letters
                                .get(&r.inviter)
                                .is_some_and(|l| l.silent(m.players.get(&r.inviter).map_or(0, |p| p.seen), now))
                    })
                    .map(|(id, r)| (r.inviter, *id))
                    .collect();
                due.sort_unstable();
                for (_, id) in &due {
                    if let Some(r) = m.friends.refs.get_mut(id) {
                        r.nudged = Some(now);
                    }
                }
                due.iter()
                    .filter_map(|(a, b)| Some((*a, m.players.get(a)?.lang.clone(), m.players.get(b)?.name.clone())))
                    .collect()
            }
            Store::Pg(pool) => {
                sqlx::query_as(
                    "with due as (
                        select r.invitee from referrals r
                          join players i on i.id = r.inviter
                          join players p on p.id = r.invitee
                         where r.nudged_at is null and r.games = 0 and r.rewarded_at is null and p.games = 0
                           and r.created_at <= now() - make_interval(secs => $1)
                           and r.created_at > now() - make_interval(secs => $2)
                           and i.ai_letters
                           and (i.ai_letter_at is null or i.ai_letter_at < now() - make_interval(secs => $6)
                                and not (i.ai_letter_n >= $3 and i.last_seen <= i.ai_letter_at))
                           and not (r.inviter = any($4))
                           and not exists (select 1 from referrals o
                                where o.inviter = r.inviter and o.nudged_at > now() - make_interval(secs => $5))),
                     done as (
                        update referrals r set nudged_at = now() from due
                         where r.invitee = due.invitee and r.nudged_at is null returning r.invitee, r.inviter)
                     select d.inviter, i.lang, p.name from done d
                       join players i on i.id = d.inviter join players p on p.id = d.invitee
                      order by d.inviter, d.invitee",
                )
                .bind(wait as f64)
                .bind(IDLE_REF_MAX as f64)
                .bind(crate::inviter::BLOCKED)
                .bind(busy)
                .bind(gap as f64)
                .bind(crate::inviter::QUIET as f64)
                .fetch_all(pool)
                .await?
            }
        };
        let mut out: Vec<IdleRefs> = Vec::new();
        for (inviter, lang, name) in rows {
            match out.last_mut() {
                Some(l) if l.inviter == inviter => l.names.push(name),
                _ => out.push(IdleRefs { inviter, lang, names: vec![name] }),
            }
        }
        Ok(out)
    }

    /// Tugagan o'yin: umumiy hisob, ketma-ket g'alaba va haftalik ochko.
    pub async fn game_stats(&self, player: i64, won: bool, online: bool, now: u64) -> Result<GameStats, BankError> {
        let points = week_points(won, online);
        let week = week_of(now);
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                *m.friends.week.entry((player, week)).or_default() += points;
                let s = m.friends.stats.entry(player).or_default();
                s.games += 1;
                s.wins += i32::from(won);
                s.streak = if won { s.streak + 1 } else { 0 };
                s.best = s.best.max(s.streak);
                s.points = points;
                Ok(*s)
            }
            Store::Pg(pool) => {
                let row: Option<(i32, i32, i32, i32)> = sqlx::query_as(
                    "update players set games = games + 1, wins = wins + $2::int,
                        streak = case when $2 = 1 then streak + 1 else 0 end,
                        best_streak = greatest(best_streak, case when $2 = 1 then streak + 1 else 0 end)
                     where id = $1 returning games, wins, streak, best_streak",
                )
                .bind(player)
                .bind(i32::from(won))
                .fetch_optional(pool)
                .await?;
                let (games, wins, streak, best) = row.ok_or(BankError::NotFound)?;
                if points > 0 {
                    sqlx::query(
                        "insert into week_points as w (player_id, week, points) values ($1, $2, $3)
                         on conflict (player_id, week) do update set points = w.points + excluded.points",
                    )
                    .bind(player)
                    .bind(week)
                    .bind(points)
                    .execute(pool)
                    .await?;
                }
                Ok(GameStats { games, wins, streak, best, points })
            }
        }
    }

    /// Ikki odam o'rtasidagi o'yin natijasi. `befriend`: yopiq stolda o'ynashdi, demak tanish.
    /// Qaytadi: `a` va `b` ning g'alabalari (do'st bo'lmasalar `None`).
    pub async fn pair_game(
        &self,
        a: i64,
        b: i64,
        winner: Option<i64>,
        befriend: bool,
    ) -> Result<Option<(i32, i32)>, BankError> {
        if a == b {
            return Ok(None);
        }
        let (x, y) = key(a, b);
        let (dx, dy) = (i32::from(winner == Some(x)), i32::from(winner == Some(y)));
        let row: Option<(i32, i32)> = match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if befriend {
                    m.friends.pairs.entry((x, y)).or_default();
                }
                let at = unix_now();
                m.friends.pairs.get_mut(&(x, y)).map(|p| {
                    p.a_wins += dx;
                    p.b_wins += dy;
                    p.last = at;
                    (p.a_wins, p.b_wins)
                })
            }
            Store::Pg(pool) => {
                let sql = if befriend {
                    "insert into friends as f (a, b, a_wins, b_wins) values ($1, $2, $3, $4)
                     on conflict (a, b) do update set a_wins = f.a_wins + excluded.a_wins,
                        b_wins = f.b_wins + excluded.b_wins, last_at = now()
                     returning a_wins, b_wins"
                } else {
                    "update friends set a_wins = a_wins + $3, b_wins = b_wins + $4, last_at = now()
                     where a = $1 and b = $2 returning a_wins, b_wins"
                };
                sqlx::query_as(sql).bind(x).bind(y).bind(dx).bind(dy).fetch_optional(pool).await?
            }
        };
        Ok(row.map(|(p, q)| side(a, b, p, q)))
    }

    /// O'zaro hisob (mening g'alabalarim, uning g'alabalari). Do'st bo'lmasalar `None`.
    pub async fn pair_score(&self, me: i64, other: i64) -> Result<Option<(i32, i32)>, BankError> {
        let (x, y) = key(me, other);
        let row: Option<(i32, i32)> = match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").friends.pairs.get(&(x, y)).map(|p| (p.a_wins, p.b_wins)),
            Store::Pg(pool) => {
                sqlx::query_as("select a_wins, b_wins from friends where a = $1 and b = $2")
                    .bind(x)
                    .bind(y)
                    .fetch_optional(pool)
                    .await?
            }
        };
        Ok(row.map(|(p, q)| side(me, other, p, q)))
    }

    /// Do'stlar ekrani. `online` ni server o'zi to'ldiradi.
    pub async fn friends(&self, me: i64, now: u64) -> Result<FriendsView, BankError> {
        let week = week_of(now);
        let (rows, pending, invited, calls): (Vec<FriendSql>, Vec<PendingRef>, i64, bool) = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let row = |id: i64, pair: MemPair| {
                    let p = &m.players[&id];
                    let (w, l) = if id == me { (0, 0) } else { side(me, id, pair.a_wins, pair.b_wins) };
                    let xp = m.progress.xp.get(&id).copied().unwrap_or(0);
                    let points = m.friends.week.get(&(id, week)).copied().unwrap_or(0);
                    (id, p.name.clone(), p.photo.clone(), xp, points, w, l)
                };
                let mut near: Vec<(i64, MemPair)> = m
                    .friends
                    .pairs
                    .iter()
                    .filter(|(k, _)| k.0 == me || k.1 == me)
                    .map(|(k, p)| (if k.0 == me { k.1 } else { k.0 }, *p))
                    .filter(|(id, _)| m.players.contains_key(id))
                    .collect();
                near.sort_by_key(|(id, p)| (-p.last, *id));
                near.truncate(MAX_FRIENDS as usize);
                let mut rows: Vec<FriendSql> = near.into_iter().map(|(id, p)| row(id, p)).collect();
                if m.players.contains_key(&me) {
                    rows.push(row(me, MemPair::default()));
                }
                let mine = m.friends.refs.iter().filter(|(_, r)| r.inviter == me);
                let mut pending: Vec<PendingRef> = mine
                    .clone()
                    .filter(|(_, r)| !r.paid)
                    .filter_map(|(id, r)| {
                        let p = m.players.get(id)?;
                        let who = Person { id: *id, name: p.name.clone(), photo: p.photo.clone() };
                        Some(PendingRef { who, games: r.games, left: left(r.first) })
                    })
                    .collect();
                pending.sort_by_key(|p| (-p.games, p.who.id));
                pending.truncate(10);
                let invited = mine.filter(|(_, r)| r.paid).count() as i64;
                (rows, pending, invited, !m.friends.no_calls.contains(&me))
            }
            Store::Pg(pool) => {
                let rows: Vec<FriendSql> = sqlx::query_as(
                    "with near as (
                        select case when a = $1 then b else a end as id,
                               case when a = $1 then a_wins else b_wins end as w,
                               case when a = $1 then b_wins else a_wins end as l
                        from friends where a = $1 or b = $1 order by last_at desc limit $3)
                     select p.id, p.name, p.photo, p.xp, coalesce(k.points, 0), n.w, n.l
                       from (select id, w, l from near union all select $1::bigint, 0, 0) n
                       join players p on p.id = n.id
                       left join week_points k on k.player_id = p.id and k.week = $2",
                )
                .bind(me)
                .bind(week)
                .bind(MAX_FRIENDS)
                .fetch_all(pool)
                .await?;
                let wait: Vec<(i64, String, Option<String>, i32, bool)> = sqlx::query_as(
                    "select p.id, p.name, p.photo, r.games, r.first_at is not null
                       from referrals r join players p on p.id = r.invitee
                     where r.inviter = $1 and r.rewarded_at is null order by r.games desc, r.created_at desc limit 10",
                )
                .bind(me)
                .fetch_all(pool)
                .await?;
                let pending = wait
                    .into_iter()
                    .map(|(id, name, photo, games, first)| PendingRef {
                        who: Person { id, name, photo },
                        games,
                        left: left(first),
                    })
                    .collect();
                let invited: i64 =
                    sqlx::query_scalar("select count(*) from referrals where inviter = $1 and rewarded_at is not null")
                        .bind(me)
                        .fetch_one(pool)
                        .await?;
                let calls: Option<bool> =
                    sqlx::query_scalar("select calls from players where id = $1").bind(me).fetch_optional(pool).await?;
                (rows, pending, invited, calls.unwrap_or(true))
            }
        };
        let mut list: Vec<FriendRow> = rows
            .into_iter()
            .map(|(id, name, photo, xp, points, wins, losses)| FriendRow {
                who: Person { id, name, photo },
                level: level_of(xp),
                points,
                wins,
                losses,
                online: false,
                me: id == me,
            })
            .collect();
        list.sort_by(|a, b| b.points.cmp(&a.points).then(b.level.cmp(&a.level)).then(a.who.name.cmp(&b.who.name)));
        Ok(FriendsView {
            goal: REF_GOAL,
            reward: REF_REWARD,
            first: REF_FIRST,
            steps: REF_STEPS.to_vec(),
            gold_every: GOLD_EVERY,
            gold_days: GOLD_DAYS,
            invited,
            pending,
            list,
            week_left_s: week_left(now),
            inviters: self.top_inviters(me, REF_TOP, now).await?,
            calls,
        })
    }

    /// Oxirgi kunlarda eng ko'p do'st olib kelganlar. Faqat o'ynagan do'stlar hisoblanadi.
    pub async fn top_inviters(&self, me: i64, limit: i64, now: u64) -> Result<Vec<InviterRow>, BankError> {
        type Row = (i64, String, Option<String>, bool, i64);
        let since = now as i64 - REF_TOP_DAYS * 86_400;
        let rows: Vec<Row> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut n: HashMap<i64, i64> = HashMap::new();
                for r in m.friends.refs.values().filter(|r| r.paid && r.paid_at > since) {
                    *n.entry(r.inviter).or_default() += 1;
                }
                let mut v: Vec<Row> = n
                    .into_iter()
                    .filter_map(|(id, count)| {
                        let p = m.players.get(&id)?;
                        Some((id, p.name.clone(), p.photo.clone(), p.gold_until > now as i64, count))
                    })
                    .collect();
                v.sort_by_key(|r| (-r.4, r.0));
                v.truncate(limit as usize);
                v
            }
            Store::Pg(pool) => {
                sqlx::query_as(
                    "select p.id, p.name, p.photo, coalesce(p.gold_until > now(), false), r.n
                       from (select inviter, count(*) as n from referrals
                              where rewarded_at > to_timestamp($1::bigint)
                              group by inviter order by n desc, inviter limit $2) r
                       join players p on p.id = r.inviter order by r.n desc, p.id",
                )
                .bind(since)
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
        };
        let row = |(id, name, photo, gold, count)| InviterRow { name, photo, gold, count, me: id == me };
        Ok(rows.into_iter().map(row).collect())
    }

    /// Chaqirish mumkin bo'lgan odamlar: reytingi balandlari oldinda. Chaqiruvni o'chirganlar ko'rinmaydi.
    pub async fn people(&self, ids: &[i64], limit: i64, now: u64) -> Result<Vec<OnlinePerson>, BankError> {
        type Row = (i64, String, Option<String>, bool, i32);
        let season = crate::league::season_at(now).0;
        let rows: Vec<Row> =
            match &self.store {
                Store::Memory(m) => {
                    let m = m.lock().expect("qulf");
                    let mut v: Vec<Row> = ids
                        .iter()
                        .filter(|id| !m.friends.no_calls.contains(id))
                        .filter_map(|id| {
                            let p = m.players.get(id)?;
                            let mine =
                                m.league.ratings.iter().filter(|((who, _, s), r)| who == id && *s == season && r.2 > 0);
                            let best = mine.map(|(_, r)| r.0).max().unwrap_or(START_RATING);
                            Some((*id, p.name.clone(), p.photo.clone(), p.gold_until > now as i64, best))
                        })
                        .collect();
                    v.sort_by_key(|r| (-r.4, r.0));
                    v.truncate(limit as usize);
                    v
                }
                Store::Pg(pool) => sqlx::query_as(
                    "select p.id, p.name, p.photo, coalesce(p.gold_until > now(), false), coalesce(max(r.rating), $3)
                       from players p left join ratings r on r.player_id = p.id and r.season = $2 and r.games > 0
                      where p.id = any($1) and p.calls
                      group by p.id order by 5 desc, p.id limit $4",
                )
                .bind(ids)
                .bind(season)
                .bind(START_RATING)
                .bind(limit)
                .fetch_all(pool)
                .await?,
            };
        let row = |(id, name, photo, gold, rating)| OnlinePerson {
            who: Person { id, name, photo },
            gold,
            rating,
            league: League::of(rating),
            busy: false,
        };
        Ok(rows.into_iter().map(row).collect())
    }

    /// Haftaning eng kuchlilari (botdagi `/top`): ismi va ochkosi, so'ragan odamning o'rni.
    pub async fn week_top(&self, me: i64, limit: i64, now: u64) -> Result<WeekTop, BankError> {
        let week = week_of(now);
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut all: Vec<(i32, i64)> = m
                    .friends
                    .week
                    .iter()
                    .filter(|((_, w), p)| *w == week && **p > 0)
                    .map(|((id, _), p)| (*p, *id))
                    .collect();
                all.sort_by_key(|(points, id)| (-points, *id));
                let me = all.iter().position(|(_, id)| *id == me).map(|i| (i as i64 + 1, all[i].0));
                let rows = all
                    .iter()
                    .take(limit as usize)
                    .filter_map(|(points, id)| Some((m.players.get(id)?.name.clone(), *points)))
                    .collect();
                Ok(WeekTop { rows, me })
            }
            Store::Pg(pool) => {
                let rows: Vec<(String, i32)> = sqlx::query_as(
                    "select p.name, k.points from week_points k join players p on p.id = k.player_id
                     where k.week = $1 and k.points > 0 order by k.points desc, k.player_id limit $2",
                )
                .bind(week)
                .bind(limit)
                .fetch_all(pool)
                .await?;
                let me: Option<(i64, i32)> = sqlx::query_as(
                    "select (select count(*) + 1 from week_points o where o.week = k.week
                               and (o.points > k.points or (o.points = k.points and o.player_id < k.player_id))), k.points
                     from week_points k where k.player_id = $1 and k.week = $2 and k.points > 0",
                )
                .bind(me)
                .bind(week)
                .fetch_optional(pool)
                .await?;
                Ok(WeekTop { rows, me })
            }
        }
    }

    /// Stoldagi raqib kartochkasi: `viewer` ko'rmoqda.
    pub async fn player_card(
        &self,
        id: i64,
        viewer: i64,
        game: &str,
        season: i32,
    ) -> Result<Option<PlayerCard>, BankError> {
        let Some(who) = self.person(id).await? else { return Ok(None) };
        let (xp, games, wins, best) = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let s = m.friends.stats.get(&id).copied().unwrap_or_default();
                (m.progress.xp.get(&id).copied().unwrap_or(0), s.games, s.wins, s.best)
            }
            Store::Pg(pool) => {
                sqlx::query_as::<_, (i64, i32, i32, i32)>(
                    "select xp, games, wins, best_streak from players where id = $1",
                )
                .bind(id)
                .fetch_one(pool)
                .await?
            }
        };
        let board = self.my_rating(id, game, season).await?;
        Ok(Some(PlayerCard {
            who,
            level: level_of(xp),
            games,
            wins,
            best,
            league: board.league,
            rating: board.rating,
            score: self.pair_score(viewer, id).await?,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_links() {
        let j = |s: &str| parse_start(s);
        assert_eq!(j("ref_15"), Start { inviter: Some(15), ..Start::default() });
        assert_eq!(j("ref_-3").inviter, Some(-3), "sinov hisoblari manfiy");
        assert_eq!(j("join_ab23cd"), Start { join: Some("AB23CD".into()), ..Start::default() });
        assert_eq!(j("join_AB23CD_77"), Start { join: Some("AB23CD".into()), inviter: Some(77), ..Start::default() });
        assert_eq!(
            j("tour_abcd2345_77"),
            Start { tour: Some("ABCD2345".into()), inviter: Some(77), ..Start::default() }
        );
        for bad in ["", "ref_", "ref_x", "ref_0", "join_", "hello", "join_x_5x"] {
            assert_eq!(j(bad), Start::default(), "{bad}");
        }
        assert!(j("friends").friends);
        for good in ["ref_15", "join_AB23CD", "join_AB23CD_77", "tour_ABCD2345", "tour_ABCD2345_-3", "friends"] {
            assert_eq!(j(good).payload().as_deref(), Some(good), "havola o'zi bilan bir xil");
        }
        assert_eq!(Start::default().payload(), None);
    }

    #[test]
    fn weeks_start_on_tashkent_monday() {
        // 2026-12-21 dushanba 00:00 Toshkent = 2026-12-20 19:00 UTC.
        let monday = 1_797_811_200 - 5 * 3_600;
        assert_eq!(week_of(monday), week_of(monday - 1) + 1);
        assert_eq!(week_of(monday), week_of(monday + 7 * DAY - 1));
        assert_eq!((week_left(monday), week_left(monday - 60)), (7 * DAY, 60));
    }

    #[test]
    fn online_games_are_worth_more() {
        assert_eq!(
            (week_points(true, true), week_points(false, true), week_points(true, false), week_points(false, false)),
            (3, 1, 1, 0)
        );
    }

    #[test]
    fn steps_use_items_nobody_can_buy() {
        for s in &REF_STEPS {
            if let Some(i) = s.item {
                assert!(crate::progress::find(i).is_some_and(|c| c.price.is_none() && !c.free), "{i}");
            }
        }
        assert!(REF_STEPS.windows(2).all(|w| w[0].n < w[1].n && w[0].coins < w[1].coins));
    }
}
