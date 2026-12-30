//! Har bir stol alohida tokio vazifasida yashaydi va buyruqlarni navbat
//! bilan bajaradi. Shu sababli bitta stolda poyga holati bo'lmaydi.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch, Notify};
use tokio::time::{sleep, sleep_until, Instant};

use crate::admin::GameRecord;
use crate::auth::PlayerInfo;
use crate::bank::{unix_secs, Ai, Bank, BankError, Pot};
use crate::handover::SavedTable;
use crate::protocol::{ApiError, ErrorCode, GameMove, ServerMsg, Stage, TableMode, TableSummary};
use crate::registry::Registry;
use crate::social::{Finished, Social};
use crate::table::{Face, Settlement, TableState};
use crate::voice::Room;

/// Hech kim ulanmagan stol shuncha vaqtdan keyin yopiladi.
pub const IDLE_CLOSE: Duration = Duration::from_secs(600);
/// Mashqda yoki kutish xonasida shuncha vaqt hech narsa bosilmasa stol yopiladi.
const QUIET_CLOSE: Duration = Duration::from_secs(30 * 60);
/// O'yini tugagan stol tezroq: qayta kirib natijani ko'rishga yetadi, ro'yxatlarda esa osilib qolmaydi.
const DONE_CLOSE: Duration = Duration::from_secs(60);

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

/// `TableCmd::Release` javobi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Released {
    Left,
    /// Boshlangan onlayn o'yini bor.
    Playing,
    /// Bu stolda emas yoki joyi qoladi (turnir, kutib turib mashq qilish).
    Kept,
}

pub enum TableCmd {
    Join {
        player: PlayerInfo,
        conn: Conn,
        reply: oneshot::Sender<Result<usize, ApiError>>,
    },
    Action {
        conn_id: u64,
        player_id: i64,
        rev: u64,
        req: u64,
        mv: GameMove,
    },
    Ready {
        conn_id: u64,
        player_id: i64,
    },
    Leave {
        conn_id: u64,
        player_id: i64,
    },
    /// Odam boshqa stolga o'tyapti: bu yerdagi o'rni bo'shasin (`practice`: mashq stoliga o'tyapti).
    Release {
        player_id: i64,
        practice: bool,
        reply: oneshot::Sender<Released>,
    },
    MoveSeat {
        conn_id: u64,
        player_id: i64,
        seat: usize,
    },
    /// Ovozli suhbat: kirish, chiqish, mikrofon.
    Voice {
        conn_id: u64,
        player_id: i64,
        on: bool,
        mic: bool,
    },
    VoiceSignal {
        conn_id: u64,
        to: u64,
        data: String,
    },
    VoiceTable {
        conn_id: u64,
        player_id: i64,
        on: bool,
    },
    /// O'rindagi odam shu stolda gapirganmi (shikoyat uchun): uning raqami.
    WhoSpoke {
        conn_id: u64,
        seat: usize,
        reply: oneshot::Sender<Option<i64>>,
    },
    /// Shikoyatlar yetarli bo'ldi: mikrofoni o'chadi.
    Silence {
        player_id: i64,
    },
    AllowAi {
        conn_id: u64,
        player_id: i64,
        on: bool,
    },
    /// Chaqirilgan admin kelmadi: o'rniga uning nomidan AI o'tiradi.
    StandIn {
        face: Face,
    },
    /// AI ochgan stol kerak emas: hali hech kim kirmagan bo'lsa yopiladi.
    CloseRoom,
    Disconnect {
        conn_id: u64,
    },
    Chat {
        player_id: i64,
        text: String,
    },
    /// O'rindagi odam kim (kartochkasi uchun). Bot yoki bo'sh o'rinda `None`.
    WhoIs {
        seat: usize,
        reply: oneshot::Sender<Option<i64>>,
    },
    /// Server yangilanyapti: stol holati yozib olinadi va aktor jim to'xtaydi. Tikishlar muzlagancha
    /// qoladi, o'yinni yangi nusxa davom ettiradi. `None`: bu stol yozilmaydi (turnir o'yini).
    Freeze {
        reply: oneshot::Sender<Option<SavedTable>>,
    },
}

