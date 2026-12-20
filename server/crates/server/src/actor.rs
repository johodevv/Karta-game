//! Har bir stol alohida tokio vazifasida yashaydi va buyruqlarni navbat
//! bilan bajaradi. Shu sababli bitta stolda poyga holati bo'lmaydi.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch, Notify};
use tokio::time::{sleep_until, Instant};

use crate::auth::PlayerInfo;
use crate::protocol::{ApiError, ErrorCode, GameMove, ServerMsg, TableSummary};
use crate::registry::Registry;
use crate::table::TableState;

/// Hech kim ulanmagan stol shuncha vaqtdan keyin yopiladi.
pub const IDLE_CLOSE: Duration = Duration::from_secs(600);

/// Bitta WebSocket ulanishi.
#[derive(Clone, Debug)]
pub struct Conn {
    pub id: u64,
    pub player_id: i64,
    pub tx: mpsc::Sender<String>,
    /// Ulanish xabarlarni o'qimay qolsa uni yopish uchun.
    pub kill: Arc<Notify>,
}

impl Conn {
    /// Xabar yuborish. Navbat to'lib qolsa ulanish yopiladi: mijoz qayta
    /// ulanib, to'liq holatni oladi.
    pub fn send(&self, msg: &ServerMsg) -> bool {
        let text = serde_json::to_string(msg).expect("JSON");
        if self.tx.try_send(text).is_err() {
            self.kill.notify_one();
            return false;
        }
        true
    }
}

pub enum TableCmd {
    Join { player: PlayerInfo, conn: Conn, reply: oneshot::Sender<Result<usize, ApiError>> },
    Action { conn_id: u64, player_id: i64, rev: u64, req: u64, mv: GameMove },
    Ready { conn_id: u64, player_id: i64 },
    Leave { conn_id: u64, player_id: i64 },
    Disconnect { conn_id: u64 },
}

struct Actor {
    state: TableState,
    conns: Vec<Conn>,
    summary: watch::Sender<TableSummary>,
}

impl Actor {
    fn conn(&self, id: u64) -> Option<&Conn> {
        self.conns.iter().find(|c| c.id == id)
    }

    fn send_state(&self, conn: &Conn) -> bool {
        let table = self.state.view(Some(conn.player_id), std::time::Instant::now());
        conn.send(&ServerMsg::State { table })
    }

    fn broadcast(&mut self) {
        let dead: Vec<u64> = self.conns.iter().filter(|c| !self.send_state(c)).map(|c| c.id).collect();
        for id in dead {
            self.drop_conn(id);
        }
        let summary = self.state.summary();
        self.summary.send_if_modified(|s| {
            let changed = *s != summary;
            *s = summary;
            changed
        });
    }

    fn drop_conn(&mut self, id: u64) {
        let Some(pos) = self.conns.iter().position(|c| c.id == id) else { return };
        let conn = self.conns.remove(pos);
        if !self.conns.iter().any(|c| c.player_id == conn.player_id) {
            self.state.set_connected(conn.player_id, false, std::time::Instant::now());
        }
    }

    fn reply_error(&self, conn_id: u64, req: Option<u64>, e: &ApiError) {
        if let Some(conn) = self.conn(conn_id) {
            conn.send(&e.to_msg(req));
            if matches!(e.code, ErrorCode::Stale | ErrorCode::Duplicate) {
                self.send_state(conn);
            }
        }
    }

    fn handle(&mut self, cmd: TableCmd) {
        let now = std::time::Instant::now();
        match cmd {
            TableCmd::Join { player, conn, reply } => match self.state.join(&player, now) {
                Ok(seat) => {
                    self.state.set_connected(player.id, true, now);
                    if self.conn(conn.id).is_none() {
                        self.conns.push(conn.clone());
                    }
                    let _ = reply.send(Ok(seat));
                    // Yangi ulanish holatni darhol olishi kerak, rev o'zgarmagan bo'lsa ham.
                    self.send_state(&conn);
                }
                Err(e) => {
                    let _ = reply.send(Err(e));
                }
            },
            TableCmd::Action { conn_id, player_id, rev, req, mv } => {
                if let Err(e) = self.state.apply(player_id, rev, req, mv, now) {
                    self.reply_error(conn_id, Some(req), &e);
                }
            }
            TableCmd::Ready { conn_id, player_id } => {
                if let Err(e) = self.state.ready(player_id, now) {
                    self.reply_error(conn_id, None, &e);
                }
            }
            TableCmd::Leave { conn_id, player_id } => match self.state.leave(player_id, now) {
                Ok(()) => {
                    let code = self.state.code().to_string();
                    let ids: Vec<u64> = self.conns.iter().filter(|c| c.player_id == player_id).map(|c| c.id).collect();
                    for id in ids {
                        if let Some(c) = self.conn(id) {
                            c.send(&ServerMsg::Left { code: code.clone() });
                        }
                        self.conns.retain(|c| c.id != id);
                    }
                }
                Err(e) => self.reply_error(conn_id, None, &e),
            },
            TableCmd::Disconnect { conn_id } => self.drop_conn(conn_id),
        }
    }
}

pub async fn run(
    state: TableState,
    mut rx: mpsc::Receiver<TableCmd>,
    summary: watch::Sender<TableSummary>,
    registry: Arc<Registry>,
) {
    let code = state.code().to_string();
    let mut actor = Actor { state, conns: Vec::new(), summary };
    let mut idle_since = Instant::now();
    tracing::info!(table = %code, "stol ochildi");
    loop {
        let before = actor.state.rev();
        let wake = actor.state.next_wake().map(Instant::from_std);
        tokio::select! {
            cmd = rx.recv() => match cmd {
                Some(cmd) => actor.handle(cmd),
                None => break,
            },
            _ = async { sleep_until(wake.expect("bor")).await }, if wake.is_some() => {
                let now = std::time::Instant::now();
                // Vaqti kelgan hamma ishni bajaramiz, lekin cheksiz aylanmaymiz.
                for _ in 0..64 {
                    if !actor.state.next_wake().is_some_and(|w| w <= now) || !actor.state.tick(now) {
                        break;
                    }
                }
            }
            _ = sleep_until(idle_since + IDLE_CLOSE), if actor.conns.is_empty() => {
                tracing::info!(table = %code, "stol bo'sh qoldi, yopilmoqda");
                break;
            }
        }
        if actor.state.rev() != before {
            actor.broadcast();
        }
        if !actor.conns.is_empty() {
            idle_since = Instant::now();
        }
        if actor.state.humans_present() == 0 {
            tracing::info!(table = %code, "stolda odam qolmadi, yopilmoqda");
            break;
        }
    }
    registry.remove(&code);
    for c in &actor.conns {
        c.send(&ServerMsg::Left { code: code.clone() });
    }
}
