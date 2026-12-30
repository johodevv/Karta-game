//! Tanga daftari (TZ K09, K16, 18-bo'lim).
//!
//! Qoidalar:
//! - Balans faqat daftar yozuvi bilan o'zgaradi. Har yozuvning takrorlanmas
//!   kaliti bor, shuning uchun bir sabab uchun tanga ikki marta yozilmaydi.
//! - Tikish o'yinchi stolga o'tirganda muzlatiladi (escrow). O'yin tugaganda
//!   g'olib(lar) bankni oladi, komissiya chegiriladi. Stol yopilsa yoki o'yin
//!   bo'lmasa muzlatilgan tanga qaytadi.
//! - Tanga haqiqiy pulga yoki Stars'ga qaytarilmaydi.
//!
//! Ikki xil saqlash bor: PostgreSQL (ishchi server) va xotira (testlar,
//! bazasiz mahalliy ishga tushirish). Ikkalasi bir xil qoidalar bilan ishlaydi.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rand::RngExt;
use serde::Serialize;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgConnection, PgPool};

use crate::auth::PlayerInfo;
use crate::protocol::{ApiError, ErrorCode};

/// Birinchi kirish bonusi (K09). Sinov miqdori, TZ 8-bo'lim.
pub const WELCOME_BONUS: i64 = 5_000;
/// Kunlik sovg'a. Sinov miqdori, TZ 18-bo'lim «Agent maslahatlari» 4.
/// Eski bir xil kunlik sovg‘a; endi 30 kunlik kalendar (`progress::CALENDAR`) ishlatiladi.
pub const DAILY_BONUS: i64 = 500;
/// Bankdan server oladigan ulush, foizda (TZ 18-bo'lim, «Tikishli stollar»).
pub const COMMISSION_PERCENT: i64 = 5;
/// Tikish qatorlari.
/// Tanga yaratadigan yozuvlar: bonuslar va obuna vazifalari.
/// `gift`: ega admin paneldan bergan tanga. `friend`: do'st taklif qilish mukofoti.
/// `icon`: o'yin belgisini telefon ekraniga qo'ygani uchun. `battle`: viloyatlar jangi sovrini.
/// `visit`: Instagram sahifasini ochgani uchun. `house`: v=44 gacha AI raqib server hisobidan o'ynagan
/// (tikishi minus yutug'i). Endi AI admin hamyonidan o'ynaydi: `ai_stake`, `ai_gain`, ular tanga yaratmaydi.
pub const MINTED: [&str; 13] = [
    "welcome", "daily", "task", "season", "prize", "level", "quest", "gift", "friend", "icon", "battle", "visit",
    "house",
];
/// Taqsimotda AI raqiblar shu raqam bilan yuradi: haqiqiy o'yinchi emas, hamyoni yo'q.
pub const HOUSE: i64 = 0;
/// AI tikishi `escrows`da shu bit qo'shilgan o'yin raqami bilan turadi: AI ortidagi admin o'sha stolda
/// o'zi ham o'ynashi mumkin, bitta odamga esa bitta o'yinda bitta tikish yoziladi.
const AI_ROUND: u32 = 1 << 30;
/// Ega bir martada beradigan eng ko'p tanga.
pub const MAX_GIFT: i64 = 1_000_000_000;
pub const STAKES: [u32; 13] = [
    100,
    500,
    1_000,
    5_000,
    10_000,
    50_000,
    100_000,
    500_000,
    1_000_000,
    5_000_000,
    10_000_000,
    50_000_000,
    100_000_000,
];
pub(crate) const DAY: u64 = 86_400;
/// Kun Toshkent vaqti (UTC+5) bilan 00:00 da almashadi.
pub(crate) const DAY_SHIFT: u64 = 5 * 3_600;

