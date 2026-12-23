//! Haqiqiy WebSocket orqali to'liq tekshiruv: kirish, stol yaratish,
//! do'st qo'shilishi, yurish, eskirgan va takroriy yurish, chiqish.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use kartaxona_server::app;
use kartaxona_server::auth::AuthConfig;
use kartaxona_server::bank::Bank;
use kartaxona_server::config::Config;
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
            start_countdown: Duration::ZERO,
            wait_grace: Duration::from_millis(400),
        },
        max_tables: 10,
        admin_ids: vec![-1],
        telegram: None,
    };
    let state = app::state_with_bank(&config, bank);
    let router = app::router(state, &config);
    let listener = tokio::net::TcpListener::bind(config.addr).await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    addr
}

async fn connect(addr: SocketAddr) -> Ws {
    connect_async(format!("ws://{addr}/ws")).await.unwrap().0
}

async fn send(ws: &mut Ws, v: Value) {
    ws.send(Message::Text(v.to_string().into())).await.unwrap();
}

/// Shartga mos keladigan birinchi xabarni kutadi.
async fn recv_until(ws: &mut Ws, what: &str, pred: impl Fn(&Value) -> bool) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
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
    let r = recv_until(&mut ali, "mukofot", |v| v["type"] == "friend_reward").await;
    assert_eq!(
        (r["who"]["name"].as_str(), r["count"].as_i64(), r["balance"].as_i64()),
        (Some("Vali"), Some(1), Some(8_000))
    );
    let (inside, minted) = bank.audit().await.unwrap();
    assert_eq!(inside, minted);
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
