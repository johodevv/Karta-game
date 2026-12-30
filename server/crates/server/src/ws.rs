//! WebSocket ulanishi: kirish, xabarlarni o'qish va stol aktorlariga uzatish.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{mpsc, oneshot, Notify};
use tokio::time::{timeout, Instant};

use crate::actor::{Conn, Released, TableCmd};
use crate::admin::{NewChannel, Stats, ICON_REWARD, INSTAGRAM};
use crate::app::AppState;
use crate::auth::{authenticate, Session};
use crate::friends::{parse_start, Start};
use crate::gate;
use crate::insight::LivePerson;
use crate::protocol::{ApiError, ClientMsg, ErrorCode, GameKind, Role, ServerMsg, TableMode};
use crate::registry::normalize_code;
use crate::sources::source_name;
use crate::voice::SIGNAL_MAX;

pub const MAX_MESSAGE: usize = 16 * 1024;
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
/// Mijozdan shuncha vaqt hech narsa kelmasa (pong ham) ulanish yopiladi.
const READ_TIMEOUT: Duration = Duration::from_secs(75);
const PING_EVERY: Duration = Duration::from_secs(25);
/// Bitta ulanish bir vaqtda o'tira oladigan stollar.
const MAX_TABLES_PER_CONN: usize = 4;
/// Onlayn odamlar ro'yxatida ko'pi bilan.
const PEOPLE_LIMIT: i64 = 40;