/// Migratsiyalar. Server oldingi versiyaga qaytarilsa, bazada u bilmaydigan (yangiroq) migratsiya
/// turadi: bu xato emas, chunki migratsiyalarimiz faqat qo'shadi.
fn migrator() -> sqlx::migrate::Migrator {
    let mut m = sqlx::migrate!("./migrations");
    m.set_ignore_missing(true);
    m
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Wallet {
    pub balance: i64,
    /// Navbatdagi kunlik sovg'a (30 kunlik kalendardagi kun bo'yicha).
    pub daily_amount: i64,
    /// Kalendardagi navbatdagi kun, 1–30. Kun o'tkazib yuborilsa hisob to'xtab turadi.
    pub daily_day: u32,
    /// Kalendar: har kunning tangasi (30 ta). 30-kuni bezak ham beriladi.
    pub calendar: &'static [i64],
    /// Kunlik sovg'ani hozir olish mumkinmi.
    pub daily_ready: bool,
    /// Keyingi kunlik sovg'agacha qolgan soniya (UTC yarim tun).
    pub daily_in_s: u64,
    /// Oltin a'zolik tugashigacha qolgan soniya (0 — yo'q). A'zoga kunlik sovg'a ikki barobar.
    pub gold_left_s: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LedgerEntry {
    pub kind: String,
    pub amount: i64,
    pub balance: Option<i64>,
    pub table: Option<String>,
    /// Unix vaqt, soniya.
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BankError {
    /// Balans yetmaydi.
    Funds,
    /// O'yinchi yoki kanal topilmadi.
    NotFound,
    /// Baza ishlamayapti.
    Unavailable(String),
}

impl From<BankError> for ApiError {
    fn from(e: BankError) -> Self {
        match e {
            BankError::Funds => ApiError::new(ErrorCode::Funds, "tanga yetmaydi"),
            BankError::NotFound => ApiError::new(ErrorCode::NotFound, "topilmadi"),
            BankError::Unavailable(m) => {
                tracing::warn!(error = %m, "tanga daftari ishlamadi");
                ApiError::new(ErrorCode::Unavailable, "tanga hisobi vaqtincha ishlamayapti")
            }
        }
    }
}

impl From<sqlx::Error> for BankError {
    fn from(e: sqlx::Error) -> Self {
        BankError::Unavailable(e.to_string())
    }
}

/// Bitta o'yinning banki: stolning shu nusxasi va undagi o'yin raqami.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Pot {
    pub table_uid: String,
    pub round: u32,
    pub code: String,
}

impl Pot {
    fn ai(&self) -> Pot {
        Pot { round: self.round | AI_ROUND, ..self.clone() }
    }
}

/// Stoldagi AI raqiblar: har biri qancha tikkan, kimning hamyonidan o'ynaydi va bankdagi ulushi (0: yutqazgan).
#[derive(Clone, Debug, Default)]
pub struct Ai {
    pub stake: i64,
    pub seats: Vec<(i64, u32)>,
}

/// Daftar qatori: tur, miqdor, keyingi balans, stol kodi, vaqt.
type LedgerRow = (String, i64, Option<i64>, Option<String>, i64);

/// Bank taqsimoti natijasi.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Payout {
    /// O'yinchi va sof o'zgarish: yutuq minus o'z tikishi.
    pub deltas: Vec<(i64, i64)>,
    /// Pul tushgan o'yinchilarning yangi balansi.
    pub balances: Vec<(i64, i64)>,
    pub commission: i64,
    /// AI raqiblarning sof natijasi (yutgan bo'lsa musbat).
    pub ai: i64,
}

/// Bankni g'oliblar orasida bo'lish. Komissiya pastga yaxlitlanadi, teng
/// bo'linmagan qoldiq ham komissiyaga qo'shiladi. Qaytadi: (har g'olibga, komissiya).
pub fn split(pot: i64, winners: usize) -> (i64, i64) {
    if winners == 0 {
        return (0, 0);
    }
    let n = winners as i64;
    let prize = pot - pot * COMMISSION_PERCENT / 100;
    let share = prize / n;
    (share, pot - share * n)
}

/// Bankni o'rinlar ulushiga qarab bo'lish (masalan 60/40 yoki 50/30/20).
/// Komissiya avval olinadi, har ulush pastga yaxlitlanadi, qoldiq komissiyaga
/// qo'shiladi. Qaytadi: (har g'olibga, ulushlar tartibida; komissiya).
pub fn split_weighted(pot: i64, weights: &[u32]) -> (Vec<i64>, i64) {
    let sum: i64 = weights.iter().map(|&w| w as i64).sum();
    if sum == 0 {
        return (vec![0; weights.len()], 0);
    }
    let prize = pot - pot * COMMISSION_PERCENT / 100;
    let shares: Vec<i64> = weights.iter().map(|&w| prize * w as i64 / sum).collect();
    let paid: i64 = shares.iter().sum();
    (shares, pot - paid)
}

pub(crate) fn day_of(now: u64) -> i64 {
    ((now + DAY_SHIFT) / DAY) as i64
}

/// Kunlik sovg'a: kalendardagi kun, oltin a'zoga `GOLD_DAILY` barobar.
fn daily_amount(idx: usize, gold: bool) -> i64 {
    crate::progress::CALENDAR[idx] * if gold { crate::friends::GOLD_DAILY } else { 1 }
}

fn wallet_from(balance: i64, last_daily: Option<i32>, streak: i32, gold_until: i64, now: u64) -> Wallet {
    let gold_left_s = (gold_until.max(0) as u64).saturating_sub(now);
    let ready = last_daily.is_none_or(|d| i64::from(d) < day_of(now));
    let idx = streak.rem_euclid(30) as usize;
    Wallet {
        balance,
        daily_amount: daily_amount(idx, gold_left_s > 0),
        daily_day: idx as u32 + 1,
        calendar: &crate::progress::CALENDAR,
        daily_ready: ready,
        daily_in_s: if ready { 0 } else { crate::quests::reset_in(now) },
        gold_left_s,
    }
}

#[derive(Clone)]
pub struct Bank {
    pub(crate) store: Store,
    /// Shu server nusxasi. Server o'chganda o'z tikishlarini qaytaradi.
    instance: Arc<str>,
    /// Server o'chmoqda: yangi tikish qabul qilinmaydi.
    closing: Arc<AtomicBool>,
    /// Baza hozir uyg'otilyapti (`wake`).
    waking: Arc<AtomicBool>,
}

/// Jadvallar nega tayyor bo'lmadi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MigrateError {
    /// Bazaga ulanib bo'lmadi: birozdan keyin qayta urinib ko'riladi.
    Offline(String),
    /// Jadvallarni yangilab bo'lmadi: bunday server o'yinchilarga ochilmasligi kerak.
    Broken(String),
}

impl std::fmt::Display for MigrateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrateError::Offline(e) => write!(f, "bazaga ulanib bo'lmadi: {e}"),
            MigrateError::Broken(e) => write!(f, "migratsiya xatosi: {e}"),
        }
    }
}

#[derive(Clone)]
pub(crate) enum Store {
    Memory(Arc<Mutex<Memory>>),
    Pg(PgPool),
}

impl std::fmt::Debug for Bank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = match self.store {
            Store::Memory(_) => "memory",
            Store::Pg(_) => "postgres",
        };
        f.debug_struct("Bank").field("store", &kind).field("instance", &self.instance).finish()
    }
}

fn new_instance() -> Arc<str> {
    let bytes: [u8; 6] = rand::rng().random();
    hex::encode(bytes).into()
}

