//! WebSocket ulanishi: kirish, xabarlarni o'qish va stol aktorlariga uzatish.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{mpsc, oneshot, Notify};
use tokio::time::{timeout, Instant};

use crate::actor::{Conn, TableCmd};
use crate::app::AppState;
use crate::auth::{authenticate, Session};
use crate::protocol::{ApiError, ClientMsg, ErrorCode, ServerMsg};
use crate::registry::normalize_code;

pub const MAX_MESSAGE: usize = 16 * 1024;
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
/// Mijozdan shuncha vaqt hech narsa kelmasa (pong ham) ulanish yopiladi.
const READ_TIMEOUT: Duration = Duration::from_secs(75);
const PING_EVERY: Duration = Duration::from_secs(25);
/// Bitta ulanish bir vaqtda o'tira oladigan stollar.
const MAX_TABLES_PER_CONN: usize = 4;

pub async fn handler(ws: WebSocketUpgrade, State(app): State<Arc<AppState>>) -> Response {
    ws.max_message_size(MAX_MESSAGE).max_frame_size(MAX_MESSAGE).on_upgrade(move |socket| session(socket, app))
}

/// Oddiy "chelak" cheklovi: o'rtacha 10 xabar/soniya, 30 tagacha portlash.
struct RateLimit {
    tokens: f64,
    last: Instant,
    strikes: u32,
}