/// Stol aktoriga kerakli xizmatlar.
pub struct Deps {
    pub registry: Arc<Registry>,
    pub bank: Bank,
    pub social: Arc<Social>,
    /// Turnir o'yini natijasi qayerga yuboriladi.
    pub reports: Option<mpsc::Sender<MatchReport>>,
}

/// Turnir o'yini natijasi turnir xizmatiga yuboriladi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchReport {
    pub tour: String,
    pub round: usize,
    pub idx: usize,
    /// `None`: durang, o'yin qaytadan o'ynaladi.
    pub winner: Option<i64>,
    pub code: String,
    /// Raqib kelmadi.
    pub walkover: bool,
}

struct Actor {
    registry: Arc<Registry>,
    state: TableState,
    conns: Vec<Conn>,
    summary: watch::Sender<TableSummary>,
    bank: Bank,
    social: Arc<Social>,
    reports: Option<mpsc::Sender<MatchReport>>,
    /// Turnir o'yini natijasi yuborildimi.
    reported: bool,
    /// Chat: o'yinchining oxirgi xabari vaqti.
    chat_at: std::collections::HashMap<i64, Instant>,
    voice: Room,
}

/// Bank so'rovini bir necha marta urinish (baza bir zum uzilib qolsa).
async fn retry<T, F, Fut>(what: &str, mut op: F) -> Option<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, BankError>>,
{
    for attempt in 1..=3u64 {
        match op().await {
            Ok(v) => return Some(v),
            Err(e) => {
                tracing::warn!(what, attempt, error = ?e, "tanga daftari so'rovi bajarilmadi");
                if attempt < 3 {
                    sleep(Duration::from_millis(400 * attempt)).await;
                }
            }
        }
    }
    None
}

impl Actor {
    fn stake(&self) -> i64 {
        i64::from(self.state.settings().stake)
    }

    fn pot(&self, round: u32) -> Pot {
        Pot { table_uid: self.state.uid().to_string(), round, code: self.state.code().to_string() }
    }

    fn send_balance(&self, player_id: i64, balance: i64) {
        for c in self.conns.iter().filter(|c| c.player_id == player_id) {
            c.send(&ServerMsg::Balance { balance });
        }
    }

    /// Tugagan o'yinni statistikaga yozish.
    async fn record(&self, commission: i64, ai_profit: i64) {
        let (who, won) = self.state.names();
        let s = self.state.settings();
        let name = |v: serde_json::Value| v.as_str().unwrap_or("?").to_string();
        let g = GameRecord {
            code: self.state.code().to_string(),
            game: name(serde_json::to_value(s.game).unwrap_or_default()),
            mode: name(serde_json::to_value(s.mode).unwrap_or_default()),
            stake: i64::from(s.stake),
            players: s.players as i32,
            humans: self.state.humans() as i32,
            commission,
            ai: self.state.ai_seats(),
            ai_profit,
            who,
            won,
        };
        if let Err(e) = self.bank.record_game(&g).await {
            tracing::warn!(error = ?e, "o'yin statistikasi yozilmadi");
        }
    }

    /// AI bilan o'yin: oxirigacha o'ynaganlarning natijasi keyingi safar AI kuchini belgilaydi.
    async fn learn(&self) {
        if self.state.ai_seats() == 0 {
            return;
        }
        let stayed = self.state.played_through();
        let met: Vec<(i64, bool)> = self.state.outcome().into_iter().filter(|o| stayed.contains(&o.0)).collect();
        let s = self.state.settings();
        if let Err(e) = self.bank.ai_met(self.state.ai_power(), s.game, s.players, &met).await {
            tracing::warn!(error = ?e, "o'yinchi kuchi yozilmadi");
        }
    }

    /// Tugagan o'yin uchun tajriba: faqat odamlar bilan o'yinda (bot bilan o'yin bermaydi).
    async fn give_xp(&self) {
        let outcome = self.state.outcome();
        let with_humans = self.state.humans() > 1;
        for (pid, won) in outcome {
            let xp = crate::progress::game_xp(won, with_humans, self.stake());
            if xp == 0 {
                continue;
            }
            match self.bank.add_xp(pid, xp).await {
                Ok(gain) => {
                    for c in self.conns.iter().filter(|c| c.player_id == pid) {
                        c.send(&ServerMsg::Xp { gain: gain.clone() });
                        if let Some(b) = gain.balance {
                            c.send(&ServerMsg::Balance { balance: b });
                        }
                    }
                }
                Err(e) => tracing::warn!(error = ?e, "tajriba yozilmadi"),
            }
        }
    }

