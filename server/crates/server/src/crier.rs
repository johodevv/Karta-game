//! Odam stol ochishi bilan KartaXona guruhiga do'stlarga boradigan rasmli taklif: kim, qaysi o'yin, tikish va
//! «Stolga o'tirish» tugmasi. Faqat do'stlar uchun ochilgan stol aytilmaydi, qolganlarining hammasi aytiladi.
//!
//! Hammaga ochiq turnir takliflari ham shu yerdan yuboriladi (`tour.rs`, `cry`).
//!
//! Guruh to'lib ketmasin: har stolga bitta xabar, stol to'lsa yoki yopilsa o'chiriladi. Tunda ovozsiz.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::bank::{unix_secs, Bank, DAY, DAY_SHIFT};
use crate::friends::Start;
use crate::group::Groups;
use crate::protocol::{GameKind, Stage, TableSummary};
use crate::telegram::{plain_name, thousands, Fail, Telegram};

/// Guruhga stol ochilishi bilan aytiladi; ilovadagilarga esa shuncha kutib ham hech kim kirmasa.
pub const SETTLE: Duration = Duration::from_secs(5);
/// Ketma-ket ochib-yopgan odamning stollari guruhga shundan tez-tez chiqmaydi.
const HOST_EVERY: Duration = Duration::from_secs(10);
/// Ochgan odamning aloqasi bir zum uzilsa e'lon darhol o'chirilmaydi.
const GRACE: Duration = Duration::from_secs(20);
/// Shu soatlarda (Toshkent) xabar ovozli.
const LOUD: std::ops::Range<u64> = 8..23;

struct Post {
    since: Instant,
    /// Oxirgi marta ochiq ko'ringan vaqti.
    seen: Instant,
    chat: i64,
    /// Guruhdagi xabar raqami; hali yuborilmagan bo'lsa `None`.
    id: Option<i64>,
    tried: bool,
}

#[derive(Default)]
struct Board {
    posts: HashMap<String, Post>,
    hosts: HashMap<i64, Instant>,
}

pub struct Crier {
    bank: Bank,
    telegram: Option<Arc<Telegram>>,
    groups: Groups,
    board: Mutex<Board>,
    /// Taklif rasmining Telegram'dagi raqami.
    photo: std::sync::Mutex<Option<String>>,
}

pub fn game_name(game: GameKind) -> &'static str {
    match game {
        GameKind::Bura => "Bura",
        GameKind::Durak => "Durak",
    }
}

fn host_name(t: &TableSummary) -> String {
    Some(plain_name(&t.host, 24)).filter(|n| !n.is_empty()).unwrap_or_else(|| "O‘yinchi".into())
}

/// Do'stga yuboriladigan taklifning o'zi (`invite_text`, i18n.js); guruhga bot yozgani uchun ism ham aytiladi.
fn invite(t: &TableSummary) -> (String, String) {
    let s = &t.settings;
    let game = game_name(s.game);
    let stake = i64::from(s.stake);
    let hook = match s.game {
        GameKind::Bura => "🔥 Molodka, Moskva, Bura — kim kuchli, stolda bilinadi!",
        GameKind::Durak => "🔥 Kim durak bo‘lib qoladi? Kel, sinab ko‘ramiz!",
    };
    let voice = if s.voice { "🎤 Ovozli stol: gaplashib o‘ynaymiz!\n" } else { "" };
    let text = format!(
        "🃏 {} sizni {game} stoliga taklif qilyapti!\n💰 Tikish: {} · Bank: {} tanga\n\
         🪑 Bo‘sh joy: {} ta — tezroq kel!\n{voice}{hook}\n🔑 Stol kodi: {}\n\n👇 Bos va stolga o‘tir:",
        host_name(t),
        thousands(stake),
        thousands(stake * s.players as i64),
        s.players.saturating_sub(t.seated).max(1),
        t.code,
    );
    (format!("🃏 {game} · o‘yinga taklif"), text)
}

impl Crier {
    pub fn new(bank: Bank, telegram: Option<Arc<Telegram>>) -> Crier {
        Crier { bank, telegram, groups: Groups::default(), board: Mutex::default(), photo: Default::default() }
    }

    /// `tables`: odamlar ochgan hamma onlayn stollar. Qaytadi: raqib kutib qolganlari (ilovadagilar chaqirilsin).
    pub async fn tend(&self, tables: &HashMap<String, TableSummary>, on: bool, settle: Duration) -> Vec<TableSummary> {
        let mut board = self.board.lock().await;
        let now = Instant::now();
        for code in tables.iter().filter(|(_, t)| t.open()).map(|(code, _)| code) {
            let new = || Post { since: now, seen: now, chat: 0, id: None, tried: false };
            board.posts.entry(code.clone()).or_insert_with(new).seen = now;
        }
        self.retire(&mut board, tables).await;
        if !on {
            return Vec::new();
        }
        let mut waiting: Vec<TableSummary> = tables.values().filter(|t| t.open()).cloned().collect();
        waiting.sort_by_key(|t| board.posts[&t.code].since);
        board.hosts.retain(|_, at| at.elapsed() < HOST_EVERY);
        for t in &waiting {
            let host = t.people.first().copied().unwrap_or(0);
            if !board.posts[&t.code].tried && !board.hosts.contains_key(&host) {
                self.post(&mut board, t, host).await;
            }
        }
        waiting.retain(|t| board.posts[&t.code].since.elapsed() >= settle);
        waiting
    }

