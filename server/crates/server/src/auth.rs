//! Telegram Mini App kirish ma'lumotini (initData) tekshirish.
//!
//! Hujjat: https://core.telegram.org/bots/webapps#validating-data-received-via-the-mini-app
//! Imzo kaliti = HMAC-SHA256(kalit "WebAppData", bot tokeni). Tekshiriladigan
//! matn — `hash` dan boshqa barcha maydonlar, nomi bo'yicha tartiblangan va
//! `\n` bilan ulangan `kalit=qiymat` qatorlari.

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::HashSet;
use std::fmt;

type HmacSha256 = Hmac<Sha256>;

/// O'yinchi. Telegram foydalanuvchilarining `id` si musbat. Faqat
/// ishlab chiqish rejimidagi sinov hisoblari manfiy `id` oladi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: i64,
    pub name: String,
    /// Telegram surati manzili (foydalanuvchi maxfiylik sozlamasida ruxsat bergan bo'lsa).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Oltin a'zo: yuzi oltin ramkada ko'rinadi. Kirishda bazadan olinadi.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gold: bool,
}

impl PlayerInfo {
    pub fn new(id: i64, name: impl Into<String>) -> PlayerInfo {
        PlayerInfo { id, name: name.into(), photo: None, gold: false }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub player: PlayerInfo,
    /// Ilovada o'zi tanlagan til (`Hello`). Telegram ilovasining tili hisobga olinmaydi.
    pub lang: Option<String>,
    /// Telegram foydalanuvchi nomi (@siz).
    pub username: Option<String>,
    /// Mini App havolasidagi `startapp` qiymati, masalan `join_AB12CD`.
    pub start_param: Option<String>,
}

#[derive(Clone)]
pub struct AuthConfig {
    /// @BotFather bergan token. Yo'q bo'lsa Telegram orqali kirish ishlamaydi.
    pub bot_token: Option<String>,
    /// Faqat mahalliy sinov uchun: `dev:<raqam>:<ism>` ko'rinishidagi kirish.
    pub dev_login: bool,
    /// initData necha soniyagacha amal qiladi.
    pub max_age_secs: u64,
}

impl fmt::Debug for AuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthConfig")
            .field("bot_token", &self.bot_token.as_ref().map(|_| "***"))
            .field("dev_login", &self.dev_login)
            .field("max_age_secs", &self.max_age_secs)
            .finish()
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        AuthConfig { bot_token: None, dev_login: false, max_age_secs: 86_400 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthError {
    Disabled,
    Malformed,
    BadSignature,
    Expired,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AuthError::Disabled => "kirish sozlanmagan",
            AuthError::Malformed => "kirish ma'lumoti noto'g'ri",
            AuthError::BadSignature => "kirish imzosi mos kelmadi",
            AuthError::Expired => "kirish muddati tugagan, Mini App'ni qayta oching",
        })
    }
}

impl std::error::Error for AuthError {}

const MAX_INIT_DATA: usize = 8192;
const MAX_FIELDS: usize = 40;
const MAX_NAME_CHARS: usize = 32;

/// Ismni tozalash: ortiqcha bo'shliqlar va boshqaruv belgilari olib tashlanadi,
/// uzunlik cheklanadi. HTML ekranlash mijozda bajariladi.
pub fn clean_name(raw: &str) -> String {
    let joined = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = joined.chars().filter(|c| !c.is_control()).take(MAX_NAME_CHARS).collect();
    if name.is_empty() {
        "O‘yinchi".to_string()
    } else {
        name
    }
}

/// Surat manzili mijozlarga ham yuboriladi: faqat https va xavfsiz belgilar
/// (HTML yoki CSS ichida muammo bo'lmasin).
pub fn clean_photo(url: &str) -> Option<String> {
    let ok = url.len() <= 300
        && url.strip_prefix("https://").is_some_and(|r| r.contains('/'))
        && url.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~:/?&=%+,@!".contains(&b));
    ok.then(|| url.to_string())
}

