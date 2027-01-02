//! Guruhda o'ynash: istalgan guruhda `/oyna` yoziladi, tugmalar bilan o'yin va tikish tanlanadi va o'sha
//! xabarning o'zi stolga aylanadi. Kim o'tirgani, o'yin ketayotgani va natija shu bitta xabarda yangilanib
//! turadi: guruh to'lib ketmaydi. Kartalar guruhda ko'rinmaydi, tugma Mini App'ni ochadi (guruhda `web_app`
//! tugmasi ishlamaydi, shuning uchun havola).
//!
//! - Bitta guruhda bir vaqtda ko'pi bilan [`MAX_OPEN`] ta stol.
//! - Birinchi [`PRIVATE_SECS`] soniya faqat shu guruh a'zolari o'tiradi, keyin stol hammaga ochiladi.
//! - Begona guruhga e'lon, turnir taklifi yoki kutib olish xabari yuborilmaydi.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

use crate::auth::PlayerInfo;
use crate::bank::{unix_secs, Bank, WELCOME_BONUS};
use crate::crier::game_name;
use crate::friends::Start;
use crate::insight::LiveSeat;
use crate::protocol::{GameKind, Stage, TableMode, TableSettings, TableSummary};
use crate::registry::{GroupRefusal, Registry};
use crate::telegram::{plain_name, thousands, wants, Callback, Fail, Lang, Telegram, TopAsk, Update};

/// Stol shuncha vaqt faqat guruh a'zolariniki.
pub const PRIVATE_SECS: i64 = 60;
/// Bitta guruhda bir vaqtda ochiq turadigan (kutayotgan yoki o'ynalayotgan) stollar.
pub const MAX_OPEN: usize = 3;
/// Tugmalarda taklif qilinadigan tikishlar (hammasi `STAKES` da bor).
const OFFER: [u32; 6] = [100, 500, 1_000, 5_000, 10_000, 50_000];
/// Tanlanmay qolgan so'rov shundan keyin o'chiriladi.
const ASK_KEEP: Duration = Duration::from_secs(120);
/// Bitta guruhda javobsiz turgan so'rovlar.
const MAX_ASKS: usize = 5;
/// Bitta xabar shundan tez-tez tahrirlanmaydi (Telegram guruhga daqiqasiga 20 ta amal beradi).
const GAP: Duration = Duration::from_secs(2);
/// O'yin tugagach yutuq hisoblanishi ko'pi bilan shuncha soniya kutiladi.
const MONEY_WAIT: u32 = 8;
const MAX_FAILS: u32 = 6;
/// Tugma bosgan odam javobni kutib turadi: baza uxlab yotgan bo'lsa tanga keyin, stolga o'tirganda tekshiriladi.
const COINS_WAIT: Duration = Duration::from_secs(3);
const GREET_EVERY: Duration = Duration::from_secs(60);

/// Stol qaysi guruhda ochilgan. Yangi server nusxasiga stol bilan birga o'tadi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupLink {
    pub chat: i64,
    /// Stol ko'rsatib turiladigan xabar.
    pub msg: i64,
    /// Stolni ochgan odam.
    pub host: i64,
    /// Shu paytdan (unix soniya) stol hammaga ochiq.
    pub open_at: i64,
    pub lang: Lang,
}

impl GroupLink {
    pub fn private(&self) -> bool {
        self.left() > 0
    }

    /// Hammaga ochilishigacha qolgan soniyalar.
    pub fn left(&self) -> i64 {
        self.open_at - unix_secs() as i64
    }
}

/// O'yinda oldinda bo'lgan o'yinchi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win {
    pub name: String,
    pub ai: bool,
    /// Foydasi (tikishsiz yoki hali hisoblanmagan bo'lsa `None`).
    pub gain: Option<i64>,
}

/// Guruhdagi xabar uchun stol holati.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupView {
    pub link: GroupLink,
    pub host: String,
    /// Tugagan o'yin yutganlari (durangda bo'sh).
    pub wins: Vec<Win>,
    /// Yutuq hisoblanib bo'lgan.
    pub settled: bool,
}

/// Tugma tanlovi: o'yin va odamlar soni.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pick {
    game: GameKind,
    players: usize,
}

impl Pick {
    fn code(self) -> String {
        let g = match self.game {
            GameKind::Bura => 'b',
            GameKind::Durak => 'd',
        };
        format!("{g}{}", self.players)
    }

    fn parse(raw: &str) -> Option<Pick> {
        let (game, n) = (raw.get(..1)?, raw.get(1..)?);
        let game = match game {
            "b" => GameKind::Bura,
            "d" => GameKind::Durak,
            _ => return None,
        };
        let players = n.parse().ok().filter(|n| (2..=4).contains(n))?;
        Some(Pick { game, players })
    }