pub async fn handler(ws: WebSocketUpgrade, State(app): State<Arc<AppState>>) -> Response {
    // Server o'chyapti: ilova birozdan keyin yangi nusxaga ulanadi.
    if app.bank.is_closing() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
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

/// Vazifalar ekrani: obunalar va bugungi kundalik vazifalar.
async fn tasks_msg(app: &AppState, pid: i64) -> Result<ServerMsg, ApiError> {
    let tasks = app.bank.tasks(pid).await?;
    let (quests, quests_reset_s) = app.bank.quests(pid, now_unix()).await?;
    let icon = app.bank.icon_task(pid).await?;
    Ok(ServerMsg::Tasks { tasks, quests, quests_reset_s, icon })
}

async fn battle_msg(app: &AppState, pid: i64) -> Result<ServerMsg, ApiError> {
    Ok(ServerMsg::Battle { battle: app.social.battles.view(pid).await?.map(Box::new) })
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn text(msg: &ServerMsg) -> Message {
    Message::Text(serde_json::to_string(msg).expect("JSON").into())
}

async fn session(socket: WebSocket, app: Arc<AppState>) {
    let (mut sink, mut stream) = socket.split();
    let mut issued_token: Option<String> = None;

    // 1. Kirish: birinchi xabar `hello` bo'lishi kerak.
    let session = match timeout(HELLO_TIMEOUT, stream.next()).await {
        Ok(Some(Ok(Message::Text(t)))) => match serde_json::from_str::<ClientMsg>(&t) {
            Ok(ClientMsg::Hello { init_data, start, lang }) => {
                let auth = if init_data == "yandex:new" || init_data.starts_with("yx1:") {
                    let secret = std::env::var("YANDEX_GUEST_SECRET").unwrap_or_default();
                    let token = if init_data == "yandex:new" {
                        use rand::RngExt;
                        crate::auth::yandex_token(-rand::rng().random_range(1_000_000_000_000i64..i64::MAX), &secret)
                    } else {
                        Ok(init_data.clone())
                    };
                    token.and_then(|token| {
                        let session = crate::auth::yandex_session(&token, &secret)?;
                        issued_token = Some(token);
                        Ok(session)
                    })
                } else {
                    authenticate(&init_data, &app.auth, now_unix())
                };
                auth.map(|s| (Session { lang: lang.filter(|l| ["uz", "ru", "en"].contains(&l.as_str())), ..s }, start))
                    .map_err(|e| e.to_string())
            }
            _ => Err("birinchi xabar hello bo'lishi kerak".to_string()),
        },
        _ => Err("kirish ma'lumoti kelmadi".to_string()),
    };
    let (mut session, page_start): (Session, Option<String>) = match session {
        Ok(s) => s,
        Err(message) => {
            let _ = sink.send(text(&ApiError::new(ErrorCode::Auth, message).to_msg(None))).await;
            let _ = sink.close().await;
            return;
        }
    };
    if let Some(token) = issued_token {
        if sink.send(text(&ServerMsg::YandexSession { token })).await.is_err() {
            return;
        }
    }
    if crate::auth::is_yandex(session.player.id) {
        match app.bank.yandex_name(session.player.id).await {
            Ok(name) => {
                if let Some(ref name) = name {
                    session.player.name = name.clone();
                }
                if sink.send(text(&ServerMsg::YandexProfile { name })).await.is_err() {
                    return;
                }
            }
            Err(_) => {
                let _ = sink.close().await;
                return;
            }
        }
    }
    let mut player = session.player.clone();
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
    let start = session.start_param.as_deref().map(parse_start).unwrap_or_default();
    let page = page_start.as_deref().map(|s| parse_start(s.get(..64).unwrap_or(s))).unwrap_or_default();
    let inviter = start.inviter.or(page.inviter);
    // Tanga daftari ishlamasa ham o'yinchi kiradi: balans keyinroq keladi.
    let (wallet, new) =
        match app.bank.enter(&player, session.lang.as_deref(), session.username.as_deref(), now_unix()).await {
            Ok((w, new)) => (Some(w), new),
            Err(e) => {
                tracing::warn!(player = player.id, error = ?e, "hamyonni ochib bo'lmadi");
                (None, false)
            }
        };
    player.gold = wallet.as_ref().is_some_and(|w| w.gold_left_s > 0);
    session.player.gold = player.gold;
    let no_wallet = wallet.is_none();
    let referral = app.social.enter(&player, inviter).await;
    let admin = role(&app, player.id).await;
    conn.send(&ServerMsg::Welcome {
        player: player.clone(),
        invite: start.join,
        tour: start.tour,
        battle: start.battle || page.battle,
        wallet,
        admin,
        referral,
        new,
        web: app.web.clone(),
        voice: app.registry.voice(),
    });
    if no_wallet {
        tokio::spawn(wallet_later(Arc::clone(&app), session.clone(), conn.clone()));
    } else {
        tokio::spawn(show_battle(Arc::clone(&app), conn.clone()));
        if let Ok(ready @ 1..) = app.bank.quests_ready(player.id, now_unix()).await {
            conn.send(&ServerMsg::QuestReady { ready, new: Vec::new() });
        }
    }
    app.online.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    app.hub.add(&conn, &session.player.name);
    // Kanal a'zoligi oldindan tekshirib qo'yiladi: «Stol ochish» bosilganda Telegram javobi kutilmaydi.
    if let Ok(slot) = Arc::clone(&app.precheck).try_acquire_owned() {
        let (app, conn, asks) = (Arc::clone(&app), conn.clone(), !new);
        tokio::spawn(async move {
            // START hammadan kirishi bilan so'raladi. Oldin kirgan odam guruhda bo'lmasa qo'shilish ham darhol,
            // yangisidan esa birinchi o'yinda.
            if let Ok(missing) = gate::missing(&app, player.id).await {
                if missing.start || asks && missing.any() {
                    conn.send(&ServerMsg::must_join(missing, true));
                }
            }
            drop(slot);
        });
    }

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
        // Server yangilanyapti: stollar yangi nusxaga yozib olinyapti. Xabar bajarilmaydi va xato ham
        // aytilmaydi: ulanish hozir uziladi, ilova yo'lda qolgan yurishni yangi nusxaga qayta yuboradi.
        if app.bank.is_closing() {
            continue;
        }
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
        if let Err(e) = handle(msg, &app, &mut session, &conn, &mut joined).await {
            if !app.bank.is_closing() {
                conn.send(&e.to_msg(None));
            }
        }
    }

    for tx in joined.values() {
        let _ = tx.send(TableCmd::Disconnect { conn_id: conn.id }).await;
    }
    app.online.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    app.hub.remove(&conn);
    tracing::debug!(player = conn.player_id, "uzildi");
    drop(conn);
    drop(tx);
    writer.abort();
}

/// Kirishda daftar javob bermadi: tayyor bo'lishi bilan balans o'zi yuboriladi.
async fn wallet_later(app: Arc<AppState>, s: Session, conn: Conn) {
    let mut wait = Duration::from_secs(2);
    loop {
        tokio::time::sleep(wait).await;
        if conn.tx.is_closed() {
            return;
        }
        let got = app.bank.ensure_profile(&s.player, s.lang.as_deref(), s.username.as_deref(), now_unix()).await;
        if let Ok(wallet) = got {
            conn.send(&ServerMsg::Wallet { wallet, gift: None });
            show_battle(app, conn).await;
            return;
        }
        wait = (wait * 2).min(Duration::from_secs(30));
    }
}

/// Jang ketayotgan (yoki hozirgina tugagan) bo'lsa bosh sahifada ko'rinadi. Kirishni kutdirmaydi.
/// Jang yo'qligi ham aytiladi: yangi odamni kutib olish oynasi shu javobni kutadi.
async fn show_battle(app: Arc<AppState>, conn: Conn) {
    if crate::auth::is_yandex(conn.player_id) {
        return;
    }
    if let Ok(msg) = battle_msg(&app, conn.player_id).await {
        conn.send(&msg);
    }
}

/// Admin huquqi: egalar `ADMIN_IDS` dan, adminlar bazadan.
async fn role(app: &AppState, player: i64) -> Option<Role> {
    if app.owners.contains(&player) {
        return Some(Role::Owner);
    }
    match app.bank.is_admin(player).await {
        Ok(true) => Some(Role::Admin),
        _ => None,
    }
}

async fn need_role(app: &AppState, player: i64, owner: bool) -> Result<Role, ApiError> {
    match role(app, player).await {
        Some(Role::Owner) => Ok(Role::Owner),
        Some(Role::Admin) if !owner => Ok(Role::Admin),
        _ => Err(ApiError::new(ErrorCode::Forbidden, if owner { "faqat ega uchun" } else { "faqat adminlar uchun" })),
    }
}

/// Admin panelning to'liq holati.
async fn admin_panel(app: &AppState, pid: i64, role: Role) -> Result<ServerMsg, ApiError> {
    let mut stats: Stats = app.bank.stats().await?;
    stats.online = app.online.load(std::sync::atomic::Ordering::Relaxed);
    stats.tables = app.registry.len() as i64;
    let admins = app.bank.admins(&app.owners).await?;
    let chosen = admins.iter().find(|a| a.id == pid).and_then(|a| a.power);
    let writer = &app.social.inviter.writer;
    let today = writer.today(crate::bank::unix_secs());
    Ok(ServerMsg::Admin {
        ai_keys: if role == Role::Owner { writer.keys().await? } else { vec![] },
        ai_texts: today.as_ref().map_or(0, |t| t.count()),
        ai_sample: today.and_then(|t| t.get(crate::telegram::Lang::Uz, 0).map(str::to_string)),
        role,
        stats,
        admins,
        channels: app.bank.channels().await?,
        ai_wait_s: app.registry.ai_wait().as_secs(),
        ai_yandex_wait_s: app.bank.yandex_ai_wait().await?,
        ai_idle_s: app.social.inviter.idle().as_secs(),
        ai_power: app.registry.power_of(pid, chosen),
        ai_rooms: app.registry.ai_rooms(),
        ai_calls: app.registry.ai_calls(),
        announce: app.registry.announces(),
        voice: app.registry.voice(),
    })
}

/// `id` o'yinchisining kartochkasi (`viewer` uchun).
async fn card(
    app: &AppState,
    conn: &Conn,
    id: i64,
    viewer: i64,
    game: GameKind,
    code: String,
    seat: usize,
) -> Result<(), ApiError> {
    let name = match game {
        GameKind::Bura => "bura",
        GameKind::Durak => "durak",
    };
    let season = crate::league::season_at(now_unix()).0;
    if let Some(card) = app.bank.player_card(id, viewer, name, season).await? {
        conn.send(&ServerMsg::Card { code, seat, card: Box::new(card) });
    }
    Ok(())
}

/// O'yinchi majburiy kanallarning hammasiga a'zo bo'lmaguncha stolga o'tirmaydi.
async fn must_join(app: &AppState, pid: i64, conn: &Conn) -> Result<(), ApiError> {
    let missing = gate::missing(app, pid).await?;
    if !missing.any() {
        return Ok(());
    }
    conn.send(&ServerMsg::must_join(missing, false));
    Err(ApiError::new(ErrorCode::NotMember, "o'ynash uchun avval kanalga qo'shiling"))
}

/// Telegram javobini kutadigan ish alohida bajariladi: u sekinlashsa ham shu odamning yurishi yoki
/// stoldan chiqishi kutib turmaydi.
fn aside(app: &Arc<AppState>, conn: &Conn, work: impl Future<Output = Result<(), ApiError>> + Send + 'static) {
    let (app, conn) = (Arc::clone(app), conn.clone());
    tokio::spawn(async move {
        if let Err(e) = work.await {
            if !app.bank.is_closing() {
                conn.send(&e.to_msg(None));
            }
        }
    });
}

fn telegram_down() -> ApiError {
    ApiError::new(ErrorCode::Unavailable, "Telegram bot ulanmagan")
}

async fn join(tx: mpsc::Sender<TableCmd>, session: &Session, conn: &Conn) -> Result<(), ApiError> {
    let gone = || ApiError::new(ErrorCode::NotFound, "stol topilmadi");
    let (reply, wait) = oneshot::channel();
    tx.send(TableCmd::Join { player: session.player.clone(), conn: conn.clone(), reply }).await.map_err(|_| gone())?;
    // Tikishli stolda aktor avval bazaga yozadi, Neon uyg'onishi bir necha soniya.
    timeout(Duration::from_secs(20), wait).await.map_err(|_| gone())?.map_err(|_| gone())?.map(drop)
}

/// Bir odam bir vaqtda bitta onlayn stolda (va bitta mashqda) o'tiradi. Ketma-ket ikki stolni bossa birinchisidan
/// chiqariladi, aks holda u yerda egasiz o'rin qolib, server uning o'rniga oxirigacha sekin o'ynab turardi.
/// `false`: boshlangan o'yini bor, odam o'shanga qaytarildi.
async fn leave_others(
    practice: bool,
    target: Option<&str>,
    app: &AppState,
    session: &Session,
    conn: &Conn,
    joined: &mut HashMap<String, mpsc::Sender<TableCmd>>,
) -> Result<bool, ApiError> {
    let mut mine: HashMap<String, mpsc::Sender<TableCmd>> =
        app.registry.sitting(session.player.id).into_iter().collect();
    // Hozirgina o'tirgan stoli ro'yxatga bir zum kech tushishi mumkin.
    mine.extend(joined.iter().map(|(code, tx)| (code.clone(), tx.clone())));
    for (code, tx) in mine {
        if target == Some(code.as_str()) {
            continue;
        }
        let (reply, wait) = oneshot::channel();
        if tx.send(TableCmd::Release { player_id: session.player.id, practice, reply }).await.is_err() {
            continue;
        }
        match timeout(Duration::from_secs(10), wait).await {
            Ok(Ok(Released::Left)) => {
                joined.remove(&code);
            }
            Ok(Ok(Released::Playing)) => {
                conn.send(&ApiError::new(ErrorCode::InGame, "avval boshlangan o'yinni tugating").to_msg(None));
                join(tx.clone(), session, conn).await?;
                joined.insert(code, tx);
                return Ok(false);
            }
            _ => {}
        }
    }
    Ok(true)
}

async fn handle(
    msg: ClientMsg,
    app: &Arc<AppState>,
    session: &mut Session,
    conn: &Conn,
    joined: &mut HashMap<String, mpsc::Sender<TableCmd>>,
) -> Result<(), ApiError> {
    let yandex_table = crate::auth::is_yandex(session.player.id);
    if matches!(&msg, ClientMsg::CreateYandexTable { .. }) && !yandex_table {
        return Err(ApiError::new(ErrorCode::Forbidden, "Yandex session required"));
    }
    let pid = session.player.id;
    let table = |joined: &HashMap<String, mpsc::Sender<TableCmd>>, code: &str| {
        joined.get(code).cloned().ok_or_else(|| ApiError::new(ErrorCode::NotSeated, "avval stolga kiring"))
    };
    let closed = || ApiError::new(ErrorCode::NotFound, "stol yopilgan");
    // Yopilgan stollar (masalan, tugagan turnir o'yinlari) hisobdan chiqadi.
    joined.retain(|_, tx| !tx.is_closed());
    let tour_id = |raw: &str| {
        crate::tour::normalize_id(raw).ok_or_else(|| ApiError::new(ErrorCode::NotFound, "turnir topilmadi"))
    };
    match msg {
        ClientMsg::YandexSetName { name } => {
            if !crate::auth::is_yandex(pid) {
                return Err(ApiError::new(ErrorCode::Forbidden, "Yandex session required"));
            }
            if !joined.is_empty() {
                return Err(ApiError::new(ErrorCode::BadRequest, "Leave the table before changing your nickname"));
            }
            if !name.chars().any(char::is_alphanumeric) || name.trim().chars().count() < 2 || name.chars().count() > 24
            {
                return Err(ApiError::new(ErrorCode::BadRequest, "Nickname: 2–24 characters"));
            }
            let name = crate::auth::clean_name(&name);
            if !(2..=24).contains(&name.chars().count()) || !name.chars().any(char::is_alphanumeric) {
                return Err(ApiError::new(
                    ErrorCode::BadRequest,
                    "Nickname: 2–24 characters, including a letter or number",
                ));
            }
            app.bank.set_yandex_name(pid, &name).await?;
            session.player.name = name.clone();
            conn.send(&ServerMsg::YandexProfile { name: Some(name) });
            Ok(())
        }
        ClientMsg::Shop => {
            app.bank.ensure_player(&session.player, session.lang.as_deref(), now_unix()).await?;
            conn.send(&ServerMsg::Shop { items: app.bank.shop(pid).await?, profile: app.bank.profile(pid).await? });
            Ok(())
        }
        ClientMsg::Buy { item } => {
            let balance = app.bank.buy(pid, &item).await?;
            conn.send(&ServerMsg::Balance { balance });
            conn.send(&ServerMsg::Shop { items: app.bank.shop(pid).await?, profile: app.bank.profile(pid).await? });
            Ok(())
        }
        ClientMsg::Equip { item } => {
            conn.send(&ServerMsg::Profile { profile: app.bank.equip(pid, &item).await? });
            Ok(())
        }
        ClientMsg::Chat { code, text } => {
            if app.bank.chat_banned(pid).await? {
                return Err(ApiError::new(ErrorCode::Forbidden, "chat yopilgan"));
            }
            let Some(text) = crate::progress::clean_chat(&text) else {
                return Ok(());
            };
            let tx = table(joined, &code)?;
            tx.send(TableCmd::Chat { player_id: pid, text }).await.map_err(|_| closed())
        }
        // Stoldan endigina chiqqan odamning kechikkan suhbat xabarlari xato emas.
        ClientMsg::Voice { code, on, mic } => {
            let Some(tx) = joined.get(&code) else {
                return Ok(());
            };
            let left_s = if on && mic { app.bank.voice_ban_left(pid, now_unix() as i64).await? } else { 0 };
            if left_s > 0 {
                conn.send(&ServerMsg::VoiceBan { left_s });
            }
            // Vositachiga ruxsat faqat ovozli stolda o'tirganga beriladi.
            let voiced = on && app.registry.summary(&code).is_some_and(|s| s.settings.voice);
            if let Some(servers) = app.relay.as_ref().filter(|_| voiced).and_then(|r| r.servers()) {
                conn.send(&ServerMsg::VoiceIce { servers });
            }
            let _ = tx.send(TableCmd::Voice { conn_id: conn.id, player_id: pid, on, mic: mic && left_s == 0 }).await;
            Ok(())
        }
        ClientMsg::VoiceSignal { code, to, data } => {
            if data.len() > SIGNAL_MAX {
                return Err(ApiError::new(ErrorCode::BadRequest, "ulanish ma'lumoti juda katta"));
            }
            if let Some(tx) = joined.get(&code) {
                let _ = tx.send(TableCmd::VoiceSignal { conn_id: conn.id, to, data }).await;
            }
            Ok(())
        }
        ClientMsg::VoiceNote { code, what, on, ways } => {
            if joined.contains_key(&code) {
                let on: String = on.chars().filter(char::is_ascii_alphanumeric).take(16).collect();
                let known = |c: &char| c.is_ascii_alphanumeric() || " ,>".contains(*c);
                let ways: String = ways.chars().filter(known).take(60).collect();
                tracing::info!(table = %code, ?what, on, ways, "ovozli stol");
            }
            Ok(())
        }
        ClientMsg::VoiceTable { code, on } => {
            let tx = table(joined, &code)?;
            let s = app.registry.summary(&code).ok_or_else(closed)?.settings;
            if !app.registry.voice().allows(&crate::protocol::TableSettings { voice: on, ..s }) {
                return Err(ApiError::new(ErrorCode::Unavailable, "ovozli stol hozir yopiq"));
            }
            tx.send(TableCmd::VoiceTable { conn_id: conn.id, player_id: pid, on }).await.map_err(|_| closed())
        }
        ClientMsg::VoiceReport { code, seat } => {
            let tx = table(joined, &code)?;
            let (reply, wait) = oneshot::channel();
            tx.send(TableCmd::WhoSpoke { conn_id: conn.id, seat, reply }).await.map_err(|_| closed())?;
            let Ok(Ok(Some(target))) = timeout(Duration::from_secs(5), wait).await else {
                return Ok(());
            };
            if target != pid && app.bank.voice_report(target, pid, now_unix() as i64).await? {
                tracing::info!(player = target, "shikoyatlar sabab bir kun gapira olmaydi");
                app.hub.send(target, &ServerMsg::VoiceBan { left_s: crate::voice::BAN });
                let _ = tx.send(TableCmd::Silence { player_id: target }).await;
            }
            conn.send(&ServerMsg::VoiceReported);
            Ok(())
        }
        ClientMsg::AdminVoice { mode } => {
            let r = need_role(app, pid, true).await?;
            app.bank.set_voice_mode(mode).await?;
            app.registry.set_voice(mode);
            tracing::info!(by = pid, ?mode, "ovozli stol sozlamasi o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminChatBan { player, banned } => {
            need_role(app, pid, false).await?;
            app.bank.set_chat_ban(player, banned).await?;
            Ok(())
        }
        ClientMsg::Tours => {
            conn.send(&ServerMsg::Tours { tours: app.tours.list(pid).await? });
            Ok(())
        }
        ClientMsg::Tour { id } => {
            conn.send(&ServerMsg::Tour { tour: app.tours.get(tour_id(&id)?).await? });
            Ok(())
        }
        ClientMsg::CreateTour { req } => {
            if req.official {
                need_role(app, pid, false).await?;
            }
            if req.fee > 0 {
                app.bank.ensure_player(&session.player, session.lang.as_deref(), now_unix()).await?;
            }
            let tour = app.tours.create(session.player.clone(), session.lang.clone(), req).await?;
            conn.send(&ServerMsg::Tour { tour });
            Ok(())
        }
        ClientMsg::JoinTour { id } => {
            must_join(app, pid, conn).await?;
            app.bank.ensure_player(&session.player, session.lang.as_deref(), now_unix()).await?;
            let tour = app.tours.join(session.player.clone(), session.lang.clone(), tour_id(&id)?).await?;
            conn.send(&ServerMsg::Tour { tour });
            Ok(())
        }
        ClientMsg::LeaveTour { id } => {
            conn.send(&ServerMsg::Tour { tour: app.tours.leave(pid, tour_id(&id)?).await? });
            Ok(())
        }
        ClientMsg::StartTour { id } => {
            let admin = role(app, pid).await.is_some();
            conn.send(&ServerMsg::Tour { tour: app.tours.start_now(pid, admin, tour_id(&id)?).await? });
            Ok(())
        }
        ClientMsg::CancelTour { id } => {
            let admin = role(app, pid).await.is_some();
            conn.send(&ServerMsg::Tour { tour: app.tours.cancel(pid, admin, tour_id(&id)?).await? });
            Ok(())
        }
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
            // Oltin a'zolik o'yin paytida berilgan bo'lsa, keyingi stolda ramka darhol ko'rinadi.
            session.player.gold = wallet.gold_left_s > 0;
            conn.send(&ServerMsg::Wallet { wallet, gift: None });
            Ok(())
        }
        ClientMsg::League { game } => {
            let name = if game == crate::protocol::GameKind::Bura { "bura" } else { "durak" };
            let (season, ends_in_s) = crate::league::season_at(now_unix());
            let me = app.bank.my_rating(pid, name, season).await?;
            let top = app.bank.leaderboard(name, season, 50).await?;
            conn.send(&ServerMsg::League { game, season, ends_in_s, leagues: crate::league::leagues(), me, top });
            Ok(())
        }
        ClientMsg::Tasks => {
            conn.send(&tasks_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::ClaimQuest { id } => {
            if let Some((reward, balance)) = app.bank.claim_quest(pid, &id, now_unix()).await? {
                conn.send(&ServerMsg::QuestDone { id, reward, balance });
            }
            conn.send(&tasks_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::IconAdded => {
            app.bank.ensure_player(&session.player, session.lang.as_deref(), now_unix()).await?;
            if let Some(balance) = app.bank.claim_icon(pid).await? {
                conn.send(&ServerMsg::TaskDone { id: 0, reward: ICON_REWARD, balance });
            }
            conn.send(&tasks_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::CheckJoin => {
            // «Qo'shildim»: eslab qolingani emas, Telegram'ning hozirgi javobi.
            app.gate.forget(pid);
            let missing = gate::missing(app, pid).await?;
            conn.send(&if missing.any() { ServerMsg::must_join(missing, true) } else { ServerMsg::JoinOk });
            Ok(())
        }
        ClientMsg::CheckTask { id } => {
            let ch = app
                .bank
                .channel(id)
                .await?
                .filter(|c| c.active)
                .ok_or_else(|| ApiError::new(ErrorCode::NotFound, "vazifa topilmadi"))?;
            // Instagram sahifasini ochganini faqat ilova biladi: Telegram'dan so'raladigan narsa yo'q.
            if ch.kind != INSTAGRAM {
                let tg = app.telegram.as_ref().ok_or_else(telegram_down)?;
                let member = tg.is_member(ch.chat_id, pid).await.map_err(|e| {
                    tracing::warn!(error = %e, channel = ch.id, "obunani tekshirib bo'lmadi");
                    ApiError::new(ErrorCode::Unavailable, "obunani tekshirib bo'lmadi")
                })?;
                if !member {
                    return Err(ApiError::new(ErrorCode::NotMember, "obuna topilmadi"));
                }
            }
            if let Some(balance) = app.bank.claim_task(&ch, pid).await? {
                conn.send(&ServerMsg::TaskDone { id, reward: ch.reward, balance });
            }
            conn.send(&tasks_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::Admin => {
            let r = need_role(app, pid, false).await?;
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminLive => {
            need_role(app, pid, false).await?;
            let seated = app.registry.seated();
            let free = app.hub.people().into_iter().filter(|(id, _)| !seated.contains(id));
            let free = free.take(100).map(|(id, name)| LivePerson { id, name }).collect();
            conn.send(&ServerMsg::Live { tables: app.registry.live(), free });
            Ok(())
        }
        ClientMsg::AdminInsight => {
            need_role(app, pid, false).await?;
            conn.send(&ServerMsg::Insight { insight: app.bank.insight().await?, members: app.gate.census() });
            Ok(())
        }
        ClientMsg::AdminFind { query } => {
            need_role(app, pid, false).await?;
            let players = app.bank.find_players(&query.chars().take(64).collect::<String>()).await?;
            conn.send(&ServerMsg::Players { players });
            Ok(())
        }
        ClientMsg::AdminGift { player, amount, nonce } => {
            need_role(app, pid, true).await?;
            if !(1..=crate::bank::MAX_GIFT).contains(&amount) {
                return Err(ApiError::new(ErrorCode::BadRequest, "1 dan 1 000 000 000 gacha"));
            }
            let nonce: String = nonce.chars().filter(char::is_ascii_alphanumeric).take(32).collect();
            if nonce.len() < 8 {
                return Err(ApiError::new(ErrorCode::BadRequest, "nonce kerak"));
            }
            let key = format!("gift:{pid}:{nonce}");
            let not_found = || ApiError::new(ErrorCode::NotFound, "o'yinchi topilmadi: u avval botni ochishi kerak");
            // Faqat botni ochgan (hamyoni bor) o'yinchiga: ID qidiruvi aniq o'sha odamni topadi.
            if !app.bank.find_players(&player.to_string()).await?.iter().any(|p| p.id == player) {
                return Err(not_found());
            }
            let balance = match app.bank.grant(&key, "gift", player, amount, None).await {
                Ok(Some(b)) => b,
                // Shu bosish allaqachon bajarilgan: ikkinchi marta berilmaydi.
                Ok(None) => return Err(ApiError::new(ErrorCode::Duplicate, "bu tanga allaqachon berilgan")),
                Err(crate::bank::BankError::Funds) => return Err(not_found()),
                Err(e) => return Err(e.into()),
            };
            tracing::info!(by = pid, player, amount, "ega tanga berdi");
            app.hub.send(player, &ServerMsg::Balance { balance });
            conn.send(&ServerMsg::Gifted { player, amount, balance });
            Ok(())
        }
        ClientMsg::AdminAiYandexWait { seconds } => {
            let r = need_role(app, pid, true).await?;
            if seconds != 0 && !(5..=600).contains(&seconds) {
                return Err(ApiError::new(ErrorCode::BadRequest, "5–600 seconds, or 0"));
            }
            app.bank.set_yandex_ai_wait(seconds).await?;
            app.registry.set_yandex_ai_wait(Duration::from_secs(seconds));
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiWait { seconds } => {
            let r = need_role(app, pid, true).await?;
            if seconds != 0 && !(5..=600).contains(&seconds) {
                return Err(ApiError::new(ErrorCode::BadRequest, "5 dan 600 soniyagacha, yoki 0"));
            }
            app.bank.set_ai_wait(seconds).await?;
            app.registry.set_ai_wait(Duration::from_secs(seconds));
            tracing::info!(by = pid, seconds, "AI kirish vaqti o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiKeyAdd { key } => {
            let r = need_role(app, pid, true).await?;
            app.social.inviter.writer.add_key(&key, pid).await?;
            tracing::info!(by = pid, "AI kaliti qo'shildi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiKeyRemove { id } => {
            let r = need_role(app, pid, true).await?;
            app.social.inviter.writer.remove_key(id).await?;
            tracing::info!(by = pid, id, "AI kaliti o'chirildi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiIdle { seconds } => {
            let r = need_role(app, pid, true).await?;
            if !(5..=600).contains(&seconds) {
                return Err(ApiError::new(ErrorCode::BadRequest, "5 dan 600 soniyagacha"));
            }
            app.bank.set_ai_idle(seconds).await?;
            app.social.inviter.set_idle(Duration::from_secs(seconds));
            tracing::info!(by = pid, seconds, "AI chaqirish vaqti o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiPower { power } => {
            // Har admin faqat o'z nomidan o'ynaydigan AI kuchini tanlaydi.
            let r = need_role(app, pid, false).await?;
            app.bank.set_ai_power(pid, power).await?;
            tracing::info!(by = pid, ?power, "AI kuchi o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiRooms { on } => {
            let r = need_role(app, pid, true).await?;
            app.bank.set_ai_rooms(on).await?;
            app.registry.set_ai_rooms(on);
            app.registry.tend_rooms().await;
            tracing::info!(by = pid, on, "AI o'zi stol ochishi o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiCalls { on } => {
            let r = need_role(app, pid, true).await?;
            app.bank.set_ai_calls(on).await?;
            app.registry.set_ai_calls(on);
            tracing::info!(by = pid, on, "AI chaqiruvlari o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAnnounce { on } => {
            let r = need_role(app, pid, true).await?;
            app.bank.set_announce(on).await?;
            app.registry.set_announces(on);
            tracing::info!(by = pid, on, "stollarni e'lon qilish o'zgardi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAiFace { on } => {
            let r = need_role(app, pid, false).await?;
            app.bank.set_ai_face(pid, on).await?;
            app.registry.faces_changed().await?;
            tracing::info!(player = pid, on, "AI raqib shu admin nomidan");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAdd { player } => {
            let r = need_role(app, pid, true).await?;
            app.bank.add_admin(player, pid).await.map_err(|e| match e {
                crate::bank::BankError::NotFound => {
                    ApiError::new(ErrorCode::NotFound, "o'yinchi topilmadi: u avval botni ochishi kerak")
                }
                e => e.into(),
            })?;
            tracing::info!(by = pid, player, "admin qo'shildi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminRemove { player } => {
            let r = need_role(app, pid, true).await?;
            if app.owners.contains(&player) {
                return Err(ApiError::new(ErrorCode::BadRequest, "egani o'chirib bo'lmaydi: u ADMIN_IDS da"));
            }
            app.bank.remove_admin(player).await?;
            app.registry.faces_changed().await?;
            tracing::info!(by = pid, player, "admin o'chirildi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminAddChannel { chat, reward } => {
            let r = need_role(app, pid, false).await?;
            if !(0..=crate::admin::MAX_REWARD).contains(&reward) {
                return Err(ApiError::new(ErrorCode::BadRequest, "mukofot 0 dan 100 000 gacha"));
            }
            let tg = app.telegram.as_ref().ok_or_else(telegram_down)?;
            let new = tg.verify_channel(&chat, reward).await.map_err(|m| ApiError::new(ErrorCode::BadRequest, m))?;
            let ch = app.bank.add_channel(&new, pid).await?;
            tracing::info!(by = pid, channel = ch.id, title = %ch.title, "kanal qo'shildi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminSetChannel { id, active, reward, required } => {
            let r = need_role(app, pid, false).await?;
            app.bank.set_channel(id, active, reward, required).await?;
            if required == Some(true) {
                // Yangi majburiy kanal: hamma qaytadan tekshiriladi.
                app.gate.reset();
            }
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminSetInstagram { name, reward } => {
            let r = need_role(app, pid, false).await?;
            if !(0..=crate::admin::MAX_REWARD).contains(&reward) {
                return Err(ApiError::new(ErrorCode::BadRequest, "mukofot 0 dan 100 000 gacha"));
            }
            let page = NewChannel::instagram(&name, reward)
                .ok_or_else(|| ApiError::new(ErrorCode::BadRequest, "Instagram nomi noto'g'ri. Masalan: kartaxona"))?;
            app.bank.add_channel(&page, pid).await?;
            tracing::info!(by = pid, link = %page.link, reward, "Instagram sahifasi saqlandi");
            conn.send(&admin_panel(app, pid, r).await?);
            Ok(())
        }
        ClientMsg::AdminSources => {
            need_role(app, pid, false).await?;
            conn.send(&ServerMsg::Sources { sources: app.bank.sources().await? });
            Ok(())
        }
        ClientMsg::AdminAddSource { name } => {
            need_role(app, pid, false).await?;
            let name = source_name(&name).ok_or_else(|| ApiError::new(ErrorCode::BadRequest, "kanal nomini yozing"))?;
            app.bank.add_source(&name, pid).await?;
            tracing::info!(by = pid, %name, "reklama havolasi olindi");
            conn.send(&ServerMsg::Sources { sources: app.bank.sources().await? });
            Ok(())
        }
        ClientMsg::AdminRemoveSource { id } => {
            need_role(app, pid, false).await?;
            app.bank.remove_source(id).await?;
            tracing::info!(by = pid, id, "reklama havolasi o'chirildi");
            conn.send(&ServerMsg::Sources { sources: app.bank.sources().await? });
            Ok(())
        }
        ClientMsg::History => {
            let entries = app.bank.history(pid, 30).await?;
            conn.send(&ServerMsg::History { entries });
            Ok(())
        }
        ClientMsg::ShareInvite { title, text, button, code, tour, battle, pic } => {
            let gone = || ApiError::new(ErrorCode::NotFound, "stol yoki turnir topilmadi");
            // Har bir taklif meni ham aytadi: kelgan yangi o'yinchi uchun mukofot shundan.
            let mut link = Start { inviter: Some(pid), battle, ..Start::default() };
            if let Some(code) = code {
                let live = normalize_code(&code).filter(|c| app.registry.stage(c).is_some());
                link.join = Some(live.ok_or_else(gone)?);
            } else if let Some(tour) = tour {
                link.tour = Some(crate::tour::normalize_id(&tour).ok_or_else(gone)?);
            }
            let clip = |s: &str, n: usize| s.trim().chars().take(n).collect::<String>();
            let (title, text, button) = (clip(&title, 64), clip(&text, 800), clip(&button, 40));
            if title.is_empty() || text.is_empty() || button.is_empty() {
                return Err(ApiError::new(ErrorCode::BadRequest, "taklif matni bo'sh"));
            }
            let Some(tg) = app.telegram.clone() else {
                conn.send(&ServerMsg::ShareReady { id: None });
                return Ok(());
            };
            let me = conn.clone();
            aside(app, conn, async move {
                let pic = pic.as_deref().filter(|p| crate::telegram::SHARE_PICS.contains(p));
                let invite = crate::telegram::Invite { title: &title, text: &text, button: &button, link: &link, pic };
                let id = tg.prepare_invite(pid, &invite).await;
                if let Err(e) = &id {
                    tracing::warn!(error = %e, "taklif xabari tayyorlanmadi");
                }
                me.send(&ServerMsg::ShareReady { id: id.ok() });
                Ok(())
            });
            Ok(())
        }
        ClientMsg::Battle => {
            conn.send(&battle_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::BattleJoin { region } => {
            app.bank.ensure_player(&session.player, session.lang.as_deref(), now_unix()).await?;
            app.social.battles.join(pid, &region).await?;
            conn.send(&battle_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::AdminBattleStart { days, top_prize, all_prize } => {
            need_role(app, pid, true).await?;
            app.social.battles.start(pid, days, top_prize, all_prize).await?;
            conn.send(&battle_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::AdminBattleStop => {
            need_role(app, pid, true).await?;
            app.social.battles.cancel(pid).await?;
            conn.send(&battle_msg(app, pid).await?);
            Ok(())
        }
        ClientMsg::Friends => {
            let mut view = app.bank.friends(pid, now_unix()).await?;
            for f in &mut view.list {
                f.online = f.me || app.hub.is_online(f.who.id);
            }
            conn.send(&ServerMsg::Friends { view: Box::new(view) });
            Ok(())
        }
        ClientMsg::People => {
            let mut ids = app.hub.ids();
            ids.retain(|id| *id != pid);
            let mut list = app.bank.people(&ids, PEOPLE_LIMIT, now_unix()).await?;
            let playing = app.registry.playing();
            for p in &mut list {
                p.busy = playing.contains(&p.who.id);
            }
            list.sort_by_key(|p| p.busy);
            conn.send(&ServerMsg::People { list });
            Ok(())
        }
        ClientMsg::CallFriend { player, code } => {
            // Faqat o'zim o'tirgan, hali boshlanmagan stolga.
            let seat = table(joined, &code)?.clone();
            let (registry, bank) = (Arc::clone(&app.registry), app.bank.clone());
            let summary = app.registry.summary(&code).ok_or_else(closed)?;
            let (social, from, me) = (Arc::clone(&app.social), session.player.clone(), conn.clone());
            let busy = app.registry.playing().contains(&player);
            aside(app, conn, async move {
                let mut how = social.call(&from, player, &summary, busy).await?;
                let wait = registry.ai_comes();
                let face = match bank.ai_faces().await {
                    // Ovozli stolda faqat odam o'tiradi.
                    Ok(faces) if !wait.is_zero() && !summary.settings.voice => {
                        let stake = i64::from(summary.settings.stake);
                        faces.into_iter().find(|f| f.id == player && f.balance >= stake)
                    }
                    _ => None,
                };
                // «AI mening nomimdan o'ynasin»ni yoqqan adminni chaqirishdi: o'zi kelmasa o'rniga AI o'tiradi.
                let online = how == "online";
                if face.is_some() && !online {
                    how = "ai";
                }
                me.send(&ServerMsg::Called { player, how });
                if let Some(face) = face {
                    tokio::time::sleep(wait.min(Duration::from_secs(if online { 10 } else { 2 }))).await;
                    let _ = seat.send(TableCmd::StandIn { face }).await;
                }
                Ok(())
            });
            Ok(())
        }
        ClientMsg::SetCalls { on } => {
            app.bank.set_calls(pid, on).await?;
            app.social.inviter.allow(pid, on);
            Ok(())
        }
        ClientMsg::Card { code, seat } => {
            let tx = table(joined, &code)?;
            let (reply, wait) = oneshot::channel();
            tx.send(TableCmd::WhoIs { seat, reply }).await.map_err(|_| closed())?;
            let Ok(Ok(Some(id))) = timeout(Duration::from_secs(5), wait).await else {
                return Ok(());
            };
            let game = app.registry.summary(&code).ok_or_else(closed)?.settings.game;
            card(app, conn, id, pid, game, code, seat).await
        }
        ClientMsg::Me { game } => card(app, conn, pid, pid, game, String::new(), 0).await,
        ClientMsg::OpenTables => {
            conn.send(&ServerMsg::Tables { tables: app.registry.open_tables(50), online: app.hub.players() });
            Ok(())
        }
        ClientMsg::CreateTable { settings } | ClientMsg::CreateYandexTable { settings } => {
            if yandex_table && app.bank.yandex_name(pid).await?.is_none() {
                return Err(ApiError::new(ErrorCode::BadRequest, "Choose a nickname first"));
            }
            // Egasining qarori: onlayn stol (do'stlar yoki ochiq) faqat tikish bilan ochiladi,
            // bot bilan mashq tekin.
            if settings.mode != TableMode::Bot && settings.stake == 0 {
                return Err(ApiError::new(ErrorCode::BadRequest, "onlayn stol tikish bilan ochiladi"));
            }
            if !app.registry.voice().allows(&settings) {
                return Err(ApiError::new(ErrorCode::Unavailable, "ovozli stol hozir yopiq"));
            }
            must_join(app, pid, conn).await?;
            if !leave_others(settings.mode == TableMode::Bot, None, app, session, conn, joined).await? {
                return Ok(());
            }
            if joined.len() >= MAX_TABLES_PER_CONN {
                return Err(ApiError::new(ErrorCode::Limit, "bir vaqtda 4 tadan ortiq stol bo'lmaydi"));
            }
            let (code, tx) = app.registry.create_for_platform(settings, &session.player, yandex_table)?;
            join(tx.clone(), session, conn).await?;
            joined.insert(code, tx);
            Ok(())
        }
        ClientMsg::JoinTable { code } => {
            if yandex_table && app.bank.yandex_name(pid).await?.is_none() {
                return Err(ApiError::new(ErrorCode::BadRequest, "Choose a nickname first"));
            }
            let code = normalize_code(&code).ok_or_else(|| ApiError::new(ErrorCode::NotFound, "kod noto'g'ri"))?;
            let tx =
                app.registry.find(&code).await.ok_or_else(|| ApiError::new(ErrorCode::NotFound, "stol topilmadi"))?;
            // Yangi o'rin olishda tekshiriladi; boshlangan o'yinga qaytish to'xtatilmaydi.
            if !joined.contains_key(&code) && app.registry.stage(&code) == Some(crate::protocol::Stage::Waiting) {
                must_join(app, pid, conn).await?;
                let link = app.registry.summary(&code).and_then(|s| s.group).map(|g| g.link).filter(|l| l.private());
                if let Some(link) = link {
                    if !app.social.group_tables.admits(&link, pid).await {
                        let m = format!("bu stol yana {} soniya faqat guruh a'zolari uchun", link.left().max(1));
                        return Err(ApiError::new(ErrorCode::GroupOnly, m));
                    }
                }
            }
            // Yangi o'rin: o'zining stoliga qaytayotgan yoki to'la stolni bosgan odam boshqa stolidan chiqarilmaydi.
            let seat = |s: &crate::protocol::TableSummary| s.who.iter().flatten().any(|w| w.id == Some(pid) && !w.left);
            let table = app.registry.summary(&code);
            if !joined.contains_key(&code)
                && table.is_some_and(|s| {
                    !seat(&s)
                        && !s.tour
                        && s.stage == crate::protocol::Stage::Waiting
                        && s.who.iter().flatten().filter(|w| w.id.is_some()).count() < s.settings.players
                })
                && !leave_others(false, Some(&code), app, session, conn, joined).await?
            {
                return Ok(());
            }
            if !joined.contains_key(&code) && joined.len() >= MAX_TABLES_PER_CONN {
                return Err(ApiError::new(ErrorCode::Limit, "bir vaqtda 4 tadan ortiq stol bo'lmaydi"));
            }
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
            // «Yana o'ynash»: bitta stolda uzoq o'ynagan odam ham tekshiriladi.
            if app.registry.stage(&code) == Some(crate::protocol::Stage::Finished) {
                must_join(app, pid, conn).await?;
            }
            tx.send(TableCmd::Ready { conn_id: conn.id, player_id: pid }).await.map_err(|_| closed())
        }
        ClientMsg::AllowAi { practice: true, .. } => Ok(()),
        ClientMsg::AllowAi { code, on, .. } => {
            let tx = table(joined, &code)?;
            tx.send(TableCmd::AllowAi { conn_id: conn.id, player_id: pid, on }).await.map_err(|_| closed())
        }
        ClientMsg::MoveSeat { code, seat } => {
            let tx = table(joined, &code)?;
            tx.send(TableCmd::MoveSeat { conn_id: conn.id, player_id: pid, seat }).await.map_err(|_| closed())
        }
        ClientMsg::Leave { code } => {
            // Aloqasi uzilib qayta ulangan odam ham chiqa oladi. Stol yo'q bo'lsa u chiqib bo'lgan.
            let tx = match joined.remove(&code) {
                Some(tx) => Some(tx),
                None => app.registry.find(&code).await,
            };
            let sent = match tx {
                Some(tx) => tx.send(TableCmd::Leave { conn_id: conn.id, player_id: pid }).await.is_ok(),
                None => false,
            };
            if !sent {
                conn.send(&ServerMsg::Left { code });
            }
            Ok(())
        }
    }
}
