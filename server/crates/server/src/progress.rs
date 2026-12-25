//! O'yinchi rivoji: 30 kunlik kalendar, daraja va tajriba (XP), bezaklar do'koni.
//!
//! - Kalendar: har kun kirib olganda navbatdagi kun mukofoti. Kun o'tkazib
//!   yuborilsa hisob to'xtab turadi (egasining qarori, 2026-12-21). 30-kuni
//!   sotilmaydigan karta orqasi ham beriladi.
//! - Tajriba: har tugagan o'yin uchun. Yangi darajada tanga (`level` yozuvi,
//!   kalit `level:<o'yinchi>:<daraja>`, ikki marta berilmaydi).
//! - Do'kon: stol va karta orqasi tangaga sotiladi (`shop` yozuvi, manfiy).
//!   Tanga pulga almashtirilmaydi. Tekshiruv: hamyonlar + muzlatilgan +
//!   komissiya + do'konga sarflangan = berilgan tangalar.
//!
//! Narxlar va miqdorlar sinov uchun, egasi bilan kelishiladi.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::bank::{pg_credit, Bank, BankError, Store};

/// 30 kunlik kalendar tangalari. 1-kun eski kunlik sovg'a bilan bir xil (500), 7, 14, 21 va 30-kunlar kattaroq.
pub static CALENDAR: [i64; 30] = [
    500, 550, 600, 650, 700, 750, 2_000, //
    800, 850, 900, 950, 1_000, 1_050, 3_000, //
    1_100, 1_150, 1_200, 1_250, 1_300, 1_350, 4_000, //
    1_400, 1_450, 1_500, 1_550, 1_600, 1_650, 1_700, 1_750, 7_500,
];
/// 30-kun bezagi: faqat kalendar orqali beriladi.
pub const CALENDAR_ITEM: &str = "back:tun";

/// Bezak turi: `table` (stol) yoki `back` (karta orqasi).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Table,
    Back,
}

pub struct CatalogItem {
    pub id: &'static str,
    pub kind: ItemKind,
    /// `None`: sotilmaydi (kalendar, do'st taklif qilish yoki viloyatlar jangi mukofoti).
    pub price: Option<i64>,
    /// Hammaga tekin va boshidan bor.
    pub free: bool,
}

const fn item(id: &'static str, kind: ItemKind, price: Option<i64>, free: bool) -> CatalogItem {
    CatalogItem { id, kind, price, free }
}

/// Nomlar Mini App'dagi `art.js` bilan bir xil (`table:firuza` → `TABLES` dagi `firuza`).
pub static CATALOG: [CatalogItem; 18] = [
    item("table:firuza", ItemKind::Table, None, true),
    item("table:zumrad", ItemKind::Table, Some(5_000), false),
    item("table:anor", ItemKind::Table, Some(8_000), false),
    item("table:tun", ItemKind::Table, Some(8_000), false),
    item("table:yongoq", ItemKind::Table, Some(12_000), false),
    item("table:qum", ItemKind::Table, Some(15_000), false),
    item("table:binafsha", ItemKind::Table, Some(20_000), false),
    item("table:kumush", ItemKind::Table, None, false),
    item("back:girih", ItemKind::Back, None, true),
    item("back:kok-girih", ItemKind::Back, Some(3_000), false),
    item("back:ikat", ItemKind::Back, Some(5_000), false),
    item("back:atlas", ItemKind::Back, Some(5_000), false),
    item("back:suzani", ItemKind::Back, Some(8_000), false),
    item("back:olmos", ItemKind::Back, Some(10_000), false),
    item("back:yol", ItemKind::Back, Some(12_000), false),
    item("back:tun", ItemKind::Back, None, false),
    item("back:dost", ItemKind::Back, None, false),
    item("back:toj", ItemKind::Back, None, false),
];
pub const DEFAULT_TABLE: &str = "table:firuza";
pub const DEFAULT_BACK: &str = "back:girih";

pub fn find(id: &str) -> Option<&'static CatalogItem> {
    CATALOG.iter().find(|c| c.id == id)
}