impl Bank {
    pub async fn yandex_name(&self, id: i64) -> Result<Option<String>, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").players.get(&id).and_then(|p| p.yandex_name.clone())),
            Store::Pg(pool) => Ok(sqlx::query_scalar("select name from yandex_profiles where player_id=$1")
                .bind(id)
                .fetch_optional(pool)
                .await?),
        }
    }
    pub async fn set_yandex_name(&self, id: i64, name: &str) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let p = m.players.get_mut(&id).ok_or(BankError::NotFound)?;
                p.yandex_name = Some(name.to_owned());
                p.name = name.to_owned();
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                sqlx::query("insert into yandex_profiles(player_id,name) values ($1,$2) on conflict(player_id) do update set name=excluded.name").bind(id).bind(name).execute(&mut *tx).await?;
                sqlx::query("update players set name=$2 where id=$1").bind(id).bind(name).execute(&mut *tx).await?;
                tx.commit().await?;
            }
        }
        Ok(())
    }

    /// Xotiradagi daftar: server qayta ishga tushsa balanslar yo'qoladi.
    pub fn memory() -> Bank {
        Bank::with(Store::Memory(Arc::default()))
    }

    fn with(store: Store) -> Bank {
        Bank { store, instance: new_instance(), closing: Arc::default(), waking: Arc::default() }
    }

    /// PostgreSQL daftari. Ulanish dangasa: baza keyinroq tayyor bo'lsa ham
    /// server ishga tushadi, so'rovlar esa shu paytgacha `Unavailable` qaytaradi.
    pub fn postgres(url: &str) -> Result<Bank, String> {
        let opts: PgConnectOptions = url.parse().map_err(|e| format!("DATABASE_URL noto'g'ri: {e}"))?;
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .acquire_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(240))
            .connect_lazy_with(opts);
        Ok(Bank::with(Store::Pg(pool)))
    }

    pub fn is_persistent(&self) -> bool {
        matches!(self.store, Store::Pg(_))
    }

    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// Server o'chishidan oldin: bundan keyin tikish muzlatilmaydi.
    pub fn close(&self) {
        self.closing.store(true, Ordering::SeqCst);
    }

    /// Server o'chyaptimi: ulanishlardan kelgan xabarlar endi bajarilmaydi.
    pub fn is_closing(&self) -> bool {
        self.closing.load(Ordering::SeqCst)
    }

    /// Xuddi shu daftar bilan ishlaydigan boshqa server nusxasi (yangilanish sinovi uchun).
    #[doc(hidden)]
    pub fn peer(&self) -> Bank {
        Bank::with(self.store.clone())
    }

    /// Ilova ochilyapti: bo'sh turganda uxlab qolgan baza (Neon) odam kirguncha uyg'onib bo'ladi.
    pub fn wake(&self) {
        let Store::Pg(pool) = &self.store else { return };
        if self.waking.swap(true, Ordering::AcqRel) {
            return;
        }
        let (pool, waking) = (pool.clone(), Arc::clone(&self.waking));
        tokio::spawn(async move {
            let _ = sqlx::query("select 1").execute(&pool).await;
            waking.store(false, Ordering::Release);
        });
    }

    /// Migratsiyalarni bajarish. Neon'ning pooler manzili sessiya qulfini
    /// ushlay olmaydi, shuning uchun migratsiya to'g'ridan-to'g'ri manzil orqali.
    pub async fn migrate(url: &str) -> Result<(), MigrateError> {
        use sqlx::migrate::MigrateError as E;
        let direct = url.replacen("-pooler.", ".", 1);
        let opts: PgConnectOptions =
            direct.parse().map_err(|e| MigrateError::Broken(format!("DATABASE_URL noto'g'ri: {e}")))?;
        // Bitta ulanishli hovuz: `&PgConnection` spawn qilingan vazifada
        // `Acquire` umumiyligini qoniqtirmaydi.
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(8))
            .connect_with(opts)
            .await
            .map_err(|e| MigrateError::Offline(e.to_string()))?;
        let done = migrator().run(&pool).await.map_err(|e| match &e {
            // Baza so'rovni rad etmadi, ulanish uzildi: qayta urinish yetarli.
            E::Execute(x) | E::ExecuteMigration(x, _) if x.as_database_error().is_none() => {
                MigrateError::Offline(e.to_string())
            }
            _ => MigrateError::Broken(e.to_string()),
        });
        pool.close().await;
        done
    }

    /// Kirishda: o'yinchini yozish va birinchi kirish bonusi (bir marta).
    pub async fn ensure_player(&self, p: &PlayerInfo, lang: Option<&str>, now: u64) -> Result<Wallet, BankError> {
        self.ensure_profile(p, lang, None, now).await
    }

    /// `ensure_player` va Telegram foydalanuvchi nomi (admin qidiruvi uchun).
    pub async fn ensure_profile(
        &self,
        p: &PlayerInfo,
        lang: Option<&str>,
        username: Option<&str>,
        now: u64,
    ) -> Result<Wallet, BankError> {
        Ok(self.enter(p, lang, username, now).await?.0)
    }

    /// Ilovaga kirish: hamyon va o'yinchi hozir birinchi marta kirdimi (taklif mukofoti uchun).
    pub async fn enter(
        &self,
        p: &PlayerInfo,
        lang: Option<&str>,
        username: Option<&str>,
        now: u64,
    ) -> Result<(Wallet, bool), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let at = unix_now();
                let new = !m.players.contains_key(&p.id);
                let prof = m.players.entry(p.id).or_insert_with(|| MemPlayer { created: at, ..MemPlayer::default() });
                prof.name = p.name.clone();
                prof.photo = p.photo.clone();
                if lang.is_some() {
                    prof.lang = lang.map(str::to_string);
                }
                if username.is_some() {
                    prof.username = username.map(str::to_string);
                }
                prof.seen = at;
                m.wallets.entry(p.id).or_default();
                m.credit(&format!("welcome:{}", p.id), "welcome", Some(p.id), WELCOME_BONUS, None)?;
                Ok((m.wallet(p.id, now), new))
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                // `xmax = 0`: qator hozir qo'shildi (yangilanmadi).
                let new: bool = sqlx::query_scalar(
                    "insert into players (id, name, lang, username, photo) values ($1, $2, $3, $4, $5)
                     on conflict (id) do update set name = excluded.name,
                        lang = coalesce(excluded.lang, players.lang), photo = excluded.photo,
                        username = coalesce(excluded.username, players.username), last_seen = now()
                     returning xmax = 0",
                )
                .bind(p.id)
                .bind(&p.name)
                .bind(lang)
                .bind(username)
                .bind(&p.photo)
                .fetch_one(&mut *tx)
                .await?;
                sqlx::query("insert into wallets (player_id) values ($1) on conflict do nothing")
                    .bind(p.id)
                    .execute(&mut *tx)
                    .await?;
                pg_credit(&mut tx, &format!("welcome:{}", p.id), "welcome", Some(p.id), WELCOME_BONUS, None).await?;
                let w = pg_wallet(&mut tx, p.id, now).await?;
                tx.commit().await?;
                Ok((w, new))
            }
        }
    }

    pub async fn wallet(&self, player: i64, now: u64) -> Result<Wallet, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").wallet(player, now)),
            Store::Pg(pool) => {
                let mut conn = pool.acquire().await?;
                pg_wallet(&mut conn, player, now).await
            }
        }
    }

    /// Tangasi; o'yinga hali kirmagan odamda `None`.
    pub async fn coins(&self, player: i64) -> Result<Option<i64>, BankError> {
        Ok(match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").wallets.get(&player).map(|w| w.balance),
            Store::Pg(pool) => {
                sqlx::query_scalar("select balance from wallets where player_id = $1")
                    .bind(player)
                    .fetch_optional(pool)
                    .await?
            }
        })
    }

    /// Kunlik sovg'a: Toshkent kuni boshiga bir marta. Qaytadi: hamyon va berilgan
    /// miqdor (bugun allaqachon olingan bo'lsa `None`).
    pub async fn claim_daily(&self, player: i64, now: u64) -> Result<(Wallet, Option<i64>), BankError> {
        let day = day_of(now);
        let key = format!("daily:{player}:{day}");
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if !m.wallets.contains_key(&player) {
                    return Err(BankError::Unavailable("o'yinchi topilmadi".into()));
                }
                let idx = m.wallets[&player].streak.rem_euclid(30) as usize;
                let gold = m.players.get(&player).is_some_and(|p| p.gold_until > now as i64);
                let amount = daily_amount(idx, gold);
                let got = m.credit(&key, "daily", Some(player), amount, None)?.map(|_| amount);
                if got.is_some() {
                    let w = m.wallets.get_mut(&player).expect("bor");
                    w.last_daily = Some(day as i32);
                    w.streak = (idx as i32 + 1) % 30;
                    if idx == 29 {
                        m.progress.items.insert((player, crate::progress::CALENDAR_ITEM.to_string()));
                    }
                }
                Ok((m.wallet(player, now), got))
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let streak: i32 =
                    sqlx::query_scalar("select daily_streak from wallets where player_id = $1 for update")
                        .bind(player)
                        .fetch_optional(&mut *tx)
                        .await?
                        .ok_or_else(|| BankError::Unavailable("o'yinchi topilmadi".into()))?;
                let idx = streak.rem_euclid(30) as usize;
                let gold: bool = sqlx::query_scalar(
                    "select coalesce(gold_until > to_timestamp($2::bigint), false) from players where id = $1",
                )
                .bind(player)
                .bind(now as i64)
                .fetch_one(&mut *tx)
                .await?;
                let amount = daily_amount(idx, gold);
                let got = pg_credit(&mut tx, &key, "daily", Some(player), amount, None).await?.map(|_| amount);
                if got.is_some() {
                    sqlx::query("update wallets set last_daily = $2, daily_streak = $3 where player_id = $1")
                        .bind(player)
                        .bind(day as i32)
                        .bind((idx as i32 + 1) % 30)
                        .execute(&mut *tx)
                        .await?;
                    if idx == 29 {
                        sqlx::query("insert into items (player_id, item) values ($1, $2) on conflict do nothing")
                            .bind(player)
                            .bind(crate::progress::CALENDAR_ITEM)
                            .execute(&mut *tx)
                            .await?;
                    }
                }
                let w = pg_wallet(&mut tx, player, now).await?;
                tx.commit().await?;
                Ok((w, got))
            }
        }
    }

    /// Tikishni muzlatish. Shu o'yin uchun allaqachon muzlatilgan bo'lsa
    /// qayta yechilmaydi. Qaytadi: yangi balans.
    pub async fn hold(&self, pot: &Pot, player: i64, amount: i64) -> Result<i64, BankError> {
        if self.closing.load(Ordering::SeqCst) {
            return Err(BankError::Unavailable("server qayta ishga tushmoqda".into()));
        }
        self.freeze(pot, player, amount, "stake").await
    }

    /// AI tikishi: o'yin boshlanganda AI kimning nomidan o'ynasa o'shaning hamyonidan muzlatiladi.
    pub async fn hold_ai(&self, pot: &Pot, payer: i64, amount: i64) -> Result<i64, BankError> {
        self.freeze(&pot.ai(), payer, amount, "ai_stake").await
    }

    async fn freeze(&self, pot: &Pot, player: i64, amount: i64, kind: &str) -> Result<i64, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let inst = self.instance.to_string();
                m.hold(pot, player, amount, &inst, kind)
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let id: Option<i64> = sqlx::query_scalar(
                    "insert into escrows (table_uid, round, player_id, amount, instance, table_code)
                     values ($1, $2, $3, $4, $5, $6)
                     on conflict (table_uid, round, player_id) where status = 'held' do nothing
                     returning id",
                )
                .bind(&pot.table_uid)
                .bind(pot.round as i32)
                .bind(player)
                .bind(amount)
                .bind(&*self.instance)
                .bind(&pot.code)
                .fetch_optional(&mut *tx)
                .await?;
                let balance = match id {
                    Some(id) => {
                        pg_credit(&mut tx, &format!("stake:{id}"), kind, Some(player), -amount, Some(&pot.code))
                            .await?
                            .expect("yangi kalit")
                    }
                    None => pg_wallet(&mut tx, player, 0).await?.balance,
                };
                tx.commit().await?;
                Ok(balance)
            }
        }
    }

    /// Bitta o'yinchining muzlatilgan tikishini qaytarish (o'yin boshlanmasdan
    /// chiqib ketdi). Hech narsa muzlatilmagan bo'lsa `None`.
    pub async fn release(&self, pot: &Pot, player: i64) -> Result<Option<i64>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let ids = m.held(|e| e.table_uid == pot.table_uid && e.round == pot.round && e.player == player);
                Ok(m.refund(&ids)?.into_iter().map(|(_, b)| b).next())
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let rows: Vec<(i64, i64, i64, String)> = sqlx::query_as(
                    "update escrows set status = 'refunded', closed_at = now()
                     where table_uid = $1 and round = $2 and player_id = $3 and status = 'held'
                     returning id, player_id, amount, table_code",
                )
                .bind(&pot.table_uid)
                .bind(pot.round as i32)
                .bind(player)
                .fetch_all(&mut *tx)
                .await?;
                let out = pg_refund_rows(&mut tx, &rows).await?;
                tx.commit().await?;
                Ok(out.into_iter().map(|(_, b)| b).next())
            }
        }
    }

    /// Stol yopildi: uning barcha muzlatilgan tikishlari qaytadi.
    pub async fn refund_table(&self, table_uid: &str) -> Result<Vec<(i64, i64)>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let ids = m.held(|e| e.table_uid == table_uid);
                m.refund(&ids)
            }
            Store::Pg(pool) => pg_refund_scope(pool, Scope::Table, table_uid).await,
        }
    }

    /// Server o'chmoqda: shu nusxadagi muzlatilgan tikishlar qaytadi (yangi nusxaga qoldirilgan stollarnikidan tashqari).
    pub async fn refund_own(&self) -> Result<Vec<(i64, i64)>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let inst = self.instance.to_string();
                let saved = m.saved.uids();
                let ids = m
                    .held(|e| e.instance == inst && !e.table_uid.starts_with("tour:") && !saved.contains(&e.table_uid));
                m.refund(&ids)
            }
            Store::Pg(pool) => pg_refund_scope(pool, Scope::Own, &self.instance).await,
        }
    }

    /// Ishga tushgandan keyin: oldingi (o'chgan yoki qulagan) nusxalarda
    /// qolgan tikishlarni qaytarish (davom ettirilishini kutayotgan stollarnikidan tashqari).
    pub async fn refund_others(&self) -> Result<Vec<(i64, i64)>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let inst = self.instance.to_string();
                let saved = m.saved.uids();
                let ids = m
                    .held(|e| e.instance != inst && !e.table_uid.starts_with("tour:") && !saved.contains(&e.table_uid));
                m.refund(&ids)
            }
            Store::Pg(pool) => pg_refund_scope(pool, Scope::Others, &self.instance).await,
        }
    }

    /// O'yin tugadi: bankni g'oliblarga taqsimlash. G'oliblar shu o'yinga
    /// tikkanlar orasidan olinadi; ular bo'lmasa (durang) hamma o'z tikishini
    /// qaytarib oladi va komissiya olinmaydi. Ikkinchi chaqiruv hech narsa qilmaydi.
    pub async fn settle(&self, pot: &Pot, winners: &[i64]) -> Result<Payout, BankError> {
        let even: Vec<(i64, u32)> = winners.iter().map(|&w| (w, 1)).collect();
        self.settle_weighted(pot, &even).await
    }

    /// O'rinli taqsimot: har g'olib o'z ulushi (vazni) bo'yicha oladi.
    /// Teng vaznlar oddiy `settle` bilan bir xil.
    pub async fn settle_weighted(&self, pot: &Pot, winners: &[(i64, u32)]) -> Result<Payout, BankError> {
        self.settle_table(pot, winners, Ai::default()).await
    }

    /// O'rinli taqsimot, stolda AI raqiblar ham bo'lishi mumkin (g'oliblar ro'yxatida AI `HOUSE` bilan
    /// yoziladi). AI ulushi u kimning nomidan o'ynagan bo'lsa o'shaning hamyoniga tushadi. Tikishi
    /// muzlatilmagan AI uchun (eski nusxada boshlangan o'yin) server hisob-kitob qiladi.
    pub async fn settle_table(&self, pot: &Pot, winners: &[(i64, u32)], ai: Ai) -> Result<Payout, BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").settle(pot, winners, &ai),
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let rows: Vec<(i64, i64, i64, String)> = sqlx::query_as(
                    "select id, player_id, amount, table_code from escrows
                     where table_uid = $1 and round = $2 and status = 'held'
                     order by id for update",
                )
                .bind(&pot.table_uid)
                .bind(pot.round as i32)
                .fetch_all(&mut *tx)
                .await?;
                let backed: Vec<(i64, i64, i64, String)> = if ai.seats.is_empty() {
                    Vec::new()
                } else {
                    sqlx::query_as(
                        "select id, player_id, amount, table_code from escrows
                         where table_uid = $1 and round = $2 and status = 'held'
                         order by id for update",
                    )
                    .bind(&pot.table_uid)
                    .bind(pot.ai().round as i32)
                    .fetch_all(&mut *tx)
                    .await?
                };
                let plan = plan_settlement(rows.iter().map(|r| (r.1, r.2)), winners, &ai);
                let ids: Vec<i64> = rows.iter().chain(&backed).map(|r| r.0).collect();
                let payout = if plan.refund {
                    sqlx::query("update escrows set status = 'refunded', closed_at = now() where id = any($1)")
                        .bind(&ids)
                        .execute(&mut *tx)
                        .await?;
                    let mut balances = pg_refund_rows(&mut tx, &rows).await?;
                    balances.extend(pg_refund_rows(&mut tx, &backed).await?);
                    Payout { deltas: plan.deltas, balances, ..Payout::default() }
                } else {
                    sqlx::query("update escrows set status = 'settled', closed_at = now() where id = any($1)")
                        .bind(&ids)
                        .execute(&mut *tx)
                        .await?;
                    let mut balances = Vec::new();
                    for &(w, share) in plan.winners.iter().filter(|w| w.1 > 0) {
                        let key = format!("win:{}:{}:{w}", pot.table_uid, pot.round);
                        if let Some(b) =
                            pg_credit(&mut tx, &key, ai.win_kind(), Some(w), share, Some(&pot.code)).await?
                        {
                            balances.push((w, b));
                        }
                    }
                    let held: Vec<(i64, i64)> = backed.iter().map(|r| (r.1, r.2)).collect();
                    let (gains, house) = ai.gains(plan.ai_won, &held);
                    for (p, gain) in gains {
                        let key = format!("ai:{}:{}:{p}", pot.table_uid, pot.round);
                        if let Some(b) = pg_credit(&mut tx, &key, "ai_gain", Some(p), gain, Some(&pot.code)).await? {
                            balances.push((p, b));
                        }
                    }
                    if house != 0 {
                        let key = format!("house:{}:{}", pot.table_uid, pot.round);
                        pg_credit(&mut tx, &key, "house", None, house, Some(&pot.code)).await?;
                    }
                    if plan.commission > 0 {
                        let key = format!("fee:{}:{}", pot.table_uid, pot.round);
                        pg_credit(&mut tx, &key, "fee", None, plan.commission, Some(&pot.code)).await?;
                    }
                    Payout { deltas: plan.deltas, balances, commission: plan.commission, ai: plan.ai_won - ai.staked() }
                };
                tx.commit().await?;
                Ok(payout)
            }
        }
    }

    /// Turnir banki: muzlatilgan hamma badallar yopiladi, `payouts` bo'yicha
    /// to'lanadi, qolgani komissiya. Qaytadi: (o'yinchi, yangi balans).
    pub async fn settle_split(&self, pot: &Pot, payouts: &[(i64, i64)]) -> Result<Vec<(i64, i64)>, BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").settle_split(pot, payouts),
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let rows: Vec<(i64, i64)> = sqlx::query_as(
                    "select id, amount from escrows
                     where table_uid = $1 and round = $2 and status = 'held'
                     order by id for update",
                )
                .bind(&pot.table_uid)
                .bind(pot.round as i32)
                .fetch_all(&mut *tx)
                .await?;
                if rows.is_empty() {
                    // Allaqachon taqsimlangan.
                    return Ok(Vec::new());
                }
                let total: i64 = rows.iter().map(|r| r.1).sum();
                let paid: i64 = payouts.iter().map(|p| p.1).sum();
                if paid > total {
                    return Err(BankError::Unavailable("to'lov bankdan katta".into()));
                }
                let ids: Vec<i64> = rows.iter().map(|r| r.0).collect();
                sqlx::query("update escrows set status = 'settled', closed_at = now() where id = any($1)")
                    .bind(&ids)
                    .execute(&mut *tx)
                    .await?;
                let mut balances = Vec::new();
                for &(p, amount) in payouts.iter().filter(|p| p.1 > 0) {
                    let key = format!("win:{}:{}:{p}", pot.table_uid, pot.round);
                    if let Some(b) = pg_credit(&mut tx, &key, "win", Some(p), amount, Some(&pot.code)).await? {
                        balances.push((p, b));
                    }
                }
                if total > paid {
                    let key = format!("fee:{}:{}", pot.table_uid, pot.round);
                    pg_credit(&mut tx, &key, "fee", None, total - paid, Some(&pot.code)).await?;
                }
                tx.commit().await?;
                Ok(balances)
            }
        }
    }

    /// Yangi tanga berish (turnir sovrini kabi). Kalit bir martalik:
    /// takror chaqirilsa `None`.
    pub async fn grant(
        &self,
        key: &str,
        kind: &str,
        player: i64,
        amount: i64,
        table: Option<&str>,
    ) -> Result<Option<i64>, BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").credit(key, kind, Some(player), amount, table),
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let b = pg_credit(&mut tx, key, kind, Some(player), amount, table).await?;
                tx.commit().await?;
                Ok(b)
            }
        }
    }

    /// Oxirgi yozuvlar, yangisi birinchi.
    pub async fn history(&self, player: i64, limit: i64) -> Result<Vec<LedgerEntry>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                Ok(m.ledger
                    .iter()
                    .rev()
                    .filter(|(p, _)| *p == Some(player))
                    .take(limit as usize)
                    .map(|(_, e)| e.clone())
                    .collect())
            }
            Store::Pg(pool) => {
                let rows: Vec<LedgerRow> = sqlx::query_as(
                    "select kind, amount, balance_after, table_code, extract(epoch from created_at)::bigint
                     from ledger where player_id = $1 order by id desc limit $2",
                )
                .bind(player)
                .bind(limit)
                .fetch_all(pool)
                .await?;
                Ok(rows
                    .into_iter()
                    .map(|(kind, amount, balance, table, at)| LedgerEntry { kind, amount, balance, table, at })
                    .collect())
            }
        }
    }

    /// Tekshiruv: barcha balanslar + muzlatilgan + komissiya = berilgan bonuslar.
    /// Testlar va kuzatuv uchun.
    pub async fn audit(&self) -> Result<(i64, i64), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let wallets: i64 = m.wallets.values().map(|w| w.balance).sum();
                let held: i64 = m.escrows.iter().filter(|e| e.status == Status::Held).map(|e| e.amount).sum();
                let minted: i64 =
                    m.ledger.iter().filter(|(_, e)| MINTED.contains(&e.kind.as_str())).map(|(_, e)| e.amount).sum();
                let spent: i64 = -m.ledger.iter().filter(|(_, e)| e.kind == "shop").map(|(_, e)| e.amount).sum::<i64>();
                Ok((wallets + held + m.house + spent, minted))
            }
            Store::Pg(pool) => {
                let (inside, minted): (i64, i64) = sqlx::query_as(
                    "select
                       (select coalesce(sum(balance), 0) from wallets)::bigint
                     + (select coalesce(sum(amount), 0) from escrows where status = 'held')::bigint
                     + (select coalesce(sum(amount), 0) from ledger where kind = 'fee')::bigint
                     - (select coalesce(sum(amount), 0) from ledger where kind = 'shop')::bigint,
                       (select coalesce(sum(amount), 0) from ledger where kind in ('welcome', 'daily', 'task', 'season', 'prize', 'level', 'quest', 'gift', 'friend', 'icon', 'battle', 'visit', 'house'))::bigint",
                )
                .fetch_one(pool)
                .await?;
                Ok((inside, minted))
            }
        }
    }
}