    /// Tugagan o'yinni kundalik vazifalar hisobiga qo'shish.
    async fn count_quests(&self) {
        let bura = self.state.settings().game == crate::protocol::GameKind::Bura;
        let online = self.state.humans() > 1;
        let now = unix_secs();
        for (pid, won) in self.state.outcome() {
            let g = crate::quests::GameDone { bura, won, online };
            let new = match self.bank.quest_game(pid, g, now).await {
                Ok(new) => new,
                Err(e) => {
                    tracing::warn!(error = ?e, "kundalik vazifa yozilmadi");
                    continue;
                }
            };
            if new.is_empty() {
                continue;
            }
            let ready = self.bank.quests_ready(pid, now).await.unwrap_or(new.len());
            for c in self.conns.iter().filter(|c| c.player_id == pid) {
                c.send(&ServerMsg::QuestReady { ready, new: new.clone() });
            }
        }
    }

    /// O'yin tugadi: statistika, tajriba, kundalik vazifalar, do'stlar hisobi va taklif mukofoti.
    /// O'yinchilar natijani bungacha ko'rib bo'lgan: baza sekinlashsa ham ekran kutmaydi.
    async fn after_game(&self, (commission, ai_profit): (i64, i64)) {
        self.record(commission, ai_profit).await;
        self.learn().await;
        self.give_xp().await;
        self.count_quests().await;
        self.social
            .game_over(&Finished {
                code: self.state.code().to_string(),
                outcome: self.state.outcome(),
                ai_lost: self.state.ai_lost(),
                played: self.state.played_through(),
                private: self.state.settings().mode == TableMode::Friends,
            })
            .await;
    }

    /// Turnir o'yini tugadi: natija turnir xizmatiga.
    async fn report(&mut self, s: &Settlement) {
        let Some(t) = self.state.tour().cloned() else {
            return;
        };
        self.reported = true;
        let winner = (s.winners.len() == 1).then(|| s.winners[0]);
        let r = MatchReport {
            tour: t.tour,
            round: t.round,
            idx: t.idx,
            winner,
            code: self.state.code().to_string(),
            walkover: self.state.walkover(),
        };
        tracing::info!(table = %r.code, tour = %r.tour, round = r.round, idx = r.idx, winner = ?r.winner, "turnir o'yini tugadi");
        if let Some(tx) = &self.reports {
            if tx.send(r).await.is_err() {
                tracing::error!("turnir xizmati yopilgan");
            }
        }
    }