/// `level` darajaga yetish uchun jami tajriba: 2 → 100, 3 → 300, 4 → 600, …
pub fn level_floor(level: u32) -> i64 {
    let l = i64::from(level.max(1));
    50 * l * (l - 1)
}

pub fn level_of(xp: i64) -> u32 {
    let mut l = 1;
    while level_floor(l + 1) <= xp {
        l += 1;
    }
    l
}

/// Yangi darajaga chiqqanda beriladigan tanga.
pub fn level_reward(level: u32) -> i64 {
    500 * i64::from(level)
}

/// Bir o'yin uchun tajriba, tikish kattaroq bo'lsa biroz ko'proq. Bot bilan o'yin
/// tajriba bermaydi (egasining qarori, 2026-12-21): aks holda bot bilan o'ynab
/// daraja mukofoti orqali cheksiz tanga yig'ish mumkin edi.
pub fn game_xp(won: bool, with_humans: bool, stake: i64) -> i64 {
    if !with_humans {
        return 0;
    }
    let base = if won { 40 } else { 20 };
    base + (stake / 500).min(20)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Profile {
    pub xp: i64,
    pub level: u32,
    /// Joriy daraja boshlangan tajriba.
    pub level_xp: i64,
    /// Keyingi daraja uchun kerakli jami tajriba.
    pub next_xp: i64,
    pub table: String,
    pub back: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ShopItem {
    pub id: &'static str,
    pub kind: ItemKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,
    pub owned: bool,
}

/// Tugagan o'yindan keyin: qo'shilgan tajriba va (bo'lsa) yangi daraja mukofoti.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct XpGain {
    pub player: i64,
    pub gained: i64,
    pub profile: Profile,
    /// Yangi darajaga chiqdi: tanga mukofoti.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_up: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<i64>,
}

#[derive(Default)]
pub(crate) struct MemProgress {
    pub(crate) xp: HashMap<i64, i64>,
    pub(crate) items: HashSet<(i64, String)>,
    pub(crate) equip: HashMap<i64, (String, String)>,
    pub(crate) chat_ban: HashSet<i64>,
}

fn profile(xp: i64, table: Option<String>, back: Option<String>) -> Profile {
    let level = level_of(xp);
    Profile {
        xp,
        level,
        level_xp: level_floor(level),
        next_xp: level_floor(level + 1),
        table: table.unwrap_or_else(|| DEFAULT_TABLE.into()),
        back: back.unwrap_or_else(|| DEFAULT_BACK.into()),
    }
}

impl Bank {
    pub async fn profile(&self, player: i64) -> Result<Profile, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let p = &m.progress;
                let eq = p.equip.get(&player).cloned();
                Ok(profile(p.xp.get(&player).copied().unwrap_or(0), eq.clone().map(|e| e.0), eq.map(|e| e.1)))
            }
            Store::Pg(pool) => {
                let row: Option<(i64, Option<String>, Option<String>)> =
                    sqlx::query_as("select xp, table_skin, back_skin from players where id = $1")
                        .bind(player)
                        .fetch_optional(pool)
                        .await?;
                let (xp, t, b) = row.unwrap_or((0, None, None));
                Ok(profile(xp, t, b))
            }
        }
    }

    /// Do'kon: hamma bezaklar, qaysilari o'yinchida bor.
    pub async fn shop(&self, player: i64) -> Result<Vec<ShopItem>, BankError> {
        let owned: HashSet<String> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                m.progress.items.iter().filter(|(p, _)| *p == player).map(|(_, i)| i.clone()).collect()
            }
            Store::Pg(pool) => sqlx::query_scalar::<_, String>("select item from items where player_id = $1")
                .bind(player)
                .fetch_all(pool)
                .await?
                .into_iter()
                .collect(),
        };
        Ok(CATALOG
            .iter()
            .map(|c| ShopItem { id: c.id, kind: c.kind, price: c.price, owned: c.free || owned.contains(c.id) })
            .collect())
    }

    /// Bezak sotib olish. Allaqachon bor bo'lsa tanga yechilmaydi. Qaytadi: yangi balans.
    pub async fn buy(&self, player: i64, id: &str) -> Result<i64, BankError> {
        let c = find(id).ok_or(BankError::NotFound)?;
        let price = c.price.filter(|_| !c.free).ok_or(BankError::NotFound)?;
        let key = format!("shop:{player}:{id}");
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if !m.progress.items.contains(&(player, id.to_string())) {
                    m.credit(&key, "shop", Some(player), -price, None)?;
                    m.progress.items.insert((player, id.to_string()));
                }
                Ok(m.balances_of(player))
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let new: Option<String> = sqlx::query_scalar(
                    "insert into items (player_id, item) values ($1, $2) on conflict do nothing returning item",
                )
                .bind(player)
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
                if new.is_some() {
                    pg_credit(&mut tx, &key, "shop", Some(player), -price, None).await?;
                }
                let balance: i64 = sqlx::query_scalar("select balance from wallets where player_id = $1")
                    .bind(player)
                    .fetch_one(&mut *tx)
                    .await?;
                tx.commit().await?;
                Ok(balance)
            }
        }
    }

    /// Bezakni tanlash (o'yinchida bo'lishi kerak).
    pub async fn equip(&self, player: i64, id: &str) -> Result<Profile, BankError> {
        let c = find(id).ok_or(BankError::NotFound)?;
        let owned = c.free || self.shop(player).await?.iter().any(|s| s.id == id && s.owned);
        if !owned {
            return Err(BankError::NotFound);
        }
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let e = m.progress.equip.entry(player).or_insert_with(|| (DEFAULT_TABLE.into(), DEFAULT_BACK.into()));
                match c.kind {
                    ItemKind::Table => e.0 = id.into(),
                    ItemKind::Back => e.1 = id.into(),
                }
            }
            Store::Pg(pool) => {
                let sql = if c.kind == ItemKind::Table {
                    "update players set table_skin = $2 where id = $1"
                } else {
                    "update players set back_skin = $2 where id = $1"
                };
                sqlx::query(sql).bind(player).bind(id).execute(pool).await?;
            }
        }
        self.profile(player).await
    }

    /// Tugagan o'yin uchun tajriba qo'shish va yangi daraja mukofotini berish.
    pub async fn add_xp(&self, player: i64, gained: i64) -> Result<XpGain, BankError> {
        let (before, after) = match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let x = m.progress.xp.entry(player).or_insert(0);
                let before = *x;
                *x += gained;
                (before, *x)
            }
            Store::Pg(pool) => {
                let after: Option<i64> =
                    sqlx::query_scalar("update players set xp = xp + $2 where id = $1 returning xp")
                        .bind(player)
                        .bind(gained)
                        .fetch_optional(pool)
                        .await?;
                let after = after.ok_or(BankError::NotFound)?;
                (after - gained, after)
            }
        };
        let (from, to) = (level_of(before), level_of(after));
        let mut reward = 0;
        let mut balance = None;
        for lvl in from + 1..=to {
            let key = format!("level:{player}:{lvl}");
            let amount = level_reward(lvl);
            let got = match &self.store {
                Store::Memory(m) => m.lock().expect("qulf").credit(&key, "level", Some(player), amount, None)?,
                Store::Pg(pool) => {
                    let mut tx = pool.begin().await?;
                    let b = pg_credit(&mut tx, &key, "level", Some(player), amount, None).await?;
                    tx.commit().await?;
                    b
                }
            };
            if let Some(b) = got {
                reward += amount;
                balance = Some(b);
            }
        }
        Ok(XpGain {
            player,
            gained,
            profile: self.profile(player).await?,
            level_up: (reward > 0).then_some(reward),
            balance,
        })
    }

    pub async fn chat_banned(&self, player: i64) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").progress.chat_ban.contains(&player)),
            Store::Pg(pool) => Ok(sqlx::query_scalar::<_, bool>("select chat_banned from players where id = $1")
                .bind(player)
                .fetch_optional(pool)
                .await?
                .unwrap_or(false)),
        }
    }

    /// Admin: o'yinchiga chat taqiqi.
    pub async fn set_chat_ban(&self, player: i64, banned: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if banned {
                    m.progress.chat_ban.insert(player);
                } else {
                    m.progress.chat_ban.remove(&player);
                }
            }
            Store::Pg(pool) => {
                sqlx::query("update players set chat_banned = $2 where id = $1")
                    .bind(player)
                    .bind(banned)
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }
}

