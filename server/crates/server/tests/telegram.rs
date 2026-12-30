//! Telegram bot: soxta Bot API serveri bilan to'liq tekshiruv.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use kartaxona_server::admin::NewChannel;
use kartaxona_server::app;
use kartaxona_server::auth::{AuthConfig, PlayerInfo};
use kartaxona_server::config::Config;
use kartaxona_server::gate;
use kartaxona_server::protocol::{ErrorCode, GameKind, Stage, TableMode, TableSettings, TableSummary};
use kartaxona_server::table::Timing;
use kartaxona_server::telegram::{webhook_secret, TelegramConfig};
use kartaxona_server::tour::{NewTour, TourStatus};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

type Calls = Arc<Mutex<Vec<(String, Value)>>>;

/// Bot API o'rnida ishlaydigan server: har chaqiruvni yozib oladi.
static STARTED: AtomicBool = AtomicBool::new(false);

async fn fake_telegram(calls: Calls) -> String {
    async fn handle(
        State(calls): State<Calls>,
        Path((bot, method)): Path<(String, String)>,
        Json(body): Json<Value>,
    ) -> Json<Value> {
        assert_eq!(bot, "bot123:TEST", "token yo'lda bo'lishi kerak");
        let same = {
            let mut calls = calls.lock().unwrap();
            calls.push((method.clone(), body.clone()));
            calls.iter().filter(|(m, b)| *m == method && b["user_id"] == body["user_id"]).count()
        };
        // Osilib qolgan aloqa: -70 haqidagi dastlabki ikki savolga, -80 ga yozilgan xabarga va «OSILGAN»
        // rasmli taklifga javob kelmaydi.
        let hangs = (body["user_id"] == -70 && same <= 2)
            || body["chat_id"] == -80
            || body["result"]["caption"].as_str().is_some_and(|c| c.contains("OSILGAN"));
        if hangs {
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
        let result = match method.as_str() {
            "getMe" => json!({"id": 123, "username": "KartaXonaTestBot"}),
            // Soxta kanallar: @kanal_test (bot admin), @begona (bot oddiy a'zo).
            "getChat" => match body["chat_id"].as_str() {
                Some("@kanal_test") => {
                    json!({"id": -100777, "type": "channel", "title": "Test kanal", "username": "kanal_test"})
                }
                Some("@begona") => json!({"id": -100888, "type": "channel", "title": "Begona", "username": "begona"}),
                _ => return Json(json!({"ok": false, "description": "Bad Request: chat not found"})),
            },
            "getChatMember" => {
                let user = body["user_id"].as_i64().unwrap();
                let chat = body["chat_id"].as_i64().unwrap();
                if user == -60 {
                    return Json(json!({"ok": false, "description": "Bad Request: PARTICIPANT_ID_INVALID"}));
                }
                if user == -61 {
                    return Json(json!({"ok": false, "description": "Bad Request: member not found"}));
                }
                let status = match (chat, user) {
                    (-100777, 123) => "administrator",
                    (-100888, 123) => "member",
                    (_, -1 | -70) => "member",
                    // Guruh: 301..=307 ichida, 308 chiqib ketgan.
                    (-100999, 301..=307) => "member",
                    _ => "left",
                };
                json!({"status": status, "user": {"id": user, "is_bot": false, "first_name": format!("Odam {user}")}})
            }
            "savePreparedInlineMessage" => {
                let pic = body["result"]["type"] == "photo";
                if pic && body["result"]["caption"].as_str().unwrap().contains("RASMSIZ") {
                    return Json(json!({"ok": false, "description": "Bad Request: failed to get HTTP URL content"}));
                }
                json!({"id": if pic { "pic1" } else { "prep1" }, "expiration_date": 1})
            }
            "getChatMemberCount" => json!(40),
            // -62 botda START bosmagan (guruhda bo'lsa ham).
            "sendChatAction" if body["chat_id"] == -62 && !STARTED.load(Ordering::Relaxed) => {
                return Json(json!({"ok": false,
                    "description": "Forbidden: bot can't initiate conversation with a user"}));
            }
            "getChatAdministrators" => json!([
                {"status": "creator", "user": {"id": 900, "is_bot": false, "first_name": "Ega"}},
                {"status": "administrator", "user": {"id": 310, "is_bot": false, "first_name": "Admin"}},
                {"status": "administrator", "user": {"id": 123, "is_bot": true, "first_name": "Bot"}},
            ]),
            "sendMessage" => json!({"message_id": 1000 + calls.lock().unwrap().len()}),
            "sendPhoto" if body["caption"].as_str().is_some_and(|c| c.contains("Rasmsiz")) => {
                return Json(json!({"ok": false, "description": "Bad Request: failed to get HTTP URL content"}));
            }
            "sendPhoto" => json!({"message_id": 1000 + calls.lock().unwrap().len(),
                "photo": [{"file_id": "kichik"}, {"file_id": "katta"}]}),
            _ => json!(true),
        };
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
        admin_ids: vec![],
        ai_api: None,
        relay: None,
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
            [
                "getMe",
                "setWebhook",
                "setMyCommands",
                "setMyCommands",
                "setMyCommands",
                "setMyCommands",
                "setMyCommands",
                "setMyCommands",
                "setChatMenuButton"
            ]
        );
        let hook = &calls[1].1;
        assert_eq!(hook["url"], "https://kartaxona.example/telegram/webhook");
        assert_eq!(hook["secret_token"], webhook_secret("123:TEST"));
        assert_eq!(hook["allowed_updates"], json!(["message", "chat_member", "callback_query"]));
        assert_eq!(calls[3].1["language_code"], "ru");
        // Guruhlarda birinchi buyruq stol ochadi.
        for c in &calls[5..8] {
            assert_eq!(
                (&c.1["scope"]["type"], &c.1["commands"][0]["command"]),
                (&json!("all_group_chats"), &json!("oyna"))
            );
        }
        assert_eq!(calls[8].1["menu_button"]["web_app"]["url"], "https://kartaxona.example/");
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

    // Guruh: «start kartaxona bot» ga javob, tugma havola (guruhda web_app ishlamaydi).
    let group = json!({
        "update_id": 8,
        "message": {"message_id": 41, "chat": {"id": -100555, "type": "supergroup"},
                    "from": {"id": 98, "first_name": "Vali", "language_code": "uz"}, "text": "start kartaxona bot"}
    })
    .to_string();
    let chatter = json!({
        "update_id": 9,
        "message": {"message_id": 42, "chat": {"id": -100555, "type": "supergroup"},
                    "from": {"id": 98, "first_name": "Vali"}, "text": "bugun kim o'ynaydi?"}
    })
    .to_string();
    assert!(http(addr, "POST", "/telegram/webhook", &header, &chatter).await.starts_with("HTTP/1.1 200"));
    assert!(http(addr, "POST", "/telegram/webhook", &header, &group).await.starts_with("HTTP/1.1 200"));
    let in_group =
        || calls.lock().unwrap().iter().filter(|(m, b)| m == "sendMessage" && b["chat_id"] == -100555).count();
    for _ in 0..50 {
        if in_group() > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(in_group(), 1, "oddiy gapga javob yo'q, chaqiruvga bitta javob");
    let msg =
        calls.lock().unwrap().iter().find(|(m, b)| m == "sendMessage" && b["chat_id"] == -100555).unwrap().1.clone();
    assert_eq!(msg["reply_parameters"]["message_id"], 41);
    assert!(msg["text"].as_str().unwrap().starts_with("Salom, Vali!"));
    assert_eq!(msg["reply_markup"]["inline_keyboard"][0][0]["url"], "https://t.me/KartaXonaTestBot/play");

    // `/top` guruhda: ketma-ket so'ralsa bitta javob, sarlavha qalin, tugma havola.
    let top = |id: i64| {
        json!({
            "update_id": id,
            "message": {"message_id": id, "chat": {"id": -100555, "type": "supergroup"},
                        "from": {"id": 98, "first_name": "Vali", "language_code": "uz"}, "text": "/top@KartaXonaTestBot"}
        })
        .to_string()
    };
    for id in [43, 44] {
        assert!(http(addr, "POST", "/telegram/webhook", &header, &top(id)).await.starts_with("HTTP/1.1 200"));
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    let tops: Vec<Value> = calls
        .lock()
        .unwrap()
        .iter()
        .filter(|(m, b)| m == "sendMessage" && b["text"].as_str().is_some_and(|t| t.starts_with("🏆")))
        .map(|(_, b)| b.clone())
        .collect();
    assert_eq!(tops.len(), 1, "{tops:?}");
    assert_eq!(tops[0]["reply_parameters"]["message_id"], 43);
    assert_eq!(tops[0]["entities"][0]["type"], "bold");
    assert_eq!(tops[0]["reply_markup"]["inline_keyboard"][0][0]["url"], "https://t.me/KartaXonaTestBot/play");

    // Guruhga yangi kelgan: kutib olish xabari, ikki tugma; keyingisida eskisi o'chiriladi.
    let join = |id: i64, name: &str| {
        json!({
            "update_id": 10 + id,
            "message": {"message_id": 50 + id, "chat": {"id": -100555, "type": "supergroup"},
                        "from": {"id": id, "first_name": name},
                        "new_chat_members": [{"id": id, "is_bot": false, "first_name": name, "language_code": "uz"}]}
        })
        .to_string()
    };
    let welcomes = || {
        calls
            .lock()
            .unwrap()
            .iter()
            .filter(|(m, b)| m == "sendMessage" && b["text"].as_str().is_some_and(|t| t.starts_with("👋")))
            .map(|(_, b)| b.clone())
            .collect::<Vec<_>>()
    };
    assert!(http(addr, "POST", "/telegram/webhook", &header, &join(201, "Gani")).await.starts_with("HTTP/1.1 200"));
    for _ in 0..50 {
        if !welcomes().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let w = welcomes();
    assert_eq!(w.len(), 1);
    assert!(w[0]["text"].as_str().unwrap().starts_with("👋 Xush kelibsiz, Gani!"));
    let kb = &w[0]["reply_markup"]["inline_keyboard"];
    assert_eq!(kb[0][0]["url"], "https://t.me/KartaXonaTestBot/play");
    assert_eq!(kb[1][0]["url"], "https://t.me/KartaXonaTestBot?start=help");
    assert!(http(addr, "POST", "/telegram/webhook", &header, &join(202, "Hasan")).await.starts_with("HTTP/1.1 200"));
    for _ in 0..50 {
        let gone = calls.lock().unwrap().iter().any(|(m, b)| m == "deleteMessage" && b["message_id"] == 252);
        if gone && welcomes().len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(welcomes().len(), 2);
    let deleted: Vec<i64> = calls
        .lock()
        .unwrap()
        .iter()
        .filter(|(m, b)| m == "deleteMessage" && b["chat_id"] == -100555)
        .filter_map(|(_, b)| b["message_id"].as_i64())
        .collect();
    assert!(deleted.contains(&251) && deleted.contains(&252), "«qo'shildi» yozuvlari o'chdi: {deleted:?}");
    assert_eq!(deleted.iter().filter(|&&id| id > 1000).count(), 0, "har kimning kutib olishi o'z joyida qoladi");

    // Katta guruh: «qo'shildi» yozuvi kelmaydi, faqat a'zolik o'zgargani. Ikkalasi kelsa ham salom bitta.
    let silent = |id: i64, name: &str, old: &str, new: &str| {
        let who = |status: &str| json!({"status": status, "user": {"id": id, "is_bot": false, "first_name": name}});
        json!({"update_id": 500 + id, "chat_member": {"chat": {"id": -100555, "type": "supergroup"},
            "from": {"id": id, "first_name": name}, "date": 1, "old_chat_member": who(old), "new_chat_member": who(new)}})
        .to_string()
    };
    for body in [
        silent(203, "Jasur", "left", "member"),
        join(203, "Jasur"),
        silent(202, "Hasan", "left", "member"),
        silent(204, "Olim", "member", "left"),
    ] {
        assert!(http(addr, "POST", "/telegram/webhook", &header, &body).await.starts_with("HTTP/1.1 200"));
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    let w = welcomes();
    assert_eq!(w.len(), 3, "{w:?}");
    assert!(w[2]["text"].as_str().unwrap().starts_with("👋 Xush kelibsiz, Jasur!"));
    assert_eq!(w[2]["reply_markup"]["inline_keyboard"][0][0]["url"], "https://t.me/KartaXonaTestBot/play");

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
        admin_ids: vec![],
        ai_api: None,
        relay: None,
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

mod ws_helpers {
    use futures_util::{SinkExt, StreamExt};
    use serde_json::Value;
    use tokio_tungstenite::tungstenite::Message;
    pub type Ws = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

    pub async fn login(addr: std::net::SocketAddr, id: u32) -> (Ws, Value) {
        let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();
        send(&mut ws, serde_json::json!({"type": "hello", "init_data": format!("dev:{id}:P{id}")})).await;
        let w = recv(&mut ws, "welcome").await;
        (ws, w)
    }
    pub async fn send(ws: &mut Ws, v: Value) {
        ws.send(Message::Text(v.to_string().into())).await.unwrap();
    }
    /// Shu turdagi yoki xato xabarini kutadi.
    pub async fn recv(ws: &mut Ws, kind: &str) -> Value {
        loop {
            let m = tokio::time::timeout(std::time::Duration::from_secs(5), ws.next())
                .await
                .unwrap_or_else(|_| panic!("{kind} kelmadi"))
                .unwrap()
                .unwrap();
            if let Message::Text(t) = m {
                let v: Value = serde_json::from_str(&t).unwrap();
                if v["type"] == kind || v["type"] == "error" {
                    return v;
                }
            }
        }
    }
}

/// Admin kanal qo'shadi, o'yinchi obuna bo'lib bir marta mukofot oladi.
#[tokio::test]
async fn channel_tasks_pay_once_for_members() {
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![-1],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: None,
        }),
    };
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    let watched = std::sync::Arc::clone(&state);
    let router = app::router(state, &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let (mut owner, w) = login(addr, 1).await;
    assert_eq!(w["admin"], "owner");
    // Bot oddiy a'zo bo'lgan kanal qabul qilinmaydi, topilmagani ham.
    send(&mut owner, json!({"type": "admin_add_channel", "chat": "https://t.me/begona", "reward": 1000})).await;
    let e = recv(&mut owner, "admin").await;
    assert_eq!(e["code"], "bad_request");
    assert!(e["message"].as_str().unwrap().contains("admin"));
    send(&mut owner, json!({"type": "admin_add_channel", "chat": "@yoq_kanal", "reward": 1000})).await;
    assert_eq!(recv(&mut owner, "admin").await["code"], "bad_request");
    send(&mut owner, json!({"type": "admin_add_channel", "chat": "@kanal_test", "reward": 1000})).await;
    let panel = recv(&mut owner, "admin").await;
    assert_eq!(panel["channels"][0]["title"], "Test kanal");
    assert_eq!(panel["channels"][0]["link"], "https://t.me/kanal_test");
    let id = panel["channels"][0]["id"].as_i64().unwrap();

    // Ega a'zo: mukofot bir marta.
    send(&mut owner, json!({"type": "tasks"})).await;
    let t = recv(&mut owner, "tasks").await;
    assert_eq!(t["tasks"][0]["done"], false);
    send(&mut owner, json!({"type": "check_task", "id": id})).await;
    let done = recv(&mut owner, "task_done").await;
    assert_eq!((done["reward"].as_i64(), done["balance"].as_i64()), (Some(1000), Some(6000)));
    assert_eq!(recv(&mut owner, "tasks").await["tasks"][0]["done"], true);
    send(&mut owner, json!({"type": "check_task", "id": id})).await;
    let again = recv(&mut owner, "tasks").await;
    assert_eq!(again["type"], "tasks", "ikkinchi marta mukofot yo'q");

    // Obuna bo'lmagan o'yinchi.
    let (mut guest, w) = login(addr, 2).await;
    assert!(w.get("admin").is_none());
    send(&mut guest, json!({"type": "check_task", "id": id})).await;
    assert_eq!(recv(&mut guest, "task_done").await["code"], "not_member");
    send(&mut guest, json!({"type": "admin_add_channel", "chat": "@kanal_test", "reward": 5})).await;
    assert_eq!(recv(&mut guest, "admin").await["code"], "forbidden");

    // Majburiy kanal: a'zo bo'lmagan o'yinchi stol ocholmaydi va ro'yxatni ko'radi; ega tekshirilmaydi.
    let table = json!({"type": "create_table", "game": "bura", "mode": "bot", "players": 2});
    send(&mut guest, table.clone()).await;
    assert_eq!(recv(&mut guest, "state").await["type"], "state", "majburiy kanal yo'q: o'ynaydi");
    send(&mut owner, json!({"type": "admin_set_channel", "id": id, "active": true, "reward": 1000, "required": true}))
        .await;
    assert_eq!(recv(&mut owner, "admin").await["channels"][0]["required"], true);
    // Yandex exception does not modify the channel or the Telegram checks below.
    let yandex = kartaxona_server::gate::missing(&watched, -1_000_000_000_123).await.unwrap();
    assert!(!yandex.any());
    send(&mut guest, table.clone()).await;
    let must = recv(&mut guest, "must_join").await;
    assert_eq!(must["type"], "must_join");
    assert_eq!(must["channels"][0]["link"], "https://t.me/kanal_test");
    assert_eq!(recv(&mut guest, "state").await["code"], "not_member");
    // Oldin kirgan, lekin a'zo bo'lmagan odamdan ilovaga qaytishi bilan so'raladi, a'zodan yo'q.
    let (mut back, _) = login(addr, 2).await;
    let ask = recv(&mut back, "must_join").await;
    assert_eq!((ask["entry"].as_bool(), ask["channels"][0]["id"].as_i64()), (Some(true), Some(id)));
    // «Qo'shildim» bosildi, lekin qo'shilmagan: oyna yopilmaydi, necha marta bossa ham.
    for _ in 0..4 {
        send(&mut back, json!({"type": "check_join"})).await;
        let again = recv(&mut back, "must_join").await;
        assert_eq!((again["type"].as_str(), again.get("unseen")), (Some("must_join"), None));
    }
    // Do'stining havolasi bilan kirgan, Telegram botga ko'rsatmayotgan odam ham guruhsiz o'ynay olmaydi.
    let (mut unseen, _) = login(addr, 60).await;
    for _ in 0..5 {
        send(&mut unseen, table.clone()).await;
        let must = recv(&mut unseen, "must_join").await;
        assert_eq!((must["type"].as_str(), must["unseen"].as_bool()), (Some("must_join"), Some(true)));
        assert_eq!(recv(&mut unseen, "state").await["code"], "not_member");
    }
    // Telegram «member not found» desa ham shunday.
    let (mut lost, _) = login(addr, 61).await;
    send(&mut lost, table.clone()).await;
    assert_eq!(recv(&mut lost, "must_join").await["unseen"], true);
    assert_eq!(recv(&mut lost, "state").await["code"], "not_member");
    // Ilovada turgan hamma odam aylanib tekshiriladi, a'zo va ega bezovta qilinmaydi.
    let (mut inside, _) = login(addr, 70).await;
    gate::round(&watched).await;
    for ws in [&mut back, &mut unseen] {
        assert_eq!(recv(ws, "must_join").await["entry"], true);
    }
    send(&mut inside, json!({"type": "check_join"})).await;
    assert_eq!(recv(&mut inside, "join_ok").await["type"], "join_ok");
    // Bot uni guruhda ko'rdi (yozdi yoki qo'shildi): oyna o'zi yopiladi. Chiqib ketsa darhol yana chiqadi.
    let chat = watched.bank.required_channels().await.unwrap()[0].chat_id;
    let seen = |status: &str| {
        serde_json::from_value(json!({"chat_member": {"chat": {"id": chat, "type": "supergroup"},
            "new_chat_member": {"status": status, "user": {"id": -60, "is_bot": false, "first_name": "Yangi"}}}}))
        .unwrap()
    };
    assert_eq!(gate::touched(&seen("member")), [-60]);
    watched.bank.group_seen(chat, -60, "Yangi").await.unwrap();
    gate::recheck(&watched, vec![-60], true).await;
    assert_eq!(recv(&mut unseen, "join_ok").await["type"], "join_ok");
    send(&mut unseen, table.clone()).await;
    assert_eq!(recv(&mut unseen, "state").await["type"], "state");
    watched.bank.group_left(chat, -60).await.unwrap();
    gate::recheck(&watched, vec![-60], true).await;
    assert_eq!(recv(&mut unseen, "must_join").await["entry"], true);
    send(&mut owner, table).await;
    let st = recv(&mut owner, "state").await;
    assert_eq!(st["type"], "state");

    // Taklif: bot tayyorlagan tugmali xabar, tugma stolni ochadi (Mini App nomi yo'q: bot chati).
    let code = st["table"]["code"].as_str().unwrap().to_string();
    let share = json!({"type": "share_invite", "code": code, "title": "🃏 Bura", "text": "Kel!", "button": "O‘tirish"});
    send(&mut owner, share).await;
    assert_eq!(recv(&mut owner, "share_ready").await["id"], "prep1");
    let prep =
        calls.lock().unwrap().iter().rev().find(|(m, _)| m == "savePreparedInlineMessage").map(|(_, b)| b.clone());
    let prep = prep.expect("xabar tayyorlandi");
    assert_eq!(prep["user_id"], -1, "ishlab chiqish o'yinchisi manfiy raqamli");
    assert_eq!(prep["result"]["input_message_content"]["message_text"], "🃏 Bura\n\nKel!");
    let url = format!("https://t.me/KartaXonaTestBot?start=join_{code}_-1");
    assert_eq!(prep["result"]["reply_markup"]["inline_keyboard"][0][0]["url"], url.as_str());
    send(&mut owner, json!({"type": "share_invite", "code": "ZZZZZZ", "title": "a", "text": "b", "button": "c"})).await;
    assert_eq!(recv(&mut owner, "share_ready").await["code"], "not_found");
    // `required` berilmasa belgi o'zgarmaydi.
    send(&mut owner, json!({"type": "admin_set_channel", "id": id, "active": true, "reward": 900})).await;
    assert_eq!(recv(&mut owner, "admin").await["channels"][0]["required"], true);

    // O'chirilgan kanal vazifalarda ko'rinmaydi.
    send(&mut owner, json!({"type": "admin_set_channel", "id": id, "active": false, "reward": 1000})).await;
    let panel = recv(&mut owner, "admin").await;
    assert_eq!(panel["channels"][0]["active"], false);
    assert_eq!(panel["channels"][0]["claimed"], 1);
    assert_eq!(panel["stats"]["tasks_total"], 1);
    send(&mut guest, json!({"type": "tasks"})).await;
    assert_eq!(recv(&mut guest, "tasks").await["tasks"], json!([]));
}

/// Do'stlar: rasmli ulashish, ilovada yo'q do'stga bot orqali chaqiruv va mukofot xabari.
#[tokio::test]
async fn friends_get_messages_from_the_bot() {
    use kartaxona_server::social::Finished;
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    };
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    let router = app::router(state.clone(), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let last = |method: &str| {
        calls.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, b)| b.clone()).expect("so'rov ketgan")
    };

    // G'alabani ulashish: rasm, sarlavha va mening taklif havolam.
    let (mut ali, _) = login(addr, 1).await;
    let share = |text: &str| json!({"type": "share_invite", "title": "🏆 G‘alaba", "text": text, "button": "O‘ynash", "pic": "win"});
    send(&mut ali, share("+900 tanga")).await;
    assert_eq!(recv(&mut ali, "share_ready").await["id"], "pic1");
    let prep = last("savePreparedInlineMessage");
    assert_eq!(prep["result"]["photo_url"], "https://kartaxona.example/assets/share/win.jpg?v=1");
    assert_eq!(prep["result"]["caption"], "🏆 G‘alaba\n\n+900 tanga");
    let url = "https://t.me/KartaXonaTestBot/play?startapp=ref_-1";
    assert_eq!(prep["result"]["reply_markup"]["inline_keyboard"][0][0]["url"], url);
    // Rasm o'tmasa oddiy xabar tayyorlanadi; ro'yxatda yo'q rasm nomi e'tiborga olinmaydi.
    send(&mut ali, share("RASMSIZ")).await;
    assert_eq!(recv(&mut ali, "share_ready").await["id"], "prep1");
    let odd = json!({"type": "share_invite", "title": "a", "text": "b", "button": "c", "pic": "../../etc/passwd"});
    send(&mut ali, odd).await;
    assert_eq!(recv(&mut ali, "share_ready").await["id"], "prep1");

    // Vali Alining havolasi bilan kirib, ilovani yopdi.
    let (mut vali, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();
    send(&mut vali, json!({"type": "hello", "init_data": "dev:2:Vali", "start": "ref_-1"})).await;
    recv(&mut vali, "welcome").await;
    assert_eq!(recv(&mut ali, "friend_joined").await["who"]["name"], "Vali");
    drop(vali);
    tokio::time::sleep(Duration::from_millis(150)).await;

    // Ali stol ochib uni chaqiradi: bot shaxsiy xabar yuboradi, tugma stolni ochadi.
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 3, "mode": "friends", "stake": 500}))
        .await;
    let st = recv(&mut ali, "state").await;
    let code = st["table"]["code"].as_str().unwrap().to_string();
    send(&mut ali, json!({"type": "call_friend", "player": -2, "code": code})).await;
    assert_eq!(recv(&mut ali, "called").await["how"], "telegram");
    let m = last("sendMessage");
    assert_eq!(m["chat_id"], -2);
    assert!(m["text"].as_str().unwrap().contains("P1 sizni Bura o‘ynashga chaqiryapti"), "{}", m["text"]);
    let button = &m["reply_markup"]["inline_keyboard"][0][0];
    assert_eq!(button["web_app"]["url"], format!("https://kartaxona.example/?join={code}"));
    send(&mut ali, json!({"type": "call_friend", "player": -2, "code": code})).await;
    assert_eq!(recv(&mut ali, "called").await["code"], "limit", "bir necha daqiqada bitta xabar");

    // Ali ham chiqib ketdi. Vali shartni bajaradi: Aliga mukofot xabari bot orqali.
    drop(ali);
    tokio::time::sleep(Duration::from_millis(150)).await;
    let sent = calls.lock().unwrap().iter().filter(|(m, _)| m == "sendMessage").count();
    let game =
        Finished { code: "AB23CD".into(), outcome: vec![(-2, true)], ai_lost: false, played: vec![-2], private: false };
    for _ in 0..4 {
        state.social.game_over(&game).await;
    }
    tokio::time::sleep(Duration::from_millis(200)).await; // xabar fonda ketadi
    let msgs: Vec<Value> =
        calls.lock().unwrap().iter().filter(|(m, _)| m == "sendMessage").skip(sent).map(|(_, b)| b.clone()).collect();
    assert_eq!(msgs.len(), 2, "birinchi o'yindan keyin va shart bajarilganda, bir martadan");
    assert!(msgs.iter().all(|m| m["chat_id"] == -1));
    let mut texts: Vec<&str> = msgs.iter().map(|m| m["text"].as_str().unwrap()).collect();
    texts.sort_by_key(|t| !t.contains("sizga 1 000 tanga")); // fonda ketadi: tartibi almashishi mumkin
    assert!(texts[0].contains("Yana 2 ta o‘yin o‘ynasa, ikkalangizga yana 2 000 tangadan"), "{}", texts[0]);
    let text = texts[1];
    assert!(text.contains("sizga 2 000 tanga") && text.contains("Yana 2 ta do‘st — 5 000 tanga"), "{text}");
    let button = &msgs[0]["reply_markup"]["inline_keyboard"][0][0];
    assert_eq!(button["web_app"]["url"], "https://kartaxona.example/?go=friends");
    // Chiqib ketib yutqazgan o'yin taklif hisobiga qo'shilmaydi, lekin umumiy hisobga yoziladi.
    let left =
        Finished { code: "AB23CD".into(), outcome: vec![(-2, false)], ai_lost: false, played: vec![], private: false };
    state.social.game_over(&left).await;
    let card = state.bank.player_card(-2, -1, "bura", 1).await.unwrap().unwrap();
    assert_eq!((card.games, card.wins, card.best), (5, 4, 4));
}

/// Botda START bosmagan odam o'ynay olmaydi, yangi odamdan ham kirishi bilan so'raladi. START bossa oyna o'zi yopiladi.
#[tokio::test]
async fn nobody_plays_before_pressing_start() {
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = tg_config(api, Timing::default());
    let state = app::state(&config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app::router(state.clone(), &config);
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let table = json!({"type": "create_table", "game": "bura", "mode": "bot", "players": 2});
    let (mut ws, _) = login(addr, 62).await;
    let ask = recv(&mut ws, "must_join").await;
    assert_eq!((ask["start"].as_bool(), ask["entry"].as_bool()), (Some(true), Some(true)));
    send(&mut ws, table.clone()).await;
    assert_eq!(recv(&mut ws, "must_join").await["start"], true);
    assert_eq!(recv(&mut ws, "state").await["code"], "not_member");
    send(&mut ws, json!({"type": "check_join"})).await;
    assert_eq!(recv(&mut ws, "must_join").await["start"], true, "bosmasdan «bosdim» desa ham ochilmaydi");
    STARTED.store(true, Ordering::Relaxed);
    let start = json!({"message": {"message_id": 1, "chat": {"id": -62, "type": "private"},
        "from": {"id": -62, "is_bot": false, "first_name": "Yangi"}, "text": "/start"}});
    let ids = gate::touched(&serde_json::from_value(start).unwrap());
    assert_eq!(ids, [-62]);
    gate::recheck(&state, ids, true).await;
    assert_eq!(recv(&mut ws, "join_ok").await["type"], "join_ok");
    send(&mut ws, table.clone()).await;
    assert_eq!(recv(&mut ws, "state").await["type"], "state");
    // START bosgan odam bezovta qilinmaydi va undan har safar qayta so'ralmaydi.
    let (mut ali, _) = login(addr, 1).await;
    for _ in 0..3 {
        send(&mut ali, json!({"type": "check_join"})).await;
        assert_eq!(recv(&mut ali, "join_ok").await["type"], "join_ok");
    }
    let asked = calls.lock().unwrap().iter().filter(|(m, b)| m == "sendChatAction" && b["chat_id"] == -1).count();
    assert!(asked <= 2, "{asked}");
}

/// Havola bilan kirib, hali o'ynamagan do'stlar: taklif qilganga bitta xabar, chaqirish tugmasi bilan.
#[tokio::test]
async fn inviter_is_reminded_about_friends_who_did_not_play() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let state = app::state(&tg_config(api, Timing::default()));
    let bank = &state.bank;
    for (id, name) in [(1, "Ali"), (2, "Vali"), (3, "Sobir"), (4, "Karim")] {
        bank.ensure_player(&PlayerInfo::new(id, name), Some("uz"), 0).await.unwrap();
    }
    for id in [2, 3, 4] {
        assert!(bank.refer(id, 1).await.unwrap());
    }
    bank.ref_game(4).await.unwrap();
    let inviter = &state.social.inviter;
    assert_eq!(inviter.remind_now(3_600).await, 0, "hozirgina kirgan");
    assert_eq!((inviter.remind_now(0).await, inviter.remind_now(0).await), (1, 0));
    let sent: Vec<Value> =
        calls.lock().unwrap().iter().filter(|(m, _)| m == "sendMessage").map(|(_, b)| b.clone()).collect();
    assert_eq!((sent.len(), sent[0]["chat_id"].as_i64()), (1, Some(1)));
    let text = sent[0]["text"].as_str().unwrap();
    assert!(text.starts_with("👋 Vali, Sobir havolangiz bilan kirdi, lekin hali o‘ynamadi."), "{text}");
    assert!(text.contains("1 000 tangadan"), "{text}");
    let kb = &sent[0]["reply_markup"]["inline_keyboard"];
    assert_eq!(kb[0][0]["web_app"]["url"], "https://kartaxona.example/?go=friends");
    assert_eq!(kb[1][0]["callback_data"], "ai_off");
}

/// Bot Telegram ilovasining tiliga qaramaydi: hammaga o'zbekcha, ilovada boshqa til tanlaganga o'sha tilda.
#[tokio::test]
async fn bot_speaks_uzbek_until_another_language_is_chosen() {
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = tg_config(api, Timing::default());
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app::router(state.clone(), &config);
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let start = |code: &'static str| async move {
        let body = json!({"update_id": 1, "message": {"message_id": 1, "chat": {"id": -85, "type": "private"},
            "from": {"id": -85, "first_name": "Ali", "language_code": code}, "text": "/start"}});
        let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
        let ok = http(addr, "POST", "/telegram/webhook", &header, &body.to_string()).await;
        assert!(ok.starts_with("HTTP/1.1 200"), "{ok}");
    };
    let last = |n: usize| {
        let calls = calls.clone();
        async move {
            for _ in 0..100 {
                let sent: Vec<String> = calls
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|(m, _)| m == "sendMessage")
                    .map(|(_, b)| b["text"].as_str().unwrap().to_string())
                    .collect();
                if sent.len() == n {
                    return sent[n - 1].clone();
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("javob kelmadi");
        }
    };
    start("ru").await;
    assert!(last(1).await.starts_with("Salom, Ali!"));
    let (_ws, _) = login(addr, 85).await;
    start("en").await;
    assert!(last(2).await.starts_with("Salom, Ali!"), "ilovaga kirgan, lekin til tanlamagan");
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();
    send(&mut ws, json!({"type": "hello", "init_data": "dev:85:P85", "lang": "ru"})).await;
    recv(&mut ws, "welcome").await;
    start("en").await;
    assert!(last(3).await.starts_with("Привет, Ali!"));
}

/// Aksiya xabari: navbatdagi har bir odamga bir marta, «yozmang» degan va botni to'xtatganlarga emas.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promo_letter_goes_once_to_everyone() {
    let Some(url) = std::env::var("TEST_DATABASE_URL").ok().filter(|u| !u.is_empty()) else { return };
    kartaxona_server::bank::Bank::migrate(&url).await.unwrap();
    let bank = kartaxona_server::bank::Bank::postgres(&url).unwrap();
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let state = app::state_with_bank(&tg_config(api, Timing::default()), bank);
    let tg = state.telegram.clone().unwrap();
    tg.setup().await.unwrap();
    let db = sqlx::PgPool::connect(&url).await.unwrap();
    let base = 7_000_000_000 + i64::from(std::process::id()) * 10;
    let [ali, vali, off, gone, back] = [1, 2, 3, 4, 5].map(|n| base + n);
    for (id, lang) in [(ali, "uz"), (vali, "ru"), (off, "uz"), (gone, "uz"), (back, "en")] {
        state.bank.ensure_player(&PlayerInfo::new(id, "Odam"), Some(lang), 0).await.unwrap();
    }
    state.bank.set_ai_letters(off, false).await.unwrap();
    let mark = "update players set ai_letter_n = 1000, ai_letter_at = now() - make_interval(secs => $2),
                last_seen = now() - interval '1 hour' where id = $1";
    sqlx::query(mark).bind(gone).bind(60.0).execute(&db).await.unwrap();
    sqlx::query(mark).bind(back).bind(86_400.0).execute(&db).await.unwrap();
    sqlx::query("delete from promo_letters").execute(&db).await.unwrap();
    sqlx::query("insert into promo_letters (player_id) select unnest($1::bigint[])")
        .bind(vec![ali, vali, off, gone, back])
        .execute(&db)
        .await
        .unwrap();
    let send = || kartaxona_server::promo::send_all(&state.social, &tg, &state.bank, || true);
    let (a, b) = tokio::join!(send(), send());
    assert_eq!(a.unwrap().0 + b.unwrap().0, 3, "ikki server birdan yuborsa ham har kimga bittadan");
    assert_eq!(send().await.unwrap(), (0, 0));
    let sent: HashMap<i64, Value> = calls
        .lock()
        .unwrap()
        .iter()
        .filter(|(m, _)| m == "sendMessage")
        .map(|(_, b)| (b["chat_id"].as_i64().unwrap(), b.clone()))
        .collect();
    let mut to: Vec<i64> = sent.keys().copied().collect();
    to.sort_unstable();
    assert_eq!(to, [ali, vali, back]);
    let text = sent[&ali]["text"].as_str().unwrap();
    assert!(text.contains("ikkalangizga 1 000 tangadan") && text.contains("yana 2 000 tangadan"), "{text}");
    let kb = &sent[&ali]["reply_markup"]["inline_keyboard"];
    let link = kb[0][0]["url"].as_str().unwrap();
    assert!(link.starts_with("https://t.me/share/url?url=") && link.contains(&format!("ref_{ali}")), "{link}");
    assert_eq!(
        (kb[1][0]["web_app"]["url"].as_str(), kb[2][0]["callback_data"].as_str()),
        (Some("https://kartaxona.example/"), Some("ai_off"))
    );
    let done: i64 =
        sqlx::query_scalar("select count(*) from promo_letters where delivered").fetch_one(&db).await.unwrap();
    assert_eq!(done, 3);
}

