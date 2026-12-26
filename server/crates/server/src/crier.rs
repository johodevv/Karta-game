//! Odam ochgan stolga hech kim kelmasa KartaXona guruhiga e'lon: kim, qaysi o'yin, qancha tikish va
//! «Stolga kirish» tugmasi. Faqat hammaga ochiq stollar; do'stlar uchun yopiq stol hech qachon aytilmaydi.
//!
//! Guruh to'lib ketmasin: har stolga bitta xabar, o'yin boshlansa xabarning o'zi o'zgaradi (oldingisi
//! o'chiriladi), stol yopilsa xabar o'chiriladi. Tunda ovozsiz.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::bank::{unix_secs, Bank, DAY, DAY_SHIFT};
use crate::friends::Start;
use crate::group::Groups;
use crate::protocol::{GameKind, Stage, TableSummary};
use crate::telegram::{plain_name, thousands, Telegram};

/// Stol shuncha kutsa aytiladi: ochib darhol yopganlar guruhga chiqmaydi.
pub const SETTLE: Duration = Duration::from_secs(5);
/// Bir odamning stollari guruhga shundan tez-tez chiqmaydi.
const HOST_EVERY: Duration = Duration::from_secs(60);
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
    host: String,
}

#[derive(Default)]
struct Board {
    posts: HashMap<String, Post>,
    hosts: HashMap<i64, Instant>,
    /// O'yini boshlangan oxirgi e'lon: keyingisi chiqqanda o'chiriladi.
    done: Option<(i64, i64)>,
}

pub struct Crier {
    bank: Bank,
    telegram: Option<Arc<Telegram>>,
    groups: Groups,
    board: Mutex<Board>,
}

fn game_name(game: GameKind) -> &'static str {
    match game {
        GameKind::Bura => "Bura",
        GameKind::Durak => "Durak",
    }
}

fn host_name(t: &TableSummary) -> String {
    Some(plain_name(&t.host, 24)).filter(|n| !n.is_empty()).unwrap_or_else(|| "O‘yinchi".into())
}

fn open_text(t: &TableSummary) -> String {
    let s = &t.settings;
    let teams = if s.teams { ", juft-juft" } else { "" };
    format!(
        "🃏 {} stol ochdi, raqib kutyapti! Kim o‘ynaydi?\n\n{} · {} kishi{teams}\n🪙 Tikish: {} tanga",
        host_name(t),
        game_name(s.game),
        s.players,
        thousands(i64::from(s.stake)),
    )
}

impl Crier {
    pub fn new(bank: Bank, telegram: Option<Arc<Telegram>>) -> Crier {
        Crier { bank, telegram, groups: Groups::default(), board: Mutex::default() }
    }

    /// `tables`: odamlar ochgan hamma onlayn stollar. Qaytadi: raqib kutib qolganlari (ilovadagilar chaqirilsin).
    pub async fn tend(&self, tables: &HashMap<String, TableSummary>, on: bool, settle: Duration) -> Vec<TableSummary> {
        let mut board = self.board.lock().await;
        let now = Instant::now();
        for (code, t) in tables.iter().filter(|(_, t)| t.open()) {
            let new = || Post { since: now, seen: now, chat: 0, id: None, tried: false, host: host_name(t) };
            board.posts.entry(code.clone()).or_insert_with(new).seen = now;
        }
        self.retire(&mut board, tables).await;
        if !on {
            return Vec::new();
        }
        let ripe =
            |t: &&TableSummary| t.open() && board.posts.get(&t.code).is_some_and(|p| p.since.elapsed() >= settle);
        let mut waiting: Vec<TableSummary> = tables.values().filter(ripe).cloned().collect();
        waiting.sort_by_key(|t| board.posts[&t.code].since);
        board.hosts.retain(|_, at| at.elapsed() < HOST_EVERY);
        for t in &waiting {
            let host = t.people.first().copied().unwrap_or(0);
            if !board.posts[&t.code].tried && !board.hosts.contains_key(&host) {
                self.post(&mut board, t, host).await;
            }
        }
        waiting
    }

