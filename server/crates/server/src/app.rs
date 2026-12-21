//! HTTP marshrutlari.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, HeaderValue};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::auth::AuthConfig;
use crate::bank::Bank;
use crate::config::Config;
use crate::hub::Hub;
use crate::registry::Registry;
use crate::telegram::{same_secret, Telegram, Update};
use crate::tour::{Deps, Tours};
use crate::ws;

pub struct AppState {
    pub auth: AuthConfig,
    pub registry: Arc<Registry>,
    pub telegram: Option<Arc<Telegram>>,
    pub bank: Bank,
    /// `ADMIN_IDS`: egalar.
    pub owners: Vec<i64>,
    /// Hozir ulangan WebSocket'lar.
    pub online: std::sync::atomic::AtomicI64,
    pub hub: Arc<Hub>,
    pub tours: Tours,
    /// Majburiy kanallarga a'zoligi yaqinda tasdiqlangan o'yinchilar (Telegram'ga har safar so'ramaslik uchun).
    pub members: std::sync::Mutex<HashMap<i64, std::time::Instant>>,
}

/// Xotiradagi tanga daftari bilan (sinov va mahalliy ishga tushirish).
pub fn state(config: &Config) -> Arc<AppState> {
    state_with_bank(config, Bank::memory())
}

pub fn state_with_bank(config: &Config, bank: Bank) -> Arc<AppState> {
    let registry = Registry::new(config.timing, config.max_tables, bank.clone());
    let telegram = config.telegram.clone().map(Telegram::new);
    let hub = Arc::new(Hub::default());
    let tours = Tours::start(Deps {
        bank: bank.clone(),
        registry: Arc::clone(&registry),
        hub: Arc::clone(&hub),
        telegram: telegram.clone(),
        join_window: config.timing.tour_join,
    });
    Arc::new(AppState {
        auth: config.auth.clone(),
        registry,
        telegram,
        bank,
        owners: config.admin_ids.clone(),
        online: Default::default(),
        hub,
        tours,
        members: Default::default(),
    })
}

/// UptimeRobot va Render tekshiruvi uchun. Maxfiy narsa qaytarmaydi.
async fn health(State(app): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "tables": app.registry.len(),
        "ledger": if app.bank.is_persistent() { "postgres" } else { "memory" },
    }))
}

/// Mini App uchun ochiq sozlama: taklif havolasini yasashga bot nomi kerak.
async fn client_config(State(app): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let tg = app.telegram.as_ref();
    Json(json!({
        "bot": tg.and_then(|t| t.username()),
        "app": tg.and_then(|t| t.mini_app()),
    }))
}

/// Telegram xabarlari. Maxfiy sarlavha mos kelmasa 401. Javob darhol
/// qaytadi, botning javobi alohida vazifada yuboriladi.
async fn webhook(State(app): State<Arc<AppState>>, headers: HeaderMap, body: axum::body::Bytes) -> StatusCode {
    let Some(tg) = app.telegram.clone() else { return StatusCode::NOT_FOUND };
    let given = headers.get("x-telegram-bot-api-secret-token").and_then(|v| v.to_str().ok()).unwrap_or("");
    if !same_secret(given, tg.secret()) {
        return StatusCode::UNAUTHORIZED;
    }
    if let Ok(update) = serde_json::from_slice::<Update>(&body) {
        tokio::spawn(async move { tg.handle(update).await });
    }
    StatusCode::OK
}

pub fn router(app: Arc<AppState>, config: &Config) -> Router {
    let mut router = Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws::handler))
        .route("/api/config", get(client_config))
        .route("/telegram/webhook", post(webhook).layer(DefaultBodyLimit::max(256 * 1024)));
    match &config.static_dir {
        Some(dir) => router = router.fallback_service(ServeDir::new(dir)),
        None => router = router.route("/", get(|| async { "KartaXona server ishlayapti. Holat: /health" })),
    }
    // Telegram ichidagi brauzer sahifani uzoq keshlaydi: har ochilganda server bilan
    // tekshirib olsin (o'zgarmagan fayl 304 bilan tez keladi), shunda yangi versiya darhol ko'rinadi.
    router
        .with_state(app)
        .layer(SetResponseHeaderLayer::if_not_present(header::CACHE_CONTROL, HeaderValue::from_static("no-cache")))
        .layer(TraceLayer::new_for_http())
}