/// Viloyatlar jangi: `/viloyat` jadvali, `viloyat` havolasi, ulashish va g'oliblarga bot xabari.
#[tokio::test]
async fn regions_battle_in_the_bot() {
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    };
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    let commands: Vec<Value> = {
        let calls = calls.lock().unwrap();
        calls
            .iter()
            .filter(|(m, b)| m == "setMyCommands" && b["scope"].is_null())
            .map(|(_, b)| b["commands"].clone())
            .collect()
    };
    assert!(commands.len() == 3 && commands.iter().all(|c| c[2]["command"] == "viloyat"), "{commands:?}");
    let router = app::router(state.clone(), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
    let write = |id: i64, chat: i64, from: i64, text: &str| {
        let kind = if chat < -1000 { "supergroup" } else { "private" };
        json!({
            "update_id": id,
            "message": {"message_id": id, "chat": {"id": chat, "type": kind},
                        "from": {"id": from, "first_name": "Ali", "language_code": "uz"}, "text": text}
        })
        .to_string()
    };
    let sent = |chat: i64| {
        let calls = calls.lock().unwrap();
        calls
            .iter()
            .filter(|(m, b)| m == "sendMessage" && b["chat_id"] == chat)
            .map(|(_, b)| b.clone())
            .collect::<Vec<Value>>()
    };
    let ask = async |body: String, chat: i64, n: usize| {
        assert!(http(addr, "POST", "/telegram/webhook", &header, &body).await.starts_with("HTTP/1.1 200"));
        for _ in 0..50 {
            if sent(chat).len() >= n {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        tokio::time::sleep(Duration::from_millis(60)).await;
        let got = sent(chat);
        assert_eq!(got.len(), n, "{got:?}");
        got.last().cloned().unwrap()
    };

    // Jang yo'q.
    let m = ask(write(1, 7, 7, "/viloyat"), 7, 1).await;
    assert!(m["text"].as_str().unwrap().contains("Hozir jang yo‘q"), "{m}");
    assert_eq!(m["reply_markup"]["inline_keyboard"][0][0]["web_app"]["url"], "https://kartaxona.example/");

    // Jang ketyapti: jadval, mening hisobim va jang ekranini ochadigan tugma.
    let now =
        i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()).unwrap();
    state.social.battles.start(0, 15, 100_000, 10_000).await.unwrap();
    let id = state.bank.battle_latest().await.unwrap().unwrap().id;
    let (ali, _) = login(addr, 1).await;
    drop(ali);
    state.bank.battle_join(id, -1, "samarqand", now).await.unwrap();
    state.bank.battle_score(id, &[-1], now).await.unwrap();
    let m = ask(write(2, -1, -1, "/viloyat"), -1, 1).await;
    let text = m["text"].as_str().unwrap();
    assert!(text.contains("🥇 Samarqand — 1") && text.contains("15 kun qoldi"), "{text}");
    assert!(text.contains("Siz: Samarqand, 1 ta g‘alaba"), "{text}");
    assert_eq!(m["reply_markup"]["inline_keyboard"][0][0]["web_app"]["url"], "https://kartaxona.example/?go=viloyat");
    // Guruhda: ketma-ket so'ralsa bitta javob, lekin `/top` ga xalaqit bermaydi.
    let m = ask(write(3, -100555, 98, "/viloyat@KartaXonaTestBot"), -100555, 1).await;
    assert_eq!(m["reply_parameters"]["message_id"], 3);
    assert_eq!(
        m["reply_markup"]["inline_keyboard"][0][0]["url"],
        "https://t.me/KartaXonaTestBot/play?startapp=viloyat"
    );
    ask(write(4, -100555, 98, "/viloyat"), -100555, 1).await;
    ask(write(5, -100555, 98, "/viloyat@BoshqaBot"), -100555, 1).await;
    ask(write(6, -100555, 98, "/top"), -100555, 2).await;

    // Instagramdagi havola: t.me/bot?start=viloyat.
    let m = ask(write(7, 8, 8, "/start viloyat"), 8, 1).await;
    let text = m["text"].as_str().unwrap();
    assert!(text.starts_with("⚔️ Viloyatlar jangi!") && text.contains("15 kun qoldi"), "{text}");
    assert!(text.contains("100 000 tangadan") && text.contains("10 000 tangadan"), "{text}");
    assert_eq!(m["reply_markup"]["inline_keyboard"][0][0]["web_app"]["url"], "https://kartaxona.example/?go=viloyat");

    // Oddiy /start: salom, oltin a'zolik sharti va jonli hisob, do'stni bir bosishda chaqirish.
    let m = ask(write(8, 9, 9, "/start"), 9, 1).await;
    let text = m["text"].as_str().unwrap();
    assert!(text.starts_with("Salom") && text.contains("👑 Oltin a’zolik — 30 kun, bepul\n"), "{text}");
    assert!(text.contains("⚔️ Viloyatlar jangi!") && text.contains("15 kun qoldi"), "{text}");
    assert!(text.ends_with("⚪⚪⚪⚪⚪ 0/5"), "{text}");
    let keys = &m["reply_markup"]["inline_keyboard"];
    assert_eq!(keys[0][0]["web_app"]["url"], "https://kartaxona.example/");
    let url = keys[1][0]["url"].as_str().unwrap();
    let link = "https://t.me/share/url?url=https%3A%2F%2Ft.me%2FKartaXonaTestBot%2Fplay%3Fstartapp%3Dref_9&text=";
    assert!(url.starts_with(link) && !url.contains(' '), "{url}");
    assert_eq!(keys[2][0]["url"], "https://t.me/KartaXonaTestBot?startgroup=oyna");
    // Besh do'st shartni bajardi: hisob noldan, a'zolik kuni ko'rinadi.
    let (host, _) = login(addr, 1).await;
    drop(host);
    for i in 20..25 {
        let (f, _) = login(addr, i).await;
        drop(f);
        assert!(state.bank.refer(-i64::from(i), -1).await.unwrap());
        for _ in 0..3 {
            state.bank.ref_game(-i64::from(i)).await.unwrap();
        }
    }
    let m = ask(write(9, -1, -1, "/start"), -1, 2).await;
    let text = m["text"].as_str().unwrap();
    assert!(text.contains("(yana 30 kun bor)") && text.ends_with("0/5"), "{text}");

    // Viloyatdoshlarni chaqirish: tugma jangni ochadi, taklif qilgan odam ham yoziladi.
    let (mut ali, _) = login(addr, 1).await;
    let share =
        json!({"type": "share_invite", "title": "a", "text": "b", "button": "c", "battle": true, "pic": "viloyat"});
    send(&mut ali, share).await;
    recv(&mut ali, "share_ready").await;
    let prep = calls.lock().unwrap().iter().rev().find(|(m, _)| m == "savePreparedInlineMessage").unwrap().1.clone();
    assert_eq!(
        prep["result"]["reply_markup"]["inline_keyboard"][0][0]["url"],
        "https://t.me/KartaXonaTestBot/play?startapp=viloyat_-1"
    );
    drop(ali);
    tokio::time::sleep(Duration::from_millis(150)).await;

    // Yakun: ilovada yo'q g'olibga bot xabari.
    state.social.battles.cancel(0).await.unwrap();
    // Jang yo'q: eski postdagi havola oddiy salom beradi.
    let m = ask(write(20, 12, 12, "/start viloyat"), 12, 1).await;
    assert!(m["text"].as_str().unwrap().starts_with("Salom") && !m["text"].as_str().unwrap().contains("jangi"), "{m}");
    let b = state.bank.battle_start(0, 3, 70_000, 2_000, now - 3 * 86_400 - 5).await.unwrap().unwrap();
    state.social.battles.forget(); // jang bazaga chetdan yozildi
    let during = b.ends_at - 100;
    state.bank.battle_join(b.id, -1, "fargona", during).await.unwrap();
    for _ in 0..10 {
        state.bank.battle_score(b.id, &[-1], during).await.unwrap();
    }
    let before = sent(-1).len();
    state.social.battles.close_due().await.unwrap();
    for _ in 0..50 {
        if sent(-1).len() > before {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let m = sent(-1).last().cloned().unwrap();
    let text = m["text"].as_str().unwrap();
    assert!(text.contains("Farg‘ona viloyatlar jangida yutdi") && text.contains("70 000 tanga"), "{text}");
    assert!(text.contains("«Toj» karta orqasi"), "{text}");
}

/// Reklama havolasi: admin har kanalga havola oladi, u bilan kelgan odamga odatdagi salom boradi va
/// hisob admin panelda ko'rinadi. Jang ketayotganda o'sha havola jangga chaqiradi.
#[tokio::test]
async fn ad_links_show_where_people_come_from() {
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![-1],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    };
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    let router = app::router(state.clone(), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
    // Odam botda START bosdi: birinchi (yagona) javob xabari.
    let start = async |who: i64, arg: &str| {
        let body = json!({"update_id": who, "message": {"message_id": 1, "chat": {"id": who, "type": "private"},
            "from": {"id": who, "first_name": "Ali", "language_code": "uz"}, "text": format!("/start {arg}")}});
        let res = http(addr, "POST", "/telegram/webhook", &header, &body.to_string()).await;
        assert!(res.starts_with("HTTP/1.1 200"), "{res}");
        for _ in 0..100 {
            let got = calls.lock().unwrap().iter().find(|(m, b)| m == "sendMessage" && b["chat_id"] == who).cloned();
            if let Some((_, m)) = got {
                let url = m["reply_markup"]["inline_keyboard"][0][0]["web_app"]["url"].as_str().unwrap().to_string();
                return (m["text"].as_str().unwrap().to_string(), url);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("{who}: javob kelmadi");
    };

    // Oddiy o'yinchiga yopiq.
    let (mut guest, _) = login(addr, 2).await;
    for ask in [
        json!({"type": "admin_sources"}),
        json!({"type": "admin_add_source", "name": "Kanal"}),
        json!({"type": "admin_remove_source", "id": 1}),
    ] {
        send(&mut guest, ask).await;
        assert_eq!(recv(&mut guest, "sources").await["code"], "forbidden");
    }
    let (mut admin, _) = login(addr, 1).await;
    send(&mut admin, json!({"type": "admin_sources"})).await;
    assert_eq!(recv(&mut admin, "sources").await["sources"], json!([]));
    send(&mut admin, json!({"type": "admin_add_source", "name": " \n "})).await;
    assert_eq!(recv(&mut admin, "sources").await["code"], "bad_request");
    send(&mut admin, json!({"type": "admin_add_source", "name": " Samarqand \n 24 "})).await;
    let made = recv(&mut admin, "sources").await["sources"][0].clone();
    assert_eq!((made["name"].as_str(), made["came"].as_i64()), (Some("Samarqand 24"), Some(0)));
    let link = format!("k_{}", made["code"].as_str().unwrap());

    // Jang yo'q: oddiy salom. Noma'lum havola ham o'yinni ochadi.
    for (who, arg) in [(70, link.as_str()), (71, "k_ZZZZZZ")] {
        let (text, url) = start(who, arg).await;
        assert!(text.starts_with("Salom, Ali!") && text.contains("Oltin a’zolik"), "{text}");
        assert_eq!(url, "https://kartaxona.example/");
    }
    // Jang ketyapti: jangga chaqiriladi.
    state.social.battles.start(0, 15, 100_000, 10_000).await.unwrap();
    for (who, arg) in [(72, link.as_str()), (-2, link.as_str())] {
        let (text, url) = start(who, arg).await;
        assert!(text.starts_with("⚔️ Viloyatlar jangi!"), "{text}");
        assert_eq!(url, "https://kartaxona.example/?go=viloyat");
    }
    // Hisob: 70 va 72 yangi, -2 oldindan o'yinchi.
    send(&mut admin, json!({"type": "admin_sources"})).await;
    let s = recv(&mut admin, "sources").await["sources"][0].clone();
    assert_eq!([&s["came"], &s["fresh"], &s["played"]], [&json!(3), &json!(2), &json!(0)], "{s}");
    send(&mut admin, json!({"type": "admin_remove_source", "id": s["id"]})).await;
    assert_eq!(recv(&mut admin, "sources").await["sources"], json!([]));
}

/// Telegram javob bermay osilib qolsa ham odam kutib qolmaydi: savol yangi ulanish bilan qayta so'raladi,
/// xabarlar esa fonda ketadi.
#[tokio::test]
async fn slow_telegram_does_not_hold_players() {
    use std::time::Instant;
    use ws_helpers::*;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![-1],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    };
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    let router = app::router(state, &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let within = |from: Instant, ms: u128, what: &str| {
        let took = from.elapsed().as_millis();
        assert!(took < ms, "{what}: {took} ms");
    };

    // Do'sti ilovada yo'q, unga ketayotgan «kirdi» xabari osilib qoldi: yangi o'yinchi baribir darhol kiradi.
    drop(login(addr, 80).await);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let (mut guest, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();
    let t = Instant::now();
    send(&mut guest, json!({"type": "hello", "init_data": "dev:81:Vali", "start": "ref_-80"})).await;
    assert_eq!(recv(&mut guest, "welcome").await["type"], "welcome");
    within(t, 700, "kirish");
    // Chaqiruv xabari ham osildi: chaqirgan odam stoldan bemalol chiqadi.
    send(&mut guest, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "stake": 500}))
        .await;
    let code = recv(&mut guest, "state").await["table"]["code"].as_str().unwrap().to_string();
    let t = Instant::now();
    send(&mut guest, json!({"type": "call_friend", "player": -80, "code": code})).await;
    send(&mut guest, json!({"type": "leave", "code": code})).await;
    assert_eq!(recv(&mut guest, "left").await["type"], "left");
    within(t, 700, "chiqish");
    assert!(calls.lock().unwrap().iter().filter(|(m, b)| m == "sendMessage" && b["chat_id"] == -80).count() >= 1);

    // Majburiy kanal: a'zolik savoli osilib qolsa qayta so'raladi va stol ochiladi.
    let (mut owner, _) = login(addr, 1).await;
    send(&mut owner, json!({"type": "admin_add_channel", "chat": "@kanal_test", "reward": 1000})).await;
    let id = recv(&mut owner, "admin").await["channels"][0]["id"].as_i64().unwrap();
    let must = json!({"type": "admin_set_channel", "id": id, "active": true, "reward": 1000, "required": true});
    send(&mut owner, must).await;
    assert_eq!(recv(&mut owner, "admin").await["channels"][0]["required"], true);

    let asked = |calls: &Calls| calls.lock().unwrap().iter().filter(|(_, b)| b["user_id"] == -70).count();
    let member = async {
        let (mut ws, _) = login(addr, 70).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(asked(&calls), 1, "a'zolik kirishda oldindan tekshiriladi");
        let table = json!({"type": "create_table", "game": "bura", "mode": "bot", "players": 2});
        let t = Instant::now();
        send(&mut ws, table.clone()).await;
        assert_eq!(recv(&mut ws, "state").await["type"], "state");
        within(t, 4000, "stol ochish");
        let n = asked(&calls);
        let t = Instant::now();
        send(&mut ws, table).await;
        assert_eq!(recv(&mut ws, "state").await["type"], "state");
        within(t, 500, "ikkinchi stol");
        assert_eq!(asked(&calls), n, "tasdiqlangan a'zolik qayta so'ralmaydi");
    };
    // Rasmli taklif osildi: ilova voz kechguncha (5 soniya) oddiysi tayyor bo'ladi.
    let share = async {
        let (mut ws, _) = login(addr, 90).await;
        let t = Instant::now();
        send(&mut ws, json!({"type": "share_invite", "title": "a", "text": "OSILGAN", "button": "b", "pic": "win"}))
            .await;
        assert_eq!(recv(&mut ws, "share_ready").await["id"], "prep1");
        within(t, 4800, "taklif");
    };
    tokio::join!(member, share);
}

/// `/chaqir`: faqat o'z guruhimizda va faqat ega: hamma beshtadan belgilanadi, hisobi egasiga yoziladi.
#[tokio::test]
async fn call_everyone_in_the_group() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![900],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    };
    let state = app::state(&config);
    state.telegram.clone().unwrap().setup().await.unwrap();
    for (chat_id, title) in [(-100999, "Karta Xona"), (-100555, "Boshqa")] {
        let c = NewChannel {
            chat_id,
            kind: "supergroup".into(),
            title: title.into(),
            username: None,
            link: "https://t.me/x".into(),
            reward: 0,
        };
        state.bank.add_channel(&c, 900).await.unwrap();
    }
    // O'yinni ochgan, lekin guruhda yozmaganlar: 307 guruhda bor, 309 yo'q.
    for id in [307, 309] {
        state.bank.ensure_player(&PlayerInfo::new(id, format!("p{id}")), None, 1).await.unwrap();
    }
    let router = app::router(state.clone(), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
    let write = async |chat: i64, from: i64, text: &str, extra: Value| {
        let mut m = json!({"message_id": 1, "chat": {"id": chat, "type": "supergroup"},
                           "from": {"id": from, "first_name": "Ism", "language_code": "uz"}, "text": text});
        m.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let body = json!({"update_id": 1, "message": m}).to_string();
        assert!(http(addr, "POST", "/telegram/webhook", &header, &body).await.starts_with("HTTP/1.1 200"));
        tokio::time::sleep(Duration::from_millis(40)).await;
    };
    let sent = |chat: i64| {
        let calls = calls.lock().unwrap();
        let mine = calls.iter().filter(|(m, b)| m == "sendMessage" && b["chat_id"] == chat);
        mine.map(|(_, b)| b.clone()).collect::<Vec<Value>>()
    };
    for id in 301..=306 {
        write(-100999, id, "salom", json!({})).await;
    }
    write(-100999, 308, "xayr", json!({})).await;
    write(-100999, 310, "", json!({"left_chat_member": {"id": 305, "first_name": "Ism"}})).await;
    write(-100555, 311, "salom", json!({})).await;
    let kept = state.bank.group_candidates(-100555, 100).await.unwrap();
    assert!(kept.values().all(Option::is_none), "boshqa guruhdagilar eslab qolinmaydi: {kept:?}");

    // Oddiy odam, boshqa guruh: jim. Anonim admin: nima qilishi aytiladi.
    write(-100999, 301, "/chaqir", json!({})).await;
    write(-100555, 900, "/chaqir", json!({})).await;
    assert_eq!((sent(-100999).len(), sent(-100555).len()), (0, 0));
    write(-100999, 1087968824, "/chaqir", json!({"sender_chat": {"id": -100999, "type": "supergroup"}})).await;
    assert!(sent(-100999)[0]["text"].as_str().unwrap().contains("anonim"));

    // Ega: 301-304, 306, 307 va admin 310. Ikkinchi buyruq ketayotganini takrorlamaydi.
    write(-100999, 900, "/chaqir Turnir 21:00 da!", json!({})).await;
    write(-100999, 900, "/chaqir", json!({})).await;
    for _ in 0..150 {
        if !sent(900).is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let out = sent(-100999).split_off(1);
    let ids = |b: &Value| {
        b["entities"].as_array().unwrap().iter().map(|e| e["user"]["id"].as_i64().unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(out.iter().map(ids).collect::<Vec<_>>(), [vec![301, 302, 303, 304, 306], vec![307, 310]]);
    let text = out[0]["text"].as_str().unwrap();
    assert!(text.starts_with("📣 Turnir 21:00 da!\n\nOdam 301, Odam 302"), "{text}");
    assert_eq!(out[0]["reply_markup"]["inline_keyboard"][0][0]["url"], "https://t.me/KartaXonaTestBot/play");
    let report = sent(900)[0]["text"].as_str().unwrap().to_string();
    assert!(report.contains("Chaqirildi: 7 kishi") && report.contains("jami 40"), "{report}");
}

/// Kalit bo'lsa matnni AI yozadi: birinchi model limitga tushsa ikkinchisi, u ham bo'lmasa tayyor matn ketadi.
#[tokio::test]
async fn ai_texts_are_written_fresh_with_a_safe_fallback() {
    type Asked = Arc<Mutex<Vec<(String, String, String)>>>;
    async fn gemini(
        axum::extract::State((asked, works)): axum::extract::State<(Asked, bool)>,
        axum::extract::Path(model): axum::extract::Path<String>,
        headers: axum::http::HeaderMap,
        body: String,
    ) -> (axum::http::StatusCode, axum::Json<Value>) {
        let key = headers["x-goog-api-key"].to_str().unwrap().to_string();
        asked.lock().unwrap().push((model.clone(), key, body));
        if asked.lock().unwrap().last().unwrap().1.contains("BEKOR") {
            let e = json!({"error": {"code": 400, "message": "API key not valid.", "status": "INVALID_ARGUMENT"}});
            return (axum::http::StatusCode::BAD_REQUEST, axum::Json(e));
        }
        if !works || !model.contains("lite") {
            let e = json!({"error": {"code": 429, "status": "RESOURCE_EXHAUSTED"}});
            return (axum::http::StatusCode::TOO_MANY_REQUESTS, axum::Json(e));
        }
        let part = |say: &str, gift: &str, battle: &str, coins: &str| {
            let general: Vec<String> =
                ["a", "b", "c", "d", "e", "f", "g", "h", "i"].iter().map(|x| say.replace('*', &x.repeat(3))).collect();
            json!({"general": general, "gift": gift, "battle": battle, "coins": coins})
        };
        let draft = json!({
            "uz": part("Yangi gap *: bir qo'l o'ynaymizmi?", "Yangi gap: sovg'angiz kutyapti!",
                       "Yangi gap: viloyatlar jangi ketyapti!", "Yangi gap: hisobingizda {n} tanga bor"),
            "ru": part("Новая мысль *: сыграем одну партию вместе?", "Новая мысль: ваш подарок ждёт!",
                       "Новая мысль: идёт битва областей!", "Новая мысль: на счету монет: {n}"),
            "en": part("A new idea *: shall we play one game?", "A new idea: your gift is waiting!",
                       "A new idea: the battle of regions is on!", "A new idea: you have {n} coins"),
        });
        let thought = json!({"text": "o'ylayapman", "thought": true});
        let parts = json!([thought, {"text": draft.to_string()}]);
        let ok = json!({"candidates": [{"finishReason": "STOP", "content": {"role": "model", "parts": parts}}]});
        (axum::http::StatusCode::OK, axum::Json(ok))
    }

    for works in [true, false] {
        let asked: Asked = Arc::default();
        // Kalitni tekshirish: Google notanish kalitga 400 qaytaradi.
        async fn check(headers: axum::http::HeaderMap) -> axum::http::StatusCode {
            let known = headers["x-goog-api-key"].to_str().unwrap().starts_with("SINOV");
            if known {
                axum::http::StatusCode::OK
            } else {
                axum::http::StatusCode::BAD_REQUEST
            }
        }
        let router = Router::new()
            .route("/v1beta/models", axum::routing::get(check))
            .route("/v1beta/models/{model}", post(gemini))
            .with_state((asked.clone(), works));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        let calls: Calls = Arc::default();
        let config = Config {
            addr: "127.0.0.1:0".parse().unwrap(),
            auth: AuthConfig { bot_token: Some("123:TEST".into()), dev_login: false, max_age_secs: 60 },
            static_dir: None,
            timing: Timing::default(),
            max_tables: 10,
            admin_ids: vec![],
            ai_api: Some(base),
            relay: None,
            telegram: Some(TelegramConfig {
                token: "123:TEST".into(),
                public_url: "https://kartaxona.example".into(),
                api_base: fake_telegram(calls.clone()).await,
                mini_app: None,
            }),
        };
        let state = app::state(&config);
        let (bank, inviter) = (state.bank.clone(), &state.social.inviter);
        for id in 501..=513 {
            bank.ensure_player(&PlayerInfo::new(id, format!("Maxfiyjon{id}")), Some("uz"), 0).await.unwrap();
            bank.age_player(id, 30 * 3_600);
        }
        bank.set_ai_face(501, true).await.unwrap();
        let writer = &inviter.writer;
        for wrong in ["qisqa", "BEGONA-kalit-0123456789abc", "SINOV kalit 0123456789 abcdef"] {
            assert_eq!(writer.add_key(wrong, 1).await.unwrap_err().code, ErrorCode::BadRequest);
        }
        // Birinchi kalit keyin bekor qilingan: ikkinchisi ishlaydi. Beshinchisiga joy yo'q.
        for key in ["SINOV-BEKOR-0123456789-aaaa", "SINOV-yaxshi-0123456789-bbbb"] {
            writer.add_key(key, 1).await.unwrap();
            assert!(writer.add_key(key, 1).await.is_err(), "ikki marta qo'shilmaydi");
        }
        assert!(!inviter.write_now().await, "avval ro'yxat olinadi");
        let mut sent = 0;
        for _ in 0..200 {
            sent += usize::from(inviter.write_now().await);
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(sent, 13, "matn kutilgani uchun hech kim qolib ketmaydi");
        let texts: Vec<String> = calls
            .lock()
            .unwrap()
            .iter()
            .filter(|(m, _)| m == "sendMessage")
            .map(|(_, b)| b["text"].as_str().unwrap().to_string())
            .collect();
        assert!(texts.iter().all(|t| t.starts_with("🃏 Maxfiyjon501 🤖: ")), "{texts:?}");
        // Hali o'ynamaganlarning yarmiga bugun o'ziga atalgan gap boradi, qolganiga AI yozgani.
        let own = |t: &&String| t.contains("birinchi o‘yiningizni");
        assert!((6..=7).contains(&texts.iter().filter(own).count()), "{texts:?}");
        assert!(texts.iter().filter(|t| !own(t)).all(|t| t.contains("Yangi gap") == works), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("{n}") || t.contains("viloyat")), "jang yo'q: {texts:?}");

        let rows = writer.keys().await.unwrap();
        let tails: Vec<(&str, bool)> = rows.iter().map(|k| (k.tail.as_str(), k.bad)).collect();
        assert_eq!(tails, [("aaaa", true), ("bbbb", false)]);
        for key in ["SINOV-uchinchi-0123456789-cccc", "SINOV-tortinchi-0123456789-dddd"] {
            writer.add_key(key, 1).await.unwrap();
        }
        assert!(writer.add_key("SINOV-beshinchi-0123456789-eeee", 1).await.is_err());
        writer.remove_key(rows[0].id).await.unwrap();
        assert_eq!(writer.keys().await.unwrap().len(), 3);

        let asked = asked.lock().unwrap();
        let good = asked.iter().filter(|(_, key, _)| !key.contains("BEKOR"));
        let models: Vec<&str> = good.map(|(m, ..)| m.as_str()).take(2).collect();
        assert_eq!(models, ["gemini-3.8-flash:generateContent", "gemini-3.5-flash-lite:generateContent"]);
        assert!(asked.len() <= 8, "bekorga qayta-qayta so'ralmaydi: {}", asked.len());
        assert!(!asked.iter().any(|(.., b)| b.contains("Maxfiyjon") || b.contains("50")), "o'yinchi haqida gap yo'q");
    }
}

/// AI xabari: bir odamga bir marta, ismi «AI» bilan, o'chirish tugmasi ishlaydi.
#[tokio::test]
async fn ai_writes_once_and_can_be_silenced() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: Some("123:TEST".into()), dev_login: false, max_age_secs: 60 },
        static_dir: None,
        timing: Timing::default(),
        max_tables: 10,
        admin_ids: vec![],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: None,
        }),
    };
    let state = app::state(&config);
    let (bank, inviter) = (state.bank.clone(), &state.social.inviter);
    for (id, name) in [(501, "Sardor"), (502, "Vali")] {
        bank.ensure_player(&PlayerInfo::new(id, name), Some("uz"), 0).await.unwrap();
    }
    bank.age_player(502, 30 * 3_600);
    assert!(!inviter.write_now().await, "avval ro'yxat olinadi");
    bank.set_ai_face(501, true).await.unwrap();
    assert!(inviter.write_now().await);
    assert!(!inviter.write_now().await, "bir odamga bitta, bugun kirganga yo'q");
    let sent: Vec<Value> =
        calls.lock().unwrap().iter().filter(|(m, _)| m == "sendMessage").map(|(_, b)| b.clone()).collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["chat_id"], 502);
    assert!(sent[0]["text"].as_str().unwrap().starts_with("🃏 Sardor 🤖: "), "{}", sent[0]);
    let kb = &sent[0]["reply_markup"]["inline_keyboard"];
    assert_eq!(kb[0][0]["web_app"]["url"], "https://kartaxona.example/?go=onlayn");
    assert_eq!(kb[1][0]["callback_data"], "ai_off");

    let router = app::router(Arc::clone(&state), &config);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
    let press = json!({"update_id": 1, "callback_query": {
        "id": "77", "from": {"id": 502, "first_name": "Vali", "language_code": "uz"}, "data": "ai_off",
        "message": {"message_id": 9, "chat": {"id": 502, "type": "private"}}
    }});
    assert!(http(addr, "POST", "/telegram/webhook", &header, &press.to_string()).await.starts_with("HTTP/1.1 200"));
    let edited = || calls.lock().unwrap().iter().find(|(m, _)| m == "editMessageReplyMarkup").map(|(_, b)| b.clone());
    for _ in 0..50 {
        if edited().is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let edit = edited().expect("tugma almashdi");
    assert_eq!(edit["reply_markup"]["inline_keyboard"][1][0]["callback_data"], "ai_on");
    assert!(calls.lock().unwrap().iter().any(|(m, b)| m == "answerCallbackQuery" && b["callback_query_id"] == "77"));
    bank.age_player(502, 10 * 86_400);
    assert!(!bank.ai_letter_claim(502).await.unwrap(), "o'chirgan");
}

fn tg_config(api: String, timing: Timing) -> Config {
    Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing,
        max_tables: 10,
        admin_ids: vec![],
        ai_api: None,
        relay: None,
        telegram: Some(TelegramConfig {
            token: "123:TEST".into(),
            public_url: "https://kartaxona.example".into(),
            api_base: api,
            mini_app: Some("play".into()),
        }),
    }
}

