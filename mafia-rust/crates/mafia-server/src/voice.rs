//! Bounded, authenticated speech relay. Audio is never persisted or logged.
//! G.711 mu-law at 16 kHz: exactly 1600 bytes per 100 ms frame.
use crate::{api::AppState, auth, room_game::Game};
use axum::{
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use std::{
    collections::{BTreeMap, HashMap},
    time::{Duration, Instant},
};
use tokio::sync::{Mutex, mpsc};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub max_connections: usize,
    pub max_speakers: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            max_connections: 64,
            max_speakers: 2,
        }
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        (2..=128).contains(&self.max_connections) && (1..=4).contains(&self.max_speakers)
    }
}
pub async fn settings(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    let value: Option<Value> =
        sqlx::query_scalar("SELECT value FROM mafia.app_settings WHERE key='voice'")
            .fetch_optional(pool)
            .await?;
    value
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| sqlx::Error::Protocol("invalid voice settings".into()))
        .map(|v| v.unwrap_or_default())
}

struct Peer {
    sender: mpsc::Sender<Vec<u8>>,
}
#[derive(Default)]
struct Connections {
    peers: HashMap<(String, i64), Peer>,
    speakers: HashMap<(String, i64), Instant>,
}
#[derive(Default)]
pub struct Hub {
    connections: Mutex<Connections>,
}
impl Hub {
    async fn join(
        &self,
        code: &str,
        owner: i64,
        maximum: usize,
    ) -> Option<mpsc::Receiver<Vec<u8>>> {
        let mut c = self.connections.lock().await;
        let key = (code.to_owned(), owner);
        if c.peers.len() >= maximum || c.peers.contains_key(&key) {
            return None;
        }
        let (sender, receiver) = mpsc::channel(4);
        c.peers.insert(key, Peer { sender });
        Some(receiver)
    }
    async fn leave(&self, code: &str, owner: i64) {
        let mut c = self.connections.lock().await;
        c.peers.remove(&(code.to_owned(), owner));
        c.speakers.remove(&(code.to_owned(), owner));
    }
    async fn relay(&self, code: &str, owner: i64, policy: &Policy, bytes: &[u8]) {
        let Some((channel, false)) = policy.members.get(&owner) else {
            return;
        };
        if *channel == 0 {
            return;
        }
        let now = Instant::now();
        let mut c = self.connections.lock().await;
        c.speakers
            .retain(|_, seen| now.duration_since(*seen) < Duration::from_millis(350));
        let key = (code.to_owned(), owner);
        if !c.speakers.contains_key(&key)
            && c.speakers.keys().filter(|(room, _)| room == code).count()
                >= policy.settings.max_speakers
        {
            return;
        }
        c.speakers.insert(key, now);
        // Authenticated identity is prepended by the server, never trusted from a frame.
        let mut packet = Vec::with_capacity(1608);
        packet.extend_from_slice(&owner.to_be_bytes());
        packet.extend_from_slice(bytes);
        for ((room, id), peer) in &c.peers {
            if room == code
                && *id != owner
                && policy.members.get(id).is_some_and(|(ch, _)| ch == channel)
            {
                let _ = peer.sender.try_send(packet.clone()); // Drop late audio instead of growing memory/latency.
            }
        }
    }
}

struct Policy {
    room_id: i64,
    phase: String,
    members: BTreeMap<i64, (u8, bool)>,
    settings: Settings,
}
pub(crate) fn channel(mode: &str, phase: &str, view: &Value, alive: bool) -> u8 {
    if !alive {
        return 0;
    }
    match phase {
        "lobby" | "discussion" | "vote" => 1,
        "reveal" | "revote" if mode == "bunker" => 1,
        "night" if mode == "mafia" && view["own_side"] == "mafia" => 2,
        _ => 0,
    }
}

