//! HTTP marshrutlari.

use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, HeaderValue};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::auth::AuthConfig;
use crate::bank::Bank;
use crate::battle::BattleNow;
use crate::config::Config;
use crate::group::{change, tell_hidden, wants_call, Groups};
use crate::grouptable::{added, wants_table};
use crate::hub::Hub;
use crate::registry::Registry;
use crate::relay::Relay;
use crate::social::Social;
use crate::telegram::{
    ad_visit, entered, greets, same_secret, service_message, wants_battle, wants_start, wants_top, Telegram, Update,
};
use crate::tour::{Deps, Tours};
use crate::webjs::WebAppJs;
use crate::writer::Writer;
use crate::ws;

pub struct AppState {
    pub mafia: Option<Arc<crate::mafia_bridge::MafiaBridge>>,
    pub auth: AuthConfig,
    pub registry: Arc<Registry>,
    pub telegram: Option<Arc<Telegram>>,
    pub bank: Bank,
    /// `ADMIN_IDS`: egalar.
    pub owners: Vec<i64>,
    /// Hozir ulangan WebSocket'lar.
    pub online: std::sync::atomic::AtomicI64,
    pub hub: Arc<Hub>,
    pub social: Arc<Social>,
    pub tours: Tours,
    /// Mini App versiyasi: `index.html` dagi `app.js?v=…`.
    pub web: Option<String>,
    /// Telegram skripti nusxasi (`/telegram-web-app.js`).
    pub web_app_js: Arc<WebAppJs>,
    /// Majburiy kanal va guruhlar tekshiruvi.
    pub gate: crate::gate::Gate,
    /// Kirishda a'zolikni oldindan tekshirish: bir vaqtda shuncha odam uchun.
    pub precheck: Arc<tokio::sync::Semaphore>,
    pub groups: Groups,
    /// Ovozli stol vositachisi.
    pub relay: Option<Arc<Relay>>,
}

/// Xotiradagi tanga daftari bilan (sinov va mahalliy ishga tushirish).
pub fn state(config: &Config) -> Arc<AppState> {
    state_with_bank(config, Bank::memory())
}

pub fn state_with_bank(config: &Config, bank: Bank) -> Arc<AppState> {
    let telegram = config.telegram.clone().map(Telegram::new);
    let hub = Arc::new(Hub::default());
    let secret = config.auth.bot_token.as_deref().unwrap_or_default();
    let writer = Writer::new(bank.clone(), secret, config.ai_api.clone());
    let social = Social::new(bank.clone(), Arc::clone(&hub), telegram.clone(), writer);
    let registry = Registry::new(config.timing, config.max_tables, bank.clone(), Arc::clone(&social));
    registry.set_owners(&config.admin_ids);
    let tours = Tours::start(Deps {
        bank: bank.clone(),
        registry: Arc::clone(&registry),
        hub: Arc::clone(&hub),
        telegram: telegram.clone(),
        join_window: config.timing.tour_join,
        start_in: config.timing.tour_start,
    });
    Arc::new(AppState {
        mafia: crate::mafia_bridge::MafiaBridge::from_env(),
        auth: config.auth.clone(),
        registry,
        telegram,
        bank,
        owners: config.admin_ids.clone(),
        online: Default::default(),
        hub,
        social,
        tours,
        web: config.static_dir.as_deref().and_then(web_version),
        web_app_js: Default::default(),
        gate: Default::default(),
        precheck: Arc::new(tokio::sync::Semaphore::new(4)),
        groups: Default::default(),
        relay: config.relay.clone().map(Relay::start),
    })
}