// ---------- o'yin ichidagi chat ----------

/// Tayyor iboralar (mijoz tilga qarab ko'rsatadi): `p:<raqam>`.
pub const PHRASES: usize = 8;
/// Raqibga otiladigan narsalar: `t:<narsa>:<o'rin>` (mijoz uchib borishini ko'rsatadi).
pub const THROWS: [&str; 6] = ["tomato", "egg", "rose", "kiss", "tea", "crown"];
pub const CHAT_MAX: usize = 100;

/// Chat matnini tozalash: bo'sh joylar, uzunlik, so'kinishlar yulduzcha bilan.
/// `None`: yuboriladigan narsa qolmadi.
pub fn clean_chat(text: &str) -> Option<String> {
    let t: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let t: String = t.chars().filter(|c| !c.is_control()).take(CHAT_MAX).collect();
    if t.is_empty() {
        return None;
    }
    if let Some(n) = t.strip_prefix("p:") {
        return n.parse::<usize>().ok().filter(|&n| n < PHRASES).map(|_| t.clone());
    }
    if let Some((item, seat)) = t.strip_prefix("t:").and_then(|r| r.split_once(':')) {
        let ok = THROWS.contains(&item) && seat.parse::<usize>().is_ok_and(|s| s < 4);
        return ok.then(|| t.clone());
    }
    Some(mask_bad(&t))
}

