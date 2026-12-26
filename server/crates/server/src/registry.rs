//! Ochiq stollar ro'yxati: kod → stol aktori.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rand::RngExt;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{sleep, timeout_at, Instant};

use crate::actor::{self, MatchReport, TableCmd};
use crate::auth::PlayerInfo;
use crate::bank::Bank;
use crate::handover::{SavedTable, TakenTable, WATCH};
use crate::protocol::{ApiError, ErrorCode, Stage, TableMode, TableSettings, TableSummary};
use crate::social::Social;
use crate::table::{MatchRef, TableState, Timing};

/// Adashtiradigan belgilar (0/O, 1/I) yo'q.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LEN: usize = 6;
/// Server o'chayotganda stollar shuncha vaqtda javob berishi kerak (Render 30 soniyadan keyin majburan o'chiradi).
const FREEZE_TIME: Duration = Duration::from_secs(8);

struct Entry {
    tx: mpsc::Sender<TableCmd>,
    summary: watch::Receiver<TableSummary>,
}

pub struct Registry {
    tables: Mutex<HashMap<String, Entry>>,
    timing: Timing,
    max_tables: usize,
    next_conn: AtomicU64,
    bank: Bank,
    social: Arc<Social>,
    born: Instant,
}

impl Registry {
    pub fn new(timing: Timing, max_tables: usize, bank: Bank, social: Arc<Social>) -> Arc<Registry> {
        Arc::new(Registry {
            tables: Mutex::new(HashMap::new()),
            timing,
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
        let mut tables = self.tables.lock().expect("qulf");
        if tables.len() >= self.max_tables {
            return Err(ApiError::new(ErrorCode::Unavailable, "server band, birozdan keyin urinib ko'ring"));
        }
        let code = Self::fresh_code(&tables);
        let state = TableState::new(code.clone(), settings, host, self.timing, None)?;
        Ok((code, self.open(&mut tables, state, false, None)))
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
        let (tx, rx) = mpsc::channel(256);
        tables.insert(state.code().to_string(), Entry { tx: tx.clone(), summary });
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
                }
            }
        }
    }

    fn resume(self: &Arc<Self>, t: &TakenTable) -> Result<(), String> {
        if !t.fresh() {
            return Err(format!("{} soniya oldin qoldirilgan", t.age_s));
        }
        let state = TableState::restore(&t.table.state, self.timing, std::time::Instant::now())?;
        if state.settings().stake > 0 && state.stage() != Stage::Finished && !t.held {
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
        busy.filter(|s| s.stage == Stage::Playing && s.settings.mode != TableMode::Bot)
            .flat_map(|s| s.people.clone())
            .collect()
    }

    pub fn remove(&self, code: &str) {
        self.tables.lock().expect("qulf").remove(code);
    }

    /// O'yinchi kutayotgan ochiq stollar.
    pub fn open_tables(&self, limit: usize) -> Vec<TableSummary> {
        let tables = self.tables.lock().expect("qulf");
        let mut list: Vec<TableSummary> = tables
            .values()
            .map(|e| e.summary.borrow().clone())
            .filter(|s| {
                s.settings.mode == TableMode::Public
                    && s.stage == Stage::Waiting
                    && s.seated < s.settings.players
                    && s.present > 0
            })
            .collect();
        list.sort_by(|a, b| a.code.cmp(&b.code));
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