impl RateLimit {
    fn new() -> Self {
        RateLimit { tokens: 30.0, last: Instant::now(), strikes: 0 }
    }
    fn allow(&mut self) -> bool {
        let now = Instant::now();
        self.tokens = (self.tokens + now.duration_since(self.last).as_secs_f64() * 10.0).min(30.0);
        self.last = now;
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            self.strikes += 1;
            false
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn text(msg: &ServerMsg) -> Message {
    Message::Text(serde_json::to_string(msg).expect("JSON").into())
}

async fn session(socket: WebSocket, app: Arc<AppState>) {
    let (mut sink, mut stream) = socket.split();

    // 1. Kirish: birinchi xabar `hello` bo'lishi kerak.
    let session = match timeout(HELLO_TIMEOUT, stream.next()).await {
        Ok(Some(Ok(Message::Text(t)))) => match serde_json::from_str::<ClientMsg>(&t) {
            Ok(ClientMsg::Hello { init_data }) => {
                authenticate(&init_data, &app.auth, now_unix()).map_err(|e| e.to_string())
            }
            _ => Err("birinchi xabar hello bo'lishi kerak".to_string()),
        },
        _ => Err("kirish ma'lumoti kelmadi".to_string()),
    };
    let session: Session = match session {
        Ok(s) => s,
        Err(message) => {
            let _ = sink.send(text(&ApiError::new(ErrorCode::Auth, message).to_msg(None))).await;
            let _ = sink.close().await;
            return;
        }
    };
    let player = session.player.clone();
    tracing::debug!(player = player.id, "ulandi");

    // 2. Yozuvchi vazifa: navbatdagi xabarlar va ping.
    let (tx, mut rx) = mpsc::channel::<String>(256);
    let kill = Arc::new(Notify::new());
    let writer = tokio::spawn(async move {
        let mut ping = tokio::time::interval(PING_EVERY);
        ping.tick().await;
        loop {
            tokio::select! {
                msg = rx.recv() => match msg {
                    Some(m) => if sink.send(Message::Text(m.into())).await.is_err() { break },
                    None => break,
                },
                _ = ping.tick() => if sink.send(Message::Ping(Vec::new().into())).await.is_err() { break },
            }
        }
        let _ = sink.close().await;
    });

    let conn = Conn { id: app.registry.next_conn_id(), player_id: player.id, tx: tx.clone(), kill: Arc::clone(&kill) };
    let invite = session.start_param.as_deref().and_then(|s| s.strip_prefix("join_")).and_then(normalize_code);
    // Tanga daftari ishlamasa ham o'yinchi kiradi: balans keyinroq keladi.
    let wallet = match app.bank.ensure_player(&player, session.lang.as_deref(), now_unix()).await {
        Ok(w) => Some(w),
        Err(e) => {
            tracing::warn!(player = player.id, error = ?e, "hamyonni ochib bo'lmadi");
            None
        }
    };
    conn.send(&ServerMsg::Welcome { player: player.clone(), invite, wallet });

    // 3. O'quvchi sikl.
    let mut joined: HashMap<String, mpsc::Sender<TableCmd>> = HashMap::new();
    let mut limit = RateLimit::new();
    loop {
        let frame = tokio::select! {
            f = timeout(READ_TIMEOUT, stream.next()) => f,
            _ = kill.notified() => break,
        };
        let raw = match frame {
            Ok(Some(Ok(Message::Text(t)))) => t,
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
            Ok(Some(Ok(Message::Binary(_)))) => {
                conn.send(&ApiError::new(ErrorCode::BadRequest, "faqat matnli JSON xabarlar").to_msg(None));
                continue;
            }
            _ => break,
        };
        if !limit.allow() {
            if limit.strikes > 50 {
                break;
            }
            conn.send(&ApiError::new(ErrorCode::Limit, "juda tez, sekinroq").to_msg(None));
            continue;
        }
        let msg = match serde_json::from_str::<ClientMsg>(&raw) {
            Ok(m) => m,
            Err(_) => {
                conn.send(&ApiError::new(ErrorCode::BadRequest, "xabarni tushunmadim").to_msg(None));
                continue;
            }
        };
        if let Err(e) = handle(msg, &app, &session, &conn, &mut joined).await {
            conn.send(&e.to_msg(None));
        }
    }

    for tx in joined.values() {
        let _ = tx.send(TableCmd::Disconnect { conn_id: conn.id }).await;
    }
    drop(conn);
    drop(tx);
    writer.abort();
    tracing::debug!(player = player.id, "uzildi");
}

async fn join(tx: mpsc::Sender<TableCmd>, session: &Session, conn: &Conn) -> Result<(), ApiError> {
    let gone = || ApiError::new(ErrorCode::NotFound, "stol topilmadi");
    let (reply, wait) = oneshot::channel();
    tx.send(TableCmd::Join { player: session.player.clone(), conn: conn.clone(), reply }).await.map_err(|_| gone())?;
    // Tikishli stolda aktor avval bazaga yozadi, Neon uyg'onishi bir necha soniya.
    timeout(Duration::from_secs(20), wait).await.map_err(|_| gone())?.map_err(|_| gone())?.map(drop)
}

async fn handle(
    msg: ClientMsg,
    app: &AppState,
    session: &Session,
    conn: &Conn,
    joined: &mut HashMap<String, mpsc::Sender<TableCmd>>,
) -> Result<(), ApiError> {
    let pid = session.player.id;
    let table = |joined: &HashMap<String, mpsc::Sender<TableCmd>>, code: &str| {
        joined.get(code).cloned().ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "avval stolga kiring"))
    };
    let closed = || ApiError::new(ErrorCode::NotFound, "stol yopilgan");
    match msg {
        ClientMsg::Hello { .. } => Err(ApiError::new(ErrorCode::BadRequest, "siz allaqachon kirgansiz")),
        ClientMsg::Ping => {
            conn.send(&ServerMsg::Pong);
            Ok(())
        }
        ClientMsg::ClaimDaily => {
            let now = now_unix();
            // Birinchi kirishda baza ishlamagan bo'lsa hamyon shu yerda ochiladi.
            app.bank.ensure_player(&session.player, session.lang.as_deref(), now).await?;
            let (wallet, gift) = app.bank.claim_daily(pid, now).await?;
            conn.send(&ServerMsg::Wallet { wallet, gift });
            Ok(())
        }
        ClientMsg::Wallet => {
            let wallet = app.bank.ensure_player(&session.player, session.lang.as_deref(), now_unix()).await?;
            conn.send(&ServerMsg::Wallet { wallet, gift: None });
            Ok(())
        }
        ClientMsg::History => {
            let entries = app.bank.history(pid, 30).await?;
            conn.send(&ServerMsg::History { entries });
            Ok(())
        }
        ClientMsg::OpenTables => {
            conn.send(&ServerMsg::Tables { tables: app.registry.open_tables(50) });
            Ok(())
        }
        ClientMsg::CreateTable { settings } => {
            if joined.len() >= MAX_TABLES_PER_CONN {
                return Err(ApiError::new(ErrorCode::Limit, "bir vaqtda 4 tadan ortiq stol bo'lmaydi"));
            }
            let (code, tx) = app.registry.create(settings, &session.player)?;
            join(tx.clone(), session, conn).await?;
            joined.insert(code, tx);
            Ok(())
        }
        ClientMsg::JoinTable { code } => {
            let code = normalize_code(&code).ok_or_else(|| ApiError::new(ErrorCode::NotFound, "kod noto'g'ri"))?;
            if !joined.contains_key(&code) && joined.len() >= MAX_TABLES_PER_CONN {
                return Err(ApiError::new(ErrorCode::Limit, "bir vaqtda 4 tadan ortiq stol bo'lmaydi"));
            }
            let tx = app.registry.get(&code).ok_or_else(|| ApiError::new(ErrorCode::NotFound, "stol topilmadi"))?;
            join(tx.clone(), session, conn).await?;
            joined.insert(code, tx);
            Ok(())
        }
        ClientMsg::Action { code, rev, req, mv } => {
            let tx = table(joined, &code)?;
            tx.send(TableCmd::Action { conn_id: conn.id, player_id: pid, rev, req, mv }).await.map_err(|_| closed())
        }
        ClientMsg::Ready { code } => {
            let tx = table(joined, &code)?;
            tx.send(TableCmd::Ready { conn_id: conn.id, player_id: pid }).await.map_err(|_| closed())
        }
        ClientMsg::Leave { code } => {
            let tx = table(joined, &code)?;
            joined.remove(&code);
            tx.send(TableCmd::Leave { conn_id: conn.id, player_id: pid }).await.map_err(|_| closed())
        }
    }
}