    fn settings(self, stake: u32) -> TableSettings {
        TableSettings {
            game: self.game,
            players: self.players,
            mode: TableMode::Public,
            penalty_limit: 12,
            closed_discards: false,
            passing: false,
            teams: false,
            voice: false,
            stake,
        }
    }
}

/// Bosilgan tugma. `who`: tanlayotgan odam (0 — kim bossa ham).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    /// Yangi so'rov (salomdagi «Stol ochish»).
    Ask,
    /// O'yinni tanlashga qaytish.
    Games {
        who: i64,
    },
    Stakes {
        who: i64,
        pick: Pick,
    },
    Open {
        who: i64,
        pick: Pick,
        stake: u32,
    },
    Again {
        pick: Pick,
        stake: u32,
    },
}

const MARK: &str = "gp:";

fn parse(data: &str) -> Option<Press> {
    let parts: Vec<&str> = data.strip_prefix(MARK)?.split(':').collect();
    let id = |s: &str| s.parse::<i64>().ok().filter(|&n| n >= 0);
    let coins = |s: &str| s.parse::<u32>().ok().filter(|n| OFFER.contains(n));
    Some(match parts[..] {
        ["o"] => Press::Ask,
        ["g", who] => Press::Games { who: id(who)? },
        ["s", who, pick] => Press::Stakes { who: id(who)?, pick: Pick::parse(pick)? },
        ["t", who, pick, n] => Press::Open { who: id(who)?, pick: Pick::parse(pick)?, stake: coins(n)? },
        ["r", pick, n] => Press::Again { pick: Pick::parse(pick)?, stake: coins(n)? },
        _ => return None,
    })
}

/// Bu tugma shu modulnikimi.
pub fn ours(cb: &Callback) -> bool {
    cb.data.as_deref().is_some_and(|d| d.starts_with(MARK))
}

/// Guruhdagi `/oyna` buyrug'i.
pub fn wants_table(update: &Update, bot: Option<&str>) -> Option<TopAsk> {
    let mut ask = wants(update, bot, &["/oyna", "/o'yna", "/o‘yna", "/oʻyna", "/oʼyna", "/o’yna"])?;
    let msg = update.message.as_ref().filter(|m| m.chat.kind != "private")?;
    if msg.sender_chat.is_some() {
        ask.from = 0; // yashirin admin: tugmani kim bosishini oldindan bilib bo'lmaydi
    }
    Some(ask)
}

/// Bot guruhga qo'shildi (yoki «Guruhga qo'shish» havolasi `/start oyna` yubordi): salom kerak.
pub fn added(update: &Update, bot: Option<&str>, me: Option<i64>) -> Option<(i64, Lang)> {
    let msg = update.message.as_ref().filter(|m| matches!(m.chat.kind.as_str(), "group" | "supergroup"))?;
    let joined = msg.new_chat_members.iter().any(|u| Some(u.id) == me);
    let link = wants(update, bot, &["/start"]).is_some()
        && msg.text.as_deref().and_then(|t| t.split_whitespace().nth(1)) == Some("oyna");
    let lang = Lang::from_code(msg.from.as_ref().and_then(|u| u.language_code.as_deref()));
    (joined || link).then_some((msg.chat.id, lang))
}

fn pick3<T>(lang: Lang, uz: T, ru: T, en: T) -> T {
    match lang {
        Lang::Uz => uz,
        Lang::Ru => ru,
        Lang::En => en,
    }
}

/// Matn, qalin birinchi qator va tugmalar.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Face {
    text: String,
    keys: Value,
}

impl Face {
    fn body(&self, chat: i64) -> Value {
        let bold = self.text.lines().next().unwrap_or("").encode_utf16().count();
        json!({
            "chat_id": chat,
            "text": self.text,
            "entities": [{"type": "bold", "offset": 0, "length": bold}],
            "link_preview_options": {"is_disabled": true},
            "reply_markup": {"inline_keyboard": self.keys},
        })
    }
}

fn games(lang: Lang, who: i64) -> Face {
    let row = |game: GameKind| -> Vec<Value> {
        let key = |players: usize| {
            let data = format!("{MARK}s:{who}:{}", Pick { game, players }.code());
            json!({"text": format!("{} · {players}", game_name_in(lang, game)), "callback_data": data})
        };
        (2..=4).map(key).collect()
    };
    let text = pick3(
        lang,
        "🃏 Nima o‘ynaymiz?\n\nO‘yin va necha kishi o‘ynashini tanlang:",
        "🃏 Во что играем?\n\nВыберите игру и число игроков:",
        "🃏 What shall we play?\n\nPick the game and the number of players:",
    );
    Face { text: text.into(), keys: json!([row(GameKind::Durak), row(GameKind::Bura)]) }
}

