//! Turnirlar: olimpiya tizimi (yutqazgan chiqadi), 4/8/16/32 o'rin.
//!
//! Har qanday o'yinchi yopiq turnir ochib, havola orqali do'stlarini chaqiradi.
//! Admin rasmiy turnir ochadi: u hammaga ko'rinadi va qo'shimcha sovrin
//! qo'yish mumkin. Badal o'yin boshlanguncha muzlatiladi, turnir oxirida
//! bank sovrinli o'rinlarga bo'linadi (5% komissiya).
//!
//! Turnir xizmati bitta tokio vazifasi: buyruqlar navbat bilan bajariladi,
//! har o'zgarishdan keyin holat bazaga JSON qilib yoziladi. Server qayta
//! ishga tushsa davom etayotgan turnirlar tiklanadi, uzilgan o'yinlar
//! qaytadan ochiladi.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use rand::seq::SliceRandom;
use rand::RngExt;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot};

use crate::actor::MatchReport;
use crate::auth::{clean_name, PlayerInfo};
use crate::bank::{unix_now, Bank, BankError, Pot, COMMISSION_PERCENT, DAY, DAY_SHIFT};
use crate::crier::game_name;
use crate::hub::Hub;
use crate::protocol::{ApiError, ErrorCode, GameKind, ServerMsg, Stage, TableMode, TableSettings};
use crate::registry::Registry;
use crate::table::MatchRef;
use crate::telegram::{plain_name, thousands, Lang, Telegram};

pub const SIZES: [usize; 4] = [4, 8, 16, 32];
pub const FEES: [i64; 5] = [0, 100, 500, 1_000, 5_000];
/// Boshlanishgacha daqiqalar.
pub const DELAYS: [i64; 6] = [5, 15, 30, 60, 180, 720];
/// Rasmiy turnirga admin qo'yadigan qo'shimcha sovrin chegarasi.
pub const MAX_BONUS: i64 = 1_000_000;
/// Bitta o'yinchi bir vaqtda ochishi mumkin bo'lgan yopiq turnirlar.
pub const MAX_OWN: usize = 2;
/// Durang shuncha marta takrorlansa birinchi o'yinchi o'tadi.
pub const MAX_REPLAYS: u32 = 3;
/// Tugagan turnir ro'yxatda shuncha turadi.
const KEEP_FINISHED: i64 = 86_400;
/// Kunlik turnir har kuni shu vaqtda boshlanadi: 21:00 Toshkent (16:00 UTC).
pub const DAILY_AT: i64 = 16 * 3_600;
/// Kunlik turnir chempioniga sovrin. Qatnashish bepul.
pub const DAILY_BONUS: i64 = 10_000;
/// Kunlik turnirning «egasi»: hech kim (Telegram id 0 bo'lmaydi).
const DAILY_CREATOR: i64 = 0;
/// Yozilganlarga boshlanishidan shuncha soniya oldin eslatiladi.
const REMIND_BEFORE: i64 = 600;
/// Boshlanishidan shuncha soniya oldin hamma chaqiriladi.
const CALL_BEFORE: i64 = 60;
/// Hammaga ochiq turnir guruhga ochilishi bilan va boshlanishiga shuncha soniya qolganda qayta aytiladi.
/// Kunlik turnir 21:00 da: 9:00, 15:00, 18:00, 20:00, 20:30, 20:45, 20:55 va 20:59.
const GROUP_MARKS: [i64; 8] = [60, 300, 900, 1_800, 3_600, 3 * 3_600, 6 * 3_600, 12 * 3_600];
const ID_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const ID_LEN: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TourStatus {
    Registering,
    Running,
    Finished,
    Cancelled,
}

impl TourStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TourStatus::Registering => "registering",
            TourStatus::Running => "running",
            TourStatus::Finished => "finished",
            TourStatus::Cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrant {
    pub id: i64,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Telegram xabarlari shu tilda yuboriladi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// Qavsdagi bitta juftlik.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Match {
    pub a: Option<i64>,
    pub b: Option<i64>,
    pub winner: Option<i64>,
    /// O'yin stoli kodi (o'ynalayotgan bo'lsa).
    pub code: Option<String>,
    #[serde(default)]
    pub replays: u32,
    /// Raqibsiz yoki kelmagan raqib ustidan o'tish.
    #[serde(default)]
    pub walkover: bool,
    /// Ikkalasi ham kelmadi: bu juftlikdan hech kim o'tmaydi.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub void: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tour {
    pub id: String,
    pub name: String,
    pub game: GameKind,
    pub size: usize,
    pub fee: i64,
    /// Rasmiy turnirning qo'shimcha sovrini (chempionga).
    pub bonus: i64,
    pub official: bool,
    pub creator: i64,
    pub creator_name: String,
    pub created_at: i64,
    pub starts_at: i64,
    pub status: TourStatus,
    pub players: Vec<Entrant>,
    pub rounds: Vec<Vec<Match>>,
    pub champion: Option<i64>,
    pub payouts: Vec<(i64, i64)>,
    pub finished_at: Option<i64>,
    /// Boshlanishidan oldin eslatma yuborilgan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reminded: bool,
    /// Boshlanishidan sal oldin hamma chaqirilgan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub called: bool,
    /// Guruhga oxirgi taklif qaysi bosqichda ketgan (`GROUP_MARKS`dan) va hozir turgan xabar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cried: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<(i64, i64)>,
}

/// Mijozga yuboriladigan ko'rinish.
#[derive(Clone, Debug, Serialize)]
pub struct TourView {
    #[serde(flatten)]
    pub tour: Tour,
    /// Badallardan yig'iladigan sovrin (komissiyasiz).
    pub pool: i64,
    pub starts_in_s: i64,
}

impl Tour {
    pub fn view(&self, now: i64) -> TourView {
        TourView {
            pool: pool(self.fee, self.players.len()),
            starts_in_s: (self.starts_at - now).max(0),
            tour: Tour { cried: None, post: None, ..self.clone() },
        }
    }

    fn pot(&self) -> Pot {
        Pot { table_uid: format!("tour:{}", self.id), round: 0, code: self.id.clone() }
    }

    fn joined(&self, player: i64) -> bool {
        self.players.iter().any(|p| p.id == player)
    }

    /// Har kuni o'zi ochiladigan turnir.
    fn daily(&self) -> bool {
        self.creator == DAILY_CREATOR
    }

    /// Yozilganlarga eslatma vaqti keldi (faqat ancha oldin e'lon qilingan turnir).
    fn remind_due(&self, now: i64) -> bool {
        let left = self.starts_at - now;
        !self.reminded
            && self.status == TourStatus::Registering
            && (60..=REMIND_BEFORE).contains(&left)
            && self.starts_at - self.created_at >= 3 * REMIND_BEFORE
    }

    /// Boshlanishiga bir daqiqa qoldi: yozilganlar chaqiriladi.
    fn call_due(&self, now: i64) -> bool {
        !self.called && self.status == TourStatus::Registering && self.starts_at - now <= CALL_BEFORE
    }

    /// Guruhga hozir chiqadigan taklifning bosqichi. «Boshlash» bosilgandan keyin aytilmaydi: ulgurib bo'lmaydi.
    fn cry_due(&self, now: i64) -> Option<i64> {
        let left = self.starts_at - now;
        if !self.recruiting() || left < 30 {
            return None;
        }
        let mark = GROUP_MARKS.into_iter().find(|&m| left <= m)?;
        self.cried.is_none_or(|c| mark < c).then_some(mark)
    }