/// Taqsimot rejasi: kim qancha oladi. Ikkala saqlashda ham bir xil.
struct Plan {
    refund: bool,
    /// G'olib va unga tushadigan summa.
    winners: Vec<(i64, i64)>,
    commission: i64,
    deltas: Vec<(i64, i64)>,
    /// Hamma AI'ga birgalikda tushadigan summa.
    ai_won: i64,
}

impl Ai {
    /// AI'dan yutilgan tanga daftarda alohida turadi: haftalik reytinglar faqat odamlarni yutganlarniki.
    fn win_kind(&self) -> &'static str {
        if self.seats.is_empty() {
            "win"
        } else {
            "ai_win"
        }
    }

    fn staked(&self) -> i64 {
        self.seats.len() as i64 * self.stake
    }

    /// AI'larga tushgan `won` tangani ularning egalariga bo'lish. `held`: egalarning shu o'yindagi muzlatilgan
    /// tikishi. Qaytadi: (egasi, summa) va server hisobi (tikishi muzlatilmagan AI'lar tikishi minus yutug'i).
    fn gains(&self, won: i64, held: &[(i64, i64)]) -> (Vec<(i64, i64)>, i64) {
        let total: i64 = self.seats.iter().map(|s| i64::from(s.1)).sum();
        let mut left = won;
        let mut house = self.staked() - held.iter().map(|h| h.1).sum::<i64>();
        let mut out: Vec<(i64, i64)> = Vec::new();
        let mut winners = self.seats.iter().filter(|s| s.1 > 0).peekable();
        while let Some(&(payer, weight)) = winners.next() {
            // Bo'linmagan qoldiq oxirgisiga.
            let share = if winners.peek().is_none() { left } else { won * i64::from(weight) / total };
            left -= share;
            if !held.iter().any(|h| h.0 == payer) {
                house -= share;
            } else if let Some(x) = out.iter_mut().find(|x| x.0 == payer) {
                x.1 += share;
            } else {
                out.push((payer, share));
            }
        }
        (out, house)
    }
}

