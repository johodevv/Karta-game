//! Haqiqiy WebSocket orqali to'liq tekshiruv: kirish, stol yaratish,
//! do'st qo'shilishi, yurish, eskirgan va takroriy yurish, chiqish.

mod common;

use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use common::{drop_schema, pg_schema};
use futures_util::{SinkExt, StreamExt};
use kartaxona_server::app::{self, AppState};
use kartaxona_server::auth::AuthConfig;
use kartaxona_server::bank::Bank;
use kartaxona_server::config::Config;
use kartaxona_server::handover::hand_over;
use kartaxona_server::relay::RelayConfig;
use kartaxona_server::skill::Power;
use kartaxona_server::social::Finished;
use kartaxona_server::table::Timing;
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn start() -> SocketAddr {
    start_with(Duration::from_secs(10), Bank::memory()).await
}

async fn start_with(turn_timeout: Duration, bank: Bank) -> SocketAddr {
    start_copy(turn_timeout, bank).await.0
}

/// Server nusxasi va uning ichki holati.
async fn start_copy(turn_timeout: Duration, bank: Bank) -> (SocketAddr, Arc<AppState>) {
    start_ai(turn_timeout, bank, Duration::from_secs(30)).await
}

/// `ai_wait`: bo'sh stolga AI qancha vaqtdan keyin kiradi.
async fn start_ai(turn_timeout: Duration, bank: Bank, ai_wait: Duration) -> (SocketAddr, Arc<AppState>) {
    start_relay(turn_timeout, bank, ai_wait, None).await
}

async fn start_relay(
    turn_timeout: Duration,
    bank: Bank,
    ai_wait: Duration,
    relay: Option<RelayConfig>,
) -> (SocketAddr, Arc<AppState>) {
    let config = Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        auth: AuthConfig { bot_token: None, dev_login: true, max_age_secs: 60 },
        static_dir: None,
        timing: Timing {
            bot_delay: Duration::from_millis(5),
            turn_timeout,
            next_deal_pause: Duration::from_millis(10),
            trick_pause: Duration::from_millis(5),
            round_pause: Duration::from_millis(2),
            deal_card: Duration::ZERO,
            claim_window: Duration::from_millis(5),
            afk_takeover: 2,
            tour_join: Duration::from_millis(1500),
            tour_start: Duration::from_secs(1),
            start_countdown: Duration::ZERO,
            wait_grace: Duration::from_millis(400),
            ai_wait,
            return_time: Duration::from_millis(600),
            done_keep: Duration::from_secs(3),
        },
        max_tables: 10,
        admin_ids: vec![-1],
        ai_api: None,
        relay,
        telegram: None,
    };
    let state = app::state_with_bank(&config, bank);
    let router = app::router(Arc::clone(&state), &config);
    let listener = tokio::net::TcpListener::bind(config.addr).await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (addr, state)
}

async fn connect(addr: SocketAddr) -> Ws {
    connect_async(format!("ws://{addr}/ws")).await.unwrap().0
}

async fn send(ws: &mut Ws, v: Value) {
    ws.send(Message::Text(v.to_string().into())).await.unwrap();
}

/// Shartga mos keladigan birinchi xabarni kutadi.
async fn recv_until(ws: &mut Ws, what: &str, pred: impl Fn(&Value) -> bool) -> Value {
    recv_within(ws, 5, what, pred).await
}

async fn recv_within(ws: &mut Ws, secs: u64, what: &str, pred: impl Fn(&Value) -> bool) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        let msg = tokio::time::timeout_at(deadline, ws.next())
            .await
            .unwrap_or_else(|_| panic!("kutilgan xabar kelmadi: {what}"))
            .expect("ulanish yopildi")
            .unwrap();
        if let Message::Text(t) = msg {
            let v: Value = serde_json::from_str(&t).unwrap();
            if pred(&v) {
                return v;
            }
        }
    }
}

async fn login(addr: SocketAddr, id: u32, name: &str) -> Ws {
    let mut ws = connect(addr).await;
    send(&mut ws, json!({"type": "hello", "init_data": format!("dev:{id}:{name}")})).await;
    let w = recv_until(&mut ws, "welcome", |v| v["type"] == "welcome").await;
    assert_eq!(w["player"]["id"], -(id as i64));
    ws
}

fn is_state(v: &Value) -> bool {
    v["type"] == "state"
}

#[tokio::test]
async fn health_and_bad_login() {
    let addr = start().await;
    let mut ws = connect(addr).await;
    send(&mut ws, json!({"type": "hello", "init_data": "user=1&hash=00"})).await;
    let e = recv_until(&mut ws, "auth xatosi", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "auth");

    let mut ws = connect(addr).await;
    send(&mut ws, json!({"type": "ping"})).await;
    let e = recv_until(&mut ws, "hello talabi", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "auth");

    // /health oddiy HTTP so'rov bilan.
    let mut s = TcpStream::connect(addr).await.unwrap();
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    s.write_all(b"GET /health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").await.unwrap();
    let mut body = String::new();
    s.read_to_string(&mut body).await.unwrap();
    assert!(body.starts_with("HTTP/1.1 200"), "{body}");
    assert!(body.contains("\"ok\":true"));
}

#[tokio::test]
async fn friends_play_durak_over_websocket() {
    let addr = start().await;
    let mut ali = login(addr, 1, "Ali").await;
    let mut vali = login(addr, 2, "Vali").await;

    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 100}))
        .await;
    let s = recv_until(&mut ali, "stol holati", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    assert_eq!(s["table"]["stage"], "waiting");
    assert_eq!(s["table"]["you"], 0);

    send(&mut vali, json!({"type": "open_tables"})).await;
    let t = recv_until(&mut vali, "ochiq stollar", |v| v["type"] == "tables").await;
    assert!(t["tables"].as_array().unwrap().iter().any(|x| x["code"] == code.as_str()));

    send(&mut vali, json!({"type": "join_table", "code": code.to_lowercase()})).await;
    let sv = recv_until(&mut vali, "o'yin boshlandi", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    let sa = recv_until(&mut ali, "o'yin boshlandi", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    assert_eq!(sv["table"]["you"], 1);
    // O'yin turi va o'yin holati alohida kalitlarda (avval ikkalasi `game` edi).
    assert_eq!(sv["table"]["game"], "durak");
    assert_eq!(sv["table"]["play"]["game"], "durak");

    // Begona qo'l ko'rinmaydi.
    let hand_a = sa["table"]["play"]["view"]["hand"].as_array().unwrap().clone();
    let hand_v = sv["table"]["play"]["view"]["hand"].as_array().unwrap().clone();
    assert_eq!(hand_a.len(), 6);
    assert!(hand_a.iter().all(|c| !hand_v.contains(c)));

    // Hujumchi eng birinchi kartasi bilan yuradi.
    let pending = sa["table"]["pending"][0].as_u64().unwrap();
    let (ws, st) = if pending == 0 { (&mut ali, &sa) } else { (&mut vali, &sv) };
    let rev = st["table"]["rev"].as_u64().unwrap();
    let card = st["table"]["play"]["view"]["hand"][0].clone();
    let mv = json!({"game": "durak", "action": {"attack": [card]}});

    send(ws, json!({"type": "action", "code": code, "rev": rev + 5, "req": 1, "move": mv})).await;
    let e = recv_until(ws, "eskirgan", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "stale");
    assert_eq!(e["req"], 1);

    send(ws, json!({"type": "action", "code": code, "rev": rev, "req": 1, "move": mv})).await;
    let after = recv_until(ws, "yurishdan keyin", |v| is_state(v) && v["table"]["rev"].as_u64().unwrap() > rev).await;
    assert_eq!(after["table"]["your_req"], 1);
    assert_eq!(after["table"]["play"]["view"]["table"][0]["attack"], card);

    send(ws, json!({"type": "action", "code": code, "rev": after["table"]["rev"], "req": 1, "move": mv})).await;
    let e = recv_until(ws, "takroriy", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "duplicate");

    // Noqonuniy yurish: navbati bo'lmagan o'yinchi hujum qiladi.
    let (other, other_state) = if pending == 0 { (&mut vali, &sv) } else { (&mut ali, &sa) };
    let fresh = recv_until(other, "raqib yurishi", |v| is_state(v) && v["table"]["rev"].as_u64().unwrap() > rev).await;
    let card = other_state["table"]["play"]["view"]["hand"][0].clone();
    send(
        other,
        json!({"type": "action", "code": code, "rev": fresh["table"]["rev"], "req": 1, "move": {"game": "durak", "action": {"attack": [card]}}}),
    )
    .await;
    let e = recv_until(other, "noqonuniy", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "illegal");

    // Chiqish: o'rinni bot oladi, qolgan o'yinchi buni ko'radi.
    send(&mut vali, json!({"type": "leave", "code": code})).await;
    recv_until(&mut vali, "chiqdi", |v| v["type"] == "left").await;
    recv_until(&mut ali, "avtopilot", |v| is_state(v) && v["table"]["seats"][1]["autopilot"] == true).await;
}

#[tokio::test]
async fn bot_table_plays_itself_to_the_end_with_timeouts() {
    let addr = start().await;
    let mut ali = login(addr, 3, "Ali").await;
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "bot", "penalty_limit": 6}))
        .await;
    let s = recv_until(&mut ali, "boshlandi", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    assert_eq!(s["table"]["seats"][1]["bot"], true);

    // Begona o'yinchi bot stoliga kira olmaydi.
    let mut vali = login(addr, 4, "Vali").await;
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    let e = recv_until(&mut vali, "bot stoli", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "bot_table");

    // Ali ochkolarni bot mantig'iga topshiradi: chiqib, o'rni avtopilotga o'tadi,
    // keyin qaytib keladi va o'yin oxirini ko'radi.
    send(&mut ali, json!({"type": "leave", "code": code})).await;
    recv_until(&mut ali, "chiqdi", |v| v["type"] == "left").await;
    // Stolda odam qolmadi, u yopiladi.
    tokio::time::sleep(Duration::from_millis(50)).await;
    send(&mut ali, json!({"type": "join_table", "code": code})).await;
    let e = recv_until(&mut ali, "yopilgan", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "not_found");
}

#[tokio::test]
async fn reconnect_returns_to_same_seat() {
    let addr = start().await;
    let mut ali = login(addr, 5, "Ali").await;
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 3, "mode": "friends", "stake": 100}))
        .await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    drop(ali);

    let mut vali = login(addr, 6, "Vali").await;
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    let s = recv_until(&mut vali, "stol", is_state).await;
    assert_eq!(s["table"]["you"], 1);
    recv_until(&mut vali, "Ali uzildi", |v| is_state(v) && v["table"]["seats"][0]["connected"] == false).await;

    let mut ali = login(addr, 5, "Ali").await;
    send(&mut ali, json!({"type": "join_table", "code": code})).await;
    let s = recv_until(&mut ali, "qaytdi", is_state).await;
    assert_eq!(s["table"]["you"], 0);
    recv_until(&mut vali, "Ali qaytdi", |v| is_state(v) && v["table"]["seats"][0]["connected"] == true).await;
}

async fn login_wallet(addr: SocketAddr, id: u32, name: &str) -> (Ws, Value) {
    let mut ws = connect(addr).await;
    send(&mut ws, json!({"type": "hello", "init_data": format!("dev:{id}:{name}")})).await;
    let w = recv_until(&mut ws, "welcome", |v| v["type"] == "welcome").await;
    (ws, w["wallet"].clone())
}

async fn balance(ws: &mut Ws) -> i64 {
    recv_until(ws, "balans", |v| v["type"] == "balance").await["balance"].as_i64().unwrap()
}