    /// Hammaga ochiq, joyi bor va hali boshlanmagan.
    fn recruiting(&self) -> bool {
        self.official && self.status == TourStatus::Registering && self.players.len() < self.size
    }

    /// Guruhdagi taklif: sarlavha va matn.
    fn group_text(&self, now: i64) -> (String, String) {
        let min = ((self.starts_at - now) as f64 / 60.0).round().max(1.0) as i64;
        let left = match (min / 60, min % 60) {
            (0, m) => format!("{m} daqiqa"),
            (h, 0) => format!("{h} soat"),
            (h, m) => format!("{h} soat {m} daqiqa"),
        };
        let title = match min {
            1 => "🔥 Turnir hozir boshlanadi!".to_string(),
            2..=15 => format!("⏳ Turnir {min} daqiqadan keyin boshlanadi!"),
            _ => "🏆 Turnirga taklif".to_string(),
        };
        let clock = (self.starts_at + DAY_SHIFT as i64).rem_euclid(DAY as i64) / 60;
        let mut lines = vec![
            format!("🃏 «{}» · {}", plain_name(&self.name, 40), game_name(self.game)),
            format!("⏰ Soat {:02}:{:02} da boshlanadi ({left} qoldi)", clock / 60, clock % 60),
        ];
        let prize = self.bonus + pool(self.fee, self.players.len());
        if prize > 0 {
            let more = if self.fee > 0 { ", har yozilgan bilan oshadi" } else { "" };
            lines.push(format!("🎁 Sovrin: {} tanga{more}", thousands(prize)));
        }
        lines.push(match self.fee {
            0 => "🎟 Qatnashish bepul".into(),
            fee => format!("🎟 Qatnashish: {} tanga", thousands(fee)),
        });
        lines.push(match self.players.len() {
            0 => format!("🪑 {} ta joy bor — birinchi bo‘lib yoziling!", self.size),
            n => format!("🪑 Yozilganlar: {n}/{} — tezroq kel!", self.size),
        });
        (title, format!("{}\n\n👇 Bos va turnirga yozil:", lines.join("\n")))
    }

    fn active(&self) -> bool {
        matches!(self.status, TourStatus::Registering | TourStatus::Running)
    }

    /// Kim bu turnir xabarlarini oladi.
    fn audience(&self) -> Vec<i64> {
        let mut ids: Vec<i64> = self.players.iter().map(|p| p.id).collect();
        if !ids.contains(&self.creator) {
            ids.push(self.creator);
        }
        ids
    }

    fn name_of(&self, id: i64) -> String {
        self.players.iter().find(|p| p.id == id).map_or_else(|| "?".into(), |p| p.name.clone())
    }
}

/// Yangi turnir so'rovi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewTour {
    pub game: GameKind,
    pub size: usize,
    #[serde(default)]
    pub fee: i64,
    /// Necha daqiqadan keyin boshlanadi.
    pub delay_min: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub official: bool,
    #[serde(default)]
    pub bonus: i64,
}

// ---------- sof mantiq ----------

/// Badallar bankidan komissiya ayrilgandagi sovrin.
pub fn pool(fee: i64, players: usize) -> i64 {
    let total = fee * players as i64;
    total - total * COMMISSION_PERCENT / 100
}

/// Qavs: o'yinchilar berilgan tartibda. O'rinlar soni ikkining darajasigacha
/// to'ldiriladi, bo'sh o'ringa tushgan o'yinchi keyingi bosqichga o'tadi.
pub fn bracket(ids: &[i64]) -> Vec<Vec<Match>> {
    let n = ids.len().max(2).next_power_of_two();
    let byes = n - ids.len();
    let mut first = Vec::with_capacity(n / 2);
    let mut it = ids.iter().copied();
    // Bo'sh o'rinlar qavs bo'ylab tarqatiladi: juft o'rinlarda.
    let mut bye_slots: Vec<usize> = (0..n / 2).step_by(2).chain((1..n / 2).step_by(2)).take(byes).collect();
    bye_slots.sort_unstable();
    for i in 0..n / 2 {
        let a = it.next();
        let b = if bye_slots.contains(&i) { None } else { it.next() };
        first.push(Match { a, b, ..Match::default() });
    }
    let mut rounds = vec![first];
    let mut len = n / 4;
    while len >= 1 {
        rounds.push(vec![Match::default(); len]);
        len /= 2;
    }
    rounds
}

/// G'oliblarni keyingi bosqichga o'tkazish, raqibsizlarni o'tkazib yuborish.
pub fn resolve(rounds: &mut [Vec<Match>]) {
    if let Some(first) = rounds.first_mut() {
        for m in first.iter_mut().filter(|m| m.winner.is_none() && m.code.is_none()) {
            if let (Some(p), None) | (None, Some(p)) = (m.a, m.b) {
                m.winner = Some(p);
                m.walkover = true;
            }
        }
    }
    let gone = |m: &Match| m.void && m.winner.is_none();
    for r in 0..rounds.len().saturating_sub(1) {
        for idx in 0..rounds[r].len() {
            if let Some(w) = rounds[r][idx].winner {
                let next = &mut rounds[r + 1][idx / 2];
                if idx % 2 == 0 {
                    next.a = Some(w);
                } else {
                    next.b = Some(w);
                }
            }
        }
        // Yarmidan hech kim o'tmagan juftlik: ikkinchi yarim g'olibi raqibsiz o'tadi.
        for idx in 0..rounds[r + 1].len() {
            let (left, right) = (&rounds[r][idx * 2], &rounds[r][idx * 2 + 1]);
            let (void, winner) = match (gone(left), gone(right)) {
                (true, true) => (true, None),
                (true, false) => (false, right.winner),
                (false, true) => (false, left.winner),
                _ => continue,
            };
            let m = &mut rounds[r + 1][idx];
            m.void = void;
            if m.winner.is_none() && winner.is_some() {
                m.winner = winner;
                m.walkover = true;
            }
        }
    }
}

/// O'ynalishi kerak, lekin stoli hali ochilmagan juftliklar.
pub fn ready(rounds: &[Vec<Match>]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (r, list) in rounds.iter().enumerate() {
        for (i, m) in list.iter().enumerate() {
            if m.a.is_some() && m.b.is_some() && m.winner.is_none() && !m.void && m.code.is_none() {
                out.push((r, i));
            }
        }
    }
    out
}

/// Finalga hech kim kelmadi: chempion bo'lmaydi.
fn nobody_won(rounds: &[Vec<Match>]) -> bool {
    rounds.last().and_then(|r| r.first()).is_some_and(|m| m.void && m.winner.is_none())
}

pub fn champion(rounds: &[Vec<Match>]) -> Option<i64> {
    rounds.last().and_then(|r| r.first()).and_then(|m| m.winner)
}

fn loser(m: &Match) -> Option<i64> {
    let w = m.winner?;
    [m.a, m.b].into_iter().flatten().find(|&p| p != w)
}