fn plan_settlement(stakes: impl Iterator<Item = (i64, i64)>, winners: &[(i64, u32)], ai: &Ai) -> Plan {
    let mut stakes: Vec<(i64, i64)> = stakes.collect();
    let house_stake = if stakes.is_empty() { 0 } else { ai.staked() };
    let house_weight: u32 = winners.iter().filter(|w| w.0 == HOUSE).map(|w| w.1).sum();
    let mut winners: Vec<(i64, u32)> = winners.iter().copied().filter(|w| w.0 != HOUSE).collect();
    if house_stake > 0 {
        stakes.push((HOUSE, house_stake));
        winners.push((HOUSE, house_weight));
    }
    let total: i64 = stakes.iter().map(|s| s.1).sum();
    let mut eligible: Vec<(i64, u32)> = Vec::new();
    for &(w, weight) in &winners {
        if weight > 0 && stakes.iter().any(|s| s.0 == w) && !eligible.iter().any(|e| e.0 == w) {
            eligible.push((w, weight));
        }
    }
    if eligible.is_empty() {
        return Plan {
            refund: true,
            winners: Vec::new(),
            commission: 0,
            deltas: stakes.iter().filter(|s| s.0 != HOUSE).map(|s| (s.0, 0)).collect(),
            ai_won: 0,
        };
    }
    let weights: Vec<u32> = eligible.iter().map(|e| e.1).collect();
    let (shares, commission) = split_weighted(total, &weights);
    let mut won: Vec<(i64, i64)> = eligible.iter().zip(shares).map(|(e, s)| (e.0, s)).collect();
    let ai_won = won.iter().find(|w| w.0 == HOUSE).map_or(0, |w| w.1);
    won.retain(|w| w.0 != HOUSE);
    stakes.retain(|s| s.0 != HOUSE);
    let deltas = stakes.iter().map(|&(p, amt)| (p, won.iter().find(|w| w.0 == p).map_or(0, |w| w.1) - amt)).collect();
    Plan { refund: false, winners: won, commission, deltas, ai_won }
}