fn stakes(lang: Lang, who: i64, pick: Pick) -> Face {
    let key = |n: &u32| {
        let data = format!("{MARK}t:{who}:{}:{n}", pick.code());
        json!({"text": thousands(i64::from(*n)), "callback_data": data})
    };
    let mut keys: Vec<Vec<Value>> = OFFER.chunks(3).map(|c| c.iter().map(key).collect()).collect();
    let back = pick3(lang, "‹ Orqaga", "‹ Назад", "‹ Back");
    keys.push(vec![json!({"text": back, "callback_data": format!("{MARK}g:{who}")})]);
    let text = pick3(
        lang,
        "Har bir o‘yinchi necha tanga tikadi?",
        "Сколько монет ставит каждый игрок?",
        "How many coins does each player stake?",
    );
    Face {
        text: format!("🃏 {} · {}\n\n{text}", game_name_in(lang, pick.game), people(lang, pick.players)),
        keys: json!(keys),
    }
}

fn game_name_in(lang: Lang, game: GameKind) -> &'static str {
    match (lang, game) {
        (Lang::Ru, GameKind::Bura) => "Бура",
        (Lang::Ru, GameKind::Durak) => "Дурак",
        _ => game_name(game),
    }
}

fn people(lang: Lang, n: usize) -> String {
    let word = pick3(lang, "kishi", "игрока", "players");
    format!("{n} {word}")
}

fn title(lang: Lang, s: &TableSettings) -> String {
    let stake = thousands(i64::from(s.stake));
    let (game, people) = (game_name_in(lang, s.game), people(lang, s.players));
    match lang {
        Lang::Uz => format!("🃏 {game} · {people} · tikish {stake}"),
        Lang::Ru => format!("🃏 {game} · {people} · ставка {stake}"),
        Lang::En => format!("🃏 {game} · {people} · stake {stake}"),
    }
}

fn shown_name(lang: Lang, name: &str, ai: bool) -> String {
    // AI ismi «Sardor AI»: yozuv o'rniga robot belgisi.
    let name = plain_name(if ai { name.strip_suffix(" AI").unwrap_or(name) } else { name }, 24);
    let name = if name.is_empty() { pick3(lang, "O‘yinchi", "Игрок", "Player").to_string() } else { name };
    if ai {
        format!("{name} 🤖")
    } else {
        name
    }
}

fn again(lang: Lang, s: &TableSettings) -> Value {
    let pick = Pick { game: s.game, players: s.players };
    let text = pick3(lang, "🔄 Yana o‘ynash", "🔄 Сыграть ещё", "🔄 Play again");
    json!([[{"text": text, "callback_data": format!("{MARK}r:{}:{}", pick.code(), s.stake)}]])
}