/// Sovrin taqsimoti. 2 kishi: hammasi chempionga. 4 o'rin: 70/30.
/// 8 va undan ko'p: 50/25/12,5/12,5 (yarim finalda yutqazganlar).
/// Yaxlitlashdan qolgan tanga chempionga.
pub fn prizes(pool: i64, rounds: &[Vec<Match>]) -> Vec<(i64, i64)> {
    let Some(champ) = champion(rounds) else { return Vec::new() };
    let n = rounds.first().map_or(0, |r| r.len() * 2);
    let fin = &rounds[rounds.len() - 1][0];
    let mut out = Vec::new();
    let mut rest = pool;
    if n >= 4 {
        if let Some(r) = loser(fin) {
            let share = if n == 4 { pool * 30 / 100 } else { pool / 4 };
            out.push((r, share));
            rest -= share;
        }
    }
    if n >= 8 {
        for m in &rounds[rounds.len() - 2] {
            if let Some(l) = loser(m) {
                out.push((l, pool / 8));
                rest -= pool / 8;
            }
        }
    }
    out.insert(0, (champ, rest));
    out
}

pub fn validate(req: &NewTour) -> Result<(), ApiError> {
    let bad = |m: &str| Err(ApiError::new(ErrorCode::BadRequest, m));
    if !SIZES.contains(&req.size) {
        return bad("turnir hajmi: 4, 8, 16 yoki 32");
    }
    if !FEES.contains(&req.fee) {
        return bad("badal noto'g'ri");
    }
    if !DELAYS.contains(&req.delay_min) {
        return bad("boshlanish vaqti noto'g'ri");
    }
    if !(0..=MAX_BONUS).contains(&req.bonus) || (req.bonus > 0 && !req.official) {
        return bad("qo'shimcha sovrin faqat rasmiy turnirda");
    }
    Ok(())
}

fn entrant(p: &PlayerInfo, lang: Option<String>) -> Entrant {
    Entrant { id: p.id, name: p.name.clone(), photo: p.photo.clone(), lang }
}

fn new_id() -> String {
    let mut rng = rand::rng();
    (0..ID_LEN).map(|_| ID_ALPHABET[rng.random_range(0..ID_ALPHABET.len())] as char).collect()
}

pub fn normalize_id(raw: &str) -> Option<String> {
    let id = raw.trim().to_ascii_uppercase();
    (id.len() == ID_LEN && id.bytes().all(|b| ID_ALPHABET.contains(&b))).then_some(id)
}

/// Turnir o'yini stoli sozlamasi: ikki kishi, tez Bura (6 jarima ochko).
fn match_settings(game: GameKind) -> TableSettings {
    TableSettings {
        game,
        players: 2,
        mode: TableMode::Friends,
        penalty_limit: 6,
        closed_discards: false,
        passing: false,
        teams: false,
        voice: false,
        stake: 0,
    }
}

// ---------- saqlash ----------

#[derive(Default)]
pub(crate) struct MemTours {
    rows: HashMap<String, (String, serde_json::Value)>,
}

impl Bank {
    pub async fn save_tour(&self, t: &Tour) -> Result<(), BankError> {
        let data = serde_json::to_value(t).map_err(|e| BankError::Unavailable(e.to_string()))?;
        match &self.store {
            crate::bank::Store::Memory(m) => {
                m.lock().expect("qulf").tours.rows.insert(t.id.clone(), (t.status.as_str().to_string(), data));
            }
            crate::bank::Store::Pg(pool) => {
                sqlx::query(
                    "insert into tournaments (id, status, data, updated_at) values ($1, $2, $3, now())
                     on conflict (id) do update set status = excluded.status, data = excluded.data, updated_at = now()",
                )
                .bind(&t.id)
                .bind(t.status.as_str())
                .bind(&data)
                .execute(pool)
                .await?;
            }
        }
        Ok(())
    }

    /// Davom etayotgan va yaqinda tugagan turnirlar.
    pub async fn load_tours(&self) -> Result<Vec<Tour>, BankError> {
        let rows: Vec<serde_json::Value> = match &self.store {
            crate::bank::Store::Memory(m) => {
                m.lock().expect("qulf").tours.rows.values().map(|(_, v)| v.clone()).collect()
            }
            crate::bank::Store::Pg(pool) => {
                sqlx::query_scalar(
                    "select data from tournaments
                     where status in ('registering', 'running') or updated_at > now() - interval '1 day'",
                )
                .fetch_all(pool)
                .await?
            }
        };
        let now = unix_now();
        Ok(rows
            .into_iter()
            .filter_map(|v| match serde_json::from_value::<Tour>(v) {
                Ok(t) => Some(t),
                Err(e) => {
                    tracing::error!(error = %e, "turnirni o'qib bo'lmadi");
                    None
                }
            })
            .filter(|t| t.active() || t.finished_at.is_some_and(|f| now - f < KEEP_FINISHED))
            .collect())
    }
}

// ---------- xizmat ----------

type Reply<T> = oneshot::Sender<Result<T, ApiError>>;

enum Cmd {
    Create { by: PlayerInfo, lang: Option<String>, req: NewTour, reply: Reply<TourView> },
    Join { player: PlayerInfo, lang: Option<String>, id: String, reply: Reply<TourView> },
    Leave { player: i64, id: String, reply: Reply<TourView> },
    Start { player: i64, admin: bool, id: String, reply: Reply<TourView> },
    Cancel { player: i64, admin: bool, id: String, reply: Reply<TourView> },
    Get { id: String, reply: Reply<TourView> },
    List { player: i64, reply: Reply<Vec<TourView>> },
    Daily,
}

/// Turnir xizmatiga murojaat.
#[derive(Clone)]
pub struct Tours {
    tx: mpsc::Sender<Cmd>,
}

pub struct Deps {
    pub bank: Bank,
    pub registry: Arc<Registry>,
    pub hub: Arc<Hub>,
    pub telegram: Option<Arc<Telegram>>,
    /// O'yinchi o'yin stoliga shuncha vaqtda kelishi kerak.
    pub join_window: Duration,
    /// «Boshlash» bosilgandan boshlanguncha.
    pub start_in: Duration,
}

/// O'yinchilari hali yig'ilmagan juftlik: kelmagani qayta-qayta chaqiriladi.
struct Waiting {
    tour: String,
    round: usize,
    idx: usize,
    since: std::time::Instant,
    /// Ilovada turib chaqiruvni olganlar (chiqib, qayta kirsa yana oladi).
    rung: HashSet<i64>,
    /// Kimga botdan nechta xabar ketgan.
    written: HashMap<i64, u8>,
}

fn down() -> ApiError {
    ApiError::new(ErrorCode::Unavailable, "turnir xizmati ishlamayapti")
}

fn not_found() -> ApiError {
    ApiError::new(ErrorCode::NotFound, "turnir topilmadi")
}

impl Tours {
    pub fn start(deps: Deps) -> Tours {
        let (tx, rx) = mpsc::channel(256);
        let (rep_tx, rep_rx) = mpsc::channel(256);
        tokio::spawn(run(deps, rx, rep_tx, rep_rx));
        Tours { tx }
    }

    /// Kunlik turnirni yoqish: har kuni o'zi ochiladi (`DAILY_AT`).
    pub async fn daily(&self) {
        let _ = self.tx.send(Cmd::Daily).await;
    }

    async fn ask<T>(&self, make: impl FnOnce(Reply<T>) -> Cmd) -> Result<T, ApiError> {
        let (reply, rx) = oneshot::channel();
        self.tx.send(make(reply)).await.map_err(|_| down())?;
        tokio::time::timeout(Duration::from_secs(20), rx).await.map_err(|_| down())?.map_err(|_| down())?
    }

