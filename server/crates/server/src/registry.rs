//! Ochiq stollar ro'yxati: kod → stol aktori.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rand::RngExt;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{sleep, timeout_at, Instant};

use crate::actor::{self, MatchReport, TableCmd};
use crate::auth::PlayerInfo;
use crate::bank::{Bank, BankError};
use crate::grouptable::{GroupLink, MAX_OPEN};
use crate::handover::{SavedTable, TakenTable, WATCH};
use crate::insight::LiveTable;
use crate::protocol::{ApiError, ErrorCode, GameKind, Stage, TableMode, TableSettings, TableSummary};
use crate::skill::Power;
use crate::social::Social;
use crate::table::{MatchRef, TableState, Timing};
use crate::voice::VoiceMode;

/// Adashtiradigan belgilar (0/O, 1/I) yo'q.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LEN: usize = 6;
/// Server o'chayotganda stollar shuncha vaqtda javob berishi kerak (Render 30 soniyadan keyin majburan o'chiradi).
const FREEZE_TIME: Duration = Duration::from_secs(8);

struct Entry {
    tx: mpsc::Sender<TableCmd>,
    summary: watch::Receiver<TableSummary>,
    opened: Instant,
}

/// AI stollari shu oraliqda ko'zdan kechiriladi.
const ROOMS_EVERY: Duration = Duration::from_secs(2);
/// AI ochadigan stolning tikishi: yangi kelgan odam ham kira oladigan kichik summalar.
const ROOM_STAKES: [u32; 4] = [100, 100, 500, 1_000];

/// Admin panelda bir vaqtda ko'rsatiladigan stollar.
const LIVE_LIMIT: usize = 60;

pub struct Registry {
    tables: Mutex<HashMap<String, Entry>>,
    timing: Timing,
    /// AI bo'sh stolga shuncha millisekunddan keyin kiradi (0: kirmaydi). Admin paneldan o'zgaradi.
    ai_wait: AtomicU64,
    yandex_ai_wait: AtomicU64,
    /// Hech kim stol ochmagan bo'lsa AI o'zi ochib turadi. Admin paneldan o'zgaradi.
    ai_rooms: AtomicBool,
    /// AI o'z stoliga odamlarni chaqiradi: ilovadagilarga taklif, uzoqdagilarga bot xabari.
    ai_calls: AtomicBool,
    /// Odam ochgan stolni bot guruhga va ilovadagilarga aytadi. Admin paneldan o'zgaradi.
    announces: AtomicBool,
    /// Ovozli stol kimlarga ochiq (`VoiceMode`).
    voice: AtomicU8,
    /// O'yin egalari: ularning nomidan o'ynaydigan AI, boshqacha tanlanmasa, bor kuchi bilan o'ynaydi.
    owners: std::sync::OnceLock<Vec<i64>>,
    /// AI'ga nom bergan admin bormi; bo'lmasa AI umuman o'ynamaydi.
    ai_named: AtomicBool,
    max_tables: usize,
    next_conn: AtomicU64,
    bank: Bank,
    social: Arc<Social>,
    born: Instant,
}

/// Guruhda stol ochilmasligining sababi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupRefusal {
    /// Guruhda stollar ko'p.
    Many,
    /// Shu odamning stoli kutib turibdi.
    Own,
    /// Xuddi shunday stol kutib turibdi.
    Same,
    Busy,
}

impl Registry {
    pub fn new(timing: Timing, max_tables: usize, bank: Bank, social: Arc<Social>) -> Arc<Registry> {
        Arc::new(Registry {
            tables: Mutex::new(HashMap::new()),
            timing,
            yandex_ai_wait: AtomicU64::new(30_000),
            ai_wait: AtomicU64::new(timing.ai_wait.as_millis() as u64),
            ai_rooms: AtomicBool::new(true),
            ai_calls: AtomicBool::new(true),
            announces: AtomicBool::new(true),
            voice: AtomicU8::new(VoiceMode::default().code()),
            owners: Default::default(),
            ai_named: AtomicBool::new(true),
            max_tables,
            next_conn: AtomicU64::new(1),
            bank,
            social,
            born: Instant::now(),
        })
    }

