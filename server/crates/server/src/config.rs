//! Muhit o'zgaruvchilaridan sozlama o'qish. Maxfiy qiymatlar (bot tokeni)
//! faqat muhitdan keladi: kodda ham, repoda ham saqlanmaydi.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use crate::auth::AuthConfig;
use crate::relay::RelayConfig;
use crate::table::Timing;
use crate::telegram::TelegramConfig;

#[derive(Clone, Debug)]
pub struct Config {
    pub addr: SocketAddr,
    pub auth: AuthConfig,
    pub static_dir: Option<PathBuf>,
    pub timing: Timing,
    pub max_tables: usize,
    /// Bot tokeni va ochiq manzil bo'lsa Telegram bot yoqiladi.
    pub telegram: Option<TelegramConfig>,
    /// Egalar: Telegram raqamlari (`ADMIN_IDS`). Adminlarni ular qo'shadi.
    pub admin_ids: Vec<i64>,
    /// Xabar yozadigan AI manzili. Bo'sh bo'lsa Google; testda soxta server.
    pub ai_api: Option<String>,
    /// Ovozli stol vositachisi. Kalit bo'lmasa ovoz faqat to'g'ridan-to'g'ri ulanadi.
    pub relay: Option<RelayConfig>,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let port: u16 = var("PORT").map_or(Ok(8080), |p| p.parse().map_err(|_| format!("PORT noto'g'ri: {p}")))?;
        let bind = var("BIND").unwrap_or_else(|| "0.0.0.0".into());
        let addr: SocketAddr = format!("{bind}:{port}").parse().map_err(|_| format!("BIND noto'g'ri: {bind}"))?;
        let turn: u64 = var("TURN_TIMEOUT_SECS")
            .map_or(Ok(30), |v| v.parse().map_err(|_| "TURN_TIMEOUT_SECS raqam bo'lishi kerak".to_string()))?;
        if !(10..=120).contains(&turn) {
            return Err("TURN_TIMEOUT_SECS 10 dan 120 gacha bo'lishi kerak".into());
        }
        let tour_join: u64 = var("TOUR_JOIN_SECS")
            .map_or(Ok(180), |v| v.parse().map_err(|_| "TOUR_JOIN_SECS raqam bo'lishi kerak".to_string()))?;
        if !(5..=900).contains(&tour_join) {
            return Err("TOUR_JOIN_SECS 5 dan 900 gacha bo'lishi kerak".into());
        }
        let max_tables: usize = var("MAX_TABLES")
            .map_or(Ok(2000), |v| v.parse().map_err(|_| "MAX_TABLES raqam bo'lishi kerak".to_string()))?;
        // Render ochiq manzilni RENDER_EXTERNAL_URL orqali o'zi beradi.
        let public_url = var("PUBLIC_URL").or_else(|| var("RENDER_EXTERNAL_URL"));
        if let Some(url) = &public_url {
            if !url.starts_with("https://") && !url.starts_with("http://localhost") {
                return Err(format!("PUBLIC_URL https:// bilan boshlanishi kerak: {url}"));
            }
        }
        let telegram = match (var("BOT_TOKEN"), public_url) {
            (Some(token), Some(public_url)) => Some(TelegramConfig {
                token,
                public_url,
                api_base: var("TELEGRAM_API").unwrap_or_else(|| "https://api.telegram.org".into()),
                mini_app: var("MINI_APP_NAME"),
            }),
            _ => None,
        };
        let admin_ids = var("ADMIN_IDS")
            .map(|v| {
                v.split([',', ' ', ';'])
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse::<i64>().map_err(|_| format!("ADMIN_IDS da noto'g'ri raqam: {s}")))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        Ok(Config {
            addr,
            admin_ids,
            telegram,
            ai_api: var("GEMINI_API"),
            relay: match (var("TURN_KEY_ID"), var("TURN_KEY_SECRET")) {
                (Some(key), Some(secret)) => Some(RelayConfig { key, secret, api: var("TURN_API") }),
                _ => None,
            },
            auth: AuthConfig {
                bot_token: var("BOT_TOKEN"),
                dev_login: var("DEV_LOGIN").as_deref() == Some("1"),
                ..AuthConfig::default()
            },
            static_dir: var("STATIC_DIR").map(PathBuf::from),
            timing: Timing {
                turn_timeout: Duration::from_secs(turn),
                tour_join: Duration::from_secs(tour_join),
                ..Timing::default()
            },
            max_tables,
        })
    }
}