#[tokio::test]
async fn coins_bonus_hold_and_release() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, wallet) = login_wallet(addr, 1, "Ali").await;
    assert_eq!(wallet["balance"], 5000);
    assert_eq!(wallet["daily_ready"], true);

    // Kunlik sovg'a bir marta.
    send(&mut ali, json!({"type": "claim_daily"})).await;
    let w = recv_until(&mut ali, "sovg'a", |v| v["type"] == "wallet").await;
    assert_eq!((w["gift"].as_i64(), w["wallet"]["balance"].as_i64()), (Some(500), Some(5500)));
    send(&mut ali, json!({"type": "claim_daily"})).await;
    let w = recv_until(&mut ali, "sovg'a yo'q", |v| v["type"] == "wallet").await;
    assert!(w.get("gift").is_none());
    assert_eq!(w["wallet"]["daily_ready"], false);
    // Qayta kirganda bonus yana berilmaydi.
    let (_again, wallet) = login_wallet(addr, 1, "Ali").await;
    assert_eq!(wallet["balance"], 5500);

    // Tikishli stol: o'tirganda yechiladi, boshlanmasdan chiqsa qaytadi.
    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 1000}))
        .await;
    assert_eq!(balance(&mut ali).await, 4500);
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    assert_eq!(s["table"]["stake"], 1000);
    send(&mut ali, json!({"type": "open_tables"})).await;
    let t = recv_until(&mut ali, "ochiq stollar", |v| v["type"] == "tables").await;
    assert_eq!(t["tables"][0]["stake"], 1000);
    send(&mut ali, json!({"type": "leave", "code": code})).await;
    assert_eq!(balance(&mut ali).await, 5500);
    recv_until(&mut ali, "chiqdi", |v| v["type"] == "left").await;

    // Tanga yetmasa stol ochilmaydi.
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "stake": 10000}))
        .await;
    let e = recv_until(&mut ali, "tanga yetmaydi", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "funds");
    // Bot bilan mashq tikishsiz.
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "bot", "stake": 100})).await;
    let e = recv_until(&mut ali, "bot tikishsiz", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "bad_request");
    // Onlayn stol tekin ochilmaydi (do'stlar ham, ochiq ham).
    for mode in ["friends", "public"] {
        send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": mode})).await;
        let e = recv_until(&mut ali, "tekin onlayn yo'q", |v| v["type"] == "error").await;
        assert_eq!(e["code"], "bad_request");
    }
    // Tikish 100 000 000 gacha; ro'yxatda yo'q qiymat rad etiladi.
    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 777}))
        .await;
    let e = recv_until(&mut ali, "noto'g'ri tikish", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "bad_request");
    send(
        &mut ali,
        json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 100_000_000}),
    )
    .await;
    let e = recv_until(&mut ali, "100 mln uchun tanga yetmaydi", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "funds");

    // Qo'shilmoqchi bo'lganda ham tekshiriladi.
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "friends", "stake": 5000}))
        .await;
    assert_eq!(balance(&mut ali).await, 500);
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    send(&mut vali, json!({"type": "claim_daily"})).await;
    recv_until(&mut vali, "sovg'a", |v| v["type"] == "wallet").await;
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    assert_eq!(balance(&mut vali).await, 500);
    recv_until(&mut vali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;

    send(&mut vali, json!({"type": "history"})).await;
    let h = recv_until(&mut vali, "tarix", |v| v["type"] == "history").await;
    let kinds: Vec<&str> = h["entries"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["stake", "daily", "welcome"]);

    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// O'yin paytida chiqib ketgan yutqazadi, qolgani bankni oladi (5% komissiya).
#[tokio::test]
async fn leaver_loses_stake_to_player_who_stayed() {
    let bank = Bank::memory();
    // Navbat vaqti qisqa: Ali javob bermaydi va o'yinni server oxirigacha yuradi.
    let addr = start_with(Duration::from_millis(60), bank.clone()).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "penalty_limit": 6, "stake": 500})).await;
    assert_eq!(balance(&mut ali).await, 4500);
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    assert_eq!(balance(&mut vali).await, 4500);
    recv_until(&mut vali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    send(&mut vali, json!({"type": "leave", "code": code})).await;
    recv_until(&mut vali, "chiqdi", |v| v["type"] == "left").await;

    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    let mut rating = Value::Null;
    let fin = loop {
        let msg = tokio::time::timeout_at(deadline, ali.next()).await.expect("o'yin tugamadi").unwrap().unwrap();
        let Message::Text(t) = msg else { continue };
        let v: Value = serde_json::from_str(&t).unwrap();
        if v["type"] == "rating" {
            rating = v["change"].clone();
        }
        if is_state(&v) && v["table"]["result"].is_array() {
            break v;
        }
    };
    // Tikishli g'alaba ligaga yoziladi.
    assert_eq!(
        (rating["game"].as_str(), rating["old"].as_i64(), rating["new"].as_i64()),
        (Some("bura"), Some(1000), Some(1016))
    );
    send(&mut ali, json!({"type": "league", "game": "bura"})).await;
    let l = recv_until(&mut ali, "liga", |v| v["type"] == "league").await;
    assert_eq!((l["me"]["rank"].as_i64(), l["me"]["rating"].as_i64()), (Some(1), Some(1016)));
    assert_eq!(l["top"][1]["id"], -2);
    assert_eq!(l["leagues"].as_array().unwrap().len(), 6);
    assert_eq!(fin["table"]["stage"], "finished");
    assert_eq!(fin["table"]["result"], json!([450, -500]));
    assert_eq!(bank.wallet(-1, 0).await.unwrap().balance, 5450);
    assert_eq!(bank.wallet(-2, 0).await.unwrap().balance, 4500);

    // Vali lobbida hamyonini qayta so'raydi.
    send(&mut vali, json!({"type": "wallet"})).await;
    let w = recv_until(&mut vali, "hamyon", |v| v["type"] == "wallet").await;
    assert_eq!(w["wallet"]["balance"], 4500);

    // «Yana o'ynaymiz» keyingi o'yin tikishini muzlatadi; chiqsa qaytadi.
    send(&mut ali, json!({"type": "ready", "code": code})).await;
    assert_eq!(balance(&mut ali).await, 4950);
    send(&mut ali, json!({"type": "leave", "code": code})).await;
    assert_eq!(balance(&mut ali).await, 5450);

    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Viloyatlar jangi: ega boshlaydi, o'yinchi viloyatini tanlaydi, haqiqiy g'alaba ochko beradi,
/// muddat tugaganda g'olib viloyat sovrin oladi.
#[tokio::test]
async fn regions_battle_from_start_to_prizes() {
    let bank = Bank::memory();
    let (addr, app) = start_copy(Duration::from_millis(60), bank.clone()).await;
    let battle = |v: &Value| v["type"] == "battle";
    let err = |v: &Value| v["type"] == "error";

    // Jang yo'q: ekran bo'sh, viloyat tanlab bo'lmaydi.
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    send(&mut ali, json!({"type": "battle"})).await;
    assert_eq!(recv_until(&mut ali, "jang", battle).await["battle"], Value::Null);
    send(&mut ali, json!({"type": "battle_join", "region": "samarqand"})).await;
    assert_eq!(recv_until(&mut ali, "xato", err).await["code"], "not_found");

    // Faqat ega (dev -1) boshlaydi; muddat va sovrin tekshiriladi.
    let (mut vali, w) = login_wallet(addr, 2, "Vali").await;
    assert!(w.get("battle").is_none());
    let start =
        |days: i64, top: i64| json!({"type": "admin_battle_start", "days": days, "top_prize": top, "all_prize": 1000});
    send(&mut vali, start(15, 100_000)).await;
    assert_eq!(recv_until(&mut vali, "taqiq", err).await["code"], "forbidden");
    for bad in [start(4, 100_000), start(15, -1), start(15, 10_000_001)] {
        send(&mut ali, bad).await;
        assert_eq!(recv_until(&mut ali, "xato", err).await["code"], "bad_request");
    }
    send(&mut ali, start(15, 100_000)).await;
    let b = recv_until(&mut ali, "boshlandi", battle).await["battle"].clone();
    assert_eq!((b["days"].as_i64(), b["finished"].as_bool()), (Some(15), Some(false)));
    assert_eq!(
        (b["top_n"].as_i64(), b["min_wins"].as_i64(), b["item"].as_str()),
        (Some(5), Some(10), Some("back:toj"))
    );
    assert!(b["ends_in_s"].as_i64().unwrap() > 15 * 86_400 - 60);
    assert_eq!(b["regions"].as_array().unwrap().len(), 14);
    assert!(b.get("me").is_none());
    send(&mut ali, start(7, 5)).await;
    assert_eq!(recv_until(&mut ali, "ikkinchisi", err).await["code"], "started");

    // Viloyat birinchi ochkogacha almashadi.
    send(&mut ali, json!({"type": "battle_join", "region": "mars"})).await;
    assert_eq!(recv_until(&mut ali, "xato", err).await["code"], "bad_request");
    for r in ["buxoro", "samarqand"] {
        send(&mut ali, json!({"type": "battle_join", "region": r})).await;
        let b = recv_until(&mut ali, "tanlandi", battle).await["battle"].clone();
        assert_eq!(b["me"], json!({"region": r, "wins": 0, "place": 0}));
    }

    // Haqiqiy o'yin: Vali chiqib ketadi, Ali yutadi va viloyatiga ochko tushadi.
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "penalty_limit": 6, "stake": 500})).await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    recv_until(&mut vali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    send(&mut vali, json!({"type": "leave", "code": code})).await;
    let win = |v: &Value| v["type"] == "battle_win";
    let w = recv_within(&mut ali, 30, "ochko", win).await;
    assert_eq!(
        w,
        json!({"type": "battle_win", "region": "samarqand", "wins": 1, "place": 1, "total": 1, "counted": true})
    );

    // Viloyat tanlamagan g'olibga eslatiladi; bir raqib ustidan har bir g'alaba ochko.
    let game = |a: (i64, bool), b: (i64, bool)| Finished {
        code: "AB23CD".into(),
        outcome: vec![a, b],
        ai_lost: false,
        played: vec![],
        private: false,
    };
    app.social.game_over(&game((-1, false), (-2, true))).await;
    let w = recv_until(&mut vali, "eslatma", win).await;
    assert_eq!((w.get("region"), w["counted"].as_bool()), (None, Some(false)));
    for i in 2..=6 {
        app.social.game_over(&game((-1, true), (-2, false))).await;
        let w = recv_until(&mut ali, "ochko", win).await;
        assert_eq!((w["wins"].as_i64(), w["counted"].as_bool()), (Some(i), Some(true)), "{w}");
    }
    // Bot bilan o'yin (yolg'iz odam) ochko bermaydi.
    let alone = |ai_lost| Finished {
        code: "AB23CD".into(),
        outcome: vec![(-1, true)],
        ai_lost,
        played: vec![],
        private: false,
    };
    app.social.game_over(&alone(false)).await;
    send(&mut ali, json!({"type": "battle_join", "region": "buxoro"})).await;
    let b = recv_until(&mut ali, "almashmaydi", battle).await["battle"].clone();
    assert_eq!(b["me"], json!({"region": "samarqand", "wins": 6, "place": 1}));
    assert_eq!((b["top_of"].as_str(), b["top"][0]["name"].as_str()), (Some("samarqand"), Some("Ali")));
    assert_eq!(b["regions"][0], json!({"id": "samarqand", "wins": 6, "players": 1}));

    // Jang havolasi: ekran ochilsin va taklif qilgan odam ham tanilsin.
    let mut guli = connect(addr).await;
    send(&mut guli, json!({"type": "hello", "init_data": "dev:3:Guli", "start": "viloyat_-1"})).await;
    let w = recv_until(&mut guli, "welcome", |v| v["type"] == "welcome").await;
    assert_eq!((w["battle"].as_bool(), w["ref"]["from"]["name"].as_str()), (Some(true), Some("Ali")));
    recv_until(&mut guli, "bosh sahifadagi jang", battle).await;

    // AI ustidan g'alaba ham ochko, chegarasiz. Yutqazgan odamga hech narsa.
    let lost = Finished { outcome: vec![(-1, false)], ..alone(true) };
    app.social.game_over(&lost).await;
    for i in 7..=13 {
        app.social.game_over(&alone(true)).await;
        let w = recv_until(&mut ali, "ochko", win).await;
        assert_eq!((w["wins"].as_i64(), w["counted"].as_bool()), (Some(i), Some(true)), "{w}");
    }

    // To'xtatilsa sovrin yo'q.
    let before = bank.wallet(-1, 0).await.unwrap().balance;
    send(&mut vali, json!({"type": "admin_battle_stop"})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", err).await["code"], "forbidden");
    send(&mut ali, json!({"type": "admin_battle_stop"})).await;
    assert_eq!(recv_until(&mut ali, "to'xtadi", battle).await["battle"], Value::Null);
    send(&mut ali, json!({"type": "admin_battle_stop"})).await;
    assert_eq!(recv_until(&mut ali, "xato", err).await["code"], "not_found");
    assert_eq!(bank.wallet(-1, 0).await.unwrap().balance, before);

    // Muddati tugaydigan jang (oldinroq boshlangan): yakunda g'olib viloyatga sovrin.
    let now =
        i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()).unwrap();
    let b = bank.battle_start(-1, 3, 70_000, 2_000, now - 3 * 86_400 + 2).await.unwrap().unwrap();
    bank.battle_join(b.id, -1, "xorazm", now).await.unwrap();
    bank.battle_join(b.id, -2, "xorazm", now).await.unwrap();
    bank.battle_join(b.id, -3, "navoiy", now).await.unwrap();
    for _ in 0..10 {
        // Har safar boshqa raqib: kunlik chegara xalaqit bermaydi.
        bank.battle_score(b.id, &[-1], now).await.unwrap();
    }
    bank.battle_score(b.id, &[-2], now).await.unwrap();
    bank.battle_score(b.id, &[-3], now).await.unwrap();
    app.social.battles.forget();
    app.social.battles.close_due().await.unwrap();
    assert_eq!(bank.battle_latest().await.unwrap().unwrap().closed_at, None, "hali vaqti bor");
    tokio::time::sleep(Duration::from_millis(2_100)).await;
    app.social.battles.close_due().await.unwrap();
    let prize = |v: &Value| v["type"] == "battle_prize";
    let p = recv_until(&mut ali, "sovrin", prize).await;
    assert_eq!(
        p,
        json!({"type": "battle_prize", "region": "xorazm", "reward": 70_000, "top": true, "gold": 30, "balance": before + 70_000})
    );
    let p = recv_until(&mut vali, "sovrin", prize).await;
    assert_eq!((p["reward"].as_i64(), p["top"].as_bool()), (Some(2_000), Some(false)));
    // Natija hali ko'rinadi, ikkinchi marta yopilmaydi.
    send(&mut guli, json!({"type": "battle"})).await;
    let b = recv_until(&mut guli, "natija", battle).await["battle"].clone();
    assert_eq!(
        (b["finished"].as_bool(), b["winner"].as_str(), b["top_of"].as_str()),
        (Some(true), Some("xorazm"), Some("xorazm"))
    );
    assert_eq!((b["top"][0]["wins"].as_i64(), b["me"]["region"].as_str()), (Some(10), Some("navoiy")));
    app.social.battles.close_due().await.unwrap();
    assert_eq!(bank.wallet(-1, 0).await.unwrap().balance, before + 70_000);
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn owner_manages_admins_and_sees_stats() {
    let addr = start().await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, json!({"type": "admin"})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");

    send(&mut ali, json!({"type": "admin"})).await;
    let p = recv_until(&mut ali, "panel", |v| v["type"] == "admin").await;
    assert_eq!(p["role"], "owner");
    assert_eq!(p["stats"]["players"], 2);
    assert_eq!(p["stats"]["online"], 2);
    assert_eq!(p["stats"]["minted_total"], 10_000);
    assert_eq!(p["admins"][0]["owner"], true);

    send(&mut ali, json!({"type": "admin_find", "query": "val"})).await;
    let f = recv_until(&mut ali, "qidiruv", |v| v["type"] == "players").await;
    assert_eq!(f["players"][0]["id"], -2);
    send(&mut ali, json!({"type": "admin_add", "player": 999})).await;
    assert_eq!(recv_until(&mut ali, "yo'q o'yinchi", |v| v["type"] == "error").await["code"], "not_found");
    send(&mut ali, json!({"type": "admin_add", "player": -2})).await;
    let p = recv_until(&mut ali, "panel", |v| v["type"] == "admin").await;
    assert_eq!(p["admins"].as_array().unwrap().len(), 2);

    // Yangi admin panelni ko'radi, lekin admin qo'sha olmaydi.
    let (mut vali2, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali2, json!({"type": "admin"})).await;
    assert_eq!(recv_until(&mut vali2, "panel", |v| v["type"] == "admin").await["role"], "admin");
    send(&mut vali2, json!({"type": "admin_remove", "player": -2})).await;
    assert_eq!(recv_until(&mut vali2, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    // Telegram yo'q: kanal qo'shib bo'lmaydi.
    send(&mut vali2, json!({"type": "admin_add_channel", "chat": "@kanal", "reward": 100})).await;
    assert_eq!(recv_until(&mut vali2, "telegram", |v| v["type"] == "error").await["code"], "unavailable");

    send(&mut ali, json!({"type": "admin_remove", "player": -1})).await;
    assert_eq!(recv_until(&mut ali, "ega", |v| v["type"] == "error").await["code"], "bad_request");
    send(&mut ali, json!({"type": "admin_remove", "player": -2})).await;
    let p = recv_until(&mut ali, "panel", |v| v["type"] == "admin").await;
    assert_eq!(p["admins"].as_array().unwrap().len(), 1);

    let _ = vali;
}

/// Instagram sahifasi: admin nomini yozadi, o'yinchi ochib qaytsa bir marta tanga oladi. Telegram
/// kerak emas va u hech kimni o'yindan to'xtatmaydi.
#[tokio::test]
async fn instagram_page_pays_once_and_is_never_required() {
    let addr = start().await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    let save = |name: &str, reward: i64| json!({"type": "admin_set_instagram", "name": name, "reward": reward});
    let tasks = |v: Value| v["tasks"].as_array().unwrap().clone();

    // Nom yozilmaguncha hech kimga ko'rinmaydi; uni faqat admin yozadi.
    send(&mut vali, json!({"type": "tasks"})).await;
    assert!(tasks(recv_until(&mut vali, "vazifalar", |v| v["type"] == "tasks").await).is_empty());
    send(&mut vali, save("begona", 1_000)).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    for (name, reward) in [("https://t.me/kartaxona_bot", 10), ("kartaxona_bot", -1), ("kartaxona_bot", 100_001)] {
        send(&mut ali, save(name, reward)).await;
        let e = recv_until(&mut ali, "noto'g'ri", |v| v["type"] == "error").await;
        assert_eq!(e["code"], "bad_request", "{name} {reward}");
    }
    send(&mut ali, save("https://instagram.com/kartaxona_bot?igsh=abc", 1_000)).await;
    let c = recv_until(&mut ali, "panel", |v| v["type"] == "admin").await["channels"][0].clone();
    assert_eq!((&c["kind"], &c["username"]), (&json!("instagram"), &json!("kartaxona_bot")));
    assert_eq!((&c["active"], &c["required"], &c["reward"]), (&json!(true), &json!(false), &json!(1_000)));

    send(&mut vali, json!({"type": "tasks"})).await;
    let t = tasks(recv_until(&mut vali, "vazifalar", |v| v["type"] == "tasks").await)[0].clone();
    assert_eq!(t["link"], "https://www.instagram.com/kartaxona_bot/");
    assert_eq!((&t["reward"], &t["done"]), (&json!(1_000), &json!(false)));
    send(&mut vali, json!({"type": "check_task", "id": t["id"]})).await;
    let paid = recv_until(&mut vali, "mukofot", |v| v["type"] == "task_done").await;
    assert_eq!((&paid["reward"], &paid["balance"]), (&json!(1_000), &json!(6_000)));
    send(&mut vali, json!({"type": "check_task", "id": t["id"]})).await;
    assert_eq!(wallet_balance(&mut vali).await, 6_000, "ikkinchi marta mukofot yo'q");

    // «Majburiy» so'ralsa ham belgilanmaydi va o'yin ochilaveradi.
    let must = json!({"type": "admin_set_channel", "id": t["id"], "active": true, "reward": 1_000, "required": true});
    send(&mut ali, must).await;
    let p = recv_until(&mut ali, "panel", |v| v["type"] == "admin").await;
    assert_eq!((&p["channels"][0]["required"], &p["channels"][0]["claimed"]), (&json!(false), &json!(1)));
    send(&mut vali, json!({"type": "create_table", "game": "durak", "mode": "bot", "players": 2})).await;
    recv_until(&mut vali, "stol", |v| v["type"] == "state").await;

    // O'chirilsa hammadan yo'qoladi, mukofot ham berilmaydi.
    send(&mut ali, json!({"type": "admin_set_channel", "id": t["id"], "active": false, "reward": 1_000})).await;
    recv_until(&mut ali, "panel", |v| v["type"] == "admin").await;
    send(&mut ali, json!({"type": "check_task", "id": t["id"]})).await;
    assert_eq!(recv_until(&mut ali, "yo'q", |v| v["type"] == "error").await["code"], "not_found");
    send(&mut vali, json!({"type": "tasks"})).await;
    assert!(tasks(recv_until(&mut vali, "vazifalar", |v| v["type"] == "tasks").await).is_empty());
}

async fn wallet_balance(ws: &mut Ws) -> i64 {
    send(ws, json!({"type": "wallet"})).await;
    recv_until(ws, "hamyon", |v| v["type"] == "wallet").await["wallet"]["balance"].as_i64().unwrap()
}

#[tokio::test]
async fn tournament_runs_to_champion_with_walkovers() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let names = ["Ali", "Gani", "Sami", "Vali"];
    let mut ws = Vec::new();
    for (i, n) in names.iter().enumerate() {
        ws.push(login(addr, 31 + i as u32, n).await);
    }
    send(&mut ws[0], json!({"type": "create_tour", "game": "durak", "size": 4, "fee": 100, "delay_min": 5})).await;
    let t = recv_until(&mut ws[0], "turnir", |v| v["type"] == "tour").await;
    let id = t["tour"]["id"].as_str().unwrap().to_string();
    assert_eq!(t["tour"]["status"], "registering");
    assert_eq!(t["tour"]["players"].as_array().unwrap().len(), 1);
    assert_eq!(wallet_balance(&mut ws[0]).await, 4_900);

    // Oddiy o'yinchi rasmiy turnir ocholmaydi.
    send(&mut ws[1], json!({"type": "create_tour", "game": "bura", "size": 8, "delay_min": 5, "official": true})).await;
    let e = recv_until(&mut ws[1], "taqiq", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "forbidden");

    for w in ws.iter_mut().skip(1) {
        send(w, json!({"type": "join_tour", "id": id.to_lowercase()})).await;
    }
    // To'ldi: qavs tuzildi, har kimga o'yini keldi. Alifbo bo'yicha oldingi
    // o'yinchi stolga kiradi, raqibi kelmaydi va texnik mag'lub bo'ladi.
    let mut opponents = Vec::new();
    for (i, w) in ws.iter_mut().enumerate() {
        let m = recv_until(w, "turnir o'yini", |v| v["type"] == "tour_match").await;
        assert_eq!(m["tour"], id.as_str());
        assert_eq!(m["round"], 0);
        let opp = m["opponent"].as_str().unwrap().to_string();
        if names[i] < opp.as_str() {
            send(w, json!({"type": "join_table", "code": m["code"]})).await;
            let s = recv_until(w, "stol", is_state).await;
            assert_eq!(s["table"]["stage"], "waiting");
        }
        opponents.push(opp);
    }
    let ali_opp = opponents[0].clone();
    let finalist = names.iter().filter(|n| **n != "Ali" && **n != ali_opp).min().unwrap().to_string();
    let fi = names.iter().position(|n| *n == finalist).unwrap();

    let m = recv_until(&mut ws[0], "final", |v| v["type"] == "tour_match").await;
    assert_eq!(m["round"], 1);
    assert_eq!(m["opponent"], finalist.as_str());
    send(&mut ws[0], json!({"type": "join_table", "code": m["code"]})).await;
    let m2 = recv_until(&mut ws[fi], "final", |v| v["type"] == "tour_match").await;
    assert_eq!(m2["code"], m["code"]);

    let done =
        recv_until(&mut ws[0], "turnir tugadi", |v| v["type"] == "tour" && v["tour"]["status"] == "finished").await;
    assert_eq!(done["tour"]["champion"], -31);
    assert_eq!(done["tour"]["pool"], 380);
    let payouts = done["tour"]["payouts"].as_array().unwrap();
    assert_eq!(payouts[0], json!([-31, 266]));
    assert_eq!(payouts[1], json!([-(31 + fi as i64), 114]));
    assert!(done["tour"]["rounds"][0].as_array().unwrap().iter().all(|m| m["walkover"] == true));

    assert_eq!(wallet_balance(&mut ws[0]).await, 5_000 - 100 + 266);
    assert_eq!(wallet_balance(&mut ws[fi]).await, 5_000 - 100 + 114);
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
    assert_eq!(minted, 20_000);

    // Ro'yxatda tugagan turnir ko'rinadi (qatnashchi uchun).
    send(&mut ws[2], json!({"type": "tours"})).await;
    let l = recv_until(&mut ws[2], "ro'yxat", |v| v["type"] == "tours").await;
    assert!(l["tours"].as_array().unwrap().iter().any(|t| t["id"] == id.as_str()));
}

#[tokio::test]
async fn tournament_leave_and_cancel_refund_fees() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let mut dina = login(addr, 41, "Dina").await;
    let mut olim = login(addr, 42, "Olim").await;
    send(
        &mut dina,
        json!({"type": "create_tour", "game": "bura", "size": 8, "fee": 500, "delay_min": 60, "name": "Juma kechasi"}),
    )
    .await;
    let t = recv_until(&mut dina, "turnir", |v| v["type"] == "tour").await;
    let id = t["tour"]["id"].as_str().unwrap().to_string();
    assert_eq!(t["tour"]["name"], "Juma kechasi");
    assert!(t["tour"]["starts_in_s"].as_i64().unwrap() > 3_500);

    send(&mut olim, json!({"type": "join_tour", "id": id})).await;
    recv_until(&mut olim, "qo'shildi", |v| v["type"] == "tour" && v["tour"]["players"].as_array().unwrap().len() == 2)
        .await;
    assert_eq!(wallet_balance(&mut olim).await, 4_500);
    send(&mut olim, json!({"type": "leave_tour", "id": id})).await;
    recv_until(&mut olim, "chiqdi", |v| v["type"] == "tour" && v["tour"]["players"].as_array().unwrap().len() == 1)
        .await;
    assert_eq!(wallet_balance(&mut olim).await, 5_000);

    // Begona bekor qilolmaydi, ochgan bekor qiladi: badal qaytadi.
    send(&mut olim, json!({"type": "cancel_tour", "id": id})).await;
    assert_eq!(recv_until(&mut olim, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut dina, json!({"type": "cancel_tour", "id": id})).await;
    recv_until(&mut dina, "bekor", |v| v["type"] == "tour" && v["tour"]["status"] == "cancelled").await;
    assert_eq!(wallet_balance(&mut dina).await, 5_000);
    send(&mut olim, json!({"type": "join_tour", "id": id})).await;
    assert_eq!(recv_until(&mut olim, "yopiq", |v| v["type"] == "error").await["code"], "started");
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn shop_equip_chat_and_xp() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;

    // Do'kon va bezak tanlash.
    send(&mut ali, json!({"type": "shop"})).await;
    let s = recv_until(&mut ali, "do'kon", |v| v["type"] == "shop").await;
    assert_eq!(s["profile"]["table"], "table:firuza");
    assert_eq!(s["profile"]["level"], 1);
    send(&mut ali, json!({"type": "buy", "item": "table:zumrad"})).await;
    assert_eq!(balance(&mut ali).await, 0);
    send(&mut ali, json!({"type": "equip", "item": "table:zumrad"})).await;
    let p = recv_until(&mut ali, "profil", |v| v["type"] == "profile").await;
    assert_eq!(p["profile"]["table"], "table:zumrad");

    // Stoldagi chat: hamma ko'radi, so'kinish yopiladi, soniyasiga bittadan ortig'i tashlanadi.
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    // Onlayn stol faqat tikish bilan: Ali hamma tangasini sarfladi, unga 100 tanga beramiz.
    bank.grant("test:ali", "prize", -1, 100, None).await.unwrap();
    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "friends", "stake": 100}))
        .await;
    let st = recv_until(&mut ali, "stol", is_state).await;
    let code = st["table"]["code"].as_str().unwrap().to_string();
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    recv_until(&mut vali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    send(&mut vali, json!({"type": "chat", "code": code, "text": "omad,  fuck!"})).await;
    send(&mut vali, json!({"type": "chat", "code": code, "text": "ikkinchi"})).await;
    let c = recv_until(&mut ali, "chat", |v| v["type"] == "chat").await;
    assert_eq!(
        (c["text"].as_str(), c["name"].as_str(), c["seat"].as_u64()),
        (Some("omad, *****"), Some("Vali"), Some(1))
    );

    // Admin chatni taqiqlasa xabar yuborilmaydi.
    bank.set_chat_ban(-2, true).await.unwrap();
    send(&mut vali, json!({"type": "chat", "code": code, "text": "salom"})).await;
    let e = recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "forbidden");
}