    /// O'yin tugadi: bankni taqsimlab, natijani stolga yozish. Qaytadi: komissiya va AI natijasi.
    async fn settle(&mut self, s: Settlement) -> (i64, i64) {
        if self.state.tour().is_some() {
            self.report(&s).await;
            return (0, 0);
        }
        if self.stake() == 0 {
            return (0, 0);
        }
        let pot = self.pot(s.round);
        let bank = self.bank.clone();
        let shares: Vec<(i64, u32)> = if s.weights.len() == s.winners.len() && !s.weights.is_empty() {
            s.winners.iter().copied().zip(s.weights.iter().copied()).collect()
        } else {
            s.winners.iter().map(|&w| (w, 1)).collect()
        };
        let ai = Ai { seats: s.ai, stake: self.stake() };
        let with_ai = !ai.seats.is_empty();
        let Some(payout) = retry("settle", || bank.settle_table(&pot, &shares, ai.clone())).await else {
            // Tikishlar muzlagancha qoladi va stol yopilganda qaytariladi.
            tracing::error!(table = %pot.code, round = pot.round, "bankni taqsimlab bo'lmadi");
            return (0, 0);
        };
        tracing::info!(
            table = %pot.code,
            round = pot.round,
            winners = ?s.winners,
            commission = payout.commission,
            ai = payout.ai,
            "bank taqsimlandi"
        );
        self.state.set_result(s.round, &payout.deltas, std::time::Instant::now());
        for &(pid, balance) in &payout.balances {
            // AI egasi bu stolda bo'lmasligi mumkin: balansi qayerda bo'lsa ham yangilanadi.
            self.social.hub.send(pid, &ServerMsg::Balance { balance });
        }
        if with_ai {
            return (payout.commission, payout.ai); // AI bilan o'yin reytingni o'zgartirmaydi
        }
        // Liga reytingi: foyda ko'rganlar (masalan 2-o'rin ham) tikkan boshqa o'yinchilarga qarshi.
        let winners: Vec<i64> =
            payout.deltas.iter().filter(|d| s.winners.contains(&d.0) && d.1 > 0).map(|d| d.0).collect();
        let losers: Vec<i64> = payout.deltas.iter().filter(|d| !winners.contains(&d.0)).map(|d| d.0).collect();
        if payout.commission > 0 || payout.deltas.iter().any(|d| d.1 < 0) {
            let game = serde_json::to_value(self.state.settings().game).ok();
            let game = game.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
            match self.bank.rate_game(game, &winners, &losers, unix_secs()).await {
                Ok(changes) => {
                    for c in changes {
                        for conn in self.conns.iter().filter(|x| x.player_id == c.player) {
                            conn.send(&ServerMsg::Rating { change: c.clone() });
                        }
                    }
                }
                Err(e) => tracing::warn!(error = ?e, "reyting yozilmadi"),
            }
        }
        (payout.commission, payout.ai)
    }

    /// AI'larning egalari tikishni ko'tara oladimi. Baza javob bermasa o'yin tikishsiz.
    async fn ai_pays(&self) -> bool {
        match self.bank.ai_faces().await {
            Ok(faces) => self.state.ai_covered(&faces),
            Err(e) => {
                tracing::warn!(error = ?e, "AI egalarining tangasi tekshirilmadi, o'yin tikishsiz");
                false
            }
        }
    }

    /// AI tikishini egalaridan muzlatish. `false`: kimningdir tangasi yetmadi yoki baza javob bermadi.
    async fn hold_for_ai(&self) -> bool {
        let pot = self.pot(self.state.round());
        for (payer, amount) in self.state.ai_bills() {
            match self.bank.hold_ai(&pot, payer, amount).await {
                Ok(balance) => {
                    self.social.hub.send(payer, &ServerMsg::Balance { balance });
                }
                Err(e) => {
                    tracing::warn!(table = %pot.code, error = ?e, "AI tikishi olinmadi, o'yin do'stona bo'ladi");
                    return false;
                }
            }
        }
        true
    }

    /// AI ishlari: bo'sh o'ringa o'tqazish, tikishini muzlatish, do'stonaga aylangan o'yinda tikishni qaytarish.
    async fn ai_chores(&mut self) {
        self.state.set_ai_wait(self.registry.ai_comes_for(self.state.is_yandex()));
        if self.state.take_ai_due() {
            let faces = self.bank.ai_faces().await.unwrap_or_else(|e| {
                tracing::warn!(error = ?e, "AI ismlari o'qilmadi");
                Vec::new()
            });
            self.state.seat_ai(&faces, std::time::Instant::now());
            let friendly = self.state.friendly();
            tracing::info!(table = %self.state.code(), friendly, names = faces.len(), "bo'sh o'rinlarga AI chaqirildi");
        }
        if let Some(ids) = self.state.take_ai_meet() {
            match self.bank.ai_skill(&ids, self.state.settings().game).await {
                Ok(list) => {
                    let list: Vec<i32> = list.iter().map(|x| x.1).collect();
                    let faces = self.bank.ai_faces().await.unwrap_or_default();
                    let chosen = |id: i64| faces.iter().find(|f| f.id == id).and_then(|f| f.power);
                    self.state.set_ai_skill(&list, |id| self.registry.power_of(id, chosen(id)));
                }
                Err(e) => {
                    tracing::warn!(error = ?e, "o'yinchi kuchi o'qilmadi, AI o'rtacha o'ynaydi")
                }
            }
        }
        if self.state.take_ai_hold() && !self.hold_for_ai().await {
            self.state.make_friendly(std::time::Instant::now());
        }
        if self.state.take_refund() {
            self.refund_all().await;
        }
    }