    pub async fn create(&self, by: PlayerInfo, lang: Option<String>, req: NewTour) -> Result<TourView, ApiError> {
        self.ask(|reply| Cmd::Create { by, lang, req, reply }).await
    }
    pub async fn join(&self, player: PlayerInfo, lang: Option<String>, id: String) -> Result<TourView, ApiError> {
        self.ask(|reply| Cmd::Join { player, lang, id, reply }).await
    }
    pub async fn leave(&self, player: i64, id: String) -> Result<TourView, ApiError> {
        self.ask(|reply| Cmd::Leave { player, id, reply }).await
    }
    pub async fn start_now(&self, player: i64, admin: bool, id: String) -> Result<TourView, ApiError> {
        self.ask(|reply| Cmd::Start { player, admin, id, reply }).await
    }
    pub async fn cancel(&self, player: i64, admin: bool, id: String) -> Result<TourView, ApiError> {
        self.ask(|reply| Cmd::Cancel { player, admin, id, reply }).await
    }
    pub async fn get(&self, id: String) -> Result<TourView, ApiError> {
        self.ask(|reply| Cmd::Get { id, reply }).await
    }
    pub async fn list(&self, player: i64) -> Result<Vec<TourView>, ApiError> {
        self.ask(|reply| Cmd::List { player, reply }).await
    }
}

struct Service {
    deps: Deps,
    tours: HashMap<String, Tour>,
    reports: mpsc::Sender<MatchReport>,
    daily: bool,
    waiting: HashMap<String, Waiting>,
    posted: mpsc::Sender<Posted>,
}

/// Guruhga chiqqan taklif: turnir, guruh va xabar raqami.
type Posted = (String, (i64, i64));

async fn run(
    deps: Deps,
    mut rx: mpsc::Receiver<Cmd>,
    rep_tx: mpsc::Sender<MatchReport>,
    mut rep_rx: mpsc::Receiver<MatchReport>,
) {
    let (posted, mut post_rx) = mpsc::channel(16);
    let mut svc =
        Service { deps, tours: HashMap::new(), reports: rep_tx, daily: false, waiting: HashMap::new(), posted };
    svc.recover().await;
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            cmd = rx.recv() => match cmd {
                Some(cmd) => svc.handle(cmd).await,
                None => break,
            },
            Some(r) = rep_rx.recv() => svc.report(r).await,
            Some((id, post)) = post_rx.recv() => svc.posted(&id, post).await,
            _ = tick.tick() => svc.tick().await,
        }
    }
}

impl Service {
    /// Bazadan tiklash. Uzilgan o'yinlar qaytadan ochiladi.
    async fn recover(&mut self) {
        let list = loop {
            match self.deps.bank.load_tours().await {
                Ok(l) => break l,
                Err(e) => {
                    tracing::warn!(error = ?e, "turnirlarni o'qib bo'lmadi, qayta urinaman");
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            }
        };
        for mut t in list {
            for m in t.rounds.iter_mut().flatten() {
                if m.winner.is_none() && !m.void {
                    m.code = None;
                }
            }
            if t.status == TourStatus::Running {
                tracing::info!(tour = %t.id, "turnir tiklandi");
            }
            self.tours.insert(t.id.clone(), t);
        }
    }

    async fn save(&self, id: &str) {
        let Some(t) = self.tours.get(id) else { return };
        for attempt in 1..=3u64 {
            match self.deps.bank.save_tour(t).await {
                Ok(()) => return,
                Err(e) => {
                    tracing::warn!(tour = %id, attempt, error = ?e, "turnir yozilmadi");
                    tokio::time::sleep(Duration::from_millis(300 * attempt)).await;
                }
            }
        }
    }

    /// O'zgarish: bazaga yozish va qatnashchilarga yuborish.
    async fn changed(&self, id: &str) {
        self.save(id).await;
        let Some(t) = self.tours.get(id) else { return };
        let msg = ServerMsg::Tour { tour: t.view(unix_now()) };
        for p in t.audience() {
            self.deps.hub.send(p, &msg);
        }
    }

    fn view(&self, id: &str) -> Result<TourView, ApiError> {
        self.tours.get(id).map(|t| t.view(unix_now())).ok_or_else(not_found)
    }

    async fn handle(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Create { by, lang, req, reply } => {
                let _ = reply.send(self.create(by, lang, req).await);
            }
            Cmd::Join { player, lang, id, reply } => {
                let _ = reply.send(self.join(player, lang, &id).await);
            }
            Cmd::Leave { player, id, reply } => {
                let _ = reply.send(self.leave(player, &id).await);
            }
            Cmd::Start { player, admin, id, reply } => {
                let r = match self.tours.get(&id) {
                    None => Err(not_found()),
                    Some(t) if t.creator != player && !admin => {
                        Err(ApiError::new(ErrorCode::Forbidden, "turnirni faqat uni ochgan boshlaydi"))
                    }
                    Some(t) if t.status != TourStatus::Registering => {
                        Err(ApiError::new(ErrorCode::Started, "turnir allaqachon boshlangan"))
                    }
                    Some(t) if t.players.len() < 2 => {
                        Err(ApiError::new(ErrorCode::BadRequest, "boshlash uchun kamida 2 o'yinchi kerak"))
                    }
                    Some(_) => {
                        self.begin_soon(&id).await;
                        self.view(&id)
                    }
                };
                let _ = reply.send(r);
            }
            Cmd::Cancel { player, admin, id, reply } => {
                let r = match self.tours.get(&id) {
                    None => Err(not_found()),
                    Some(t) if t.creator != player && !admin => {
                        Err(ApiError::new(ErrorCode::Forbidden, "turnirni faqat uni ochgan bekor qiladi"))
                    }
                    Some(t) if t.status != TourStatus::Registering => {
                        Err(ApiError::new(ErrorCode::Started, "boshlangan turnirni bekor qilib bo'lmaydi"))
                    }
                    Some(_) => {
                        self.cancel(&id).await;
                        self.view(&id)
                    }
                };
                let _ = reply.send(r);
            }
            Cmd::Daily => {
                self.daily = true;
                self.open_daily().await;
            }
            Cmd::Get { id, reply } => {
                let _ = reply.send(self.view(&id));
            }
            Cmd::List { player, reply } => {
                let now = unix_now();
                // Hech kim yig'ilmagan kunlik turnir ro'yxatda osilib turmaydi.
                let shown = |t: &&Tour| {
                    (t.official && !(t.daily() && t.status == TourStatus::Cancelled))
                        || t.joined(player)
                        || t.creator == player
                };
                let mut list: Vec<&Tour> = self.tours.values().filter(shown).collect();
                list.sort_by_key(|t| {
                    (t.status as u8, if t.active() { t.starts_at } else { -t.finished_at.unwrap_or(0) })
                });
                list.truncate(40);
                let _ = reply.send(Ok(list.into_iter().map(|t| t.view(now)).collect()));
            }
        }
    }