/// Majburiy guruhda yo'q odamga avval guruhga qo'shilish taklif qilinadi, a'zoga odatdagi xabar boradi.
#[tokio::test]
async fn outsiders_are_invited_to_the_group() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let state = app::state(&tg_config(api, Timing::default()));
    let (bank, inviter) = (state.bank.clone(), &state.social.inviter);
    let group = NewChannel {
        chat_id: -100999,
        kind: "supergroup".into(),
        title: "Karta Xona".into(),
        username: None,
        link: "https://t.me/x".into(),
        reward: 0,
    };
    bank.add_channel(&group, 900).await.unwrap();
    let id = bank.channels().await.unwrap()[0].id;
    bank.set_channel(id, true, 0, Some(true)).await.unwrap();
    for (id, name) in [(501, "Sardor"), (302, "Azo"), (502, "Begona")] {
        bank.ensure_player(&PlayerInfo::new(id, name), Some("uz"), 0).await.unwrap();
    }
    bank.age_player(302, 30 * 3_600);
    bank.age_player(502, 30 * 3_600);
    bank.set_ai_face(501, true).await.unwrap();
    assert!(!inviter.write_now().await, "avval ro'yxat olinadi");
    assert!(inviter.write_now().await && inviter.write_now().await);
    assert!(!inviter.write_now().await, "har kimga bittadan");
    let letter = |to: i64| {
        let calls = calls.lock().unwrap();
        calls.iter().find(|(m, b)| m == "sendMessage" && b["chat_id"] == to).map(|(_, b)| b.clone()).unwrap()
    };
    let (member, outsider) = (letter(302), letter(502));
    let play = "https://kartaxona.example/?go=onlayn";
    let kb = &outsider["reply_markup"]["inline_keyboard"];
    assert_eq!(kb[0][0]["url"], "https://t.me/x");
    assert_eq!((&kb[1][0]["web_app"]["url"], &kb[2][0]["callback_data"]), (&json!(play), &json!("ai_off")));
    assert!(outsider["text"].as_str().unwrap().starts_with("🃏 Sardor 🤖: "));
    assert!(outsider["text"].as_str().unwrap().to_lowercase().contains("qo‘shiling"), "{outsider}");
    assert_eq!(member["reply_markup"]["inline_keyboard"][0][0]["web_app"]["url"], play);
}

