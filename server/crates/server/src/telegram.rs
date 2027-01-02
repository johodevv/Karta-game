//! Telegram bot: webhook, `/start`, `/top`, `/help` va Mini App tugmasi (`/chaqir`: [`crate::group`]).
//!
//! Bot alohida jarayon emas: server ishga tushganda Telegram'ga webhook
//! manzilini aytadi, Telegram esa xabarlarni `POST /telegram/webhook` ga
//! yuboradi. Shu sababli bir vaqtda ikki nusxa ishlasa ham ziddiyat yo'q.
//! Token hech qachon jurnalga yozilmaydi.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::admin::NewChannel;
use crate::battle::{prize_lines, BattleNow};
use crate::friends::{
    gold_dots, parse_start, Start, WeekTop, GOLD_DAILY, GOLD_DAYS, GOLD_EVERY, REF_FIRST, REF_GOAL, REF_REWARD,
};

#[derive(Clone)]
pub struct TelegramConfig {
    pub token: String,
    /// Serverning ochiq manzili, masalan `https://kartaxona-server.onrender.com`.
    pub public_url: String,
    /// Bot API manzili. Testda soxta server beriladi.
    pub api_base: String,
    /// BotFather'da `/newapp` bilan ochilgan Mini App qisqa nomi (ixtiyoriy).
    /// Bo'lsa taklif havolasi bir bosishda stolni ochadi.
    pub mini_app: Option<String>,
}

impl std::fmt::Debug for TelegramConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelegramConfig")
            .field("token", &"***")
            .field("public_url", &self.public_url)
            .field("api_base", &self.api_base)
            .field("mini_app", &self.mini_app)
            .finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub enum Lang {
    Uz,
    Ru,
    En,
}

