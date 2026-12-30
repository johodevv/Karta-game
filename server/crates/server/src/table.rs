//! Bitta stolning holati: o'rinlar, o'yin, taymerlar va botlar.
//!
//! Bu modulda tarmoq ham, tokio ham yo'q. Vaqt `now` parametri bilan
//! beriladi, shuning uchun hamma qoida testda to'g'ridan-to'g'ri tekshiriladi.
//! Tarmoq bilan bog'lash `actor.rs` da.

use std::time::{Duration, Instant};

use kartaxona_core::ai::{self, Dice, Effort};
use kartaxona_core::bot;
use kartaxona_core::bura::{
    BuraConfig, ComboLead, Deal, DealView, Event as BuraEvent, PlayView, Series, SeriesStatus, TrickView,
};
use kartaxona_core::card::deck36;
use kartaxona_core::durak::{Durak, DurakAction, DurakConfig, DurakEvent};
use kartaxona_core::Card;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{RngExt, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::auth::PlayerInfo;
use crate::bank::{HOUSE, STAKES};
use crate::grouptable::{GroupLink, GroupView, Win};
use crate::handover::SavedTable;
use crate::insight::LiveSeat;
use crate::protocol::{
    ApiError, BuraView, DealResult, DurakTableView, ErrorCode, GameKind, GameMove, GameView, SeatView, Stage,
    TableMode, TableSettings, TableSummary, TableView,
};
use crate::skill::Power;

/// Vaqt sozlamalari.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// Bot yurishidan oldingi pauza: o'yinchi nima bo'lganini ko'rib ulgursin.
    pub bot_delay: Duration,
    /// Odam yurishi uchun vaqt. Tugasa server o'zi xavfsiz yurish qiladi.
    pub turn_timeout: Duration,
    /// Bura'da tarqatish natijasini ko'rsatish uchun pauza (oxirgi qo'l yig'ilgandan keyin).
    pub next_deal_pause: Duration,
    /// Bura'da qo'l yopilgach (kesildi yoki yopildi): oxirgi karta tushadi, hamma kim nima
    /// bilan kesganini ko'radi, g'olib yig'ib oladi. Dastadan tarqatish vaqti ustiga qo'shiladi.
    pub trick_pause: Duration,
    /// Durak'da raund tugagach («Bito» yoki olindi) stol tozalanishi.
    pub round_pause: Duration,
    /// Dastadan bitta karta tarqatilishi (ko'p karta bo'lsa tezroq, `deal_time`).
    pub deal_card: Duration,
    /// Kimdadir kombinatsiya (Bura, Molodka va boshqalar) bo'lsa, hammaga
    /// ogohlantirish ko'rsatiladi va shuncha vaqtdan keyin server uning
    /// kartalarini o'zi yuradi.
    pub claim_window: Duration,
    /// Ketma-ket shuncha marta vaqt tugasa o'rinni bot boshqaradi.
    pub afk_takeover: u32,
    /// Turnir o'yiniga kelish uchun vaqt; kelmagan texnik mag'lub bo'ladi.
    pub tour_join: Duration,
    /// «Boshlash» bosilgach (yoki turnir to'lgach) qatnashchilarga shuncha vaqt beriladi.
    pub tour_start: Duration,
    /// Onlayn stol to'lgach o'yin boshlanishidan oldingi sanoq (5-4-3-2-1).
    /// Shu orada kimdir chiqib ketsa sanoq to'xtaydi va yana o'yinchi kutiladi.
    pub start_countdown: Duration,
    /// Kutish xonasida ulanishi uzilgan o'yinchi shuncha vaqtda qaytmasa o'rnidan
    /// chiqariladi (tikishi qaytadi). Hech kim qolmasa stol yopiladi.
    pub wait_grace: Duration,
    /// Onlayn stolda shuncha vaqt hech kim qo'shilmasa bo'sh o'rinlarga AI o'tiradi.
    pub ai_wait: Duration,
    /// Server yangilangandan keyin o'yinchilar shuncha vaqtda qayta ulanadi. Shu paytgacha hech kim
    /// «uzilgan» deb ko'rsatilmaydi.
    pub return_time: Duration,
    /// O'yin tugagach hech kim «Yana o'ynash»ni bosmasa, ilovasi ochiq odamning stoli ham shuncha turadi.
    pub done_keep: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            bot_delay: Duration::from_millis(900),
            turn_timeout: Duration::from_secs(30),
            // Bu vaqtlar mijozdagi ko'rsatish bilan bir xil (web/flow.js T): o'zgarsa ikkalasi o'zgaradi.
            next_deal_pause: Duration::from_millis(2900),
            trick_pause: Duration::from_millis(2700),
            round_pause: Duration::from_millis(950),
            deal_card: Duration::from_millis(140),
            claim_window: Duration::from_millis(2200),
            afk_takeover: 2,
            tour_join: Duration::from_secs(180),
            tour_start: Duration::from_secs(10),
            start_countdown: Duration::from_secs(5),
            // Taklif yuborish uchun Telegram'ga o'tib qaytishga yetadi.
            wait_grace: Duration::from_secs(120),
            ai_wait: Duration::from_secs(30),
            return_time: Duration::from_secs(8),
            done_keep: Duration::from_secs(120),
        }
    }
}

/// Yurish qo'lni (Durakda raundni) yopdimi. Mijoz buni ketma-ket ko'rsatadi (web/flow.js),
/// bot va vaqt hisobi shuncha kutadi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Closed {
    No,
    /// Bura: qo'l olindi, dastadan shuncha karta tarqatildi.
    Trick {
        drawn: usize,
    },
    /// Durak: raund tugadi. `card`: oxirgi harakat stolga karta qo'ygan (u ham ko'rinib tursin).
    Round {
        drawn: usize,
        card: bool,
    },
}

/// Natija oynasida ilovani yopgan raqib shuncha kutiladi (qayta kirishga ulgursin).
const REMATCH_GRACE: Duration = Duration::from_secs(12);
/// Stoldagi odamning kuchi bazadan o'qilguncha.
const AI_SKILL: i32 = 40;
/// Hech kim ko'rmayotgan o'yinda yurishlar orasi.
const DESERTED_STEP: Duration = Duration::from_millis(250);
/// AI bitta yurish uchun ko'pi bilan shuncha vaqt sarflaydi.
const AI_THINK: Duration = Duration::from_millis(25);

const BOT_NAMES: [&str; 6] = ["Anvar", "Dilnoza", "Jasur", "Malika", "Bekzod", "Nodira"];