/// Odam ochgan stol guruhga bitta taklif bo'lib chiqadi; stol to'lsa yoki yopilsa o'chadi.
#[tokio::test]
async fn open_tables_are_announced_in_the_group() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let state = app::state(&tg_config(api, Timing::default()));
    state.telegram.clone().unwrap().setup().await.unwrap();
    let group = NewChannel {
        chat_id: -100999,
        kind: "supergroup".into(),
        title: "Karta Xona".into(),
        username: None,
        link: "https://t.me/x".into(),
        reward: 0,
    };
    state.bank.add_channel(&group, 900).await.unwrap();
    let table = |code: &str, host: i64, stage: Stage| {
        let t = TableSummary {
            code: code.into(),
            settings: TableSettings {
                game: GameKind::Durak,
                players: 2,
                mode: TableMode::Public,
                penalty_limit: 12,
                closed_discards: false,
                passing: false,
                teams: false,
                voice: false,
                stake: 1_000,
            },
            stage,
            seated: 1,
            host: "Ali @reklama".into(),
            photo: None,
            present: 1,
            hosted: false,
            alone: false,
            people: vec![host],
            ai: false,
            who: Vec::new(),
            tour: false,
            group: None,
            frozen: false,
        };
        (code.to_string(), t)
    };
    let sent = |method: &str| -> Vec<Value> {
        calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, b)| b.clone()).collect()
    };
    let crier = &state.social.crier;
    let now = Duration::ZERO;
    let ali = HashMap::from([table("AB23CD", 1, Stage::Waiting)]);
    assert!(crier.tend(&ali, false, now).await.is_empty(), "admin o'chirgan");
    assert!(sent("sendMessage").is_empty());
    assert!(crier.tend(&ali, true, Duration::from_secs(60)).await.is_empty(), "endi ochildi");
    assert_eq!(sent("sendPhoto").len(), 1, "guruhga stol ochilishi bilan");
    for _ in 0..3 {
        assert_eq!(crier.tend(&ali, true, now).await.len(), 1);
    }
    let posts = sent("sendPhoto");
    assert_eq!(posts.len(), 1, "bitta stolga bitta xabar");
    assert_eq!(posts[0]["chat_id"], -100999);
    assert_eq!(posts[0]["photo"], "https://kartaxona.example/assets/share/invite.jpg?v=1");
    let text = posts[0]["caption"].as_str().unwrap();
    assert!(text.starts_with("🃏 Durak · o‘yinga taklif\n\n🃏 Ali reklama sizni Durak stoliga"), "{text}");
    assert!(text.contains("Tikish: 1 000 · Bank: 2 000 tanga") && text.contains("Stol kodi: AB23CD"), "{text}");
    assert_eq!(posts[0]["caption_entities"][0], json!({"type": "bold", "offset": 0, "length": 25}));
    let button = &posts[0]["reply_markup"]["inline_keyboard"][0][0];
    assert_eq!(button["url"], "https://t.me/KartaXonaTestBot/play?startapp=join_AB23CD");

    // Stol to'ldi: xabar darhol o'chadi. O'sha odam shu zahoti yana ochsa guruh to'lib ketmaydi.
    let mut full = table("AB23CD", 1, Stage::Waiting);
    full.1.seated = 2;
    assert!(crier.tend(&HashMap::from([full]), true, now).await.is_empty());
    assert_eq!(sent("deleteMessage")[0]["chat_id"], -100999);
    let next = HashMap::from([table("AB23CD", 1, Stage::Playing), table("EF23GH", 1, Stage::Waiting)]);
    assert_eq!(crier.tend(&next, true, now).await.len(), 1);
    assert_eq!((sent("sendPhoto").len(), sent("deleteMessage").len()), (1, 1));

    // Boshqa odamning stoli: yangi e'lon chiqadi; stol yopilsa u ham o'chadi.
    crier.tend(&HashMap::from([table("JK23LM", 2, Stage::Waiting)]), true, now).await;
    assert_eq!(sent("sendPhoto").len(), 2);
    assert_eq!(sent("sendPhoto")[1]["photo"], "katta", "rasm qayta yuklanmaydi");
    crier.tend(&HashMap::new(), true, now).await;
    assert_eq!(sent("deleteMessage").len(), 2);

    // Telegram rasmni ololmasa taklif rasmsiz ketadi, o'yin boshlansa (AI kelsa ham) o'chadi.
    let (code, mut t) = table("NP23QR", 3, Stage::Waiting);
    t.host = "Rasmsiz".into();
    crier.tend(&HashMap::from([(code.clone(), t.clone())]), true, now).await;
    let plain = sent("sendMessage");
    assert_eq!((plain.len(), plain[0]["photo"].is_null()), (1, true));
    assert!(plain[0]["text"].as_str().unwrap().contains("Rasmsiz sizni Durak"));
    t.stage = Stage::Playing;
    crier.tend(&HashMap::from([(code, t)]), true, now).await;
    assert_eq!(sent("deleteMessage").len(), 3);
}