/// Qisqa ro'yxat (o'zbek, rus, ingliz). Kerak bo'lsa kengaytiriladi.
const BAD: [&str; 14] =
    ["сука", "блят", "бляд", "хуй", "хуе", "пизд", "ебат", "ебан", "fuck", "shit", "bitch", "jalab", "qanjiq", "skay"];

fn mask_bad(t: &str) -> String {
    t.split(' ')
        .map(|w| {
            let low = w.to_lowercase();
            if BAD.iter().any(|b| low.contains(b)) {
                "*".repeat(w.chars().count().min(8))
            } else {
                w.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!((level_of(0), level_of(99), level_of(100), level_of(300), level_of(599)), (1, 1, 2, 3, 3));
        assert_eq!(level_floor(2), 100);
    }

    #[test]
    fn bot_games_give_no_xp() {
        assert_eq!((game_xp(true, false, 0), game_xp(false, false, 0)), (0, 0));
        assert_eq!((game_xp(true, true, 0), game_xp(false, true, 0), game_xp(true, true, 50_000)), (40, 20, 60));
    }

    #[test]
    fn chat_cleaning() {
        assert_eq!(clean_chat("  salom   do'st "), Some("salom do'st".into()));
        assert_eq!(clean_chat("p:3"), Some("p:3".into()));
        assert_eq!(clean_chat("p:99"), None);
        assert_eq!(clean_chat("t:rose:2"), Some("t:rose:2".into()));
        assert_eq!((clean_chat("t:bomba:1"), clean_chat("t:egg:4"), clean_chat("t:egg:x")), (None, None, None));
        assert_eq!(clean_chat("   "), None);
        assert_eq!(clean_chat("ну ты сука"), Some("ну ты ****".into()));
        assert_eq!(clean_chat(&"a".repeat(300)).map(|s| s.len()), Some(CHAT_MAX));
    }

    #[test]
    fn catalog_ids_unique() {
        let ids: HashSet<&str> = CATALOG.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), CATALOG.len());
        assert!(find(CALENDAR_ITEM).is_some_and(|c| c.price.is_none()));
    }
}