/// Kimlar o'tiribdi: `✅ Ali`, bo'sh joylar `▫️`.
fn seat_lines(lang: Lang, who: &[Option<LiveSeat>]) -> String {
    let free = pick3(lang, "bo‘sh joy", "свободно", "free seat");
    let line = |s: &Option<LiveSeat>| match s {
        Some(s) => format!("✅ {}", shown_name(lang, &s.name, s.ai)),
        None => format!("▫️ {free}"),
    };
    who.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// Natija qatori: «🏆 Ali yutdi, +50 000».
fn result(lang: Lang, wins: &[Win]) -> String {
    if wins.is_empty() {
        return pick3(lang, "🤝 Durang", "🤝 Ничья", "🤝 A draw").into();
    }
    let gain = |w: &Win| w.gain.filter(|&n| n > 0).map(|n| format!(", +{}", thousands(n))).unwrap_or_default();
    let line = |(i, w): (usize, &Win)| {
        let name = shown_name(lang, &w.name, w.ai);
        let won = pick3(lang, "yutdi", "побеждает", "won");
        match i {
            0 => format!("🏆 {name} {won}{}", gain(w)),
            _ => format!("🏅 {name}{}", gain(w)),
        }
    };
    wins.iter().enumerate().map(line).collect::<Vec<_>>().join("\n")
}

/// Stolning guruhdagi ko'rinishi. `last`: shu stoldagi oldingi o'yin natijasi, `join`: stol havolasi,
/// `closed`: stol yopilgan.
fn face(t: &TableSummary, g: &GroupView, last: Option<&str>, join: &str, closed: bool) -> Face {
    let lang = g.link.lang;
    let head = title(lang, &t.settings);
    let seats = seat_lines(lang, &t.who);
    let before = last.map(|l| {
        let was = pick3(lang, "Oldingi o‘yin", "Прошлая игра", "Last game");
        format!("\n\n{was}:\n{l}")
    });
    let before = before.unwrap_or_default();
    if closed || t.stage == Stage::Finished {
        // Natijasi bor stol natija bilan qoladi, hech kim o'ynamagani esa shunchaki yopiladi.
        let text = match last {
            Some(l) => l.to_string(),
            None if t.stage == Stage::Waiting => pick3(
                lang,
                "Stol yopildi: raqib topilmadi.",
                "Стол закрыт: соперник не нашёлся.",
                "Table closed: nobody came.",
            )
            .into(),
            None => pick3(lang, "O‘yin oxiriga yetmadi.", "Игра не доиграна.", "The game was not finished.").into(),
        };
        let mut names = t.who.iter().flatten().map(|s| shown_name(lang, &s.name, s.ai)).collect::<Vec<_>>().join(", ");
        if t.stage != Stage::Finished || last.is_none() || names.is_empty() {
            names.clear();
        } else {
            names = format!("\n\n{}: {names}", pick3(lang, "Stolda", "За столом", "At the table"));
        }
        return Face { text: format!("{head}\n\n{text}{names}"), keys: again(lang, &t.settings) };
    }
    if t.stage == Stage::Playing || t.who.iter().all(Option::is_some) {
        let on = pick3(lang, "🎮 O‘yin ketyapti", "🎮 Игра идёт", "🎮 Game on");
        return Face { text: format!("{head}\n\n{on}\n{seats}{before}"), keys: json!([]) };
    }
    let host = shown_name(lang, &g.host, false);
    let call = match lang {
        Lang::Uz => format!("{host} o‘yinga chaqiryapti!"),
        Lang::Ru => format!("{host} зовёт играть!"),
        Lang::En => format!("{host} is calling you to play!"),
    };
    let sit = pick3(lang, "🃏 Stolga o‘tirish", "🃏 Сесть за стол", "🃏 Take a seat");
    Face { text: format!("{head}\n\n{call}\n{seats}{before}"), keys: json!([[{"text": sit, "url": join}]]) }
}

/// Tahrirlash natijasi.
enum Edit {
    Done,
    /// Xabar o'chirilgan yoki bot guruhda emas: urinish befoyda.
    Gone,
    Later,
}

async fn edit(tg: &Telegram, link: &GroupLink, face: &Face) -> Edit {
    let mut body = face.body(link.chat);
    body["message_id"] = json!(link.msg);
    let e = match tg.try_call("editMessageText", &body).await {
        Ok(_) => return Edit::Done,
        Err(Fail::Refused(e)) => e,
        Err(e) => {
            tracing::debug!(error = %e.text(), "guruhdagi stol xabari yangilanmadi");
            return Edit::Later;
        }
    };
    let low = e.to_lowercase();
    if low.contains("not modified") {
        return Edit::Done;
    }
    tracing::info!(error = %e, "guruhdagi stol xabari yangilanmadi");
    let lost = ["not found", "can't be edited", "forbidden", "kicked", "blocked", "not enough rights", "upgraded"];
    if lost.iter().any(|w| low.contains(w)) {
        Edit::Gone
    } else {
        Edit::Later
    }
}

/// Bitta stolning xabarini stol yopilguncha yangilab turadi.
pub async fn keep(tg: Arc<Telegram>, mut rx: watch::Receiver<TableSummary>) {
    let mut shown: Option<Face> = None;
    let mut last: Option<String> = None;
    let (mut fails, mut waited) = (0, 0);
    let bot = loop {
        match tg.username() {
            Some(b) => break b,
            // Server endigina ishga tushgan: bot nomi hali olinmagan.
            None if waited < 120 => {
                waited += 1;
                sleep(Duration::from_secs(1)).await;
            }
            None => return,
        }
    };
    waited = 0;
    loop {
        let closed = rx.has_changed().is_err();
        let t = rx.borrow_and_update().clone();
        let Some(g) = t.group.as_ref() else { return };
        if t.frozen {
            return; // stol yangi server nusxasiga o'tdi: xabarni o'sha yangilaydi
        }
        if t.stage == Stage::Finished {
            if !closed && !g.settled && waited < MONEY_WAIT {
                waited += 1;
                let _ = timeout(Duration::from_secs(1), rx.changed()).await;
                continue;
            }
            last = Some(result(g.link.lang, &g.wins));
        }
        waited = 0;
        let join = tg.link_url(&bot, &Start { join: Some(t.code.clone()), ..Start::default() });
        let now = face(&t, g, last.as_deref(), &join, closed);
        if shown.as_ref() != Some(&now) {
            match edit(&tg, &g.link, &now).await {
                Edit::Done => (shown, fails) = (Some(now), 0),
                Edit::Gone => return,
                Edit::Later if fails >= MAX_FAILS => return,
                Edit::Later => {
                    fails += 1;
                    sleep(Duration::from_secs(5 * u64::from(fails))).await;
                    continue;
                }
            }
        }
        if closed {
            return;
        }
        sleep(GAP).await;
        // Xato: stol yopildi, keyingi aylanish oxirgi ko'rinishini yozadi.
        let _ = rx.changed().await;
    }
}

/// Stol davom ettirilmaydi (server yangi nusxasiz to'xtadi yoki yozuvi eskirgan): tugma osilib qolmasin.
pub async fn give_up(tg: &Telegram, link: &GroupLink, s: &TableSettings) {
    let text = pick3(
        link.lang,
        "Server yangilandi va stol yopildi. Tikilgan tangalar qaytdi.",
        "Сервер обновился, стол закрыт. Ставки возвращены.",
        "The server restarted and the table closed. All stakes were returned.",
    );
    let face = Face { text: format!("{}\n\n{text}", title(link.lang, s)), keys: again(link.lang, s) };
    let _ = timeout(Duration::from_secs(5), edit(tg, link, &face)).await;
}

pub struct GroupTables {
    bank: Bank,
    telegram: Option<Arc<Telegram>>,
    /// Hali tanlanmagan so'rovlar: `(guruh, xabar)` → kim so'ragan.
    asks: Mutex<HashMap<(i64, i64), i64>>,
    greeted: Mutex<HashMap<i64, Instant>>,
}

impl GroupTables {
    pub fn new(bank: Bank, telegram: Option<Arc<Telegram>>) -> GroupTables {
        GroupTables { bank, telegram, asks: Mutex::default(), greeted: Mutex::default() }
    }

    /// Yangi ochilgan (yoki davom etayotgan) guruh stolining xabarini kuzatish.
    pub fn follow(&self, summary: &watch::Receiver<TableSummary>) {
        if let (Some(tg), true) = (self.telegram.clone(), summary.borrow().group.is_some()) {
            tokio::spawn(keep(tg, summary.clone()));
        }
    }

    pub async fn give_up(&self, link: &GroupLink, s: &TableSettings) {
        if let Some(tg) = self.telegram.as_ref() {
            give_up(tg, link, s).await;
        }
    }

    /// Odam shu guruhda bormi. Aniq «yo'q» bo'lsagina `false`: bot admin bo'lmagan guruhda Telegram javob
    /// bermasligi mumkin, havolani esa baribir guruhda ko'rgan odam bosadi.
    pub async fn admits(&self, link: &GroupLink, player: i64) -> bool {
        let Some(tg) = self.telegram.as_ref() else { return true };
        player == link.host
            || !matches!(timeout(Duration::from_secs(4), tg.is_member(link.chat, player)).await, Ok(Ok(false)))
    }

    /// Bot guruhga qo'shildi: bitta qisqa xabar.
    pub async fn greet(&self, chat: i64, lang: Lang) {
        let Some(tg) = self.telegram.as_ref() else { return };
        {
            let mut greeted = self.greeted.lock().expect("qulf");
            greeted.retain(|_, at| at.elapsed() < GREET_EVERY);
            if greeted.insert(chat, Instant::now()).is_some() {
                return;
            }
        }
        let text = pick3(
            lang,
            "🃏 Endi shu guruhda Bura va Durak o‘ynaysiz!\n\n/oyna deb yozing: o‘yin va tikishni tanlaysiz, stol shu yerda chiqadi. O‘yin Telegram ichida ochiladi, tanga bepul beriladi.",
            "🃏 Теперь в этой группе можно играть в Буру и Дурака!\n\nНапишите /oyna: выберите игру и ставку, стол появится прямо здесь. Игра открывается внутри Telegram, монеты бесплатные.",
            "🃏 You can now play Bura and Durak in this group!\n\nType /oyna, pick the game and the stake, and the table shows up right here. The game opens inside Telegram and coins are free.",
        );
        let open = pick3(lang, "🃏 Stol ochish", "🃏 Открыть стол", "🃏 Open a table");
        let face = Face { text: text.into(), keys: json!([[{"text": open, "callback_data": format!("{MARK}o")}]]) };
        if let Err(e) = tg.call("sendMessage", face.body(chat)).await {
            tracing::info!(error = %e, "guruhga salom yuborilmadi");
        }
    }

    /// `/oyna`: o'yinni tanlash so'rovi. Tanlanmasa o'zi o'chadi.
    pub async fn ask(self: &Arc<Self>, chat: i64, who: i64, lang: Lang, reply_to: Option<i64>) {
        self.ask_face(chat, who, lang, reply_to, None).await;
    }

    pub async fn ask_game(self: &Arc<Self>, chat: i64, who: i64, lang: Lang, reply_to: Option<i64>, game: GameKind) {
        self.ask_face(chat, who, lang, reply_to, Some(game)).await;
    }

    async fn ask_face(
        self: &Arc<Self>,
        chat: i64,
        who: i64,
        lang: Lang,
        reply_to: Option<i64>,
        game: Option<GameKind>,
    ) {
        let Some(tg) = self.telegram.clone() else { return };
        let old: Vec<i64> = {
            let mut asks = self.asks.lock().expect("qulf");
            let mine = |k: &(i64, i64), w: &i64| k.0 == chat && *w == who && who != 0;
            let old = asks.iter().filter(|(k, w)| mine(k, w)).map(|(k, _)| k.1).collect();
            asks.retain(|k, w| !mine(k, w));
            if asks.keys().filter(|k| k.0 == chat).count() >= MAX_ASKS {
                return;
            }
            old
        };
        for id in old {
            erase(&tg, chat, id).await;
        }
        let mut face = games(lang, who);
        if let Some(game) = game {
            let prefix = match game {
                GameKind::Bura => "b",
                GameKind::Durak => "d",
            };
            face.keys = json!([(2..=4)
                .map(|n| json!({"text":format!("{n} kishi"),"callback_data":format!("gp:s:{who}:{prefix}{n}")}))
                .collect::<Vec<_>>()]);
            face.text = format!("🃏 {} — necha kishi o‘ynaydi?", game_name_in(lang, game));
        }
        let mut body = face.body(chat);
        if let Some(id) = reply_to {
            body["reply_parameters"] = json!({"message_id": id, "allow_sending_without_reply": true});
        }
        let sent = match tg.call("sendMessage", body).await {
            Ok(m) => m.get("message_id").and_then(Value::as_i64),
            Err(e) => return tracing::info!(error = %e, "guruhga so'rov yuborilmadi"),
        };
        let Some(id) = sent else { return };
        self.asks.lock().expect("qulf").insert((chat, id), who);
        let me = Arc::clone(self);
        tokio::spawn(async move {
            sleep(ASK_KEEP).await;
            if me.asks.lock().expect("qulf").remove(&(chat, id)).is_some() {
                erase(&tg, chat, id).await;
            }
        });
    }

    pub async fn pressed(self: &Arc<Self>, registry: &Arc<Registry>, cb: &Callback) {
        let Some(tg) = self.telegram.as_ref() else { return };
        let lang = Lang::from_code(cb.from.language_code.as_deref());
        let press = cb.data.as_deref().and_then(parse);
        let place = cb.message.as_ref().filter(|m| matches!(m.chat.kind.as_str(), "group" | "supergroup"));
        let (Some(press), Some(m)) = (press, place) else { return answer(tg, cb, None).await };
        let (chat, id) = (m.chat.id, m.message_id);
        let me = cb.from.id;
        let who = match press {
            Press::Games { who } | Press::Stakes { who, .. } | Press::Open { who, .. } => who,
            Press::Ask | Press::Again { .. } => 0,
        };
        if who != 0 && who != me {
            let text = pick3(
                lang,
                "Buni /oyna yozgan odam tanlaydi. Siz ham /oyna deb yozing!",
                "Выбирает тот, кто написал /oyna. Напишите /oyna и вы!",
                "Only the person who typed /oyna can choose. Type /oyna yourself!",
            );
            return answer(tg, cb, Some(text)).await;
        }
        let link = |msg: i64| GroupLink { chat, msg, host: me, open_at: unix_secs() as i64 + PRIVATE_SECS, lang };
        match press {
            Press::Ask => {
                answer(tg, cb, None).await;
                self.ask(chat, me, lang, None).await;
            }
            Press::Games { .. } => self.turn(tg, cb, &link(id), games(lang, who)).await,
            Press::Stakes { pick, .. } => self.turn(tg, cb, &link(id), stakes(lang, who, pick)).await,
            Press::Open { pick, stake, .. } => {
                let settings = pick.settings(stake);
                if let Some(why) = self.refuses(registry, chat, me, &settings, lang).await {
                    return answer(tg, cb, Some(&why)).await;
                }
                match registry.create_in_group(settings, &player(cb), link(id)) {
                    // Xabarni endi stolning o'zi yangilaydi.
                    Ok(code) => {
                        self.asks.lock().expect("qulf").remove(&(chat, id));
                        tracing::info!(table = %code, "guruhda stol ochildi");
                        answer(tg, cb, None).await;
                    }
                    Err(why) => answer(tg, cb, Some(refusal(lang, why))).await,
                }
            }
            Press::Again { pick, stake } => {
                let settings = pick.settings(stake);
                if let Some(why) = self.refuses(registry, chat, me, &settings, lang).await {
                    return answer(tg, cb, Some(&why)).await;
                }
                answer(tg, cb, None).await;
                // Natija o'z joyida qoladi, yangi stolga yangi xabar.
                let wait = pick3(lang, "Stol ochilyapti…", "Открываю стол…", "Opening the table…");
                let face = Face { text: format!("{}\n\n{wait}", title(lang, &settings)), keys: json!([]) };
                let sent = tg.call("sendMessage", face.body(chat)).await;
                let Some(msg) = sent.ok().and_then(|m| m.get("message_id").and_then(Value::as_i64)) else { return };
                match registry.create_in_group(settings, &player(cb), link(msg)) {
                    Ok(code) => tracing::info!(table = %code, "guruhda yana stol ochildi"),
                    // Shu orada boshqasi ochib ulgurdi.
                    Err(_) => erase(tg, chat, msg).await,
                }
            }
        }
    }

    /// Tanlov xabarining keyingi qadami.
    async fn turn(&self, tg: &Telegram, cb: &Callback, link: &GroupLink, face: Face) {
        answer(tg, cb, None).await;
        edit(tg, link, &face).await;
    }

    /// Stol ochishga nima to'sqinlik qilyapti (bosgan odamning o'ziga ko'rsatiladi).
    async fn refuses(
        &self,
        registry: &Registry,
        chat: i64,
        me: i64,
        settings: &TableSettings,
        lang: Lang,
    ) -> Option<String> {
        if let Err(why) = registry.group_room(chat, me, settings) {
            return Some(refusal(lang, why).into());
        }
        // Tikish baribir stolga o'tirganda muzlatiladi; bu yerda faqat bekorga stol ochilmasin.
        let coins = timeout(COINS_WAIT, self.bank.coins(me)).await.ok()?.ok()?;
        let have = coins.unwrap_or(WELCOME_BONUS); // yangi odam birinchi kirishda shuncha oladi
        (have < i64::from(settings.stake)).then(|| {
            let n = thousands(have);
            match lang {
                Lang::Uz => format!("Tangangiz yetmaydi: sizda {n}. Kamroq tikish tanlang."),
                Lang::Ru => format!("Не хватает монет: у вас {n}. Выберите ставку поменьше."),
                Lang::En => format!("Not enough coins: you have {n}. Pick a smaller stake."),
            }
        })
    }
}

fn player(cb: &Callback) -> PlayerInfo {
    PlayerInfo::new(cb.from.id, cb.from.first_name.clone())
}

fn refusal(lang: Lang, why: GroupRefusal) -> &'static str {
    match why {
        GroupRefusal::Many => pick3(
            lang,
            "Bu guruhda 3 ta stol ochiq. Bittasi tugasin, keyin oching.",
            "В группе уже открыто 3 стола. Дождитесь, пока один закончится.",
            "This group already has 3 open tables. Wait for one to finish.",
        ),
        GroupRefusal::Same => pick3(
            lang,
            "Bunday stol ochiq turibdi: guruhdagi «Stolga o‘tirish» tugmasini bosing.",
            "Такой стол уже открыт: нажмите «Сесть за стол» в группе.",
            "A table like this is already open: tap “Take a seat” in the group.",
        ),
        GroupRefusal::Own => pick3(
            lang,
            "Sizning stolingiz ochiq turibdi: avval o‘shanda o‘ynang.",
            "Ваш стол уже открыт: сначала сыграйте за ним.",
            "You already have an open table: play there first.",
        ),
        GroupRefusal::Busy => pick3(
            lang,
            "Hozir bo‘lmadi, birozdan keyin bosing.",
            "Не получилось, попробуйте чуть позже.",
            "That didn’t work, try again a bit later.",
        ),
    }
}