async fn pg_wallet(conn: &mut PgConnection, player: i64, now: u64) -> Result<Wallet, BankError> {
    let row: Option<(i64, Option<i32>, i32, i64)> = sqlx::query_as(
        "select w.balance, w.last_daily, w.daily_streak, coalesce(extract(epoch from p.gold_until), 0)::bigint
         from wallets w join players p on p.id = w.player_id where w.player_id = $1",
    )
    .bind(player)
    .fetch_optional(&mut *conn)
    .await?;
    let (balance, last, streak, gold) = row.unwrap_or((0, None, 0, 0));
    Ok(wallet_from(balance, last, streak, gold, now))
}

/// Daftarga yozish va balansni o'zgartirish. Kalit oldin ishlatilgan bo'lsa
/// hech narsa qilinmaydi (`None`). Balans manfiy bo'lib qolsa `Funds`, bunda
/// chaqiruvchining tranzaksiyasi bekor qilinadi.
pub(crate) async fn pg_credit(
    conn: &mut PgConnection,
    key: &str,
    kind: &str,
    player: Option<i64>,
    amount: i64,
    table: Option<&str>,
) -> Result<Option<i64>, BankError> {
    let id: Option<i64> = sqlx::query_scalar(
        "insert into ledger (key, kind, player_id, amount, table_code) values ($1, $2, $3, $4, $5)
         on conflict (key) do nothing returning id",
    )
    .bind(key)
    .bind(kind)
    .bind(player)
    .bind(amount)
    .bind(table)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(id) = id else { return Ok(None) };
    let Some(player) = player else { return Ok(Some(0)) };
    let balance: Option<i64> = sqlx::query_scalar(
        "update wallets set balance = balance + $2 where player_id = $1 and balance + $2 >= 0 returning balance",
    )
    .bind(player)
    .bind(amount)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(balance) = balance else { return Err(BankError::Funds) };
    sqlx::query("update ledger set balance_after = $2 where id = $1")
        .bind(id)
        .bind(balance)
        .execute(&mut *conn)
        .await?;
    Ok(Some(balance))
}

