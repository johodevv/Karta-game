//! Ochiq stollar ro'yxati: kod → stol aktori.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use rand::RngExt;
use tokio::sync::{mpsc, watch};

use crate::actor::{self, MatchReport, TableCmd};
use crate::auth::PlayerInfo;
use crate::bank::Bank;
use crate::protocol::{ApiError, ErrorCode, Stage, TableMode, TableSettings, TableSummary};
use crate::social::Social;
use crate::table::{MatchRef, TableState, Timing};

/// Adashtiradigan belgilar (0/O, 1/I) yo'q.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LEN: usize = 6;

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
        let (summary_tx, summary_rx) = watch::channel(state.summary());
        let (tx, rx) = mpsc::channel(256);
        tables.insert(code.clone(), Entry { tx: tx.clone(), summary: summary_rx });
        drop(tables);
        tokio::spawn(actor::run(state, rx, summary_tx, self.deps(None)));
        Ok((code, tx))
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
        let (summary_tx, summary_rx) = watch::channel(state.summary());
        let (tx, rx) = mpsc::channel(256);
        tables.insert(code.clone(), Entry { tx, summary: summary_rx });
        drop(tables);
        tokio::spawn(actor::run(state, rx, summary_tx, self.deps(Some(reports))));
        Ok(code)
    }

    fn deps(self: &Arc<Self>, reports: Option<mpsc::Sender<MatchReport>>) -> actor::Deps {
        actor::Deps { registry: Arc::clone(self), bank: self.bank.clone(), social: Arc::clone(&self.social), reports }
    }

    fn fresh_code(tables: &HashMap<String, Entry>) -> String {
        let mut rng = rand::rng();
        loop {
            let code: String =
                (0..CODE_LEN).map(|_| CODE_ALPHABET[rng.random_range(0..CODE_ALPHABET.len())] as char).collect();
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