/// Kutish xonasidan ilovani yopib ketgan va qaytmagan o'yinchi o'rnidan chiqariladi:
/// tikishi qaytadi, odam qolmagan stol yopiladi va ochiq ro'yxatdan yo'qoladi.
#[tokio::test]
async fn icon_on_the_phone_screen_pays_once() {
    let addr = start().await;
    let mut a = login(addr, 71, "Belgi").await;
    let had = wallet_balance(&mut a).await;
    send(&mut a, json!({"type": "tasks"})).await;
    let t = recv_until(&mut a, "vazifalar", |m| m["type"] == "tasks").await;
    assert_eq!(t["icon"], json!({"reward": 1000, "done": false}));

    send(&mut a, json!({"type": "icon_added"})).await;
    let d = recv_until(&mut a, "mukofot", |m| m["type"] == "task_done").await;
    assert_eq!((d["reward"].as_i64(), d["balance"].as_i64()), (Some(1_000), Some(had + 1_000)));
    let t = recv_until(&mut a, "vazifalar", |m| m["type"] == "tasks").await;
    assert_eq!(t["icon"]["done"], true);

    // Takror: mukofot yo'q, faqat ro'yxat keladi.
    send(&mut a, json!({"type": "icon_added"})).await;
    let next = recv_until(&mut a, "javob", |m| m["type"] == "task_done" || m["type"] == "tasks").await;
    assert_eq!(next["type"], "tasks");
    assert_eq!(wallet_balance(&mut a).await, had + 1_000);
}

#[tokio::test]
async fn waiting_room_frees_seats_of_players_who_left_the_app() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 3, "mode": "public", "stake": 500})).await;
    assert_eq!(balance(&mut ali).await, 4500);
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, json!({"type": "open_tables"})).await;
    let t = recv_until(&mut vali, "ro'yxat", |v| v["type"] == "tables").await;
    assert_eq!(t["tables"].as_array().unwrap().len(), 1);
    drop(ali);
    // Ulanish uzildi: stol darhol ro'yxatdan yo'qoladi (hech kim ulanmagan).
    tokio::time::sleep(Duration::from_millis(100)).await;
    send(&mut vali, json!({"type": "open_tables"})).await;
    let t = recv_until(&mut vali, "ro'yxat", |v| v["type"] == "tables").await;
    assert_eq!(t["tables"], json!([]));
    // Muddat (testda 400 ms) o'tgach tikish qaytadi va stol yopiladi.
    let mut refunded = false;
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if bank.wallet(-1, 0).await.unwrap().balance == 5000 {
            refunded = true;
            break;
        }
    }
    assert!(refunded, "tikish qaytdi");
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    send(&mut ali, json!({"type": "open_tables"})).await;
    let t = recv_until(&mut ali, "ro'yxat", |v| v["type"] == "tables").await;
    assert_eq!(t["tables"], json!([]));
}