    async fn create(&mut self, by: PlayerInfo, lang: Option<String>, req: NewTour) -> Result<TourView, ApiError> {
        validate(&req)?;
        let active = |official: bool| self.tours.values().filter(move |t| t.active() && t.official == official);
        if req.official {
            if active(true).count() >= 20 {
                return Err(ApiError::new(ErrorCode::Limit, "rasmiy turnirlar juda ko'p"));
            }
        } else if active(false).filter(|t| t.creator == by.id).count() >= MAX_OWN {
            return Err(ApiError::new(ErrorCode::Limit, "bir vaqtda ko'pi bilan 2 ta turnir ochish mumkin"));
        }
        let id = loop {
            let id = new_id();
            if !self.tours.contains_key(&id) {
                break id;
            }
        };
        let now = unix_now();
        let name = req.name.as_deref().map(clean_name).filter(|n| n != "O‘yinchi" && !n.is_empty());
        let t = Tour {
            name: name.unwrap_or_else(|| format!("Turnir {}", &id[..4])),
            id: id.clone(),
            game: req.game,
            size: req.size,
            fee: req.fee,
            bonus: req.bonus,
            official: req.official,
            creator: by.id,
            creator_name: by.name.clone(),
            created_at: now,
            starts_at: now + req.delay_min * 60,
            status: TourStatus::Registering,
            players: Vec::new(),
            rounds: Vec::new(),
            champion: None,
            payouts: Vec::new(),
            finished_at: None,
            reminded: false,
            called: false,
            cried: None,
            post: None,
        };
        // Yopiq turnirni ochgan o'zi birinchi qatnashchi.
        if !req.official && t.fee > 0 {
            self.deps.bank.hold(&t.pot(), by.id, t.fee).await?;
        }
        let official = t.official;
        self.tours.insert(id.clone(), t);
        if !official {
            self.tours.get_mut(&id).expect("bor").players.push(entrant(&by, lang));
        }
        tracing::info!(tour = %id, official, by = by.id, "turnir ochildi");
        self.changed(&id).await;
        self.view(&id)
    }

    async fn join(&mut self, player: PlayerInfo, lang: Option<String>, id: &str) -> Result<TourView, ApiError> {
        let t = self.tours.get(id).ok_or_else(not_found)?;
        if t.joined(player.id) {
            return self.view(id);
        }
        if t.status != TourStatus::Registering {
            return Err(ApiError::new(ErrorCode::Started, "ro'yxatdan o'tish yopilgan"));
        }
        if t.players.len() >= t.size {
            return Err(ApiError::new(ErrorCode::Full, "turnirda bo'sh o'rin yo'q"));
        }
        if t.fee > 0 {
            let balance = self.deps.bank.hold(&t.pot(), player.id, t.fee).await?;
            self.deps.hub.send(player.id, &ServerMsg::Balance { balance });
        }
        let t = self.tours.get_mut(id).expect("bor");
        t.players.push(entrant(&player, lang));
        // Kunlik turnir to'lsa ham e'lon qilingan vaqtida boshlanadi.
        let full = t.players.len() >= t.size && !t.daily();
        if full {
            self.begin_soon(id).await;
        } else {
            self.changed(id).await;
        }
        self.view(id)
    }

    async fn leave(&mut self, player: i64, id: &str) -> Result<TourView, ApiError> {
        let t = self.tours.get(id).ok_or_else(not_found)?;
        if !t.joined(player) {
            return Err(ApiError::new(ErrorCode::NotSeated, "siz bu turnirda emassiz"));
        }
        if t.status != TourStatus::Registering {
            return Err(ApiError::new(ErrorCode::Started, "turnir boshlangan, chiqib bo'lmaydi"));
        }
        if t.fee > 0 {
            if let Some(balance) = self.deps.bank.release(&t.pot(), player).await? {
                self.deps.hub.send(player, &ServerMsg::Balance { balance });
            }
        }
        self.tours.get_mut(id).expect("bor").players.retain(|p| p.id != player);
        self.changed(id).await;
        self.view(id)
    }

    /// Qatnashchilarga aytib, bir necha soniyadan keyin boshlash (tayyor turishga ulgurishsin).
    async fn begin_soon(&mut self, id: &str) {
        let start_in = self.deps.start_in.as_secs() as i64;
        let Some(t) = self.tours.get_mut(id) else { return };
        if start_in == 0 {
            return self.begin(id).await;
        }
        let at = unix_now() + start_in;
        if t.starts_at <= at {
            return self.changed(id).await; // sanoq allaqachon ketyapti
        }
        t.starts_at = at;
        t.reminded = true;
        t.called = true;
        self.changed(id).await;
        self.call_all(id);
    }

    /// «Hozir boshlanadi»: ilovadagilarga oyna, chiqib ketganlarga bot xabari.
    fn call_all(&self, id: &str) {
        let Some(t) = self.tours.get(id) else { return };
        let in_s = (t.starts_at - unix_now()).max(0);
        let msg = ServerMsg::TourSoon { tour: t.id.clone(), name: t.name.clone(), in_s };
        let away = t.players.iter().filter(|p| !self.deps.hub.send(p.id, &msg)).cloned().collect();
        let link = crate::friends::Start { tour: Some(t.id.clone()), ..Default::default() };
        let name = t.name.clone();
        self.write(away, link, move |lang| match lang {
            Lang::Uz => (format!("🏆 «{name}» boshlanyapti! Tezroq kiring, raqibingiz tayyor."), "🃏 Kirish"),
            Lang::Ru => (format!("🏆 «{name}» начинается! Заходите скорее, соперник готов."), "🃏 Войти"),
            Lang::En => (format!("🏆 «{name}» is starting! Hurry in, your opponent is ready."), "🃏 Enter"),
        });
    }