/// «Boshlash» bosilgach chiqib ketganlarga yoziladi; hech kim kelmasa g'olib ham yo'q, badallar qaytadi.
#[tokio::test]
async fn tournament_calls_those_who_left() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let timing = Timing { tour_start: Duration::from_secs(2), tour_join: Duration::from_secs(6), ..Timing::default() };
    let state = app::state(&tg_config(api, timing));
    let people = [PlayerInfo::new(601, "Ali"), PlayerInfo::new(602, "Vali")];
    for p in &people {
        state.bank.ensure_player(p, Some("uz"), 5_000).await.unwrap();
    }
    let req = NewTour {
        game: GameKind::Bura,
        size: 8,
        fee: 100,
        delay_min: 5,
        name: Some("Kechki".into()),
        official: false,
        bonus: 0,
    };
    let uz = || Some("uz".to_string());
    let id = state.tours.create(people[0].clone(), uz(), req).await.unwrap().tour.id;
    state.tours.join(people[1].clone(), uz(), id.clone()).await.unwrap();
    let letters = |who: i64| -> Vec<String> {
        let calls = calls.lock().unwrap();
        let mine = calls.iter().filter(|(m, b)| m == "sendMessage" && b["chat_id"] == who);
        mine.map(|(_, b)| b["text"].as_str().unwrap().to_string()).collect()
    };
    let t = state.tours.start_now(601, false, id.clone()).await.unwrap();
    assert_eq!((t.tour.status, t.starts_in_s), (TourStatus::Registering, 2), "avval aytiladi, keyin boshlanadi");
    state.tours.start_now(601, false, id.clone()).await.unwrap(); // ikki marta bosildi
    let end = tokio::time::Instant::now() + Duration::from_secs(20);
    let t = loop {
        let t = state.tours.get(id.clone()).await.unwrap().tour;
        if !matches!(t.status, TourStatus::Registering | TourStatus::Running) {
            break t;
        }
        assert!(tokio::time::Instant::now() < end, "turnir tugamadi");
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    assert_eq!((t.status, t.champion), (TourStatus::Cancelled, None));
    assert!(t.rounds[0][0].void);
    for p in [601, 602] {
        let l = letters(p);
        assert_eq!(l.len(), 3, "{l:?}");
        assert!(l[0].contains("«Kechki» boshlanyapti") && l[1].contains("Raqibingiz"), "{l:?}");
        assert_eq!(state.bank.wallet(p, 0).await.unwrap().balance, 5_000, "badal qaytdi");
    }
}