/// Ega admin paneldan tanlagan o'yinchisiga tanga beradi; boshqalar bera olmaydi,
/// bitta bosish ikki marta berilmaydi, daftar muvozanati saqlanadi.
#[tokio::test]
async fn owner_gives_coins_to_a_chosen_player() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut owner, _) = login_wallet(addr, 1, "Ega").await;
    let (mut vali, w) = login_wallet(addr, 2, "Vali").await;
    assert_eq!(w["balance"], 5000);
    let err = |v: &Value| v["type"] == "error";

    // Oddiy o'yinchi bera olmaydi.
    send(&mut vali, json!({"type": "admin_gift", "player": -2, "amount": 1000, "nonce": "aaaaaaaa1"})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", err).await["code"], "forbidden");

    // Ega beradi: o'yinchiga yangi balans darhol boradi.
    let gift = json!({"type": "admin_gift", "player": -2, "amount": 250_000, "nonce": "bbbbbbbb1"});
    send(&mut owner, gift.clone()).await;
    let g = recv_until(&mut owner, "berildi", |v| v["type"] == "gifted").await;
    assert_eq!(
        (g["player"].as_i64(), g["amount"].as_i64(), g["balance"].as_i64()),
        (Some(-2), Some(250_000), Some(255_000))
    );
    assert_eq!(balance(&mut vali).await, 255_000);
    // Xuddi shu bosish qayta kelsa ikkinchi marta berilmaydi.
    send(&mut owner, gift).await;
    assert_eq!(recv_until(&mut owner, "takror", err).await["code"], "duplicate");
    assert_eq!(bank.wallet(-2, 0).await.unwrap().balance, 255_000);

    // Noto'g'ri miqdor va botni ochmagan odam.
    for amount in [0, -5, 1_000_000_001] {
        send(&mut owner, json!({"type": "admin_gift", "player": -2, "amount": amount, "nonce": "cccccccc1"})).await;
        assert_eq!(recv_until(&mut owner, "miqdor", err).await["code"], "bad_request");
    }
    send(&mut owner, json!({"type": "admin_gift", "player": -99, "amount": 10, "nonce": "dddddddd1"})).await;
    assert_eq!(recv_until(&mut owner, "yo'q", err).await["code"], "not_found");

    // Tarixda «gift», daftar muvozanatli (berilgan tanga hisobda).
    send(&mut vali, json!({"type": "history"})).await;
    let h = recv_until(&mut vali, "tarix", |v| v["type"] == "history").await;
    assert_eq!(h["entries"][0]["kind"], "gift");
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Bura stolini oxirigacha haqiqiy yurishlar bilan o'ynash (har safar birinchi kartalar).
/// Tugagan o'yinning `game_done` xabari qaytadi.
async fn play_bura(ws: &mut Ws, code: &str) -> Value {
    let start = tokio::time::Instant::now();
    let deadline = start + Duration::from_secs(40);
    let (mut done_rev, mut req) = (0, 0u64);
    loop {
        let msg = tokio::time::timeout_at(deadline, ws.next()).await.expect("o'yin tugamadi").unwrap().unwrap();
        let Message::Text(t) = msg else { continue };
        let v: Value = serde_json::from_str(&t).unwrap();
        if v["type"] == "game_done" {
            return v;
        }
        assert!(v["type"] != "error" || v["code"] == "stale", "{v}");
        if !is_state(&v) || v["table"]["stage"] != "playing" {
            continue;
        }
        let t = &v["table"];
        let rev = t["rev"].as_u64().unwrap();
        if rev <= done_rev || !t["pending"].as_array().unwrap().contains(&t["you"]) {
            continue;
        }
        done_rev = rev;
        // Server soniyasiga 10 ta xabar qabul qiladi (boshida 30 tagacha): test undan tez yurmasin.
        let quota = Duration::from_millis(110 * req.saturating_sub(12));
        tokio::time::sleep_until(start + quota).await;
        let hand = t["play"]["deal"]["hand"].as_array().unwrap();
        let need = t["play"]["deal"]["trick"]["plays"][0]["count"].as_u64().unwrap_or(1) as usize;
        req += 1;
        let mv = json!({"game": "bura", "cards": &hand[..need]});
        let id = t["your_req"].as_u64().unwrap() + 1;
        send(ws, json!({"type": "action", "code": code, "rev": rev, "req": id, "move": mv})).await;
    }
}

/// Do'st havolasi: yangi o'yinchi 3 ta o'yin o'ynaydi va ikkalasi ham tanga oladi.
#[tokio::test]
async fn friend_link_pays_both_after_real_games() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, _) = login_wallet(addr, 61, "Ali").await;
    // Vali do'st havolasi bilan keldi (bot tugmasi: qiymat sahifa manzilidan).
    let mut vali = connect(addr).await;
    let photo = "https://t.me/i/userpic/320/vali.jpg";
    let hello = json!({"type": "hello", "init_data": format!("dev:62:Vali|{photo}"), "start": "ref_-61"});
    send(&mut vali, hello).await;
    let w = recv_until(&mut vali, "welcome", |v| v["type"] == "welcome").await;
    let r = &w["ref"];
    assert_eq!((w["new"].as_bool(), r["games"].as_i64(), r["goal"].as_i64()), (Some(true), Some(0), Some(3)));
    assert_eq!((r["from"]["name"].as_str(), r["reward"].as_i64()), (Some("Ali"), Some(3_000)));
    assert_eq!(r["first"].as_i64(), Some(1_000));
    let j = recv_until(&mut ali, "do'st kirdi", |v| v["type"] == "friend_joined").await;
    assert_eq!((j["who"]["id"].as_i64(), j["who"]["photo"].as_str()), (Some(-62), Some(photo)));

    // Oldin ikki o'yin o'ynagan (testni tezlashtirish uchun to'g'ridan-to'g'ri), uchinchisi haqiqiy.
    for _ in 0..2 {
        bank.ref_game(-62).await.unwrap();
        bank.game_stats(-62, false, false, 0).await.unwrap();
    }
    send(&mut vali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "bot", "penalty_limit": 6}))
        .await;
    let s = recv_until(&mut vali, "boshlandi", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    assert_eq!(s["table"]["seats"][0]["photo"], photo);
    // Birinchi holat o'qib bo'lingan: qayta kirish yangisini beradi.
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    let g = play_bura(&mut vali, &code).await;
    assert_eq!((g["code"].as_str(), g["games"].as_i64()), (Some(code.as_str()), Some(3)));
    assert!(g.get("score").is_none(), "bot bilan o'zaro hisob yo'q");
    let r = recv_until(&mut vali, "taklif yo'li", |v| v["type"] == "ref_progress").await;
    assert_eq!((r["games"].as_i64(), r["balance"].as_i64()), (Some(3), Some(8_000)));
    assert_eq!((r["reward"].as_i64(), r["left"].as_i64()), (Some(2_000), Some(0)));
    let r = recv_until(&mut ali, "mukofot", |v| v["type"] == "friend_reward").await;
    assert_eq!(
        (r["who"]["name"].as_str(), r["count"].as_i64(), r["balance"].as_i64()),
        (Some("Vali"), Some(1), Some(8_000))
    );
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Oltin a'zolik ilova ochiqligida berildi: qayta kirmasdan ham keyingi stolda ramka ko'rinadi.
#[tokio::test]
async fn gold_frame_shows_without_reconnecting() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, _) = login_wallet(addr, 671, "Ali").await;
    let table = json!({"type": "create_table", "game": "bura", "players": 2, "mode": "bot", "penalty_limit": 6});
    send(&mut ali, table.clone()).await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    assert!(s["table"]["seats"].as_array().unwrap().iter().all(|p| p.get("gold").is_none()), "{s}");
    let code = s["table"]["code"].clone();
    send(&mut ali, json!({"type": "leave_table", "code": code})).await;
    for i in 672..677 {
        let _ = login_wallet(addr, i, "Do'st").await;
        assert!(bank.refer(-i64::from(i), -671).await.unwrap());
        for _ in 0..3 {
            bank.ref_game(-i64::from(i)).await.unwrap();
        }
    }
    send(&mut ali, json!({"type": "wallet"})).await;
    let w = recv_until(&mut ali, "hamyon", |v| v["type"] == "wallet" && v["wallet"]["gold_left_s"] != 0).await;
    assert!(w["wallet"]["gold_left_s"].as_u64().unwrap() > 29 * 86_400);
    send(&mut ali, table).await;
    let s = recv_until(&mut ali, "yangi stol", |v| is_state(v) && v["table"]["code"] != code).await;
    let seats = s["table"]["seats"].as_array().unwrap();
    assert_eq!(seats.iter().filter(|p| p["gold"] == true).count(), 1, "faqat Ali: {s}");
}