/// AI raqibga ismi va rasmini bergan admin. AI faqat shunday nom bilan o'ynaydi (egasining qarori: to'qima
/// nomlar yo'q), nom bergan admin bo'lmasa umuman kelmaydi. Ismidan keyin doim «AI» yoziladi (`Seat::ai`):
/// odamlar tanga tikadi, raqibi kimligini bilishi kerak. Tikish ham shu adminning hamyonidan: AI yutsa
/// garov unga tushadi, yutqazsa undan ketadi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    pub id: i64,
    pub name: String,
    pub photo: Option<String>,
    /// Hamyonidagi tanga: AI tikishi shundan.
    pub balance: i64,
    /// Shu admin o'z nomidan o'ynaydigan AI uchun tanlagan kuch (`None`: hali tanlamagan).
    pub power: Option<Power>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Occupant {
    Human(PlayerInfo),
    Bot(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Seat {
    occupant: Occupant,
    /// O'rinni vaqtincha bot boshqaryapti (chiqib ketgan yoki javob bermayapti).
    autopilot: bool,
    /// O'yinchi stolni tark etgan.
    left: bool,
    /// Bo'sh o'ringa o'tirgan AI raqib (`Occupant::Bot` bilan birga).
    #[serde(default)]
    ai: bool,
    /// AI ko'rinadigan rasm.
    #[serde(default)]
    ai_photo: Option<String>,
    /// AI kimning nomidan (va hamyonidan) o'ynayapti.
    #[serde(default)]
    ai_payer: Option<i64>,
    /// Shu AI qanchalik kuchli o'ynaydi (0-100) va egasi tanlagan daraja.
    #[serde(default)]
    ai_skill: Option<i32>,
    #[serde(default)]
    ai_power: Option<Power>,
    connected: bool,
    /// Kutish xonasida ulanish qachon uzilgani (qaytmasa o'rnidan chiqariladi).
    #[serde(skip)]
    away_since: Option<Instant>,
    ready: bool,
    last_req: u64,
    timeouts: u32,
}

impl Seat {
    fn human(player: PlayerInfo) -> Seat {
        Seat {
            occupant: Occupant::Human(player),
            autopilot: false,
            left: false,
            ai: false,
            ai_photo: None,
            ai_payer: None,
            ai_skill: None,
            ai_power: None,
            connected: true,
            away_since: None,
            ready: false,
            last_req: 0,
            timeouts: 0,
        }
    }
    fn bot(name: &str) -> Seat {
        Seat { occupant: Occupant::Bot(name.to_string()), connected: true, ..Seat::human(PlayerInfo::new(0, "")) }
    }
    fn ai(face: &Face) -> Seat {
        Seat {
            ai: true,
            ai_photo: face.photo.clone(),
            ai_payer: Some(face.id),
            ..Seat::bot(&format!("{} AI", face.name.trim()))
        }
    }
    /// Stolda hali yo'q nom bilan navbatdagi AI. Adminlar yetmasa nomga raqam qo'shiladi: «Sardor 2 AI».
    fn next_ai<'a>(faces: impl Iterator<Item = &'a Face> + Clone, used: &[String]) -> Option<Seat> {
        let free = |s: &Seat| !used.iter().any(|u| u == s.name());
        (1..=used.len() + 1).find_map(|n| {
            faces
                .clone()
                .map(|f| {
                    let name = if n == 1 { f.name.clone() } else { format!("{} {n}", f.name.trim()) };
                    Seat::ai(&Face { name, ..f.clone() })
                })
                .find(free)
        })
    }
    fn player_id(&self) -> Option<i64> {
        match &self.occupant {
            Occupant::Human(p) => Some(p.id),
            Occupant::Bot(_) => None,
        }
    }
    fn live(&self) -> LiveSeat {
        let (id, online) = (self.player_id(), self.connected);
        LiveSeat { name: self.name().to_string(), id, ai: self.ai, online, left: self.left }
    }
    fn is_bot(&self) -> bool {
        matches!(self.occupant, Occupant::Bot(_))
    }
    /// Bu o'rinda server o'zi yuradimi.
    fn driven_by_server(&self) -> bool {
        self.is_bot() || self.autopilot
    }
    fn name(&self) -> &str {
        match &self.occupant {
            Occupant::Human(p) => &p.name,
            Occupant::Bot(n) => n,
        }
    }
    fn photo(&self) -> Option<&str> {
        match &self.occupant {
            Occupant::Human(p) => p.photo.as_deref(),
            Occupant::Bot(_) => self.ai_photo.as_deref(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct BuraGame {
    series: Series,
    deal: Deal,
    /// Joriy tarqatishda qatnashayotgan stol o'rinlari: tarqatishdagi
    /// `i`-o'rin = `deal_seats[i]` stol o'rni.
    deal_seats: Vec<usize>,
    deal_no: u32,
    recorded: bool,
    last: Option<DealResult>,
    #[serde(skip)]
    next_deal_at: Option<Instant>,
}

#[derive(Clone, Serialize, Deserialize)]
enum Game {
    Bura(Box<BuraGame>),
    Durak(Box<Durak>),
}

/// Tugagan tikishli o'yin: bankni kimga berish kerak. Aktor buni bankka uzatadi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub round: u32,
    /// G'oliblarning o'yinchi raqamlari (AI bo'lsa `HOUSE`). Bo'sh bo'lsa durang: tikishlar qaytadi.
    pub winners: Vec<i64>,
    /// O'rinli taqsimotda har g'olibning ulushi (`winners` tartibida).
    /// Bo'sh bo'lsa bank teng bo'linadi.
    pub weights: Vec<u32>,
    /// Stoldagi har bir AI: kimning hamyonidan o'ynaydi va ulushi (0: yutqazgan).
    pub ai: Vec<(i64, u32)>,
}

/// Bura 3–4 kishi: pullik o'rinlar ulushi, o'rinlar soniga qarab
/// (egasining qarori: 60/40, 4 kishida 50/30/20).
pub fn place_weights(paid: usize) -> &'static [u32] {
    match paid {
        0 => &[],
        1 => &[100],
        2 => &[60, 40],
        _ => &[50, 30, 20],
    }
}

/// Turnir o'yini: qaysi turnir, bosqich va juftlik.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchRef {
    pub tour: String,
    pub round: usize,
    pub idx: usize,
    /// Shu paytgacha kelmagan o'yinchi texnik mag'lubiyat oladi.
    pub join_by: Instant,
}

pub struct TableState {
    code: String,
    /// Turnir stolida faqat shu o'yinchilar o'tira oladi.
    reserved: Vec<i64>,
    tour: Option<MatchRef>,
    /// Turnir o'yini raqib kelmagani uchun hal bo'ldi.
    walkover: bool,
    /// Stolning shu nusxasi. Kod keyinchalik boshqa stolga berilishi mumkin,
    /// tikishlar esa shu raqam bilan bog'lanadi.
    uid: String,
    /// Stoldagi o'yin raqami (1 dan). Qayta o'yinda oshadi.
    round: u32,
    settlement: Option<Settlement>,
    result: Option<Vec<Option<i64>>>,
    /// Tugagan o'yinda oxirigacha qolmagan o'rinlar: yutmaydi. O'yindan keyin chiqib ketgan bu yerga kirmaydi.
    quit: Vec<usize>,
    settings: TableSettings,
    timing: Timing,
    yandex: bool,
    host: String,
    stage: Stage,
    rev: u64,
    seats: Vec<Option<Seat>>,
    game: Option<Game>,
    rng: StdRng,
    bot_at: Option<Instant>,
    /// Kombinatsiya avtomatik yuriladigan vaqt.
    combo_at: Option<Instant>,
    /// Qo'l yopilgandan keyingi ko'rsatish pauzasi tugaydigan vaqt.
    hold_until: Option<Instant>,
    /// Shu paytdan beri stolda o'zi o'ynayotgan odam yo'q: uzilgan yoki o'rniga server yuryapti (`deserted`).
    empty_since: Option<Instant>,
    deadline: Option<Instant>,
    /// Onlayn stol to'ldi: o'yin shu paytda boshlanadi (sanoq).
    start_at: Option<Instant>,
    /// Kutish xonasidan chiqarilgan o'yinchilar (aktor tikishini qaytaradi).
    dropped: Vec<i64>,
    /// `deadline` qaysi kutish uchun qo'yilgan.
    deadline_for: Vec<usize>,
    /// Bo'sh o'rinlarga AI shu paytda o'tiradi.
    ai_at: Option<Instant>,
    /// «Odam kutaman» deganlar: ulardan biri stolda ekan AI kelmaydi.
    ai_no: Vec<i64>,
    /// Stolni AI o'zi ochgan: odam kelguncha joyida o'tiradi.
    hosted: bool,
    /// AI bilan o'yin do'stona bo'ladi: boshlanganda tikish egasiga qaytadi.
    friendly: bool,
    /// Tikishli stol do'stonaga aylangan. Qaytarilmagan tikish qolgan bo'lsa stol yopilganda qaytadi.
    unstaked: bool,
    /// Aktorga topshiriqlar: AI'ni o'tqazish (`seat_ai`), tikishlarni qaytarish.
    ai_due: bool,
    refund: bool,
    /// Aktorga: o'yin boshlandi, AI'larning tikishi egalaridan muzlatilsin.
    ai_hold: bool,
    /// Aktorga: AI bilan o'yin boshlandi, odamlarning kuchi o'qilsin.
    ai_meet: bool,
    /// Guruhda ochilgan stol va u hammaga ochiladigan payt.
    group: Option<GroupLink>,
    open_at: Option<Instant>,
}

/// Saqlangan stol ko'rinishi. Yangi maydon `#[serde(default)]` bilan qo'shiladi; eski maydonning ma'nosi
/// o'zgarsa raqam oshiriladi: tushunilmagan stol yopiladi va tikishlari qaytadi.
const SAVE_FORMAT: u32 = 1;

/// Yangi nusxaga o'tadigan holat. Vaqtlar yozilmaydi: davom ettirganda hammasi boshidan sanaladi,
/// shunda qayta ulanayotgan o'yinchining vaqti kuymaydi.
#[derive(Serialize, Deserialize)]
struct Saved {
    format: u32,
    code: String,
    uid: String,
    round: u32,
    settings: TableSettings,
    #[serde(default)]
    yandex: bool,
    host: String,
    stage: Stage,
    rev: u64,
    seats: Vec<Option<Seat>>,
    game: Option<Game>,
    result: Option<Vec<Option<i64>>>,
    #[serde(default)]
    quit: Vec<usize>,
    #[serde(default)]
    ai_no: Vec<i64>,
    #[serde(default)]
    hosted: bool,
    #[serde(default)]
    friendly: bool,
    #[serde(default)]
    unstaked: bool,
    /// v=54 gacha: butun stol uchun bitta kuch edi.
    #[serde(default)]
    ai_skill: Option<i32>,
    #[serde(default)]
    group: Option<GroupLink>,
}

/// Davom ettirilmagan stol guruhda ochilgan bo'lsa: xabarini yopish uchun.
pub fn saved_group(state: &str) -> Option<(GroupLink, TableSettings)> {
    let s: Saved = serde_json::from_str(state).ok()?;
    Some((s.group?, s.settings))
}

fn illegal(e: impl std::fmt::Display) -> ApiError {
    ApiError::new(ErrorCode::Illegal, e.to_string())
}

pub fn validate_settings(s: &TableSettings) -> Result<(), ApiError> {
    let bad = |m: String| ApiError::new(ErrorCode::BadRequest, m);
    match s.game {
        GameKind::Bura => BuraConfig {
            players: s.players,
            penalty_limit: s.penalty_limit,
            closed_discards: s.closed_discards,
            teams: s.teams,
        }
        .validate()
        .map_err(|e| bad(e.to_string())),
        GameKind::Durak if !(2..=4).contains(&s.players) => {
            Err(bad("o'yinchilar soni 2, 3 yoki 4 bo'lishi kerak".into()))
        }
        GameKind::Durak if s.teams => Err(bad("sheriklik faqat Burada".into())),
        GameKind::Durak => Ok(()),
    }?;
    if s.stake != 0 && s.mode == TableMode::Bot {
        return Err(bad("bot bilan mashq tikishsiz".into()));
    }
    if s.voice && s.mode == TableMode::Bot {
        return Err(bad("bot bilan mashqda ovoz yo'q".into()));
    }
    if s.stake != 0 && !STAKES.contains(&s.stake) {
        return Err(bad("tikish ro'yxatdagi qiymatlardan biri bo'lishi kerak (100 dan 100 000 000 gacha)".into()));
    }
    Ok(())
}

/// Chiqib ketgan yoki uzilib qaytmagan o'yinchi mag'lub hisoblanadi (TZ 18-bo'lim).
fn forfeited(s: &Seat) -> bool {
    s.left || (s.autopilot && !s.connected)
}

impl TableState {
    /// Yangi stol. Egasi `join` orqali o'tiradi. Bot stolida qolgan o'rinlar
    /// darhol botlar bilan to'ladi. `seed` faqat testda beriladi.
    pub fn new(
        code: String,
        settings: TableSettings,
        host: &PlayerInfo,
        timing: Timing,
        seed: Option<u64>,
    ) -> Result<TableState, ApiError> {
        validate_settings(&settings)?;
        let mut rng = match seed {
            Some(s) => StdRng::seed_from_u64(s),
            None => StdRng::from_rng(&mut rand::rng()),
        };
        let mut seats: Vec<Option<Seat>> = vec![None; settings.players];
        if settings.mode == TableMode::Bot {
            let mut names = BOT_NAMES.to_vec();
            names.shuffle(&mut rng);
            for (seat, name) in seats.iter_mut().skip(1).zip(names) {
                *seat = Some(Seat::bot(name));
            }
        }
        let uid = hex::encode(rng.random::<[u8; 8]>());
        Ok(TableState {
            code,
            reserved: Vec::new(),
            tour: None,
            walkover: false,
            uid,
            round: 1,
            settlement: None,
            result: None,
            quit: Vec::new(),
            settings,
            timing,
            yandex: false,
            host: host.name.clone(),
            stage: Stage::Waiting,
            rev: 0,
            seats,
            game: None,
            rng,
            bot_at: None,
            combo_at: None,
            hold_until: None,
            empty_since: None,
            deadline: None,
            start_at: None,
            dropped: Vec::new(),
            deadline_for: Vec::new(),
            ai_at: None,
            ai_no: Vec::new(),
            hosted: false,
            friendly: false,
            unstaked: false,
            ai_due: false,
            refund: false,
            ai_hold: false,
            ai_meet: false,
            group: None,
            open_at: None,
        })
    }

    /// Turnir o'yini stoli: ikki o'yinchi uchun ajratilgan.
    pub fn new_match(
        code: String,
        settings: TableSettings,
        players: &[PlayerInfo],
        tour: MatchRef,
        timing: Timing,
    ) -> Result<TableState, ApiError> {
        let mut t = TableState::new(code, settings, &players[0], timing, None)?;
        t.reserved = players.iter().map(|p| p.id).collect();
        t.tour = Some(tour);
        Ok(t)
    }

    /// Server yangilanyapti: stolni yangi nusxa davom ettirishi uchun yozib olish.
    /// Turnir o'yini yozilmaydi: uni turnir xizmatining o'zi qayta ochadi.
    pub fn save(&self) -> Option<SavedTable> {
        // AI'ning bo'sh stoli ham: yangi nusxa o'zinikini ochadi.
        if self.tour.is_some() || self.keeps_room() {
            return None;
        }
        let saved = Saved {
            format: SAVE_FORMAT,
            code: self.code.clone(),
            uid: self.uid.clone(),
            round: self.round,
            settings: self.settings,
            yandex: self.yandex,
            host: self.host.clone(),
            stage: self.stage,
            rev: self.rev,
            seats: self.seats.clone(),
            game: self.game.clone(),
            result: self.result.clone(),
            quit: self.quit.clone(),
            ai_no: self.ai_no.clone(),
            hosted: self.hosted,
            friendly: self.friendly,
            unstaked: self.unstaked,
            ai_skill: None,
            group: self.group,
        };
        let state = serde_json::to_string(&saved).ok()?;
        Some(SavedTable { uid: saved.uid, code: saved.code, state })
    }

    /// Yozib olingan stolni davom ettirish. O'yinchilar hali qayta ulanmagan, lekin «uzilgan» deb
    /// ko'rsatilmaydi: qaytmaganini aktor birozdan keyin belgilaydi.
    pub fn restore(state: &str, timing: Timing, now: Instant) -> Result<TableState, String> {
        let s: Saved = serde_json::from_str(state).map_err(|e| e.to_string())?;
        if s.format != SAVE_FORMAT {
            return Err(format!("format {} tanish emas", s.format));
        }
        let mut t = TableState {
            code: s.code,
            reserved: Vec::new(),
            tour: None,
            walkover: false,
            uid: s.uid,
            round: s.round,
            settlement: None,
            result: s.result,
            quit: s.quit,
            settings: s.settings,
            timing,
            yandex: s.yandex,
            host: s.host,
            stage: s.stage,
            rev: s.rev,
            seats: s.seats,
            game: s.game,
            rng: StdRng::from_rng(&mut rand::rng()),
            bot_at: None,
            combo_at: None,
            hold_until: None,
            empty_since: Some(now),
            deadline: None,
            start_at: None,
            dropped: Vec::new(),
            deadline_for: Vec::new(),
            ai_at: None,
            ai_no: s.ai_no,
            hosted: s.hosted,
            friendly: s.friendly,
            unstaked: s.unstaked,
            ai_due: false,
            refund: false,
            ai_hold: false,
            ai_meet: false,
            group: None,
            open_at: None,
        };
        for seat in t.seats.iter_mut().flatten().filter(|x| x.ai) {
            seat.ai_skill = seat.ai_skill.or(s.ai_skill);
        }
        if let Some(link) = s.group {
            t.set_group(link, now);
        }
        if t.stage == Stage::Waiting {
            for seat in t.seats.iter_mut().flatten().filter(|s| !s.connected) {
                seat.away_since = Some(now);
            }
            // Boshlanish sanog'i ketayotgan bo'lsa qaytadan sanaladi.
            if t.seats.iter().all(Option::is_some) {
                t.start_at = Some(now + timing.start_countdown);
            }
        }
        if let (Stage::Playing, Some(Game::Bura(g))) = (t.stage, &mut t.game) {
            // Tarqatish natijasi ko'rsatilayotgan edi: keyingisi birozdan keyin boshlanadi.
            g.next_deal_at = g.recorded.then(|| now + timing.next_deal_pause);
        }
        t.touch(now);
        Ok(t)
    }

    pub fn return_time(&self) -> Duration {
        self.timing.return_time
    }

    /// Ulangan deb turgan odamlar.
    pub fn connected_players(&self) -> Vec<i64> {
        self.seats.iter().flatten().filter(|s| s.connected).filter_map(Seat::player_id).collect()
    }

    pub fn tour(&self) -> Option<&MatchRef> {
        self.tour.as_ref()
    }

    pub fn walkover(&self) -> bool {
        self.walkover
    }

    pub fn is_yandex(&self) -> bool {
        self.yandex
    }
    pub fn mark_yandex(&mut self) {
        self.yandex = true;
    }

    pub fn code(&self) -> &str {
        &self.code
    }
    pub fn stage(&self) -> Stage {
        self.stage
    }
    pub fn rev(&self) -> u64 {
        self.rev
    }
    pub fn settings(&self) -> TableSettings {
        self.settings
    }
    pub fn uid(&self) -> &str {
        &self.uid
    }
    pub fn round(&self) -> u32 {
        self.round
    }
    /// Hozir stolga o'tirgan yoki «yana o'ynaymiz» degan o'yinchining tikishi
    /// qaysi o'yinga yoziladi: o'yin tugagan bo'lsa keyingisiga.
    pub fn hold_round(&self) -> u32 {
        if self.stage == Stage::Finished {
            self.round + 1
        } else {
            self.round
        }
    }
    pub fn is_ready(&self, player_id: i64) -> bool {
        self.seat_of(player_id).and_then(|i| self.seats[i].as_ref()).is_some_and(|s| s.ready)
    }
    /// Tugagan o'yinning taqsimoti (bir marta qaytadi).
    pub fn take_settlement(&mut self) -> Option<Settlement> {
        self.settlement.take()
    }
    /// Bank taqsimoti natijasini o'yinchilarga ko'rsatish.
    pub fn set_result(&mut self, round: u32, deltas: &[(i64, i64)], now: Instant) {
        if round != self.round {
            return;
        }
        let per_seat = self
            .seats
            .iter()
            .map(|s| {
                let id = s.as_ref().and_then(Seat::player_id)?;
                deltas.iter().find(|d| d.0 == id).map(|d| d.1)
            })
            .collect();
        self.result = Some(per_seat);
        self.touch(now);
    }

    pub fn seat_of(&self, player_id: i64) -> Option<usize> {
        self.seats.iter().position(|s| s.as_ref().and_then(Seat::player_id) == Some(player_id))
    }

    /// Stoldagi odamlar (botlarsiz), chiqib ketganlar ham.
    pub fn humans(&self) -> usize {
        self.seats.iter().flatten().filter(|s| !s.is_bot()).count()
    }

    /// Stolda qolgan (tark etmagan) odamlar soni.
    pub fn humans_present(&self) -> usize {
        self.seats.iter().flatten().filter(|s| !s.is_bot() && !s.left).count()
    }

    pub fn summary(&self) -> TableSummary {
        // Ochgan odam chiqib ketgan bo'lsa ro'yxatda stolda qolgan birinchi odam ko'rinadi.
        let room = self.keeps_room();
        let first = self.seats.iter().flatten().find(|s| !s.is_bot() || room);
        TableSummary {
            code: self.code.clone(),
            settings: self.settings,
            stage: self.stage,
            seated: self
                .seats
                .iter()
                .flatten()
                .filter(|s| !s.ai || self.hosted || self.stage != Stage::Waiting)
                .count(),
            hosted: self.hosted,
            ai: room,
            host: first.map_or_else(|| self.host.clone(), |s| s.name().to_string()),
            photo: first.and_then(|s| s.photo()).map(str::to_string),
            alone: self.has_ai() && self.humans() < 2,
            present: usize::from(room) + self.seats.iter().flatten().filter(|s| !s.is_bot() && s.connected).count(),
            people: self
                .seats
                .iter()
                .flatten()
                .filter(|s| s.connected && !s.left)
                .filter_map(|s| s.player_id())
                .collect(),
            who: self.seats.iter().map(|s| s.as_ref().map(Seat::live)).collect(),
            tour: self.tour.is_some(),
            group: self.group.map(|link| self.group_view(link)),
            frozen: false,
        }
    }

    /// Guruhda ochilgan stol: birinchi daqiqada faqat guruh a'zolariniki, AI ham shundan keyin keladi.
    pub fn set_group(&mut self, link: GroupLink, now: Instant) {
        self.open_at = u64::try_from(link.left()).ok().map(|s| now + Duration::from_secs(s));
        self.group = Some(link);
    }

    /// Guruhda ochilgan stol hali bo'sh: ochgan odam ham guruhdan kiradi, shuning uchun darhol yopilmaydi.
    pub fn awaits_group(&self) -> bool {
        self.group.is_some() && self.stage == Stage::Waiting && self.humans() == 0
    }

    fn group_view(&self, link: GroupLink) -> GroupView {
        let mut wins = Vec::new();
        if self.stage == Stage::Finished {
            let gain = |i: usize| self.result.as_ref().and_then(|r| r.get(i).copied().flatten());
            let top = self.ranked(|s| (s.ai || !s.is_bot()) && !forfeited(s)).into_iter().next().unwrap_or_default();
            // Uch-to'rt kishilik Burada ikkinchi o'rin ham foyda ko'radi.
            let mut rest: Vec<usize> =
                (0..self.seats.len()).filter(|i| !top.contains(i) && gain(*i).is_some_and(|n| n > 0)).collect();
            rest.sort_by_key(|&i| std::cmp::Reverse(gain(i)));
            let win =
                |i: usize| self.seats[i].as_ref().map(|s| Win { name: s.name().to_string(), ai: s.ai, gain: gain(i) });
            wins = top.into_iter().chain(rest).filter_map(win).collect();
        }
        let settled = self.settings.stake == 0 || self.friendly || self.result.is_some();
        GroupView { link, host: self.host.clone(), wins, settled }
    }

    /// Yangi o'yinchi o'tira oladimi (tikish yechishdan oldin tekshiriladi).
    pub fn can_join(&self, player: &PlayerInfo) -> Result<(), ApiError> {
        if self.seat_of(player.id).is_some() {
            return Ok(());
        }
        if !self.reserved.is_empty() && !self.reserved.contains(&player.id) {
            return Err(ApiError::new(ErrorCode::Full, "bu turnir o'yini, sizga ajratilmagan"));
        }
        if self.settings.mode == TableMode::Bot && self.seats.iter().flatten().any(|s| !s.is_bot()) {
            return Err(ApiError::new(ErrorCode::BotTable, "bu bot bilan mashq stoli"));
        }
        if self.stage != Stage::Waiting {
            return Err(ApiError::new(ErrorCode::Started, "o'yin allaqachon boshlangan"));
        }
        // O'yin boshlanmagan bo'lsa AI o'rnini odamga bo'shatadi.
        if !self.seats.iter().any(|s| s.as_ref().is_none_or(|s| s.ai && !self.hosted)) {
            return Err(ApiError::new(ErrorCode::Full, "stol to'la"));
        }
        Ok(())
    }

    /// Stolga o'tirish yoki qaytish. Qaytgan qiymat — o'rin raqami.
    pub fn join(&mut self, player: &PlayerInfo, now: Instant) -> Result<usize, ApiError> {
        if let Some(i) = self.seat_of(player.id) {
            let seat = self.seats[i].as_mut().expect("o'rin bor");
            let returned = seat.left || !seat.connected || seat.autopilot;
            // Turnir stolida o'rin oldindan band qilinadi: ism va surat kirganda yangilanadi.
            seat.occupant = Occupant::Human(player.clone());
            seat.left = false;
            seat.connected = true;
            seat.away_since = None;
            self.empty_since = None;
            let seat = self.seats[i].as_mut().expect("o'rin bor");
            seat.autopilot = false;
            seat.timeouts = 0;
            if returned {
                self.touch(now);
            }
            return Ok(i);
        }
        self.can_join(player)?;
        self.forget_wish(player.id);
        // Kutilgan vaqt kuymaydi: odam bitta AI o'rniga o'tiradi, qolgan AI'lar joyida qoladi.
        // Admin kelsa avval o'z nomidan o'tirgan AI o'rniga o'tadi. AI o'zi ochgan stolda esa AI qoladi:
        // aks holda stol bo'shab, admin yangi raqibni kutib qolardi.
        let own = (!self.hosted)
            .then(|| self.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.ai && s.ai_payer == Some(player.id))));
        let free = own.flatten().or_else(|| self.seats.iter().position(Option::is_none));
        let free = free.or_else(|| self.seats.iter().rposition(|s| s.as_ref().is_some_and(|s| s.ai)));
        let free = free.expect("can_join tekshirdi");
        self.seats[free] = Some(Seat::human(player.clone()));
        self.friendly &= self.has_ai();
        if self.seats.iter().all(Option::is_some) {
            let wait = self.timing.start_countdown;
            if wait.is_zero() || self.settings.mode == TableMode::Bot {
                self.start(now, None);
            } else {
                self.start_at = Some(now + wait);
                self.touch(now);
            }
        } else {
            self.touch(now);
        }
        Ok(free)
    }

    /// AI o'zi ochgan stol: ikki kishilik, AI birinchi o'rinda o'tirib odam kutadi.
    pub fn new_room(
        code: String,
        settings: TableSettings,
        face: &Face,
        timing: Timing,
    ) -> Result<TableState, ApiError> {
        let seat = Seat::ai(face);
        let mut t = TableState::new(code, settings, &PlayerInfo::new(HOUSE, seat.name()), timing, None)?;
        t.seats[0] = Some(seat);
        t.hosted = true;
        Ok(t)
    }

    /// AI ochgan stolga o'sha AI nomini bergan adminning o'zi kelyapti: AI boshqa admin nomiga o'tadi.
    /// Boshqa tangasi yetadigan admin bo'lmasa o'z nomida qoladi.
    pub fn change_face(&mut self, player_id: i64, faces: &[Face]) {
        let stake = i64::from(self.settings.stake);
        let others: Vec<&Face> = faces.iter().filter(|f| f.id != player_id && f.balance >= stake).collect();
        if !self.hosted || self.stage != Stage::Waiting || others.is_empty() {
            return;
        }
        let face = others[self.rng.random_range(0..others.len())];
        let own = |s: &&mut Option<Seat>| s.as_ref().is_some_and(|s| s.ai && s.ai_payer == Some(player_id));
        if let Some(seat) = self.seats.iter_mut().find(own) {
            let new = Seat::ai(face);
            self.host = new.name().to_string();
            *seat = Some(new);
        }
    }

    pub fn hosted(&self) -> bool {
        self.hosted
    }

    /// AI stolida hali hech kim yo'q: odam bo'lmasa ham ochiq turadi.
    pub fn keeps_room(&self) -> bool {
        self.hosted && self.stage == Stage::Waiting && self.humans() == 0
    }

    /// AI ochgan stolga odam o'tiryapti: AI egasining tangasi yetmasa o'yin tikishsiz.
    pub fn set_friendly(&mut self, friendly: bool) {
        self.friendly = friendly && self.settings.stake > 0;
    }

    fn forget_wish(&mut self, player_id: i64) {
        self.ai_no.retain(|&id| id != player_id);
    }

    pub fn friendly(&self) -> bool {
        self.friendly
    }

    fn ai_names(&self) -> Vec<String> {
        self.seats.iter().flatten().filter(|s| s.ai).map(|s| s.name().to_string()).collect()
    }

    fn has_ai(&self) -> bool {
        self.seats.iter().flatten().any(|s| s.ai)
    }

    /// Kutish xonasi: AI o'rnini bo'shatadi, kutish boshidan sanaladi.
    fn clear_ai(&mut self) {
        self.ai_at = None;
        if self.stage == Stage::Waiting && self.hosted {
            self.start_at = None;
            self.friendly = false;
        } else if self.stage == Stage::Waiting && self.has_ai() {
            for seat in self.seats.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.ai)) {
                *seat = None;
            }
            self.start_at = None;
            self.friendly = false;
        }
    }

    /// Onlayn stolda odam kutilyapti va AI kelishi mumkin.
    fn wants_ai(&self) -> bool {
        self.stage == Stage::Waiting
            && self.settings.mode == TableMode::Public
            && !self.settings.voice
            && self.tour.is_none()
            && !self.ai_refused()
            && !self.timing.ai_wait.is_zero()
            && self.start_at.is_none()
            && self.seats.iter().any(Option::is_none)
    }

    /// Stoldagi biror odam AI'ni xohlamaydi yoki hamma uzilib qolgan. Kutib turib mashq qilayotgan odam
    /// ham kutyapti: AI kelsa ilova uni stolga qaytaradi (xuddi odam kelgandagidek).
    fn ai_refused(&self) -> bool {
        let mut waiting = false;
        for s in self.seats.iter().flatten() {
            let Some(id) = s.player_id() else { continue };
            if self.ai_no.contains(&id) {
                return true;
            }
            waiting |= s.connected;
        }
        !waiting
    }

    /// AI kelishiga rozilik yoki `on = false`: «Odam kutaman».
    pub fn allow_ai(&mut self, player_id: i64, on: bool, now: Instant) -> Result<(), ApiError> {
        self.seat_of(player_id).ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "siz bu stolda emassiz"))?;
        if self.stage != Stage::Waiting {
            return Err(ApiError::new(ErrorCode::Started, "o'yin allaqachon boshlangan"));
        }
        if self.ai_no.contains(&player_id) == on {
            self.forget_wish(player_id);
            if !on {
                self.ai_no.push(player_id);
                self.hosted = false; // AI ochgan stol ham endi shu odamniki
                self.clear_ai();
            }
            self.touch(now);
        }
        Ok(())
    }

    /// Kutish xonasida yolg'iz odam stolini ovozli yoki oddiy stolga aylantiradi (ovozliga AI kelmaydi).
    pub fn set_voice(&mut self, player_id: i64, on: bool, now: Instant) -> Result<(), ApiError> {
        self.seat_of(player_id).ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "siz bu stolda emassiz"))?;
        if self.stage != Stage::Waiting || self.tour.is_some() || self.humans() != 1 || self.has_ai() {
            return Err(ApiError::new(ErrorCode::Started, "stolda boshqa odam bor"));
        }
        let settings = TableSettings { voice: on, ..self.settings };
        validate_settings(&settings)?;
        if self.settings != settings {
            self.settings = settings;
            self.touch(now);
        }
        Ok(())
    }

    /// Admin panelda o'zgargan vaqt shu stolning keyingi kutishidan boshlab ishlaydi.
    pub fn set_ai_wait(&mut self, wait: Duration) {
        self.timing.ai_wait = wait;
    }

    /// AI kelishi kerak bo'lgan payt keldimi (bir marta beriladi).
    pub fn take_ai_due(&mut self) -> bool {
        std::mem::take(&mut self.ai_due)
    }

    /// AI bilan tikishli o'yin boshlandi: egalaridan tikish muzlatilsin (bir marta beriladi).
    pub fn take_ai_hold(&mut self) -> bool {
        std::mem::take(&mut self.ai_hold) && self.stakes_with_ai()
    }

    /// AI bilan yangi o'yin boshlandi: qaysi odamlarning kuchi kerak (bir marta beriladi).
    pub fn take_ai_meet(&mut self) -> Option<Vec<i64>> {
        std::mem::take(&mut self.ai_meet).then(|| self.seats.iter().flatten().filter_map(Seat::player_id).collect())
    }

    /// Stoldagi eng yangi o'yinchiga moslanadi, katta tikishda esa pastlamaydi. Har o'yinda biroz boshqacha.
    /// `power`: AI kimning nomidan o'ynasa, o'sha admin tanlagan kuch.
    pub fn set_ai_skill(&mut self, humans: &[i32], power: impl Fn(i64) -> Power) {
        let weakest = humans.iter().copied().min().unwrap_or(AI_SKILL);
        for seat in self.seats.iter_mut().flatten().filter(|s| s.ai) {
            let mood = self.rng.random_range(-4..=4);
            let power = power(seat.ai_payer.unwrap_or(HOUSE));
            seat.ai_power = Some(power);
            seat.ai_skill = Some(power.play(weakest + mood, self.settings.stake));
        }
    }

    /// Odam yengan yoki yutqazgan AI kuchi: bir nechta bo'lsa eng pasti.
    pub fn ai_power(&self) -> Power {
        let all = self.seats.iter().flatten().filter(|s| s.ai).filter_map(|s| s.ai_power);
        all.min_by_key(|p| p.code()).unwrap_or_default()
    }

    /// Stoldagi AI'lar uchun kim qancha tikadi.
    pub fn ai_bills(&self) -> Vec<(i64, i64)> {
        let mut bills: Vec<(i64, i64)> = Vec::new();
        for id in self.seats.iter().flatten().filter(|s| s.ai).map(|s| s.ai_payer.unwrap_or(HOUSE)) {
            match bills.iter_mut().find(|b| b.0 == id) {
                Some(b) => b.1 += i64::from(self.settings.stake),
                None => bills.push((id, i64::from(self.settings.stake))),
            }
        }
        bills
    }

    /// Stoldagi AI'larning egalari hali ham rozimi va tangasi yetadimi.
    pub fn ai_covered(&self, faces: &[Face]) -> bool {
        self.ai_bills().iter().all(|b| faces.iter().any(|f| f.id == b.0 && f.balance >= b.1))
    }

    /// Hamma bo'sh o'ringa AI o'tiradi va boshlanish sanog'i ketadi. Shu orada odam kelsa AI joy beradi.
    /// Tikishli stolga hamyoni ko'taradigan adminlar nomidan keladi; hech kimniki yetmasa o'yin do'stona
    /// bo'ladi. Bitta admin nomidan bir vaqtda istalgancha stolda o'ynayveradi. O'zi o'tirgan stolda avval
    /// boshqa adminlar nomi olinadi.
    pub fn seat_ai(&mut self, faces: &[Face], now: Instant) {
        if !self.wants_ai() {
            return;
        }
        if faces.is_empty() {
            return self.touch(now);
        }
        let mut faces = faces.to_vec();
        faces.shuffle(&mut self.rng);
        faces.sort_by_key(|f| self.seat_of(f.id).is_some());
        let stake = i64::from(self.settings.stake);
        for i in 0..self.seats.len() {
            if self.seats[i].is_none() {
                let (used, bills) = (self.ai_names(), self.ai_bills());
                let able = |f: &&Face| f.balance >= stake + bills.iter().find(|b| b.0 == f.id).map_or(0, |b| b.1);
                let seat = Seat::next_ai(faces.iter().filter(able), &used);
                self.seats[i] = seat.or_else(|| Seat::next_ai(faces.iter(), &used));
            }
        }
        self.friendly = stake > 0 && !self.ai_covered(&faces);
        self.start_at = Some(now + self.timing.start_countdown);
        self.touch(now);
    }

    /// Do'sti yoki boshqa o'yinchi chaqirgan admin o'zi kelmadi: bitta bo'sh o'ringa uning nomidan AI o'tiradi
    /// (do'stlar stolida ham). Admin keyin kirsa, joyini AI'dan qaytarib oladi.
    pub fn stand_in(&mut self, face: &Face, now: Instant) -> bool {
        let bill = self.ai_bills().iter().find(|b| b.0 == face.id).map(|b| b.1);
        let able = bill.is_none() && face.balance >= i64::from(self.settings.stake);
        let open =
            self.stage == Stage::Waiting && self.start_at.is_none() && self.tour.is_none() && !self.settings.voice;
        let free = self.seats.iter().position(Option::is_none);
        let (true, Some(free)) = (able && open && !self.ai_refused() && self.seat_of(face.id).is_none(), free) else {
            return false;
        };
        self.seats[free] = Seat::next_ai([face].into_iter(), &self.ai_names());
        if self.seats.iter().all(Option::is_some) {
            self.start_at = Some(now + self.timing.start_countdown);
        }
        self.touch(now);
        true
    }

    /// AI bilan tikishli stol: keyingi o'yindan oldin chegara tekshirilsin.
    pub fn stakes_with_ai(&self) -> bool {
        self.settings.stake > 0 && self.has_ai()
    }

    /// AI bilan o'yin tikishsiz bo'lsin (AI egasining tangasi yetmaydi).
    pub fn make_friendly(&mut self, now: Instant) {
        if !self.has_ai() || self.settings.stake == 0 {
            return;
        }
        self.drop_stake();
        self.touch(now);
    }

    fn drop_stake(&mut self) {
        if self.settings.stake > 0 {
            self.settings.stake = 0;
            self.unstaked = true;
            self.refund = true;
        }
    }

    /// Do'stona o'yinga aylandi: muzlatilgan tikishlar hozir qaytarilsin (bir marta beriladi).
    pub fn take_refund(&mut self) -> bool {
        std::mem::take(&mut self.refund)
    }

    pub fn unstaked(&self) -> bool {
        self.unstaked
    }

    /// Kutish xonasida bo'sh o'ringa o'tish. Sheriklikda qarama-qarshi
    /// o'rinlar bir juft, shu bilan do'stlar sherigini tanlaydi.
    pub fn move_seat(&mut self, player_id: i64, seat: usize, now: Instant) -> Result<(), ApiError> {
        let i = self.seat_of(player_id).ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "siz bu stolda emassiz"))?;
        if self.stage != Stage::Waiting || self.start_at.is_some() {
            return Err(ApiError::new(ErrorCode::Started, "o'yin allaqachon boshlangan"));
        }
        if self.tour.is_some() {
            return Err(ApiError::new(ErrorCode::BadRequest, "turnir o'yinida o'rin almashtirilmaydi"));
        }
        if seat >= self.seats.len() || self.seats[seat].is_some() {
            return Err(ApiError::new(ErrorCode::BadRequest, "bu o'rin band"));
        }
        self.seats[seat] = self.seats[i].take();
        self.touch(now);
        Ok(())
    }

    /// Ulanish holati o'zgardi (aktor ulanishlarni sanaydi).
    pub fn set_connected(&mut self, player_id: i64, connected: bool, now: Instant) {
        if let Some(i) = self.seat_of(player_id) {
            let seat = self.seats[i].as_mut().expect("o'rin bor");
            if seat.connected != connected {
                seat.connected = connected;
                let waiting = self.stage != Stage::Playing && self.tour.is_none();
                seat.away_since = (!connected && waiting).then_some(now);
                self.watch(now);
                self.touch(now);
            }
        }
    }

    fn watch(&mut self, now: Instant) {
        let plays = self.seats.iter().flatten().any(|s| !s.is_bot() && s.connected && !s.autopilot && !s.left);
        self.empty_since = if plays { None } else { self.empty_since.or(Some(now)) };
    }

    /// Odam shu stolda o'tiribdimi (chiqib ketmagan).
    pub fn sits(&self, player_id: i64) -> bool {
        self.seat_of(player_id).and_then(|i| self.seats[i].as_ref()).is_some_and(|s| !s.left)
    }

    /// Stolni tark etish. O'yin paytida o'rin bot boshqaruviga o'tadi.
    pub fn leave(&mut self, player_id: i64, now: Instant) -> Result<(), ApiError> {
        let i = self.seat_of(player_id).ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "siz bu stolda emassiz"))?;
        match self.stage {
            Stage::Waiting => {
                self.seats[i] = None;
                // Sanoq paytida chiqib ketdi: o'yin boshlanmaydi, yangi o'yinchi kutiladi.
                self.start_at = None;
                self.clear_ai();
            }
            Stage::Playing | Stage::Finished => {
                let seat = self.seats[i].as_mut().expect("o'rin bor");
                seat.left = true;
                seat.autopilot = true;
                seat.connected = false;
                seat.ready = false;
            }
        }
        if self.stage == Stage::Finished {
            self.maybe_rematch(now);
        }
        // AI bilan o'yinda oxirgi odam chiqib ketdi: o'yin davom etmaydi, bank AI'niki (tikish qaytmaydi).
        if self.stage == Stage::Playing && self.has_ai() && self.humans_present() == 0 && self.settings.stake > 0 {
            let ai = self.ai_shares(|_| 1);
            self.settlement = Some(Settlement { round: self.round, winners: vec![HOUSE], weights: Vec::new(), ai });
        }
        self.watch(now);
        self.touch(now);
        Ok(())
    }

    /// O'yin tugagach "yana o'ynaymiz". Hamma qolgan odamlar tayyor bo'lsa
    /// yangi o'yin boshlanadi; tark etganlar o'rni bo'shaydi.
    pub fn ready(&mut self, player_id: i64, now: Instant) -> Result<(), ApiError> {
        let i = self.seat_of(player_id).ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "siz bu stolda emassiz"))?;
        if self.stage != Stage::Finished {
            return Err(ApiError::new(ErrorCode::NotFinished, "o'yin hali tugamagan"));
        }
        if self.tour.is_some() {
            return Err(ApiError::new(ErrorCode::BadRequest, "turnir o'yini qayta o'ynalmaydi"));
        }
        self.seats[i].as_mut().expect("o'rin bor").ready = true;
        if !self.maybe_rematch(now) {
            self.touch(now);
        }
        Ok(())
    }

    fn maybe_rematch(&mut self, now: Instant) -> bool {
        let humans: Vec<&Seat> = self.seats.iter().flatten().filter(|s| !s.is_bot() && !s.left).collect();
        if humans.is_empty() || !humans.iter().all(|s| s.ready) {
            return false;
        }
        // Ketganning o'rniga AI kerak bo'lsa stoldagi AI nomi bilan (raqamsizi eng qisqasi).
        let ai = self.seats.iter().flatten().filter(|s| s.ai).min_by_key(|s| s.name().len());
        let face: Option<Face> = ai.map(|s| Face {
            id: s.ai_payer.unwrap_or(HOUSE),
            name: s.name().trim_end_matches(" AI").to_string(),
            photo: s.ai_photo.clone(),
            balance: 0,
            power: s.ai_power,
        });
        let mut used: Vec<String> =
            self.seats.iter().flatten().filter(|s| s.is_bot()).map(|s| s.name().to_string()).collect();
        for i in 0..self.seats.len() {
            if self.seats[i].as_ref().is_some_and(|s| s.left) {
                self.seats[i] = None;
                if self.settings.mode == TableMode::Bot {
                    let name = BOT_NAMES.iter().find(|n| !used.iter().any(|u| u == *n)).copied().unwrap_or("Bot");
                    used.push(name.to_string());
                    self.seats[i] = Some(Seat::bot(name));
                } else if let Some(face) = &face {
                    self.seats[i] = Seat::next_ai(std::iter::once(face), &self.ai_names());
                }
            }
        }
        // Qayta o'yinni yutqazgandan keyingi o'yinchi boshlaydi; durangdan keyin eng kichik kozir egasi.
        let first = match &self.game {
            Some(Game::Durak(g)) => g.loser().map(|l| (l + 1) % self.settings.players),
            _ => None,
        };
        self.game = None;
        self.round += 1;
        if self.seats.iter().all(Option::is_some) {
            self.start(now, first);
        } else {
            self.stage = Stage::Waiting;
            for s in self.seats.iter_mut().flatten() {
                s.ready = false;
            }
            self.touch(now);
        }
        true
    }

    fn shuffled_deck(&mut self) -> Vec<Card> {
        let mut deck = deck36();
        deck.shuffle(&mut self.rng);
        deck
    }

    fn start(&mut self, now: Instant, first: Option<usize>) {
        for s in self.seats.iter_mut().flatten() {
            s.ready = false;
            s.timeouts = 0;
        }
        self.stage = Stage::Playing;
        self.start_at = None;
        self.ai_at = None;
        if std::mem::take(&mut self.friendly) && self.has_ai() {
            self.drop_stake();
        }
        self.ai_hold = self.stakes_with_ai();
        self.ai_meet = self.has_ai();
        self.result = None;
        self.settlement = None;
        self.quit.clear();
        let deck = self.shuffled_deck();
        self.game = Some(match self.settings.game {
            GameKind::Bura => {
                let config = BuraConfig {
                    players: self.settings.players,
                    penalty_limit: self.settings.penalty_limit,
                    closed_discards: self.settings.closed_discards,
                    teams: self.settings.teams,
                };
                let series = Series::new(config).expect("sozlama tekshirilgan");
                let deal = Deal::new(series.next_deal_config(), deck, None).expect("to'liq dasta");
                Game::Bura(Box::new(BuraGame {
                    deal_seats: series.active_seats().to_vec(),
                    series,
                    deal,
                    deal_no: 1,
                    recorded: false,
                    last: None,
                    next_deal_at: None,
                }))
            }
            GameKind::Durak => {
                let config = DurakConfig { players: self.settings.players, passing: self.settings.passing };
                Game::Durak(Box::new(Durak::new(config, deck, first).expect("to'liq dasta")))
            }
        });
        self.hold_until = Some(now + self.deal_time(self.cards_in_hands()));
        self.after_change(now);
    }

    fn cards_in_hands(&self) -> usize {
        match &self.game {
            Some(Game::Bura(g)) => (0..g.deal_seats.len()).map(|d| g.deal.hand(d).len()).sum(),
            Some(Game::Durak(g)) => (0..self.seats.len()).map(|s| g.hand(s).len()).sum(),
            None => 0,
        }
    }

    /// Dastadan `cards` ta karta tarqatilishi ekranda shuncha davom etadi (web/flow.js dealMs).
    fn deal_time(&self, cards: usize) -> Duration {
        if cards == 0 {
            return Duration::ZERO;
        }
        self.timing.deal_card * (cards.min(9) as u32 + 3)
    }

    /// O'yinchining yurishi.
    pub fn apply(&mut self, player_id: i64, rev: u64, req: u64, mv: GameMove, now: Instant) -> Result<(), ApiError> {
        let seat =
            self.seat_of(player_id).ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "siz bu stolda emassiz"))?;
        if req <= self.seats[seat].as_ref().expect("o'rin bor").last_req {
            return Err(ApiError::new(ErrorCode::Duplicate, "bu yurish allaqachon qabul qilingan"));
        }
        if self.stage != Stage::Playing {
            return Err(ApiError::new(ErrorCode::Illegal, "o'yin ketmayapti"));
        }
        if rev != self.rev {
            return Err(ApiError::new(ErrorCode::Stale, "holat yangilangan, qaytadan urinib ko'ring"));
        }
        let closed = self.play(seat, mv)?;
        self.hold_after(closed, now);
        let s = self.seats[seat].as_mut().expect("o'rin bor");
        s.last_req = req;
        s.timeouts = 0;
        if !s.left {
            s.autopilot = false;
        }
        self.watch(now);
        self.after_change(now);
        Ok(())
    }

    /// Yurishni o'yinga qo'llash (o'rin stol raqamida).
    fn play(&mut self, seat: usize, mv: GameMove) -> Result<Closed, ApiError> {
        match (self.game.as_mut(), mv) {
            (Some(Game::Bura(g)), GameMove::Bura { cards }) => {
                let d = g
                    .deal_seats
                    .iter()
                    .position(|&s| s == seat)
                    .ok_or_else(|| ApiError::new(ErrorCode::Illegal, "siz bu tarqatishda qatnashmaysiz"))?;
                // Kombinatsiya (Moskva, Molodka va boshqalar) e'lon qilinadi va to'liq yuriladi: egasi yozuv
                // chiqmasdan oldin bilmasdan bitta karta tashlasa, u qo'lda qoladi va kombinatsiya buzilmaydi.
                if let Some(c) = g.deal.combination_lead().filter(|c| c.seat == d) {
                    let whole = c.kind.cards(g.deal.hand(d));
                    if cards.len() != whole.len() || whole.iter().any(|x| !cards.contains(x)) {
                        return Err(ApiError::new(ErrorCode::Stale, "kombinatsiya e'lon qilinyapti"));
                    }
                }
                let events = g.deal.play(d, &cards).map_err(illegal)?;
                Ok(events
                    .iter()
                    .find_map(|e| match e {
                        BuraEvent::TrickTaken { drawn, .. } => Some(Closed::Trick { drawn: drawn.iter().sum() }),
                        _ => None,
                    })
                    .unwrap_or(Closed::No))
            }
            (Some(Game::Durak(g)), GameMove::Durak { action }) => {
                let card = !matches!(action, DurakAction::Take | DurakAction::Done);
                let events = g.act(seat, action).map_err(illegal)?;
                Ok(events
                    .iter()
                    .find_map(|e| match e {
                        DurakEvent::RoundEnded { drawn, .. } => Some(Closed::Round { drawn: drawn.iter().sum(), card }),
                        _ => None,
                    })
                    .unwrap_or(Closed::No))
            }
            _ => Err(ApiError::new(ErrorCode::BadRequest, "yurish bu o'yinga mos emas")),
        }
    }

    /// Holat o'zgargandan keyingi ishlar: tarqatish natijasini yozish,
    /// o'yin tugashini tekshirish, taymerlarni qayta qo'yish.
    fn after_change(&mut self, now: Instant) {
        // Avval oxirgi qo'l ko'rinadi va yig'iladi, keyin natija turadi.
        let pause =
            if self.deserted(now) { DESERTED_STEP } else { self.timing.trick_pause + self.timing.next_deal_pause };
        let mut finished = false;
        match &mut self.game {
            Some(Game::Bura(g)) if g.deal.is_finished() && !g.recorded => {
                g.recorded = true;
                let points = g.deal.points();
                let winner = g.deal.last_trick_winner().expect("tarqatish tugagan");
                let added = g.series.record_deal(&points, winner).expect("natija to'g'ri");
                let n = self.seats.len();
                let mut table_points = vec![None; n];
                let mut table_added = vec![0; n];
                for (d, &t) in g.deal_seats.iter().enumerate() {
                    table_points[t] = Some(points[d]);
                    table_added[t] = added[d];
                }
                g.last = Some(DealResult {
                    points: table_points,
                    penalties_added: table_added,
                    last_trick_winner: g.deal_seats[winner],
                });
                if matches!(g.series.status(), SeriesStatus::Finished { .. }) {
                    finished = true;
                } else {
                    g.next_deal_at = Some(now + pause);
                }
            }
            Some(Game::Durak(g)) if g.is_finished() => finished = true,
            _ => {}
        }
        if finished && self.stage == Stage::Playing {
            self.stage = Stage::Finished;
            self.quit = (0..self.seats.len()).filter(|&i| self.seats[i].as_ref().is_some_and(forfeited)).collect();
            self.settlement = self.compute_settlement();
        }
        self.touch(now);
    }

    /// Stoldagi o'rin egasining ismi (chat uchun).
    pub fn seat_name(&self, seat: usize) -> String {
        self.seats.get(seat).and_then(|s| s.as_ref()).map_or_else(String::new, |s| s.name().to_string())
    }

    /// O'rinlar kuchlisidan boshlab; har guruhda faqat `keep` ga mos o'rindagilar, bo'sh guruhlarsiz.
    /// Durang o'yinda bo'sh ro'yxat.
    fn ranked(&self, keep: impl Fn(&Seat) -> bool) -> Vec<Vec<usize>> {
        let n = self.seats.len();
        let all: Vec<Vec<usize>> = match &self.game {
            Some(Game::Bura(g)) => g.series.standings().into_iter().map(|s| s.seats).collect(),
            Some(Game::Durak(g)) => match g.loser() {
                Some(l) => vec![(0..n).filter(|&s| s != l).collect(), vec![l]],
                None => Vec::new(),
            },
            None => Vec::new(),
        };
        all.into_iter()
            .map(|group| group.into_iter().filter(|&i| self.seats[i].as_ref().is_some_and(&keep)).collect::<Vec<_>>())
            .filter(|group| !group.is_empty())
            .collect()
    }

    /// Tugagan o'yin: stoldagi odamlar va yutganmi. Chiqib ketgan yutmaydi: uning o'rnidagi bot birinchi
    /// bo'lsa ham g'alaba bank kabi qolgan o'yinchiga yoziladi.
    pub fn outcome(&self) -> Vec<(i64, bool)> {
        let top = self.ranked(|s| !forfeited(s)).into_iter().next().unwrap_or_default();
        let seat = |(i, s): (usize, &Option<Seat>)| Some((s.as_ref()?.player_id()?, top.contains(&i)));
        self.seats.iter().enumerate().filter_map(seat).collect()
    }

    /// Tugagan o'yin tarixi uchun ismlar: o'ynaganlar va yutganlar (durangda yutgan yo'q).
    pub fn names(&self) -> (String, String) {
        let top = self.ranked(|s| (s.ai || !s.is_bot()) && !forfeited(s)).into_iter().next().unwrap_or_default();
        // Odamlar chiqib ketib to'xtagan o'yinda AI yutgan bo'ladi.
        let quit = top.is_empty() && self.stage == Stage::Playing;
        let won_by = |(i, s): &(usize, &Option<Seat>)| top.contains(i) || (quit && s.as_ref().is_some_and(|s| s.ai));
        let list = |won: bool| {
            let seats = self.seats.iter().enumerate().filter(|s| !won || won_by(s));
            seats.filter_map(|(_, s)| Some(s.as_ref()?.name().replace(',', " "))).collect::<Vec<_>>().join(", ")
        };
        (list(false), list(true))
    }

    /// AI ham yutqazganlar orasidami (durang va AI yutgan o'yinda yo'q).
    pub fn ai_lost(&self) -> bool {
        let top = self.ranked(|s| !forfeited(s)).into_iter().next().unwrap_or_default();
        !top.is_empty()
            && self.seats.iter().enumerate().any(|(i, s)| s.as_ref().is_some_and(|s| s.ai) && !top.contains(&i))
    }

    pub fn ai_seats(&self) -> i32 {
        self.seats.iter().flatten().filter(|s| s.ai).count() as i32
    }

    /// O'yinni oxirigacha o'zi o'ynagan odamlar (chiqib ketgan yoki o'rnini bot boshqargan emas).
    /// Do'st taklifi mukofoti faqat shular uchun sanaladi.
    pub fn played_through(&self) -> Vec<i64> {
        self.seats.iter().flatten().filter(|s| !s.left && !s.autopilot).filter_map(Seat::player_id).collect()
    }

    /// O'rindagi odam (bot yoki bo'sh o'rin bo'lsa `None`).
    pub fn player_at(&self, seat: usize) -> Option<i64> {
        self.seats.get(seat)?.as_ref()?.player_id()
    }

    /// Tikishli o'yin tugadi: g'oliblarni aniqlash. Chiqib ketganlar
    /// yutmaydi: ular o'rniga o'rinlar ro'yxatidagi keyingi qatnashchi oladi.
    fn compute_settlement(&self) -> Option<Settlement> {
        if self.settings.stake == 0 && self.tour.is_none() {
            return None;
        }
        let groups = self.ranked(|s| (s.ai || !s.is_bot()) && !forfeited(s));
        if let Some(Game::Bura(g)) = &self.game {
            if self.seats.len() >= 3 && !self.settings.teams {
                return Some(self.ranked_settlement(g, groups));
            }
        }
        let seats = groups.into_iter().next().unwrap_or_default();
        let winners = seats.iter().map(|&s| self.payee(s)).collect();
        let ai = self.ai_shares(|s| seats.contains(&s).into());
        Some(Settlement { round: self.round, winners, weights: Vec::new(), ai })
    }

    /// O'rinning ulushi kimga tegadi: odamga yoki (AI bo'lsa) serverga.
    fn payee(&self, seat: usize) -> i64 {
        self.seats[seat].as_ref().and_then(Seat::player_id).unwrap_or(HOUSE)
    }

    /// Har bir AI o'rni: egasi va bankdagi ulushi.
    fn ai_shares(&self, weight: impl Fn(usize) -> u32) -> Vec<(i64, u32)> {
        let ai = self.seats.iter().enumerate().filter_map(|(i, s)| Some((i, s.as_ref().filter(|s| s.ai)?)));
        ai.map(|(i, s)| (s.ai_payer.unwrap_or(HOUSE), weight(i))).collect()
    }

    /// Bura 3–4 kishi: chegaraga yetganlar yutqazadi, qolganlar o'rni
    /// bo'yicha ulush oladi. Chiqib ketganlar o'rinlardan olib tashlanadi,
    /// keyingilar bir pog'ona ko'tariladi. Teng o'rinlar ulushni bo'lishadi.
    /// Hamma chegaraga yetgan bo'lsa birinchi o'rin(lar) bankni oladi.
    fn ranked_settlement(&self, g: &BuraGame, groups: Vec<Vec<usize>>) -> Settlement {
        let limit = self.settings.penalty_limit;
        let pens = g.series.penalties();
        let safe: Vec<Vec<usize>> = groups
            .iter()
            .map(|grp| grp.iter().copied().filter(|&s| pens[s] < limit).collect::<Vec<_>>())
            .filter(|grp| !grp.is_empty())
            .collect();
        let paid_groups = if safe.is_empty() { groups.into_iter().take(1).collect() } else { safe };
        let paid: usize = paid_groups.iter().map(Vec::len).sum();
        let table = place_weights(paid);
        // 6 ga ko'paytiramiz: 1–3 kishilik tenglikda ulush butun son bo'lib bo'linadi.
        let mut pos = 0;
        let mut winners = Vec::new();
        let mut weights = Vec::new();
        let mut by_seat = vec![0; self.seats.len()];
        for grp in paid_groups {
            let k = grp.len();
            let sum: u32 = (pos..pos + k).map(|i| table.get(i).copied().unwrap_or(0) * 6).sum();
            pos += k;
            for s in grp {
                winners.push(self.payee(s));
                weights.push(sum / k as u32);
                by_seat[s] = sum / k as u32;
            }
        }
        Settlement { round: self.round, winners, weights, ai: self.ai_shares(|s| by_seat[s]) }
    }

    /// O'yinni anchadan beri hech kim o'ynamayapti: hamma ilovani yopgan yoki yurmay qo'ygan. Qolgan yurishlar ko'rsatish
    /// pauzalarisiz ketadi, aks holda Bura yana 10 daqiqacha band turadi va stol yopilib, tashlab ketilgan
    /// o'yinning tikishi yutgan tomonga emas, orqaga qaytadi.
    fn deserted(&self, now: Instant) -> bool {
        self.settings.mode != TableMode::Bot && self.empty_since.is_some_and(|t| t + self.timing.wait_grace <= now)
    }

    /// Holat raqamini oshirish va taymerlarni yangilash.
    fn touch(&mut self, now: Instant) {
        self.rev += 1;
        if self.stage != Stage::Playing {
            self.bot_at = None;
            self.combo_at = None;
            self.deadline = None;
            self.deadline_for.clear();
            self.ai_at = self
                .wants_ai()
                .then(|| self.ai_at.unwrap_or(self.open_at.map_or(now, |t| t.max(now)) + self.timing.ai_wait));
            return;
        }
        let pending = self.pending();
        let any_bot = (0..self.seats.len()).any(|s| self.server_drives(s) && self.bot_move(s).is_some());
        let deserted = self.deserted(now);
        let hold = self.hold_until.filter(|&t| t > now && !deserted);
        let mut any_bot = any_bot;
        if self.combo_lead().is_some() {
            // Kombinatsiya: hamma ogohlantirishni ko'radi, keyin server o'zi yuradi.
            // Shu orada bot ham, vaqt hisoblagich ham kutadi.
            any_bot = false;
            if self.combo_at.is_none() {
                self.combo_at = Some(
                    hold.unwrap_or(now).max(now) + if deserted { DESERTED_STEP } else { self.timing.claim_window },
                );
            }
        } else {
            self.combo_at = None;
        }
        // Bot «o'ylaydi»: har yurishda biroz boshqa vaqt (jonli o'yinchidek), testlarda (qisqa vaqt) yo'q.
        let think = if deserted {
            DESERTED_STEP.min(self.timing.bot_delay)
        } else if self.timing.bot_delay >= Duration::from_millis(300) {
            let mut rng = rand::rng();
            // AI odamdek: ba'zan darhol, ba'zan uzoqroq o'ylab yuradi.
            let more = match (self.has_ai(), rng.random_range(0..6)) {
                (false, _) => 0..700,
                (true, 0) => 1800..3400,
                (true, _) => 100..1900,
            };
            self.timing.bot_delay + Duration::from_millis(rng.random_range(more))
        } else {
            self.timing.bot_delay
        };
        // Tarqatishdan keyin ham bir zum o'ylaydi: karta qo'lga tegmay turib yurib yubormaydi.
        self.bot_at = any_bot.then(|| hold.map_or(now + think, |h| (h + think / 3).max(now + think)));
        let humans: Vec<usize> = pending.iter().copied().filter(|&s| !self.server_drives(s)).collect();
        // Bot bilan mashqda hech kim kutmaydi: odamning vaqti cheklanmaydi va
        // server uning o'rniga o'zi yurmaydi.
        if humans.is_empty() || self.settings.mode == TableMode::Bot || self.combo_at.is_some() {
            self.deadline = None;
            self.deadline_for.clear();
        } else if self.deadline.is_none() || self.deadline_for != humans {
            let wait = if deserted { DESERTED_STEP } else { self.timing.turn_timeout };
            self.deadline = Some(hold.unwrap_or(now) + wait);
            self.deadline_for = humans;
        }
    }

    /// Qo'l yopilgan bo'lsa, ko'rsatish pauzasini boshlaydi.
    fn hold_after(&mut self, closed: Closed, now: Instant) {
        // Har yurishdan keyin vaqt boshidan: navbat o'sha odamda qolsa ham (Durakda keyingi kartani urish,
        // Burada qo'lni olib yana yurish) oldingi yurishdan qolgan soniyalar bilan qolmaydi.
        self.deadline = None;
        let pause = match closed {
            Closed::No => return,
            Closed::Trick { drawn } => self.timing.trick_pause + self.deal_time(drawn),
            Closed::Round { drawn, card } => {
                let last = if card { self.timing.round_pause * 4 / 5 } else { Duration::ZERO };
                self.timing.round_pause + last + self.deal_time(drawn)
            }
        };
        self.hold_until = Some(now + pause);
    }

    /// Bura: kombinatsiya bilan yuradigan stol o'rni.
    fn combo_lead(&self) -> Option<usize> {
        match &self.game {
            Some(Game::Bura(g)) => g.deal.combination_lead().map(|c| g.deal_seats[c.seat]),
            _ => None,
        }
    }

    fn server_drives(&self, seat: usize) -> bool {
        self.seats[seat].as_ref().is_some_and(Seat::driven_by_server)
    }

    /// Yurishi kutilayotgan stol o'rinlari.
    pub fn pending(&self) -> Vec<usize> {
        if self.stage != Stage::Playing {
            return Vec::new();
        }
        match &self.game {
            Some(Game::Bura(g)) if !g.deal.is_finished() => match g.deal.combination_lead() {
                Some(c) => vec![g.deal_seats[c.seat]],
                None => vec![g.deal_seats[g.deal.turn()]],
            },
            Some(Game::Durak(g)) => g.awaiting(),
            _ => Vec::new(),
        }
    }

    /// Bot mantig'i shu o'rin uchun tanlagan yurish.
    fn bot_move(&self, seat: usize) -> Option<GameMove> {
        match &self.game {
            Some(Game::Bura(g)) if !g.deal.is_finished() => {
                let d = g.deal_seats.iter().position(|&s| s == seat)?;
                bot::bura_move(&g.deal.view(d)).map(|cards| GameMove::Bura { cards })
            }
            Some(Game::Durak(g)) => bot::durak_move(&g.view(seat)).map(|action| GameMove::Durak { action }),
            _ => None,
        }
    }

    /// Server boshqaradigan o'rinning yurishi: AI o'ylab yuradi, oddiy bot va avtopilot sodda.
    fn served_move(&mut self, seat: usize) -> Option<GameMove> {
        if !self.seats[seat].as_ref().is_some_and(|s| s.ai) {
            return self.bot_move(seat);
        }
        let mut dice = Dice::new(self.rng.random());
        let skill = self.seats[seat].as_ref().and_then(|s| s.ai_skill).unwrap_or(AI_SKILL);
        let effort = Effort::of(skill, Some(Instant::now() + AI_THINK));
        match &self.game {
            Some(Game::Bura(g)) if !g.deal.is_finished() => {
                let d = g.deal_seats.iter().position(|&s| s == seat)?;
                ai::bura_move(&g.deal, d, effort, &mut dice).map(|cards| GameMove::Bura { cards })
            }
            Some(Game::Durak(g)) => ai::durak_move(g, seat, effort, &mut dice).map(|action| GameMove::Durak { action }),
            _ => None,
        }
    }

    /// Vaqti tugagan odam uchun xavfsiz yurish. Bura'da eng arzon kartalar
    /// (bot mantig'i), Durak'da himoyachi oladi, hujumchilar "tamom" deydi.
    fn timeout_move(&self, seat: usize) -> Option<GameMove> {
        match &self.game {
            Some(Game::Durak(g)) => {
                let action = if g.table().is_empty() {
                    return self.bot_move(seat);
                } else if seat == g.defender() {
                    DurakAction::Take
                } else {
                    DurakAction::Done
                };
                Some(GameMove::Durak { action })
            }
            _ => self.bot_move(seat),
        }
    }

    /// Keyingi rejalashtirilgan voqea vaqti.
    pub fn next_wake(&self) -> Option<Instant> {
        let deal = match &self.game {
            Some(Game::Bura(g)) => g.next_deal_at,
            _ => None,
        };
        let join_by = self.tour.as_ref().filter(|_| self.stage == Stage::Waiting).map(|t| t.join_by);
        let away = self.away_deadline();
        [self.bot_at, self.combo_at, self.deadline, deal, join_by, self.start_at, away, self.ai_at]
            .into_iter()
            .flatten()
            .min()
    }

    /// Kutish xonasida ulanmagan o'yinchining eng yaqin chiqarilish vaqti.
    fn away_deadline(&self) -> Option<Instant> {
        let grace = match self.stage {
            Stage::Waiting => self.timing.wait_grace,
            Stage::Finished if self.someone_ready() => self.rematch_grace(),
            _ => return None,
        };
        self.seats
            .iter()
            .flatten()
            .filter(|s| !s.left && !s.ready)
            .filter_map(|s| s.away_since)
            .min()
            .map(|t| t + grace)
    }

    /// Onlayn stolda kimdir «Yana o'ynash»ni bosib qolganlarni kutyapti.
    fn someone_ready(&self) -> bool {
        self.settings.mode == TableMode::Public
            && self.seats.iter().flatten().any(|s| !s.is_bot() && !s.left && s.ready && s.connected)
    }

    pub fn done_keep(&self) -> Duration {
        self.timing.done_keep
    }

    /// Uzilgan odam qaytishi uchun beriladigan vaqt.
    pub fn wait_grace(&self) -> Duration {
        self.timing.wait_grace
    }

    fn rematch_grace(&self) -> Duration {
        self.timing.wait_grace.min(REMATCH_GRACE)
    }

    /// O'yin tugagach ilovani yopib ketganlar cheksiz kutilmaydi: o'rni bo'shaydi, «Yana o'ynash»ni
    /// bosganlar davom etadi (bo'sh o'ringa odam yoki AI keladi).
    fn drop_silent(&mut self, now: Instant) -> bool {
        if self.stage != Stage::Finished || !self.someone_ready() {
            return false;
        }
        let grace = self.rematch_grace();
        let mut gone = false;
        for s in self.seats.iter_mut().flatten().filter(|s| !s.left && !s.ready) {
            if s.away_since.is_some_and(|t| t + grace <= now) {
                s.left = true;
                gone = true;
            }
        }
        gone && (self.maybe_rematch(now) || {
            self.touch(now);
            true
        })
    }

    /// Kutish xonasidan chiqib ketib qaytmaganlar o'rnidan chiqariladi: stol
    /// «ulanmagan» odamlar bilan ochiq qolib ketmasin. Ularning tikishini aktor qaytaradi.
    fn drop_away(&mut self, now: Instant) -> bool {
        if self.stage != Stage::Waiting {
            return false;
        }
        let grace = self.timing.wait_grace;
        let mut dropped = false;
        for slot in &mut self.seats {
            let gone = slot.as_ref().and_then(|s| s.away_since).is_some_and(|t| t + grace <= now);
            if gone {
                if let Some(id) = slot.take().and_then(|s| s.player_id()) {
                    self.dropped.push(id);
                }
                dropped = true;
            }
        }
        if dropped {
            self.start_at = None;
            self.clear_ai();
            self.touch(now);
        }
        dropped
    }

    /// Kutish xonasidan chiqarilganlar (tikishini qaytarish uchun), bir marta beriladi.
    pub fn take_dropped(&mut self) -> Vec<i64> {
        std::mem::take(&mut self.dropped)
    }

    /// Turnir o'yiniga vaqtida kelmaganlar: kelgani yutadi, hech kim
    /// kelmagan bo'lsa birinchi o'yinchi o'tadi (turnir to'xtab qolmasin).
    fn no_show(&mut self, now: Instant) -> bool {
        let Some(t) = &self.tour else { return false };
        if self.stage != Stage::Waiting || now < t.join_by || self.start_at.is_some() {
            return false;
        }
        let seated: Vec<i64> = self.seats.iter().flatten().filter_map(Seat::player_id).collect();
        // Hech kim kelmadi: g'olib yo'q (sovrin shunchaki birinchi yozilganga ketmasin).
        let winners = if seated.len() == 1 { seated } else { Vec::new() };
        self.stage = Stage::Finished;
        self.walkover = true;
        self.settlement = Some(Settlement { round: self.round, winners, weights: Vec::new(), ai: Vec::new() });
        self.touch(now);
        true
    }

    /// Vaqti kelgan bitta ishni bajarish. Biror narsa o'zgargan bo'lsa `true`.
    pub fn tick(&mut self, now: Instant) -> bool {
        if self.no_show(now) {
            return true;
        }
        if self.drop_away(now) || self.drop_silent(now) {
            return true;
        }
        if self.stage == Stage::Waiting && self.start_at.is_some_and(|t| t <= now) {
            self.start_at = None;
            if self.seats.iter().all(Option::is_some) {
                self.start(now, None);
            } else {
                self.touch(now);
            }
            return true;
        }
        if self.ai_at.is_some_and(|t| t <= now) {
            self.ai_at = None;
            self.ai_due = self.wants_ai();
            return true;
        }
        if self.stage != Stage::Playing {
            return false;
        }
        // 1. Bura: keyingi tarqatish.
        if let Some(Game::Bura(g)) = &self.game {
            if g.next_deal_at.is_some_and(|t| t <= now) {
                self.next_deal(now);
                return true;
            }
        }
        // 2. Kombinatsiya: ogohlantirishdan keyin egasining kartalari o'zi yuriladi.
        if self.combo_at.is_some_and(|t| t <= now) {
            self.combo_at = None;
            if let Some(seat) = self.combo_lead() {
                let mv = match &self.game {
                    Some(Game::Bura(g)) => g
                        .deal_seats
                        .iter()
                        .position(|&s| s == seat)
                        .and_then(|d| bot::bura_move(&g.deal.view(d)))
                        .map(|cards| GameMove::Bura { cards }),
                    _ => None,
                };
                if let Some(mv) = mv {
                    if let Ok(closed) = self.play(seat, mv) {
                        self.hold_after(closed, now);
                        self.after_change(now);
                        return true;
                    }
                }
            }
            self.touch(now);
            return true;
        }
        // 3. Bot (yoki avtopilot) yurishi: avval kutilayotganlar.
        if self.bot_at.is_some_and(|t| t <= now) {
            let pending = self.pending();
            let order = pending.iter().copied().chain(0..self.seats.len());
            for seat in order {
                if !self.server_drives(seat) {
                    continue;
                }
                if let Some(mv) = self.served_move(seat) {
                    if let Ok(closed) = self.play(seat, mv) {
                        self.hold_after(closed, now);
                        self.after_change(now);
                        return true;
                    }
                }
            }
            self.bot_at = None;
        }
        // 4. Odamning vaqti tugadi.
        if self.deadline.is_some_and(|t| t <= now) {
            let mut changed = false;
            let seats = std::mem::take(&mut self.deadline_for);
            self.deadline = None;
            for seat in seats {
                if !self.pending().contains(&seat) || self.server_drives(seat) {
                    continue;
                }
                let afk = self.timing.afk_takeover;
                if let Some(s) = self.seats[seat].as_mut() {
                    s.timeouts += 1;
                    if s.timeouts >= afk {
                        s.autopilot = true;
                    }
                }
                self.watch(now);
                if let Some(mv) = self.timeout_move(seat) {
                    if let Ok(closed) = self.play(seat, mv) {
                        self.hold_after(closed, now);
                        changed = true;
                        self.after_change(now);
                    }
                }
            }
            if !changed {
                self.touch(now);
            }
            return true;
        }
        false
    }

    fn next_deal(&mut self, now: Instant) {
        let deck = self.shuffled_deck();
        if let Some(Game::Bura(g)) = &mut self.game {
            g.next_deal_at = None;
            g.deal = Deal::new(g.series.next_deal_config(), deck, g.series.next_first_leader()).expect("to'liq dasta");
            g.deal_seats = g.series.active_seats().to_vec();
            g.deal_no += 1;
            g.recorded = false;
        }
        self.hold_until = Some(now + self.deal_time(self.cards_in_hands()));
        self.after_change(now);
    }

    /// O'yinchiga (yoki kuzatuvchiga, `None`) ko'rinadigan holat.
    pub fn view(&self, player_id: Option<i64>, now: Instant) -> TableView {
        let you = player_id.and_then(|id| self.seat_of(id));
        let seats = self
            .seats
            .iter()
            .map(|s| {
                s.as_ref().map(|s| SeatView {
                    name: s.name().to_string(),
                    photo: s.photo().map(str::to_string),
                    gold: matches!(&s.occupant, Occupant::Human(p) if p.gold),
                    bot: s.is_bot(),
                    ai: s.ai,
                    autopilot: s.autopilot,
                    connected: s.connected,
                    ready: s.ready,
                })
            })
            .collect();
        let game = self.game.as_ref().map(|g| match g {
            Game::Bura(g) => GameView::Bura(Box::new(self.bura_view(g, you))),
            Game::Durak(g) => GameView::Durak(Box::new(DurakTableView { view: g.view(you.unwrap_or(usize::MAX)) })),
        });
        TableView {
            code: self.code.clone(),
            settings: self.settings,
            stage: self.stage,
            rev: self.rev,
            seats,
            you,
            your_req: you.and_then(|i| self.seats[i].as_ref()).map_or(0, |s| s.last_req),
            pending: self.pending(),
            deadline_ms: self.deadline.map(|d| d.saturating_duration_since(now).as_millis() as u64),
            combo_ms: self.combo_at.map(|d| d.saturating_duration_since(now).as_millis() as u64),
            combo_warn_ms: self.combo_at.map(|_| self.timing.claim_window.as_millis() as u64),
            ai_in_ms: self.ai_at.map(|d| d.saturating_duration_since(now).as_millis() as u64),
            friendly: self.friendly,
            start_in_ms: self.start_at.map(|d| d.saturating_duration_since(now).as_millis() as u64),
            result: self.result.clone(),
            quit: self.quit.clone(),
            tour: self.tour.as_ref().map(|t| crate::protocol::TourRef {
                id: t.tour.clone(),
                round: t.round,
                join_in_s: t.join_by.saturating_duration_since(now).as_secs(),
                walkover: self.walkover,
            }),
            play: game,
        }
    }

    fn bura_view(&self, g: &BuraGame, you: Option<usize>) -> BuraView {
        let n = self.seats.len();
        let map = |d: usize| g.deal_seats[d];
        let remap_trick = |t: TrickView| TrickView {
            leader: map(t.leader),
            combination: t.combination,
            best_seat: map(t.best_seat),
            plays: t.plays.into_iter().map(|p| PlayView { seat: map(p.seat), ..p }).collect(),
        };
        let own = you.and_then(|t| g.deal_seats.iter().position(|&s| s == t));
        let v = g.deal.view(own.unwrap_or(usize::MAX));
        let mut hand_counts = vec![0; n];
        for (d, &c) in v.hand_counts.iter().enumerate() {
            hand_counts[map(d)] = c;
        }
        let deal = DealView {
            seat: you.unwrap_or(0),
            hand: v.hand,
            hand_counts,
            my_points: v.my_points,
            trump_card: v.trump_card,
            stock: v.stock,
            turn: map(v.turn),
            trick: v.trick.map(remap_trick),
            last_trick: v.last_trick.map(remap_trick),
            combination_claimant: v.combination_claimant.map(map),
            combination_lead: v.combination_lead.map(|c| ComboLead { seat: map(c.seat), ..c }),
            finished: v.finished,
            teams: v.teams,
        };
        let active = g.series.active_seats();
        let finished = matches!(g.series.status(), SeriesStatus::Finished { .. });
        BuraView {
            deal_no: g.deal_no,
            penalties: g.series.penalties().to_vec(),
            draw_debt: g.series.draw_debt(),
            out: (0..n).map(|s| !active.contains(&s)).collect(),
            deal,
            last_deal: g.last.clone(),
            standings: finished.then(|| g.series.standings()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::TableMode;

    fn p(id: i64, name: &str) -> PlayerInfo {
        PlayerInfo::new(id, name)
    }

    fn settings(game: GameKind, players: usize, mode: TableMode) -> TableSettings {
        TableSettings {
            game,
            players,
            mode,
            penalty_limit: 6,
            closed_discards: false,
            passing: false,
            teams: false,
            voice: false,
            stake: 0,
        }
    }

    fn fast() -> Timing {
        Timing {
            bot_delay: Duration::from_millis(10),
            turn_timeout: Duration::from_secs(5),
            next_deal_pause: Duration::from_millis(20),
            trick_pause: Duration::from_millis(15),
            round_pause: Duration::from_millis(5),
            deal_card: Duration::from_millis(1),
            claim_window: Duration::from_millis(15),
            done_keep: Duration::from_secs(1),
            afk_takeover: 2,
            tour_join: Duration::from_secs(5),
            tour_start: Duration::ZERO,
            start_countdown: Duration::ZERO,
            wait_grace: Duration::from_secs(60),
            ai_wait: Duration::from_secs(30),
            return_time: Duration::from_millis(50),
        }
    }

    /// Rejalashtirilgan voqealarni o'yin tugaguncha yoki odam navbati kelguncha yurgizadi.
    fn run_until_human(t: &mut TableState, now: &mut Instant) {
        for _ in 0..5000 {
            if t.stage() != Stage::Playing {
                return;
            }
            let pending = t.pending();
            if pending.iter().any(|&s| !t.server_drives(s)) && t.bot_at.is_none() {
                return;
            }
            match t.next_wake() {
                Some(w) => {
                    *now = (*now).max(w);
                    t.tick(*now);
                }
                None => return,
            }
        }
        panic!("o'yin qotib qoldi");
    }

    #[test]
    fn yandex_origin_survives_handover() {
        let mut table = TableState::new(
            "YANDEX".into(),
            settings(GameKind::Durak, 2, TableMode::Public),
            &p(1, "One"),
            fast(),
            None,
        )
        .unwrap();
        assert!(!table.is_yandex());
        table.mark_yandex();
        let saved = table.save().unwrap();
        let restored = TableState::restore(&saved.state, fast(), Instant::now()).unwrap();
        assert!(restored.is_yandex());
        let mut old: serde_json::Value = serde_json::from_str(&saved.state).unwrap();
        old.as_object_mut().unwrap().remove("yandex");
        let restored = TableState::restore(&old.to_string(), fast(), Instant::now()).unwrap();
        assert!(!restored.is_yandex());
    }

    #[test]
    fn friends_table_fills_and_starts() {
        let now = Instant::now();
        let (ali, vali, gani) = (p(1, "Ali"), p(2, "Vali"), p(3, "G'ani"));
        let mut t =
            TableState::new("AAAAAA".into(), settings(GameKind::Durak, 2, TableMode::Friends), &ali, fast(), Some(1))
                .unwrap();
        assert_eq!(t.join(&ali, now), Ok(0));
        assert_eq!(t.stage(), Stage::Waiting);
        assert_eq!(t.join(&ali, now), Ok(0), "qayta kirish o'sha o'rinni qaytaradi");
        assert_eq!(t.join(&vali, now), Ok(1));
        assert_eq!(t.stage(), Stage::Playing);
        assert_eq!(t.join(&gani, now).unwrap_err().code, ErrorCode::Started);
        assert!(!t.pending().is_empty());
    }

    #[test]
    fn waiting_leave_frees_seat() {
        let now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let mut t =
            TableState::new("A".into(), settings(GameKind::Bura, 3, TableMode::Public), &ali, fast(), Some(1)).unwrap();
        t.join(&ali, now).unwrap();
        t.join(&vali, now).unwrap();
        t.leave(1, now).unwrap();
        assert_eq!(t.summary().seated, 1);
        assert_eq!(t.humans_present(), 1);
        assert_eq!(t.leave(1, now).unwrap_err().code, ErrorCode::NotSeated);
    }

    #[test]
    fn bad_settings_rejected() {
        let ali = p(1, "Ali");
        let mut s = settings(GameKind::Bura, 2, TableMode::Friends);
        s.penalty_limit = 7;
        assert_eq!(TableState::new("A".into(), s, &ali, fast(), None).err().unwrap().code, ErrorCode::BadRequest);
        let s = settings(GameKind::Durak, 5, TableMode::Friends);
        assert!(TableState::new("A".into(), s, &ali, fast(), None).is_err());
    }

    #[test]
    fn bot_table_is_private() {
        let now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let mut t =
            TableState::new("B".into(), settings(GameKind::Bura, 4, TableMode::Bot), &ali, fast(), Some(2)).unwrap();
        assert_eq!(t.join(&ali, now), Ok(0));
        assert_eq!(t.stage(), Stage::Playing);
        assert_eq!(t.join(&vali, now).unwrap_err().code, ErrorCode::BotTable);
        let v = t.view(Some(1), now);
        assert_eq!(v.seats.iter().flatten().filter(|s| s.bot).count(), 3);
    }

    #[test]
    fn stale_and_duplicate_moves() {
        let mut now = Instant::now();
        let ali = p(1, "Ali");
        let mut t =
            TableState::new("C".into(), settings(GameKind::Bura, 2, TableMode::Bot), &ali, fast(), Some(3)).unwrap();
        t.join(&ali, now).unwrap();
        run_until_human(&mut t, &mut now);
        let v = t.view(Some(1), now);
        let GameView::Bura(b) = v.play.as_ref().unwrap() else { panic!() };
        let mv = GameMove::Bura { cards: bot::bura_move(&b.deal).unwrap() };
        assert_eq!(t.apply(1, v.rev + 1, 1, mv.clone(), now).unwrap_err().code, ErrorCode::Stale);
        t.apply(1, v.rev, 1, mv.clone(), now).unwrap();
        assert_eq!(t.apply(1, t.rev(), 1, mv.clone(), now).unwrap_err().code, ErrorCode::Duplicate);
        assert_eq!(t.view(Some(1), now).your_req, 1);
        assert_eq!(t.apply(99, t.rev(), 5, mv, now).unwrap_err().code, ErrorCode::NotSeated);
        let wrong = GameMove::Durak { action: DurakAction::Take };
        assert_eq!(t.apply(1, t.rev(), 2, wrong, now).unwrap_err().code, ErrorCode::BadRequest);
    }

    #[test]
    fn views_hide_other_hands() {
        let now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let mut t =
            TableState::new("D".into(), settings(GameKind::Durak, 2, TableMode::Friends), &ali, fast(), Some(4))
                .unwrap();
        t.join(&ali, now).unwrap();
        t.join(&vali, now).unwrap();
        let hand = |v: &TableView| match v.play.as_ref().unwrap() {
            GameView::Durak(d) => d.view.hand.clone(),
            _ => panic!(),
        };
        let a = t.view(Some(1), now);
        let b = t.view(Some(2), now);
        assert_eq!(hand(&a).len(), 6);
        assert!(hand(&a).iter().all(|c| !hand(&b).contains(c)));
        assert!(hand(&t.view(None, now)).is_empty(), "kuzatuvchi qo'l ko'rmaydi");
        let json = serde_json::to_string(&a).unwrap();
        for c in hand(&b) {
            assert!(
                !json.contains(&format!("\"{c}\"")) || c == t_trump(&a),
                "Alining holatida Valining kartasi {c} bor"
            );
        }
    }

    fn t_trump(v: &TableView) -> Card {
        match v.play.as_ref().unwrap() {
            GameView::Durak(d) => d.view.trump_card,
            GameView::Bura(b) => b.deal.trump_card,
        }
    }

    /// Odam faqat bot mantig'i bilan yuradi: to'liq o'yin oxirigacha yetadi.
    fn play_out(game: GameKind, players: usize, seed: u64) -> TableState {
        let mut now = Instant::now();
        let ali = p(1, "Ali");
        let mut s = settings(game, players, TableMode::Bot);
        s.passing = seed.is_multiple_of(2);
        s.closed_discards = seed % 2 == 1;
        let mut t = TableState::new("E".into(), s, &ali, fast(), Some(seed)).unwrap();
        t.join(&ali, now).unwrap();
        let mut req = 0;
        for _ in 0..20_000 {
            run_until_human(&mut t, &mut now);
            if t.stage() == Stage::Finished {
                return t;
            }
            let v = t.view(Some(1), now);
            let mv = match v.play.as_ref().unwrap() {
                GameView::Bura(b) => bot::bura_move(&b.deal).map(|cards| GameMove::Bura { cards }),
                GameView::Durak(d) => bot::durak_move(&d.view).map(|action| GameMove::Durak { action }),
            };
            let mv = mv.unwrap_or_else(|| panic!("navbat odamda, lekin yurish yo'q: {:?}", v.pending));
            req += 1;
            t.apply(1, v.rev, req, mv, now).unwrap_or_else(|e| panic!("{game:?} seed {seed}: {e:?}"));
        }
        panic!("o'yin tugamadi");
    }

    #[test]
    fn full_bot_games_finish() {
        for seed in 0..12 {
            for players in 2..=4 {
                for game in [GameKind::Bura, GameKind::Durak] {
                    let t = play_out(game, players, seed);
                    let v = t.view(Some(1), Instant::now());
                    assert_eq!(v.stage, Stage::Finished);
                    assert!(v.pending.is_empty() && v.deadline_ms.is_none());
                    if let Some(GameView::Bura(b)) = &v.play {
                        let st = b.standings.as_ref().unwrap();
                        assert_eq!(st.iter().map(|s| s.seats.len()).sum::<usize>(), players);
                        assert!(b.last_deal.is_some());
                    }
                }
            }
        }
    }

    #[test]
    fn timeout_moves_then_autopilot_then_return() {
        let mut now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let mut t = TableState::new("F".into(), settings(GameKind::Bura, 2, TableMode::Friends), &ali, fast(), Some(5))
            .unwrap();
        t.join(&ali, now).unwrap();
        t.join(&vali, now).unwrap();
        let first = t.pending()[0];
        let rev = t.rev();
        let deadline = t.view(None, now).deadline_ms.unwrap();
        // Boshidagi tarqatish ko'rsatilguncha vaqt hisoblanmaydi.
        assert!(deadline > 4000 && deadline <= 5100, "{deadline}");
        now += Duration::from_millis(5100);
        assert!(t.tick(now));
        assert!(t.rev() > rev, "vaqt tugagach server yurdi");
        assert_eq!(t.pending()[0], 1 - first, "navbat keyingisiga o'tdi");
        assert!(!t.view(None, now).seats[first].as_ref().unwrap().autopilot, "bir marta hali avtopilot emas");

        // Ikkalasi ham javob bermaydi: ikkinchi marta avtopilot yoqiladi va o'yin o'zi tugaydi.
        run_to_end(&mut t, &mut now);
        assert_eq!(t.stage(), Stage::Finished);
        let v = t.view(None, now);
        assert!(v.seats.iter().flatten().all(|s| s.autopilot));

        // Qaytib kelgan o'yinchi avtopilotdan chiqadi.
        t.join(&ali, now).unwrap();
        assert!(!t.view(None, now).seats[0].as_ref().unwrap().autopilot);
    }

    /// O'yin o'rtasida ilovani yopib ketgan odamning stoli 10 daqiqalab band turmaydi, ko'rib turganlarda
    /// esa o'yin odatdagi tezlikda ketadi.
    #[test]
    fn deserted_game_ends_soon() {
        for game in [GameKind::Bura, GameKind::Durak] {
            for seed in 0..6 {
                let start = Instant::now();
                let mut now = start;
                let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
                let new = || {
                    let s = settings(game, 2, TableMode::Public);
                    let mut t = TableState::new("F".into(), s, &ali, Timing::default(), Some(seed)).unwrap();
                    t.join(&ali, start).unwrap();
                    t.join(&vali, start).unwrap();
                    t
                };
                let mut t = new();
                for _ in 0..200 {
                    if t.stage() == Stage::Playing {
                        break;
                    }
                    now = now.max(t.next_wake().unwrap());
                    t.tick(now);
                }
                assert_eq!(t.stage(), Stage::Playing);
                let gone = now;
                t.set_connected(1, false, now);
                assert!(!t.deserted(now + Duration::from_secs(3600)), "Vali hali stolda");
                t.set_connected(2, false, now);
                assert!(!t.deserted(now + Duration::from_secs(119)), "qaytishga vaqt bor");
                run_to_end(&mut t, &mut now);
                let took = now - gone;
                assert!(took < Duration::from_secs(240), "{game:?} {seed}: {took:?}");
                // Qaytgan odam kelguncha tugamagan o'yin yana odatdagi tezlikda.
                t.join(&ali, now).unwrap();
                assert!(!t.deserted(now + Duration::from_secs(3600)));
            }
        }
    }

    /// Ilovasi ochiq, lekin o'zi yurmayotgan odam: ikki yurishi o'tib ketgach o'yin cho'zilmay tugaydi.
    #[test]
    fn idle_game_ends_soon() {
        for game in [GameKind::Bura, GameKind::Durak] {
            for seed in 0..6 {
                let start = Instant::now();
                let mut now = start;
                let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
                let s = settings(game, 2, TableMode::Public);
                let mut t = TableState::new("F".into(), s, &ali, Timing::default(), Some(seed)).unwrap();
                t.join(&ali, start).unwrap();
                t.join(&vali, start).unwrap();
                while t.stage() != Stage::Playing {
                    now = now.max(t.next_wake().unwrap());
                    t.tick(now);
                }
                let began = now;
                run_to_end(&mut t, &mut now);
                let took = now - began;
                assert!(took < Duration::from_secs(420), "{game:?} {seed}: {took:?}");
            }
        }
    }

    fn run_to_end(t: &mut TableState, now: &mut Instant) {
        for _ in 0..20_000 {
            if t.stage() != Stage::Playing {
                return;
            }
            let w = t.next_wake().expect("o'yin ketayotganda doim keyingi voqea bor");
            *now = (*now).max(w);
            t.tick(*now);
        }
        panic!("tugamadi");
    }

    #[test]
    fn durak_timeouts_finish_game() {
        let mut now = Instant::now();
        let (ali, vali, gani) = (p(1, "Ali"), p(2, "Vali"), p(3, "G'ani"));
        let mut s = settings(GameKind::Durak, 3, TableMode::Public);
        s.passing = true;
        let mut t = TableState::new("G".into(), s, &ali, fast(), Some(6)).unwrap();
        for x in [&ali, &vali, &gani] {
            t.join(x, now).unwrap();
        }
        run_to_end(&mut t, &mut now);
        assert_eq!(t.stage(), Stage::Finished);
    }

    /// Bir nechta karta yurilsa himoyachining vaqti har urganidan keyin yangilanadi: o'rtada kartalarni o'zi olib qo'ymaydi.
    #[test]
    fn durak_time_restarts_after_each_beat() {
        let mut seen = 0;
        for seed in 0..400 {
            let mut now = Instant::now();
            let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
            let set = settings(GameKind::Durak, 2, TableMode::Public);
            let mut t = TableState::new("D".into(), set, &ali, fast(), Some(seed)).unwrap();
            t.join(&ali, now).unwrap();
            t.join(&vali, now).unwrap();
            now += Duration::from_secs(1);
            let Some(Game::Durak(g)) = &t.game else { unreachable!() };
            let (from, to, trump) = (g.attacker(), g.defender(), g.trump());
            let pair = g.hand(from).iter().find_map(|a| {
                let same: Vec<_> = g.hand(from).iter().copied().filter(|c| c.rank == a.rank).take(2).collect();
                (same.len() == 2).then_some(same)
            });
            let Some(pair) = pair else { continue };
            let found = pair.iter().find_map(|&a| {
                g.hand(to).iter().find(|&&c| kartaxona_core::durak::beats(c, a, trump)).map(|&c| (a, c))
            });
            let Some((attack, with)) = found else {
                continue;
            };
            seen += 1;
            let id = |seat: usize| seat as i64 + 1;
            let go = |action| GameMove::Durak { action };
            t.apply(id(from), t.rev(), 1, go(DurakAction::Attack(pair)), now).unwrap();
            now += Duration::from_secs(4); // 5 soniyadan 4 tasi o'tdi
            t.apply(id(to), t.rev(), 1, go(DurakAction::Beat { attack, with }), now).unwrap();
            assert_eq!(t.deadline, Some(now + Duration::from_secs(5)), "seed {seed}");
            now += Duration::from_secs(2);
            t.tick(now);
            assert!(matches!(&t.game, Some(Game::Durak(g)) if !g.is_taking()), "seed {seed}");
        }
        assert!(seen > 20, "{seen}");
    }

    /// Qayta o'yinni yutqazgandan keyingi o'yinchi boshlaydi, kozirlardan qat'i nazar.
    #[test]
    fn rematch_starts_after_the_loser() {
        for (players, seed) in [(2, 1), (2, 2), (3, 3), (3, 4), (4, 5), (4, 6)] {
            let mut t = play_friends(GameKind::Durak, players, seed, 0, None);
            let durak = |t: &TableState| match &t.game {
                Some(Game::Durak(g)) => (g.loser(), g.attacker()),
                _ => unreachable!(),
            };
            let Some(loser) = durak(&t).0 else { continue };
            for id in 1..=players as i64 {
                t.ready(id, Instant::now()).unwrap();
            }
            assert_eq!(t.stage(), Stage::Playing);
            assert_eq!(durak(&t).1, (loser + 1) % players, "{players} kishi, seed {seed}");
        }
    }

    #[test]
    fn leave_during_game_hands_seat_to_bot_and_rematch() {
        let mut now = Instant::now();
        let (ali, vali, gani) = (p(1, "Ali"), p(2, "Vali"), p(3, "G'ani"));
        let mut t =
            TableState::new("H".into(), settings(GameKind::Durak, 3, TableMode::Friends), &ali, fast(), Some(7))
                .unwrap();
        for x in [&ali, &vali, &gani] {
            t.join(x, now).unwrap();
        }
        t.leave(3, now).unwrap();
        assert!(t.view(None, now).seats[2].as_ref().unwrap().autopilot);
        assert_eq!(t.humans_present(), 2);
        assert_eq!(t.ready(1, now).unwrap_err().code, ErrorCode::NotFinished);
        run_to_end(&mut t, &mut now);
        assert_eq!(t.stage(), Stage::Finished);
        t.ready(1, now).unwrap();
        assert_eq!(t.stage(), Stage::Finished, "Vali hali tayyor emas");
        t.ready(2, now).unwrap();
        assert_eq!(t.stage(), Stage::Waiting, "G'ani o'rni bo'shadi, uchinchi o'yinchi kutiladi");
        assert!(t.view(None, now).seats[2].is_none());
        t.join(&gani, now).unwrap();
        assert_eq!(t.stage(), Stage::Playing);
    }

    #[test]
    fn bot_table_rematch_starts_immediately() {
        let mut now = Instant::now();
        let ali = p(1, "Ali");
        let mut t =
            TableState::new("I".into(), settings(GameKind::Durak, 2, TableMode::Bot), &ali, fast(), Some(8)).unwrap();
        t.join(&ali, now).unwrap();
        // Bot stolida odamni hech kim shoshirmaydi: muddat yo'q, server uning o'rniga yurmaydi.
        run_until_human(&mut t, &mut now);
        if t.stage() == Stage::Playing {
            assert!(t.view(None, now).deadline_ms.is_none(), "bot stolida vaqt cheklovi yo'q");
            let rev = t.rev();
            now += Duration::from_secs(600);
            t.tick(now);
            assert_eq!(t.rev(), rev, "o'yinchi o'ylayotganda server o'zi yurmaydi");
        }
        // Chiqib ketsa o'rni bot boshqaruviga o'tadi va o'yin tugaydi.
        t.leave(1, now).unwrap();
        run_to_end(&mut t, &mut now);
        assert_eq!(t.stage(), Stage::Finished);
        t.join(&ali, now).unwrap();
        t.ready(1, now).unwrap();
        assert_eq!(t.stage(), Stage::Playing);
    }

    #[test]
    fn bura_trick_stays_visible_before_bot_moves() {
        let mut now = Instant::now();
        let ali = p(1, "Ali");
        let mut timing = fast();
        timing.trick_pause = Duration::from_millis(1800);
        let mut t =
            TableState::new("H".into(), settings(GameKind::Bura, 2, TableMode::Bot), &ali, timing, Some(3)).unwrap();
        t.join(&ali, now).unwrap();
        // Ali qo'lni yopadigan javob berguncha o'ynaymiz, keyin bot pauzani kutishini tekshiramiz.
        for _ in 0..200 {
            run_until_human(&mut t, &mut now);
            if t.stage() != Stage::Playing {
                break;
            }
            let Some(GameView::Bura(b)) = t.view(Some(1), now).play else { unreachable!() };
            let closes = b.deal.trick.is_some();
            let mv = t.bot_move(0).expect("Ali yura oladi");
            let rev = t.rev();
            t.apply(1, rev, rev + 1000, mv, now).unwrap();
            let Some(GameView::Bura(after)) = t.view(Some(1), now).play else { unreachable!() };
            let claim = after.deal.combination_claimant.is_some();
            if closes && !claim && t.server_drives(1) && t.pending() == vec![1] {
                let wake = t.bot_at.expect("bot yurishi rejalashtirilgan");
                assert!(wake >= now + Duration::from_millis(1800), "qo'l yopilgach bot darhol yurmaydi");
                return;
            }
        }
        panic!("bot keyingi yurishni boshlaydigan holat topilmadi");
    }

    /// Kimdadir kombinatsiya (masalan Molodka) bo'lsa: hamma `combination_lead` ni ko'radi,
    /// bot ham, boshqa odam ham yurmaydi, ogohlantirish vaqti o'tgach server egasining
    /// kartalarini o'zi yuradi (odam bo'lsa ham).
    #[test]
    fn combination_is_announced_then_auto_led() {
        let ali = p(1, "Ali");
        let (mut human, mut bots) = (0, 0);
        for seed in 0..400u64 {
            let mut now = Instant::now();
            let mut timing = fast();
            timing.bot_delay = Duration::from_millis(900);
            timing.trick_pause = Duration::from_millis(1800);
            timing.claim_window = Duration::from_millis(2200);
            timing.next_deal_pause = Duration::from_millis(100);
            let mut t =
                TableState::new("C".into(), settings(GameKind::Bura, 2, TableMode::Bot), &ali, timing, Some(seed))
                    .unwrap();
            t.join(&ali, now).unwrap();
            for _ in 0..400 {
                if t.stage() != Stage::Playing {
                    break;
                }
                let Some(GameView::Bura(b)) = t.view(Some(1), now).play else {
                    break;
                };
                let me = t.view(Some(1), now).you.expect("o'rin");
                if let Some(c) = b.deal.combination_lead {
                    assert_eq!(t.pending(), vec![c.seat], "seed {seed}: faqat kombinatsiya egasi kutiladi");
                    assert!(t.bot_at.is_none(), "seed {seed}: bot kutadi");
                    let at = t.combo_at.expect("avtomatik yurish rejalashtirilgan");
                    assert!(at >= now + Duration::from_millis(2200), "seed {seed}: ogohlantirish vaqti");
                    if c.seat == me {
                        // Yozuv chiqmasdan oldin bilmasdan bitta karta: kombinatsiya buzilmaydi.
                        let (rev, card) = (t.rev(), b.deal.hand[0]);
                        let early = GameMove::Bura { cards: vec![card] };
                        assert_eq!(t.apply(1, rev, rev + 1000, early, now).unwrap_err().code, ErrorCode::Stale);
                        let Some(GameView::Bura(same)) = t.view(Some(1), now).play else { panic!() };
                        assert_eq!((same.deal.hand, same.deal.combination_lead), (b.deal.hand.clone(), Some(c)));
                    } else {
                        // Navbat odamda bo'lsa ham u kombinatsiya egasidan oldin yura olmaydi.
                        if b.deal.turn == me {
                            let rev = t.rev();
                            let card = b.deal.hand[0];
                            assert!(t.apply(1, rev, rev + 1000, GameMove::Bura { cards: vec![card] }, now).is_err());
                        }
                    }
                    now = at;
                    assert!(t.tick(now));
                    let Some(GameView::Bura(b)) = t.view(Some(1), now).play else { panic!() };
                    let trick = b.deal.trick.expect("kombinatsiya yurildi");
                    assert_eq!(trick.leader, c.seat);
                    assert_eq!(trick.combination, Some(c.kind));
                    if c.seat == me {
                        human += 1;
                    } else {
                        bots += 1;
                    }
                    break;
                }
                if t.pending().contains(&me) {
                    let mv = GameMove::Bura { cards: bot::bura_move(&b.deal).unwrap() };
                    let rev = t.rev();
                    t.apply(1, rev, rev + 1000, mv, now).unwrap();
                    continue;
                }
                match t.next_wake() {
                    Some(w) => {
                        now = now.max(w);
                        t.tick(now);
                    }
                    None => break,
                }
            }
        }
        assert!(human > 0 && bots > 0, "ikkala holat ham topilsin: odam {human}, bot {bots}");
    }

    /// Hamma o'rinda odam, har biri bot mantig'i bilan yuradi. `leaver`
    /// o'yin boshida chiqib ketadi (uning o'rnini server yuradi).
    fn play_friends(game: GameKind, players: usize, seed: u64, stake: u32, leaver: Option<i64>) -> TableState {
        let mut s = settings(game, players, TableMode::Friends);
        s.stake = stake;
        s.passing = seed.is_multiple_of(2);
        play_friends_with(s, seed, leaver)
    }

    fn play_friends_with(s: TableSettings, seed: u64, leaver: Option<i64>) -> TableState {
        let mut now = Instant::now();
        let people: Vec<PlayerInfo> = (1..=s.players as i64).map(|i| p(i, &format!("P{i}"))).collect();
        let mut t = TableState::new("S".into(), s, &people[0], fast(), Some(seed)).unwrap();
        for x in &people {
            t.join(x, now).unwrap();
        }
        assert_eq!(t.stage(), Stage::Playing);
        if let Some(id) = leaver {
            t.leave(id, now).unwrap();
        }
        let mut req = 0;
        for _ in 0..20_000 {
            run_until_human(&mut t, &mut now);
            if t.stage() == Stage::Finished {
                return t;
            }
            let seat = t.pending().into_iter().find(|&s| !t.server_drives(s)).expect("odam navbati");
            let id = seat as i64 + 1;
            let v = t.view(Some(id), now);
            let mv = match v.play.as_ref().unwrap() {
                GameView::Bura(b) => bot::bura_move(&b.deal).map(|cards| GameMove::Bura { cards }),
                GameView::Durak(d) => bot::durak_move(&d.view).map(|action| GameMove::Durak { action }),
            };
            req += 1;
            t.apply(id, v.rev, req, mv.expect("yurish bor"), now).unwrap();
        }
        panic!("o'yin tugamadi");
    }

    /// O'yin natijasidan kutilgan o'rinlar guruhi (chiqib ketganlarsiz).
    fn expected_winners(t: &TableState, leaver: Option<i64>) -> Vec<i64> {
        let v = t.view(None, Instant::now());
        if let GameView::Bura(b) = v.play.as_ref().unwrap() {
            if t.seats.len() >= 3 && !t.settings.teams {
                // Chegaraga yetmaganlar o'rni bo'yicha; hamma yetgan bo'lsa birinchi o'rin.
                let limit = t.settings.penalty_limit;
                let order: Vec<Vec<i64>> = b
                    .standings
                    .clone()
                    .unwrap()
                    .into_iter()
                    .map(|st| st.seats.into_iter().map(|s| s as i64 + 1).filter(|&id| Some(id) != leaver).collect())
                    .filter(|g: &Vec<i64>| !g.is_empty())
                    .collect();
                let safe: Vec<i64> =
                    order.iter().flatten().copied().filter(|&id| b.penalties[(id - 1) as usize] < limit).collect();
                return if safe.is_empty() { order.into_iter().next().unwrap_or_default() } else { safe };
            }
        }
        let groups: Vec<Vec<usize>> = match v.play.as_ref().unwrap() {
            GameView::Bura(b) => b.standings.clone().unwrap().into_iter().map(|s| s.seats).collect(),
            GameView::Durak(_) => match &t.game {
                Some(Game::Durak(g)) => match g.loser() {
                    Some(l) => vec![(0..t.seats.len()).filter(|&s| s != l).collect(), vec![l]],
                    None => Vec::new(),
                },
                _ => unreachable!(),
            },
        };
        groups
            .into_iter()
            .map(|g| g.into_iter().map(|s| s as i64 + 1).filter(|&id| Some(id) != leaver).collect::<Vec<_>>())
            .find(|g| !g.is_empty())
            .unwrap_or_default()
    }

    #[test]
    fn stake_settings_are_checked() {
        let ali = p(1, "Ali");
        let mut s = settings(GameKind::Durak, 2, TableMode::Bot);
        s.stake = 100;
        assert_eq!(TableState::new("A".into(), s, &ali, fast(), None).err().unwrap().code, ErrorCode::BadRequest);
        let mut s = settings(GameKind::Durak, 2, TableMode::Friends);
        s.stake = 123;
        assert!(TableState::new("A".into(), s, &ali, fast(), None).is_err());
        for stake in STAKES {
            s.stake = stake;
            assert!(TableState::new("A".into(), s, &ali, fast(), None).is_ok());
        }
    }

    #[test]
    fn stake_games_name_winners_once() {
        for seed in 0..10 {
            for players in 2..=4 {
                for game in [GameKind::Bura, GameKind::Durak] {
                    let mut t = play_friends(game, players, seed, 100, None);
                    let s = t.take_settlement().expect("tikishli o'yin taqsimotga tushadi");
                    assert_eq!(s.round, 1);
                    assert_eq!(s.winners, expected_winners(&t, None), "{game:?} {players} seed {seed}");
                    if game == GameKind::Bura {
                        assert!(!s.winners.is_empty());
                    }
                    assert!(t.take_settlement().is_none(), "ikkinchi marta qaytmaydi");
                }
            }
        }
    }

    #[test]
    fn free_games_have_no_settlement() {
        let mut t = play_friends(GameKind::Durak, 2, 3, 0, None);
        assert!(t.take_settlement().is_none());
    }

    #[test]
    fn leaver_never_wins() {
        for seed in 0..10 {
            for players in 2..=3 {
                for game in [GameKind::Bura, GameKind::Durak] {
                    let leaver = players as i64;
                    let mut t = play_friends(game, players, seed, 500, Some(leaver));
                    let s = t.take_settlement().unwrap();
                    assert!(!s.winners.contains(&leaver), "{game:?} {players} seed {seed}");
                    assert_eq!(s.winners, expected_winners(&t, Some(leaver)));
                    if players == 2 && !s.winners.is_empty() {
                        assert_eq!(s.winners, vec![1], "qolgan yagona o'yinchi yutadi");
                    }
                    // G'alaba bankni olganga yoziladi (o'rnidagi bot birinchi bo'lsa ham).
                    let won: Vec<i64> = t.outcome().into_iter().filter(|o| o.1).map(|o| o.0).collect();
                    assert_eq!(won.is_empty(), s.winners.is_empty(), "{game:?} {players} seed {seed}");
                    assert!(won.iter().all(|id| s.winners.contains(id)), "{game:?} {players} seed {seed}");
                    // Mini App natijani shu ro'yxat bilan chizadi; o'yindan keyin ketgan unga qo'shilmaydi.
                    let quit = |t: &TableState| t.view(Some(1), Instant::now()).quit;
                    assert_eq!(quit(&t), vec![players - 1]);
                    let _ = t.leave(1, Instant::now());
                    assert_eq!(quit(&t), vec![players - 1]);
                }
            }
        }
    }

    #[test]
    fn losing_to_a_bot_is_a_loss() {
        let ali = p(1, "Ali");
        let (mut wins, mut losses) = (0, 0);
        for seed in 0..12 {
            let mut now = Instant::now();
            let s = settings(GameKind::Bura, 2, TableMode::Bot);
            let mut t = TableState::new("B".into(), s, &ali, fast(), Some(seed)).unwrap();
            t.join(&ali, now).unwrap();
            let mut req = 0;
            loop {
                run_until_human(&mut t, &mut now);
                if t.stage() == Stage::Finished {
                    break;
                }
                let v = t.view(Some(1), now);
                let Some(GameView::Bura(b)) = &v.play else { unreachable!() };
                req += 1;
                t.apply(1, v.rev, req, GameMove::Bura { cards: bot::bura_move(&b.deal).unwrap() }, now).unwrap();
            }
            let Some(GameView::Bura(b)) = t.view(Some(1), now).play else { unreachable!() };
            let first = b.standings.unwrap()[0].seats.contains(&0);
            assert_eq!(t.outcome(), vec![(1, first)], "seed {seed}");
            *if first { &mut wins } else { &mut losses } += 1;
        }
        assert!(wins > 0 && losses > 0, "ikkala holat ham topilsin: {wins} / {losses}");
    }

    #[test]
    fn waiting_room_drops_players_who_do_not_come_back() {
        let mut now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let grace = fast().wait_grace;
        let mut t = TableState::new("W".into(), settings(GameKind::Bura, 3, TableMode::Friends), &ali, fast(), Some(1))
            .unwrap();
        t.join(&ali, now).unwrap();
        t.join(&vali, now).unwrap();
        assert_eq!((t.summary().present, t.summary().host.as_str()), (2, "Ali"));
        // Ali ilovani yopdi, lekin vaqtida qaytdi: o'rni saqlanadi.
        t.set_connected(1, false, now);
        assert_eq!(t.summary().present, 1);
        assert_eq!(t.next_wake(), Some(now + grace));
        now += grace / 2;
        t.join(&ali, now).unwrap();
        assert_eq!(t.next_wake(), None);
        now += grace;
        assert!(!t.tick(now));
        assert_eq!(t.seat_of(1), Some(0));
        // Endi butunlay ketdi: muddatdan keyin o'rni bo'shaydi, tikishi qaytariladi.
        t.set_connected(1, false, now);
        now += grace;
        assert!(t.tick(now));
        assert_eq!(t.seat_of(1), None);
        assert_eq!(t.take_dropped(), [1]);
        assert!(t.take_dropped().is_empty(), "bir marta beriladi");
        assert_eq!((t.summary().seated, t.summary().host.as_str()), (1, "Vali"));
        // Vali ham ketdi: stolda odam qolmaydi (aktor stolni yopadi).
        t.set_connected(2, false, now);
        assert_eq!(t.summary().present, 0, "ochiq ro'yxatda ko'rinmaydi");
        now += grace;
        assert!(t.tick(now));
        assert_eq!(t.humans_present(), 0);
        assert_eq!(t.take_dropped(), [2]);
    }

    #[test]
    fn players_are_not_dropped_once_the_game_runs() {
        let mut now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let mut t = TableState::new("G".into(), settings(GameKind::Bura, 2, TableMode::Friends), &ali, fast(), Some(1))
            .unwrap();
        t.join(&ali, now).unwrap();
        t.join(&vali, now).unwrap();
        assert_eq!(t.stage(), Stage::Playing);
        t.set_connected(2, false, now);
        now += fast().wait_grace * 2;
        t.tick(now);
        assert_eq!(t.seat_of(2), Some(1), "o'yin paytida o'rin bot boshqaruviga o'tadi, o'chmaydi");
        assert!(t.take_dropped().is_empty());
    }

    #[test]
    fn online_table_counts_down_and_stops_if_someone_leaves() {
        let mut now = Instant::now();
        let (ali, vali, gani) = (p(1, "Ali"), p(2, "Vali"), p(3, "Gani"));
        let timing = Timing { start_countdown: Duration::from_secs(5), ..fast() };
        let mut t = TableState::new("S".into(), settings(GameKind::Bura, 2, TableMode::Friends), &ali, timing, Some(1))
            .unwrap();
        t.join(&ali, now).unwrap();
        t.join(&vali, now).unwrap();
        assert_eq!(t.stage(), Stage::Waiting, "stol to'ldi, lekin avval sanoq");
        assert_eq!(t.view(Some(1), now).start_in_ms, Some(5000));
        assert_eq!(t.next_wake(), Some(now + Duration::from_secs(5)));
        // Sanoq paytida Vali chiqib ketdi: o'yin boshlanmaydi.
        now += Duration::from_secs(2);
        t.leave(2, now).unwrap();
        assert_eq!(t.view(Some(1), now).start_in_ms, None);
        assert_eq!(t.next_wake(), None);
        now += Duration::from_secs(4);
        assert!(!t.tick(now));
        assert_eq!(t.stage(), Stage::Waiting);
        // Gani keldi: sanoq yangidan, 5 soniyadan keyin o'yin.
        t.join(&gani, now).unwrap();
        now += Duration::from_millis(4900);
        t.tick(now);
        assert_eq!(t.stage(), Stage::Waiting);
        assert_eq!(t.view(Some(3), now).start_in_ms, Some(100));
        now += Duration::from_millis(100);
        assert!(t.tick(now));
        assert_eq!(t.stage(), Stage::Playing);
        assert_eq!(t.view(Some(3), now).start_in_ms, None);
    }

    #[test]
    fn result_and_rematch_rounds() {
        let now = Instant::now();
        let mut t = play_friends(GameKind::Bura, 2, 1, 1_000, None);
        assert_eq!((t.round(), t.hold_round()), (1, 2));
        let s = t.take_settlement().unwrap();
        let rev = t.rev();
        t.set_result(s.round, &[(1, 900), (2, -1_000)], now);
        assert!(t.rev() > rev);
        assert_eq!(t.view(Some(1), now).result, Some(vec![Some(900), Some(-1_000)]));
        assert!(!t.is_ready(1));
        t.ready(1, now).unwrap();
        assert!(t.is_ready(1));
        t.ready(2, now).unwrap();
        assert_eq!(t.stage(), Stage::Playing);
        assert_eq!((t.round(), t.hold_round()), (2, 2));
        assert!(t.view(Some(1), now).result.is_none(), "yangi o'yinda eski natija yo'q");
        // Kechikkan natija yangi o'yinga yozilmaydi.
        t.set_result(1, &[(1, 900)], now);
        assert!(t.view(Some(1), now).result.is_none());
        assert_ne!(t.uid(), play_friends(GameKind::Bura, 2, 2, 100, None).uid());
    }

    #[test]
    fn bura_three_and_four_end_at_first_limit_and_pay_by_place() {
        for seed in 0..10 {
            for players in 3..=4 {
                let mut t = play_friends(GameKind::Bura, players, seed, 100, None);
                let v = t.view(Some(1), Instant::now());
                let Some(GameView::Bura(b)) = &v.play else { panic!("bura") };
                let st = b.standings.as_ref().unwrap();
                assert_eq!(st.iter().map(|x| x.seats.len()).sum::<usize>(), players, "hamma o'rin oladi");
                let limit = t.settings.penalty_limit;
                let reached = b.penalties.iter().filter(|&&p| p >= limit).count();
                assert!(reached >= 1, "seed {seed}: kimdir chegaraga yetgan");
                assert!(b.out.iter().filter(|&&o| o).count() < players, "seriya o'rtasida hech kim chiqmaydi");
                let s = t.take_settlement().unwrap();
                assert_eq!(s.winners.len(), s.weights.len());
                if reached < players {
                    // Chegaraga yetmaganlar pul oladi: 60/40 yoki 50/30/20, tenglikda bo'linadi.
                    assert_eq!(s.winners.len(), players - reached, "seed {seed}");
                    let total: u32 = s.weights.iter().sum();
                    assert_eq!(total, 600, "seed {seed} {players}: {:?}", s.weights);
                    assert!(s.weights.windows(2).all(|w| w[0] >= w[1]), "o'rin pastlagan sari ulush kamayadi");
                }
            }
        }
    }

    #[test]
    fn place_weights_by_paid_places() {
        assert_eq!(place_weights(2), &[60, 40]);
        assert_eq!(place_weights(3), &[50, 30, 20]);
        assert_eq!(place_weights(1), &[100]);
        assert!(place_weights(0).is_empty());
    }

    fn teams(players: usize) -> TableSettings {
        let mut s = settings(GameKind::Bura, players, TableMode::Friends);
        s.teams = true;
        s
    }

    #[test]
    fn teams_need_four_bura_players() {
        let ali = p(1, "Ali");
        assert!(TableState::new("T".into(), teams(4), &ali, fast(), None).is_ok());
        assert_eq!(
            TableState::new("T".into(), teams(3), &ali, fast(), None).err().unwrap().code,
            ErrorCode::BadRequest
        );
        let mut d = teams(4);
        d.game = GameKind::Durak;
        assert_eq!(TableState::new("T".into(), d, &ali, fast(), None).err().unwrap().code, ErrorCode::BadRequest);
    }

    #[test]
    fn friends_pick_partners_by_moving_seats() {
        let now = Instant::now();
        let (ali, vali, gani, hasan) = (p(1, "Ali"), p(2, "Vali"), p(3, "G'ani"), p(4, "Hasan"));
        let mut t = TableState::new("M".into(), teams(4), &ali, fast(), Some(3)).unwrap();
        assert_eq!(t.join(&ali, now), Ok(0));
        assert_eq!(t.join(&vali, now), Ok(1));
        // Vali Alining sherigi bo'lmoqchi: qarama-qarshi o'ringa o'tadi.
        t.move_seat(2, 2, now).unwrap();
        assert_eq!(t.seat_of(2), Some(2));
        assert_eq!(t.move_seat(2, 0, now).unwrap_err().code, ErrorCode::BadRequest, "band o'ringa o'tilmaydi");
        assert_eq!(t.move_seat(2, 9, now).unwrap_err().code, ErrorCode::BadRequest);
        assert_eq!(t.move_seat(3, 1, now).unwrap_err().code, ErrorCode::NotSeated);
        assert_eq!(t.join(&gani, now), Ok(1));
        assert_eq!(t.join(&hasan, now), Ok(3));
        assert_eq!(t.stage(), Stage::Playing);
        assert_eq!(t.move_seat(1, 0, now).unwrap_err().code, ErrorCode::Started);
    }

    #[test]
    fn partners_win_and_share_the_pot_together() {
        for seed in 0..8 {
            let mut s = teams(4);
            s.stake = 100;
            let mut t = play_friends_with(s, seed, None);
            let v = t.view(Some(1), Instant::now());
            let Some(GameView::Bura(b)) = &v.play else { panic!("bura") };
            let st = b.standings.as_ref().unwrap();
            assert_eq!(st[0].seats.len(), 2, "seed {seed}: g'olib juft");
            assert_eq!(st[0].seats[0] % 2, st[0].seats[1] % 2, "sheriklar qarama-qarshi");
            assert_eq!(b.penalties[0], b.penalties[2]);
            assert_eq!(b.penalties[1], b.penalties[3]);
            assert!(b.deal.teams);
            let settle = t.take_settlement().unwrap();
            let mut winners = settle.winners.clone();
            winners.sort();
            let want: Vec<i64> = st[0].seats.iter().map(|&s| s as i64 + 1).collect();
            assert_eq!(winners, want, "seed {seed}: ikkala sherik yutadi");
        }
    }

    #[test]
    fn partner_who_left_does_not_win() {
        for seed in 0..8 {
            let mut s = teams(4);
            s.stake = 100;
            let mut t = play_friends_with(s, seed, Some(1));
            let settle = t.take_settlement().unwrap();
            assert!(!settle.winners.contains(&1), "seed {seed}: chiqib ketgan yutmaydi");
            assert!(!settle.winners.is_empty());
        }
    }

    // ---------- server yangilanishi ----------

    /// Stolning to'liq holati: hamma qo'llar, dasta tartibi, jarimalar, o'rinlar (holat raqamisiz).
    fn whole(t: &TableState) -> serde_json::Value {
        let mut v: serde_json::Value = serde_json::from_str(&t.save().unwrap().state).unwrap();
        v["rev"] = 0.into();
        v
    }

    /// Stolni "yangi server"ga ko'chirish.
    fn moved(t: &TableState, now: Instant) -> TableState {
        let saved = t.save().unwrap();
        assert_eq!((saved.code.as_str(), saved.uid.as_str()), (t.code(), t.uid()));
        let new = TableState::restore(&saved.state, fast(), now).unwrap();
        assert_eq!(whole(&new), whole(t));
        assert_eq!((new.stage(), new.rev(), new.pending()), (t.stage(), t.rev() + 1, t.pending()));
        for id in t.seats.iter().flatten().filter_map(Seat::player_id) {
            let (mut a, b) = (t.view(Some(id), now), new.view(Some(id), now));
            (a.rev, a.deadline_ms, a.combo_ms, a.combo_warn_ms) = (b.rev, b.deadline_ms, b.combo_ms, b.combo_warn_ms);
            assert_eq!(a, b, "o'yinchi {id} xuddi oldingi stolni ko'radi");
        }
        new
    }

    /// Bitta qadam: navbatdagi odam yuradi yoki rejalashtirilgan voqea bajariladi.
    fn step(t: &mut TableState, now: &mut Instant) {
        let human = t.pending().into_iter().filter(|&s| !t.server_drives(s) && t.combo_lead().is_none());
        if let Some((seat, mv)) = human.filter_map(|s| Some((s, t.bot_move(s)?))).next() {
            let s = t.seats[seat].as_ref().unwrap();
            let (id, req) = (s.player_id().unwrap(), s.last_req + 1);
            return t.apply(id, t.rev(), req, mv, *now).unwrap();
        }
        *now = (*now).max(t.next_wake().expect("o'yin davom etishi kerak"));
        t.tick(*now);
    }

    /// Server har qadamda yangilansa ham o'yin o'sha kartalar bilan davom etadi va bank taqsimlanadi.
    #[test]
    fn game_survives_a_server_update_at_every_step() {
        use GameKind::{Bura, Durak};
        for (game, n, pairs) in [
            (Bura, 2, false),
            (Bura, 3, false),
            (Bura, 4, false),
            (Bura, 4, true),
            (Durak, 2, false),
            (Durak, 3, false),
            (Durak, 4, false),
        ] {
            for seed in 0..4 {
                let mut now = Instant::now();
                let mut s = settings(game, n, TableMode::Public);
                (s.stake, s.teams, s.passing, s.closed_discards) = (100, pairs, seed % 2 == 0, seed % 2 == 1);
                let people: Vec<PlayerInfo> = (1..=n as i64).map(|i| p(i, &format!("o'yinchi {i}"))).collect();
                let mut t = TableState::new("AAAAAA".into(), s, &people[0], fast(), Some(seed)).unwrap();
                for x in &people {
                    t.join(x, now).unwrap();
                }
                let mut steps = 0;
                while t.stage() == Stage::Playing {
                    t = moved(&t, now);
                    step(&mut t, &mut now);
                    steps += 1;
                    assert!(steps < 5000, "{game:?} {n} seed {seed}: o'yin tugamadi");
                }
                assert!(steps > 10);
                let settle = t.take_settlement().unwrap();
                assert!(!settle.winners.is_empty() || game == Durak, "{game:?} {n} seed {seed}");
                // Natija va «yana o'ynaymiz» ham yangi serverda joyida.
                t.set_result(1, &[(1, 90), (2, -100)], now);
                t.ready(1, now).unwrap();
                let t = moved(&t, now);
                assert!(t.is_ready(1) && !t.is_ready(2));
                assert_eq!((t.hold_round(), t.view(Some(1), now).result.unwrap()[0]), (2, Some(90)));
            }
        }
    }

    /// Bot stoli, chiqib ketgan va javob bermayotgan o'yinchilar ham o'zgarmay o'tadi.
    #[test]
    fn bot_table_survives_a_server_update() {
        let mut now = Instant::now();
        for game in [GameKind::Bura, GameKind::Durak] {
            let ali = p(1, "Ali");
            let mut t =
                TableState::new("BBBBBB".into(), settings(game, 4, TableMode::Bot), &ali, fast(), Some(3)).unwrap();
            t.join(&ali, now).unwrap();
            for _ in 0..30 {
                if t.stage() == Stage::Playing {
                    t = moved(&t, now);
                    step(&mut t, &mut now);
                }
            }
            t.leave(1, now).unwrap();
            let t = moved(&t, now);
            assert_eq!(t.humans_present(), 0);
            assert!(t.connected_players().is_empty());
        }
    }

    #[test]
    fn waiting_room_survives_a_server_update() {
        let mut now = Instant::now();
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let timing = Timing { start_countdown: Duration::from_secs(5), ..fast() };
        let s = settings(GameKind::Durak, 2, TableMode::Friends);
        let mut t = TableState::new("CCCCCC".into(), s, &ali, timing, None).unwrap();
        t.join(&ali, now).unwrap();
        let restore = |t: &TableState, now| TableState::restore(&t.save().unwrap().state, timing, now).unwrap();

        // Qaytmagan odam odatdagi muddatdan keyin o'rnidan chiqariladi.
        let mut gone = restore(&t, now);
        assert_eq!((gone.connected_players(), gone.next_wake()), (vec![1], None));
        gone.set_connected(1, false, now);
        let mut gone = restore(&gone, now + Duration::from_secs(50));
        assert_eq!(
            gone.next_wake(),
            Some(now + Duration::from_secs(50) + timing.wait_grace),
            "muddat boshidan sanaladi"
        );
        assert!(gone.tick(now + Duration::from_secs(50) + timing.wait_grace));
        assert_eq!(gone.take_dropped(), [1]);

        // Sanoq paytida: qaytadan 5-4-3-2-1, keyin o'yin.
        t.join(&vali, now).unwrap();
        now += Duration::from_secs(3);
        let mut t = restore(&t, now);
        assert_eq!(t.view(Some(2), now).start_in_ms, Some(5000));
        assert!(t.tick(now + timing.start_countdown));
        assert_eq!(t.stage(), Stage::Playing);
        assert!(t.next_wake().is_some());
    }

    #[test]
    fn tournament_and_unknown_tables_are_not_restored() {
        let (ali, vali) = (p(1, "Ali"), p(2, "Vali"));
        let s = settings(GameKind::Durak, 2, TableMode::Friends);
        let tour = MatchRef { tour: "T".into(), round: 0, idx: 0, join_by: Instant::now() };
        let t = TableState::new_match("DDDDDD".into(), s, &[ali.clone(), vali], tour, fast()).unwrap();
        assert!(t.save().is_none());

        let t = TableState::new("EEEEEE".into(), s, &ali, fast(), None).unwrap();
        let state = t.save().unwrap().state;
        assert!(TableState::restore(&state, fast(), Instant::now()).is_ok());
        let newer = state.replace("\"format\":1", "\"format\":2");
        assert_ne!(newer, state);
        assert!(TableState::restore(&newer, fast(), Instant::now()).is_err());
        assert!(TableState::restore("{}", fast(), Instant::now()).is_err());
    }
    /// Namunalar 1-ko'rinishda yozilgan stollar. Yangi versiya eskisi qoldirgan stolni o'qiy olishi shart,
    /// aks holda yangilanishda o'yinlar uziladi. Sinov yiqilsa: yangi maydonga `#[serde(default)]` qo'ying,
    /// maydon ma'nosi o'zgargan bo'lsa `SAVE_FORMAT` ni oshirib, namunalarni yangilang.
    #[test]
    fn tables_saved_by_older_versions_can_be_read() {
        for state in [
            include_str!("../tests/data/stol-bura-1.json"),
            include_str!("../tests/data/stol-durak-1.json"),
            include_str!("../tests/data/stol-bot-1.json"),
        ] {
            let mut now = Instant::now();
            let mut t = TableState::restore(state, fast(), now).unwrap();
            assert_eq!(t.code(), "NAMUNA");
            for _ in 0..5000 {
                if t.stage() == Stage::Playing {
                    step(&mut t, &mut now);
                }
            }
            assert_eq!(t.stage(), Stage::Finished);
        }
    }

    fn ai_table(game: GameKind, players: usize, mode: TableMode, stake: u32, now: Instant) -> TableState {
        let set = TableSettings { stake, ..settings(game, players, mode) };
        let mut t = TableState::new("A".into(), set, &p(1, "Ali"), fast(), Some(7)).unwrap();
        t.timing.start_countdown = Duration::from_secs(5);
        t.join(&p(1, "Ali"), now).unwrap();
        t
    }

    /// Ovozli stol odamlar uchun: AI kelmaydi, mashqda bo'lmaydi. Yolg'iz odam almashtira oladi.
    #[test]
    fn voice_table_is_for_people_only() {
        let now = Instant::now();
        let make = |players, mode| {
            let set = TableSettings { voice: true, stake: 100, ..settings(GameKind::Durak, players, mode) };
            TableState::new("A".into(), set, &p(1, "Ali"), fast(), Some(7))
        };
        assert!(make(4, TableMode::Friends).is_ok() && make(2, TableMode::Public).is_ok());
        assert!(make(4, TableMode::Public).is_ok() && make(2, TableMode::Bot).is_err());

        let mut t = make(2, TableMode::Public).unwrap();
        t.join(&p(1, "Ali"), now).unwrap();
        let face = Face { id: 9, name: "Admin".into(), photo: None, balance: 5_000, power: None };
        assert!(t.ai_at.is_none() && !t.stand_in(&face, now));
        assert!(t.set_voice(5, false, now).is_err(), "begona odam o'zgartira olmaydi");
        t.set_voice(1, false, now).unwrap();
        assert!(!t.settings().voice && t.ai_at.is_some(), "oddiy stolga AI keladi");
        t.set_voice(1, true, now).unwrap();
        assert!(t.ai_at.is_none());
        t.join(&p(2, "Vali"), now).unwrap();
        assert!(t.set_voice(1, false, now).is_err(), "ikkinchi odam ovozli stolga kirgan");

        // Ko'p kishilik ochiq stol ham ovozli bo'la oladi.
        let mut t = ai_table(GameKind::Durak, 3, TableMode::Public, 100, now);
        t.set_voice(1, true, now).unwrap();
        assert!(t.settings().voice && t.ai_at.is_none());
    }

    /// Viloyatlar jangi: AI yutqazgan o'yingina odamga ochko beradi (yutqazgan odam, durang va tashlab
    /// ketgan odam olmaydi).
    #[test]
    fn ai_loss_is_the_players_win() {
        let mut seen = [0; 3];
        for seed in 0..60 {
            let mut now = Instant::now();
            let mut t = ai_table(GameKind::Durak, 2, TableMode::Public, 100, now);
            t.rng = StdRng::seed_from_u64(seed);
            now += Duration::from_secs(30);
            call_ai(&mut t, &[sardor()], now);
            assert!(!t.ai_lost(), "o'yin hali boshlanmagan");
            for _ in 0..200 {
                if t.stage() == Stage::Playing {
                    break;
                }
                now = now.max(t.next_wake().unwrap());
                t.tick(now);
            }
            run_to_end(&mut t, &mut now);
            let Some(Game::Durak(g)) = &t.game else { panic!() };
            let (loser, won) = (g.loser(), t.outcome()[0].1);
            assert_eq!((won, t.ai_lost()), (loser == Some(1), loser == Some(1)), "seed {seed}");
            seen[loser.unwrap_or(2)] += 1;
            t.leave(1, now).unwrap();
        }
        assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
    }

    /// Vaqti kelganda AI'ni aktor o'tqazadi: testda o'zimiz.
    fn call_ai(t: &mut TableState, faces: &[Face], now: Instant) {
        assert!(t.tick(now));
        assert!(t.take_ai_due(), "AI vaqti keldi");
        t.seat_ai(faces, now);
    }

    fn sardor() -> Face {
        Face {
            id: 9,
            name: "Sardor".into(),
            photo: Some("https://t.me/i/9.jpg".into()),
            balance: 1_000_000,
            power: None,
        }
    }

    #[test]
    fn ai_joins_an_empty_public_table_after_thirty_seconds() {
        let now = Instant::now();
        let mut t = ai_table(GameKind::Durak, 3, TableMode::Public, 100, now);
        assert_eq!(t.view(Some(1), now).ai_in_ms, Some(30_000));
        assert!(!t.tick(now + Duration::from_secs(29)));
        let at = now + Duration::from_secs(30);
        call_ai(&mut t, &[sardor()], at);
        let v = t.view(Some(1), at);
        let ai: Vec<_> = v.seats.iter().flatten().filter(|s| s.ai).collect();
        assert_eq!(ai.len(), 2);
        assert!(ai.iter().all(|s| s.bot && s.name.ends_with(" AI")), "{ai:?}");
        // Bitta admin ikkala o'ringa ham yetadi, to'qima nom yo'q.
        assert_eq!(ai.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Sardor AI", "Sardor 2 AI"]);
        assert!(ai.iter().all(|s| s.photo.as_deref() == Some("https://t.me/i/9.jpg")));
        assert!(!v.friendly && v.start_in_ms == Some(5_000));
        // Ro'yxatda stol hali ochiq: odam kelsa AI joy beradi.
        assert_eq!(t.summary().seated, 1);
        // Qolgan AI joyida, sanoq boshidan: hech kim yana 30 soniya kutmaydi.
        let later = at + Duration::from_secs(2);
        t.join(&p(2, "Vali"), later).unwrap();
        assert_eq!(t.ai_names(), ["Sardor AI"]);
        assert_eq!(t.view(Some(1), later).start_in_ms, Some(5_000));
        t.tick(later + Duration::from_secs(5));
        assert_eq!(t.stage(), Stage::Playing);
        assert_eq!(t.seats.iter().flatten().filter(|s| s.ai).count(), 1);
    }

    #[test]
    fn ai_stays_away_where_it_is_not_wanted() {
        let now = Instant::now();
        let late = now + Duration::from_secs(300);
        for mode in [TableMode::Friends, TableMode::Bot] {
            let t = ai_table(GameKind::Bura, 2, mode, 0, now);
            assert!(t.ai_at.is_none(), "{mode:?}");
        }
        // Rad etilsa AI ketadi va qaytmaydi, rozi bo'lsa kutish boshidan.
        let mut t = ai_table(GameKind::Bura, 2, TableMode::Public, 100, now);
        let at = now + Duration::from_secs(30);
        call_ai(&mut t, &[sardor()], at);
        t.allow_ai(1, false, at).unwrap();
        assert!(!t.has_ai() && t.start_at.is_none() && t.ai_at.is_none());
        t.tick(late);
        assert!(!t.take_ai_due() && t.stage() == Stage::Waiting);
        t.allow_ai(1, true, late).unwrap();
        assert_eq!(t.ai_at, Some(late + Duration::from_secs(30)));
        assert!(t.allow_ai(5, false, late).is_err(), "begona odam boshqara olmaydi");
        // Nom bergan admin yo'q: AI kelmaydi.
        call_ai(&mut t, &[], late + Duration::from_secs(30));
        assert!(!t.has_ai() && t.start_at.is_none());
        // Admin o'zi o'tirgan stolda avval boshqa admin nomi, u bo'lmasa o'ziniki.
        let me = || Face { id: 1, name: "Ali".into(), photo: None, balance: 1_000, power: None };
        call_ai(&mut t, &[me(), sardor()], late + Duration::from_secs(60));
        assert_eq!(t.ai_names(), ["Sardor AI"]);
        t.allow_ai(1, false, late).unwrap();
        t.allow_ai(1, true, late).unwrap();
        call_ai(&mut t, &[me()], late + Duration::from_secs(60));
        assert_eq!(t.ai_names(), ["Ali AI"]);
        // Odam sanoq paytida ketsa AI ham ketadi.
        t.leave(1, late).unwrap();
        assert!(!t.has_ai());
    }

    /// Guruhda ochilgan stol: bir daqiqa faqat guruhniki, AI undan keyin keladi, bo'sh stol ham saqlanadi.
    #[test]
    fn group_table_opens_to_everyone_after_a_minute() {
        use crate::telegram::Lang;
        let now = Instant::now();
        let unix = crate::bank::unix_secs() as i64;
        let link = |open_at: i64| GroupLink { chat: -5, msg: 7, host: 1, open_at, lang: Lang::Uz };
        let set = TableSettings { stake: 100, ..settings(GameKind::Durak, 2, TableMode::Public) };
        let mut t = TableState::new("A".into(), set, &p(1, "Ali"), fast(), Some(7)).unwrap();
        assert!(!t.awaits_group());
        t.set_group(link(unix + 60), now);
        assert!(t.awaits_group() && t.next_wake().is_none());
        let back = TableState::restore(&t.save().expect("bo'sh stol ham").state, fast(), now).unwrap();
        assert!(back.awaits_group() && back.group == t.group && back.open_at > Some(now + Duration::from_secs(50)));
        assert_eq!(saved_group(&t.save().unwrap().state), Some((link(unix + 60), set)));

        t.join(&p(1, "Ali"), now).unwrap();
        assert!(!t.awaits_group() && t.summary().private() && !t.summary().open(), "zalda hali ko'rinmaydi");
        let ai_at = t.ai_at.expect("AI kutiladi");
        assert!(ai_at > now + Duration::from_secs(85) && ai_at <= now + Duration::from_secs(90), "daqiqadan keyin");
        t.group = Some(link(unix - 1));
        assert!(t.summary().open(), "endi hammaga ochiq");
        // Hamma chiqib ketsa ham stol guruhda turadi; o'yin boshlangach oddiy stol.
        t.leave(1, now).unwrap();
        assert!(t.awaits_group());
        t.join(&p(1, "Ali"), now).unwrap();
        t.join(&p(2, "Vali"), now).unwrap();
        t.start(now, None);
        assert!(!t.awaits_group() && t.summary().group.unwrap().wins.is_empty());
    }

    #[test]
    fn one_players_wish_does_not_lock_the_table() {
        let now = Instant::now();
        let sec = |s| now + Duration::from_secs(s);
        let mut t = ai_table(GameKind::Durak, 3, TableMode::Public, 100, now);
        t.join(&p(2, "Vali"), sec(10)).unwrap();
        assert_eq!(t.ai_at, Some(sec(30)));
        // Yana kimdir kirib chiqdi.
        let mut four = ai_table(GameKind::Durak, 4, TableMode::Public, 100, now);
        four.join(&p(2, "Vali"), sec(20)).unwrap();
        assert_eq!(four.ai_at, Some(sec(30)), "yangi odam kelsa kutish boshidan sanalmaydi");
        call_ai(&mut t, &[sardor()], sec(30));
        t.tick(sec(35));
        assert_eq!(t.stage(), Stage::Playing);
        // «Odam kutaman» degan odam ketsa stol yana ochiq.
        let mut t = ai_table(GameKind::Durak, 3, TableMode::Public, 100, now);
        t.join(&p(2, "Vali"), now).unwrap();
        t.allow_ai(1, false, now).unwrap();
        assert!(t.ai_at.is_none());
        t.leave(1, sec(5)).unwrap();
        assert_eq!(t.ai_at, Some(sec(35)));
    }

    #[test]
    fn a_closed_app_does_not_hold_the_rematch() {
        let mut now = Instant::now();
        let set = TableSettings { stake: 100, ..settings(GameKind::Durak, 2, TableMode::Public) };
        let mut t = TableState::new("Q".into(), set, &p(1, "Ali"), fast(), Some(3)).unwrap();
        t.join(&p(1, "Ali"), now).unwrap();
        t.join(&p(2, "Vali"), now).unwrap();
        t.tick(now);
        run_to_end(&mut t, &mut now);
        // Vali natija oynasida ilovani yopdi. Hech kim qayta o'ynamoqchi bo'lmasa u shoshirilmaydi.
        t.set_connected(2, false, now);
        assert!(t.next_wake().is_none() && !t.tick(now + REMATCH_GRACE));
        t.ready(1, now).unwrap();
        assert_eq!((t.stage(), t.next_wake()), (Stage::Finished, Some(now + REMATCH_GRACE)));
        now += REMATCH_GRACE;
        assert!(t.tick(now));
        assert_eq!((t.stage(), t.humans_present()), (Stage::Waiting, 1));
        assert_eq!(t.ai_at, Some(now + Duration::from_secs(30)), "bo'sh o'ringa AI keladi");
        // Qaytib kelsa oddiy o'yinchidek yana o'tiradi.
        t.join(&p(2, "Vali"), now).unwrap();
        t.tick(now);
        assert_eq!(t.stage(), Stage::Playing);
    }

    #[test]
    fn ai_fits_the_people_at_the_table() {
        let now = Instant::now();
        let at = now + Duration::from_secs(30);
        for (stake, humans, range) in [
            (500, vec![10], 6..=14),
            (500, vec![90, 30], 26..=34),
            (500, vec![98], 94..=100),
            (100_000, vec![10], 70..=70),
            (1_000_000, vec![0], 100..=100),
        ] {
            let mut t = ai_table(GameKind::Durak, 2, TableMode::Public, stake, now);
            call_ai(&mut t, &[Face { id: 9, name: "Admin".into(), photo: None, balance: 5_000_000, power: None }], at);
            assert!(t.take_ai_meet().is_none());
            t.tick(at + Duration::from_secs(5));
            assert_eq!((t.take_ai_meet(), t.take_ai_meet()), (Some(vec![1]), None), "o'yin boshida bir marta");
            let skill = |t: &TableState| t.seats[1].as_ref().unwrap().ai_skill.unwrap();
            t.set_ai_skill(&humans, |_| Power::Normal);
            assert!(range.contains(&skill(&t)), "{stake} {humans:?}: {}", skill(&t));
            t.set_ai_skill(&humans, |id| if id == 9 { Power::Max } else { Power::Easy });
            assert_eq!(t.ai_power(), Power::Max);
            assert_eq!(skill(&t), 100);
            t.set_ai_skill(&humans, |_| Power::Easiest);
            assert!(skill(&t) <= range.end() - 30, "{stake} {humans:?}: {}", skill(&t));
        }
    }

    #[test]
    fn ai_plays_for_the_coins_of_its_admin() {
        let now = Instant::now();
        let at = now + Duration::from_secs(30);
        let rich = |id, balance| Face { id, name: format!("Admin{id}"), photo: None, balance, power: None };
        // Katta tikishda ham o'ynaydi: egasining tangasi yetsa bo'ldi, faqat shunday adminlar olinadi.
        let mut t = ai_table(GameKind::Durak, 2, TableMode::Public, 1_000_000, now);
        call_ai(&mut t, &[rich(8, 999_999), rich(9, 1_000_000)], at);
        assert_eq!((t.friendly(), t.ai_bills()), (false, vec![(9, 1_000_000)]));
        assert!(!t.ai_covered(&[rich(9, 999_999)]) && !t.ai_covered(&[]) && t.ai_covered(&[rich(9, 1_000_000)]));
        assert!(!t.take_ai_hold());
        t.tick(at + Duration::from_secs(5));
        assert_eq!(t.stage(), Stage::Playing);
        assert!(t.take_ai_hold() && !t.take_ai_hold() && !t.take_refund());
        // Bitta admin ikki o'ringa: ikkalasining puli birga yetishi kerak.
        for (balance, free) in [(999, true), (1_000, false)] {
            let mut t = ai_table(GameKind::Durak, 3, TableMode::Public, 500, now);
            call_ai(&mut t, &[rich(9, balance)], at);
            assert_eq!((t.friendly(), t.ai_bills()), (free, vec![(9, 1_000)]));
            t.tick(at + Duration::from_secs(5));
            assert_eq!((t.take_refund(), t.unstaked(), t.take_ai_hold()), (free, free, !free));
        }
    }

    #[test]
    fn ai_stands_in_for_an_invited_admin() {
        let now = Instant::now();
        let face = |id: i64, balance| Face { id, name: format!("Admin{id}"), photo: None, balance, power: None };
        // Do'stlar stoli: faqat chaqirilgan admin o'rniga, bitta o'ringa.
        let mut t = ai_table(GameKind::Durak, 3, TableMode::Friends, 500, now);
        assert!(!t.stand_in(&face(9, 499), now), "tangasi yetmaydi");
        assert!(t.stand_in(&face(9, 500), now) && !t.stand_in(&face(9, 5_000), now));
        assert_eq!((t.ai_bills(), t.start_at.is_some(), t.friendly()), (vec![(9, 500)], false, false));
        assert!(t.stand_in(&face(8, 500), now) && t.start_at.is_some());
        // Adminning o'zi kirdi: o'z nomidagi AI o'rnini oladi, ikkinchisi qoladi.
        t.join(&PlayerInfo::new(9, "Admin9"), now).unwrap();
        assert_eq!(t.ai_bills(), vec![(8, 500)]);
        t.tick(now + Duration::from_secs(5));
        assert!(t.stage() == Stage::Playing && t.take_ai_hold());
        assert!(!t.stand_in(&face(7, 5_000), now), "o'yin ketyapti");
        // «Odam kutaman» degan odamning stoliga AI o'tirmaydi.
        let mut t = ai_table(GameKind::Durak, 2, TableMode::Public, 500, now);
        t.allow_ai(1, false, now).unwrap();
        assert!(!t.stand_in(&face(9, 5_000), now));
    }

    #[test]
    fn ai_plays_whole_games_and_the_bank_is_settled() {
        for game in [GameKind::Durak, GameKind::Bura] {
            for seed in 0..4 {
                let mut now = Instant::now();
                let set = TableSettings { stake: 100, ..settings(game, 2 + seed as usize % 2, TableMode::Public) };
                let mut t = TableState::new("A".into(), set, &p(1, "Ali"), fast(), Some(seed)).unwrap();
                t.join(&p(1, "Ali"), now).unwrap();
                now += Duration::from_secs(30);
                call_ai(&mut t, &[sardor()], now);
                t.tick(now);
                assert_eq!(t.stage(), Stage::Playing);
                while t.stage() == Stage::Playing {
                    run_until_human(&mut t, &mut now);
                    if t.stage() != Stage::Playing {
                        break;
                    }
                    let seat = t.pending().into_iter().find(|&s| !t.server_drives(s)).unwrap();
                    let mv = t.bot_move(seat).unwrap();
                    let closed = t.play(seat, mv).unwrap();
                    t.hold_after(closed, now);
                    t.after_change(now);
                }
                let s = t.take_settlement().expect("bank taqsimlanadi");
                assert_eq!(s.ai.len(), t.settings().players - 1);
                assert!(s.ai.iter().all(|a| a.0 == 9), "tikish adminniki");
                assert_eq!(s.ai.iter().any(|a| a.1 > 0), s.winners.contains(&HOUSE), "{s:?}");
                // Durakda durang bo'lishi mumkin: yutgan yo'q, tikish qaytadi.
                assert!(!s.winners.is_empty() || game == GameKind::Durak);
                assert!(s.winners.iter().all(|w| [1, HOUSE].contains(w)), "{s:?}");
                assert_eq!(t.outcome().len(), 1, "vazifa va reyting uchun raqib yo'q");
                // Qayta o'yin: AI doim tayyor.
                t.ready(1, now).unwrap();
                t.tick(now + Duration::from_secs(1));
                assert_eq!((t.stage(), t.round()), (Stage::Playing, 2));
                assert_eq!(t.ai_bills().iter().map(|b| b.0).collect::<Vec<_>>(), [9], "qayta o'yinda ham shu admin");
            }
        }
    }

    #[test]
    fn ai_table_survives_a_server_update() {
        let now = Instant::now();
        let at = now + Duration::from_secs(30);
        let mut t = ai_table(GameKind::Durak, 2, TableMode::Public, 5_000, now);
        call_ai(&mut t, &[Face { balance: 0, ..sardor() }], at);
        t.tick(at + Duration::from_secs(5));
        let saved = t.save().expect("saqlanadi");
        let back = TableState::restore(&saved.state, fast(), at).expect("tiklanadi");
        assert!(back.has_ai() && back.unstaked());
        assert_eq!(back.seats[1].as_ref().unwrap().photo(), Some("https://t.me/i/9.jpg"));
    }

    #[test]
    fn ai_room_waits_for_a_person() {
        let now = Instant::now();
        let set = TableSettings { stake: 100, ..settings(GameKind::Durak, 2, TableMode::Public) };
        let timing = Timing { start_countdown: Duration::from_secs(5), ..fast() };
        let mut t = TableState::new_room("R".into(), set, &sardor(), timing).unwrap();
        assert!(t.keeps_room() && t.save().is_none() && t.next_wake().is_none());
        let s = t.summary();
        assert_eq!((s.host.as_str(), s.photo.is_some(), s.seated, s.open()), ("Sardor AI", true, 1, true));
        // Odam o'tirdi: sanoq ketadi, stol to'la. Ketsa AI joyida qoladi.
        t.join(&p(1, "Ali"), now).unwrap();
        assert!(t.start_at.is_some() && !t.summary().open() && t.can_join(&p(2, "Vali")).is_err());
        t.leave(1, now).unwrap();
        assert!(t.keeps_room() && t.start_at.is_none() && t.summary().open());
        // Kunlik chegarasi tugagan odam bilan tikishsiz.
        t.set_friendly(true);
        t.join(&p(1, "Ali"), now).unwrap();
        // «Odam kutaman»: AI ketadi, stol shu odamniki bo'lib qoladi.
        t.allow_ai(1, false, now).unwrap();
        assert!(!t.has_ai() && !t.hosted() && t.summary().host == "Ali" && t.summary().open());
        t.join(&p(2, "Vali"), now).unwrap();
        t.tick(now + Duration::from_secs(5));
        assert_eq!((t.stage(), t.settings().stake), (Stage::Playing, 100));
    }

    /// AI stoli shu adminning o'z nomidan ochilgan bo'lsa ham o'yin darhol boshlanadi (AI o'rnini olib qo'ymaydi).
    #[test]
    fn admin_plays_at_the_ai_room_in_own_name() {
        let now = Instant::now();
        let timing = Timing { start_countdown: Duration::from_secs(5), ai_wait: Duration::from_secs(15), ..fast() };
        for (game, others) in [(GameKind::Bura, vec![]), (GameKind::Durak, vec![7])] {
            let set = TableSettings { stake: 100, ..settings(game, 2, TableMode::Public) };
            let mut t = TableState::new_room("R".into(), set, &sardor(), timing).unwrap();
            let other = |id| Face { id, name: "Vali".into(), ..sardor() };
            let faces: Vec<Face> = [sardor()].into_iter().chain(others.iter().map(|&id| other(id))).collect();
            t.change_face(9, &faces);
            assert_eq!(t.ai_bills(), [(others.first().copied().unwrap_or(9), 100)]);
            t.join(&p(9, "Sardor"), now).unwrap();
            assert!(t.has_ai() && t.start_at == Some(now + Duration::from_secs(5)));
            t.tick(now + Duration::from_secs(5));
            assert_eq!((t.stage(), t.settings().game), (Stage::Playing, game));
            assert_eq!(matches!(t.game, Some(Game::Bura(_))), game == GameKind::Bura);
        }
    }
}