fn web_version(dir: &std::path::Path) -> Option<String> {
    let page = std::fs::read_to_string(dir.join("index.html")).ok()?;
    let v: String = page.split_once("app.js?v=")?.1.chars().take_while(char::is_ascii_alphanumeric).collect();
    (!v.is_empty()).then_some(v)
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

/// Mini App uchun ochiq sozlama: taklif havolasini yasashga bot nomi kerak. Sahifa ochilishi bilan
/// so'raladi, shuning uchun bazani ham shu uyg'otadi (holat tekshiruvi `/health` esa uyg'otmaydi).
async fn client_config(State(app): State<Arc<AppState>>) -> Json<serde_json::Value> {
    app.bank.wake();
    let tg = app.telegram.as_ref();
    Json(json!({
        "bot": tg.and_then(|t| t.username()),
        "app": tg.and_then(|t| t.mini_app()),
    }))
}

async fn web_app_js(State(app): State<Arc<AppState>>, headers: HeaderMap) -> axum::response::Response {
    app.web_app_js.respond(&headers)
}

/// Odam ilovada tanlagan til shuncha kutiladi, kechiksa javob o'zbekcha ketadi.
const LANG_WAIT: std::time::Duration = std::time::Duration::from_secs(1);
/// `/start` javobi bazani ko'pi bilan shuncha kutadi.
const START_WAIT: std::time::Duration = std::time::Duration::from_secs(4);

/// Telegram xabarlari. Maxfiy sarlavha mos kelmasa 401. Javob darhol
/// qaytadi, botning javobi alohida vazifada yuboriladi.
async fn webhook(State(app): State<Arc<AppState>>, headers: HeaderMap, body: axum::body::Bytes) -> StatusCode {
    let Some(tg) = app.telegram.clone() else { return StatusCode::NOT_FOUND };
    let given = headers.get("x-telegram-bot-api-secret-token").and_then(|v| v.to_str().ok()).unwrap_or("");
    if !same_secret(given, tg.secret()) {
        return StatusCode::UNAUTHORIZED;
    }
    if let Some(bridge) = app.mafia.as_ref() {
        if let Ok(raw) = serde_json::from_slice::<serde_json::Value>(&body) {
            use crate::mafia_bridge::{self, Route};
            match mafia_bridge::route(&raw, tg.username().as_deref()) {
                Route::Choose => {
                    mafia_bridge::choose(&app, &raw).await;
                    return StatusCode::OK;
                }
                Route::CardChoice(game) => {
                    mafia_bridge::card_choice(&app, &raw, game).await;
                    return StatusCode::OK;
                }
                Route::Mafia => {
                    return if bridge.forward(&raw, false).await.is_ok() {
                        StatusCode::OK
                    } else {
                        StatusCode::SERVICE_UNAVAILABLE
                    }
                }
                Route::Passive => {
                    // A Mafia outage must not delay card subscription/contact updates.
                    let bridge = Arc::clone(bridge);
                    tokio::spawn(async move {
                        let _ = bridge.forward(&raw, true).await;
                    });
                }
                Route::Cards => {}
            }
        }
    }
    if let Ok(mut update) = serde_json::from_slice::<Update>(&body) {
        tokio::spawn(async move {
            let chosen = match update.private_from() {
                Some(id) => tokio::time::timeout(LANG_WAIT, app.bank.contact(id)).await,
                None => Ok(Ok(None)),
            };
            update.speak(chosen.ok().and_then(Result::ok).flatten().and_then(|c| c.0));
            if let Some(cb) = update.callback_query.as_ref() {
                if crate::grouptable::ours(cb) {
                    return app.social.group_tables.pressed(&app.registry, cb).await;
                }
                return app.social.inviter.pressed(cb).await;
            }
            let (c, ids) = (change(&update), crate::gate::touched(&update));
            if c.is_some() || !ids.is_empty() {
                // Guruhda kim borligini yozish javobni kutdirmaydi.
                let app = Arc::clone(&app);
                let moved = update.chat_member.is_some()
                    || update.message.as_ref().is_some_and(|m| {
                        m.chat.kind == "private" || m.left_chat_member.is_some() || !m.new_chat_members.is_empty()
                    });
                tokio::spawn(async move {
                    if let Some(c) = c {
                        app.groups.note(&app.bank, c).await;
                    }
                    crate::gate::recheck(&app, ids, moved).await;
                });
            }
            if let Some(call) = wants_call(&update, tg.username().as_deref()) {
                // Faqat o'z guruhimizda va faqat o'yin egasi yoki adminlari, qolganida bot jim turadi.
                if !app.groups.is_home(&app.bank, call.ask.chat_id).await {
                    return;
                }
                if call.hidden {
                    return tell_hidden(&tg, &call.ask).await;
                }
                let who = call.ask.from;
                if app.owners.contains(&who) || app.bank.is_admin(who).await.unwrap_or(false) {
                    app.groups.call(&tg, &app.bank, &call).await;
                }
                return;
            }
            let bot = tg.username();
            if let Some(ask) = wants_table(&update, bot.as_deref()) {
                return app.social.group_tables.ask(ask.chat_id, ask.from, ask.lang, ask.reply_to).await;
            }
            if let Some((chat, lang)) = added(&update, bot.as_deref(), tg.bot_id()) {
                return app.social.group_tables.greet(chat, lang).await;
            }
            let moved = service_message(&update).map(|(chat, _)| chat);
            if let Some(chat) = moved.or_else(|| entered(&update).map(|(chat, _)| chat)) {
                // Begona guruhda bot kelgan-ketganlarga aralashmaydi.
                if app.groups.home(&app.bank).await.is_some_and(|home| home != chat) {
                    return;
                }
            }
            let until = tokio::time::Instant::now() + START_WAIT;
            // Shaxsiy `/start`: jang ketayotgan bo'lsa salomda u ham bor (holati odatda xotirada turadi).
            let battle = if greets(&update) {
                tokio::time::timeout_at(until, app.social.battles.now()).await.unwrap_or_default()
            } else {
                BattleNow::Unknown
            };
            if let Some((code, who)) = ad_visit(&update) {
                // Hisobga yozish javobni kutdirmaydi.
                let bank = app.bank.clone();
                tokio::spawn(async move {
                    if let Err(e) = bank.source_visit(&code, who).await {
                        tracing::warn!(error = ?e, "reklama havolasi hisobga yozilmadi");
                    }
                });
                // Jang ketayotgan bo'lsa reklama jangga chaqiradi: `viloyat` havolasidagi salom va tugma.
                if let (BattleNow::On { .. }, Some(msg)) = (battle, update.message.as_mut()) {
                    msg.text = Some("/start viloyat".into());
                }
            }
            if let Some(ask) = wants_battle(&update, tg.username().as_deref()) {
                return match app.social.battles.view(ask.from).await {
                    Ok(view) => tg.send_battle(ask, view.as_ref()).await,
                    Err(e) => tracing::warn!(error = ?e, "jang jadvali olinmadi"),
                };
            }
            if let Some(ask) = wants_start(&update) {
                let now = crate::bank::unix_secs();
                // Baza uxlab yotgan yoki javob bermayotgan bo'lsa ham salom kechikmaydi: oddiy javob yetadi.
                let data = async { tokio::join!(app.bank.ref_count(ask.from), app.bank.wallet(ask.from, now)) };
                return match tokio::time::timeout_at(until, data).await {
                    Ok((Ok(count), Ok(w))) => {
                        tg.send_start(&update, &ask, count, w.gold_left_s.div_ceil(86_400), battle).await;
                    }
                    _ => tg.handle(update, battle).await,
                };
            }
            let Some(ask) = wants_top(&update, tg.username().as_deref()) else {
                return tg.handle(update, battle).await;
            };
            match app.bank.week_top(ask.from, 10, crate::bank::unix_secs()).await {
                Ok(top) => tg.send_top(ask, &top).await,
                Err(e) => tracing::warn!(error = ?e, "haftalik ro'yxat olinmadi"),
            }
        });
    }
    StatusCode::OK
}

pub fn router(app: Arc<AppState>, config: &Config) -> Router {
    let mut router = Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws::handler))
        .route("/api/config", get(client_config))
        .route("/telegram-web-app.js", get(web_app_js))
        .route("/telegram/webhook", post(webhook).layer(DefaultBodyLimit::max(256 * 1024)))
        .route(
            "/internal/mafia/{bot}/{method}",
            post(crate::mafia_bridge::proxy).layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        );
    match &config.static_dir {
        Some(dir) => router = router.fallback_service(ServeDir::new(dir)),
        None => router = router.route("/", get(|| async { "KartaXona server ishlayapti. Holat: /health" })),
    }
    router.with_state(app).layer(axum::middleware::from_fn(cache_policy)).layer(TraceLayer::new_for_http())
}