/// Onlayn odamlar ro'yxati: begonani faqat ochiq stolga, u ilovada va bo'sh bo'lsa chaqirsa bo'ladi.
#[tokio::test]
async fn strangers_are_called_only_to_an_open_table() {
    let addr = start_with(Duration::from_secs(10), Bank::memory()).await;
    let mut ali = login(addr, 81, "Ali").await;
    let mut vali = login(addr, 82, "Vali").await;
    let mut soli = login(addr, 83, "Soli").await;
    let mut jim = login(addr, 84, "Jim").await;
    send(&mut jim, json!({"type": "set_calls", "on": false})).await;
    wallet_balance(&mut jim).await;
    let people = |v: &Value| v["type"] == "people";
    send(&mut ali, json!({"type": "people"})).await;
    let p = recv_until(&mut ali, "odamlar", people).await;
    let names: Vec<_> = p["list"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Soli", "Vali"], "o'zim va chaqiruvni o'chirgan odam yo'q: {p}");
    assert_eq!((p["list"][0]["rating"].as_i64(), p["list"][0]["busy"].as_bool()), (Some(1000), Some(false)));

    let table = |mode: &str| json!({"type": "create_table", "game": "durak", "players": 2, "mode": mode, "stake": 100});
    let is_err = |v: &Value| v["type"] == "error";
    let called = |v: &Value| v["type"] == "called";
    // Yopiq stolga begonani chaqirib bo'lmaydi, ochiqqa bo'ladi.
    send(&mut ali, table("friends")).await;
    let code = recv_until(&mut ali, "stol", is_state).await["table"]["code"].clone();
    send(&mut ali, json!({"type": "call_friend", "player": -82, "code": code})).await;
    assert_eq!(recv_until(&mut ali, "taqiq", is_err).await["code"], "forbidden");
    send(&mut ali, json!({"type": "leave_table", "code": code})).await;
    send(&mut ali, table("public")).await;
    let open = recv_until(&mut ali, "ochiq stol", |v| is_state(v) && v["table"]["code"] != code).await;
    let code = open["table"]["code"].clone();
    let call = |who: i64| json!({"type": "call_friend", "player": who, "code": code});
    send(&mut ali, call(-82)).await;
    assert_eq!(recv_until(&mut ali, "javob", called).await["how"], "online");
    let c = recv_until(&mut vali, "chaqiruv", |v| v["type"] == "friend_call").await;
    assert_eq!((&c["code"], c["from"]["name"].as_str()), (&code, Some("Ali")));
    send(&mut ali, call(-82)).await;
    assert_eq!(recv_until(&mut ali, "tez-tez emas", is_err).await["code"], "limit");
    send(&mut ali, call(-84)).await;
    assert_eq!(recv_until(&mut ali, "o'chirgan", called).await["how"], "no");
    send(&mut ali, call(-81)).await;
    assert_eq!(recv_until(&mut ali, "o'zini", is_err).await["code"], "forbidden");

    // Vali keldi: endi ikkalasi band, Soli esa ularni ro'yxat oxirida ko'radi.
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    recv_until(&mut vali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    send(&mut soli, json!({"type": "people"})).await;
    let p = recv_until(&mut soli, "odamlar", people).await;
    assert!(p["list"].as_array().unwrap().iter().all(|x| x["busy"] == true), "{p}");
    send(&mut soli, table("public")).await;
    let code = recv_until(&mut soli, "stol", is_state).await["table"]["code"].clone();
    send(&mut soli, json!({"type": "call_friend", "player": -82, "code": code})).await;
    assert_eq!(recv_until(&mut soli, "band", called).await["how"], "busy");
    send(&mut soli, json!({"type": "call_friend", "player": -999, "code": code})).await;
    assert_eq!(recv_until(&mut soli, "notanish", called).await["how"], "no");
}

/// Kunlik turnir o'zi ochiladi, bepul va e'lon qilingan vaqtgacha boshlanmaydi.
#[tokio::test]
async fn daily_tournament_opens_itself() {
    let (addr, state) = start_copy(Duration::from_secs(10), Bank::memory()).await;
    let mut ali = login(addr, 91, "Ali").await;
    let tours = |v: &Value| v["type"] == "tours";
    send(&mut ali, json!({"type": "tours"})).await;
    assert_eq!(recv_until(&mut ali, "bo'sh", tours).await["tours"], json!([]));
    state.tours.daily().await;
    state.tours.daily().await;
    send(&mut ali, json!({"type": "tours"})).await;
    let list = recv_until(&mut ali, "kunlik", tours).await["tours"].clone();
    let t = &list[0];
    assert_eq!((list.as_array().unwrap().len(), t["official"].as_bool(), t["fee"].as_i64()), (1, Some(true), Some(0)));
    assert!(t["starts_in_s"].as_i64().unwrap() <= 86_400);
    send(&mut ali, json!({"type": "join_tour", "id": t["id"]})).await;
    let t = recv_until(&mut ali, "yozildim", |v| v["type"] == "tour").await;
    assert_eq!(
        (t["tour"]["status"].as_str(), t["tour"]["players"][0]["name"].as_str()),
        (Some("registering"), Some("Ali"))
    );
    // Oddiy odam uni boshlab ham, bekor qilib ham yubora olmaydi.
    send(&mut ali, json!({"type": "start_tour", "id": t["tour"]["id"]})).await;
    assert_eq!(recv_until(&mut ali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
}

/// Do'stni stolga chaqirish, raqib kartochkasi, o'zaro hisob va do'stlar ro'yxati.
#[tokio::test]
async fn friends_call_each_other_and_keep_score() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, _) = login_wallet(addr, 64, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 65, "Vali").await;
    let (mut soli, _) = login_wallet(addr, 66, "Soli").await;
    assert!(bank.refer(-65, -64).await.unwrap());
    let table = |game: &str| json!({"type": "create_table", "game": game, "players": 2, "mode": "friends", "penalty_limit": 6, "stake": 100});
    send(&mut ali, table("bura")).await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    let call = json!({"type": "call_friend", "player": -65, "code": code});
    send(&mut ali, call.clone()).await;
    assert_eq!(recv_until(&mut ali, "chaqirildi", |v| v["type"] == "called").await["how"], "online");
    let c = recv_until(&mut vali, "chaqiruv", |v| v["type"] == "friend_call").await;
    assert_eq!(
        (c["code"].as_str(), c["from"]["name"].as_str(), c["stake"].as_i64()),
        (Some(code.as_str()), Some("Ali"), Some(100))
    );
    let err = |v: &Value| v["type"] == "error";
    send(&mut ali, call).await;
    assert_eq!(recv_until(&mut ali, "tez-tez chaqirilmaydi", err).await["code"], "limit");
    // Begona odamni chaqirib bo'lmaydi; boshqa birovning stoliga ham.
    send(&mut ali, json!({"type": "call_friend", "player": -66, "code": code})).await;
    assert_eq!(recv_until(&mut ali, "begona", err).await["code"], "forbidden");
    send(&mut soli, json!({"type": "call_friend", "player": -64, "code": code})).await;
    assert_eq!(recv_until(&mut soli, "stolda emas", err).await["code"], "not_seated");

    // Vali keladi, ikkalasi oxirigacha o'ynaydi: o'zaro hisob ikki tomondan.
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    recv_until(&mut vali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    recv_until(&mut ali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    send(&mut ali, json!({"type": "card", "code": code, "seat": 1})).await;
    let c = recv_until(&mut ali, "kartochka", |v| v["type"] == "card").await;
    assert_eq!((c["seat"].as_i64(), c["name"].as_str(), c["games"].as_i64()), (Some(1), Some("Vali"), Some(0)));
    assert_eq!((c["score"].clone(), c["rating"].as_i64()), (json!([0, 0]), Some(1000)));
    send(&mut ali, json!({"type": "join_table", "code": code})).await;
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    let (a, v) = tokio::join!(play_bura(&mut ali, &code), play_bura(&mut vali, &code));
    let (x, y) = (a["score"][0].as_i64().unwrap(), a["score"][1].as_i64().unwrap());
    assert_eq!((x + y, v["score"].clone()), (1, json!([y, x])));
    assert_eq!(a["points"].as_i64().unwrap() + v["points"].as_i64().unwrap(), 4, "g'olibga 3, mag'lubga 1");

    // O'z kartochkam: stol kodi va o'zaro hisob yo'q.
    send(&mut ali, json!({"type": "me", "game": "bura"})).await;
    let c = recv_until(&mut ali, "kartochkam", |v| v["type"] == "card").await;
    assert_eq!((c["code"].as_str(), c["name"].as_str(), c["games"].as_i64()), (Some(""), Some("Ali"), Some(1)));
    assert!(c.get("score").is_none());

    // Do'stlar ro'yxati va «chaqirmang» sozlamasi.
    send(&mut ali, json!({"type": "friends"})).await;
    let f = recv_until(&mut ali, "do'stlar", |v| v["type"] == "friends").await;
    assert_eq!((f["invited"].as_i64(), f["list"].as_array().unwrap().len()), (Some(0), 2));
    assert_eq!((f["pending"][0]["name"].as_str(), f["pending"][0]["games"].as_i64()), (Some("Vali"), Some(1)));
    assert!(f["list"].as_array().unwrap().iter().all(|p| p["online"] == true));
    assert_eq!(f["steps"][0]["n"], 3);
    send(&mut vali, json!({"type": "set_calls", "on": false})).await;
    for ws in [&mut vali, &mut ali] {
        send(ws, json!({"type": "leave", "code": code})).await;
        recv_until(ws, "chiqdi", |v| v["type"] == "left").await;
    }
    send(&mut ali, table("durak")).await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    send(&mut ali, json!({"type": "call_friend", "player": -65, "code": s["table"]["code"]})).await;
    let r = recv_until(&mut ali, "chaqirilmaydi", |v| v["type"] == "called" || v["type"] == "error").await;
    assert_eq!(r["how"], "no", "{r}");

    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Havoladagi stol kodi va taklif qilgan birga keladi; o'ynab bo'lgan odam yangi hisoblanmaydi.
#[tokio::test]
async fn table_link_also_names_the_inviter() {
    let addr = start().await;
    let (_ali, _) = login_wallet(addr, 71, "Ali").await;
    let hello = |id: u32, start: &str| json!({"type": "hello", "init_data": format!("dev:{id}:P{id}"), "start": start});
    let mut ws = connect(addr).await;
    send(&mut ws, hello(72, "join_AB23CD_-71")).await;
    let w = recv_until(&mut ws, "welcome", |v| v["type"] == "welcome").await;
    assert_eq!(w["ref"]["from"]["id"], -71);
    // Qayta kirish: taklif holati saqlanadi, endi «yangi» emas.
    let mut ws = connect(addr).await;
    send(&mut ws, hello(72, "")).await;
    let w = recv_until(&mut ws, "welcome", |v| v["type"] == "welcome").await;
    assert_eq!((w["ref"]["from"]["id"].as_i64(), w.get("new")), (Some(-71), None));
    // Noma'lum taklif qilgan yoki buzuq havola: oddiy kirish.
    for start in ["ref_999", "ref_-73", "ref_x", "😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀"]
    {
        let mut ws = connect(addr).await;
        send(&mut ws, hello(73, start)).await;
        let w = recv_until(&mut ws, "welcome", |v| v["type"] == "welcome").await;
        assert!(w.get("ref").is_none(), "{start}");
    }
}

// ---------- server yangilanishi ----------

/// Navbati kelganda birinchi kartalarini yuradi; holat raqami `until` ga yetguncha. Qaytadi: oxirgi stol.
async fn play_until(ws: &mut Ws, code: &str, until: u64) -> Value {
    let mut done = 0;
    loop {
        let v = recv_until(ws, "stol", |v| is_state(v) && v["table"]["stage"] == "playing").await;
        let t = v["table"].clone();
        let rev = t["rev"].as_u64().unwrap();
        if rev >= until {
            return t;
        }
        if rev > done && t["pending"].as_array().unwrap().contains(&t["you"]) {
            done = rev;
            send(ws, first_cards(&t, code)).await;
        }
    }
}

/// Bura: qo'ldagi birinchi kartalar bilan yurish xabari.
fn first_cards(t: &Value, code: &str) -> Value {
    let hand = t["play"]["deal"]["hand"].as_array().unwrap();
    let need = t["play"]["deal"]["trick"]["plays"][0]["count"].as_u64().unwrap_or(1) as usize;
    let mv = json!({"game": "bura", "cards": &hand[..need]});
    let req = t["your_req"].as_u64().unwrap() + 1;
    json!({"type": "action", "code": code, "rev": t["rev"], "req": req, "move": mv})
}

/// Qisqa sukutgacha kelgan hamma xabarlar.
async fn texts(ws: &mut Ws) -> Vec<Value> {
    let mut out = Vec::new();
    while let Ok(Some(Ok(m))) = tokio::time::timeout(Duration::from_millis(120), ws.next()).await {
        if let Message::Text(t) = m {
            out.push(serde_json::from_str(&t).unwrap());
        }
    }
    out
}

async fn rejoin(addr: SocketAddr, id: u32, name: &str, code: &str) -> (Ws, i64, Value) {
    let (mut ws, wallet) = login_wallet(addr, id, name).await;
    send(&mut ws, json!({"type": "join_table", "code": code})).await;
    let v = recv_until(&mut ws, "stol yoki xato", |v| is_state(v) || v["type"] == "error").await;
    assert!(is_state(&v), "{name}: {v}");
    (ws, wallet["balance"].as_i64().unwrap(), v["table"].clone())
}

/// Eski nusxa o'chadi, hamma stol yangisida o'sha joyidan davom etadi, tangalar yo'qolmaydi.
async fn server_update(old: Bank, base: u32) {
    let new = old.peer();
    let slow = Duration::from_secs(20);
    let (a, app_a) = start_copy(slow, old.clone()).await;
    let (b, app_b) = start_copy(slow, new.clone()).await;
    let [ali_id, vali_id, gani_id, hasan_id, soli_id, olim_id] = [1, 2, 3, 4, 5, 6].map(|i| base + i);

    // Tikishli Bura: bir necha yurish o'ynalgan.
    let (mut ali, w) = login_wallet(a, ali_id, "Ali").await;
    let ali0 = w["balance"].as_i64().unwrap();
    let (mut vali, w) = login_wallet(a, vali_id, "Vali").await;
    let vali0 = w["balance"].as_i64().unwrap();
    let bura = json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "penalty_limit": 6, "stake": 1000});
    send(&mut ali, bura).await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    let (ta, tv) = tokio::join!(play_until(&mut ali, &code, 7), play_until(&mut vali, &code, 7));
    assert_eq!(ta["rev"], tv["rev"]);

    // Ochiq stolda raqib kutayotganlar: Gani qaytadi, Hasan qaytmaydi. Olim bot bilan o'ynayapti.
    let mut waiting = Vec::new();
    for (id, name) in [(gani_id, "Gani"), (hasan_id, "Hasan")] {
        let (mut ws, w) = login_wallet(a, id, name).await;
        send(&mut ws, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 500}))
            .await;
        let s = recv_until(&mut ws, "stol", is_state).await;
        waiting.push((s["table"]["code"].as_str().unwrap().to_string(), w["balance"].as_i64().unwrap(), ws));
    }
    let (mut olim, _) = login_wallet(a, olim_id, "Olim").await;
    send(&mut olim, json!({"type": "create_table", "game": "bura", "players": 3, "mode": "bot"})).await;
    let s = recv_until(&mut olim, "bot stoli", |v| {
        // Kombinatsiya bo'lsa server uni o'zi yuradi: qo'l o'zgarib ketmaydigan oddiy navbat kutiladi.
        is_state(v)
            && v["table"]["pending"].as_array().is_some_and(|p| p.contains(&json!(0)))
            && v["table"]["play"]["deal"]["combination_lead"].is_null()
    })
    .await;
    let bot_table = s["table"].clone();

    // Shu paytgacha yuborilgan xabarlar o'qib olinadi, keyin SIGTERM. Xuddi shu paytda yo'lga chiqqan yurish
    // bajarilmaydi, xato ham qaytmaydi.
    new.announce().await.unwrap();
    let early = [texts(&mut ali).await, texts(&mut vali).await].concat();
    assert!(early.iter().all(|v| !is_state(v) || v["table"]["rev"] == ta["rev"]), "stol tinch turibdi");
    hand_over(&app_a.registry, &old).await;
    let turn = if ta["pending"][0] == 0 { &ta } else { &tv };
    let lost = first_cards(turn, &code);
    send(if turn["you"] == 0 { &mut ali } else { &mut vali }, lost.clone()).await;
    for ws in [&mut ali, &mut vali] {
        assert_eq!(texts(ws).await, Vec::<Value>::new(), "o'chayotgan server javob bermaydi");
    }
    let refused = connect_async(format!("ws://{a}/ws")).await.unwrap_err().to_string();
    assert!(refused.contains("503"), "{refused}");
    // Qoldirilgan stollarning tikishi hech qaysi yo'l bilan qaytarib yuborilmaydi.
    let mine = |l: Vec<(i64, i64)>| l.into_iter().filter(|x| (1..=6).any(|i| x.0 == -i64::from(base + i))).count();
    assert_eq!(mine(old.refund_own().await.unwrap()), 0);
    assert_eq!(mine(new.refund_others().await.unwrap()), 0);

    // Ali va Vali yangi nusxada: o'sha kartalar, o'sha navbat, tikish yechilganicha turibdi.
    let (mut ali, bal, na) = rejoin(b, ali_id, "Ali", &code).await;
    assert_eq!(bal, ali0 - 1000);
    let (mut vali, _, nv) = rejoin(b, vali_id, "Vali", &code).await;
    for (before, after) in [(&ta, &na), (&tv, &nv)] {
        for key in ["play", "seats", "pending", "you", "your_req", "stake", "stage"] {
            assert_eq!(before[key], after[key], "{key}");
        }
        assert!(after["rev"].as_u64() > before["rev"].as_u64());
    }
    assert_eq!(mine(new.refund_others().await.unwrap()), 0, "tikishlar endi yangi nusxaniki");
    // Yo'lda qolgan yurish yangi holat raqami bilan qayta yuboriladi va o'tadi.
    let (ws, now) = if turn["you"] == 0 { (&mut ali, &na) } else { (&mut vali, &nv) };
    let mut again = lost;
    again["rev"] = now["rev"].clone();
    send(ws, again).await;
    let next = now["rev"].as_u64().unwrap() + 1;
    recv_until(ws, "yurish o'tdi", |v| is_state(v) && v["table"]["rev"].as_u64() == Some(next)).await;

    // Kutish xonalari: Gani qaytdi, unga Soli qo'shildi. Hasan qaytmadi: stoli yopildi, tikishi qaytdi.
    app_a.registry.revive(None).await;
    app_b.registry.revive(None).await;
    let (gani_code, _, _) = &waiting[0];
    let (mut soli, _) = login_wallet(b, soli_id, "Soli").await;
    send(&mut soli, json!({"type": "open_tables"})).await;
    let t = recv_until(&mut soli, "ochiq stollar", |v| v["type"] == "tables").await;
    assert!(t["tables"].as_array().unwrap().iter().any(|x| x["code"] == gani_code.as_str()), "{t}");
    let (_gani, _, t) = rejoin(b, gani_id, "Gani", gani_code).await;
    assert_eq!((t["stage"].as_str(), t["seats"][1].is_null()), (Some("waiting"), true));
    send(&mut soli, json!({"type": "join_table", "code": gani_code})).await;
    recv_until(&mut soli, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    let (_, hasan0, _) = &waiting[1];
    let until = tokio::time::Instant::now() + Duration::from_secs(4);
    while new.wallet(-i64::from(hasan_id), 0).await.unwrap().balance != *hasan0 {
        assert!(tokio::time::Instant::now() < until, "Hasanning tikishi qaytmadi");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // Bot bilan mashq ham o'sha joyida.
    let (_olim, _, t) = rejoin(b, olim_id, "Olim", bot_table["code"].as_str().unwrap()).await;
    assert_eq!(t["play"]["deal"]["hand"], bot_table["play"]["deal"]["hand"]);

    // O'yin yangi nusxada tugaydi va bank taqsimlanadi. Ikkinchi yangilanish: natija va revansh ham joyida.
    for ws in [&mut ali, &mut vali] {
        send(ws, json!({"type": "join_table", "code": code})).await;
    }
    tokio::join!(play_bura(&mut ali, &code), play_bura(&mut vali, &code));
    let coins = |b: Bank| async move {
        let of = |id: u32| b.wallet(-i64::from(id), 0);
        (of(ali_id).await.unwrap().balance - ali0, of(vali_id).await.unwrap().balance - vali0)
    };
    let won = coins(new.clone()).await;
    assert!(won == (900, -1000) || won == (-1000, 900), "{won:?}");
    send(&mut ali, json!({"type": "ready", "code": code})).await;
    recv_until(&mut ali, "tayyor", |v| is_state(v) && v["table"]["seats"][0]["ready"] == true).await;

    let last = new.peer();
    last.announce().await.unwrap();
    let (c, _app_c) = start_copy(slow, last.clone()).await;
    hand_over(&app_b.registry, &new).await;
    let (mut ali, _, t) = rejoin(c, ali_id, "Ali", &code).await;
    assert_eq!((t["stage"].as_str(), t["seats"][0]["ready"].as_bool()), (Some("finished"), Some(true)));
    assert_eq!(t["result"], json!([won.0, won.1]));
    assert_eq!(coins(last.clone()).await, (won.0 - 1000, won.1), "revansh tikishi muzlagan");
    let (mut vali, _, _) = rejoin(c, vali_id, "Vali", &code).await;
    send(&mut vali, json!({"type": "ready", "code": code})).await;
    recv_until(&mut vali, "revansh", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    for ws in [&mut ali, &mut vali] {
        send(ws, json!({"type": "join_table", "code": code})).await;
    }
    tokio::join!(play_bura(&mut ali, &code), play_bura(&mut vali, &code));
    let end = coins(last.clone()).await;
    assert_eq!(end.0 + end.1, -200, "ikki o'yin komissiyasidan boshqa tanga yo'qolmadi: {end:?}");
}

#[tokio::test]
async fn games_continue_on_the_new_server() {
    let bank = Bank::memory();
    server_update(bank.clone(), 700).await;
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Kutib turgan yangi nusxa yo'q (server shunchaki to'xtadi yoki eski versiyaga qaytarildi): tikishlar darhol
/// egalariga qaytadi, tikishsiz bot o'yini esa server qaytgach davom etadi.
async fn stop_without_an_heir(bank: Bank) {
    let (a, app_a) = start_copy(Duration::from_secs(20), bank.clone()).await;
    // O'zi ham, undan oldin ishga tushgan nusxa ham, ishga tushib o'chib ketgani ham merosxo'r emas.
    bank.peer().announce().await.unwrap();
    bank.announce().await.unwrap();
    let failed = bank.peer();
    failed.announce().await.unwrap();
    assert!(!failed.retire().await.unwrap());
    let (mut ali, w) = login_wallet(a, 1, "Ali").await;
    let before = w["balance"].as_i64().unwrap();
    let (mut vali, _) = login_wallet(a, 2, "Vali").await;
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "stake": 1000}))
        .await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].as_str().unwrap().to_string();
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    recv_until(&mut ali, "o'yin", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    let (mut gani, _) = login_wallet(a, 3, "Gani").await;
    send(&mut gani, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "bot"})).await;
    let bot = recv_until(&mut gani, "bot stoli", |v| is_state(v) && v["table"]["stage"] == "playing").await;

    hand_over(&app_a.registry, &bank).await;
    for id in [-1, -2] {
        assert_eq!(bank.wallet(id, 0).await.unwrap().balance, before, "tikish darhol qaytdi");
    }
    let new = bank.peer();
    let (b, _app_b) = start_copy(Duration::from_secs(20), new.clone()).await;
    let (_gani, _, t) = rejoin(b, 3, "Gani", bot["table"]["code"].as_str().unwrap()).await;
    assert_eq!(t["play"]["view"]["hand"], bot["table"]["play"]["view"]["hand"]);
    let (mut ali, _) = login_wallet(b, 1, "Ali").await;
    send(&mut ali, json!({"type": "join_table", "code": code})).await;
    let e = recv_until(&mut ali, "topilmadi", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "not_found");
    assert_eq!(new.refund_others().await.unwrap(), [], "pul ikki marta qaytmaydi");
    let (inside, minted) = new.audit().await.unwrap();
    assert_eq!(inside, minted);
}