/// Qaysi muzlatilgan tikishlar qaytariladi.
enum Scope {
    Table,
    Own,
    Others,
}

async fn pg_refund_scope(pool: &PgPool, scope: Scope, arg: &str) -> Result<Vec<(i64, i64)>, BankError> {
    let sql = match scope {
        Scope::Table => {
            "update escrows set status = 'refunded', closed_at = now()
             where status = 'held' and table_uid = $1 returning id, player_id, amount, table_code"
        }
        Scope::Own => {
            "update escrows set status = 'refunded', closed_at = now()
             where status = 'held' and instance = $1 and table_uid not like 'tour:%'
                and table_uid not in (select uid from saved_tables) returning id, player_id, amount, table_code"
        }
        Scope::Others => {
            "update escrows set status = 'refunded', closed_at = now()
             where status = 'held' and instance <> $1 and table_uid not like 'tour:%'
                and table_uid not in (select uid from saved_tables) returning id, player_id, amount, table_code"
        }
    };
    let mut tx = pool.begin().await?;
    let rows: Vec<(i64, i64, i64, String)> = sqlx::query_as(sql).bind(arg).fetch_all(&mut *tx).await?;
    let out = pg_refund_rows(&mut tx, &rows).await?;
    tx.commit().await?;
    Ok(out)
}

async fn pg_refund_rows(
    conn: &mut PgConnection,
    rows: &[(i64, i64, i64, String)],
) -> Result<Vec<(i64, i64)>, BankError> {
    let mut out = Vec::new();
    for (id, player, amount, code) in rows {
        if let Some(b) = pg_credit(conn, &format!("refund:{id}"), "refund", Some(*player), *amount, Some(code)).await? {
            out.push((*player, b));
        }
    }
    Ok(out)
}

// ---------- xotiradagi daftar ----------

#[derive(Default)]
struct MemWallet {
    balance: i64,
    last_daily: Option<i32>,
    /// 30 kunlik kalendarda olingan kunlar (0–29).
    streak: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Held,
    Settled,
    Refunded,
}

struct MemEscrow {
    id: i64,
    table_uid: String,
    round: u32,
    player: i64,
    amount: i64,
    status: Status,
    instance: String,
    code: String,
}

#[derive(Default)]
pub(crate) struct MemPlayer {
    pub(crate) yandex_name: Option<String>,
    pub(crate) name: String,
    pub(crate) username: Option<String>,
    pub(crate) photo: Option<String>,
    pub(crate) lang: Option<String>,
    pub(crate) created: i64,
    pub(crate) seen: i64,
    /// Oltin a'zolik shu vaqtgacha (unix).
    pub(crate) gold_until: i64,
}

#[derive(Default)]
pub(crate) struct Memory {
    wallets: HashMap<i64, MemWallet>,
    pub(crate) keys: HashSet<String>,
    pub(crate) ledger: Vec<(Option<i64>, LedgerEntry)>,
    escrows: Vec<MemEscrow>,
    house: i64,
    pub(crate) players: HashMap<i64, MemPlayer>,
    pub(crate) admin: crate::admin::MemAdmin,
    pub(crate) league: crate::league::MemLeague,
    pub(crate) tours: crate::tour::MemTours,
    pub(crate) progress: crate::progress::MemProgress,
    pub(crate) quests: crate::quests::MemQuests,
    pub(crate) friends: crate::friends::MemFriends,
    pub(crate) saved: crate::handover::MemSaved,
    pub(crate) battles: crate::battle::MemBattles,
    pub(crate) sources: crate::sources::MemSources,
    pub(crate) groups: crate::group::MemGroups,
    pub(crate) letters: HashMap<i64, crate::inviter::MemLetter>,
    pub(crate) ai_keys: Vec<crate::writer::SealedKey>,
    pub(crate) ai_skill: HashMap<(i64, &'static str), i32>,
    pub(crate) voice: crate::voice::VoiceMem,
}

pub(crate) fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Hozirgi vaqt, soniyalarda (musbat).
pub(crate) fn unix_secs() -> u64 {
    unix_now().max(0) as u64
}

impl Memory {
    pub(crate) fn balances(&self) -> (i64, i64, i64) {
        let held = self.escrows.iter().filter(|e| e.status == Status::Held).map(|e| e.amount).sum();
        (self.wallets.values().map(|w| w.balance).sum(), held, self.house)
    }

    pub(crate) fn balances_of(&self, player: i64) -> i64 {
        self.wallets.get(&player).map_or(0, |w| w.balance)
    }

    fn wallet(&self, player: i64, now: u64) -> Wallet {
        let w = self.wallets.get(&player);
        let gold = self.players.get(&player).map_or(0, |p| p.gold_until);
        wallet_from(w.map_or(0, |w| w.balance), w.and_then(|w| w.last_daily), w.map_or(0, |w| w.streak), gold, now)
    }

    pub(crate) fn credit(
        &mut self,
        key: &str,
        kind: &str,
        player: Option<i64>,
        amount: i64,
        table: Option<&str>,
    ) -> Result<Option<i64>, BankError> {
        if self.keys.contains(key) {
            return Ok(None);
        }
        let balance = match player {
            Some(p) => {
                let w = self.wallets.get_mut(&p).ok_or_else(|| BankError::Unavailable("o'yinchi topilmadi".into()))?;
                if w.balance + amount < 0 {
                    return Err(BankError::Funds);
                }
                w.balance += amount;
                Some(w.balance)
            }
            None => {
                // `house` yozuvi tanga yaratadi yoki yo'qotadi, komissiyaga kirmaydi.
                if kind != "house" {
                    self.house += amount;
                }
                None
            }
        };
        self.keys.insert(key.to_string());
        let entry =
            LedgerEntry { kind: kind.into(), amount, balance, table: table.map(str::to_string), at: unix_now() };
        self.ledger.push((player, entry));
        Ok(Some(balance.unwrap_or(0)))
    }