    /// Stol yopildi yoki o'yin do'stona bo'ldi: muzlatilgan tikishlar egalariga qaytadi.
    async fn refund_all(&self) {
        if self.stake() == 0 && !self.state.unstaked() {
            return;
        }
        let bank = self.bank.clone();
        let uid = self.state.uid().to_string();
        match retry("refund_table", || bank.refund_table(&uid)).await {
            Some(list) => {
                for (pid, balance) in list {
                    self.social.hub.send(pid, &ServerMsg::Balance { balance });
                }
            }
            // Server keyingi ishga tushganda qaytaradi.
            None => tracing::error!(table = %self.state.code(), "tikishlarni qaytarib bo'lmadi"),
        }
    }

    /// Kutish xonasidan chiqarilganlarning muzlatilgan tikishi qaytadi.
    async fn release_dropped(&mut self) {
        let dropped = self.state.take_dropped();
        if self.stake() == 0 {
            return;
        }
        for player_id in dropped {
            tracing::info!(table = %self.state.code(), player = player_id, "kutish xonasidan chiqarildi");
            let bank = self.bank.clone();
            let pot = self.pot(self.state.hold_round());
            if let Some(Some(balance)) = retry("release", || bank.release(&pot, player_id)).await {
                self.send_balance(player_id, balance);
            }
        }
    }

    /// Odam stoldan chiqdi. O'yin paytida chiqqan yutqazadi; boshlanmasdan yoki o'yindan keyin tikishi qaytadi.
    async fn leave(&mut self, player_id: i64) -> Result<(), ApiError> {
        let stage = self.state.stage();
        let round = self.state.hold_round();
        self.state.leave(player_id, std::time::Instant::now())?;
        if self.stake() > 0 && stage != Stage::Playing {
            let bank = self.bank.clone();
            let pot = self.pot(round);
            if let Some(Some(balance)) = retry("release", || bank.release(&pot, player_id)).await {
                self.send_balance(player_id, balance);
            }
        }
        let code = self.state.code().to_string();
        let ids: Vec<u64> = self.conns.iter().filter(|c| c.player_id == player_id).map(|c| c.id).collect();
        for id in ids {
            if let Some(c) = self.conn(id) {
                c.send(&ServerMsg::Left { code: code.clone() });
            }
            self.conns.retain(|c| c.id != id);
            self.voice.leave(id);
        }
        self.send_voice();
        Ok(())
    }

