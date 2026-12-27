//! Ulangan o'yinchilar: stoldan tashqaridagi xabarlar (turnir) shu yerdan
//! yuboriladi.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::actor::Conn;
use crate::protocol::ServerMsg;

#[derive(Default)]
pub struct Hub {
    conns: Mutex<HashMap<i64, Vec<Conn>>>,
    names: Mutex<HashMap<i64, String>>,
}

impl Hub {
    pub fn add(&self, conn: &Conn, name: &str) {
        self.names.lock().expect("qulf").insert(conn.player_id, name.to_string());
        self.conns.lock().expect("qulf").entry(conn.player_id).or_default().push(conn.clone());
    }

    pub fn remove(&self, conn: &Conn) {
        let mut map = self.conns.lock().expect("qulf");
        if let Some(list) = map.get_mut(&conn.player_id) {
            list.retain(|c| c.id != conn.id);
            if list.is_empty() {
                map.remove(&conn.player_id);
                self.names.lock().expect("qulf").remove(&conn.player_id);
            }
        }
    }

    pub fn is_online(&self, player: i64) -> bool {
        self.conns.lock().expect("qulf").contains_key(&player)
    }

    /// Hozir ilovada turgan odamlar.
    pub fn ids(&self) -> Vec<i64> {
        self.conns.lock().expect("qulf").keys().copied().collect()
    }

    /// Hozir ilovada turganlar ismi bilan.
    pub fn people(&self) -> Vec<(i64, String)> {
        let mut list: Vec<_> = self.names.lock().expect("qulf").iter().map(|(id, n)| (*id, n.clone())).collect();
        list.sort_by(|a, b| a.1.cmp(&b.1));
        list
    }

    /// Hozir ilovada nechta odam bor.
    pub fn players(&self) -> usize {
        self.conns.lock().expect("qulf").len()
    }

    /// O'yinchining hamma ulanishlariga. Kamida bittasiga yetsa `true`.
    pub fn send(&self, player: i64, msg: &ServerMsg) -> bool {
        let list = self.conns.lock().expect("qulf").get(&player).cloned().unwrap_or_default();
        let mut sent = false;
        for c in &list {
            sent |= c.send(msg);
        }
        sent
    }
}
