//! Optional chat-only Mafia integration. The Karta token never leaves this service.
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::{json, Value};

use crate::app::AppState;
use crate::friends::Start;
use crate::protocol::GameKind;
use crate::telegram::{same_secret, Callback, Lang};

pub const HEADER: &str = "x-mafia-bridge-secret";
pub const METHODS: &[&str] = &[
    "getMe",
    "getChat",
    "getChatMember",
    "getChatAdministrators",
    "sendMessage",
    "sendPhoto",
    "editMessageText",
    "editMessageCaption",
    "editMessageReplyMarkup",
    "deleteMessage",
    "copyMessage",
    "answerCallbackQuery",
    "pinChatMessage",
    "unpinChatMessage",
    "sendInvoice",
    "answerPreCheckoutQuery",
    "createInvoiceLink",
    "restrictChatMember",
    "banChatMember",
    "unbanChatMember",
];

pub struct MafiaBridge {
    pub url: String,
    secret: String,
    http: reqwest::Client,
}

impl MafiaBridge {
    pub fn from_env() -> Option<Arc<Self>> {
        let url = std::env::var("MAFIA_BRIDGE_URL").ok()?.trim_end_matches('/').to_string();
        let secret = std::env::var("MAFIA_BRIDGE_SECRET").ok()?;
        let parsed = reqwest::Url::parse(&url).ok()?;
        let local = matches!(parsed.host_str(), Some("127.0.0.1" | "localhost"));
        if secret.len() < 32 || !(parsed.scheme() == "https" || local && parsed.scheme() == "http") {
            tracing::warn!("Mafia bridge configuration is invalid; card service remains available");
            return None;
        }
        Some(Arc::new(Self {
            url,
            secret,
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(4))
                .timeout(Duration::from_secs(25))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .ok()?,
        }))
    }

    pub fn authorized(&self, headers: &HeaderMap) -> bool {
        headers.get(HEADER).and_then(|x| x.to_str().ok()).is_some_and(|x| same_secret(x, &self.secret))
    }

    pub async fn forward(&self, value: &Value, passive: bool) -> Result<(), ()> {
        let result = self
            .http
            .post(format!("{}/bridge/updates", self.url))
            .header(HEADER, &self.secret)
            .json(&json!({"update": value, "passive": passive}))
            .send()
            .await
            .map_err(|_| ())?;
        if result.status().is_success() {
            Ok(())
        } else {
            Err(())
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Cards,
    Choose,
    CardChoice(GameKind),
    Mafia,
    Passive,
}

/// Reserved card commands/callbacks are never rewritten or forwarded to Mafia.
pub fn route(update: &Value, username: Option<&str>) -> Route {
    if let Some(cb) = update.get("callback_query") {
        return match cb.get("data").and_then(Value::as_str).unwrap_or("") {
            "kxgame:bura" => Route::CardChoice(GameKind::Bura),
            "kxgame:durak" => Route::CardChoice(GameKind::Durak),
            data if data.starts_with("mf:") => Route::Mafia,
            _ => Route::Cards,
        };
    }
    if update
        .pointer("/pre_checkout_query/invoice_payload")
        .and_then(Value::as_str)
        .is_some_and(|s| s.starts_with("mf:"))
        || update
            .pointer("/message/successful_payment/invoice_payload")
            .and_then(Value::as_str)
            .is_some_and(|s| s.starts_with("mf:"))
    {
        return Route::Mafia;
    }
    let Some(message) = update.get("message") else { return Route::Cards };
    if message.pointer("/from/is_bot").and_then(Value::as_bool) == Some(true) {
        return Route::Cards;
    }
    let text = message.get("text").and_then(Value::as_str).unwrap_or("");
    if let Some(first) = text.split_whitespace().next().and_then(|s| s.strip_prefix('/')) {
        let (cmd, at) = first.split_once('@').map_or((first, None), |(c, a)| (c, Some(a)));
        if at.is_some_and(|at| !username.is_some_and(|u| at.eq_ignore_ascii_case(u))) {
            return Route::Cards;
        }
        if matches!(cmd, "game" | "oyin") {
            return Route::Choose;
        }
        if cmd == "start" && text.split_whitespace().nth(1).is_some_and(|s| s.starts_with("mf_")) {
            return Route::Mafia;
        }
        if MAFIA_COMMANDS.contains(&cmd) {
            return Route::Mafia;
        }
        return Route::Cards;
    }
    if !text.is_empty() || message.get("caption").is_some() {
        Route::Passive
    } else {
        Route::Cards
    }
}

pub const MAFIA_COMMANDS: &[&str] = &[
    "mafia",
    "mstart",
    "mgame",
    "mtop",
    "mchaqir",
    "mcall",
    "mrules",
    "mhelp",
    "msettings",
    "mstop",
    "mleave",
    "mextend",
    "mprofile",
    "mshop",
    "mbonus",
    "mparty",
    "mjamoa",
    "mclan",
    "mklan",
    "mroles",
    "mlearn",
    "mcancel",
    "mk",
    "madmin",
    "mgive",
    "mban",
    "munban",
];

pub fn commands(body: &mut Value) {
    let Some(items) = body.get_mut("commands").and_then(Value::as_array_mut) else { return };
    for (command, description) in [
        ("game", "Mafia / Bura / Durak"),
        ("mafia", "Mafia o‘yini"),
        ("mstart", "Mafia partiyasini boshlash"),
        ("mstop", "Mafiani to‘xtatish (admin)"),
        ("msettings", "Mafia guruh sozlamalari"),
        ("mextend", "Mafia ro‘yxat vaqtini uzaytirish"),
        ("mleave", "Mafia ro‘yxatidan chiqish"),
        ("mchaqir", "Mafiaga chaqirish"),
        ("mprofile", "Mafia profilim"),
        ("mshop", "Mafia do‘koni"),
        ("mbonus", "Mafia bonusi"),
        ("mtop", "Mafia reytingi"),
        ("mroles", "Mafia rollari"),
        ("mrules", "Mafia qoidalari"),
        ("mlearn", "Mafiani o‘rganish"),
        ("mparty", "Mafia jamoasi"),
        ("mclan", "Mafia klani"),
        ("madmin", "Mafia admin paneli"),
        ("mcancel", "Mafia amalini bekor qilish"),
    ] {
        items.push(json!({"command":command,"description":description}));
    }
}

pub async fn choose(app: &AppState, update: &Value) {
    let Some(tg) = app.telegram.as_ref() else { return };
    let Some(chat) = update.pointer("/message/chat/id").and_then(Value::as_i64) else { return };
    let _ = tg
        .call(
            "sendMessage",
            json!({"chat_id":chat,"text":"🎮 Qaysi o‘yinni o‘ynaymiz?",
            "reply_markup":{"inline_keyboard":[
                [{"text":"🎭 Mafia","callback_data":"mf:launch"}],
                [{"text":"🃏 Bura","callback_data":"kxgame:bura"},{"text":"🃏 Durak","callback_data":"kxgame:durak"}],
            ]}}),
        )
        .await;
}

pub async fn card_choice(app: &AppState, update: &Value, game: GameKind) {
    let Some(tg) = app.telegram.as_ref() else { return };
    let Some(raw) = update.get("callback_query") else { return };
    let Ok(cb) = serde_json::from_value::<Callback>(raw.clone()) else { return };
    let _ = tg.call("answerCallbackQuery", json!({"callback_query_id":cb.id})).await;
    let Some(message) = cb.message.as_ref() else { return };
    if message.chat.kind == "private" {
        let g = match game {
            GameKind::Bura => "bura",
            GameKind::Durak => "durak",
        };
        let base = tg.app_url(&Start::default());
        let sep = if base.contains('?') { '&' } else { '?' };
        let url = format!("{base}{sep}game={g}");
        let _ = tg
            .call(
                "sendMessage",
                json!({"chat_id":message.chat.id,"text":format!("🃏 {}",if g=="bura"{"Bura"}else{"Durak"}),
            "reply_markup":{"inline_keyboard":[[{"text":"O‘yinni ochish","web_app":{"url":url}}]]}}),
            )
            .await;
    } else {
        app.social.group_tables.ask_game(message.chat.id, cb.from.id, Lang::Uz, Some(message.message_id), game).await;
    }
}

pub async fn proxy(
    State(app): State<Arc<AppState>>,
    Path((bot, method)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, Json<Value>) {
    let fail = |status: StatusCode, message: &str| {
        (status, Json(json!({"ok":false,"description":message,"error_code":status.as_u16()})))
    };
    let Some(bridge) = app.mafia.as_ref() else { return fail(StatusCode::NOT_FOUND, "Mafia bridge disabled") };
    if !bridge.authorized(&headers) {
        return fail(StatusCode::UNAUTHORIZED, "Unauthorized");
    }
    if !bot.starts_with("bot") || !bot.ends_with(":gateway-placeholder") || !METHODS.contains(&method.as_str()) {
        return fail(StatusCode::FORBIDDEN, "Method not permitted");
    }
    let Some(tg) = app.telegram.as_ref() else { return fail(StatusCode::SERVICE_UNAVAILABLE, "Telegram unavailable") };
    let content_type = headers.get("content-type").and_then(|h| h.to_str().ok()).unwrap_or("application/json");
    match tg.proxy_raw(&method, content_type, body).await {
        Ok((status, value)) => (status, Json(value)),
        Err(()) => fail(StatusCode::BAD_GATEWAY, "Telegram request failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn msg(text: &str) -> Value {
        json!({"update_id":1,"message":{"text":text,"from":{"is_bot":false}}})
    }
    #[test]
    fn commands_are_explicit_and_card_commands_are_preserved() {
        assert_eq!(route(&msg("/game"), Some("Kartaxona_bot")), Route::Choose);
        assert_eq!(route(&msg("/game@OtherBot"), Some("Kartaxona_bot")), Route::Cards);
        assert_eq!(route(&msg("/mafia@Kartaxona_bot"), Some("Kartaxona_bot")), Route::Mafia);
        for c in ["/start", "/top", "/help", "/oyna", "/chaqir", "/mafiarandom"] {
            assert_eq!(route(&msg(c), None), Route::Cards);
        }
        for cmd in MAFIA_COMMANDS {
            assert_eq!(route(&msg(&format!("/{cmd}")), None), Route::Mafia);
        }
        assert_eq!(route(&msg("/start mf_join_-100123"), None), Route::Mafia);
    }
    #[test]
    fn callbacks_payments_and_plain_text_are_scoped() {
        assert_eq!(route(&json!({"callback_query":{"data":"gp:o"}}), None), Route::Cards);
        assert_eq!(route(&json!({"callback_query":{"data":"mf:vt:game:42"}}), None), Route::Mafia);
        assert_eq!(route(&json!({"callback_query":{"data":"kxgame:durak"}}), None), Route::CardChoice(GameKind::Durak));
        assert_eq!(route(&json!({"pre_checkout_query":{"invoice_payload":"mf:dia_10"}}), None), Route::Mafia);
        assert_eq!(route(&json!({"pre_checkout_query":{"invoice_payload":"other"}}), None), Route::Cards);
        assert_eq!(route(&msg("hello"), None), Route::Passive);
        for forbidden in ["getUpdates", "setWebhook", "deleteWebhook", "setChatMenuButton", "setMyCommands", "logOut"] {
            assert!(!METHODS.contains(&forbidden));
        }
    }

    #[tokio::test]
    async fn proxy_auth_method_restriction_and_raw_body() {
        use crate::{app, auth::AuthConfig, config::Config, table::Timing, telegram::TelegramConfig};
        use axum::{routing::post, Router};
        async fn upstream(Path((bot, method)): Path<(String, String)>, headers: HeaderMap, body: Bytes) -> Json<Value> {
            assert_eq!(bot, "bot123:OFFLINE");
            assert_eq!(method, "sendMessage");
            assert_eq!(headers.get("content-type").unwrap(), "application/x-www-form-urlencoded");
            assert_eq!(body.as_ref(), b"chat_id=42&text=hello");
            Json(json!({"ok":true,"result":{"message_id":77}}))
        }
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            axum::serve(listener, Router::new().route("/{bot}/{method}", post(upstream))).await.unwrap()
        });
        let config = Config {
            addr: "127.0.0.1:0".parse().unwrap(),
            auth: AuthConfig::default(),
            static_dir: None,
            timing: Timing::default(),
            max_tables: 10,
            admin_ids: vec![],
            ai_api: None,
            relay: None,
            telegram: Some(TelegramConfig {
                token: "123:OFFLINE".into(),
                public_url: "https://offline.invalid".into(),
                api_base: base,
                mini_app: None,
            }),
        };
        let mut state = app::state(&config);
        let secret = "offline-only-secret-for-bridge-unit-test";
        Arc::get_mut(&mut state).unwrap().mafia = Some(Arc::new(MafiaBridge {
            url: "http://localhost".into(),
            secret: secret.into(),
            http: reqwest::Client::new(),
        }));
        let path = || Path(("bot123:gateway-placeholder".into(), "sendMessage".into()));
        let (status, _) = proxy(State(state.clone()), path(), HeaderMap::new(), Bytes::new()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let mut headers = HeaderMap::new();
        headers.insert(HEADER, secret.parse().unwrap());
        let (status, _) = proxy(
            State(state.clone()),
            Path(("bot123:gateway-placeholder".into(), "setWebhook".into())),
            headers.clone(),
            Bytes::new(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        headers.insert("content-type", "application/x-www-form-urlencoded".parse().unwrap());
        let (status, Json(value)) =
            proxy(State(state), path(), headers, Bytes::from_static(b"chat_id=42&text=hello")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(value["result"]["message_id"], 77);
        task.abort();
    }
}