#[tokio::test]
async fn stakes_return_when_nobody_takes_over() {
    stop_without_an_heir(Bank::memory()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stakes_return_when_nobody_takes_over_postgres() {
    let Some((url, schema)) = pg_schema().await else {
        return;
    };
    Bank::migrate(&url).await.unwrap();
    stop_without_an_heir(Bank::postgres(&url).unwrap()).await;
    drop_schema(&url, &schema).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn games_continue_on_the_new_server_postgres() {
    let Some((url, schema)) = pg_schema().await else {
        return;
    };
    Bank::migrate(&url).await.unwrap();
    let bank = Bank::postgres(&url).unwrap();
    server_update(bank.clone(), 800).await;
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
    drop_schema(&url, &schema).await;
}

/// O'yinchi yangi nusxaga eski nusxa stolini topshirishidan oldinroq yetib keldi; tanish bo'lmagan va
/// eskirgan stollarning tikishi qaytadi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn early_return_and_unusable_tables_postgres() {
    let Some((url, schema)) = pg_schema().await else {
        return;
    };
    Bank::migrate(&url).await.unwrap();
    let old = Bank::postgres(&url).unwrap();
    let new = old.peer();
    let (a, app_a) = start_copy(Duration::from_secs(20), old.clone()).await;
    let (b, app_b) = start_copy(Duration::from_secs(20), new.clone()).await;
    new.announce().await.unwrap();
    let base = 900;
    let mut tables = Vec::new();
    for i in 1..=4 {
        let (mut ws, w) = login_wallet(a, base + i, "Kutgan").await;
        send(&mut ws, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "public", "stake": 500}))
            .await;
        let s = recv_until(&mut ws, "stol", is_state).await;
        tables.push((s["table"]["code"].as_str().unwrap().to_string(), w["balance"].as_i64().unwrap(), ws));
    }
    let early = tokio::spawn({
        let code = tables[0].0.clone();
        async move { rejoin(b, base + 1, "Kutgan", &code).await }
    });
    tokio::time::sleep(Duration::from_millis(700)).await;
    hand_over(&app_a.registry, &old).await;
    let (_ws, _, t) = early.await.unwrap();
    assert_eq!(t["code"], tables[0].0.as_str());

    // Ikkinchi stol yangi server tushunmaydigan ko'rinishda, uchinchisi yarim soat oldingi, to'rtinchisining
    // tikishini oldingi versiyadagi server allaqachon qaytarib yuborgan.
    let db = sqlx::PgPool::connect(&url).await.unwrap();
    let run = |sql: &'static str, code: &str| sqlx::query(sql).bind(code.to_string()).execute(&db);
    run("update saved_tables set state = jsonb_set(state, '{format}', '99') where code = $1", &tables[1].0)
        .await
        .unwrap();
    run("update saved_tables set saved_at = now() - interval '30 minutes' where code = $1", &tables[2].0)
        .await
        .unwrap();
    let uid: String = sqlx::query_scalar("select uid from saved_tables where code = $1")
        .bind(&tables[3].0)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(new.refund_table(&uid).await.unwrap().len(), 1);
    for (i, (code, before, _)) in tables.iter().enumerate().skip(1) {
        app_b.registry.revive(Some(code)).await;
        assert!(app_b.registry.get(code).is_none(), "{i}: stol davom ettirilmaydi");
        let now = new.wallet(-i64::from(base + i as u32 + 1), 0).await.unwrap().balance;
        assert_eq!(now, *before, "{i}: tikish qaytdi");
    }
    // Yo'q stol: kutib turadi, keyin oddiy javob.
    let (mut ws, _) = login_wallet(b, base + 5, "Adashgan").await;
    send(&mut ws, json!({"type": "join_table", "code": "ZZZZZZ"})).await;
    let e = recv_until(&mut ws, "topilmadi", |v| v["type"] == "error").await;
    assert_eq!(e["code"], "not_found");
    drop_schema(&url, &schema).await;
}

/// Kirish paytida daftar ishlamay turibdi: o'yinchi baribir kiradi, balansi tayyor bo'lishi bilan o'zi keladi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn balance_arrives_when_the_ledger_wakes_up_postgres() {
    let Some((url, schema)) = pg_schema().await else {
        return;
    };
    let addr = start_with(Duration::from_secs(10), Bank::postgres(&url).unwrap()).await;
    let (mut ali, wallet) = login_wallet(addr, 1, "Ali").await;
    assert!(wallet.is_null(), "{wallet}");
    // Bot bilan mashq daftarsiz ham ishlaydi.
    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "bot"})).await;
    recv_until(&mut ali, "bot stoli", |v| is_state(v) && v["table"]["stage"] == "playing").await;
    Bank::migrate(&url).await.unwrap();
    let w = recv_until(&mut ali, "balans", |v| v["type"] == "wallet").await;
    assert_eq!(w["wallet"]["balance"], 5000);
    drop_schema(&url, &schema).await;
}

/// Aloqasi uzilib qayta ulangan odam stolga qaytmasdan ham undan chiqa oladi; yo'q stoldan «chiqish» xato emas.
#[tokio::test]
async fn leave_works_after_a_reconnect() {
    let bank = Bank::memory();
    let addr = start_with(Duration::from_secs(10), bank.clone()).await;
    let (mut ali, w) = login_wallet(addr, 1, "Ali").await;
    let before = w["balance"].as_i64().unwrap();
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "public", "stake": 1000}))
        .await;
    let s = recv_until(&mut ali, "stol", is_state).await;
    let code = s["table"]["code"].clone();
    drop(ali);

    let (mut ali, w) = login_wallet(addr, 1, "Ali").await;
    assert_eq!(w["balance"], before - 1000);
    send(&mut ali, json!({"type": "leave", "code": code})).await;
    let until = tokio::time::Instant::now() + Duration::from_millis(250);
    while bank.wallet(-1, 0).await.unwrap().balance != before {
        assert!(tokio::time::Instant::now() < until, "tikish darhol qaytishi kerak");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    send(&mut ali, json!({"type": "leave", "code": "ZZZZZZ"})).await;
    let v = recv_until(&mut ali, "javob", |v| v["type"] == "left" || v["type"] == "error").await;
    assert_eq!((v["type"].as_str(), v["code"].as_str()), (Some("left"), Some("ZZZZZZ")), "{v}");
}

