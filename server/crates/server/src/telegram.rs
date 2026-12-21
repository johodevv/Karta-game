//! Telegram bot: webhook, `/start`, `/help` va Mini App tugmasi.
//!
//! Bot alohida jarayon emas: server ishga tushganda Telegram'ga webhook
//! manzilini aytadi, Telegram esa xabarlarni `POST /telegram/webhook` ga
//! yuboradi. Shu sababli bir vaqtda ikki nusxa ishlasa ham ziddiyat yo'q.
//! Token hech qachon jurnalga yozilmaydi.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::admin::NewChannel;
use crate::registry::normalize_code;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Uz,
    Ru,
    En,
}

impl Lang {
    /// Telegram tili. Til ko'rsatilmagan bo'lsa o'zbekcha, tarjima yo'q
    /// tillarda inglizcha (TZ 5-bo'lim).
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
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub chat: Chat,
    pub from: Option<User>,
    pub text: Option<String>,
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
    pub first_name: String,
    pub language_code: Option<String>,
}

/// Bot javobi: matn va bitta Mini App tugmasi.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub chat_id: i64,
    pub text: String,
    pub button: String,
    /// Mini App ochilganda qo'shiladigan stol kodi.
    pub join: Option<String>,
    /// Mini App ochilganda ko'rsatiladigan turnir.
    pub tour: Option<String>,
}

fn first_word(text: &str) -> (&str, &str) {
    let text = text.trim();
    match text.split_once(char::is_whitespace) {
        Some((cmd, rest)) => (cmd, rest.trim()),
        None => (text, ""),
    }
}