    async fn post(&self, board: &mut Board, t: &TableSummary, host: i64) {
        let Some(tg) = self.telegram.as_ref() else { return };
        let (Some(bot), Some(chat)) = (tg.username(), self.groups.home(&self.bank).await) else { return };
        let hour = (unix_secs() + DAY_SHIFT) % DAY / 3_600;
        let link = Start { join: Some(t.code.clone()), ..Start::default() };
        let body = json!({
            "chat_id": chat,
            "text": open_text(t),
            "link_preview_options": {"is_disabled": true},
            "disable_notification": !LOUD.contains(&hour),
            "reply_markup": {"inline_keyboard": [[{"text": "🃏 Stolga kirish", "url": tg.link_url(&bot, &link)}]]},
        });
        // Javob kelmasa ham qayta yuborilmaydi: guruhga ikki marta chiqib qolishi mumkin.
        let p = board.posts.get_mut(&t.code).expect("bor");
        p.tried = true;
        match tg.call("sendMessage", body).await {
            Ok(m) => {
                p.chat = chat;
                p.id = m.get("message_id").and_then(Value::as_i64);
                board.hosts.insert(host, Instant::now());
                tracing::info!(table = %t.code, "stol guruhga aytildi");
                if let Some((chat, id)) = board.done.take() {
                    self.erase(chat, id).await;
                }
            }
            Err(e) => tracing::warn!(error = %e, "stol guruhga aytilmadi"),
        }
    }

    /// Endi kutmayotgan stollarning e'lonlari: o'yin boshlangan bo'lsa o'zgaradi, yopilgan bo'lsa o'chadi.
    async fn retire(&self, board: &mut Board, tables: &HashMap<String, TableSummary>) {
        let playing = |code: &str| tables.get(code).is_some_and(|t| t.stage == Stage::Playing);
        let over = |code: &str, p: &Post| {
            !tables.get(code).is_some_and(TableSummary::open)
                && (playing(code) || !tables.contains_key(code) || p.seen.elapsed() >= GRACE)
        };
        let codes: Vec<String> = board.posts.iter().filter(|(c, p)| over(c, p)).map(|(c, _)| c.clone()).collect();
        for code in codes {
            let p = board.posts.remove(&code).expect("bor");
            let Some(id) = p.id else { continue };
            if !playing(&code) {
                self.erase(p.chat, id).await;
                continue;
            }
            let Some(tg) = self.telegram.as_ref() else { continue };
            let Some(bot) = tg.username() else { continue };
            let body = json!({
                "chat_id": p.chat,
                "message_id": id,
                "text": format!("✅ {} stolida o‘yin boshlandi!\n\nSiz ham stol oching yoki boshqasiga kiring.", p.host),
                "link_preview_options": {"is_disabled": true},
                "reply_markup": {"inline_keyboard": [[{"text": "🃏 O‘ynash", "url": tg.link_url(&bot, &Start::default())}]]},
            });
            if let Err(e) = tg.call("editMessageText", body).await {
                tracing::debug!(error = %e, "e'lon o'zgarmadi");
            }
            if let Some((chat, old)) = board.done.replace((p.chat, id)) {
                self.erase(chat, old).await;
            }
        }
    }

    async fn erase(&self, chat: i64, id: i64) {
        let Some(tg) = self.telegram.as_ref() else { return };
        if let Err(e) = tg.call("deleteMessage", json!({"chat_id": chat, "message_id": id})).await {
            tracing::debug!(error = %e, "e'lon o'chmadi");
        }
    }

    /// Server o'chyapti: osilib qoladigan e'lonlar olib tashlanadi.
    pub async fn clean_up(&self) {
        let posts = std::mem::take(&mut self.board.lock().await.posts);
        for p in posts.values() {
            if let Some(id) = p.id {
                self.erase(p.chat, id).await;
            }
        }
    }
}