    fn hold(&mut self, pot: &Pot, player: i64, amount: i64, instance: &str, kind: &str) -> Result<i64, BankError> {
        let exists = self.escrows.iter().any(|e| {
            e.status == Status::Held && e.table_uid == pot.table_uid && e.round == pot.round && e.player == player
        });
        if exists {
            return Ok(self.wallets.get(&player).map_or(0, |w| w.balance));
        }
        let id = self.escrows.len() as i64 + 1;
        let balance =
            self.credit(&format!("stake:{id}"), kind, Some(player), -amount, Some(&pot.code))?.expect("yangi");
        self.escrows.push(MemEscrow {
            id,
            table_uid: pot.table_uid.clone(),
            round: pot.round,
            player,
            amount,
            status: Status::Held,
            instance: instance.to_string(),
            code: pot.code.clone(),
        });
        Ok(balance)
    }

    /// Stolning muzlagan tikishlari boshqa nusxaga o'tadi. Qaytadi: shunday tikish bormi.
    pub(crate) fn adopt(&mut self, table_uid: &str, instance: &str) -> bool {
        let mut any = false;
        for e in self.escrows.iter_mut().filter(|e| e.status == Status::Held && e.table_uid == table_uid) {
            e.instance = instance.to_string();
            any = true;
        }
        any
    }

    fn held(&self, pred: impl Fn(&MemEscrow) -> bool) -> Vec<i64> {
        self.escrows.iter().filter(|e| e.status == Status::Held && pred(e)).map(|e| e.id).collect()
    }

    fn refund(&mut self, ids: &[i64]) -> Result<Vec<(i64, i64)>, BankError> {
        let mut out = Vec::new();
        for &id in ids {
            let i = (id - 1) as usize;
            let (player, amount, code) = {
                let e = &mut self.escrows[i];
                e.status = Status::Refunded;
                (e.player, e.amount, e.code.clone())
            };
            if let Some(b) = self.credit(&format!("refund:{id}"), "refund", Some(player), amount, Some(&code))? {
                out.push((player, b));
            }
        }
        Ok(out)
    }

    fn settle_split(&mut self, pot: &Pot, payouts: &[(i64, i64)]) -> Result<Vec<(i64, i64)>, BankError> {
        let ids = self.held(|e| e.table_uid == pot.table_uid && e.round == pot.round);
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let total: i64 = ids.iter().map(|&id| self.escrows[(id - 1) as usize].amount).sum();
        let paid: i64 = payouts.iter().map(|p| p.1).sum();
        if paid > total {
            return Err(BankError::Unavailable("to'lov bankdan katta".into()));
        }
        for &id in &ids {
            self.escrows[(id - 1) as usize].status = Status::Settled;
        }
        let mut balances = Vec::new();
        for &(p, amount) in payouts.iter().filter(|p| p.1 > 0) {
            let key = format!("win:{}:{}:{p}", pot.table_uid, pot.round);
            if let Some(b) = self.credit(&key, "win", Some(p), amount, Some(&pot.code))? {
                balances.push((p, b));
            }
        }
        if total > paid {
            self.credit(&format!("fee:{}:{}", pot.table_uid, pot.round), "fee", None, total - paid, Some(&pot.code))?;
        }
        Ok(balances)
    }

    fn settle(&mut self, pot: &Pot, winners: &[(i64, u32)], ai: &Ai) -> Result<Payout, BankError> {
        let ids = self.held(|e| e.table_uid == pot.table_uid && e.round == pot.round);
        let backed = self.held(|e| e.table_uid == pot.table_uid && e.round == pot.ai().round);
        let stakes: Vec<(i64, i64)> = ids
            .iter()
            .map(|&id| (self.escrows[(id - 1) as usize].player, self.escrows[(id - 1) as usize].amount))
            .collect();
        let plan = plan_settlement(stakes.into_iter(), winners, ai);
        if plan.refund {
            let balances = self.refund(&[ids, backed].concat())?;
            return Ok(Payout { deltas: plan.deltas, balances, ..Payout::default() });
        }
        for &id in ids.iter().chain(&backed) {
            self.escrows[(id - 1) as usize].status = Status::Settled;
        }
        let mut balances = Vec::new();
        for &(w, share) in plan.winners.iter().filter(|w| w.1 > 0) {
            let key = format!("win:{}:{}:{w}", pot.table_uid, pot.round);
            if let Some(b) = self.credit(&key, ai.win_kind(), Some(w), share, Some(&pot.code))? {
                balances.push((w, b));
            }
        }
        let held: Vec<(i64, i64)> = backed
            .iter()
            .map(|&id| (self.escrows[(id - 1) as usize].player, self.escrows[(id - 1) as usize].amount))
            .collect();
        let (gains, house) = ai.gains(plan.ai_won, &held);
        for (p, gain) in gains {
            let key = format!("ai:{}:{}:{p}", pot.table_uid, pot.round);
            if let Some(b) = self.credit(&key, "ai_gain", Some(p), gain, Some(&pot.code))? {
                balances.push((p, b));
            }
        }
        if house != 0 {
            let key = format!("house:{}:{}", pot.table_uid, pot.round);
            self.credit(&key, "house", None, house, Some(&pot.code))?;
        }
        if plan.commission > 0 {
            self.credit(
                &format!("fee:{}:{}", pot.table_uid, pot.round),
                "fee",
                None,
                plan.commission,
                Some(&pot.code),
            )?;
        }
        Ok(Payout { deltas: plan.deltas, balances, commission: plan.commission, ai: plan.ai_won - ai.staked() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_rounds_down_and_keeps_remainder() {
        assert_eq!(split(200, 1), (190, 10));
        assert_eq!(split(300, 2), (142, 16));
        assert_eq!(split(100, 3), (31, 7));
        assert_eq!(split(20_000, 1), (19_000, 1_000));
        assert_eq!(split(0, 1), (0, 0));
        assert_eq!(split(100, 0), (0, 0));
        // 3 kishi 100 dan: 285 bo'linadi, 60/40.
        assert_eq!(split_weighted(300, &[60, 40]), (vec![171, 114], 15));
        // 4 kishi 100 dan: 380 bo'linadi, 50/30/20.
        assert_eq!(split_weighted(400, &[50, 30, 20]), (vec![190, 114, 76], 20));
        assert_eq!(split_weighted(300, &[1, 1]), (vec![142, 142], 16), "teng vazn = split");
        assert_eq!(split_weighted(100, &[]), (vec![], 0));
    }

    #[test]
    fn daily_window_follows_tashkent_days() {
        let now = 20_000 * DAY + 3_600 - DAY_SHIFT;
        let w = wallet_from(10, None, 0, 0, now);
        assert!(w.daily_ready);
        let w = wallet_from(10, Some(20_000), 0, 0, now);
        assert!(!w.daily_ready);
        assert_eq!(w.daily_in_s, DAY - 3_600);
        assert!(wallet_from(10, Some(19_999), 0, 0, now).daily_ready);
    }
}