    /// Turnir o'yini natijasi chiqmaguncha stol yopilmaydi.
    fn waits_nothing(&self) -> bool {
        self.state.tour().is_none() || self.reported
    }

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
        let Some(pos) = self.conns.iter().position(|c| c.id == id) else {
            return;
        };
        let conn = self.conns.remove(pos);
        if self.voice.leave(id) {
            self.send_voice();
        }
        if !self.conns.iter().any(|c| c.player_id == conn.player_id) {
            self.state.set_connected(conn.player_id, false, std::time::Instant::now());
        }
    }

    /// Suhbatdagilarga: kim bor, kimning mikrofoni yoqiq.
    fn send_voice(&self) {
        let peers = self.voice.peers(|p| self.state.seat_of(p));
        for c in self.conns.iter().filter(|c| self.voice.has(c.id)) {
            c.send(&ServerMsg::Voice { code: self.state.code().to_string(), me: c.id, peers: peers.clone() });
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

    /// Yangi o'yinchi o'tirishidan oldin tikishini muzlatish.
    async fn hold_for_join(&self, player: &PlayerInfo) -> Result<Option<(Pot, i64)>, ApiError> {
        if self.stake() == 0 || self.state.seat_of(player.id).is_some() {
            return Ok(None);
        }
        self.state.can_join(player)?;
        let pot = self.pot(self.state.hold_round());
        let balance = self.bank.hold(&pot, player.id, self.stake()).await?;
        Ok(Some((pot, balance)))
    }

    async fn handle(&mut self, cmd: TableCmd) {
        let now = std::time::Instant::now;
        match cmd {
            TableCmd::Join { player, conn, reply } => {
                let held = match self.hold_for_join(&player).await {
                    Ok(h) => h,
                    Err(e) => {
                        let _ = reply.send(Err(e));
                        return;
                    }
                };
                if self.state.keeps_room() && self.state.can_join(&player).is_ok() {
                    match self.bank.ai_faces().await {
                        Ok(faces) => self.state.change_face(player.id, &faces),
                        Err(e) => tracing::warn!(error = ?e, "AI nomlari o'qilmadi"),
                    }
                }
                if self.state.stakes_with_ai()
                    && self.state.seat_of(player.id).is_none()
                    && self.state.can_join(&player).is_ok()
                {
                    let pays = self.ai_pays().await;
                    // AI o'tirib bo'lgan stolda do'stona o'yin do'stona bo'lib qoladi.
                    let friendly = !pays || (!self.state.hosted() && self.state.friendly());
                    self.state.set_friendly(friendly);
                }
                match self.state.join(&player, now()) {
                    Ok(seat) => {
                        self.state.set_connected(player.id, true, now());
                        if self.conn(conn.id).is_none() {
                            self.conns.push(conn.clone());
                        }
                        if let Some((_, balance)) = held {
                            conn.send(&ServerMsg::Balance { balance });
                        }
                        let _ = reply.send(Ok(seat));
                        // Yangi ulanish holatni darhol olishi kerak, rev o'zgarmagan bo'lsa ham.
                        self.send_state(&conn);
                    }
                    Err(e) => {
                        if let Some((pot, _)) = held {
                            if let Ok(Some(balance)) = self.bank.release(&pot, player.id).await {
                                conn.send(&ServerMsg::Balance { balance });
                            }
                        }
                        let _ = reply.send(Err(e));
                    }
                }
            }
            TableCmd::Chat { player_id, text } => {
                // Soniyasiga bitta xabar; stol a'zolari ko'radi, bazada saqlanmaydi.
                let t = Instant::now();
                let fast =
                    self.chat_at.get(&player_id).is_some_and(|&at| t.duration_since(at) < Duration::from_secs(1));
                if let (Some(seat), false) = (self.state.seat_of(player_id), fast) {
                    self.chat_at.insert(player_id, t);
                    let name = self.state.seat_name(seat);
                    let msg = ServerMsg::Chat { code: self.state.code().to_string(), seat, name, text };
                    for c in &self.conns {
                        c.send(&msg);
                    }
                }
            }
            TableCmd::Action { conn_id, player_id, rev, req, mv } => {
                if let Err(e) = self.state.apply(player_id, rev, req, mv, now()) {
                    self.reply_error(conn_id, Some(req), &e);
                }
            }
            TableCmd::MoveSeat { conn_id, player_id, seat } => {
                if let Err(e) = self.state.move_seat(player_id, seat, now()) {
                    self.reply_error(conn_id, None, &e);
                }
            }
            TableCmd::Ready { conn_id, player_id } => {
                if self.state.stage() == Stage::Finished && self.state.stakes_with_ai() && !self.ai_pays().await {
                    self.state.make_friendly(now());
                }
                // «Yana o'ynaymiz»: keyingi o'yinning tikishi shu yerda muzlatiladi.
                let mut held = None;
                if self.stake() > 0
                    && self.state.stage() == Stage::Finished
                    && self.state.seat_of(player_id).is_some()
                    && !self.state.is_ready(player_id)
                {
                    let pot = self.pot(self.state.hold_round());
                    match self.bank.hold(&pot, player_id, self.stake()).await {
                        Ok(balance) => {
                            self.send_balance(player_id, balance);
                            held = Some(pot);
                        }
                        Err(e) => return self.reply_error(conn_id, None, &e.into()),
                    }
                }
                if let Err(e) = self.state.ready(player_id, now()) {
                    if let Some(pot) = held {
                        if let Ok(Some(balance)) = self.bank.release(&pot, player_id).await {
                            self.send_balance(player_id, balance);
                        }
                    }
                    self.reply_error(conn_id, None, &e);
                }
            }
            TableCmd::Leave { conn_id, player_id } => {
                if let Err(e) = self.leave(player_id).await {
                    self.reply_error(conn_id, None, &e);
                }
            }
            TableCmd::Release { player_id, practice, reply } => {
                let bot = self.state.settings().mode == TableMode::Bot;
                let answer = if !self.state.sits(player_id) || self.state.tour().is_some() {
                    Released::Kept
                } else if !bot && self.state.stage() == Stage::Playing {
                    Released::Playing
                } else if bot != practice {
                    Released::Kept
                } else {
                    match self.leave(player_id).await {
                        Ok(()) => Released::Left,
                        Err(_) => Released::Kept,
                    }
                };
                let _ = reply.send(answer);
            }
            TableCmd::Voice { conn_id, player_id, on, mic } => {
                let here = self.conn(conn_id).is_some() && self.state.seat_of(player_id).is_some();
                if on && here && self.state.settings().voice {
                    self.voice.enter(conn_id, player_id, mic);
                    self.send_voice();
                } else if self.voice.leave(conn_id) {
                    self.send_voice();
                }
            }
            TableCmd::VoiceSignal { conn_id, to, data } => {
                // Ikkalasi ham shu stol suhbatida bo'lsa.
                if self.voice.has(conn_id) && self.voice.has(to) {
                    if let Some(c) = self.conn(to) {
                        c.send(&ServerMsg::VoiceSignal { code: self.state.code().to_string(), from: conn_id, data });
                    }
                }
            }
            TableCmd::VoiceTable { conn_id, player_id, on } => match self.state.set_voice(player_id, on, now()) {
                Ok(()) => self.voice.clear(),
                Err(e) => self.reply_error(conn_id, None, &e),
            },
            TableCmd::WhoSpoke { conn_id, seat, reply } => {
                let who = self.state.player_at(seat).filter(|&p| self.voice.spoke(p) && self.voice.has(conn_id));
                let _ = reply.send(who);
            }
            TableCmd::Silence { player_id } => {
                self.voice.silence(player_id);
                self.send_voice();
            }
            TableCmd::AllowAi { conn_id, player_id, on } => {
                if let Err(e) = self.state.allow_ai(player_id, on, now()) {
                    self.reply_error(conn_id, None, &e);
                }
            }
            TableCmd::StandIn { face } => {
                if self.state.stand_in(&face, now()) {
                    tracing::info!(table = %self.state.code(), "chaqirilgan admin o'rniga AI o'tirdi");
                }
            }
            TableCmd::CloseRoom => {} // asosiy aylanishda bajariladi
            TableCmd::Disconnect { conn_id } => self.drop_conn(conn_id),
            TableCmd::WhoIs { seat, reply } => {
                let _ = reply.send(self.state.player_at(seat));
            }
            TableCmd::Freeze { .. } => unreachable!("run() o'zi bajaradi"),
        }
    }

    /// Server yangilangandan keyin qaytmagan o'yinchilar «uzilgan» deb belgilanadi.
    fn mark_missing(&mut self) {
        for id in self.state.connected_players() {
            if !self.conns.iter().any(|c| c.player_id == id) {
                self.state.set_connected(id, false, std::time::Instant::now());
            }
        }
    }
}

/// Stol vazifasi. `resumed`: stol oldingi server nusxasidan davom etyapti.
pub async fn run(
    state: TableState,
    resumed: bool,
    mut rx: mpsc::Receiver<TableCmd>,
    summary: watch::Sender<TableSummary>,
    deps: Deps,
) {
    let code = state.code().to_string();
    let Deps { registry, bank, social, reports } = deps;
    let mut actor = Actor {
        state,
        registry: Arc::clone(&registry),
        conns: Vec::new(),
        summary,
        bank,
        social,
        reports,
        reported: false,
        chat_at: Default::default(),
        voice: Room::default(),
    };
    let mut idle_since = Instant::now();
    // Ulanish bor, lekin odam yo'q (telefon chetda qolgan): stol abadiy turmasin.
    let mut quiet_since = Instant::now();
    let mut return_by = resumed.then(|| Instant::now() + actor.state.return_time());
    if !resumed {
        tracing::info!(table = %code, "stol ochildi");
    }
    loop {
        let before = actor.state.rev();
        let was_finished = actor.state.stage() == Stage::Finished;
        let wake = actor.state.next_wake().map(Instant::from_std);
        let watched = !actor.conns.is_empty();
        let close_at = idle_since + if was_finished { DONE_CLOSE.min(actor.state.wait_grace()) } else { IDLE_CLOSE };
        let quiet_at = match actor.state.stage() {
            Stage::Playing if actor.state.settings().mode != TableMode::Bot => None,
            Stage::Finished if actor.state.settings().mode != TableMode::Bot => {
                Some(quiet_since + actor.state.done_keep())
            }
            _ => Some(quiet_since + QUIET_CLOSE),
        }
        .filter(|_| actor.waits_nothing() && !actor.state.keeps_room() && !actor.state.awaits_group());
        tokio::select! {
            cmd = rx.recv() => match cmd {
                Some(TableCmd::Freeze { reply }) => {
                    let saved = actor.state.save();
                    let stop = saved.is_some();
                    // Javob o'qilmagan bo'lsa stol yozilmagan: odatdagidek ishlayveradi.
                    if reply.send(saved).is_ok() && stop {
                        actor.summary.send_modify(|s| s.frozen = true);
                        return;
                    }
                }
                Some(TableCmd::CloseRoom) => {
                    if actor.state.keeps_room() {
                        tracing::info!(table = %code, "AI stoli yig'ildi");
                        break;
                    }
                }
                Some(cmd) => {
                    // Natija ekranida vaqt o'yin tugaganidan sanaladi, faqat «Yana o'ynash» uni uzaytiradi.
                    if !was_finished || matches!(cmd, TableCmd::Ready { .. }) {
                        quiet_since = Instant::now();
                    }
                    actor.handle(cmd).await;
                }
                None => break,
            },
            _ = async { sleep_until(return_by.expect("bor")).await }, if return_by.is_some() => {
                return_by = None;
                actor.mark_missing();
            }
            _ = async { sleep_until(wake.expect("bor")).await }, if wake.is_some() => {
                let now = std::time::Instant::now();
                // Vaqti kelgan hamma ishni bajaramiz, lekin cheksiz aylanmaymiz.
                for _ in 0..64 {
                    if !actor.state.next_wake().is_some_and(|w| w <= now) || !actor.state.tick(now) {
                        break;
                    }
                }
            }
            _ = async { sleep_until(quiet_at.expect("bor")).await }, if quiet_at.is_some() => {
                tracing::info!(table = %code, "stolda hech kim harakat qilmayapti, yopilmoqda");
                break;
            }
            _ = sleep_until(close_at), if actor.conns.is_empty() && actor.waits_nothing() && !actor.state.keeps_room() => {
                tracing::info!(table = %code, "stol bo'sh qoldi, yopilmoqda");
                break;
            }
        }
        actor.release_dropped().await;
        actor.ai_chores().await;
        let finished = !was_finished && actor.state.stage() == Stage::Finished;
        if finished {
            quiet_since = Instant::now();
        }
        let mut sent = before;
        if finished {
            // Oxirgi karta va natija darhol ko'rinsin: bank taqsimoti va hisoblar bazaga
            // bir necha so'rov, ular tugashini hech kim kutmaydi.
            actor.broadcast();
            sent = actor.state.rev();
        }
        let settlement = actor.state.take_settlement();
        let settled = settlement.is_some();
        let money = match settlement {
            Some(settlement) => actor.settle(settlement).await,
            None => (0, 0),
        };
        if actor.state.rev() != sent {
            actor.broadcast();
        }
        if finished {
            actor.after_game(money).await;
        } else if settled {
            // Hamma odam o'rtada chiqib ketdi: tikish AI'ga o'tdi, o'yin tarixda ham tursin.
            actor.record(money.0, money.1).await;
        }
        // Oxirgi odam endi uzildi yoki o'yin endi tugadi: muddat shu paytdan sanaladi.
        if watched || finished || !actor.conns.is_empty() {
            idle_since = Instant::now();
        }
        let kept = actor.state.keeps_room() || actor.state.awaits_group();
        if actor.state.humans_present() == 0 && actor.waits_nothing() && !kept {
            tracing::info!(table = %code, "stolda odam qolmadi, yopilmoqda");
            break;
        }
    }
    registry.remove(&code);
    actor.refund_all().await;
    for c in &actor.conns {
        c.send(&ServerMsg::Left { code: code.clone() });
    }
}