pub fn authenticate(raw: &str, config: &AuthConfig, now_unix: u64) -> Result<Session, AuthError> {
    if let Some(rest) = raw.strip_prefix("dev:") {
        if !config.dev_login {
            return Err(AuthError::Disabled);
        }
        let session = dev_login(rest)?;
        if is_yandex(session.player.id) {
            return Err(AuthError::Malformed);
        }
        return Ok(session);
    }
    let token = config.bot_token.as_deref().filter(|t| !t.is_empty()).ok_or(AuthError::Disabled)?;
    if raw.is_empty() || raw.len() > MAX_INIT_DATA {
        return Err(AuthError::Malformed);
    }

    let mut fields: Vec<(String, String)> = Vec::new();
    let mut seen = HashSet::new();
    for (k, v) in form_urlencoded::parse(raw.as_bytes()) {
        if fields.len() >= MAX_FIELDS || !seen.insert(k.to_string()) {
            return Err(AuthError::Malformed);
        }
        fields.push((k.into_owned(), v.into_owned()));
    }
    let hash = fields.iter().find(|(k, _)| k == "hash").map(|(_, v)| v.clone()).ok_or(AuthError::Malformed)?;
    let hash = hex::decode(hash).map_err(|_| AuthError::Malformed)?;
    let mut rest: Vec<&(String, String)> = fields.iter().filter(|(k, _)| k != "hash").collect();
    rest.sort_by(|a, b| a.0.cmp(&b.0));
    let check = rest.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");

    let mut secret = <HmacSha256 as KeyInit>::new_from_slice(b"WebAppData").expect("har qanday uzunlik");
    secret.update(token.as_bytes());
    let secret = secret.finalize().into_bytes();
    let mut mac = <HmacSha256 as KeyInit>::new_from_slice(&secret).expect("har qanday uzunlik");
    mac.update(check.as_bytes());
    mac.verify_slice(&hash).map_err(|_| AuthError::BadSignature)?;

    let get = |key: &str| fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    let auth_date: u64 = get("auth_date").and_then(|v| v.parse().ok()).ok_or(AuthError::Malformed)?;
    if auth_date > now_unix + 60 || now_unix.saturating_sub(auth_date) > config.max_age_secs {
        return Err(AuthError::Expired);
    }
    let user: serde_json::Value =
        serde_json::from_str(get("user").ok_or(AuthError::Malformed)?).map_err(|_| AuthError::Malformed)?;
    let id = user.get("id").and_then(|v| v.as_i64()).filter(|&id| id > 0).ok_or(AuthError::Malformed)?;
    let first = user.get("first_name").and_then(|v| v.as_str()).unwrap_or("");
    let last = user.get("last_name").and_then(|v| v.as_str()).unwrap_or("");
    Ok(Session {
        player: PlayerInfo {
            id,
            name: clean_name(&format!("{first} {last}")),
            photo: user.get("photo_url").and_then(|v| v.as_str()).and_then(clean_photo),
            gold: false,
        },
        lang: None,
        username: user
            .get("username")
            .and_then(|v| v.as_str())
            .filter(|u| u.len() <= 32 && u.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
            .map(str::to_string),
        start_param: get("start_param").map(|s| s.chars().take(64).collect()),
    })
}

fn dev_login(rest: &str) -> Result<Session, AuthError> {
    let (num, name) = rest.split_once(':').ok_or(AuthError::Malformed)?;
    let num: i64 = num.parse().map_err(|_| AuthError::Malformed)?;
    if !(1..=1_000_000).contains(&num) {
        return Err(AuthError::Malformed);
    }
    // Sinovda surat ham berish mumkin: `dev:7:Ism|https://…`.
    let (name, photo) = name.split_once('|').map_or((name, None), |(n, p)| (n, clean_photo(p)));
    Ok(Session {
        player: PlayerInfo { id: -num, name: clean_name(name), photo, gold: false },
        lang: None,
        username: None,
        start_param: None,
    })
}

#[cfg(test)]
pub(crate) fn sign_for_test(fields: &[(&str, String)], token: &str) -> String {
    let mut sorted: Vec<&(&str, String)> = fields.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    let check = sorted.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");
    let mut secret = <HmacSha256 as KeyInit>::new_from_slice(b"WebAppData").unwrap();
    secret.update(token.as_bytes());
    let secret = secret.finalize().into_bytes();
    let mut mac = <HmacSha256 as KeyInit>::new_from_slice(&secret).unwrap();
    mac.update(check.as_bytes());
    let hash = hex::encode(mac.finalize().into_bytes());
    let mut out = form_urlencoded::Serializer::new(String::new());
    for (k, v) in fields {
        out.append_pair(k, v);
    }
    out.append_pair("hash", &hash);
    out.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "123:dummy";
    const NOW: u64 = 1_800_000_000;

    fn config() -> AuthConfig {
        AuthConfig { bot_token: Some(TOKEN.into()), dev_login: false, max_age_secs: 86_400 }
    }

    fn signed(age: i64, user: &str) -> String {
        let fields = vec![
            ("user", user.to_string()),
            ("auth_date", ((NOW as i64) - age).to_string()),
            ("start_param", "join_AB12CD".to_string()),
            ("signature", "abc".to_string()),
        ];
        sign_for_test(&fields, TOKEN)
    }

    const ALI: &str = r#"{"id":15,"first_name":"Ali <3","last_name":"  Valiyev ","language_code":"uz"}"#;

    #[test]
    fn valid_init_data() {
        let s = authenticate(&signed(0, ALI), &config(), NOW).unwrap();
        assert_eq!(s.player, PlayerInfo::new(15, "Ali <3 Valiyev"));
        assert_eq!(s.lang, None, "Telegram ilovasining tili tanlov emas");
        assert_eq!(s.start_param.as_deref(), Some("join_AB12CD"));
    }

    #[test]
    fn rejects_bad_data() {
        let good = signed(0, ALI);
        let cases = [
            ("bo'sh", String::new()),
            ("eski", signed(86_401, ALI)),
            ("kelajakdan", signed(-120, ALI)),
            ("o'zgartirilgan", good.replace("Ali", "Vali")),
            ("takroriy maydon", format!("{good}&user=88")),
            ("id matn", signed(0, r#"{"id":"15"}"#)),
            ("id manfiy", signed(0, r#"{"id":-5}"#)),
            ("hash yo'q", "user=1&auth_date=1".to_string()),
            ("juda uzun", "a=x&".repeat(3000)),
            ("dev o'chiq", "dev:1:Ali".to_string()),
        ];
        for (why, raw) in cases {
            assert!(authenticate(&raw, &config(), NOW).is_err(), "{why}");
        }
    }

    #[test]
    fn missing_token_disables_telegram_login() {
        let cfg = AuthConfig { bot_token: None, ..config() };
        assert_eq!(authenticate(&signed(0, ALI), &cfg, NOW), Err(AuthError::Disabled));
    }

    #[test]
    fn dev_login_only_when_enabled() {
        let cfg = AuthConfig { bot_token: None, dev_login: true, max_age_secs: 1 };
        let s = authenticate("dev:7:Madina", &cfg, NOW).unwrap();
        assert_eq!(s.player, PlayerInfo::new(-7, "Madina"));
        assert!(authenticate("dev:0:X", &cfg, NOW).is_err());
        assert!(authenticate("dev:abc", &cfg, NOW).is_err());
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("  a \n\t b  "), "a b");
        assert_eq!(clean_name(""), "O‘yinchi");
        assert_eq!(clean_name(&"x".repeat(100)).chars().count(), 32);
    }

    #[test]
    fn photo_comes_only_as_a_safe_link() {
        let user = |p: &str| format!(r#"{{"id":15,"first_name":"Ali","photo_url":"{p}"}}"#);
        let photo = |p: &str| authenticate(&signed(0, &user(p)), &config(), NOW).unwrap().player.photo;
        let good = "https://t.me/i/userpic/320/AbC-_1.jpg";
        assert_eq!(photo(good).as_deref(), Some(good));
        for bad in ["http://t.me/a.jpg", "https://x", "javascript:alert(1)", "https://t.me/a')b", "https://t.me/a b"] {
            assert_eq!(photo(bad), None, "{bad}");
        }
    }
}

// Reserved identity range; Telegram IDs are verified positive above.
pub fn is_yandex(id: i64) -> bool {
    id <= -1_000_000_000_000
}

pub fn yandex_token(id: i64, secret: &str) -> Result<String, AuthError> {
    if !is_yandex(id) || secret.len() < 32 {
        return Err(AuthError::Disabled);
    }
    let body = format!("yx1:{id}");
    let mut mac = <HmacSha256 as KeyInit>::new_from_slice(secret.as_bytes()).map_err(|_| AuthError::Disabled)?;
    mac.update(body.as_bytes());
    Ok(format!("{}:{}", body, hex::encode(mac.finalize().into_bytes())))
}

pub fn yandex_session(raw: &str, secret: &str) -> Result<Session, AuthError> {
    if secret.len() < 32 || raw.len() > 150 {
        return Err(AuthError::Disabled);
    }
    let (body, signature) = raw.rsplit_once(':').ok_or(AuthError::Malformed)?;
    let id: i64 = body
        .strip_prefix("yx1:")
        .and_then(|s| s.parse().ok())
        .filter(|&id| is_yandex(id))
        .ok_or(AuthError::Malformed)?;
    let signature = hex::decode(signature).map_err(|_| AuthError::Malformed)?;
    let mut mac = <HmacSha256 as KeyInit>::new_from_slice(secret.as_bytes()).map_err(|_| AuthError::Disabled)?;
    mac.update(body.as_bytes());
    mac.verify_slice(&signature).map_err(|_| AuthError::BadSignature)?;
    Ok(Session { player: PlayerInfo::new(id, "Player"), lang: None, username: None, start_param: None })
}

#[cfg(test)]
mod yandex_tests {
    use super::*;
    #[test]
    fn signed_identity_cannot_be_changed() {
        let key = "test-only-secret-at-least-32-characters";
        let token = yandex_token(-1_000_000_000_001, key).unwrap();
        assert!(is_yandex(yandex_session(&token, key).unwrap().player.id));
        assert!(yandex_session(&token.replace("000001", "000002"), key).is_err());
        assert!(yandex_session(&token, "another-secret-at-least-32-characters").is_err());
        assert!(yandex_token(123, key).is_err());
        assert!(!is_yandex(123));
    }
}
