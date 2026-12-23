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

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use rand::seq::SliceRandom;
use rand::RngExt;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot};

use crate::actor::MatchReport;
use crate::auth::{clean_name, PlayerInfo};
use crate::bank::{unix_now, Bank, BankError, Pot, COMMISSION_PERCENT};
use crate::hub::Hub;
use crate::protocol::{ApiError, ErrorCode, GameKind, ServerMsg, TableMode, TableSettings};
use crate::registry::Registry;
use crate::table::MatchRef;
use crate::telegram::Telegram;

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
            tour: self.clone(),
        }
    }

    fn pot(&self) -> Pot {
        Pot { table_uid: format!("tour:{}", self.id), round: 0, code: self.id.clone() }
    }

    fn joined(&self, player: i64) -> bool {
        self.players.iter().any(|p| p.id == player)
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
    }
}

/// O'ynalishi kerak, lekin stoli hali ochilmagan juftliklar.
pub fn ready(rounds: &[Vec<Match>]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (r, list) in rounds.iter().enumerate() {
        for (i, m) in list.iter().enumerate() {
            if m.a.is_some() && m.b.is_some() && m.winner.is_none() && m.code.is_none() {
                out.push((r, i));
            }
        }
    }
    out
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
}

async fn run(
    deps: Deps,
    mut rx: mpsc::Receiver<Cmd>,
    rep_tx: mpsc::Sender<MatchReport>,
    mut rep_rx: mpsc::Receiver<MatchReport>,
) {
    let mut svc = Service { deps, tours: HashMap::new(), reports: rep_tx };
    svc.recover().await;
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    loop {
        tokio::select! {
            cmd = rx.recv() => match cmd {
                Some(cmd) => svc.handle(cmd).await,
                None => break,
            },
            Some(r) = rep_rx.recv() => svc.report(r).await,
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
                if m.winner.is_none() {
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
                        self.begin(&id).await;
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
            Cmd::Get { id, reply } => {
                let _ = reply.send(self.view(&id));
            }
            Cmd::List { player, reply } => {
                let now = unix_now();
                let mut list: Vec<&Tour> =
                    self.tours.values().filter(|t| t.official || t.joined(player) || t.creator == player).collect();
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
        let full = t.players.len() >= t.size;
        if full {
            self.begin(id).await;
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
        let total = t.rounds.len();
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
            let t = self.tours.get(id).expect("bor");
            for (me, other) in [(&players[0], &players[1]), (&players[1], &players[0])] {
                let msg = ServerMsg::TourMatch {
                    tour: id.to_string(),
                    name: t.name.clone(),
                    round: r,
                    rounds: total,
                    code: code.clone(),
                    opponent: other.name.clone(),
                    join_in_s: self.deps.join_window.as_secs(),
                };
                if !self.deps.hub.send(me.id, &msg) {
                    self.notify_telegram(t, me.id, &other.name, &code, r, total);
                }
            }
        }
    }

    /// Ilovasi yopiq o'yinchiga Telegram orqali xabar.
    fn notify_telegram(&self, t: &Tour, player: i64, opponent: &str, code: &str, round: usize, total: usize) {
        let Some(tg) = self.deps.telegram.clone() else { return };
        if player <= 0 {
            return;
        }
        let lang = t.players.iter().find(|p| p.id == player).and_then(|p| p.lang.clone());
        let stage = stage_name(round, total, lang.as_deref());
        let (text, button) = match lang.as_deref().map(|l| &l[..l.len().min(2)]) {
            Some("ru") => (
                format!("🏆 «{}»: {stage}. Ваш соперник — {opponent}. Войдите в течение 3 минут, иначе засчитается поражение.", t.name),
                "🃏 Играть",
            ),
            Some("en") => (
                format!("🏆 «{}»: {stage}. Your opponent is {opponent}. Join within 3 minutes or you lose by default.", t.name),
                "🃏 Play",
            ),
            _ => (
                format!("🏆 «{}»: {stage}. Raqibingiz — {opponent}. 3 daqiqa ichida kiring, aks holda mag‘lubiyat yoziladi.", t.name),
                "🃏 O‘ynash",
            ),
        };
        let link = crate::friends::Start { join: Some(code.to_string()), ..Default::default() };
        tokio::spawn(async move {
            if let Err(e) = tg.send_app_message(player, &text, button, &link).await {
                tracing::warn!(player, error = %e, "turnir xabari yuborilmadi");
            }
        });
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

    async fn tick(&mut self) {
        let now = unix_now();
        let ids: Vec<String> = self.tours.keys().cloned().collect();
        for id in ids {
            let Some(t) = self.tours.get(&id) else { continue };
            match t.status {
                TourStatus::Registering if now >= t.starts_at => self.begin(&id).await,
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
    }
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