/// Bo'sh stolga AI rozi bo'lgan admin nomidan kiradi: istalgancha stolda bir vaqtda, tikish esa halol hisoblanadi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_fills_every_empty_table() {
    let bank = Bank::memory();
    let (addr, _) = start_ai(Duration::from_secs(10), bank.clone(), Duration::from_millis(200)).await;
    let (mut owner, _) = login_wallet(addr, 1, "Sardor").await;
    // Oddiy o'yinchi buni yoqa olmaydi.
    let (mut vali, before) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, json!({"type": "admin_ai_face", "on": true})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut owner, json!({"type": "admin_ai_face", "on": true})).await;
    let panel = recv_until(&mut owner, "panel", |v| v["type"] == "admin").await;
    assert_eq!(panel["admins"][0]["ai"], true);

    send(&mut owner, json!({"type": "admin_gift", "player": -1, "amount": 10_000, "nonce": "ddddddddd1"})).await;
    recv_until(&mut owner, "tanga", |v| v["type"] == "balance").await;

    // Uchta stolda bir vaqtda o'sha bitta admin nomidan.
    let (mut soli, _) = login_wallet(addr, 3, "Soli").await;
    let (mut guli, _) = login_wallet(addr, 4, "Guli").await;
    for (ws, stake) in [(&mut vali, 100), (&mut soli, 100), (&mut guli, 5_000)] {
        send(ws, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "public", "stake": stake})).await;
    }
    let playing = |v: &Value| is_state(v) && v["table"]["stage"] == "playing";
    for ws in [&mut soli, &mut guli] {
        let t = recv_until(ws, "AI bilan o'yin", playing).await["table"].clone();
        assert_eq!((t["seats"][1]["name"].as_str(), t["seats"][1]["ai"].as_bool()), (Some("Sardor AI"), Some(true)));
    }
    // Katta tikish ham haqiqiy: odamniki o'zidan, AI'niki admin hisobidan muzlaydi.
    assert_eq!(bank.wallet(-4, 0).await.unwrap().balance, 0);
    assert!(bank.wallet(-1, 0).await.unwrap().balance <= 10_100);
    // Adminga hamma ochiq stollar ko'rinadi, boshqalarga yo'q.
    send(&mut guli, json!({"type": "admin_live"})).await;
    assert_eq!(recv_until(&mut guli, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut guli, json!({"type": "admin_insight"})).await;
    assert_eq!(recv_until(&mut guli, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut owner, json!({"type": "admin_live"})).await;
    let live = recv_until(&mut owner, "jonli", |v| v["type"] == "live").await;
    let tables = live["tables"].as_array().unwrap();
    let big = tables.iter().find(|t| t["stake"] == 5_000).unwrap_or_else(|| panic!("{live}"));
    assert_eq!((big["seats"][0]["name"].as_str(), big["seats"][0]["id"].as_i64()), (Some("Guli"), Some(-4)));
    assert_eq!((big["seats"][1]["ai"].as_bool(), big["seats"][1]["id"].is_null()), (Some(true), true));
    assert_eq!(big["stage"], "playing");
    assert!(live["free"].as_array().unwrap().iter().any(|p| p["id"] == -1), "{live}");
    assert!(!live.to_string().contains("hand"), "kartalar ko'rinmaydi");
    send(&mut owner, json!({"type": "admin_insight"})).await;
    let i = recv_until(&mut owner, "hisob", |v| v["type"] == "insight").await;
    assert_eq!((i["days"].as_array().unwrap().len(), i["days"][0]["fresh"].as_i64()), (7, Some(4)), "{i}");

    let t = recv_until(&mut vali, "stol", is_state).await["table"].clone();
    let code = t["code"].as_str().unwrap().to_string();
    let done = play_bura(&mut vali, &code).await;
    assert!(done["score"].is_null(), "{done}");
    let start = before["balance"].as_i64().unwrap();
    let now = bank.wallet(-2, 0).await.unwrap().balance;
    assert!([start - 100, start + 90, start].contains(&now), "{start} -> {now}");
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Adminni o'yinga chaqirishsa, o'zi kelmasa o'rniga AI o'ynaydi, tikish uning hisobidan.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_invited_admin_is_played_by_the_ai() {
    let bank = Bank::memory();
    let (addr, _) = start_ai(Duration::from_secs(10), bank.clone(), Duration::from_secs(60)).await;
    let (mut owner, before) = login_wallet(addr, 1, "Sardor").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    let new = json!({"type": "create_table", "game": "bura", "players": 2, "mode": "public", "stake": 100});
    send(&mut vali, new).await;
    let code = recv_until(&mut vali, "stol", is_state).await["table"]["code"].clone();
    let call = json!({"type": "call_friend", "player": -1, "code": code});
    let called = |v: &Value| v["type"] == "called";
    // Ilovadagi admin chaqiruvni oddiy odamdek ko'radi.
    send(&mut vali, call.clone()).await;
    assert_eq!(recv_until(&mut vali, "javob", called).await["how"], "online");
    recv_until(&mut owner, "chaqiruv", |v| v["type"] == "friend_call").await;
    send(&mut owner, json!({"type": "admin_ai_face", "on": true})).await;
    recv_until(&mut owner, "panel", |v| v["type"] == "admin").await;
    drop(owner);
    tokio::time::sleep(Duration::from_millis(300)).await;
    // Ilovada yo'q: AI bir daqiqalik kutishsiz, uning nomidan va hisobidan o'ynaydi.
    send(&mut vali, call).await;
    assert_eq!(recv_until(&mut vali, "javob", called).await["how"], "ai");
    let playing = |v: &Value| is_state(v) && v["table"]["stage"] == "playing";
    let t = recv_until(&mut vali, "AI bilan o'yin", playing).await["table"].clone();
    assert_eq!((t["seats"][1]["name"].as_str(), t["seats"][1]["ai"].as_bool()), (Some("Sardor AI"), Some(true)));
    assert_eq!((t["friendly"].is_null(), t["stake"].as_i64()), (true, Some(100)), "tikishli o'yin");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(Some(bank.wallet(-1, 0).await.unwrap().balance), before["balance"].as_i64().map(|b| b - 100));
}

/// Ega AI kirish vaqtini admin paneldan o'zgartiradi: yangi stollarga darhol ta'sir qiladi va saqlanadi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn owner_sets_when_the_ai_comes() {
    let bank = Bank::memory();
    let (addr, app) = start_ai(Duration::from_secs(10), bank.clone(), Duration::from_secs(30)).await;
    let (mut owner, _) = login_wallet(addr, 1, "Ega").await;
    send(&mut owner, json!({"type": "admin_ai_face", "on": true})).await;
    recv_until(&mut owner, "panel", |v| v["type"] == "admin").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, json!({"type": "admin_ai_wait", "seconds": 5})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut owner, json!({"type": "admin_ai_wait", "seconds": 3})).await;
    assert_eq!(recv_until(&mut owner, "chegara", |v| v["type"] == "error").await["code"], "bad_request");
    for (seconds, shown) in [(90, json!(true)), (0, json!(false))] {
        send(&mut owner, json!({"type": "admin_ai_wait", "seconds": seconds})).await;
        let p = recv_until(&mut owner, "panel", |v| v["type"] == "admin").await;
        assert_eq!(p["ai_wait_s"], seconds);
        assert_eq!(bank.ai_settings().await.unwrap().wait, Some(seconds));
        let new = json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 100});
        send(&mut vali, new).await;
        let t = recv_until(&mut vali, "stol", is_state).await["table"].clone();
        let ms = t["ai_in_ms"].as_u64();
        assert_eq!(json!(ms.is_some_and(|ms| (85_000..=90_000).contains(&ms))), shown, "{t}");
        send(&mut vali, json!({"type": "leave", "code": t["code"]})).await;
        recv_until(&mut vali, "chiqdi", |v| v["type"] == "left").await;
    }
    // Bo'sh turgan odamni chaqirish vaqti ham shunday.
    let inviter = &app.social.inviter;
    assert_eq!(inviter.idle(), Duration::from_secs(15));
    send(&mut vali, json!({"type": "admin_ai_idle", "seconds": 20})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    for bad in [0, 4, 601] {
        send(&mut owner, json!({"type": "admin_ai_idle", "seconds": bad})).await;
        assert_eq!(recv_until(&mut owner, "chegara", |v| v["type"] == "error").await["code"], "bad_request");
    }
    send(&mut owner, json!({"type": "admin_ai_idle", "seconds": 20})).await;
    assert_eq!(recv_until(&mut owner, "panel", |v| v["type"] == "admin").await["ai_idle_s"], 20);
    // AI kuchi ham.
    send(&mut vali, json!({"type": "admin_ai_power", "power": "max"})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    // Egasining AI'si tanlanmasa ham bor kuchi bilan; boshqa admin o'zinikini o'zi tanlaydi, bir-biriga tegmaydi.
    let panel = async |ws: &mut Ws, ask: Value| {
        send(ws, ask).await;
        recv_until(ws, "panel", |v| v["type"] == "admin").await["ai_power"].clone()
    };
    assert_eq!(panel(&mut owner, json!({"type": "admin"})).await, "max");
    bank.add_admin(-2, -1).await.unwrap();
    assert_eq!(panel(&mut vali, json!({"type": "admin"})).await, "normal");
    assert_eq!(panel(&mut vali, json!({"type": "admin_ai_power", "power": "strong"})).await, "strong");
    assert_eq!(panel(&mut owner, json!({"type": "admin"})).await, "max");
    assert_eq!(panel(&mut owner, json!({"type": "admin_ai_power", "power": "easy"})).await, "easy");
    assert_eq!(app.registry.power_of(-1, bank.ai_powers().await.unwrap().get(&-1).copied()), Power::Easy);
    bank.remove_admin(-2).await.unwrap();
    // AI kaliti: faqat ega qo'sha oladi, noto'g'risi saqlanmaydi, qolgan adminlar ro'yxatni ko'rmaydi.
    for (ws, code) in [(&mut vali, "forbidden"), (&mut owner, "bad_request")] {
        send(ws, json!({"type": "admin_ai_key_add", "key": "qisqa"})).await;
        assert_eq!(recv_until(ws, "xato", |v| v["type"] == "error").await["code"], code);
    }
    send(&mut vali, json!({"type": "admin_ai_key_remove", "id": 1})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    // Yangi server nusxasi saqlangan vaqtlarni o'qiydi.
    app.registry.set_ai_wait(Duration::from_secs(30));
    inviter.set_idle(Duration::from_secs(99));
    Arc::clone(&app.registry).load_settings().await;
    assert_eq!((app.registry.ai_wait(), inviter.idle()), (Duration::ZERO, Duration::from_secs(20)));
}

/// Onlayn zal bo'sh turmaydi: AI o'zi stol ochadi, odam stol ochsa joy beradi, odam kirsa o'ynaydi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_opens_a_table_when_nobody_does() {
    let bank = Bank::memory();
    let (addr, app) = start_ai(Duration::from_secs(10), bank.clone(), Duration::from_secs(30)).await;
    let (mut owner, _) = login_wallet(addr, 1, "Sardor").await;
    // Nom bergan admin yo'q: AI to'qima nom olmaydi, stol ham ochmaydi, bo'sh stolga ham kelmaydi.
    app.registry.tend_rooms().await;
    assert!(app.registry.open_tables(50).is_empty() && app.registry.ai_comes().is_zero());
    send(&mut owner, json!({"type": "admin_ai_face", "on": true})).await;
    recv_until(&mut owner, "panel", |v| v["type"] == "admin").await;
    assert_eq!(app.registry.ai_comes(), Duration::from_secs(30));
    app.registry.tend_rooms().await;
    app.registry.tend_rooms().await;
    let list = app.registry.open_tables(50);
    assert_eq!(list.len(), 2, "Bura va Durak uchun bittadan: {list:?}");
    assert!(list
        .iter()
        .all(|s| s.ai && s.host == "Sardor AI" && s.seated == 1 && (100..=1_000).contains(&s.settings.stake)));

    // Vali Bura stolini ochdi: AI'ning Bura stoli yopiladi, Durakniki qoladi.
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    let new = json!({"type": "create_table", "game": "bura", "players": 2, "mode": "public", "stake": 100});
    send(&mut vali, new).await;
    let mine = recv_until(&mut vali, "stol", is_state).await["table"]["code"].clone();
    app.registry.tend_rooms().await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let list = app.registry.open_tables(50);
    assert_eq!(
        list.iter().map(|s| (s.host.as_str(), s.ai)).collect::<Vec<_>>(),
        [("Vali", false), ("Sardor AI", true)]
    );
    send(&mut vali, json!({"type": "leave", "code": mine})).await;
    recv_until(&mut vali, "chiqdi", |v| v["type"] == "left").await;

    // Vali AI'ning stoliga kirdi: o'yin boshlanadi, tikishi muzlaydi, AI o'rniga yangi stol ochiladi.
    let before = bank.wallet(-2, 0).await.unwrap().balance;
    let room = list[1].clone();
    send(&mut vali, json!({"type": "join_table", "code": room.code})).await;
    let on = |v: &Value| is_state(v) && v["table"]["stage"] == "playing";
    let t = recv_until(&mut vali, "o'yin", on).await["table"].clone();
    assert_eq!((t["seats"][0]["ai"].as_bool(), t["you"].as_u64()), (Some(true), Some(1)), "{t}");
    assert_eq!(bank.wallet(-2, 0).await.unwrap().balance, before - i64::from(room.settings.stake));
    app.registry.tend_rooms().await;
    assert!(app.registry.open_tables(50).iter().any(|s| s.settings.game == room.settings.game && s.hosted));
    // Chiqib ketsa yutqazadi va stol yopiladi.
    send(&mut vali, json!({"type": "leave", "code": room.code})).await;
    recv_until(&mut vali, "chiqdi", |v| v["type"] == "left").await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(app.registry.get(&room.code).is_none());
    assert_eq!(bank.wallet(-2, 0).await.unwrap().balance, before - i64::from(room.settings.stake));
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);

    // Admin nomini qaytarib oldi: uning nomidagi bo'sh stollar yopiladi, qayta bersa ochiladi.
    for (on, count) in [(false, 0), (true, 2)] {
        send(&mut owner, json!({"type": "admin_ai_face", "on": on})).await;
        recv_until(&mut owner, "panel", |v| v["type"] == "admin" && v["admins"][0]["ai"] == on).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        app.registry.tend_rooms().await;
        assert_eq!(app.registry.open_tables(50).len(), count);
    }

    // Oddiy o'yinchi o'chira olmaydi, ega o'chirsa bo'sh stollar darhol yopiladi.
    send(&mut vali, json!({"type": "admin_ai_rooms", "on": false})).await;
    assert_eq!(recv_until(&mut vali, "taqiq", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut owner, json!({"type": "admin_ai_rooms", "on": false})).await;
    let p = recv_until(&mut owner, "panel", |v| v["type"] == "admin" && v["ai_rooms"] == false).await;
    assert_eq!(p["ai_rooms"], false);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(app.registry.open_tables(50).is_empty());
}

/// O'yin tugagach ilovasini yopgan odamning stoli osilib qolmaydi, qisqa uzilib qaytgan odamniki esa turadi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn finished_table_does_not_linger() {
    let bank = Bank::memory();
    let (addr, app) = start_ai(Duration::from_millis(20), bank.clone(), Duration::from_millis(50)).await;
    let (mut owner, _) = login_wallet(addr, 1, "Sardor").await;
    send(&mut owner, json!({"type": "admin_ai_face", "on": true})).await;
    recv_until(&mut owner, "panel", |v| v["type"] == "admin").await;
    let new = json!({"type": "create_table", "game": "durak", "players": 2, "mode": "public", "stake": 100});
    let stage = |s: &'static str| move |v: &Value| is_state(v) && v["table"]["stage"] == s;
    let gone = |code: String| {
        let app = Arc::clone(&app);
        async move {
            let until = tokio::time::Instant::now() + Duration::from_secs(20);
            while app.registry.get(&code).is_some() {
                assert!(tokio::time::Instant::now() < until, "stol ochiq qoldi");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    };

    // Vali natijani uzoq ko'rib turdi: stol turadi. Aloqasi bir zumga uzilsa ham qaytib topadi.
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, new.clone()).await;
    let t = recv_until(&mut vali, "natija", stage("finished")).await;
    let code = t["table"]["code"].as_str().unwrap().to_string();
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert!(app.registry.get(&code).is_some(), "odam ko'rib turibdi");
    drop(vali);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(app.registry.get(&code).is_some(), "qaytishga ulguradi");
    gone(code).await;

    // Natijani ko'rib turib telefonni qo'yib qo'ygan: ilova ulangan bo'lsa ham stol abadiy turmaydi.
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, new.clone()).await;
    let t = recv_until(&mut vali, "natija", stage("finished")).await;
    recv_until(&mut vali, "stol yopildi", |v| v["type"] == "left").await;
    gone(t["table"]["code"].as_str().unwrap().to_string()).await;

    // O'yin o'rtasida butunlay ketdi: o'yin tugaydi, stol yopiladi, tangalar hisobi to'g'ri.
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, new).await;
    let t = recv_until(&mut vali, "o'yin", stage("playing")).await;
    drop(vali);
    gone(t["table"]["code"].as_str().unwrap().to_string()).await;
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// Ikki stol ketma-ket bosilsa odam faqat oxirgisida qoladi: birinchisida egasiz o'rin va uning tikishi qolmaydi.
/// Boshlangan o'yini borni esa server o'sha stolga qaytaradi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_person_sits_at_one_online_table() {
    let bank = Bank::memory();
    let (addr, app) = start_copy(Duration::from_secs(10), bank.clone()).await;
    let table = |mode: &str| json!({"type": "create_table", "game": "durak", "players": 2, "mode": mode, "stake": if mode == "bot" { 0 } else { 100 }});
    let code_of = |v: &Value| v["table"]["code"].as_str().unwrap().to_string();
    let closed = |code: String| {
        let app = Arc::clone(&app);
        async move {
            for _ in 0..100 {
                if app.registry.get(&code).is_none() {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("{code} ochiq qoldi");
        }
    };
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    // Tugma uch marta bosildi: bitta stol, bitta tikish.
    for _ in 0..3 {
        send(&mut ali, table("public")).await;
    }
    let mut codes = Vec::new();
    for _ in 0..3 {
        let old = codes.last().cloned().unwrap_or_default();
        codes.push(code_of(&recv_until(&mut ali, "stol", |v| is_state(v) && code_of(v) != old).await));
    }
    closed(codes[0].clone()).await;
    closed(codes[1].clone()).await;
    assert_eq!(bank.wallet(-1, 0).await.unwrap().balance, 4900);
    // Mashq kutib turgan stolni bo'shatmaydi, ikkinchi mashq esa birinchisining o'rniga ochiladi.
    send(&mut ali, table("bot")).await;
    let first = code_of(&recv_until(&mut ali, "mashq", |v| is_state(v) && v["table"]["mode"] == "bot").await);
    send(&mut ali, table("bot")).await;
    recv_until(&mut ali, "mashq", |v| is_state(v) && v["table"]["mode"] == "bot" && code_of(v) != first).await;
    closed(first).await;
    assert!(app.registry.get(&codes[2]).is_some(), "kutib turgan stoli joyida");

    // Boshqa odamning stoliga o'tdi: o'ziniki yopildi. Boshqa qurilmadan kirsa ham shunday.
    send(&mut vali, table("public")).await;
    let hers = code_of(&recv_until(&mut vali, "stol", is_state).await);
    let (mut phone, _) = login_wallet(addr, 1, "Ali").await;
    send(&mut phone, json!({"type": "join_table", "code": hers})).await;
    recv_until(&mut phone, "o'yin", |v| is_state(v) && code_of(v) == hers && v["table"]["stage"] == "playing").await;
    closed(codes[2].clone()).await;
    assert_eq!(bank.wallet(-1, 0).await.unwrap().balance, 4900, "faqat shu o'yinning tikishi");
    // O'yin ketyapti: yangi stol ochilmaydi, o'zinikiga qaytadi.
    for new in [table("public"), table("bot")] {
        send(&mut phone, new).await;
        let e = recv_until(&mut phone, "xato", |v| v["type"] == "error").await;
        assert_eq!(e["code"], "in_game");
        let back = recv_until(&mut phone, "holat", is_state).await;
        assert_eq!(code_of(&back), hers);
    }
    // Chiqib ketsa (yutqazadi), yangi stol ochiladi.
    send(&mut phone, json!({"type": "leave", "code": hers})).await;
    recv_until(&mut phone, "chiqdi", |v| v["type"] == "left").await;
    send(&mut phone, table("public")).await;
    recv_until(&mut phone, "yangi stol", |v| is_state(v) && code_of(v) != hers).await;
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
}

/// AI o'z stoliga ilovada bo'sh turganlarni chaqiradi, stolda o'tirgan yoki chaqiruvni o'chirganlarni emas.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_calls_only_free_players() {
    let (addr, app) = start_copy(Duration::from_secs(10), Bank::memory()).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    let (mut soli, _) = login_wallet(addr, 3, "Soli").await;
    app.bank.set_ai_face(-3, true).await.unwrap();
    app.registry.faces_changed().await.unwrap();
    send(&mut vali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "bot"})).await;
    recv_until(&mut vali, "mashq", is_state).await;
    send(&mut soli, json!({"type": "set_calls", "on": false})).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    app.registry.tend_rooms().await;
    let room = app.registry.open_tables(50).remove(0);
    let inviter = &app.social.inviter;
    assert!(!inviter.call(&room, &app.registry.seated()).await, "endi kirgan odam darhol chaqirilmaydi");
    let (mut guli, _) = login_wallet(addr, 4, "Guli").await;
    tokio::time::sleep(Duration::from_millis(100)).await; // salomdan keyin ro'yxatga qo'shiladi
    assert!(inviter.call_after(&room, &app.registry.seated(), Duration::ZERO).await);
    assert!(
        !inviter.call_after(&room, &app.registry.seated(), Duration::ZERO).await,
        "bir stolga bir vaqtda bitta odam"
    );
    let other = app.registry.open_tables(50).remove(1);
    assert!(inviter.call_after(&other, &app.registry.seated(), Duration::ZERO).await);
    let a = recv_until(&mut ali, "taklif", |v| v["type"] == "friend_call").await;
    let g = recv_until(&mut guli, "taklif", |v| v["type"] == "friend_call").await;
    assert_ne!(a["code"], g["code"], "har kimga o'z stoli");
    assert_eq!(a["from"]["name"], "Soli AI");
}

/// Taklifga kirmagan odam tez-tez bezovta qilinmaydi, o'ynab chiqqan odam esa bo'sh tursa yana chaqiriladi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_calls_again_after_a_game() {
    let (addr, app) = start_copy(Duration::from_secs(10), Bank::memory()).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    app.bank.set_ai_face(-1, true).await.unwrap();
    app.registry.faces_changed().await.unwrap();
    app.registry.tend_rooms().await;
    let (inviter, rooms) = (&app.social.inviter, app.registry.open_tables(50));
    let (none, me, idle) = (HashSet::new(), HashSet::from([-1]), Duration::from_millis(300));
    assert!(!inviter.call_after(&rooms[0], &none, idle).await, "endi kirdi");
    tokio::time::sleep(idle).await;
    assert!(inviter.call_after(&rooms[0], &none, idle).await);
    recv_until(&mut ali, "taklif", |v| v["type"] == "friend_call").await;
    tokio::time::sleep(idle).await;
    assert!(!inviter.call_after(&rooms[1], &none, idle).await, "kirmadi: hozircha tinch qo'yiladi");
    inviter.playing(&me);
    assert!(!inviter.call_after(&rooms[1], &me, idle).await, "o'ynayapti");
    assert!(!inviter.call_after(&rooms[1], &none, idle).await, "o'yini endi tugadi");
    tokio::time::sleep(idle).await;
    assert!(inviter.call_after(&rooms[1], &none, idle).await);
    recv_until(&mut ali, "yana taklif", |v| v["type"] == "friend_call").await;
}