async fn policy(pool: &PgPool, code: &str) -> Result<Policy, ()> {
    if !crate::features::enabled(pool, "voice")
        .await
        .map_err(|_| ())?
    {
        return Err(());
    }
    let row=sqlx::query("SELECT r.id,r.mode,r.phase,r.snapshot,r.deadline,coalesce((SELECT jsonb_agg(jsonb_build_object('id',m.owner,'active',m.active AND NOT m.forfeited AND p.active,'muted',v.owner IS NOT NULL)) FROM mafia.room_members m JOIN mafia.profiles p ON p.telegram_id=m.owner LEFT JOIN mafia.voice_mutes v ON v.room_id=m.room_id AND v.owner=m.owner WHERE m.room_id=r.id),'[]'::jsonb) AS members,(SELECT value FROM mafia.app_settings WHERE key='voice') AS settings FROM mafia.rooms r WHERE r.code=$1")
        .bind(code).fetch_optional(pool).await.map_err(|_|())?.ok_or(())?;
    let mode: String = row.try_get("mode").map_err(|_| ())?;
    let phase: String = row.try_get("phase").map_err(|_| ())?;
    if matches!(phase.as_str(), "finished" | "cancelled") {
        return Err(());
    }
    let config: Option<Value> = row.try_get("settings").map_err(|_| ())?;
    let settings = config
        .map(serde_json::from_value::<Settings>)
        .transpose()
        .map_err(|_| ())?
        .unwrap_or_default();
    if !settings.enabled || !settings.valid() {
        return Err(());
    }
    let game = Game::restore(&mode, row.try_get("snapshot").map_err(|_| ())?).map_err(|_| ())?;
    let deadline: Option<i64> = row.try_get("deadline").map_err(|_| ())?;
    let overdue = deadline.is_some_and(|d| d <= auth::unix_now());
    let rows: Value = row.try_get("members").map_err(|_| ())?;
    let mut members = BTreeMap::new();
    for r in rows.as_array().ok_or(())? {
        let id = r["id"].as_i64().ok_or(())?;
        if r["active"] != true {
            continue;
        }
        if let Some(player) = game.players().find(|p| p.id == id && p.alive) {
            let ch = if overdue {
                0
            } else {
                channel(&mode, &phase, &game.view(id), player.alive)
            };
            members.insert(id, (ch, r["muted"] == true));
        }
    }
    Ok(Policy {
        room_id: row.try_get("id").map_err(|_| ())?,
        phase,
        members,
        settings,
    })
}

fn same_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers
        .get("origin")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| reqwest::Url::parse(s).ok())
    else {
        return false;
    };
    let Some(host) = headers.get("host").and_then(|h| h.to_str().ok()) else {
        return false;
    };
    matches!(origin.scheme(), "http" | "https")
        && origin.username().is_empty()
        && origin.password().is_none()
        && origin.host_str().is_some()
        && origin
            .origin()
            .ascii_serialization()
            .eq_ignore_ascii_case(&format!("{}://{host}", origin.scheme()))
}