/// Hammaga ochiq turnir guruhga ochilishi bilan aytiladi, yangi eslatma eskisining o'rniga chiqadi,
/// boshlangach guruhda qolmaydi. Yopiq turnir aytilmaydi.
#[tokio::test]
async fn official_tours_are_announced_in_the_group() {
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let timing = Timing { tour_start: Duration::from_secs(1), ..Timing::default() };
    let state = app::state(&tg_config(api, timing));
    state.telegram.clone().unwrap().setup().await.unwrap();
    let group = NewChannel {
        chat_id: -100999,
        kind: "supergroup".into(),
        title: "Karta Xona".into(),
        username: None,
        link: "https://t.me/x".into(),
        reward: 0,
    };
    state.bank.add_channel(&group, 900).await.unwrap();
    let people = [PlayerInfo::new(611, "Ali"), PlayerInfo::new(612, "Vali")];
    for p in &people {
        state.bank.ensure_player(p, Some("uz"), 5_000).await.unwrap();
    }
    let req = |name: &str, official: bool| NewTour {
        game: GameKind::Bura,
        size: 8,
        fee: 100,
        delay_min: 5,
        name: Some(name.into()),
        official,
        bonus: if official { 10_000 } else { 0 },
    };
    let sent = |method: &str| -> Vec<Value> {
        calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, b)| b.clone()).collect()
    };
    let wait = |method: &'static str, n: usize| async move {
        for _ in 0..100 {
            if sent(method).len() >= n {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{method} {n} marta kelmadi");
    };
    state.tours.create(people[0].clone(), None, req("Yopiq", false)).await.unwrap();
    let id = state.tours.create(people[0].clone(), None, req("Ochiq", true)).await.unwrap().tour.id;
    wait("sendPhoto", 1).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let posts = sent("sendPhoto");
    assert_eq!(posts.len(), 1, "yopiq turnir aytilmaydi, ochig'i bir marta");
    let text = posts[0]["caption"].as_str().unwrap();
    assert!(text.starts_with("⏳ Turnir 5 daqiqadan keyin boshlanadi!") && text.contains("«Ochiq» · Bura"), "{text}");
    assert_eq!(posts[0]["chat_id"], -100999);
    let button = &posts[0]["reply_markup"]["inline_keyboard"][0][0];
    assert_eq!(button["url"], format!("https://t.me/KartaXonaTestBot/play?startapp=tour_{id}"));

    if state.tours.get(id.clone()).await.unwrap().tour.players.len() < 2 {
        for p in &people {
            let _ = state.tours.join(p.clone(), None, id.clone()).await;
        }
    }
    assert!(sent("deleteMessage").is_empty());
    let view = state.tours.start_now(611, true, id.clone()).await.unwrap();
    assert!(view.tour.post.is_none(), "guruh raqami ilovaga yuborilmaydi");
    wait("deleteMessage", 1).await;
    assert_eq!((sent("sendPhoto").len(), sent("deleteMessage")[0]["chat_id"].as_i64()), (1, Some(-100999)));

    // Server qayta ishga tushdi: 15 daqiqalik taklif o'rniga 5 daqiqaligi chiqadi.
    let mut t = view.tour.clone();
    t.id = "ESK23456".into();
    t.status = TourStatus::Registering;
    t.rounds.clear();
    t.starts_at = view.tour.created_at + 200;
    (t.cried, t.post) = (Some(900), Some((-100999, 77)));
    let calls2: Calls = Arc::default();
    let config = tg_config(fake_telegram(calls2.clone()).await, Timing::default());
    let bank = kartaxona_server::bank::Bank::memory();
    bank.add_channel(&group, 900).await.unwrap();
    bank.save_tour(&t).await.unwrap();
    let again = app::state_with_bank(&config, bank);
    again.telegram.clone().unwrap().setup().await.unwrap();
    for _ in 0..100 {
        if calls2.lock().unwrap().iter().any(|(m, _)| m == "deleteMessage") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let calls2 = calls2.lock().unwrap();
    let old = calls2.iter().find(|(m, _)| m == "deleteMessage").expect("eskisi o'chdi");
    assert_eq!(old.1["message_id"], 77);
    assert_eq!(calls2.iter().filter(|(m, _)| m == "sendPhoto").count(), 1);
}

/// Begona guruhda `/oyna`: tanlov, stol, natija va «Yana o'ynash» bitta-bitta xabarda.
#[tokio::test]
async fn people_play_right_from_their_own_group() {
    use ws_helpers::*;
    const CHAT: i64 = -100_4242;
    let calls: Calls = Arc::default();
    let api = fake_telegram(calls.clone()).await;
    let timing = Timing {
        bot_delay: Duration::from_millis(5),
        turn_timeout: Duration::from_millis(400),
        next_deal_pause: Duration::from_millis(10),
        trick_pause: Duration::from_millis(5),
        round_pause: Duration::from_millis(2),
        deal_card: Duration::ZERO,
        claim_window: Duration::from_millis(5),
        start_countdown: Duration::ZERO,
        wait_grace: Duration::from_millis(300),
        ..Timing::default()
    };
    let config = tg_config(api, timing);
    let bank = kartaxona_server::bank::Bank::memory();
    let state = app::state_with_bank(&config, bank.clone());
    state.telegram.clone().unwrap().setup().await.unwrap();
    let home = NewChannel {
        chat_id: -100999,
        kind: "supergroup".into(),
        title: "Karta Xona".into(),
        username: None,
        link: "https://t.me/x".into(),
        reward: 0,
    };
    bank.add_channel(&home, 900).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app::router(state.clone(), &config);
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let header = format!("X-Telegram-Bot-Api-Secret-Token: {}\r\n", webhook_secret("123:TEST"));
    let post = |update: Value| {
        let header = header.clone();
        async move {
            assert!(http(addr, "POST", "/telegram/webhook", &header, &update.to_string()).await.contains("200 OK"));
        }
    };
    let chat = json!({"id": CHAT, "type": "supergroup"});
    let from = |id: i64| json!({"id": id, "first_name": format!("Odam{id}"), "language_code": "uz"});
    let write =
        |id: i64, text: &str| post(json!({"message": {"message_id": 5, "chat": chat, "from": from(id), "text": text}}));
    let press = |id: i64, msg: i64, data: &str| {
        let message = json!({"message_id": msg, "chat": chat});
        post(json!({"callback_query": {"id": format!("c{id}"), "from": from(id), "message": message, "data": data}}))
    };
    let sent = |method: &str| -> Vec<Value> {
        let calls = calls.lock().unwrap();
        calls.iter().filter(|(m, b)| m == method && b["chat_id"] != -100999).map(|(_, b)| b.clone()).collect()
    };
    // Shu shartga mos xabar chiqquncha kutadi.
    let (log, sent) = (&calls, &sent);
    let wait = move |method: &'static str, what: &'static str, n: usize| async move {
        for _ in 0..300 {
            let hits: Vec<Value> = sent(method).into_iter().filter(|b| b.to_string().contains(what)).collect();
            if hits.len() >= n {
                return hits;
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
        panic!("{method}: «{what}» {n} marta chiqmadi: {:#?}", log.lock().unwrap());
    };
    let said = |b: &Value| b["text"].as_str().unwrap_or_default().to_string();

    // Bot qo'shildi: bitta salom. Begona guruhda kelgan-ketganlarga aralashmaydi.
    let bot = json!({"id": 123, "is_bot": true, "first_name": "Bot"});
    post(json!({"message": {"message_id": 1, "chat": chat, "from": from(301), "new_chat_members": [bot]}})).await;
    write(301, "/start@KartaXonaTestBot oyna").await;
    post(json!({"message": {"message_id": 2, "chat": chat, "from": from(9), "new_chat_members": [from(9)]}})).await;
    let hello = wait("sendMessage", "/oyna deb yozing", 1).await;
    assert_eq!(hello[0]["reply_markup"]["inline_keyboard"][0][0]["callback_data"], "gp:o");

    // Tanlov: faqat so'ragan odam bosadi, hammasi bitta xabarda.
    write(301, "/oyna").await;
    let ask = wait("sendMessage", "Nima o‘ynaymiz", 1).await;
    assert_eq!((sent("sendMessage").len(), sent("deleteMessage").len()), (2, 0), "ortiqcha xabar yo'q");
    assert_eq!((ask[0]["chat_id"].as_i64(), &ask[0]["reply_parameters"]["message_id"]), (Some(CHAT), &json!(5)));
    assert_eq!(ask[0]["reply_markup"]["inline_keyboard"][0][0]["callback_data"], "gp:s:301:d2");
    press(302, 77, "gp:s:301:d2").await;
    wait("answerCallbackQuery", "Siz ham /oyna", 1).await;
    press(301, 77, "gp:s:301:d2").await;
    let stakes = wait("editMessageText", "gp:t:301:d2:500", 1).await;
    assert_eq!(stakes[0]["message_id"], 77);
    press(301, 77, "gp:t:301:d2:50000").await;
    wait("answerCallbackQuery", "Tangangiz yetmaydi: sizda 5 000", 1).await;
    assert_eq!(state.registry.len(), 0);
    press(301, 77, "gp:t:301:d2:500").await;
    let open = wait("editMessageText", "startapp=join_", 1).await;
    assert_eq!(
        said(&open[0]),
        "🃏 Durak · 2 kishi · tikish 500\n\nOdam301 o‘yinga chaqiryapti!\n▫️ bo‘sh joy\n▫️ bo‘sh joy"
    );
    let url = open[0]["reply_markup"]["inline_keyboard"][0][0]["url"].as_str().unwrap();
    let code = url.strip_prefix("https://t.me/KartaXonaTestBot/play?startapp=join_").unwrap().to_string();
    // Bir xil yoki o'sha odamning ikkinchi stoli ochilmaydi.
    press(302, 78, "gp:t:302:d2:500").await;
    wait("answerCallbackQuery", "Bunday stol ochiq", 1).await;
    press(301, 78, "gp:t:301:b2:100").await;
    wait("answerCallbackQuery", "Sizning stolingiz ochiq", 1).await;
    assert_eq!(state.registry.len(), 1);

    // Birinchi daqiqa: begona kira olmaydi, stol zalda va o'z guruhimizda ko'rinmaydi. A'zo kiradi.
    let join = json!({"type": "join_table", "code": code});
    let (mut stranger, _) = login(addr, 50).await;
    send(&mut stranger, join.clone()).await;
    assert_eq!(recv(&mut stranger, "state").await["code"], "group_only");
    let (mut ali, _) = login(addr, 1).await;
    send(&mut ali, join.clone()).await;
    assert_eq!(recv(&mut ali, "state").await["table"]["stage"], "waiting");
    let seated = wait("editMessageText", "✅ P1", 1).await;
    assert!(said(&seated[0]).ends_with("✅ P1\n▫️ bo‘sh joy"));
    state.registry.announce(Duration::ZERO).await;
    assert!(state.registry.open_tables(9).is_empty() && !calls.lock().unwrap().iter().any(|(m, _)| m == "sendPhoto"));

    // Kirgan odam ilovani yopdi: o'rni bo'shaydi, stol esa guruhda qoladi va yana kirsa bo'ladi.
    drop(ali);
    tokio::time::sleep(Duration::from_millis(700)).await;
    let t = state.registry.summary(&code).expect("stol yopilmaydi");
    assert_eq!((t.seated, t.stage), (0, Stage::Waiting));

    // Server yangilandi: bo'sh stol ham yangi nusxada davom etadi, xabarini endi o'sha yangilaydi.
    let heir = bank.peer();
    let next = app::state_with_bank(&config, heir.clone());
    next.telegram.clone().unwrap().setup().await.unwrap();
    heir.announce().await.unwrap();
    kartaxona_server::handover::hand_over(&state.registry, &bank).await;
    next.registry.revive(None).await;
    let link = next.registry.summary(&code).expect("stol o'tdi").group.unwrap().link;
    assert_eq!((link.chat, link.msg, link.host, link.private()), (CHAT, 77, 301, true));
    assert!(!sent("editMessageText").iter().any(|b| said(b).contains("yopildi")));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app::router(next.clone(), &config);
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    // Ikkinchi odam ham guruhdan (a'zoligi faqat -1 va -70 da bor). O'yin, keyin natija o'sha xabarda.
    let (mut ali, _) = login(addr, 1).await;
    send(&mut ali, join.clone()).await;
    assert_eq!(recv(&mut ali, "state").await["type"], "state");
    let (mut vali, _) = login(addr, 70).await;
    send(&mut vali, join.clone()).await;
    assert_eq!(recv(&mut vali, "state").await["type"], "state");
    let listen = |mut ws: Ws| {
        tokio::spawn(async move {
            use futures_util::StreamExt;
            while let Some(Ok(_)) = ws.next().await {}
        })
    };
    let (a, v) = (listen(ali), listen(vali));
    let done = wait("editMessageText", "Yana o‘ynash", 1).await;
    let text = said(&done[0]);
    // Kartalar tasodifiy: Durak ba'zan durang tugaydi.
    let won = text.contains("🏆 P") && text.contains(" yutdi, +450");
    assert!((won || text.contains("🤝 Durang")) && text.contains("Stolda: P1, P70"), "{text}");
    assert_eq!(done[0]["message_id"], 77);
    let again = done[0]["reply_markup"]["inline_keyboard"][0][0]["callback_data"].as_str().unwrap().to_string();
    assert_eq!(again, "gp:r:d2:500");
    a.abort();
    v.abort();

    // «Yana o'ynash»: natija joyida qoladi, yangi stolga bitta yangi xabar.
    let before = sent("sendMessage").len();
    let message = json!({"message_id": 77, "chat": chat});
    let cb = json!({"callback_query": {"id": "z", "from": from(303), "message": message, "data": again}});
    assert!(http(addr, "POST", "/telegram/webhook", &header, &cb.to_string()).await.contains("200 OK"));
    let new = wait("editMessageText", "Odam303 o‘yinga chaqiryapti", 1).await;
    assert_eq!(sent("sendMessage").len(), before + 1);
    assert_ne!(new[0]["message_id"], 77);
}