impl Lang {
    /// Odam tanlagan til (`Update::speak`). Tanlanmagan bo'lsa o'zbekcha.
    pub fn from_code(code: Option<&str>) -> Lang {
        match code.map(|c| c.get(..2).unwrap_or(c).to_ascii_lowercase()) {
            None => Lang::Uz,
            Some(c) if c == "uz" => Lang::Uz,
            Some(c) if c == "ru" => Lang::Ru,
            Some(_) => Lang::En,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Update {
    pub message: Option<Message>,
    /// Guruhga kirdi yoki chiqdi (bot admin bo'lgan joylardan keladi).
    pub chat_member: Option<MemberChange>,
    /// Xabar ostidagi tugma bosildi.
    #[serde(default)]
    pub callback_query: Option<Callback>,
}

impl Update {
    /// Botga shaxsan yozgan yoki shaxsiy xabar tugmasini bosgan odam.
    pub fn private_from(&self) -> Option<i64> {
        let private = |m: &Message| m.chat.kind == "private";
        match &self.callback_query {
            Some(cb) => cb.message.as_ref().is_some_and(private).then_some(cb.from.id),
            None => self.message.as_ref().filter(|m| private(m))?.from.as_ref().map(|u| u.id),
        }
    }

    /// Bot hammaga o'zbekcha javob beradi, Telegram ilovasining tili hisobga olinmaydi. Boshqa tilda faqat
    /// uni ilovada o'zi tanlagan odamga (`chosen`).
    pub fn speak(&mut self, chosen: Option<String>) {
        let messages = [self.message.as_mut(), self.callback_query.as_mut().and_then(|cb| cb.message.as_mut())];
        for m in messages.into_iter().flatten() {
            for u in m.from.iter_mut().chain(&mut m.new_chat_members).chain(&mut m.left_chat_member) {
                u.language_code = chosen.clone();
            }
        }
        if let Some(cb) = &mut self.callback_query {
            cb.from.language_code = chosen;
        }
        if let Some(c) = &mut self.chat_member {
            c.new_chat_member.user.language_code = None;
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Callback {
    pub id: String,
    pub from: User,
    pub message: Option<Message>,
    pub data: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MemberChange {
    pub chat: Chat,
    /// O'zgarishdan oldingi holati.
    pub old_chat_member: Option<Member>,
    pub new_chat_member: Member,
}

/// Odamning guruhdagi holati.
#[derive(Debug, Deserialize)]
pub struct Member {
    pub status: String,
    pub user: User,
    /// Faqat `restricted` holatida keladi.
    #[serde(default)]
    pub is_member: bool,
}

impl Member {
    /// Hozir guruh ichidami.
    pub fn inside(&self) -> bool {
        match self.status.as_str() {
            "creator" | "administrator" | "member" => true,
            "restricted" => self.is_member,
            _ => false,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Message {
    #[serde(default)]
    pub message_id: i64,
    pub chat: Chat,
    pub from: Option<User>,
    /// Guruh nomidan (anonim admin) yoki kanal nomidan yozilgan.
    pub sender_chat: Option<Chat>,
    pub text: Option<String>,
    /// Guruhga yangi qo'shilganlar (xizmat xabari).
    #[serde(default)]
    pub new_chat_members: Vec<User>,
    /// Guruhdan chiqib ketgan yoki chiqarilgan (xizmat xabari).
    pub left_chat_member: Option<User>,
}

#[derive(Debug, Deserialize)]
pub struct Chat {
    pub id: i64,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct User {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub is_bot: bool,
    #[serde(default)]
    pub first_name: String,
    pub language_code: Option<String>,
}

/// Bot javobi: matn va bitta Mini App tugmasi.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub chat_id: i64,
    pub text: String,
    pub button: String,
    /// Mini App nimani ochadi: stol, turnir va kim taklif qilgan.
    pub link: Start,
    /// Guruhdan kelgan xabar: javob o'sha xabarga bog'lanadi, tugma esa havola
    /// (guruhda `web_app` tugmasi ishlamaydi).
    pub reply_to: Option<i64>,
}

/// Havola qismini kodlash (`encodeURIComponent` kabi).
/// Botni to'xtatgan yoki hech qachon START bosmagan (faqat ilovaga kirgan) odam haqidagi javob.
pub(crate) fn cannot_write(e: &str) -> bool {
    ["blocked", "deactivated", "chat not found", "initiate", "PEER_ID_INVALID"].iter().any(|w| e.contains(w))
}

pub(crate) fn enc(s: &str) -> String {
    s.bytes().fold(String::new(), |mut out, b| {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out += &format!("%{b:02X}"),
        }
        out
    })
}

fn first_word(text: &str) -> (&str, &str) {
    let text = text.trim();
    match text.split_once(char::is_whitespace) {
        Some((cmd, rest)) => (cmd, rest.trim()),
        None => (text, ""),
    }
}

/// Guruhdagi xabar botga qaratilganmi: `/start`, `/play`, `/help` buyrug'i
/// (boshqa botga atalmagan), `@bot` deb chaqirish yoki matnda «kartaxona» so'zi.
/// Boshqa gaplarga bot aralashmaydi.
fn addressed_in_group(text: &str, bot: Option<&str>) -> bool {
    let lower = text.to_lowercase();
    let (cmd, _) = first_word(&lower);
    if let Some(cmd) = cmd.strip_prefix('/') {
        let (name, target) = cmd.split_once('@').unwrap_or((cmd, ""));
        let ours = target.is_empty() || bot.is_some_and(|b| b.eq_ignore_ascii_case(target));
        if ours && matches!(name, "start" | "play" | "help" | "game") {
            return true;
        }
    }
    let mention = bot.is_some_and(|b| lower.contains(&format!("@{}", b.to_lowercase())));
    let squeezed: String = lower.chars().filter(|c| c.is_alphanumeric()).collect();
    mention || squeezed.contains("kartaxona") || squeezed.contains("картахона")
}

/// Guruhga yangi qo'shilganlarni kutib olish: qisqa tanishtiruv, qoidalar,
/// boshlang'ich sovg'a va ikki tugma («O'ynash», «Qoidalar»).
#[derive(Debug, PartialEq, Eq)]
pub struct Welcome {
    pub chat_id: i64,
    pub user: i64,
    pub text: String,
    pub play: String,
    pub rules: String,
}

pub(crate) fn thousands(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Guruhdagi «X qo'shildi / X chiqib ketdi» xizmat yozuvi: bot uni o'chiradi,
/// guruh yozishmasi toza tursin. `(chat, xabar)` raqamlari.
pub fn service_message(update: &Update) -> Option<(i64, i64)> {
    let msg = update.message.as_ref()?;
    let group = matches!(msg.chat.kind.as_str(), "group" | "supergroup");
    let service = !msg.new_chat_members.is_empty() || msg.left_chat_member.is_some();
    (group && service && msg.message_id > 0).then_some((msg.chat.id, msg.message_id))
}

/// Bir xabarda ko'p odam qo'shilsa ham ko'pi bilan shuncha kutib olish (guruh to'lib ketmasin).
const MAX_WELCOMES: usize = 10;
/// Kutib olish xabari shuncha vaqt turadi; keyingi odam kelganda eskirganlari o'chiriladi.
const WELCOME_KEEP: Duration = Duration::from_secs(10 * 60);
/// Bir odam shu vaqt ichida qayta kutib olinmaydi: qo'shilgani ikki xil xabar bilan keladi, chiqib-kirishi ham mumkin.
const WELCOME_ONCE: Duration = Duration::from_secs(60 * 60);

/// Odam guruhga endi kirdi (kattaroq guruhda «X qo'shildi» yozuvi kelmasligi mumkin, bu xabar esa keladi).
pub fn entered(update: &Update) -> Option<(i64, &User)> {
    let c = update.chat_member.as_ref().filter(|c| matches!(c.chat.kind.as_str(), "group" | "supergroup"))?;
    let came = c.new_chat_member.inside() && c.old_chat_member.as_ref().is_some_and(|m| !m.inside());
    came.then_some((c.chat.id, &c.new_chat_member.user))
}

/// Har yangi kelgan odamga alohida kutib olish (botlar hisobga olinmaydi).
pub fn welcome_for(update: &Update) -> Vec<Welcome> {
    if let Some((chat, user)) = entered(update) {
        return if user.is_bot { Vec::new() } else { vec![welcome_one(chat, user)] };
    }
    let Some(msg) = update.message.as_ref() else { return Vec::new() };
    if !matches!(msg.chat.kind.as_str(), "group" | "supergroup") {
        return Vec::new();
    }
    msg.new_chat_members.iter().filter(|u| !u.is_bot).take(MAX_WELCOMES).map(|u| welcome_one(msg.chat.id, u)).collect()
}

/// Eskirgan kutib olish xabarlarini ajratish: qolganlari ro'yxatda qoladi.
fn expired(list: &mut Vec<(i64, std::time::Instant)>, now: std::time::Instant) -> Vec<i64> {
    let (old, keep): (Vec<_>, Vec<_>) = list.drain(..).partition(|(_, at)| now.duration_since(*at) >= WELCOME_KEEP);
    *list = keep;
    old.into_iter().map(|(id, _)| id).collect()
}

fn welcome_one(chat_id: i64, user: &User) -> Welcome {
    let lang = Lang::from_code(user.language_code.as_deref());
    let who = plain_name(&user.first_name, 32);
    let bonus = thousands(crate::bank::WELCOME_BONUS);
    let text = match lang {
        Lang::Uz => format!(
            "👋 Xush kelibsiz{}!\n\n\
             🃏 Bu yerda KartaXona: Bura va Durak to‘g‘ridan-to‘g‘ri Telegram ichida, hech narsa o‘rnatish shart emas.\n\n\
             🎁 Birinchi kirishda {bonus} tanga sovg‘a, har kuni bonus va vazifalar uchun qo‘shimcha tanga.\n\
             👥 Bot bilan mashq qiling yoki do‘stlaringiz bilan stol oching.\n\n\
             👇 Boshlash uchun tugmani bosing:",
            comma(&who)
        ),
        Lang::Ru => format!(
            "👋 Добро пожаловать{}!\n\n\
             🃏 Здесь KartaXona: Бура и Дурак прямо в Telegram, ничего устанавливать не нужно.\n\n\
             🎁 При первом входе {bonus} монет в подарок, каждый день бонус и монеты за задания.\n\
             👥 Тренируйтесь с ботом или откройте стол с друзьями.\n\n\
             👇 Нажмите кнопку, чтобы начать:",
            comma(&who)
        ),
        Lang::En => format!(
            "👋 Welcome{}!\n\n\
             🃏 This is KartaXona: Bura and Durak right inside Telegram, nothing to install.\n\n\
             🎁 {bonus} coins on your first visit, a daily bonus and coins for tasks.\n\
             👥 Practise with a bot or open a table with friends.\n\n\
             👇 Tap the button to start:",
            comma(&who)
        ),
    };
    let (play, rules) = match lang {
        Lang::Uz => ("🃏 O‘ynash", "📜 Qoidalar"),
        Lang::Ru => ("🃏 Играть", "📜 Правила"),
        Lang::En => ("🃏 Play", "📜 Rules"),
    };
    Welcome { chat_id, user: user.id, text, play: play.into(), rules: rules.into() }
}

/// Kelgan xabarga javob. Shaxsiy chatda har xabarga, guruhda faqat botga
/// qaratilgan xabarga ([`addressed_in_group`]). `bot` — botning `@` siz nomi.
/// `battle` — jang ketyaptimi: ketayotgan bo'lsa salomda sovrinlari bilan aytiladi.
pub fn reply_for(update: &Update, bot: Option<&str>, battle: BattleNow) -> Option<Reply> {
    let msg = update.message.as_ref()?;
    let text = msg.text.as_deref().unwrap_or("");
    let group = match msg.chat.kind.as_str() {
        "private" => false,
        "group" | "supergroup" => true,
        _ => return None,
    };
    if group && !addressed_in_group(text, bot) {
        return None;
    }
    let lang = Lang::from_code(msg.from.as_ref().and_then(|u| u.language_code.as_deref()));
    let name = plain_name(msg.from.as_ref().map_or("", |u| &u.first_name), 32);
    let (cmd, arg) = first_word(text);
    let cmd = cmd.split('@').next().unwrap_or("").to_lowercase();
    // Kutib olish xabaridagi «Qoidalar» tugmasi botni `/start help` bilan ochadi: to'liq qoidalar.
    let cmd = if cmd == "/start" && arg.eq_ignore_ascii_case("help") { "/rules".to_string() } else { cmd };
    // Guruhda «/help» dan boshqa har qanday chaqiruvga salom va «O'ynash» tugmasi.
    let cmd = if group && cmd != "/help" { "/start" } else { cmd.as_str() };
    let arg = if group && !text.trim_start().starts_with('/') { "" } else { arg };
    let play = match lang {
        Lang::Uz => "🃏 O‘ynash",
        Lang::Ru => "🃏 Играть",
        Lang::En => "🃏 Play",
    };
    let mut link = if cmd == "/start" { parse_start(arg) } else { Start::default() };
    // Jang tugagan: eski postlardagi `viloyat` havolasi oddiy salom beradi.
    link.battle &= battle != BattleNow::Off;
    let jang = battle_lines(lang, battle);
    let (text, button) = match cmd {
        "/start" => match (&link.join, &link.tour, link.inviter) {
            (Some(code), _, _) => (
                match lang {
                    Lang::Uz => format!("Sizni {code} stoliga taklif qilishdi. Qo‘shilish uchun tugmani bosing."),
                    Lang::Ru => format!("Вас пригласили за стол {code}. Нажмите кнопку, чтобы присоединиться."),
                    Lang::En => format!("You are invited to table {code}. Tap the button to join."),
                },
                match lang {
                    Lang::Uz => "🃏 Stolga qo‘shilish",
                    Lang::Ru => "🃏 За стол",
                    Lang::En => "🃏 Join the table",
                },
            ),
            (None, Some(_), _) => match lang {
                Lang::Uz => (
                    "Sizni turnirga taklif qilishdi! Qatnashish uchun tugmani bosing.".to_string(),
                    "🏆 Turnirni ochish",
                ),
                Lang::Ru => {
                    ("Вас пригласили на турнир! Нажмите кнопку, чтобы участвовать.".to_string(), "🏆 Открыть турнир")
                }
                Lang::En => (
                    "You are invited to a tournament! Tap the button to take part.".to_string(),
                    "🏆 Open the tournament",
                ),
            },
            (None, None, _) if link.battle => {
                let (general, pick, button) = match lang {
                    Lang::Uz => (
                        "⚔️ Viloyatlar jangi!\n\nBura yoki Durakda onlayn yutsangiz, viloyatingizga 1 ochko. G‘olib viloyat o‘yinchilari sovrin oladi.",
                        "👇 Viloyatingizni tanlang",
                        "⚔️ Jangga kirish",
                    ),
                    Lang::Ru => (
                        "⚔️ Битва областей!\n\nПобеда онлайн в Буре или Дураке даёт вашей области 1 очко. Игроки области-победителя получат призы.",
                        "👇 Выберите свою область",
                        "⚔️ В бой",
                    ),
                    Lang::En => (
                        "⚔️ Battle of regions!\n\nWin online at Bura or Durak and your region gets 1 point. Players of the winning region get prizes.",
                        "👇 Pick your region",
                        "⚔️ Join the battle",
                    ),
                };
                // Baza kechiksa sovrinlari yozilmagan umumiy matn ketadi.
                (format!("{}\n\n{pick}", jang.as_deref().unwrap_or(general)), button)
            }
            (None, None, Some(_)) => {
                let hi = friend_text(lang, &name);
                (jang.map_or_else(|| hi.clone(), |m| format!("{hi}\n\n{m}")), play)
            }
            (None, None, None) => {
                let (hi, about) = match lang {
                    Lang::Uz => (
                        format!("Salom{}! KartaXona’ga xush kelibsiz.", comma(&name)),
                        "Bura va Durak shu yerda, Telegram ichida. Bot bilan mashq qiling yoki do‘stlaringizni stolga chaqiring.",
                    ),
                    Lang::Ru => (
                        format!("Привет{}! Добро пожаловать в KartaXona.", comma(&name)),
                        "Бура и Дурак прямо в Telegram. Тренируйтесь с ботом или зовите друзей за стол.",
                    ),
                    Lang::En => (
                        format!("Hi{}! Welcome to KartaXona.", comma(&name)),
                        "Bura and Durak right inside Telegram. Practise with a bot or invite friends to your table.",
                    ),
                };
                (format!("{hi}\n\n{}", jang.as_deref().unwrap_or(about)), play)
            }
        },
        "/rules" => (rules_text(lang), play),
        "/help" => (
            match lang {
                Lang::Uz => "Qanday o‘ynaladi:\n1. «O‘ynash» tugmasini bosing.\n2. Bura yoki Durakni tanlang.\n3. «Bot bilan» — tekin mashq. «Onlayn» — tirik raqiblar. «Do‘st bilan» — stol ochib, do‘stingizni chaqiring.\n\nKartani bosib tanlaysiz va stolga surasiz (yoki stol o‘rtasini bosasiz).",
                Lang::Ru => "Как играть:\n1. Нажмите «Играть».\n2. Выберите Буру или Дурака.\n3. «С ботом» — бесплатная тренировка. «Онлайн» — живые соперники. «С другом» — откройте стол и позовите друга.\n\nНажмите карту, чтобы выбрать, и перетащите на стол (или нажмите на середину стола).",
                Lang::En => "How to play:\n1. Tap «Play».\n2. Choose Bura or Durak.\n3. «Play a bot» is free practice. «Online» finds live players. «With a friend» opens a table for you two.\n\nTap cards to select them, then drag them to the table (or tap the middle of the table).",
            }
            .to_string(),
            play,
        ),
        _ => (
            match lang {
                Lang::Uz => "O‘yinni ochish uchun tugmani bosing.",
                Lang::Ru => "Нажмите кнопку, чтобы открыть игру.",
                Lang::En => "Tap the button to open the game.",
            }
            .to_string(),
            play,
        ),
    };
    let reply_to = group.then_some(msg.message_id).filter(|&id| id > 0);
    Some(Reply { chat_id: msg.chat.id, text, button: button.to_string(), link, reply_to })
}

/// `/top` so'rovi: haftaning eng kuchlilari kimga va qayerga yuboriladi.
#[derive(Debug, PartialEq, Eq)]
pub struct TopAsk {
    pub chat_id: i64,
    pub from: i64,
    pub lang: Lang,
    pub reply_to: Option<i64>,
}

/// `/top` buyrug'i (guruhda boshqa botga atalgani hisobga olinmaydi).
pub fn wants_top(update: &Update, bot: Option<&str>) -> Option<TopAsk> {
    wants(update, bot, &["/top"])
}

/// Shaxsiy chatdagi oddiy `/start` (taklif, stol yoki turnir havolasisiz).
pub fn wants_start(update: &Update) -> Option<TopAsk> {
    let msg = update.message.as_ref()?;
    let (cmd, arg) = first_word(msg.text.as_deref()?);
    let plain = msg.chat.kind == "private" && cmd.eq_ignore_ascii_case("/start");
    let from = msg.from.as_ref()?;
    (plain && !arg.eq_ignore_ascii_case("help") && parse_start(arg) == Start::default()).then(|| TopAsk {
        chat_id: msg.chat.id,
        from: from.id,
        lang: Lang::from_code(from.language_code.as_deref()),
        reply_to: None,
    })
}

/// Shaxsiy chatdagi har qanday `/start` (havolali ham): salomda jang ham aytiladi.
pub fn greets(update: &Update) -> bool {
    update.message.as_ref().is_some_and(|m| {
        m.chat.kind == "private" && first_word(m.text.as_deref().unwrap_or("")).0.eq_ignore_ascii_case("/start")
    })
}

/// Reklama havolasi (`/start k_KOD`) bilan kelgan odam: kod va uning raqami.
pub fn ad_visit(update: &Update) -> Option<(String, i64)> {
    let msg = update.message.as_ref()?;
    let (cmd, arg) = first_word(msg.text.as_deref()?);
    let start = msg.chat.kind == "private" && cmd.eq_ignore_ascii_case("/start");
    Some((crate::sources::source_code(arg).filter(|_| start)?, msg.from.as_ref()?.id))
}

/// Oltin a'zolik taklifi: nima beradi, sharti va nechta do'st yig'ilgani. `days` — a'zolikning qolgan kuni.
fn gold_offer(lang: Lang, count: i64, days: u64) -> String {
    let dots = gold_dots(count);
    let have = match lang {
        _ if days == 0 => String::new(),
        Lang::Uz => format!(" (yana {days} kun bor)"),
        Lang::Ru => format!(" (осталось дней: {days})"),
        Lang::En => format!(" (days left: {days})"),
    };
    match lang {
        Lang::Uz => format!(
            "👑 Oltin a’zolik — {GOLD_DAYS} kun, bepul{have}\n\
             {GOLD_EVERY} ta do‘stingiz havolangiz bilan ilk bor kirib, {REF_GOAL} tadan o‘yin o‘ynasin:\n\
             ✨ yuzingiz oltin ramkada\n🎁 kunlik sovg‘a ×{GOLD_DAILY}\n🤝 har do‘st uchun ikkalangizga {} tanga\n\n{dots}",
            thousands(REF_REWARD)
        ),
        Lang::Ru => format!(
            "👑 Золотой статус — {GOLD_DAYS} дней, бесплатно{have}\n\
             Пусть {GOLD_EVERY} друзей впервые зайдут по вашей ссылке и сыграют по {REF_GOAL} партии:\n\
             ✨ ваше фото в золотой рамке\n🎁 ежедневный подарок ×{GOLD_DAILY}\n🤝 за каждого друга вам обоим по {} монет\n\n{dots}",
            thousands(REF_REWARD)
        ),
        Lang::En => format!(
            "👑 Gold membership — {GOLD_DAYS} days, free{have}\n\
             Get {GOLD_EVERY} friends to join for the first time with your link and play {REF_GOAL} games each:\n\
             ✨ your photo in a golden frame\n🎁 daily gift ×{GOLD_DAILY}\n🤝 {} coins for both of you per friend\n\n{dots}",
            thousands(REF_REWARD)
        ),
    }
}

/// `/viloyat` buyrug'i: viloyatlar jangi jadvali.
pub fn wants_battle(update: &Update, bot: Option<&str>) -> Option<TopAsk> {
    wants(update, bot, &["/viloyat", "/viloyatlar"])
}

pub(crate) fn wants(update: &Update, bot: Option<&str>, names: &[&str]) -> Option<TopAsk> {
    let msg = update.message.as_ref()?;
    let group = match msg.chat.kind.as_str() {
        "private" => false,
        "group" | "supergroup" => true,
        _ => return None,
    };
    let (cmd, _) = first_word(msg.text.as_deref()?);
    let (name, target) = cmd.split_once('@').unwrap_or((cmd, ""));
    let ours = target.is_empty() || bot.is_some_and(|b| b.eq_ignore_ascii_case(target));
    let from = msg.from.as_ref()?;
    (ours && names.iter().any(|n| name.eq_ignore_ascii_case(n))).then(|| TopAsk {
        chat_id: msg.chat.id,
        from: from.id,
        lang: Lang::from_code(from.language_code.as_deref()),
        reply_to: group.then_some(msg.message_id).filter(|&id| id > 0),
    })
}

/// Bot xabaridagi ism: qisqa va zararsiz. Ism ichidagi `@nom`, `#teg` yoki sayt manzili
/// bizning xabarda bosiladigan havolaga aylanib qolmasin (reklama uchun ism qo'yib oladiganlar
/// bor), yozuv yo'nalishini o'zgartiradigan belgilar esa matnni buzmasin. Bo'sh chiqishi mumkin.
pub(crate) fn plain_name(name: &str, max: usize) -> String {
    let clean: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '@' | '#' | '$' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| if matches!(c, '.' | '/' | '\\' | ':') { ' ' } else { c })
        .collect();
    let short: String = clean.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect();
    short.trim_end().to_string()
}

/// `/top` javobi: birinchi uchtalik medal bilan, oxirida so'ragan odamning o'rni.
fn top_text(lang: Lang, top: &WeekTop) -> String {
    if top.rows.is_empty() {
        return match lang {
            Lang::Uz => "🏆 Yangi hafta boshlandi, ro‘yxat hali bo‘sh. Birinchi bo‘ling!",
            Lang::Ru => "🏆 Началась новая неделя, список пока пуст. Будьте первыми!",
            Lang::En => "🏆 A new week has started and the list is empty. Be the first!",
        }
        .to_string();
    }
    let mut out = String::from(match lang {
        Lang::Uz => "🏆 Hafta kuchlilari\n\n",
        Lang::Ru => "🏆 Лучшие за неделю\n\n",
        Lang::En => "🏆 Best of the week\n\n",
    });
    for (i, (name, points)) in top.rows.iter().enumerate() {
        let place = ["🥇", "🥈", "🥉"].get(i).map_or_else(|| format!("{}.", i + 1), |m| m.to_string());
        let name = Some(plain_name(name, 20)).filter(|n| !n.is_empty()).unwrap_or_else(|| "…".into());
        out.push_str(&format!("{place} {name} — {points}\n"));
    }
    out.push_str(&match (lang, top.me) {
        (Lang::Uz, Some((place, points))) => format!("\n👤 Siz: {place}-o‘rin, {points} ochko"),
        (Lang::Ru, Some((place, points))) => format!("\n👤 Вы: {place}-е место, очков: {points}"),
        (Lang::En, Some((place, points))) => format!("\n👤 You: place {place}, {points} points"),
        (Lang::Uz, None) => "\n👤 Siz hali ro‘yxatda yo‘qsiz: bitta g‘alaba kifoya!".into(),
        (Lang::Ru, None) => "\n👤 Вас пока нет в списке: хватит одной победы!".into(),
        (Lang::En, None) => "\n👤 You are not on the list yet: one win is enough!".into(),
    });
    out.push_str(match lang {
        Lang::Uz => "\n\nOdamlar bilan g‘alaba 3 ochko, bot bilan 1. Dushanba kuni hammasi noldan.",
        Lang::Ru => "\n\nПобеда над людьми — 3 очка, над ботом — 1. В понедельник всё с нуля.",
        Lang::En => "\n\nA win over people is 3 points, over a bot 1. Everything resets on Monday.",
    });
    out
}

/// Do'st havolasi bilan kelgan odamga birinchi xabar.
fn friend_text(lang: Lang, name: &str) -> String {
    let (hi, gift) = (comma(name), thousands(crate::bank::WELCOME_BONUS));
    let (first, rest) = (thousands(REF_FIRST), thousands(REF_REWARD - REF_FIRST));
    match lang {
        Lang::Uz => format!(
            "Salom{hi}! Do‘stingiz sizni KartaXona’ga chaqirdi: Bura va Durak to‘g‘ridan-to‘g‘ri Telegram ichida.\n\n\
             🎁 Kirganingizga {gift} tanga\n🤝 Birinchi o‘yindan keyin ikkalangizga {first} tangadan, {REF_GOAL} ta o‘yindan keyin yana {rest} tangadan"
        ),
        Lang::Ru => format!(
            "Привет{hi}! Друг зовёт вас в KartaXona: Бура и Дурак прямо в Telegram.\n\n\
             🎁 За вход {gift} монет\n🤝 После первой партии каждому из вас по {first} монет, после {REF_GOAL} партий ещё по {rest}"
        ),
        Lang::En => format!(
            "Hi{hi}! A friend invites you to KartaXona: Bura and Durak right inside Telegram.\n\n\
             🎁 {gift} coins for joining\n🤝 {first} coins for both of you after your first game, {rest} more after {REF_GOAL} games"
        ),
    }
}

/// Salomdagi jang qismi: ochko qanday olinadi, sovrin va qolgan vaqt. Jang ketmayotgan bo'lsa `None`.
fn battle_lines(lang: Lang, battle: BattleNow) -> Option<String> {
    let BattleNow::On { days, top_prize, all_prize } = battle else { return None };
    let prizes = prize_lines(lang, top_prize, all_prize);
    Some(match lang {
        Lang::Uz => format!(
            "⚔️ Viloyatlar jangi!\n\
             Bura yoki Durakda onlayn yutsangiz, viloyatingizga 1 ochko.\n\n{prizes}\n\
             ⏳ {days} kun qoldi. Tanga faqat o‘yin uchun."
        ),
        Lang::Ru => format!(
            "⚔️ Битва областей!\n\
             Победа онлайн в Буре или Дураке даёт вашей области 1 очко.\n\n{prizes}\n\
             ⏳ Осталось дней: {days}. Монеты только для игры."
        ),
        Lang::En => format!(
            "⚔️ Battle of regions!\n\
             Win online at Bura or Durak and your region gets 1 point.\n\n{prizes}\n\
             ⏳ Days left: {days}. Coins are for the game only."
        ),
    })
}

/// To'liq qoidalar (Mini App'dagi «Qoidalar» bilan bir xil matn).
fn rules_text(lang: Lang) -> String {
    match lang {
        Lang::Uz => "📜 Bura\n\n36 karta, har kimga 4 tadan. Kozir — ochilgan karta, u dastaning ostida turadi.\n\nYuruvchi 1–4 ta bir mastli karta tashlaydi. Qolganlar shuncha karta bilan javob beradi: hammasini yopsa yurish ularniki, yopolmasa kartalarni yopiq yoki ochiq tashlaydi.\n\nKartalar kuchi: 6, 7, 8, 9, J, Q, K, 10, A. Ochko: A — 11, 10 — 10, K — 4, Q — 3, J — 2. Jami 120.\n\nTarqatish oxirida kam ochko jarima beradi. 2 kishida: 0 ochko — 6, 1–30 — 4, 31–59 — 2 jarima. 3–4 kishida chegaralar 20 va 39. 60:60 durangda jarima yo‘q, keyingi yutqazganga +4. 2 kishida chegaraga yetgan yutqazadi. 3–4 kishida kimdir chegaraga yetishi bilan o‘yin tugaydi: qolganlar kam jarimasiga (teng bo‘lsa oxirgi tarqatishdagi ochkosiga) qarab o‘rin oladi, bank 60/40 (4 kishida 50/30/20) bo‘linadi. 4 kishida sheriklik 2×2 ham bor: qarama-qarshi o‘tirganlar bir juft, ochkolari qo‘shiladi.\n\nKombinatsiyalar bilan navbatsiz yurish mumkin: Bura (to‘rtta kozir), Molodka (kozir bo‘lmagan bir mastdan to‘rt karta), Moskva (kozir tuzi bilan uchta tuz), tuz va o‘nliklar (to‘rttalasi A yoki 10). Kombinatsiya chiqqanda hamma ogohlantiriladi va kartalar 2 soniyadan keyin o‘zi yuriladi.\n\n📜 Durak\n\n36 karta, har kimga 6 tadan. Kozir — dastaning ostidagi ochiq karta.\n\nHujumchi bir yoki bir xil qiymatli bir nechta karta qo‘yadi. Himoyachi har birini o‘sha mastdagi kattaroq karta yoki kozir bilan yopadi, yopolmasa hammasini oladi.\n\nBoshqalar stolda bor qiymatdagi kartalarni qo‘shishi mumkin. Birinchi hujumda 5 tagacha, keyin 6 tagacha.\n\nHamma yopilsa «Bito»: kartalar chiqadi va himoyachi hujum qiladi. Dasta tugagach kartasi tugagan o‘yinchi chiqadi. Oxirida kartasi qolgan — durak.",
        Lang::Ru => "📜 Бура\n\n36 карт, каждому по 4. Козырь — открытая карта под колодой.\n\nХодящий кладёт 1–4 карты одной масти. Остальные отвечают тем же числом карт: побил все — ход его, не побил — сбрасывает.\n\nСтаршинство: 6, 7, 8, 9, J (валет), Q (дама), K (король), 10, A (туз). Очки: A — 11, 10 — 10, K — 4, Q — 3, J — 2. Всего 120.\n\nВ конце раздачи малое число очков даёт штраф. Вдвоём: 0 очков — 6, 1–30 — 4, 31–59 — 2. Втроём и вчетвером границы 20 и 39. При 60:60 штрафа нет, следующему проигравшему +4. Вдвоём достигший лимита проигрывает. Втроём и вчетвером игра заканчивается, как только кто-то достиг лимита: остальные получают места по меньшему штрафу (при равенстве — по очкам последней раздачи), банк делится 60/40 (вчетвером 50/30/20). Вчетвером есть и игра парами 2×2: сидящие напротив — партнёры, их очки складываются.\n\nС комбинацией можно ходить вне очереди: Бура (четыре козыря), Молодка (четыре карты одной некозырной масти), Москва (три туза с козырным), тузы и десятки (все четыре — A или 10). Всех предупреждают, и через 2 секунды карты ходят сами.\n\n📜 Дурак\n\n36 карт, каждому по 6. Козырь — открытая карта под колодой.\n\nАтакующий кладёт карту или несколько одного достоинства. Защитник бьёт каждую старшей картой той же масти или козырем, иначе забирает все.\n\nОстальные подкидывают карты достоинств, что есть на столе. В первом ходе до 5, потом до 6.\n\nЕсли всё побито — «Бито», и защитник атакует. Когда колода кончилась, вышедший без карт выбывает. Последний с картами — дурак.",
        Lang::En => "📜 Bura\n\n36 cards, 4 each. Trump is the face-up card under the deck.\n\nThe leader plays 1–4 cards of one suit. Others answer with as many cards: beat them all and the trick is yours, otherwise discard.\n\nRank: 6, 7, 8, 9, J, Q, K, 10, A. Points: A 11, 10 10, K 4, Q 3, J 2. 120 in total.\n\nLow points at the end of a deal give penalties. Two players: 0 points — 6, 1–30 — 4, 31–59 — 2. With 3–4 players the bounds are 20 and 39. A 60:60 draw gives no penalty but adds 4 to the next loser. With two players, reaching the limit loses. With 3–4 players the game ends as soon as someone reaches the limit: the others are ranked by fewer penalties (ties by last-deal points) and the pot is split 60/40 (50/30/20 with four). Four players can also play 2×2 teams: partners sit opposite and their points add up.\n\nWith a combination you may lead out of turn: Bura (four trumps), Molodka (four cards of one non-trump suit), Moskva (three aces with the trump ace), aces and tens (all four are A or 10). Everyone is warned and the cards are played automatically after 2 seconds.\n\n📜 Durak\n\n36 cards, 6 each. Trump is the face-up card under the deck.\n\nThe attacker plays one card or several of the same rank. The defender beats each with a higher card of the suit or a trump, otherwise takes them all.\n\nOthers may throw in ranks already on the table: up to 5 in the first attack, then up to 6.\n\nWhen everything is beaten it is «Done» and the defender attacks next. Once the deck is gone, players without cards are out. The last one holding cards is the durak.",
    }
    .to_string()
}

fn comma(name: &str) -> String {
    if name.is_empty() {
        String::new()
    } else {
        format!(", {name}")
    }
}

/// Webhook so'rovini tekshirish uchun maxfiy satr. Tokendan hosil qilinadi,
/// shuning uchun alohida sozlama kerak emas, token almashsa u ham almashadi.
pub fn webhook_secret(token: &str) -> String {
    let digest = Sha256::digest(format!("kartaxona-webhook:{token}").as_bytes());
    hex::encode(&digest[..20])
}

/// Vaqtga bog'liq bo'lmagan taqqoslash.
pub fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatInfo {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub username: Option<String>,
    pub invite_link: Option<String>,
}

/// Admin kiritgan manzildan chat: `@nom`, `t.me/nom`, `https://t.me/nom`
/// yoki `-100…` raqami. Yopiq taklif havolasi (`t.me/+…`) bo'yicha
/// chatni topib bo'lmaydi: uning raqami kerak.
pub fn chat_ref(input: &str) -> Option<Value> {
    let s = input.trim();
    if let Ok(id) = s.parse::<i64>() {
        return Some(json!(id));
    }
    let s = s.trim_start_matches("https://").trim_start_matches("http://");
    let s = s.strip_prefix("t.me/").or_else(|| s.strip_prefix("telegram.me/")).unwrap_or(s);
    let name = s.trim_start_matches('@').trim_end_matches('/');
    let ok = (4..=32).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && name.as_bytes()[0].is_ascii_alphabetic();
    ok.then(|| json!(format!("@{name}")))
}

/// Oddiy so'rov: javob shuncha kutiladi.
const PATIENCE: Duration = Duration::from_secs(15);
/// Odam javobni kutib turgan so'rov. Ulanish jim o'lib qolgan bo'lsa birinchi urinish bekorga kutadi,
/// shuning uchun u qisqa, keyin yangi ulanish bilan yana bir marta so'raladi.
const QUICK: Duration = Duration::from_millis(2500);
const AGAIN: Duration = Duration::from_secs(4);
/// Taklif xabari: ilova 5 soniya kutadi, keyin oddiy havolani ulashadi. Rasmlisi chiqmasa rasmsizi ham ulgursin.
const WITH_PHOTO: Duration = Duration::from_millis(3200);
const PLAIN: Duration = Duration::from_millis(1500);

/// So'rov nega bajarilmadi.
pub(crate) enum Fail {
    /// Telegram'ga yetib ham bormadi.
    Unsent(String),
    /// Yuborildi, javob kelmadi: bajarilgan-bajarilmagani noma'lum.
    Silent(String),
    /// Telegram rad etdi.
    Refused(String),
}

impl Fail {
    pub(crate) fn text(self) -> String {
        let (Fail::Unsent(s) | Fail::Silent(s) | Fail::Refused(s)) = self;
        s
    }
}

pub struct Telegram {
    config: TelegramConfig,
    http: reqwest::Client,
    /// Har so'rovga yangi ulanish ochadi: qayta urinish yana o'lik ulanishga tushib qolmaydi.
    fresh: reqwest::Client,
    secret: String,
    username: RwLock<Option<String>>,
    /// Har guruhdagi oxirgi kutib olish xabari: yangisi chiqqach eskisi o'chiriladi,
    /// guruh bir xil xabarlar bilan to'lib ketmasin.
    welcomes: Mutex<HashMap<i64, Vec<(i64, std::time::Instant)>>>,
    /// Kim qaysi guruhda qachon kutib olingani.
    greeted: Mutex<HashMap<(i64, i64), std::time::Instant>>,
    /// Guruhda `/top` va `/viloyat` oxirgi marta qachon javob olgani: ketma-ket bosilsa bir marta yetadi.
    tops: Mutex<HashMap<(i64, &'static str), std::time::Instant>>,
}

const TOP_EVERY: Duration = Duration::from_secs(20);

impl Telegram {
    pub fn new(config: TelegramConfig) -> Arc<Telegram> {
        let http = || {
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(4))
                // Uzoq bo'sh turgan ulanish yo'lda jim uzilib qoladi: undan foydalanilmaydi.
                .pool_idle_timeout(Duration::from_secs(20))
        };
        Arc::new(Telegram {
            secret: webhook_secret(&config.token),
            config,
            http: http().build().expect("HTTP mijoz"),
            fresh: http().pool_max_idle_per_host(0).build().expect("HTTP mijoz"),
            username: RwLock::new(None),
            welcomes: Mutex::default(),
            greeted: Mutex::default(),
            tops: Mutex::default(),
        })
    }

    pub fn secret(&self) -> &str {
        &self.secret
    }

    pub fn username(&self) -> Option<String> {
        self.username.read().expect("qulf").clone()
    }

    pub fn mini_app(&self) -> Option<String> {
        self.config.mini_app.clone()
    }

    /// Mini App sahifasi manzili (`web_app` tugmasi). Bunday tugmada Telegram `start_param`
    /// bermaydi, shuning uchun stol, turnir va taklif qilgan manzilning o'zida ketadi.
    pub fn app_url(&self, link: &Start) -> String {
        let base = self.config.public_url.trim_end_matches('/');
        let mut q = Vec::new();
        q.extend(link.join.as_ref().map(|c| format!("join={c}")));
        q.extend(link.tour.as_ref().map(|t| format!("tour={t}")));
        q.extend(link.inviter.map(|id| format!("ref={id}")));
        q.extend(link.friends.then(|| "go=friends".to_string()));
        q.extend(link.battle.then(|| "go=viloyat".to_string()));
        q.extend(link.online.then(|| "go=onlayn".to_string()));
        q.extend(build_tag().map(|v| format!("v={v}")));
        if q.is_empty() {
            format!("{base}/")
        } else {
            format!("{base}/?{}", q.join("&"))
        }
    }

    /// Shaxsiy xabar va Mini App tugmasi.
    pub async fn send_app_message(&self, chat_id: i64, text: &str, button: &str, link: &Start) -> Result<(), String> {
        let body = json!({
            "chat_id": chat_id,
            "text": text,
            "reply_markup": {"inline_keyboard": [[{"text": button, "web_app": {"url": self.app_url(link)}}]]},
        });
        self.call("sendMessage", body).await.map(|_| ())
    }

    pub(crate) async fn proxy_raw(
        &self,
        method: &str,
        content_type: &str,
        body: axum::body::Bytes,
    ) -> Result<(axum::http::StatusCode, Value), ()> {
        let url = format!("{}/bot{}/{method}", self.config.api_base.trim_end_matches('/'), self.config.token);
        let response = self
            .http
            .post(url)
            .timeout(Duration::from_secs(20))
            .header("content-type", content_type)
            .body(body)
            .send()
            .await
            .map_err(|_| ())?;
        let status = response.status();
        let value = response.json::<Value>().await.map_err(|_| ())?;
        Ok((status, value))
    }

    async fn request(&self, http: &reqwest::Client, method: &str, body: &Value, wait: Duration) -> Result<Value, Fail> {
        let url = format!("{}/bot{}/{method}", self.config.api_base.trim_end_matches('/'), self.config.token);
        let lost = |e: reqwest::Error| {
            let unsent = e.is_connect();
            // Manzilda token bor: xato matniga tushmasin.
            let text = format!("{method}: {}", e.without_url());
            if unsent {
                Fail::Unsent(text)
            } else {
                Fail::Silent(text)
            }
        };
        let resp = http.post(url).timeout(wait).json(body).send().await.map_err(lost)?;
        let value: Value = resp.json().await.map_err(lost)?;
        if value.get("ok").and_then(Value::as_bool) == Some(true) {
            Ok(value.get("result").cloned().unwrap_or(Value::Null))
        } else {
            let why = value.get("description").and_then(Value::as_str).unwrap_or("noma'lum xato");
            Err(Fail::Refused(format!("{method}: {why}")))
        }
    }

    /// Xabar yuborish va sozlash. Faqat Telegram'ga yetib bormagan so'rov takrorlanadi: xabar ikki marta ketmaydi.
    pub(crate) async fn call(&self, method: &str, body: Value) -> Result<Value, String> {
        self.try_call(method, &body).await.map_err(Fail::text)
    }

    /// `call`, lekin nega bajarilmagani ham bilinadi.
    pub(crate) async fn try_call(&self, method: &str, body: &Value) -> Result<Value, Fail> {
        match self.request(&self.http, method, body, PATIENCE).await {
            Err(Fail::Unsent(_)) => self.request(&self.fresh, method, body, PATIENCE).await,
            done => done,
        }
    }

    /// Odam javobini kutib turgan savol (hech narsani o'zgartirmaydi, takrorlash bezarar).
    pub(crate) async fn ask(&self, method: &str, body: Value) -> Result<Value, String> {
        match self.request(&self.http, method, &body, QUICK).await {
            Err(Fail::Unsent(_) | Fail::Silent(_)) => self.request(&self.fresh, method, &body, AGAIN).await,
            done => done,
        }
        .map_err(Fail::text)
    }

    /// Bot raqami: tokenning ikki nuqtagacha qismi.
    pub fn bot_id(&self) -> Option<i64> {
        self.config.token.split(':').next()?.parse().ok()
    }

    /// Chat ma'lumoti (kanal yoki guruh).
    pub async fn get_chat(&self, chat: Value) -> Result<ChatInfo, String> {
        let v = self.ask("getChat", json!({ "chat_id": chat })).await?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        Ok(ChatInfo {
            id: v.get("id").and_then(Value::as_i64).ok_or("getChat: id yo'q")?,
            kind: s("type").unwrap_or_default(),
            title: s("title").unwrap_or_default(),
            username: s("username"),
            invite_link: s("invite_link"),
        })
    }

    /// Foydalanuvchi chatda a'zomi.
    pub async fn is_member(&self, chat_id: i64, user_id: i64) -> Result<bool, String> {
        Ok(self.membership(chat_id, user_id).await?.unwrap_or(false))
    }

    /// Bot shu odamga yoza oladimi (START bosgan va botni to'xtatmagan). Odamga hech narsa yuborilmaydi:
    /// faqat «yozyapti…» belgisi so'raladi, yozib bo'lmaydigan odamga Telegram uni ham rad etadi.
    pub async fn can_write(&self, user_id: i64) -> Result<bool, String> {
        match self.ask("sendChatAction", json!({"chat_id": user_id, "action": "typing"})).await {
            Err(e) if cannot_write(&e) => Ok(false),
            answer => answer.map(|_| true),
        }
    }

    /// Chatga a'zomi. `None`: Telegram bu odamni botga hali «tanishtirmagan» (do'stining havolasi bilan
    /// to'g'ri stolga kirgan, botga yozmagan va guruhda ko'rinmagan), odatda bu a'zo emasligini bildiradi.
    pub async fn membership(&self, chat_id: i64, user_id: i64) -> Result<Option<bool>, String> {
        let v = match self.ask("getChatMember", json!({ "chat_id": chat_id, "user_id": user_id })).await {
            Err(e)
                if ["PARTICIPANT_ID_INVALID", "user not found", "member not found"].iter().any(|w| e.contains(w)) =>
            {
                return Ok(None);
            }
            answer => answer?,
        };
        Ok(Some(match v.get("status").and_then(Value::as_str) {
            Some("creator" | "administrator" | "member") => true,
            Some("restricted") => v.get("is_member").and_then(Value::as_bool).unwrap_or(false),
            _ => false,
        }))
    }

    /// Odamning shu chatdagi holati va hozirgi ismi.
    pub(crate) async fn member(&self, chat_id: i64, user_id: i64) -> Result<Member, String> {
        let v = self.ask("getChatMember", json!({ "chat_id": chat_id, "user_id": user_id })).await?;
        serde_json::from_value(v).map_err(|e| format!("getChatMember: {e}"))
    }

    async fn bot_status(&self, chat_id: i64) -> Result<String, String> {
        let me = self.bot_id().ok_or("bot raqami noma'lum")?;
        let v = self.ask("getChatMember", json!({ "chat_id": chat_id, "user_id": me })).await?;
        Ok(v.get("status").and_then(Value::as_str).unwrap_or("").to_string())
    }

    /// Admin kiritgan kanal yoki guruhni tekshirish: bot u yerda bo'lishi
    /// (kanalda admin) va havola bo'lishi kerak.
    pub async fn verify_channel(&self, input: &str, reward: i64) -> Result<NewChannel, String> {
        let chat = chat_ref(input).ok_or("Manzil noto'g'ri. @nom, t.me/nom yoki -100… raqamini yozing")?;
        let info = self.get_chat(chat).await.map_err(|_| "Kanal yoki guruh topilmadi. Avval botni u yerga qo'shing")?;
        if !matches!(info.kind.as_str(), "channel" | "group" | "supergroup") {
            return Err("Bu kanal yoki guruh emas".into());
        }
        let status = self.bot_status(info.id).await.map_err(|_| "Bot a'zoligini tekshirib bo'lmadi")?;
        let ok = match info.kind.as_str() {
            "channel" => status == "administrator",
            _ => matches!(status.as_str(), "administrator" | "member"),
        };
        if !ok {
            return Err(if info.kind == "channel" {
                "Botni kanalga admin qilib qo'shing: obunani faqat shunda tekshira oladi".into()
            } else {
                "Botni guruhga qo'shing".into()
            });
        }
        let link = match (&info.username, &info.invite_link) {
            (Some(u), _) => format!("https://t.me/{u}"),
            (None, Some(l)) => l.clone(),
            (None, None) => {
                let v = self.call("exportChatInviteLink", json!({ "chat_id": info.id })).await;
                v.ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .ok_or("Yopiq chat uchun havola yo'q: botga taklif havolasi yaratish huquqini bering")?
            }
        };
        Ok(NewChannel { chat_id: info.id, kind: info.kind, title: info.title, username: info.username, link, reward })
    }

    /// Ishga tushganda: bot nomini olish, webhook, buyruqlar va menyu tugmasi.
    pub async fn setup(&self) -> Result<(), String> {
        let me = self.call("getMe", json!({})).await?;
        let username = me.get("username").and_then(Value::as_str).map(str::to_string);
        *self.username.write().expect("qulf") = username.clone();
        let base = self.config.public_url.trim_end_matches('/');
        self.call(
            "setWebhook",
            json!({
                "url": format!("{base}/telegram/webhook"),
                "secret_token": self.secret,
                "allowed_updates": if crate::mafia_bridge::MafiaBridge::from_env().is_some() {
                    json!(["message", "chat_member", "callback_query", "pre_checkout_query"])
                } else { json!(["message", "chat_member", "callback_query"]) },
                "max_connections": 20,
            }),
        )
        .await?;
        for (lang, start, top, battle, help) in [
            (None, "O‘yinni ochish", "Hafta kuchlilari", "Viloyatlar jangi", "Qanday o‘ynaladi"),
            // Oldin shu tillarga alohida qo'yilgan ro'yxatlar ham o'zbekcha bo'ladi.
            (Some("ru"), "O‘yinni ochish", "Hafta kuchlilari", "Viloyatlar jangi", "Qanday o‘ynaladi"),
            (Some("en"), "O‘yinni ochish", "Hafta kuchlilari", "Viloyatlar jangi", "Qanday o‘ynaladi"),
        ] {
            let mut body = json!({"commands": [
                {"command": "start", "description": start},
                {"command": "top", "description": top},
                {"command": "viloyat", "description": battle},
                {"command": "help", "description": help},
            ]});
            if let Some(l) = lang {
                body["language_code"] = json!(l);
            }
            if crate::mafia_bridge::MafiaBridge::from_env().is_some() {
                crate::mafia_bridge::commands(&mut body);
            }
            self.call("setMyCommands", body).await?;
        }
        // Guruhlarda birinchi o'rinda stol ochish turadi.
        for (lang, open, top, battle, help) in [
            (None, "Stol ochish", "Hafta kuchlilari", "Viloyatlar jangi", "Qanday o‘ynaladi"),
            (Some("ru"), "Stol ochish", "Hafta kuchlilari", "Viloyatlar jangi", "Qanday o‘ynaladi"),
            (Some("en"), "Stol ochish", "Hafta kuchlilari", "Viloyatlar jangi", "Qanday o‘ynaladi"),
        ] {
            let mut body = json!({"scope": {"type": "all_group_chats"}, "commands": [
                {"command": "oyna", "description": open},
                {"command": "top", "description": top},
                {"command": "viloyat", "description": battle},
                {"command": "help", "description": help},
            ]});
            if let Some(l) = lang {
                body["language_code"] = json!(l);
            }
            if crate::mafia_bridge::MafiaBridge::from_env().is_some() {
                crate::mafia_bridge::commands(&mut body);
            }
            self.call("setMyCommands", body).await?;
        }
        self.call(
            "setChatMenuButton",
            json!({"menu_button": {"type": "web_app", "text": "KartaXona", "web_app": {"url": self.app_url(&Start::default())}}}),
        )
        .await?;
        tracing::info!(bot = username.as_deref().unwrap_or("?"), "Telegram bot sozlandi");
        Ok(())
    }

    /// Bir necha urinish bilan sozlash (tarmoq vaqtincha ishlamasa).
    pub async fn setup_with_retry(self: Arc<Self>) {
        for attempt in 1..=5u32 {
            match self.setup().await {
                Ok(()) => return,
                Err(e) => {
                    tracing::warn!(attempt, error = %e, "Telegram sozlanmadi");
                    tokio::time::sleep(Duration::from_secs(2u64.pow(attempt))).await;
                }
            }
        }
        tracing::error!("Telegram bot sozlanmadi: BOT_TOKEN va PUBLIC_URL ni tekshiring");
    }

    /// `/start` javobi: salom, o'yin tugmasi va do'st taklifi (hisobi jonli, bir bosishda ulashiladi).
    pub async fn send_start(&self, update: &Update, ask: &TopAsk, count: i64, days: u64, battle: BattleNow) {
        let bot = self.username();
        let Some(reply) = reply_for(update, bot.as_deref(), battle) else { return };
        let (invite, call) = match ask.lang {
            Lang::Uz => (
                "👥 Do‘stni chaqirish",
                "🃏 Kel, Bura yoki Durak o‘ynaymiz! To‘g‘ridan-to‘g‘ri Telegram ichida, bepul.",
            ),
            Lang::Ru => ("👥 Позвать друга", "🃏 Давай сыграем в Буру или Дурака! Прямо в Telegram, бесплатно."),
            Lang::En => ("👥 Invite a friend", "🃏 Let’s play Bura or Durak! Right inside Telegram, free."),
        };
        let mut rows = vec![json!([{"text": reply.button, "web_app": {"url": self.app_url(&reply.link)}}])];
        if let Some(bot) = bot.as_deref() {
            let link = self.link_url(bot, &Start { inviter: Some(ask.from), ..Start::default() });
            let url = format!("https://t.me/share/url?url={}&text={}", enc(&link), enc(call));
            rows.push(json!([{"text": invite, "url": url}]));
            let add = match ask.lang {
                Lang::Uz => "➕ Guruhga qo‘shish",
                Lang::Ru => "➕ Добавить в группу",
                Lang::En => "➕ Add to a group",
            };
            rows.push(json!([{"text": add, "url": format!("https://t.me/{bot}?startgroup=oyna")}]));
        }
        let body = json!({
            "chat_id": reply.chat_id,
            "text": format!("{}\n\n{}", reply.text, gold_offer(ask.lang, count, days)),
            "link_preview_options": {"is_disabled": true},
            "reply_markup": {"inline_keyboard": rows},
        });
        if let Err(e) = self.call("sendMessage", body).await {
            tracing::warn!(error = %e, "salom yuborilmadi");
        }
    }

    pub async fn handle(&self, update: Update, battle: BattleNow) {
        let bot = self.username();
        if let Some((chat, id)) = service_message(&update) {
            // Bot admin bo'lmasa o'chira olmaydi: yozuv qoladi, xato emas.
            let _ = self.call("deleteMessage", json!({"chat_id": chat, "message_id": id})).await;
        }
        let welcomes = welcome_for(&update);
        if !welcomes.is_empty() {
            for w in welcomes {
                self.welcome(bot.as_deref(), w).await;
            }
            return;
        }
        if let Some(reply) = reply_for(&update, bot.as_deref(), battle) {
            self.send_reply(reply, false).await;
        }
    }

    /// Guruhda ketma-ket so'ralsa jim turamiz: ro'yxat hozirgina chiqqan.
    fn just_sent(&self, ask: &TopAsk, what: &'static str) -> bool {
        if ask.reply_to.is_none() {
            return false;
        }
        let now = std::time::Instant::now();
        let mut last = self.tops.lock().expect("qulf");
        last.retain(|_, at| now.duration_since(*at) < TOP_EVERY);
        if last.contains_key(&(ask.chat_id, what)) {
            return true;
        }
        last.insert((ask.chat_id, what), now);
        false
    }

    /// `/viloyat` javobi: jadval va jang ekranini ochadigan tugma.
    pub async fn send_battle(&self, ask: TopAsk, view: Option<&crate::battle::BattleView>) {
        if self.just_sent(&ask, "viloyat") {
            return;
        }
        let button = match (ask.lang, view.is_some()) {
            (Lang::Uz, true) => "⚔️ Jangga kirish",
            (Lang::Ru, true) => "⚔️ В бой",
            (Lang::En, true) => "⚔️ Join the battle",
            (Lang::Uz, false) => "🃏 O‘ynash",
            (Lang::Ru, false) => "🃏 Играть",
            (Lang::En, false) => "🃏 Play",
        };
        let reply = Reply {
            chat_id: ask.chat_id,
            text: crate::battle::battle_text(ask.lang, view),
            button: button.into(),
            link: Start { battle: view.is_some(), ..Start::default() },
            reply_to: ask.reply_to,
        };
        self.send_reply(reply, true).await;
    }

    /// `/top` javobi.
    pub async fn send_top(&self, ask: TopAsk, top: &WeekTop) {
        if self.just_sent(&ask, "top") {
            return;
        }
        let button = match ask.lang {
            Lang::Uz => "🃏 O‘ynash",
            Lang::Ru => "🃏 Играть",
            Lang::En => "🃏 Play",
        };
        let reply = Reply {
            chat_id: ask.chat_id,
            text: top_text(ask.lang, top),
            button: button.into(),
            link: Start::default(),
            reply_to: ask.reply_to,
        };
        self.send_reply(reply, true).await;
    }

    /// Matn va bitta tugma. `title`: birinchi qator qalin.
    async fn send_reply(&self, reply: Reply, title: bool) {
        let bot = self.username();
        let button = match reply.reply_to {
            // Guruhda Mini App faqat havola orqali ochiladi: t.me/<bot>/<app>.
            Some(_) => {
                let Some(bot) = bot.as_deref() else { return };
                json!({"text": reply.button, "url": self.link_url(bot, &reply.link)})
            }
            None => json!({
                "text": reply.button,
                "web_app": {"url": self.app_url(&reply.link)},
            }),
        };
        let mut body = json!({
            "chat_id": reply.chat_id,
            "text": reply.text,
            "reply_markup": {"inline_keyboard": [[button]]},
        });
        if title {
            let len = reply.text.lines().next().unwrap_or("").encode_utf16().count();
            body["entities"] = json!([{"type": "bold", "offset": 0, "length": len}]);
        }
        if let Some(id) = reply.reply_to {
            body["reply_parameters"] = json!({"message_id": id, "allow_sending_without_reply": true});
        }
        if let Err(e) = self.call("sendMessage", body).await {
            tracing::warn!(error = %e, "javob yuborilmadi");
        }
    }

    /// Taklif xabarini tayyorlash (`savePreparedInlineMessage`): o'yinchi uni
    /// Mini App'dan istalgan chatga yuboradi, ostida stolni ochadigan tugma.
    /// Birinchi qator (sarlavha) qalin. Rasmli xabar chiqmasa oddiysi yuboriladi.
    pub async fn prepare_invite(&self, user_id: i64, invite: &Invite<'_>) -> Result<String, String> {
        let bot = self.username().ok_or("bot nomi hali olinmagan")?;
        let url = self.link_url(&bot, invite.link);
        let stamp =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let id = format!("{}_{stamp}", invite.link.payload().unwrap_or_default());
        let photo = invite.pic.map(|p| self.share_pic(p));
        const METHOD: &str = "savePreparedInlineMessage";
        let mut sent = None;
        if let Some(photo) = &photo {
            let body = invite_body(user_id, &id, invite, &url, Some(photo));
            match self.request(&self.http, METHOD, &body, WITH_PHOTO).await {
                Ok(v) => sent = Some(v),
                Err(e) => tracing::warn!(error = %e.text(), "rasmli taklif tayyorlanmadi, oddiysi yuboriladi"),
            }
        }
        let result = match sent {
            Some(v) => v,
            None => {
                let body = invite_body(user_id, &id, invite, &url, None);
                self.request(&self.fresh, METHOD, &body, PLAIN).await.map_err(Fail::text)?
            }
        };
        result.get("id").and_then(Value::as_str).map(str::to_string).ok_or_else(|| "javobda id yo'q".to_string())
    }

    /// Ulashish rasmining manzili.
    pub(crate) fn share_pic(&self, pic: &str) -> String {
        format!("{}/assets/share/{pic}.jpg?v={SHARE_ART}", self.config.public_url.trim_end_matches('/'))
    }

    /// `t.me` havolasi: Mini App qisqa nomi bo'lsa ilova darhol ochiladi, bo'lmasa bot chati.
    pub(crate) fn link_url(&self, bot: &str, link: &Start) -> String {
        match (self.config.mini_app.as_deref(), link.payload()) {
            (Some(app), Some(p)) => format!("https://t.me/{bot}/{app}?startapp={p}"),
            (Some(app), None) => format!("https://t.me/{bot}/{app}"),
            (None, Some(p)) => format!("https://t.me/{bot}?start={p}"),
            (None, None) => format!("https://t.me/{bot}"),
        }
    }

    /// Shu odam hozirgina kutib olinganmi; olinmagan bo'lsa belgilab qo'yadi.
    fn greeted(&self, chat: i64, user: i64) -> bool {
        let now = std::time::Instant::now();
        let mut all = self.greeted.lock().expect("qulf");
        all.retain(|_, at| now.duration_since(*at) < WELCOME_ONCE);
        if all.contains_key(&(chat, user)) {
            return true;
        }
        all.insert((chat, user), now);
        false
    }

    async fn welcome(&self, bot: Option<&str>, w: Welcome) {
        let Some(bot) = bot else { return };
        if self.greeted(w.chat_id, w.user) {
            return;
        }
        let play = match self.config.mini_app.as_deref() {
            Some(app) => format!("https://t.me/{bot}/{app}"),
            None => format!("https://t.me/{bot}?start=play"),
        };
        let body = json!({
            "chat_id": w.chat_id,
            "text": w.text,
            "link_preview_options": {"is_disabled": true},
            "reply_markup": {"inline_keyboard": [
                [{"text": w.play, "url": play}],
                [{"text": w.rules, "url": format!("https://t.me/{bot}?start=help")}],
            ]},
        });
        let sent = match self.call("sendMessage", body).await {
            Ok(m) => {
                tracing::info!("yangi a'zo kutib olindi");
                m.get("message_id").and_then(Value::as_i64)
            }
            Err(e) => {
                tracing::warn!(error = %e, "kutib olish xabari yuborilmadi");
                // Yuborilmagan bo'lsa ikkinchi xabar kelganda qayta uriniladi.
                self.greeted.lock().expect("qulf").remove(&(w.chat_id, w.user));
                return;
            }
        };
        let Some(id) = sent else { return };
        let old = {
            let now = std::time::Instant::now();
            let mut all = self.welcomes.lock().expect("qulf");
            let list = all.entry(w.chat_id).or_default();
            let old = expired(list, now);
            list.push((id, now));
            old
        };
        for old in old {
            // Bot admin bo'lmasa o'chira olmaydi: unda eski xabar qoladi, xato emas.
            let _ = self.call("deleteMessage", json!({"chat_id": w.chat_id, "message_id": old})).await;
        }
    }
}

/// Ulashiladigan xabar: sarlavha, matn, tugma va (bo'lsa) rasm.
#[derive(Clone, Copy, Debug)]
pub struct Invite<'a> {
    pub title: &'a str,
    pub text: &'a str,
    pub button: &'a str,
    pub link: &'a Start,
    /// `assets/share/<nom>.jpg`.
    pub pic: Option<&'a str>,
}

/// Ulashish rasmlari (o'zimizniki). Fayl almashsa `SHARE_ART` oshiriladi: Telegram eskisini keshlaydi.
pub const SHARE_PICS: [&str; 3] = ["invite", "win", "viloyat"];
const SHARE_ART: u32 = 1;

fn invite_body(user_id: i64, id: &str, invite: &Invite<'_>, url: &str, photo: Option<&str>) -> Value {
    let Invite { title, text, button, .. } = invite;
    let message = format!("{title}\n\n{text}");
    let bold = json!([{"type": "bold", "offset": 0, "length": title.encode_utf16().count()}]);
    let mut result = match photo {
        Some(photo) => json!({
            "type": "photo",
            "photo_url": photo,
            "thumbnail_url": photo,
            "photo_width": 1200,
            "photo_height": 675,
            "caption": message,
            "caption_entities": bold,
        }),
        None => json!({
            "type": "article",
            "input_message_content": {
                "message_text": message,
                "entities": bold,
                "link_preview_options": {"is_disabled": true},
            },
        }),
    };
    result["id"] = json!(id);
    result["title"] = json!(title);
    result["description"] = json!(text.lines().next().unwrap_or(""));
    result["reply_markup"] = json!({"inline_keyboard": [[{"text": button, "url": url}]]});
    json!({
        "user_id": user_id,
        "result": result,
        "allow_user_chats": true,
        "allow_group_chats": true,
        "allow_channel_chats": true,
        "allow_bot_chats": false,
    })
}

/// Har deploy uchun yangi Mini App manzili (`?v=<commit>`): Telegram eski sahifani
/// keshdan ochib qolmasin. Render `RENDER_GIT_COMMIT` ni o'zi beradi.
fn build_tag() -> Option<String> {
    std::env::var("RENDER_GIT_COMMIT").ok().filter(|s| !s.is_empty()).map(|s| s.chars().take(7).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jang haqida gap bo'lmagan sinovlar uchun.
    fn reply_for(update: &Update, bot: Option<&str>) -> Option<Reply> {
        super::reply_for(update, bot, BattleNow::Unknown)
    }

    fn update(chat: &str, lang: Option<&str>, text: &str) -> Update {
        serde_json::from_value(json!({
            "update_id": 1,
            "message": {
                "message_id": 5,
                "chat": {"id": 42, "type": chat},
                "from": {"id": 42, "first_name": "Ali", "language_code": lang},
                "text": text,
            }
        }))
        .unwrap()
    }

    #[test]
    fn start_replies_in_user_language() {
        let r = reply_for(&update("private", Some("uz"), "/start"), Some("Kartaxona_bot")).unwrap();
        assert!(r.text.starts_with("Salom, Ali!"));
        assert_eq!(r.button, "🃏 O‘ynash");
        assert_eq!(r.link, Start::default());
        let r = reply_for(&update("private", Some("ru-RU"), "/start"), Some("Kartaxona_bot")).unwrap();
        assert!(r.text.starts_with("Привет, Ali!"));
        let r = reply_for(&update("private", Some("de"), "/start"), Some("Kartaxona_bot")).unwrap();
        assert!(r.text.starts_with("Hi, Ali!"), "tarjima yo'q tilda inglizcha");
        let r = reply_for(&update("private", None, "/start"), Some("Kartaxona_bot")).unwrap();
        assert!(r.text.starts_with("Salom"), "til yo'q bo'lsa o'zbekcha");
    }

    #[test]
    fn invite_payload_opens_table() {
        let r = reply_for(&update("private", Some("en"), "/start join_ab23cd"), Some("Kartaxona_bot")).unwrap();
        assert_eq!(r.link.join.as_deref(), Some("AB23CD"));
        assert!(r.text.contains("AB23CD"));
        let r = reply_for(&update("private", Some("en"), "/start join_xx"), Some("Kartaxona_bot")).unwrap();
        assert_eq!(r.link.join, None, "noto'g'ri kod oddiy salomga aylanadi");
        let r = reply_for(&update("private", Some("uz"), "/start@KartaXonaBot join_AB23CD"), Some("Kartaxona_bot"))
            .unwrap();
        assert_eq!(r.link.join.as_deref(), Some("AB23CD"));
        let r = reply_for(&update("private", Some("ru"), "/start tour_abcd2345"), Some("Kartaxona_bot")).unwrap();
        assert_eq!((r.link.join, r.link.tour.as_deref()), (None, Some("ABCD2345")));
        assert!(r.text.contains("турнир"));
        let r = reply_for(&update("private", Some("uz"), "/start tour_x"), Some("Kartaxona_bot")).unwrap();
        assert_eq!(r.link.tour, None);
    }

    /// Jang ketayotganda har qanday salomda jang, sovrin va qolgan vaqt bor; tugagan bo'lsa jang tilga olinmaydi.
    #[test]
    fn greetings_tell_about_the_running_battle() {
        let on = BattleNow::On { days: 15, top_prize: 1_000_000, all_prize: 100_000 };
        let hi = |lang, text, b| super::reply_for(&update("private", Some(lang), text), None, b).unwrap();
        for (lang, title, left) in [
            ("uz", "⚔️ Viloyatlar jangi!", "15 kun qoldi"),
            ("ru", "⚔️ Битва областей!", "Осталось дней: 15"),
            ("en", "⚔️ Battle of regions!", "Days left: 15"),
        ] {
            for start in ["/start", "/start ref_77", "/start viloyat", "/start viloyat_77"] {
                let text = hi(lang, start, on).text;
                for part in [title, left, "1 000 000", "100 000", "TOP 5", "10"]
                    .map(|p| p.replace("TOP", if lang == "ru" { "ТОП" } else { "TOP" }))
                {
                    assert!(text.contains(&part), "{lang} {start}: {part}\n{text}");
                }
            }
        }
        // Tugmalar o'zgarmaydi: taklif qilgan odam ham, jang ekrani ham saqlanadi.
        assert_eq!(hi("uz", "/start ref_77", on).link, Start { inviter: Some(77), ..Start::default() });
        assert!(hi("uz", "/start viloyat_77", on).link.battle);
        // Tangasiz jang: oltin a'zolik aytiladi.
        let free = hi("uz", "/start", BattleNow::On { days: 1, top_prize: 0, all_prize: 0 }).text;
        assert!(
            free.contains("30 kun Oltin a’zolik") && free.contains("7 kun Oltin a’zolik") && !free.contains("tangadan"),
            "{free}"
        );
        // Boshqa javoblarda jang yo'q.
        for text in ["/help", "salom", "/start join_AB23CD", "/start tour_abcd2345", "/start help"] {
            assert!(!hi("uz", text, on).text.contains("jangi"), "{text}");
        }
        // Jang tugagan: eski postdagi havola oddiy salom beradi va bosh sahifani ochadi.
        for (old, now) in [("/start viloyat", "/start"), ("/start viloyat_77", "/start ref_77")] {
            assert_eq!(hi("uz", old, BattleNow::Off), hi("uz", now, BattleNow::Unknown), "{old}");
        }
        assert!(hi("uz", "/start viloyat", BattleNow::Unknown).text.starts_with("⚔️ Viloyatlar jangi!"));
    }

    /// Reklama havolasi faqat hisob uchun: javob oddiy salom bo'lib qoladi.
    #[test]
    fn ad_link_is_counted_and_greeted_as_usual() {
        let u = update("private", Some("uz"), "/start k_ab23cd");
        assert_eq!(ad_visit(&u), Some(("AB23CD".into(), 42)));
        assert!(wants_start(&u).is_some());
        assert_eq!(reply_for(&u, None), reply_for(&update("private", Some("uz"), "/start"), None));
        for text in ["/start", "/start k_xx", "/start viloyat", "/start ref_77", "k_AB23CD", "/help k_AB23CD"] {
            assert_eq!(ad_visit(&update("private", Some("uz"), text)), None, "{text}");
        }
        assert_eq!(ad_visit(&update("group", Some("uz"), "/start k_AB23CD")), None);
    }

    /// Do'st havolasi: sovg'alar aytiladi va tugma taklif qilganni ilovaga olib boradi.
    #[test]
    fn friend_link_is_kept_in_the_button() {
        let tg = Telegram::new(TelegramConfig {
            token: "1:x".into(),
            public_url: "https://x".into(),
            api_base: "https://api.telegram.org".into(),
            mini_app: Some("play".into()),
        });
        let r = reply_for(&update("private", Some("uz"), "/start ref_77"), None).unwrap();
        assert!(r.text.starts_with("Salom, Ali! Do‘stingiz sizni"), "{}", r.text);
        assert!(r.text.contains("5 000 tanga") && r.text.contains("ikkalangizga 1 000 tangadan"), "{}", r.text);
        assert_eq!(tg.app_url(&r.link), "https://x/?ref=77");
        assert_eq!(tg.link_url("b", &r.link), "https://t.me/b/play?startapp=ref_77");
        let r = reply_for(&update("private", Some("uz"), "/start join_AB23CD_77"), None).unwrap();
        assert_eq!(tg.app_url(&r.link), "https://x/?join=AB23CD&ref=77");
        assert_eq!(tg.link_url("b", &r.link), "https://t.me/b/play?startapp=join_AB23CD_77");
        let friends = Start { friends: true, ..Start::default() };
        assert_eq!(tg.app_url(&friends), "https://x/?go=friends");
        for lang in ["ru", "en"] {
            let t = reply_for(&update("private", Some(lang), "/start ref_77"), None).unwrap().text;
            assert!(t.contains("5 000") && t.contains("1 000") && t.contains("2 000"), "{t}");
        }
    }

    #[test]
    fn top_is_recognised_only_when_meant_for_us() {
        let bot = Some("Kartaxona_bot");
        let ask = wants_top(&update("group", Some("ru"), "/top@kartaxona_bot"), bot).unwrap();
        assert_eq!((ask.lang, ask.reply_to.is_some()), (Lang::Ru, true));
        assert_eq!(wants_top(&update("private", Some("uz"), "/top"), bot).unwrap().reply_to, None);
        for text in ["/top@boshqa_bot", "top", "/topla", "/start", "salom /top"] {
            assert_eq!(wants_top(&update("group", Some("uz"), text), bot), None, "{text}");
        }
        assert_eq!(wants_top(&update("channel", Some("uz"), "/top"), bot), None);
    }

    #[test]
    fn top_text_has_medals_and_own_place() {
        let rows = vec![("Ali".into(), 48), ("t.me/spam @kanal".into(), 40), ("Vali".into(), 9), ("Soli".into(), 3)];
        let text = top_text(Lang::Uz, &WeekTop { rows: rows.clone(), me: Some((14, 2)) });
        assert!(text.contains("🥇 Ali — 48\n🥈 t me spam kanal — 40\n🥉 Vali — 9\n4. Soli — 3\n"), "{text}");
        assert!(text.contains("Siz: 14-o‘rin, 2 ochko"), "{text}");
        for lang in [Lang::Uz, Lang::Ru, Lang::En] {
            let empty = top_text(lang, &WeekTop::default());
            assert!(!empty.contains('—') && empty.starts_with("🏆"), "{empty}");
            assert!(top_text(lang, &WeekTop { rows: rows.clone(), me: None }).contains("👤"));
        }
        let odd = top_text(Lang::En, &WeekTop { rows: vec![(" @@ ".into(), 5)], me: None });
        assert!(odd.contains("🥇 … — 5\n"), "{odd}");
    }

    #[test]
    fn names_never_become_links() {
        let p = |s: &str| plain_name(s, 32);
        assert_eq!((p("A. Karimov").as_str(), p("  @@ ").as_str()), ("A Karimov", ""));
        assert_eq!(p("https://kazino.uz/x #aksiya"), "https kazino uz x aksiya");
        assert_eq!(p("Ali\u{202e}ilaV"), "AliilaV");
        assert_eq!(p("Ali 👨‍👩‍👧"), "Ali 👨‍👩‍👧", "belgi butun qoladi");
        let spam = |text: &str| {
            let mut u = update("group", Some("uz"), text);
            u.message.as_mut().unwrap().from.as_mut().unwrap().first_name = "@kazino t.me/kazino".into();
            u
        };
        let hi = reply_for(&spam("kartaxona"), Some("Kartaxona_bot")).unwrap().text;
        assert!(hi.starts_with("Salom, kazino t me kazino!"), "{hi}");
    }

    #[test]
    fn groups_answer_only_when_called() {
        let bot = Some("Kartaxona_bot");
        for text in [
            "/start",
            "/start@Kartaxona_bot",
            "/play",
            "start kartaxona bot",
            "Start KartaXona",
            "startkartaxona",
            "@kartaxona_bot salom",
            "karta xona qani",
        ] {
            let r = reply_for(&update("supergroup", Some("uz"), text), bot).unwrap_or_else(|| panic!("{text}"));
            assert!(r.text.starts_with("Salom, Ali!"), "{text}");
            assert_eq!(r.reply_to, Some(5));
        }
        for text in ["salom", "bugun kim o'ynaydi", "/start@boshqa_bot", "/ban"] {
            assert_eq!(reply_for(&update("group", Some("uz"), text), bot), None, "{text}");
        }
        let r = reply_for(&update("group", Some("ru"), "/help@Kartaxona_bot"), bot).unwrap();
        assert!(r.text.starts_with("Как играть"));
        let r = reply_for(&update("group", Some("uz"), "/start join_ab23cd"), bot).unwrap();
        assert_eq!(r.link.join.as_deref(), Some("AB23CD"));
        assert_eq!(reply_for(&update("channel", Some("uz"), "/start"), bot), None);
        assert_eq!(reply_for(&update("private", Some("uz"), "/start"), bot).unwrap().reply_to, None);
    }

    #[test]
    fn group_button_is_a_link() {
        let tg = Telegram::new(TelegramConfig {
            token: "1:x".into(),
            public_url: "https://x".into(),
            api_base: "https://api.telegram.org".into(),
            mini_app: Some("play".into()),
        });
        let bot = Some("Kartaxona_bot");
        let r = reply_for(&update("group", Some("uz"), "/start"), bot).unwrap();
        assert_eq!(tg.link_url("Kartaxona_bot", &r.link), "https://t.me/Kartaxona_bot/play");
        let r = reply_for(&update("group", Some("uz"), "/start join_ab23cd"), bot).unwrap();
        assert_eq!(tg.link_url("Kartaxona_bot", &r.link), "https://t.me/Kartaxona_bot/play?startapp=join_AB23CD");
    }

    #[test]
    fn invite_message_has_bold_title_and_link_button() {
        let url = "https://t.me/b/play?startapp=join_AB23CD";
        let link = parse_start("join_AB23CD");
        let invite =
            Invite {
                title: "🃏 Bura · taklif", text: "Kel!", button: "🃏 Qo‘shilish", link: &link, pic: Some("win")
            };
        let b = invite_body(7, "join_AB23CD_1", &invite, url, None);
        assert_eq!(b["user_id"], 7);
        assert_eq!(b["result"]["type"], "article");
        let m = &b["result"]["input_message_content"];
        assert_eq!(m["message_text"], "🃏 Bura · taklif\n\nKel!");
        assert_eq!(m["entities"][0]["length"], 16, "emoji UTF-16 da ikki birlik");
        assert_eq!(
            b["result"]["reply_markup"]["inline_keyboard"][0][0]["url"],
            "https://t.me/b/play?startapp=join_AB23CD"
        );
        // Rasmli ko'rinishi: o'sha matn rasm ostida, o'sha tugma.
        let b = invite_body(7, "join_AB23CD_1", &invite, url, Some("https://x/assets/share/win.jpg?v=1"));
        assert_eq!((b["result"]["type"].as_str(), b["result"]["id"].as_str()), (Some("photo"), Some("join_AB23CD_1")));
        assert_eq!(b["result"]["caption"], "🃏 Bura · taklif\n\nKel!");
        assert_eq!(b["result"]["caption_entities"][0]["type"], "bold");
        assert_eq!(b["result"]["reply_markup"]["inline_keyboard"][0][0]["url"], url);
        assert!(b["result"].get("input_message_content").is_none());
    }

    fn joined(chat: &str, members: Value) -> Update {
        serde_json::from_value(json!({
            "update_id": 2,
            "message": {"message_id": 9, "chat": {"id": -100, "type": chat},
                        "from": {"id": 1, "first_name": "Admin"}, "new_chat_members": members}
        }))
        .unwrap()
    }

    #[test]
    fn newcomers_are_welcomed_in_their_language() {
        let one = |v: Value| welcome_for(&joined("supergroup", v));
        let w = one(json!([{"id": 5, "is_bot": false, "first_name": "Ali", "language_code": "uz"}]));
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].chat_id, -100);
        assert!(w[0].text.starts_with("👋 Xush kelibsiz, Ali!"), "{}", w[0].text);
        assert!(w[0].text.contains("Bura") && w[0].text.contains("Durak") && w[0].text.contains("5 000 tanga"));
        assert_eq!((w[0].play.as_str(), w[0].rules.as_str()), ("🃏 O‘ynash", "📜 Qoidalar"));
        let w = one(json!([{"id": 6, "first_name": "Ivan", "language_code": "ru"}]));
        assert!(w[0].text.starts_with("👋 Добро пожаловать, Ivan!"));
        // Har odamga alohida, o'z tilida; bot hisobga olinmaydi.
        let w = one(json!([
            {"id": 1, "first_name": "Aziz"}, {"id": 2, "first_name": "Bobur", "language_code": "ru"},
            {"id": 3, "first_name": "Bot", "is_bot": true}, {"id": 4, "first_name": "Dilnoza", "language_code": "en"}
        ]));
        let starts: Vec<&str> = w.iter().map(|w| w.text.lines().next().unwrap()).collect();
        assert_eq!(starts, ["👋 Xush kelibsiz, Aziz!", "👋 Добро пожаловать, Bobur!", "👋 Welcome, Dilnoza!"]);
        let crowd: Vec<Value> = (0..30).map(|i| json!({"id": i, "first_name": format!("P{i}")})).collect();
        assert_eq!(one(Value::Array(crowd)).len(), MAX_WELCOMES);
        assert!(one(json!([{"id": 7, "is_bot": true, "first_name": "Bot"}])).is_empty());
        assert!(welcome_for(&joined("private", json!([{"id": 8, "first_name": "X"}]))).is_empty());
        assert!(welcome_for(&update("group", Some("uz"), "salom")).is_empty());
        assert_eq!(thousands(5000), "5 000");
        assert_eq!(thousands(1234567), "1 234 567");
        assert_eq!(thousands(999), "999");
    }

    #[test]
    fn a_silent_join_is_welcomed_too() {
        let step = |kind: &str, old: Value, new: Value| -> usize {
            let member = |m: Value, bot: bool| {
                let mut m = m;
                m["user"] = json!({"id": 5, "is_bot": bot, "first_name": "Ali"});
                m
            };
            let update = |bot: bool| -> Update {
                serde_json::from_value(json!({"update_id": 4, "chat_member": {"chat": {"id": -100, "type": kind},
                    "old_chat_member": member(old.clone(), bot), "new_chat_member": member(new.clone(), bot)}}))
                .unwrap()
            };
            assert!(welcome_for(&update(true)).is_empty(), "bot kutib olinmaydi");
            let w = welcome_for(&update(false));
            assert!(w.iter().all(|w| w.chat_id == -100 && w.user == 5 && w.text.starts_with("👋 Xush kelibsiz, Ali!")));
            w.len()
        };
        let is = |s: &str| json!({"status": s});
        let muted = |inside: bool| json!({"status": "restricted", "is_member": inside});
        assert_eq!(step("supergroup", is("left"), is("member")), 1);
        assert_eq!(step("group", is("kicked"), is("member")), 1);
        assert_eq!(step("supergroup", muted(false), muted(true)), 1);
        // Ichida turgan odamning huquqi o'zgardi, odam chiqib ketdi yoki bu kanal: salom yo'q.
        assert_eq!(step("supergroup", is("member"), is("administrator")), 0);
        assert_eq!(step("supergroup", muted(true), is("member")), 0);
        assert_eq!(step("supergroup", is("member"), is("left")), 0);
        assert_eq!(step("supergroup", is("left"), is("kicked")), 0);
        assert_eq!(step("channel", is("left"), is("member")), 0);
    }

    #[test]
    fn join_and_leave_notes_are_cleaned_up() {
        assert_eq!(service_message(&joined("supergroup", json!([{"id": 5, "first_name": "Ali"}]))), Some((-100, 9)));
        assert_eq!(
            service_message(&joined("supergroup", json!([{"id": 5, "is_bot": true, "first_name": "B"}]))),
            Some((-100, 9))
        );
        let left: Update = serde_json::from_value(json!({"update_id": 3, "message": {
            "message_id": 11, "chat": {"id": -100, "type": "group"}, "left_chat_member": {"id": 5, "first_name": "Ali"}}}))
        .unwrap();
        assert_eq!(service_message(&left), Some((-100, 11)));
        assert_eq!(service_message(&update("group", Some("uz"), "salom")), None);
        assert_eq!(service_message(&joined("private", json!([{"id": 5, "first_name": "Ali"}]))), None);
    }

    #[test]
    fn old_welcomes_expire_new_ones_stay() {
        let now = std::time::Instant::now();
        let mut list =
            vec![(1, now - WELCOME_KEEP - Duration::from_secs(1)), (2, now - Duration::from_secs(30)), (3, now)];
        assert_eq!(expired(&mut list, now), [1]);
        assert_eq!(list.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [2, 3]);
    }

    #[test]
    fn start_help_opens_rules() {
        let r = reply_for(&update("private", Some("uz"), "/start help"), None).unwrap();
        assert!(r.text.starts_with("📜 Bura"), "{}", r.text);
        assert!(r.text.contains("Molodka") && r.text.contains("durak"));
        let r = reply_for(&update("private", Some("ru"), "/rules"), None).unwrap();
        assert!(r.text.starts_with("📜 Бура"));
    }

    #[test]
    fn empty_updates_are_ignored() {
        assert_eq!(reply_for(&Update { message: None, chat_member: None, callback_query: None }, None), None);
        let r = reply_for(&update("private", Some("uz"), "salom"), Some("Kartaxona_bot")).unwrap();
        assert_eq!(r.text, "O‘yinni ochish uchun tugmani bosing.");
        assert!(reply_for(&update("private", Some("ru"), "/help"), Some("Kartaxona_bot"))
            .unwrap()
            .text
            .starts_with("Как играть"));
    }

    #[test]
    fn secret_is_stable_and_safe() {
        let s = webhook_secret("123:abc");
        assert_eq!(s, webhook_secret("123:abc"));
        assert_ne!(s, webhook_secret("123:abd"));
        assert_eq!(s.len(), 40);
        assert!(s.chars().all(|c| c.is_ascii_hexdigit()), "Telegram faqat A-Z, a-z, 0-9, _ va - qabul qiladi");
        assert!(!s.contains("abc"));
        assert!(same_secret(&s, &s.clone()));
        assert!(!same_secret(&s, &webhook_secret("x")));
        assert!(!same_secret(&s, ""));
    }

    #[test]
    fn chat_refs() {
        assert_eq!(chat_ref("@kartaxona_uz"), Some(json!("@kartaxona_uz")));
        assert_eq!(chat_ref("https://t.me/kartaxona_uz/"), Some(json!("@kartaxona_uz")));
        assert_eq!(chat_ref("t.me/KartaXona"), Some(json!("@KartaXona")));
        assert_eq!(chat_ref(" -1001234567890 "), Some(json!(-1001234567890i64)));
        assert_eq!(chat_ref("https://t.me/+AbCdEf"), None);
        assert_eq!(chat_ref("@a b"), None);
        assert_eq!(chat_ref("@ab"), None);
    }

    #[test]
    fn debug_hides_token() {
        let c = TelegramConfig {
            token: "123:SECRET".into(),
            public_url: "https://x".into(),
            api_base: "https://api.telegram.org".into(),
            mini_app: None,
        };
        assert!(!format!("{c:?}").contains("SECRET"));
    }
}