pub async fn upgrade(
    State(state): State<AppState>,
    Path(code): Path<String>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if !state.rooms_enabled
        || state.pool.is_none()
        || !same_origin(&headers)
        || code.len() != 8
        || !code
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_lowercase())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.max_message_size(4096)
        .max_frame_size(4096)
        .on_upgrade(move |socket| run(socket, state, code))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Credentials {
    token: String,
}
async fn authenticate(socket: &mut WebSocket, state: &AppState) -> Option<(i64, String)> {
    let first = tokio::time::timeout(Duration::from_secs(5), socket.recv())
        .await
        .ok()??
        .ok()?;
    let Message::Text(text) = first else {
        return None;
    };
    if text.len() > 256 {
        return None;
    }
    let credentials: Credentials = serde_json::from_str(&text).ok()?;
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {}", credentials.token).parse().ok()?,
    );
    Some((state.authorize(&headers).await.ok()?, credentials.token))
}
async fn transmit(socket: &mut WebSocket, message: Message) -> Result<(), ()> {
    tokio::time::timeout(Duration::from_secs(3), socket.send(message))
        .await
        .map_err(|_| ())?
        .map_err(|_| ())
}
async fn run(mut socket: WebSocket, state: AppState, code: String) {
    let Some((owner, token)) = authenticate(&mut socket, &state).await else {
        let _ = transmit(&mut socket, Message::Close(None)).await;
        return;
    };
    let Some(pool) = state.pool.as_ref() else {
        return;
    };
    let Ok(initial) = policy(pool, &code).await else {
        let _ = transmit(&mut socket, Message::Close(None)).await;
        return;
    };
    if !initial.members.contains_key(&owner) {
        let _ = transmit(&mut socket, Message::Close(None)).await;
        return;
    }
    let Some(mut incoming) = state
        .voice
        .join(&code, owner, initial.settings.max_connections)
        .await
    else {
        let _ = transmit(
            &mut socket,
            Message::Text(
                json!({"type":"error","message":"Ovozli xona band yoki boshqa oynada ochilgan."})
                    .to_string()
                    .into(),
            ),
        )
        .await;
        let _ = transmit(&mut socket, Message::Close(None)).await;
        return;
    };
    let mut heartbeat = tokio::time::interval(Duration::from_secs(2));
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut window = Instant::now();
    let mut frames = 0;
    loop {
        tokio::select! {
            message=socket.recv()=> {
                let Some(Ok(message))=message else { break; };
                match message {
                    Message::Binary(bytes)=> {
                        if bytes.len()!=1600 { break; }
                        if window.elapsed()>=Duration::from_secs(1) { window=Instant::now(); frames=0; }
                        frames+=1; if frames>12 { break; }
                        let Ok(p)=policy(pool,&code).await else { break; };
                        if !p.members.contains_key(&owner) || auth::actor(pool,&token).await.ok()!=Some(owner) { break; }
                        state.voice.relay(&code,owner,&p,&bytes).await;
                    },
                    Message::Close(_)=>break,
                    Message::Ping(bytes)=>if transmit(&mut socket,Message::Pong(bytes)).await.is_err(){break;},
                    Message::Pong(_)=>{},
                    _=>break,
                }
            },
            packet=incoming.recv()=> {
                let Some(packet)=packet else { break; };
                let Ok(p)=policy(pool,&code).await else { break; };
                let Ok(speaker_bytes)=<&[u8;8]>::try_from(&packet[..8]) else { break; };
                let speaker=i64::from_be_bytes(*speaker_bytes);
                // Recheck at delivery: queued public/night audio cannot cross a phase boundary.
                let (Some((listen,_)),Some((speak,muted)))=(p.members.get(&owner),p.members.get(&speaker)) else {continue;};
                if *listen==0 || speak!=listen || *muted {continue;}
                if transmit(&mut socket,Message::Binary(packet.into())).await.is_err(){break;}
            },
            _=heartbeat.tick()=> {
                let Ok(p)=policy(pool,&code).await else { break; };
                let Some((ch,muted))=p.members.get(&owner) else { break; };
                if auth::actor(pool,&token).await.ok()!=Some(owner) { break; }
                if !state.owners.contains(&owner) && !crate::subscriptions::missing(pool,state.telegram_bot.as_deref(),owner).await.is_ok_and(|v|v.is_empty()) { break; }
                if sqlx::query("UPDATE mafia.room_members SET last_seen=$3 WHERE room_id=$1 AND owner=$2 AND active").bind(p.room_id).bind(owner).bind(auth::unix_now()).execute(pool).await.is_err(){break;}
                let status=json!({"type":"policy","phase":p.phase,"can_publish":*ch!=0 && !*muted,"can_listen":*ch!=0,"muted":muted,"channel":if *ch==2{"mafia"}else if *ch==1{"public"}else{"silent"},"codec":"mulaw16","frame_samples":1600});
                if transmit(&mut socket,Message::Text(status.to_string().into())).await.is_err(){break;}
            }
        }
    }
    state.voice.leave(&code, owner).await;
    let _ = transmit(&mut socket, Message::Close(None)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phase_permissions_and_origin_never_trust_a_client_role() {
        assert_eq!(
            channel("mafia", "night", &json!({"own_side":"mafia"}), true),
            2
        );
        assert_eq!(
            channel("mafia", "night", &json!({"own_side":"civilian"}), true),
            0
        );
        assert_eq!(channel("mafia", "discussion", &json!({}), false), 0);
        assert_eq!(channel("mafia", "discussion", &json!({}), true), 1);
        assert_eq!(channel("bunker", "reveal", &json!({}), true), 1);
        assert_eq!(channel("bunker", "finished", &json!({}), true), 0);
        let mut headers = HeaderMap::new();
        headers.insert("host", "localhost:8095".parse().unwrap());
        assert!(!same_origin(&headers));
        headers.insert("origin", "http://localhost:8095".parse().unwrap());
        assert!(same_origin(&headers));
        headers.insert("origin", "https://untrusted.invalid".parse().unwrap());
        assert!(!same_origin(&headers));
        headers.insert("origin", "null".parse().unwrap());
        assert!(!same_origin(&headers));
    }
    #[tokio::test]
    async fn bounded_relay_excludes_dead_muted_outsiders_and_other_rooms() {
        let hub = Hub::default();
        let _speaker = hub.join("ABCDEF12", 1, 8).await.unwrap();
        let mut listener = hub.join("ABCDEF12", 2, 8).await.unwrap();
        let mut outsider = hub.join("ABCDEF12", 3, 8).await.unwrap();
        let mut other_room = hub.join("ABCDEF13", 2, 8).await.unwrap();
        assert!(hub.join("ABCDEF12", 2, 8).await.is_none());
        assert!(hub.join("ABCDEF12", 4, 4).await.is_none());
        let mut p = Policy {
            room_id: 1,
            phase: "night".into(),
            members: BTreeMap::from([(1, (2, false)), (2, (2, false)), (3, (0, false))]),
            settings: Settings::default(),
        };
        hub.relay("ABCDEF12", 1, &p, &[255; 1600]).await;
        assert_eq!(listener.try_recv().unwrap().len(), 1608);
        assert!(outsider.try_recv().is_err());
        assert!(other_room.try_recv().is_err());
        p.members.insert(1, (2, true));
        hub.relay("ABCDEF12", 1, &p, &[255; 1600]).await;
        assert!(listener.try_recv().is_err());
        hub.leave("ABCDEF12", 2).await;
        assert!(hub.join("ABCDEF12", 2, 8).await.is_some());
    }
}