    /// Bot xabarlari orqa fonda, har kimga o'z tilida.
    fn write(
        &self,
        to: Vec<Entrant>,
        link: crate::friends::Start,
        text: impl Fn(Lang) -> (String, &'static str) + Send + 'static,
    ) {
        let Some(tg) = self.deps.telegram.clone() else { return };
        tokio::spawn(async move {
            for p in to.iter().filter(|p| p.id > 0) {
                let (text, button) = text(Lang::from_code(p.lang.as_deref()));
                if let Err(e) = tg.send_app_message(p.id, &text, button, &link).await {
                    tracing::debug!(player = p.id, error = %e, "turnir xabari yuborilmadi");
                }
            }
        });
    }

    /// Ro'yxat yopildi: qavs tuziladi va birinchi o'yinlar ochiladi.
    async fn begin(&mut self, id: &str) {
        let Some(t) = self.tours.get_mut(id) else { return };
        if t.players.len() < 2 {
            return self.cancel(id).await;
        }
        let mut ids: Vec<i64> = t.players.iter().map(|p| p.id).collect();
        ids.shuffle(&mut rand::rng());
        t.rounds = bracket(&ids);
        resolve(&mut t.rounds);
        t.status = TourStatus::Running;
        t.starts_at = t.starts_at.min(unix_now());
        tracing::info!(tour = %id, players = ids.len(), "turnir boshlandi");
        self.spawn_ready(id).await;
        self.changed(id).await;
    }

    async fn cancel(&mut self, id: &str) {
        let Some(t) = self.tours.get_mut(id) else { return };
        t.status = TourStatus::Cancelled;
        t.finished_at = Some(unix_now());
        let pot = t.pot();
        if t.fee > 0 {
            match self.deps.bank.refund_table(&pot.table_uid).await {
                Ok(list) => {
                    for (p, balance) in list {
                        self.deps.hub.send(p, &ServerMsg::Balance { balance });
                    }
                }
                Err(e) => tracing::error!(tour = %id, error = ?e, "turnir badallari qaytarilmadi"),
            }
        }
        tracing::info!(tour = %id, "turnir bekor qilindi");
        self.changed(id).await;
    }

    /// Tayyor juftliklarga stol ochish va o'yinchilarni chaqirish.
    async fn spawn_ready(&mut self, id: &str) {
        let Some(t) = self.tours.get(id) else { return };
        let todo = ready(&t.rounds);
        for (r, idx) in todo {
            let t = self.tours.get(id).expect("bor");
            let m = &t.rounds[r][idx];
            let (a, b) = (m.a.expect("bor"), m.b.expect("bor"));
            let players = [PlayerInfo::new(a, t.name_of(a)), PlayerInfo::new(b, t.name_of(b))];
            let tour_ref = MatchRef {
                tour: id.to_string(),
                round: r,
                idx,
                join_by: std::time::Instant::now() + self.deps.join_window,
            };
            let code =
                match self.deps.registry.create_match(match_settings(t.game), &players, tour_ref, self.reports.clone())
                {
                    Ok(c) => c,
                    Err(e) => {
                        tracing::error!(tour = %id, error = ?e, "turnir stoli ochilmadi");
                        continue;
                    }
                };
            let t = self.tours.get_mut(id).expect("bor");
            t.rounds[r][idx].code = Some(code.clone());
            let wait = Waiting {
                tour: id.to_string(),
                round: r,
                idx,
                since: std::time::Instant::now(),
                rung: HashSet::new(),
                written: HashMap::new(),
            };
            self.waiting.insert(code, wait);
        }
        self.gather();
    }

    /// O'yini tayyor, lekin stolga kirmaganlarni chaqirish: ilovada bo'lsa darhol oyna, bo'lmasa bot xabari.
    /// Ilova orqada qolib «ulangan» ko'rinsa ham 30 soniyadan keyin yoziladi, bir daqiqa qolganda yana.
    fn gather(&mut self) {
        let window = self.deps.join_window;
        let (hub, registry, tours) = (&self.deps.hub, &self.deps.registry, &self.tours);
        let mut letters = Vec::new();
        self.waiting.retain(|code, w| {
            let Some(t) = tours.get(&w.tour) else { return false };
            let m = &t.rounds[w.round][w.idx];
            let Some(table) = registry.summary(code).filter(|s| s.stage == Stage::Waiting) else { return false };
            let (Some(a), Some(b)) = (m.a, m.b) else { return false };
            let gone = w.since.elapsed();
            for (me, other) in [(a, b), (b, a)] {
                if table.people.contains(&me) {
                    continue;
                }
                let online = hub.is_online(me);
                if !online {
                    w.rung.remove(&me);
                } else if !w.rung.contains(&me) {
                    let msg = ServerMsg::TourMatch {
                        tour: t.id.clone(),
                        name: t.name.clone(),
                        round: w.round,
                        rounds: t.rounds.len(),
                        code: code.clone(),
                        opponent: t.name_of(other),
                        join_in_s: window.saturating_sub(gone).as_secs(),
                    };
                    if hub.send(me, &msg) {
                        w.rung.insert(me);
                    }
                }
                let written = w.written.entry(me).or_default();
                let due = match *written {
                    0 => !online || gone >= window / 6,
                    1 => gone >= window * 2 / 3,
                    _ => false,
                };
                if due {
                    *written = if gone >= window * 2 / 3 { 2 } else { 1 };
                    let left = window.saturating_sub(gone).as_secs();
                    letters.push((t.id.clone(), me, t.name_of(other), code.clone(), w.round, left));
                }
            }
            true
        });
        for (tour, me, opponent, code, round, left) in letters {
            let t = &self.tours[&tour];
            let to = t.players.iter().filter(|p| p.id == me).cloned().collect();
            let link = crate::friends::Start { join: Some(code), ..Default::default() };
            let (name, total) = (t.name.clone(), t.rounds.len());
            let min = (left + 30) / 60;
            self.write(to, link, move |lang| match lang {
                Lang::Uz => (
                    format!(
                        "🏆 «{name}»: {}. Raqibingiz {opponent}. {} ichida kiring, kirmasangiz raqib o‘tib ketadi.",
                        stage_name(round, total, None),
                        if min > 0 { format!("{min} daqiqa") } else { "Yarim daqiqa".into() }
                    ),
                    "🃏 O‘ynash",
                ),
                Lang::Ru => (
                    format!(
                        "🏆 «{name}»: {}. Ваш соперник {opponent}. Войдите за {}, иначе дальше пройдёт он.",
                        stage_name(round, total, Some("ru")),
                        if min > 0 { format!("{min} мин") } else { "полминуты".into() }
                    ),
                    "🃏 Играть",
                ),
                Lang::En => (
                    format!(
                        "🏆 «{name}»: {}. Your opponent is {opponent}. Join within {} or they go through.",
                        stage_name(round, total, Some("en")),
                        if min > 0 { format!("{min} min") } else { "half a minute".into() }
                    ),
                    "🃏 Play",
                ),
            });
        }
    }

    async fn report(&mut self, r: MatchReport) {
        let Some(t) = self.tours.get_mut(&r.tour) else { return };
        let Some(m) = t.rounds.get_mut(r.round).and_then(|l| l.get_mut(r.idx)) else { return };
        if m.code.as_deref() != Some(r.code.as_str()) || m.winner.is_some() {
            return;
        }
        match r.winner {
            Some(w) if Some(w) == m.a || Some(w) == m.b => {
                m.winner = Some(w);
                m.walkover = r.walkover;
            }
            None if r.walkover => m.void = true,
            _ => {
                m.replays += 1;
                if m.replays >= MAX_REPLAYS {
                    m.winner = m.a;
                } else {
                    m.code = None;
                }
            }
        }
        resolve(&mut t.rounds);
        if nobody_won(&t.rounds) {
            // Hech kim kelmadi: sovrin ham yo'q, badallar qaytadi.
            return self.cancel(&r.tour).await;
        }
        if champion(&t.rounds).is_some() {
            self.finish(&r.tour).await;
        } else {
            self.spawn_ready(&r.tour).await;
        }
        self.changed(&r.tour).await;
    }

    /// Chempion aniqlandi: bank taqsimlanadi. Xato bo'lsa keyingi tikda qayta.
    async fn finish(&mut self, id: &str) {
        let Some(t) = self.tours.get(id) else { return };
        let Some(champ) = champion(&t.rounds) else { return };
        let payouts = if t.fee > 0 { prizes(pool(t.fee, t.players.len()), &t.rounds) } else { Vec::new() };
        let bank = self.deps.bank.clone();
        let pot = t.pot();
        let mut balances = Vec::new();
        if t.fee > 0 {
            match bank.settle_split(&pot, &payouts).await {
                Ok(b) => balances.extend(b),
                Err(e) => {
                    tracing::error!(tour = %id, error = ?e, "turnir banki taqsimlanmadi");
                    return;
                }
            }
        }
        if t.bonus > 0 {
            match bank.grant(&format!("prize:{id}"), "prize", champ, t.bonus, Some(id)).await {
                Ok(Some(b)) => balances.push((champ, b)),
                Ok(None) => {}
                Err(e) => {
                    tracing::error!(tour = %id, error = ?e, "turnir sovrini berilmadi");
                    return;
                }
            }
        }
        for (p, balance) in balances {
            self.deps.hub.send(p, &ServerMsg::Balance { balance });
        }
        let t = self.tours.get_mut(id).expect("bor");
        t.champion = Some(champ);
        t.payouts = payouts;
        if t.bonus > 0 {
            match t.payouts.iter_mut().find(|p| p.0 == champ) {
                Some(p) => p.1 += t.bonus,
                None => t.payouts.insert(0, (champ, t.bonus)),
            }
        }
        t.status = TourStatus::Finished;
        t.finished_at = Some(unix_now());
        tracing::info!(tour = %id, champion = champ, "turnir tugadi");
    }

    /// Navbatdagi kunlik turnir ro'yxatda turadi: Bura va Durak kunma-kun almashadi.
    /// Raqami kundan yasaladi, shuning uchun bir kunga ikkitasi ochilmaydi.
    async fn open_daily(&mut self) {
        if !self.daily {
            return;
        }
        let now = unix_now();
        let (id, game, starts_at) = daily_slot(now);
        if self.tours.contains_key(&id) {
            return;
        }
        let t = Tour {
            id: id.clone(),
            name: "KartaXona kubogi".into(),
            game,
            size: 32,
            fee: 0,
            bonus: DAILY_BONUS,
            official: true,
            creator: DAILY_CREATOR,
            creator_name: "KartaXona".into(),
            created_at: now,
            starts_at,
            status: TourStatus::Registering,
            players: Vec::new(),
            rounds: Vec::new(),
            champion: None,
            payouts: Vec::new(),
            finished_at: None,
            reminded: false,
            called: false,
            cried: None,
            post: None,
        };
        self.tours.insert(id.clone(), t);
        self.save(&id).await;
    }

    /// «10 daqiqadan keyin boshlanadi»: kelmaganlar texnik mag'lub bo'lib qolmasin.
    async fn remind(&mut self, id: &str) {
        let Some(t) = self.tours.get_mut(id) else { return };
        t.reminded = true;
        let t = t.clone();
        self.save(id).await;
        let min = ((t.starts_at - unix_now()) as f64 / 60.0).round().max(1.0) as i64;
        let link = crate::friends::Start { tour: Some(t.id.clone()), ..Default::default() };
        let away = t.players.iter().filter(|p| !self.deps.hub.is_online(p.id)).cloned().collect();
        self.write(away, link, move |lang| match lang {
            Lang::Uz => {
                (format!("🏆 «{}» {min} daqiqadan keyin boshlanadi. Raqiblar yig‘ilyapti!", t.name), "🃏 Kirish")
            }
            Lang::Ru => (format!("🏆 «{}» начнётся через {min} мин. Соперники уже собираются!", t.name), "🃏 Войти"),
            Lang::En => (format!("🏆 «{}» starts in {min} min. Your rivals are gathering!", t.name), "🃏 Enter"),
        });
    }

    /// Hammaga ochiq turnirlarni guruhga aytish: yangisi chiqqach eskisi o'chadi, boshlangach hech biri qolmaydi.
    async fn cry(&mut self) {
        let now = unix_now();
        let on = self.deps.registry.announces() && self.deps.registry.crier().ready();
        let mut changed = Vec::new();
        for t in self.tours.values_mut() {
            if !t.recruiting() {
                if let Some(post) = t.post.take() {
                    erase(&self.deps.registry, post);
                    changed.push(t.id.clone());
                }
                continue;
            }
            let Some(mark) = t.cry_due(now).filter(|_| on) else { continue };
            t.cried = Some(mark);
            changed.push(t.id.clone());
            let (registry, done, id) = (Arc::clone(&self.deps.registry), self.posted.clone(), t.id.clone());
            let (title, text) = t.group_text(now);
            tokio::spawn(async move {
                let link = crate::friends::Start { tour: Some(id.clone()), ..Default::default() };
                if let Some(post) = registry.crier().send(&title, &text, "🏆 Turnirni ochish", &link).await {
                    tracing::info!(tour = %id, mark, "turnir guruhga aytildi");
                    let _ = done.send((id, post)).await;
                }
            });
        }
        for id in changed {
            self.save(&id).await;
        }
    }

    async fn posted(&mut self, id: &str, post: (i64, i64)) {
        let old = match self.tours.get_mut(id) {
            Some(t) if t.recruiting() => t.post.replace(post),
            _ => Some(post), // yuborilguncha turnir boshlanib ketdi
        };
        if let Some(old) = old {
            erase(&self.deps.registry, old);
        }
        self.save(id).await;
    }

    async fn tick(&mut self) {
        let now = unix_now();
        self.open_daily().await;
        let ids: Vec<String> = self.tours.keys().cloned().collect();
        for id in ids {
            let Some(t) = self.tours.get(&id) else { continue };
            match t.status {
                TourStatus::Registering if now >= t.starts_at => self.begin(&id).await,
                TourStatus::Registering if t.call_due(now) => {
                    self.tours.get_mut(&id).expect("bor").called = true;
                    self.save(&id).await;
                    self.call_all(&id);
                }
                TourStatus::Registering if t.remind_due(now) => self.remind(&id).await,
                TourStatus::Running if nobody_won(&t.rounds) => self.cancel(&id).await,
                TourStatus::Running if champion(&t.rounds).is_some() => {
                    self.finish(&id).await;
                    self.changed(&id).await;
                }
                TourStatus::Running if !ready(&t.rounds).is_empty() => {
                    self.spawn_ready(&id).await;
                    self.changed(&id).await;
                }
                TourStatus::Finished | TourStatus::Cancelled
                    if t.finished_at.is_some_and(|f| now - f > KEEP_FINISHED) =>
                {
                    self.tours.remove(&id);
                }
                _ => {}
            }
        }
        self.gather();
        self.cry().await;
    }
}

fn erase(registry: &Arc<Registry>, (chat, id): (i64, i64)) {
    let registry = Arc::clone(registry);
    tokio::spawn(async move { registry.crier().erase(chat, id).await });
}

/// Navbatdagi kunlik turnir: raqami, o'yini va boshlanish vaqti.
fn daily_slot(now: i64) -> (String, GameKind, i64) {
    let day = (now - DAILY_AT).div_euclid(86_400) + 1;
    let mut id = String::from("KUB");
    for shift in [20, 15, 10, 5, 0] {
        id.push(ID_ALPHABET[(day >> shift) as usize & 31] as char);
    }
    let game = if day % 2 == 0 { GameKind::Bura } else { GameKind::Durak };
    (id, game, day * 86_400 + DAILY_AT)
}

/// Bosqich nomi: final, yarim final, chorak final yoki «N-bosqich».
pub fn stage_name(round: usize, total: usize, lang: Option<&str>) -> String {
    let left = total - round;
    let lang = lang.map(|l| &l[..l.len().min(2)]);
    match (left, lang) {
        (1, Some("ru")) => "финал".into(),
        (2, Some("ru")) => "полуфинал".into(),
        (3, Some("ru")) => "четвертьфинал".into(),
        (_, Some("ru")) => format!("{}-й раунд", round + 1),
        (1, Some("en")) => "final".into(),
        (2, Some("en")) => "semi-final".into(),
        (3, Some("en")) => "quarter-final".into(),
        (_, Some("en")) => format!("round {}", round + 1),
        (1, _) => "final".into(),
        (2, _) => "yarim final".into(),
        (3, _) => "chorak final".into(),
        _ => format!("{}-bosqich", round + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_tour_has_one_slot_a_day() {
        // 2026-12-25 15:59:59 UTC = 20:59:59 Toshkent: bugungi 21:00 turniri.
        let day = 20_812 * 86_400;
        let (a, game, at) = daily_slot(day + DAILY_AT - 1);
        assert_eq!(at, day + DAILY_AT);
        assert_eq!(normalize_id(&a).as_deref(), Some(a.as_str()));
        assert_eq!(daily_slot(day - 5 * 3_600).0, a);
        // Boshlanishi bilan ertangisi ochiladi, o'yini almashadi.
        let (b, next, later) = daily_slot(day + DAILY_AT);
        assert_eq!(later, at + 86_400);
        assert!(a != b && next != game);
    }

    fn play(rounds: &mut [Vec<Match>], pick: impl Fn(i64, i64) -> i64) {
        loop {
            resolve(rounds);
            let todo = ready(rounds);
            if todo.is_empty() {
                break;
            }
            for (r, i) in todo {
                let m = &mut rounds[r][i];
                m.winner = Some(pick(m.a.unwrap(), m.b.unwrap()));
            }
        }
    }

    #[test]
    fn bracket_sizes_and_byes() {
        let b = bracket(&[1, 2]);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0], vec![Match { a: Some(1), b: Some(2), ..Match::default() }]);

        let b = bracket(&[1, 2, 3]);
        assert_eq!(b.iter().map(Vec::len).collect::<Vec<_>>(), vec![2, 1]);
        let byes = b[0].iter().filter(|m| m.b.is_none()).count();
        assert_eq!(byes, 1);

        for k in 2..=32 {
            let ids: Vec<i64> = (1..=k).collect();
            let b = bracket(&ids);
            let n = (k as usize).next_power_of_two();
            assert_eq!(b[0].len(), n / 2, "{k}");
            let seated: Vec<i64> = b[0].iter().flat_map(|m| [m.a, m.b]).flatten().collect();
            assert_eq!(seated.len(), k as usize);
            assert!(b[0].iter().all(|m| m.a.is_some()), "har juftlikda kamida bitta o'yinchi: {k}");
        }
    }

    #[test]
    fn whole_tournament_reaches_champion() {
        for k in 2..=32i64 {
            let ids: Vec<i64> = (1..=k).collect();
            let mut b = bracket(&ids);
            play(&mut b, |a, b| a.max(b));
            assert_eq!(champion(&b), Some(k), "eng katta raqam yutadi: {k}");
        }
    }

    /// Kunlik turnir guruhga kun davomida aytib turiladi, tunda ochilganda emas.
    #[test]
    fn group_hears_about_a_tour_until_it_starts() {
        let start = 20_812 * 86_400 + DAILY_AT;
        let mut t: Tour = serde_json::from_value(serde_json::json!({
            "id": "KUB23456", "name": "KartaXona kubogi", "game": "durak", "size": 32, "fee": 0, "bonus": 50_000,
            "official": true, "creator": DAILY_CREATOR, "creator_name": "KartaXona", "created_at": start - 86_400,
            "starts_at": start, "status": "registering", "players": [], "rounds": [], "champion": null,
            "payouts": [], "finished_at": null
        }))
        .unwrap();
        let mut heard = Vec::new();
        for now in start - 86_400..=start {
            if let Some(mark) = t.cry_due(now) {
                t.cried = Some(mark);
                heard.push((start - now) / 60);
            }
        }
        assert_eq!(heard, [720, 360, 180, 60, 30, 15, 5, 1]);
        let (title, text) = t.group_text(start - 3_600);
        assert_eq!(title, "🏆 Turnirga taklif");
        for part in ["«KartaXona kubogi» · Durak", "Soat 21:00 da boshlanadi (1 soat qoldi)", "50 000 tanga", "bepul"]
        {
            assert!(text.contains(part), "{text}");
        }
        assert_eq!(t.group_text(start - 300).0, "⏳ Turnir 5 daqiqadan keyin boshlanadi!");
        t.cried = None;
        assert_eq!(t.cry_due(start - 10), None, "«Boshlash» bosilgan");
        t.official = false;
        assert_eq!(t.cry_due(start - 3_600), None, "faqat havola bilan kiriladigan turnir");
    }

    /// Juftlikka hech kim kelmasa g'olib o'ylab topilmaydi.
    #[test]
    fn empty_matches_have_no_winner() {
        let mut b = bracket(&[1, 2, 3, 4]);
        b[0][0].void = true;
        b[0][1].winner = Some(4);
        resolve(&mut b);
        assert_eq!((champion(&b), nobody_won(&b)), (Some(4), false), "raqibi yo'q finalchi yutadi");
        assert_eq!(prizes(380, &b), vec![(4, 380)]);

        let mut b = bracket(&[1, 2, 3, 4]);
        b[0][0].void = true;
        resolve(&mut b);
        assert!(champion(&b).is_none() && ready(&b) == [(0, 1)], "ikkinchi yarim hali o'ynaydi");
        b[0][1].void = true;
        resolve(&mut b);
        assert!(champion(&b).is_none() && nobody_won(&b));
        assert!(!nobody_won(&bracket(&[1, 2])));
    }

    #[test]
    fn prize_split() {
        let mut b = bracket(&[1, 2]);
        play(&mut b, |a, b| a.min(b));
        assert_eq!(prizes(190, &b), vec![(1, 190)]);

        let mut b = bracket(&[1, 2, 3, 4]);
        play(&mut b, |a, b| a.min(b));
        assert_eq!(prizes(380, &b), vec![(1, 266), (3, 114)], "1-2 va 3-4 juftliklar: finalda 1 va 3");

        let ids: Vec<i64> = (1..=8).collect();
        let mut b = bracket(&ids);
        play(&mut b, |a, b| a.min(b));
        let p = prizes(pool(1_000, 8), &b);
        assert_eq!(pool(1_000, 8), 7_600);
        assert_eq!(p[0], (1, 3_800));
        assert_eq!(p.iter().map(|x| x.1).sum::<i64>(), 7_600);
        assert_eq!(p.len(), 4);

        // 5 o'yinchi, 8 o'rin: yarim finalda raqibsiz o'tgan bo'lishi mumkin emas,
        // lekin taqsimot baribir bankdan oshmaydi.
        let mut b = bracket(&[1, 2, 3, 4, 5]);
        play(&mut b, |a, b| a.min(b));
        let p = prizes(pool(100, 5), &b);
        assert_eq!(p.iter().map(|x| x.1).sum::<i64>(), pool(100, 5));
    }

    #[test]
    fn ids_and_validation() {
        let id = new_id();
        assert_eq!(normalize_id(&id.to_lowercase()), Some(id));
        assert_eq!(normalize_id("ABC"), None);
        let req = |size, fee, delay, official, bonus| NewTour {
            game: GameKind::Bura,
            size,
            fee,
            delay_min: delay,
            name: None,
            official,
            bonus,
        };
        assert!(validate(&req(8, 100, 15, false, 0)).is_ok());
        assert!(validate(&req(6, 100, 15, false, 0)).is_err());
        assert!(validate(&req(8, 50, 15, false, 0)).is_err());
        assert!(validate(&req(8, 100, 7, false, 0)).is_err());
        assert!(validate(&req(8, 100, 15, false, 500)).is_err());
        assert!(validate(&req(8, 100, 15, true, 500)).is_ok());
        assert_eq!(stage_name(2, 3, None), "final");
        assert_eq!(stage_name(0, 3, Some("ru")), "четвертьфинал");
    }
}