async fn answer(tg: &Telegram, cb: &Callback, text: Option<&str>) {
    let mut body = json!({"callback_query_id": cb.id});
    if let Some(text) = text {
        body["text"] = json!(text);
        body["show_alert"] = json!(true);
    }
    let _ = tg.call("answerCallbackQuery", body).await;
}

async fn erase(tg: &Telegram, chat: i64, id: i64) {
    if let Err(e) = tg.call("deleteMessage", json!({"chat_id": chat, "message_id": id})).await {
        tracing::debug!(error = %e, "guruhdagi so'rov o'chmadi");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(name: &str, ai: bool) -> Option<LiveSeat> {
        Some(LiveSeat { name: name.into(), id: Some(1), ai, online: true, left: false })
    }

    fn table(stage: Stage, who: Vec<Option<LiveSeat>>, wins: Vec<Win>) -> TableSummary {
        let link = GroupLink { chat: -5, msg: 7, host: 1, open_at: 0, lang: Lang::Uz };
        TableSummary {
            code: "AB23CD".into(),
            settings: Pick { game: GameKind::Durak, players: who.len() }.settings(1_000),
            stage,
            seated: who.iter().flatten().count(),
            host: "Ali".into(),
            photo: None,
            present: 1,
            ai: false,
            hosted: false,
            alone: false,
            people: vec![1],
            who,
            tour: false,
            group: Some(GroupView { link, host: "Ali @kanal".into(), wins, settled: true }),
            frozen: false,
        }
    }

    fn show(t: &TableSummary, last: Option<&str>, closed: bool) -> Face {
        face(t, t.group.as_ref().unwrap(), last, "https://t.me/b/play?startapp=join_AB23CD", closed)
    }

    #[test]
    fn buttons_survive_the_round_trip() {
        let pick = Pick { game: GameKind::Bura, players: 3 };
        for lang in [Lang::Uz, Lang::Ru, Lang::En] {
            for f in [games(lang, i64::MAX), stakes(lang, i64::MAX, pick)] {
                for key in f.keys.as_array().unwrap().iter().flat_map(|r| r.as_array().unwrap()) {
                    let data = key["callback_data"].as_str().unwrap();
                    assert!(data.len() <= 64, "Telegram chegarasi: {data}");
                    assert!(parse(data).is_some(), "{data}");
                }
            }
        }
        assert_eq!(parse("gp:t:15:b3:500"), Some(Press::Open { who: 15, pick, stake: 500 }));
        assert_eq!(parse("gp:r:b3:500"), Some(Press::Again { pick, stake: 500 }));
        for bad in [
            "ai_off",
            "gp:",
            "gp:t:15:b5:500",
            "gp:t:15:x2:500",
            "gp:t:15:b3:7",
            "gp:r:b3:0",
            "gp:s:-1:b2",
            "gp:s:1:ы2",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
        assert!(OFFER.iter().all(|n| crate::bank::STAKES.contains(n)));
    }

    #[test]
    fn one_message_tells_the_whole_story() {
        let t = table(Stage::Waiting, vec![seat("Ali", false), None], vec![]);
        let f = show(&t, None, false);
        assert_eq!(f.text, "🃏 Durak · 2 kishi · tikish 1 000\n\nAli kanal o‘yinga chaqiryapti!\n✅ Ali\n▫️ bo‘sh joy");
        assert_eq!(f.keys[0][0]["url"], "https://t.me/b/play?startapp=join_AB23CD");

        // To'ldi yoki boshlandi: tugma yo'q, AI robot belgisi bilan.
        for stage in [Stage::Waiting, Stage::Playing] {
            let f = show(&table(stage, vec![seat("Ali", false), seat("Vali AI", true)], vec![]), None, false);
            assert!(f.text.ends_with("🎮 O‘yin ketyapti\n✅ Ali\n✅ Vali 🤖"), "{}", f.text);
            assert_eq!(f.keys, json!([]));
        }

        let wins = vec![Win { name: "Ali".into(), ai: false, gain: Some(50_000) }];
        let last = result(Lang::Uz, &wins);
        assert_eq!(last, "🏆 Ali yutdi, +50 000");
        let done = table(Stage::Finished, vec![seat("Ali", false), seat("Vali", false)], wins);
        for closed in [false, true] {
            let f = show(&done, Some(&last), closed);
            assert_eq!(f.text, "🃏 Durak · 2 kishi · tikish 1 000\n\n🏆 Ali yutdi, +50 000\n\nStolda: Ali, Vali");
            assert_eq!(f.keys[0][0]["callback_data"], "gp:r:d2:1000");
        }
        // Natijadan keyin yana raqib kutilib, stol yopilsa natija qoladi.
        let f = show(&t, Some(&last), false);
        assert!(f.text.ends_with("Oldingi o‘yin:\n🏆 Ali yutdi, +50 000"), "{}", f.text);
        assert!(show(&t, Some(&last), true).text.ends_with("tikish 1 000\n\n🏆 Ali yutdi, +50 000"));
        assert!(show(&t, None, true).text.ends_with("Stol yopildi: raqib topilmadi."));
        assert_eq!(result(Lang::Uz, &[]), "🤝 Durang");
    }

    #[test]
    fn commands_and_greetings_only_in_groups() {
        let msg = |kind: &str, text: &str, extra: Value| -> Update {
            let mut m = json!({"message_id": 3, "chat": {"id": -5, "type": kind},
                               "from": {"id": 9, "first_name": "Ali", "language_code": "uz"}, "text": text});
            m.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            serde_json::from_value(json!({"message": m})).unwrap()
        };
        let bot = Some("KartaBot");
        for text in ["/oyna", "/oyna@kartabot", "/o‘yna", "/OYNA hozir"] {
            let ask = wants_table(&msg("supergroup", text, json!({})), bot).expect(text);
            assert_eq!((ask.chat_id, ask.from, ask.reply_to), (-5, 9, Some(3)));
        }
        for (kind, text) in
            [("private", "/oyna"), ("group", "oyna"), ("group", "/oyna@boshqa_bot"), ("channel", "/oyna")]
        {
            assert_eq!(wants_table(&msg(kind, text, json!({})), bot), None, "{kind} {text}");
        }
        let hidden = msg("supergroup", "/oyna", json!({"sender_chat": {"id": -5, "type": "supergroup"}}));
        assert_eq!(wants_table(&hidden, bot).unwrap().from, 0);

        let join = |id: i64| json!({"new_chat_members": [{"id": id, "is_bot": true, "first_name": "Bot"}]});
        assert_eq!(added(&msg("group", "", join(123)), bot, Some(123)), Some((-5, Lang::Uz)));
        assert_eq!(added(&msg("group", "", join(124)), bot, Some(123)), None);
        assert!(added(&msg("group", "/start@KartaBot oyna", json!({})), bot, Some(123)).is_some());
        assert!(added(&msg("group", "/start@KartaBot", json!({})), bot, Some(123)).is_none());
        assert!(added(&msg("private", "/start oyna", json!({})), bot, Some(123)).is_none());
    }
}