/// Kesh siyosati. Telegram ichidagi brauzer sahifani uzoq keshlaydi, shuning uchun
/// `index.html` va API har safar tekshiriladi (yangi versiya darhol ko'rinadi). Versiyali
/// fayllar (`?v=...`) esa o'zgarmaydi: bir yil keshda turadi va qayta so'ralmaydi
/// (har ochilishda ~50 ta so'rov uzoq serverga bormaydi). Versiyasiz rasm va shriftlar
/// bir kun keshda turadi, keyin fonda yangilanadi.
async fn cache_policy(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let path = req.uri().path().to_owned();
    let versioned = req.uri().query().is_some_and(|q| q.split('&').any(|kv| kv.starts_with("v=")));
    let mut res = next.run(req).await;
    if res.headers().contains_key(header::CACHE_CONTROL) {
        return res;
    }
    let ok = res.status().is_success();
    let value = if ok && versioned && !path.ends_with(".html") && path != "/" {
        "public, max-age=31536000, immutable"
    } else if ok && (path.starts_with("/assets/") || path.starts_with("/fonts/")) {
        "public, max-age=86400, stale-while-revalidate=604800"
    } else {
        "no-cache"
    };
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_version_is_read_from_index() {
        let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web");
        let v = web_version(&web).expect("index.html da app.js?v=… bor");
        assert!(v.parse::<u32>().is_ok_and(|n| n >= 31), "{v}");
        assert_eq!(web_version(std::path::Path::new("/yoq")), None);
    }
}
