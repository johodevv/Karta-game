//! Telegram bot: soxta Bot API serveri bilan to'liq tekshiruv.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use kartaxona_server::app;
use kartaxona_server::auth::AuthConfig;
use kartaxona_server::config::Config;
use kartaxona_server::table::Timing;
use kartaxona_server::telegram::{webhook_secret, TelegramConfig};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

type Calls = Arc<Mutex<Vec<(String, Value)>>>;

/// Bot API o'rnida ishlaydigan server: har chaqiruvni yozib oladi.
async fn fake_telegram(calls: Calls) -> String {
    async fn handle(
        State(calls): State<Calls>,
        Path((bot, method)): Path<(String, String)>,
        Json(body): Json<Value>,
    ) -> Json<Value> {
        assert_eq!(bot, "bot123:TEST", "token yo'lda bo'lishi kerak");
        calls.lock().unwrap().push((method.clone(), body));
        let result = if method == "getMe" { json!({"id": 1, "username": "KartaXonaTestBot"}) } else { json!(true) };
        Json(json!({"ok": true, "result": result}))
    }
    let router = Router::new().route("/{bot}/{method}", post(handle)).with_state(calls);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://{addr}")
}

async fn http(addr: std::net::SocketAddr, method: &str, path: &str, headers: &str, body: &str) -> String {
    let mut s = TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn setup_webhook_and_start_reply() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: Some("123:TEST".into()), dev_login: false, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    };
    let state = app::state(&config);
    let tg = state.telegram.clone().unwrap();
    tg.setup().await.unwrap();

    {
        let calls = calls.lock().unwrap();
        let methods: Vec<&str> = calls.iter().map(|(m, _)| m.as_str()).collect();
        assert_eq!(
            methods,
            ["getMe", "setWebhook", "setMyCommands", "setMyCommands", "setMyCommands", "setChatMenuButton"]
        );
        let hook = &calls[1].1;
        assert_eq!(hook["url"], "https://kartaxona.example/telegram/webhook");
        assert_eq!(hook["secret_token"], webhook_secret("123:TEST"));
        assert_eq!(hook["allowed_updates"], json!(["message"]));
        assert_eq!(calls[3].1["language_code"], "ru");
        assert_eq!(calls[5].1["menu_button"]["web_app"]["url"], "https://kartaxona.example/");
    }

    let router = app::router(state, &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let cfg = http(addr, "GET", "/api/config", "", "").await;
    assert!(cfg.contains(r#""bot":"KartaXonaTestBot""#), "{cfg}");
    assert!(cfg.contains(r#""app":"play""#));

    let update = json!({
        "update_id": 7,
        "message": {"message_id": 1, "chat": {"id": 99, "type": "private"},
                    "from": {"id": 99, "first_name": "Ali", "language_code": "uz"}, "text": "/start join_AB23CD"}
    })
    .to_string();
    let denied = http(addr, "POST", "/telegram/webhook", "", &update).await;
    assert!(denied.starts_with("HTTP/1.1 401"), "{denied}");
    let wrong = http(addr, "POST", "/telegram/webhook", "X-Telegram-Bot-Api-Secret-Token: nope\r\n", &update).await;
    assert!(wrong.starts_with("HTTP/1.1 401"));
    let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
    let ok = http(addr, "POST", "/telegram/webhook", &header, &update).await;
    assert!(ok.starts_with("HTTP/1.1 200"), "{ok}");

    // Javob alohida vazifada yuboriladi.
    for _ in 0..50 {
        if calls.lock().unwrap().iter().any(|(m, _)| m == "sendMessage") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let msg = calls.lock().unwrap().iter().find(|(m, _)| m == "sendMessage").map(|(_, b)| b.clone());
    let msg = msg.expect("javob yuborildi");
    assert_eq!(msg["chat_id"], 99);
    assert!(msg["text"].as_str().unwrap().contains("AB23CD"));
    let button = &msg["reply_markup"]["inline_keyboard"][0][0];
    assert_eq!(button["web_app"]["url"], "https://kartaxona.example/?join=AB23CD");

    // Buzilgan JSON ham 200: Telegram qayta-qayta yubormasin.
    let junk = http(addr, "POST", "/telegram/webhook", &header, "{oops").await;
    assert!(junk.starts_with("HTTP/1.1 200"));
}

#[tokio::test]
async fn webhook_is_off_without_token() {
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig::default(),
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        telegram: None,
    };
    let router = app::router(app::state(&config), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let r = http(addr, "POST", "/telegram/webhook", "", "{}").await;
    assert!(r.starts_with("HTTP/1.1 404"), "{r}");
    let cfg = http(addr, "GET", "/api/config", "", "").await;
    assert!(cfg.contains(r#""bot":null"#));
}