/// Kelgan xabarga javob. Faqat shaxsiy chat: guruhlarda Mini App tugmasi ishlamaydi.
pub fn reply_for(update: &Update) -> Option<Reply> {
    let msg = update.message.as_ref()?;
    if msg.chat.kind != "private" {
        return None;
    }
    let lang = Lang::from_code(msg.from.as_ref().and_then(|u| u.language_code.as_deref()));
    let name: String = msg.from.as_ref().map(|u| u.first_name.trim()).unwrap_or("").chars().take(32).collect();
    let (cmd, arg) = first_word(msg.text.as_deref().unwrap_or(""));
    let cmd = cmd.split('@').next().unwrap_or("");
    let play = match lang {
        Lang::Uz => "🃏 O‘ynash",
        Lang::Ru => "🃏 Играть",
        Lang::En => "🃏 Play",
    };
    let (text, button, join) = match cmd {
        "/start" => match arg.strip_prefix("join_").and_then(normalize_code) {
            Some(code) => (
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
                Some(code),
            ),
            None => (
                match lang {
                    Lang::Uz => format!(
                        "Salom{}! KartaXona’ga xush kelibsiz.\n\nBura va Durak shu yerda, Telegram ichida. Bot bilan mashq qiling yoki do‘stlaringizni stolga chaqiring.",
                        comma(&name)
                    ),
                    Lang::Ru => format!(
                        "Привет{}! Добро пожаловать в KartaXona.\n\nБура и Дурак прямо в Telegram. Тренируйтесь с ботом или зовите друзей за стол.",
                        comma(&name)
                    ),
                    Lang::En => format!(
                        "Hi{}! Welcome to KartaXona.\n\nBura and Durak right inside Telegram. Practise with a bot or invite friends to your table.",
                        comma(&name)
                    ),
                },
                play,
                None,
            ),
        },
        "/help" => (
            match lang {
                Lang::Uz => "Qanday o‘ynaladi:\n1. «O‘ynash» tugmasini bosing.\n2. Bura yoki Durakni tanlang.\n3. «Bot bilan» — darhol mashq. «Do‘stlar bilan» — stol ochib, havolani do‘stingizga yuboring.\n\nKartani bosib tanlaysiz va stolga surasiz (yoki o‘ng pastdagi tugmani bosasiz).",
                Lang::Ru => "Как играть:\n1. Нажмите «Играть».\n2. Выберите Буру или Дурака.\n3. «С ботом» — сразу тренировка. «С друзьями» — откройте стол и отправьте ссылку другу.\n\nНажмите карту, чтобы выбрать, и перетащите на стол (или нажмите кнопку справа внизу).",
                Lang::En => "How to play:\n1. Tap «Play».\n2. Choose Bura or Durak.\n3. «With a bot» starts practice at once. «With friends» opens a table; send the link to a friend.\n\nTap cards to select them, then drag them to the table (or use the button at the bottom right).",
            }
            .to_string(),
            play,
            None,
        ),
        _ => (
            match lang {
                Lang::Uz => "O‘yinni ochish uchun tugmani bosing.",
                Lang::Ru => "Нажмите кнопку, чтобы открыть игру.",
                Lang::En => "Tap the button to open the game.",
            }
            .to_string(),
            play,
            None,
        ),
    };
    let tour = if join.is_none() && cmd == "/start" {
        arg.strip_prefix("tour_").and_then(crate::tour::normalize_id)
    } else {
        None
    };
    let (text, button) = match (&tour, lang) {
        (Some(_), Lang::Uz) => {
            ("Sizni turnirga taklif qilishdi! Qatnashish uchun tugmani bosing.".to_string(), "🏆 Turnirni ochish")
        }
        (Some(_), Lang::Ru) => {
            ("Вас пригласили на турнир! Нажмите кнопку, чтобы участвовать.".to_string(), "🏆 Открыть турнир")
        }
        (Some(_), Lang::En) => {
            ("You are invited to a tournament! Tap the button to take part.".to_string(), "🏆 Open the tournament")
        }
        (None, _) => (text, button),
    };
    Some(Reply { chat_id: msg.chat.id, text, button: button.to_string(), join, tour })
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

pub struct Telegram {
    config: TelegramConfig,
    http: reqwest::Client,
    secret: String,
    username: RwLock<Option<String>>,
}

impl Telegram {
    pub fn new(config: TelegramConfig) -> Arc<Telegram> {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().expect("HTTP mijoz");
        Arc::new(Telegram { secret: webhook_secret(&config.token), config, http, username: RwLock::new(None) })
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

    pub fn app_url(&self, join: Option<&str>) -> String {
        let base = self.config.public_url.trim_end_matches('/');
        match (join, build_tag()) {
            (Some(code), Some(v)) => format!("{base}/?join={code}&v={v}"),
            (Some(code), None) => format!("{base}/?join={code}"),
            (None, Some(v)) => format!("{base}/?v={v}"),
            (None, None) => format!("{base}/"),
        }
    }

    fn tour_url(&self, id: &str) -> String {
        let base = self.config.public_url.trim_end_matches('/');
        match build_tag() {
            Some(v) => format!("{base}/?tour={id}&v={v}"),
            None => format!("{base}/?tour={id}"),
        }
    }

    /// Shaxsiy xabar va Mini App tugmasi (stol yoki turnir ochiladi).
    pub async fn send_app_message(
        &self,
        chat_id: i64,
        text: &str,
        button: &str,
        join: Option<&str>,
        tour: Option<&str>,
    ) -> Result<(), String> {
        let url = match tour {
            Some(id) => self.tour_url(id),
            None => self.app_url(join),
        };
        let body = json!({
            "chat_id": chat_id,
            "text": text,
            "reply_markup": {"inline_keyboard": [[{"text": button, "web_app": {"url": url}}]]},
        });
        self.call("sendMessage", body).await.map(|_| ())
    }

    async fn call(&self, method: &str, body: Value) -> Result<Value, String> {
        let url = format!("{}/bot{}/{method}", self.config.api_base.trim_end_matches('/'), self.config.token);
        let resp =
            self.http.post(url).json(&body).send().await.map_err(|e| format!("{method}: {}", e.without_url()))?;
        let value: Value = resp.json().await.map_err(|e| format!("{method}: {}", e.without_url()))?;
        if value.get("ok").and_then(Value::as_bool) == Some(true) {
            Ok(value.get("result").cloned().unwrap_or(Value::Null))
        } else {
            Err(format!("{method}: {}", value.get("description").and_then(Value::as_str).unwrap_or("noma'lum xato")))
        }
    }

    /// Bot raqami: tokenning ikki nuqtagacha qismi.
    pub fn bot_id(&self) -> Option<i64> {
        self.config.token.split(':').next()?.parse().ok()
    }

    /// Chat ma'lumoti (kanal yoki guruh).
    pub async fn get_chat(&self, chat: Value) -> Result<ChatInfo, String> {
        let v = self.call("getChat", json!({ "chat_id": chat })).await?;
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
        let v = self.call("getChatMember", json!({ "chat_id": chat_id, "user_id": user_id })).await?;
        Ok(match v.get("status").and_then(Value::as_str) {
            Some("creator" | "administrator" | "member") => true,
            Some("restricted") => v.get("is_member").and_then(Value::as_bool).unwrap_or(false),
            _ => false,
        })
    }

    async fn bot_status(&self, chat_id: i64) -> Result<String, String> {
        let me = self.bot_id().ok_or("bot raqami noma'lum")?;
        let v = self.call("getChatMember", json!({ "chat_id": chat_id, "user_id": me })).await?;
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
                "allowed_updates": ["message"],
                "max_connections": 20,
            }),
        )
        .await?;
        for (lang, start, help) in [
            (None, "O‘yinni ochish", "Qanday o‘ynaladi"),
            (Some("ru"), "Открыть игру", "Как играть"),
            (Some("en"), "Open the game", "How to play"),
        ] {
            let mut body = json!({"commands": [
                {"command": "start", "description": start},
                {"command": "help", "description": help},
            ]});
            if let Some(l) = lang {
                body["language_code"] = json!(l);
            }
            self.call("setMyCommands", body).await?;
        }
        self.call(
            "setChatMenuButton",
            json!({"menu_button": {"type": "web_app", "text": "KartaXona", "web_app": {"url": self.app_url(None)}}}),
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

    pub async fn handle(&self, update: Update) {
        let Some(reply) = reply_for(&update) else { return };
        let body = json!({
            "chat_id": reply.chat_id,
            "text": reply.text,
            "reply_markup": {"inline_keyboard": [[{
                "text": reply.button,
                "web_app": {"url": match &reply.tour {
                    Some(id) => self.tour_url(id),
                    None => self.app_url(reply.join.as_deref()),
                }},
            }]]},
        });
        if let Err(e) = self.call("sendMessage", body).await {
            tracing::warn!(error = %e, "javob yuborilmadi");
        }
    }
}

/// Har deploy uchun yangi Mini App manzili (`?v=<commit>`): Telegram eski sahifani
/// keshdan ochib qolmasin. Render `RENDER_GIT_COMMIT` ni o'zi beradi.
fn build_tag() -> Option<String> {
    std::env::var("RENDER_GIT_COMMIT").ok().filter(|s| !s.is_empty()).map(|s| s.chars().take(7).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let r = reply_for(&update("private", Some("uz"), "/start")).unwrap();
        assert!(r.text.starts_with("Salom, Ali!"));
        assert_eq!(r.button, "🃏 O‘ynash");
        assert_eq!(r.join, None);
        let r = reply_for(&update("private", Some("ru-RU"), "/start")).unwrap();
        assert!(r.text.starts_with("Привет, Ali!"));
        let r = reply_for(&update("private", Some("de"), "/start")).unwrap();
        assert!(r.text.starts_with("Hi, Ali!"), "tarjima yo'q tilda inglizcha");
        let r = reply_for(&update("private", None, "/start")).unwrap();
        assert!(r.text.starts_with("Salom"), "til yo'q bo'lsa o'zbekcha");
    }

    #[test]
    fn invite_payload_opens_table() {
        let r = reply_for(&update("private", Some("en"), "/start join_ab23cd")).unwrap();
        assert_eq!(r.join.as_deref(), Some("AB23CD"));
        assert!(r.text.contains("AB23CD"));
        let r = reply_for(&update("private", Some("en"), "/start join_xx")).unwrap();
        assert_eq!(r.join, None, "noto'g'ri kod oddiy salomga aylanadi");
        let r = reply_for(&update("private", Some("uz"), "/start@KartaXonaBot join_AB23CD")).unwrap();
        assert_eq!(r.join.as_deref(), Some("AB23CD"));
        let r = reply_for(&update("private", Some("ru"), "/start tour_abcd2345")).unwrap();
        assert_eq!((r.join, r.tour.as_deref()), (None, Some("ABCD2345")));
        assert!(r.text.contains("турнир"));
        let r = reply_for(&update("private", Some("uz"), "/start tour_x")).unwrap();
        assert_eq!(r.tour, None);
    }

    #[test]
    fn groups_and_empty_updates_are_ignored() {
        assert_eq!(reply_for(&update("group", Some("uz"), "/start")), None);
        assert_eq!(reply_for(&Update { message: None }), None);
        let r = reply_for(&update("private", Some("uz"), "salom")).unwrap();
        assert_eq!(r.text, "O‘yinni ochish uchun tugmani bosing.");
        assert!(reply_for(&update("private", Some("ru"), "/help")).unwrap().text.starts_with("Как играть"));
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