    pub fn next_conn_id(&self) -> u64 {
        self.next_conn.fetch_add(1, Ordering::Relaxed)
    }

    pub fn len(&self) -> usize {
        self.tables.lock().expect("qulf").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Yangi stol ochib, aktorini ishga tushiradi.
    pub fn create(
        self: &Arc<Self>,
        settings: TableSettings,
        host: &PlayerInfo,
    ) -> Result<(String, mpsc::Sender<TableCmd>), ApiError> {
        self.create_for_platform(settings, host, false)
    }

    pub fn create_for_platform(
        self: &Arc<Self>,
        settings: TableSettings,
        host: &PlayerInfo,
        yandex: bool,
    ) -> Result<(String, mpsc::Sender<TableCmd>), ApiError> {
        let mut tables = self.tables.lock().expect("qulf");
        if tables.len() >= self.max_tables {
            return Err(ApiError::new(ErrorCode::Unavailable, "server band, birozdan keyin urinib ko'ring"));
        }
        let code = Self::fresh_code(&tables);
        let mut state = TableState::new(
            code.clone(),
            settings,
            host,
            Timing { ai_wait: self.ai_comes_for(yandex), ..self.timing },
            None,
        )?;
        if yandex {
            state.mark_yandex();
        }
        Ok((code, self.open(&mut tables, state, false, None)))
    }

    /// Guruhda yana stol ochsa bo'ladimi. Bitta odam va bir xil shart uchun bittadan kutayotgan stol yetadi.
    pub fn group_room(&self, chat: i64, host: i64, settings: &TableSettings) -> Result<(), GroupRefusal> {
        Self::room_in(&self.tables.lock().expect("qulf"), chat, host, settings)
    }

    fn room_in(
        tables: &HashMap<String, Entry>,
        chat: i64,
        host: i64,
        settings: &TableSettings,
    ) -> Result<(), GroupRefusal> {
        let mut open = 0;
        for e in tables.values() {
            let s = e.summary.borrow();
            let Some(g) = s.group.as_ref().filter(|g| g.link.chat == chat && s.stage != Stage::Finished) else {
                continue;
            };
            open += 1;
            if s.stage == Stage::Waiting && s.seated < s.settings.players {
                if g.link.host == host {
                    return Err(GroupRefusal::Own);
                }
                if s.settings == *settings {
                    return Err(GroupRefusal::Same);
                }
            }
        }
        if open >= MAX_OPEN {
            return Err(GroupRefusal::Many);
        }
        Ok(())
    }

    /// Guruhda `/oyna` bilan stol ochish. Ochgan odam ham o'sha xabardagi tugma bilan kiradi.
    pub fn create_in_group(
        self: &Arc<Self>,
        settings: TableSettings,
        host: &PlayerInfo,
        link: GroupLink,
    ) -> Result<String, GroupRefusal> {
        let mut tables = self.tables.lock().expect("qulf");
        Self::room_in(&tables, link.chat, link.host, &settings)?;
        if tables.len() >= self.max_tables || self.bank.is_closing() {
            return Err(GroupRefusal::Busy);
        }
        let code = Self::fresh_code(&tables);
        let mut state = TableState::new(code.clone(), settings, host, self.timing(), None).map_err(|e| {
            tracing::error!(error = ?e, "guruh stoli ochilmadi");
            GroupRefusal::Busy
        })?;
        state.set_group(link, std::time::Instant::now());
        self.open(&mut tables, state, false, None);
        Ok(code)
    }

    /// Server yangi nusxasiz to'xtayapti: davom etmaydigan guruh stollarining xabari yopiladi.
    pub async fn close_group_posts(&self) {
        let list: Vec<_> = {
            let tables = self.tables.lock().expect("qulf");
            let all =
                tables.values().map(|e| e.summary.borrow().clone()).filter(|s| !s.frozen && s.stage != Stage::Finished);
            all.filter_map(|s| Some((s.group?.link, s.settings))).collect()
        };
        let posts = &self.social.group_tables;
        futures_util::future::join_all(list.iter().map(|(link, s)| posts.give_up(link, s))).await;
    }

    pub fn set_yandex_ai_wait(&self, wait: Duration) {
        self.yandex_ai_wait.store(wait.as_millis() as u64, Ordering::Relaxed);
    }
    pub fn ai_comes_for(&self, yandex: bool) -> Duration {
        if !yandex {
            return self.ai_comes();
        }
        if self.ai_named.load(Ordering::Relaxed) {
            Duration::from_millis(self.yandex_ai_wait.load(Ordering::Relaxed))
        } else {
            Duration::ZERO
        }
    }

    pub fn ai_wait(&self) -> Duration {
        Duration::from_millis(self.ai_wait.load(Ordering::Relaxed))
    }

    /// AI amalda necha vaqtda keladi: nom bergan admin bo'lmasa kelmaydi (0).
    pub fn ai_comes(&self) -> Duration {
        if self.ai_named.load(Ordering::Relaxed) {
            self.ai_wait()
        } else {
            Duration::ZERO
        }
    }

    /// Admin nomini berdi yoki qaytarib oldi: AI'ning bo'sh stollari yangi nom bilan qayta ochiladi.
    pub async fn faces_changed(&self) -> Result<(), BankError> {
        self.ai_named.store(!self.bank.ai_faces().await?.is_empty(), Ordering::Relaxed);
        for game in [GameKind::Bura, GameKind::Durak] {
            for tx in self.waiting_tables(game).1 {
                let _ = tx.send(TableCmd::CloseRoom).await;
            }
        }
        Ok(())
    }

    /// Yangi kutish shu vaqt bilan boshlanadi, kutib turgan stolniki o'zgarmaydi (faqat 0 darhol to'xtatadi).
    pub fn set_ai_wait(&self, wait: Duration) {
        self.ai_wait.store(wait.as_millis() as u64, Ordering::Relaxed);
    }

    pub fn ai_rooms(&self) -> bool {
        self.ai_rooms.load(Ordering::Relaxed)
    }

    pub fn set_ai_rooms(&self, on: bool) {
        self.ai_rooms.store(on, Ordering::Relaxed);
    }

    pub fn ai_calls(&self) -> bool {
        self.ai_calls.load(Ordering::Relaxed)
    }

    pub fn set_ai_calls(&self, on: bool) {
        self.ai_calls.store(on, Ordering::Relaxed);
    }

    pub fn crier(&self) -> &crate::crier::Crier {
        &self.social.crier
    }

    pub fn voice(&self) -> VoiceMode {
        VoiceMode::from_code(self.voice.load(Ordering::Relaxed).into())
    }

    pub fn set_voice(&self, mode: VoiceMode) {
        self.voice.store(mode.code(), Ordering::Relaxed);
    }

    pub fn set_owners(&self, ids: &[i64]) {
        let _ = self.owners.set(ids.to_vec());
    }

    /// Shu admin nomidan o'ynaydigan AI kuchi. Tanlanmagan bo'lsa egasiniki eng kuchli, boshqalarniki moslashadi.
    pub fn power_of(&self, admin: i64, chosen: Option<Power>) -> Power {
        let owner = self.owners.get().is_some_and(|o| o.contains(&admin));
        chosen.unwrap_or(if owner { Power::Max } else { Power::Normal })
    }

    pub fn announces(&self) -> bool {
        self.announces.load(Ordering::Relaxed)
    }

    pub fn set_announces(&self, on: bool) {
        self.announces.store(on, Ordering::Relaxed);
    }

    /// Odam stol ochdi: guruhga darhol, hech kim kirmasa ilovadagilarga ham aytiladi. Server o'chayotganda e'lonlar yig'ishtiriladi:
    /// yangi nusxa davom etgan stolni o'zi qayta e'lon qiladi.
    pub async fn keep_announcing(self: Arc<Self>) {
        while !self.bank.is_closing() {
            self.announce(crate::crier::SETTLE).await;
            sleep(Duration::from_millis(700)).await;
        }
        self.social.crier.clean_up().await;
    }

    pub async fn announce(&self, settle: Duration) {
        let tables: HashMap<String, TableSummary> = {
            let tables = self.tables.lock().expect("qulf");
            let all = tables.iter().map(|(code, e)| (code.clone(), e.summary.borrow().clone()));
            all.filter(|(_, s)| s.settings.mode == TableMode::Public && !s.hosted && !s.private()).collect()
        };
        let waiting = self.social.crier.tend(&tables, self.announces(), settle).await;
        if waiting.is_empty() {
            return;
        }
        let busy = self.at_tables();
        for t in &waiting {
            self.social.inviter.call(t, &busy).await;
        }
    }

    /// Odamlar bilan bir stolda o'tirganlar (bot bilan mashq qilayotganlar hisobga kirmaydi).
    fn at_tables(&self) -> HashSet<i64> {
        let tables = self.tables.lock().expect("qulf");
        let real = tables.values().map(|e| e.summary.borrow()).filter(|s| s.settings.mode != TableMode::Bot);
        real.flat_map(|s| s.people.clone()).collect()
    }

    /// AI'ning odam kutayotgan stoliga chaqirish. Hech qaysi stolda o'tirmaganlargina chaqiriladi.
    async fn invite_to_rooms(&self) {
        let busy = self.seated();
        self.social.inviter.playing(&busy);
        let rooms: Vec<TableSummary> = self.open_tables(50).into_iter().filter(|s| s.hosted).collect();
        if !self.ai_calls() || rooms.is_empty() {
            return;
        }
        for room in &rooms {
            self.social.inviter.call(room, &busy).await;
        }
        self.social.inviter.write().await;
    }

    /// Biror stolda o'tirgan hamma odam (bot bilan mashq ham).
    pub fn seated(&self) -> HashSet<i64> {
        let tables = self.tables.lock().expect("qulf");
        tables.values().flat_map(|e| e.summary.borrow().people.clone()).collect()
    }

    /// Odam o'tirgan stollar (ulanmagan bo'lsa ham).
    pub fn sitting(&self, player: i64) -> Vec<(String, mpsc::Sender<TableCmd>)> {
        let tables = self.tables.lock().expect("qulf");
        let here = |e: &Entry| e.summary.borrow().who.iter().flatten().any(|s| s.id == Some(player) && !s.left);
        tables.iter().filter(|(_, e)| here(e)).map(|(code, e)| (code.clone(), e.tx.clone())).collect()
    }

    /// Onlayn zal hech qachon bo'sh turmasin: AI stollarini doim kuzatib turadi.
    pub async fn keep_rooms(self: Arc<Self>) {
        Arc::clone(&self).load_settings().await;
        while !self.bank.is_closing() {
            self.tend_rooms().await;
            self.invite_to_rooms().await;
            sleep(ROOMS_EVERY).await;
        }
    }

    /// Har bir o'yin uchun: odam ochgan bo'sh stol yo'q bo'lsa AI bittasini ochadi, bor bo'lsa AI'niki
    /// yopiladi (odam avval odam bilan uchrashsin).
    pub async fn tend_rooms(self: &Arc<Self>) {
        for game in [GameKind::Bura, GameKind::Durak] {
            let (people, rooms) = self.waiting_tables(game);
            if self.ai_rooms() && self.ai_named.load(Ordering::Relaxed) && !people {
                if rooms.is_empty() {
                    self.open_room(game).await;
                }
            } else {
                for tx in rooms {
                    let _ = tx.send(TableCmd::CloseRoom).await;
                }
            }
        }
    }

    /// Shu o'yinda odam kutayotgan ochiq stol bormi va AI'ning bo'sh stollari.
    fn waiting_tables(&self, game: GameKind) -> (bool, Vec<mpsc::Sender<TableCmd>>) {
        let tables = self.tables.lock().expect("qulf");
        let (mut people, mut rooms) = (false, Vec::new());
        for e in tables.values() {
            let s = e.summary.borrow();
            if s.settings.game != game || !s.open() {
                continue;
            }
            if s.hosted {
                rooms.push(e.tx.clone());
            } else {
                people = true;
            }
        }
        (people, rooms)
    }

    async fn open_room(self: &Arc<Self>, game: GameKind) {
        let faces = match self.bank.ai_faces().await {
            Ok(f) => f,
            Err(e) => return tracing::warn!(error = ?e, "AI ismlari o'qilmadi, stol keyinroq ochiladi"),
        };
        if faces.is_empty() {
            return self.ai_named.store(false, Ordering::Relaxed);
        }
        let (stake, face) = {
            let mut rng = rand::rng();
            let stake = ROOM_STAKES[rng.random_range(0..ROOM_STAKES.len())];
            // Tangasi yetadigan adminlar nomidan; hech kimniki yetmasa o'yin do'stona bo'ladi.
            let able: Vec<_> = faces.iter().filter(|f| f.balance >= i64::from(stake)).collect();
            let from = if able.is_empty() { faces.iter().collect() } else { able };
            (stake, from[rng.random_range(0..from.len())])
        };
        let settings = TableSettings {
            game,
            players: 2,
            mode: TableMode::Public,
            penalty_limit: 12,
            closed_discards: false,
            passing: false,
            teams: false,
            voice: false,
            stake,
        };
        let mut tables = self.tables.lock().expect("qulf");
        if tables.len() >= self.max_tables {
            return;
        }
        let code = Self::fresh_code(&tables);
        match TableState::new_room(code, settings, face, self.timing()) {
            Ok(state) => {
                self.open(&mut tables, state, false, None);
            }
            Err(e) => tracing::error!(error = ?e, "AI stoli ochilmadi"),
        }
    }

    fn timing(&self) -> Timing {
        Timing { ai_wait: self.ai_comes(), ..self.timing }
    }

    /// Bazada saqlangan sozlamani o'qish; baza hali javob bermasa keyinroq yana.
    pub async fn load_settings(self: Arc<Self>) {
        loop {
            match self.bank.ai_settings().await {
                Ok(s) => {
                    self.set_yandex_ai_wait(Duration::from_secs(s.yandex_wait));
                    if let Some(wait) = s.wait {
                        self.set_ai_wait(Duration::from_secs(wait));
                    }
                    self.set_ai_calls(s.calls);
                    self.social.inviter.set_idle(Duration::from_secs(s.idle));
                    self.set_announces(s.announce);
                    self.set_voice(s.voice);
                    self.set_ai_rooms(s.rooms);
                    if let Err(e) = self.social.inviter.writer.load().await {
                        tracing::warn!(error = ?e, "AI kalitlari o'qilmadi");
                    }
                    match self.faces_changed().await {
                        Ok(()) => return,
                        Err(e) => {
                            tracing::warn!(error = ?e, "AI nomlari o'qilmadi, qayta urinaman")
                        }
                    }
                }
                Err(e) => tracing::warn!(error = ?e, "AI sozlamasi o'qilmadi, qayta urinaman"),
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }

    /// Turnir o'yini stoli: faqat ikki o'yinchi uchun.
    pub fn create_match(
        self: &Arc<Self>,
        settings: TableSettings,
        players: &[PlayerInfo],
        tour: MatchRef,
        reports: mpsc::Sender<MatchReport>,
    ) -> Result<String, ApiError> {
        let mut tables = self.tables.lock().expect("qulf");
        let code = Self::fresh_code(&tables);
        let state = TableState::new_match(code.clone(), settings, players, tour, self.timing)?;
        self.open(&mut tables, state, false, Some(reports));
        Ok(code)
    }

    /// Stolni ro'yxatga qo'shib, aktorini ishga tushirish.
    fn open(
        self: &Arc<Self>,
        tables: &mut HashMap<String, Entry>,
        state: TableState,
        resumed: bool,
        reports: Option<mpsc::Sender<MatchReport>>,
    ) -> mpsc::Sender<TableCmd> {
        let (summary_tx, summary) = watch::channel(state.summary());
        self.social.group_tables.follow(&summary);
        let (tx, rx) = mpsc::channel(256);
        tables.insert(state.code().to_string(), Entry { tx: tx.clone(), summary, opened: Instant::now() });
        let deps = actor::Deps {
            registry: Arc::clone(self),
            bank: self.bank.clone(),
            social: Arc::clone(&self.social),
            reports,
        };
        tokio::spawn(actor::run(state, resumed, rx, summary_tx, deps));
        tx
    }

    /// Server o'chyapti: stollar holatini yozib olish (`staked` bo'lmasa faqat tikishsizlarini).
    /// Yozib olingan stolning aktori shundan keyin ishlamaydi.
    pub async fn freeze(&self, staked: bool) -> Vec<SavedTable> {
        let pick = |e: &&Entry| staked || e.summary.borrow().settings.stake == 0;
        let list: Vec<_> = self.tables.lock().expect("qulf").values().filter(pick).map(|e| e.tx.clone()).collect();
        let until = Instant::now() + FREEZE_TIME;
        let mut waits = Vec::with_capacity(list.len());
        for tx in list {
            let (reply, wait) = oneshot::channel();
            if timeout_at(until, tx.send(TableCmd::Freeze { reply })).await.is_ok_and(|r| r.is_ok()) {
                waits.push(wait);
            }
        }
        let mut saved = Vec::with_capacity(waits.len());
        for wait in waits {
            if let Ok(Ok(Some(t))) = timeout_at(until, wait).await {
                saved.push(t);
            }
        }
        saved
    }

    /// Oldingi nusxa qoldirgan stollarni davom ettirish (`code` berilsa faqat shuni).
    pub async fn revive(self: &Arc<Self>, code: Option<&str>) {
        if self.bank.is_closing() {
            return;
        }
        let list = match self.bank.take_tables(code).await {
            Ok(l) => l,
            Err(e) => return tracing::warn!(error = ?e, "qoldirilgan stollar o'qilmadi"),
        };
        for t in list {
            match self.resume(&t) {
                Ok(()) => tracing::info!(table = %t.table.code, "stol davom etmoqda"),
                Err(why) => {
                    tracing::warn!(table = %t.table.code, why, "stol davom ettirilmadi, tikishlari qaytariladi");
                    if let Err(e) = self.bank.refund_table(&t.table.uid).await {
                        tracing::error!(table = %t.table.code, error = ?e, "tikishlarni qaytarib bo'lmadi");
                    }
                    if let Some((link, settings)) = crate::table::saved_group(&t.table.state) {
                        self.social.group_tables.give_up(&link, &settings).await;
                    }
                }
            }
        }
    }

    fn resume(self: &Arc<Self>, t: &TakenTable) -> Result<(), String> {
        if !t.fresh() {
            return Err(format!("{} soniya oldin qoldirilgan", t.age_s));
        }
        let state = TableState::restore(&t.table.state, self.timing(), std::time::Instant::now())?;
        // Guruhda ochilgan, hali hech kim o'tirmagan stolda tikish ham yo'q.
        if state.settings().stake > 0 && state.stage() != Stage::Finished && !t.held && !state.awaits_group() {
            return Err("tikishlari allaqachon qaytarilgan".into());
        }
        let mut tables = self.tables.lock().expect("qulf");
        if tables.contains_key(state.code()) {
            return Err("kodi band".into());
        }
        self.open(&mut tables, state, true, None);
        Ok(())
    }

    /// Kod bo'yicha stol. Server endigina yangilangan bo'lsa stol hali eski nusxadan yetib kelmagan
    /// bo'lishi mumkin: o'yiniga qaytayotgan odamga «topilmadi» deyishdan oldin biroz kutiladi.
    pub async fn find(self: &Arc<Self>, code: &str) -> Option<mpsc::Sender<TableCmd>> {
        let tries = if self.bank.is_persistent() && self.born.elapsed() < WATCH { 8 } else { 1 };
        for i in 0..tries {
            if i > 0 {
                sleep(Duration::from_millis(400)).await;
            }
            if self.get(code).is_none() {
                self.revive(Some(code)).await;
            }
            if let Some(tx) = self.get(code) {
                return Some(tx);
            }
        }
        None
    }

    fn fresh_code(tables: &HashMap<String, Entry>) -> String {
        loop {
            let code = random_code();
            if !tables.contains_key(&code) {
                return code;
            }
        }
    }

    pub fn get(&self, code: &str) -> Option<mpsc::Sender<TableCmd>> {
        self.tables.lock().expect("qulf").get(code).map(|e| e.tx.clone())
    }

    /// Stol o'yinchi kutyaptimi (yangi o'rin olinadi) yoki o'yin ketyaptimi.
    pub fn stage(&self, code: &str) -> Option<Stage> {
        self.summary(code).map(|s| s.stage)
    }

    pub fn summary(&self, code: &str) -> Option<TableSummary> {
        self.tables.lock().expect("qulf").get(code).map(|e| e.summary.borrow().clone())
    }

    /// Odamlar bilan o'ynayotganlar: ularga chaqiruv ko'rsatilmaydi (bot bilan o'yin xalaqit bermaydi).
    pub fn playing(&self) -> HashSet<i64> {
        let tables = self.tables.lock().expect("qulf");
        let busy = tables.values().map(|e| e.summary.borrow());
        busy.filter(|s| s.stage == Stage::Playing && s.settings.mode != TableMode::Bot && !s.alone)
            .flat_map(|s| s.people.clone())
            .collect()
    }

    pub fn remove(&self, code: &str) {
        self.tables.lock().expect("qulf").remove(code);
    }

    /// Admin panel uchun hamma stollar: avval o'yin ketayotganlari.
    pub fn live(&self) -> Vec<LiveTable> {
        let tables = self.tables.lock().expect("qulf");
        let live = |e: &Entry| {
            let s = e.summary.borrow().clone();
            let open_s = e.opened.elapsed().as_secs();
            LiveTable { code: s.code, settings: s.settings, stage: s.stage, open_s, tour: s.tour, seats: s.who }
        };
        let mut list: Vec<LiveTable> = tables.values().map(live).collect();
        list.sort_by_key(|t| (t.stage != Stage::Playing, t.settings.mode == TableMode::Bot, t.open_s));
        list.truncate(LIVE_LIMIT);
        list
    }

    /// O'yinchi kutayotgan ochiq stollar.
    pub fn open_tables(&self, limit: usize) -> Vec<TableSummary> {
        let tables = self.tables.lock().expect("qulf");
        let mut list: Vec<TableSummary> =
            tables.values().map(|e| e.summary.borrow().clone()).filter(TableSummary::open).collect();
        // Avval odamlarning stollari, keyin AI'niki.
        list.sort_by(|a, b| (a.hosted, &a.code).cmp(&(b.hosted, &b.code)));
        list.truncate(limit);
        list
    }
}

/// Yangi tasodifiy kod (stol va reklama havolasi uchun).
pub(crate) fn random_code() -> String {
    let mut rng = rand::rng();
    (0..CODE_LEN).map(|_| CODE_ALPHABET[rng.random_range(0..CODE_ALPHABET.len())] as char).collect()
}

/// Foydalanuvchi kiritgan kodni tozalash: katta harf, faqat ruxsat etilgan belgilar.
pub fn normalize_code(raw: &str) -> Option<String> {
    let code: String = raw.trim().to_ascii_uppercase();
    (code.len() == CODE_LEN && code.bytes().all(|b| CODE_ALPHABET.contains(&b))).then_some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_normalized() {
        assert_eq!(normalize_code(" ab23cd "), Some("AB23CD".into()));
        assert_eq!(normalize_code("AB23C"), None);
        assert_eq!(normalize_code("AB23C0"), None, "0 alifboda yo'q");
        assert_eq!(normalize_code("ÁB23CD"), None);
    }
}