/// Odam kutib turib mashqqa kirdi: AI baribir keladi (jonli serverda topilgan xato). Eski ilova bu paytda
/// `practice` bilan xabar yuborardi, u hisobga olinmaydi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_comes_even_if_someone_is_practising() {
    let (addr, app) = start_ai(Duration::from_secs(10), Bank::memory(), Duration::from_millis(500)).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    app.bank.set_ai_face(-1, true).await.unwrap();
    app.registry.faces_changed().await.unwrap();
    let new = json!({"type": "create_table", "game": "durak", "players": 3, "mode": "public", "stake": 100});
    send(&mut ali, new).await;
    let code = recv_until(&mut ali, "stol", is_state).await["table"]["code"].clone();
    send(&mut ali, json!({"type": "allow_ai", "code": code, "on": false, "practice": true})).await;
    send(&mut ali, json!({"type": "create_table", "game": "durak", "players": 2, "mode": "bot"})).await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    send(&mut vali, json!({"type": "join_table", "code": code})).await;
    let on = |v: &Value| is_state(v) && v["table"]["stage"] == "playing";
    let t = recv_until(&mut vali, "AI keldi", on).await["table"].clone();
    recv_until(&mut ali, "mashqdagi odam ham", |v| on(v) && v["table"]["code"] == code).await;
    // Yagona nom egasi (Ali) stolda bo'lsa ham AI uning nomi bilan o'ynaydi, to'qima nom bilan emas.
    assert_eq!((t["seats"][2]["name"].as_str(), t["seats"][2]["ai"].as_bool()), (Some("Ali AI"), Some(true)), "{t}");
}

/// Turnir «Boshlash» bilan darhol emas: ilovadagilarga aytiladi. Raqib kelmasa kelgan odam yutadi.
#[tokio::test]
async fn tournament_warns_before_it_starts() {
    let addr = start_with(Duration::from_secs(10), Bank::memory()).await;
    let mut ali = login(addr, 81, "Ali").await;
    let mut vali = login(addr, 82, "Vali").await;
    send(&mut ali, json!({"type": "create_tour", "game": "bura", "size": 8, "fee": 100, "delay_min": 5})).await;
    let id = recv_until(&mut ali, "turnir", |v| v["type"] == "tour").await["tour"]["id"].clone();
    send(&mut vali, json!({"type": "join_tour", "id": id})).await;
    recv_until(&mut vali, "qo'shildi", |v| v["type"] == "tour").await;
    send(&mut ali, json!({"type": "start_tour", "id": id})).await;
    let soon = recv_until(&mut vali, "hozir boshlanadi", |v| v["type"] == "tour_soon").await;
    assert_eq!((soon["tour"].clone(), soon["in_s"].as_i64()), (id, Some(1)));
    // Ilovadan chiqib ketgan odam qaytishi bilan o'yiniga yana chaqiriladi.
    drop(vali);
    recv_until(&mut ali, "o'yin", |v| v["type"] == "tour_match").await;
    let mut vali = login(addr, 82, "Vali").await;
    let m = recv_until(&mut vali, "qayta chaqiruv", |v| v["type"] == "tour_match").await;
    send(&mut vali, json!({"type": "join_table", "code": m["code"]})).await;
    let done = recv_until(&mut ali, "tugadi", |v| v["type"] == "tour" && v["tour"]["status"] == "finished").await
        ["tour"]
        .clone();
    assert_eq!((done["champion"].as_i64(), done["rounds"][0][0]["walkover"].as_bool()), (Some(-82), Some(true)));
}

/// Odam ochgan stolga ilovada bo'sh turganlar uning nomidan chaqiriladi, do'stlar stoliga hech kim.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn free_players_are_called_to_a_persons_table() {
    let (addr, app) = start_copy(Duration::from_secs(10), Bank::memory()).await;
    let (mut ali, _) = login_wallet(addr, 1, "Ali").await;
    let (mut vali, _) = login_wallet(addr, 2, "Vali").await;
    let (mut guli, _) = login_wallet(addr, 3, "Guli").await;
    send(&mut guli, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "friends", "stake": 100}))
        .await;
    recv_until(&mut guli, "yopiq stol", is_state).await;
    app.registry.announce(Duration::ZERO).await;
    send(&mut ali, json!({"type": "create_table", "game": "bura", "players": 2, "mode": "public", "stake": 100})).await;
    let code = recv_until(&mut ali, "stol", is_state).await["table"]["code"].clone();
    let room = app.registry.open_tables(50).remove(0);
    let busy = app.registry.playing().into_iter().chain(room.people.clone()).collect();
    assert!(app.social.inviter.call_after(&room, &busy, Duration::ZERO).await);
    let c = recv_until(&mut vali, "taklif", |v| v["type"] == "friend_call").await;
    assert_eq!((c["code"].clone(), c["from"]["name"].as_str()), (code, Some("Ali")));
}

/// Ovozli stol: suhbatdagilar ro'yxati, ulanish ma'lumoti faqat stoldoshga, uch shikoyat jim qiladi.
#[tokio::test]
async fn voice_table_connects_people_and_silences_the_rude() {
    let addr = start_with(Duration::from_secs(60), Bank::memory()).await;
    let is_voice = |v: &Value| v["type"] == "voice";
    let mut own = login(addr, 1, "Ega").await;
    let mut ws = vec![login(addr, 51, "Ali").await];
    let create = |mode: &str| json!({"type": "create_table", "game": "durak", "players": 4, "mode": mode, "stake": 100, "voice": true});
    let error = |v: &Value| v["type"] == "error";

    // Ega o'chirsa ovozli stol ochilmaydi, begona sozlay olmaydi.
    send(&mut own, json!({"type": "admin_voice", "mode": "off"})).await;
    assert_eq!(recv_until(&mut own, "panel", |v| v["type"] == "admin").await["voice"], "off");
    send(&mut ws[0], create("friends")).await;
    assert_eq!(recv_until(&mut ws[0], "yopiq", error).await["code"], "unavailable");
    send(&mut ws[0], json!({"type": "admin_voice", "mode": "all"})).await;
    assert_eq!(recv_until(&mut ws[0], "taqiq", error).await["code"], "forbidden");
    send(&mut own, json!({"type": "admin_voice", "mode": "friends"})).await;
    recv_until(&mut own, "panel", |v| v["type"] == "admin" && v["voice"] == "friends").await;

    send(&mut ws[0], create("friends")).await;
    let t = recv_until(&mut ws[0], "stol", is_state).await;
    assert_eq!(t["table"]["voice"], true);
    let code = t["table"]["code"].as_str().unwrap().to_string();
    for (id, name) in [(52, "Vali"), (53, "Gani"), (54, "Soli")] {
        let mut w = login(addr, id, name).await;
        send(&mut w, json!({"type": "join_table", "code": code})).await;
        recv_until(&mut w, "stol", is_state).await;
        ws.push(w);
    }
    let voice = |on: bool, mic: bool| json!({"type": "voice", "code": code, "on": on, "mic": mic});
    let mut ids = vec![];
    for (i, w) in ws.iter_mut().enumerate() {
        send(w, voice(true, i == 0)).await;
        let v = recv_until(w, "suhbat", |v| is_voice(v) && v["peers"].as_array().unwrap().len() == i + 1).await;
        assert_eq!((v["peers"][0]["seat"].as_i64(), v["peers"][0]["mic"].as_bool()), (Some(0), Some(true)));
        ids.push(v["me"].as_u64().unwrap());
    }

    // Ulanish ma'lumoti: kimga yuborilsa o'shanga, kimdanligi bilan. Stolda bo'lmagan odam yubora olmaydi.
    send(&mut own, json!({"type": "voice_signal", "code": code, "to": ids[1], "data": "begona"})).await;
    send(&mut ws[0], json!({"type": "voice_signal", "code": code, "to": ids[1], "data": "salom"})).await;
    let s = recv_until(&mut ws[1], "ma'lumot", |v| v["type"] == "voice_signal").await;
    assert_eq!((s["from"].as_u64(), s["data"].as_str()), (Some(ids[0]), Some("salom")));

    // Gapirmagan odam ustidan shikoyat hisoblanmaydi (javob ham yo'q), gapirgani uch shikoyatdan keyin jim.
    send(&mut ws[2], json!({"type": "voice_report", "code": code, "seat": 1})).await;
    for (i, w) in ws.iter_mut().enumerate().skip(1) {
        send(w, json!({"type": "voice_report", "code": code, "seat": 0})).await;
        recv_until(w, "qabul", |v| v["type"] == "voice_reported").await;
        if i == 3 {
            recv_until(w, "jim", |v| is_voice(v) && v["peers"][0]["mic"] == false).await;
        }
    }
    let left = recv_until(&mut ws[0], "taqiq", |v| v["type"] == "voice_ban").await["left_s"].as_i64().unwrap();
    assert_eq!(left, 86_400);
    send(&mut ws[0], voice(true, true)).await;
    recv_until(&mut ws[0], "yana taqiq", |v| v["type"] == "voice_ban").await;
    let v = recv_until(&mut ws[0], "suhbat", is_voice).await;
    assert!(v["peers"].as_array().unwrap().iter().all(|p| p["mic"] == false), "{v}");

    // Aloqasi uzilgan odam suhbatdan ham chiqadi.
    drop(ws.pop());
    recv_until(&mut ws[1], "uch kishi", |v| is_voice(v) && v["peers"].as_array().unwrap().len() == 3).await;
}

/// Vositachi ruxsati Cloudflare'dan olinadi va faqat ovozli stoldagi suhbatga kirganga, suhbatdoshlar
/// ro'yxatidan oldin beriladi. Kalitning o'zi hech qachon chiqmaydi.
#[tokio::test]
async fn voice_table_gets_a_relay() {
    use axum::{http::HeaderMap, routing::post, Json, Router};
    let answer = |h: HeaderMap, Json(b): Json<Value>| async move {
        assert_eq!((h["authorization"].to_str().unwrap(), b["ttl"].as_i64()), ("Bearer sir", Some(86_400)));
        let turn = json!({"urls": ["turn:t:3478?transport=udp", "turn:t:53?transport=udp"], "username": "u", "credential": "c"});
        (axum::http::StatusCode::CREATED, Json(json!({"iceServers": [{"urls": ["stun:t:3478"]}, turn]})))
    };
    let fake = Router::new().route("/v1/turn/keys/raqam/credentials/generate-ice-servers", post(answer));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, fake).await.unwrap() });
    let relay = RelayConfig { key: "raqam".into(), secret: "sir".into(), api: Some(api) };
    let (addr, app) = start_relay(Duration::from_secs(60), Bank::memory(), Duration::from_secs(30), Some(relay)).await;
    for _ in 0..100 {
        if app.relay.as_ref().unwrap().servers().is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let mut ali = login(addr, 1, "Ali").await;
    for voice in [false, true] {
        let table = json!({"type": "create_table", "game": "durak", "players": 2, "mode": "friends", "stake": 100, "voice": voice});
        send(&mut ali, table).await;
        let t =
            recv_until(&mut ali, "stol", |v| is_state(v) && v["table"]["voice"].as_bool().unwrap_or(false) == voice)
                .await;
        let code = t["table"]["code"].clone();
        send(&mut ali, json!({"type": "voice", "code": code, "on": true, "mic": false})).await;
        send(&mut ali, json!({"type": "wallet"})).await;
        let is = |t: &'static str| move |v: &Value| v["type"] == t;
        let v = recv_until(&mut ali, "javob", |v| ["voice_ice", "wallet"].contains(&v["type"].as_str().unwrap())).await;
        if !voice {
            assert_eq!(v["type"], "wallet", "oddiy stolda vositachi berilmaydi");
            continue;
        }
        let turn = json!({"urls": ["turn:t:3478?transport=udp"], "username": "u", "credential": "c"});
        assert_eq!(v, json!({"type": "voice_ice", "servers": [{"urls": ["stun:t:3478"]}, turn]}));
        recv_until(&mut ali, "suhbat", is("voice")).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn yandex_wait_is_separate() {
    let bank = Bank::memory();
    let (addr, app) = start_ai(Duration::from_secs(10), bank.clone(), Duration::from_secs(30)).await;
    let (mut owner, _) = login_wallet(addr, 1, "Ega").await;
    send(&mut owner, json!({"type":"admin_ai_face","on":true})).await;
    recv_until(&mut owner, "admin", |v| v["type"] == "admin").await;
    send(&mut owner, json!({"type":"admin_ai_yandex_wait","seconds":90})).await;
    let panel = recv_until(&mut owner, "admin", |v| v["type"] == "admin").await;
    assert_eq!(panel["ai_yandex_wait_s"], 90);
    assert_eq!(panel["ai_wait_s"], 30);
    assert_eq!(bank.yandex_ai_wait().await.unwrap(), 90);
    assert_eq!(app.registry.ai_comes_for(true), Duration::from_secs(90));
    assert_eq!(app.registry.ai_comes_for(false), Duration::from_secs(30));
    let (mut user, _) = login_wallet(addr, 2, "Player").await;
    send(&mut user, json!({"type":"admin_ai_yandex_wait","seconds":5})).await;
    assert_eq!(recv_until(&mut user, "denied", |v| v["type"] == "error").await["code"], "forbidden");
    let key = "local-test-only-guest-secret-32-characters";
    std::env::set_var("YANDEX_GUEST_SECRET", key);
    let token = kartaxona_server::auth::yandex_token(-1_000_000_000_123, key).unwrap();
    let mut guest = connect(addr).await;
    send(&mut guest, json!({"type":"hello","init_data":token,"lang":"en"})).await;
    recv_until(&mut guest, "welcome", |v| v["type"] == "welcome").await;
    send(&mut guest, json!({"type":"yandex_set_name","name":"  "})).await;
    assert_eq!(recv_until(&mut guest, "invalid name", |v| v["type"] == "error").await["code"], "bad_request");
    send(&mut guest, json!({"type":"yandex_set_name","name":"Maf Player"})).await;
    let named = recv_until(&mut guest, "name saved", |v| v["type"] == "yandex_profile").await;
    assert_eq!(named["name"], "Maf Player");
    assert_eq!(bank.yandex_name(-1_000_000_000_123).await.unwrap().as_deref(), Some("Maf Player"));
    send(&mut guest, json!({"type":"battle"})).await;
    assert!(recv_until(&mut guest, "Yandex has no regions battle", |v| v["type"] == "battle").await["battle"].is_null());
    send(&mut guest, json!({"type":"battle_join","region":"xorazm"})).await;
    assert_eq!(
        recv_until(&mut guest, "Yandex battle join denied", |v| v["type"] == "error").await["code"],
        "forbidden"
    );
    send(&mut user, json!({"type":"yandex_set_name","name":"Telegram"})).await;
    assert_eq!(recv_until(&mut user, "telegram denied", |v| v["type"] == "error").await["code"], "forbidden");
    send(&mut guest, json!({"type":"create_yandex_table","game":"durak","players":2,"mode":"public","stake":100}))
        .await;
    let room = recv_until(&mut guest, "yandex table", is_state).await;
    let room = &room["table"];
    assert!((85000..=90000).contains(&room["ai_in_ms"].as_u64().unwrap()));
    send(&mut user, json!({"type":"join_table","code":room["code"]})).await;
    let joined = recv_until(&mut user, "crossplay", is_state).await;
    assert_eq!(joined["table"]["code"], room["code"]);
    send(&mut user, json!({"type":"leave","code":room["code"]})).await;
    recv_until(&mut user, "left", |v| v["type"] == "left").await;
    send(&mut guest, json!({"type":"leave","code":room["code"]})).await;
    recv_until(&mut guest, "left", |v| v["type"] == "left").await;
    for (kind, low, high) in [("create_table", 25000, 30000)] {
        send(&mut user, json!({"type":kind,"game":"durak","players":2,"mode":"public","stake":100})).await;
        let state = recv_until(&mut user, "table", is_state).await;
        let t = &state["table"];
        let ms = t["ai_in_ms"].as_u64().unwrap();
        assert!((low..=high).contains(&ms), "{t}");
        send(&mut user, json!({"type":"leave","code":t["code"]})).await;
        recv_until(&mut user, "left", |v| v["type"] == "left").await;
    }
}