    async fn post(&self, board: &mut Board, t: &TableSummary, host: i64) {
        if !self.ready() {
            return;
        }
        // Javob kelmasa ham qayta yuborilmaydi: guruhga ikki marta chiqib qolishi mumkin.
        board.posts.get_mut(&t.code).expect("bor").tried = true;
        if let Some(g) = &t.group {
            if self.groups.is_home(&self.bank, g.link.chat).await {
                return; // stol shu guruhning o'zida ochilgan: xabari bor
            }
        }
        let link = Start { join: Some(t.code.clone()), ..Start::default() };
        let (title, text) = invite(t);
        let Some((chat, id)) = self.send(&title, &text, "🃏 Stolga o‘tirish", &link).await else { return };
        let p = board.posts.get_mut(&t.code).expect("bor");
        (p.chat, p.id) = (chat, Some(id));
        board.hosts.insert(host, Instant::now());
        tracing::info!(table = %t.code, "stol guruhga aytildi");
    }

    /// Bot Telegram'ga ulangan (server ishga tushgan zahoti hali yo'q).
    pub fn ready(&self) -> bool {
        self.telegram.as_ref().is_some_and(|tg| tg.username().is_some())
    }

    /// Guruhga do'stlarga boradigandek rasmli taklif. Qaytadi: guruh va xabar raqami.
    pub async fn send(&self, title: &str, text: &str, button: &str, link: &Start) -> Option<(i64, i64)> {
        let tg = self.telegram.as_ref()?;
        let (bot, chat) = (tg.username()?, self.groups.home(&self.bank).await?);
        let hour = (unix_secs() + DAY_SHIFT) % DAY / 3_600;
        let message = format!("{title}\n\n{text}");
        let bold = json!([{"type": "bold", "offset": 0, "length": title.encode_utf16().count()}]);
        let kept = self.photo.lock().expect("qulf").clone();
        let mut body = json!({
            "chat_id": chat,
            "photo": kept.unwrap_or_else(|| tg.share_pic("invite")),
            "caption": message,
            "caption_entities": bold,
            "disable_notification": !LOUD.contains(&hour),
            "reply_markup": {"inline_keyboard": [[{"text": button, "url": tg.link_url(&bot, link)}]]},
        });
        let mut sent = tg.try_call("sendPhoto", &body).await;
        if let Err(Fail::Refused(e)) = &sent {
            // Telegram rasmni ololmadi: o'sha taklif rasmsiz ketadi.
            tracing::warn!(error = %e, "rasmli e'lon chiqmadi, oddiysi yuboriladi");
            *self.photo.lock().expect("qulf") = None;
            let o = body.as_object_mut().expect("obyekt");
            for k in ["photo", "caption", "caption_entities"] {
                o.remove(k);
            }
            o.insert("text".into(), json!(message));
            o.insert("entities".into(), bold);
            o.insert("link_preview_options".into(), json!({"is_disabled": true}));
            sent = tg.try_call("sendMessage", &body).await;
        }
        match sent {
            Ok(m) => {
                // Rasm Telegram'da qoldi: keyingi e'lon uni qayta yuklatmaydi.
                if let Some(id) = m["photo"].as_array().and_then(|l| l.last()).and_then(|x| x["file_id"].as_str()) {
                    *self.photo.lock().expect("qulf") = Some(id.to_string());
                }
                m.get("message_id").and_then(Value::as_i64).map(|id| (chat, id))
            }
            Err(e) => {
                tracing::warn!(error = %e.text(), "guruhga e'lon chiqmadi");
                None
            }
        }
    }

    /// Stol to'ldi, o'yin boshlandi yoki yopildi: e'loni o'chiriladi. Yana joy bo'shasa yangisi chiqadi.
    async fn retire(&self, board: &mut Board, tables: &HashMap<String, TableSummary>) {
        let over = |code: &str, p: &Post| match tables.get(code) {
            Some(t) if t.open() => false,
            Some(t) if t.stage == Stage::Waiting && t.seated < t.settings.players => p.seen.elapsed() >= GRACE,
            _ => true,
        };
        let codes: Vec<String> = board.posts.iter().filter(|(c, p)| over(c, p)).map(|(c, _)| c.clone()).collect();
        for code in codes {
            let p = board.posts.remove(&code).expect("bor");
            if let Some(id) = p.id {
                self.erase(p.chat, id).await;
            }
        }
    }

    pub async fn erase(&self, chat: i64, id: i64) {
        let Some(tg) = self.telegram.as_ref() else { return };
        if let Err(e) = tg.call("deleteMessage", json!({"chat_id": chat, "message_id": id})).await {
            tracing::debug!(error = %e, "e'lon o'chmadi");
        }
    }

    /// Server o'chyapti: osilib qoladigan e'lonlar olib tashlanadi.
    pub async fn clean_up(&self) {
        // Qulf oxirigacha ushlanadi: dastur e'lonlar o'chib bo'lguncha kutadi (`main`).
        let mut board = self.board.lock().await;
        for p in std::mem::take(&mut board.posts).values() {
            if let Some(id) = p.id {
                self.erase(p.chat, id).await;
            }
        }
    }
}
