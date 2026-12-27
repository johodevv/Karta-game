//! Server yangilanganda o'yinlar uzilmasligi uchun: o'chayotgan nusxa ochiq stollarni bazaga yozib
//! qo'yadi, yangi nusxa ularni o'sha joyidan davom ettiradi. O'yinchi faqat bir-ikki soniyalik qayta
//! ulanishni sezadi.
//!
//! Render avval yangi nusxani ishga tushiradi, keyin eskisiga SIGTERM yuboradi. Yangi nusxa shu
//! payt eskisining stollarini kutib turadi (`announce`, `take_over`). Tikishlar butun yo'l davomida
//! muzlagan holda bazada turadi; stolni davom ettirib bo'lmasa egalariga qaytadi.
//!
//! Kutib turgan nusxa bo'lmasa (server shunchaki to'xtadi yoki bu imkoniyati yo'q eski versiyaga
//! qaytarildi) tikishli stollar qoldirilmaydi: tangalar darhol egalariga qaytadi.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::{sleep, Instant};

use crate::bank::{unix_now, Bank, BankError, Store};
use crate::registry::Registry;

/// Ishga tushgandan keyin eski nusxaning stollari shuncha vaqt sinchiklab kutiladi.
pub const WATCH: Duration = Duration::from_secs(180);
const POLL: Duration = Duration::from_secs(1);
/// Bundan eski stol davom ettirilmaydi: o'yinchilar allaqachon ketgan (server uzoq yotib qolgan).
const KEEP_SECS: i64 = 15 * 60;

/// Yozib olingan stol (`TableState::save`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedTable {
    pub uid: String,
    pub code: String,
    /// JSON.
    pub state: String,
}

/// Bazadan olingan stol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenTable {
    pub table: SavedTable,
    /// Shu stolda muzlagan tikish bor.
    pub held: bool,
    pub age_s: i64,
}

impl TakenTable {
    pub fn fresh(&self) -> bool {
        self.age_s <= KEEP_SECS
    }
}

/// Xotiradagi daftarda (sinov) saqlangan stollar.
#[derive(Default)]
pub(crate) struct MemSaved {
    list: Vec<(SavedTable, String, i64)>,
    heirs: Vec<(String, i64)>,
}

impl MemSaved {
    pub(crate) fn uids(&self) -> HashSet<String> {
        self.list.iter().map(|(t, ..)| t.uid.clone()).collect()
    }
}

impl Bank {
    /// Shu nusxa `WATCH` davomida eski nusxaning stollarini kutadi. Port ochilishidan oldin yoziladi:
    /// eski nusxa o'chirilganda kim kutayotganini biladi.
    pub async fn announce(&self) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let until = unix_now() + WATCH.as_secs() as i64;
                m.lock().expect("qulf").saved.heirs.push((self.instance().to_string(), until));
            }
            Store::Pg(pool) => {
                sqlx::query("delete from table_heirs where until < now()").execute(pool).await?;
                sqlx::query("insert into table_heirs (instance, until) values ($1, now() + make_interval(secs => $2))")
                    .bind(self.instance())
                    .bind(WATCH.as_secs_f64())
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }

    /// Shu nusxa o'chyapti va endi stol qabul qilmaydi. Qaytadi: undan keyin ishga tushgan boshqa nusxa
    /// stollarni kutib turibdimi.
    pub async fn retire(&self) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let heirs = &mut m.lock().expect("qulf").saved.heirs;
                let own = heirs.iter().position(|(i, _)| i == self.instance());
                let ready = heirs[own.map_or(0, |i| i + 1)..].iter().any(|(_, until)| *until > unix_now());
                heirs.retain(|(i, _)| i != self.instance());
                Ok(ready)
            }
            Store::Pg(pool) => Ok(sqlx::query_scalar(
                "with own as (delete from table_heirs where instance = $1 returning until)
                 select exists (
                     select 1 from table_heirs
                     where instance <> $1 and until > greatest(now(), (select until from own))
                 )",
            )
            .bind(self.instance())
            .fetch_one(pool)
            .await?),
        }
    }

    /// Ochiq stollarni yangi nusxaga qoldirish.
    pub async fn save_tables(&self, list: &[SavedTable]) -> Result<(), BankError> {
        if list.is_empty() {
            return Ok(());
        }
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                m.saved.list.extend(list.iter().map(|t| (t.clone(), self.instance().to_string(), unix_now())));
            }
            Store::Pg(pool) => {
                let pick = |f: fn(&SavedTable) -> &String| list.iter().map(|t| f(t).clone()).collect::<Vec<String>>();
                sqlx::query(
                    "insert into saved_tables (uid, code, state, instance)
                     select uid, code, state::jsonb, $4 from unnest($1::text[], $2::text[], $3::text[]) t (uid, code, state)
                     on conflict (uid) do update set state = excluded.state, instance = excluded.instance, saved_at = now()",
                )
                .bind(pick(|t| &t.uid))
                .bind(pick(|t| &t.code))
                .bind(pick(|t| &t.state))
                .bind(self.instance())
                .execute(pool)
                .await?;
            }
        }
        Ok(())
    }

    /// Boshqa nusxa qoldirgan stollarni olish (`code` berilsa faqat shuni). Har stol faqat bir marta
    /// beriladi, muzlagan tikishlari shu nusxaga o'tadi. O'zi qoldirganini o'zi qaytarib olmaydi.
    pub async fn take_tables(&self, code: Option<&str>) -> Result<Vec<TakenTable>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let (taken, rest) = std::mem::take(&mut m.saved.list)
                    .into_iter()
                    .partition::<Vec<_>, _>(|(t, from, _)| from != self.instance() && code.is_none_or(|c| t.code == c));
                m.saved.list = rest;
                let out = taken.into_iter().map(|(table, _, at)| {
                    let held = m.adopt(&table.uid, self.instance());
                    TakenTable { table, held, age_s: unix_now() - at }
                });
                Ok(out.collect())
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let rows: Vec<(String, String, String, i64)> = sqlx::query_as(
                    "delete from saved_tables where instance <> $2 and ($1::text is null or code = $1)
                     returning uid, code, state::text, extract(epoch from now() - saved_at)::bigint",
                )
                .bind(code)
                .bind(self.instance())
                .fetch_all(&mut *tx)
                .await?;
                if rows.is_empty() {
                    return Ok(Vec::new());
                }
                let uids: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
                let held: HashSet<String> = sqlx::query_scalar(
                    "update escrows set instance = $2 where table_uid = any($1) and status = 'held' returning table_uid",
                )
                .bind(&uids)
                .bind(self.instance())
                .fetch_all(&mut *tx)
                .await?
                .into_iter()
                .collect();
                tx.commit().await?;
                Ok(rows
                    .into_iter()
                    .map(|(uid, code, state, age_s)| TakenTable {
                        held: held.contains(&uid),
                        table: SavedTable { uid, code, state },
                        age_s,
                    })
                    .collect())
            }
        }
    }
}

/// Server o'chyapti (SIGTERM): ochiq stollar yangi nusxaga qoldiriladi, qolgan tikishlar egalariga qaytadi.
pub async fn hand_over(registry: &Registry, bank: &Bank) {
    // Shu paytdan boshlab yangi tikish olinmaydi va ulanishlardan kelgan xabarlar bajarilmaydi:
    // yo'lda qolgan yurishni ilova yangi nusxaga qayta yuboradi.
    bank.close();
    let heir = bank.retire().await.unwrap_or(false);
    let tables = registry.freeze(heir).await;
    match bank.save_tables(&tables).await {
        Ok(()) => tracing::info!(count = tables.len(), heir, "ochiq stollar yangi nusxaga qoldirildi"),
        Err(e) => tracing::error!(error = ?e, count = tables.len(), "ochiq stollarni yozib bo'lmadi"),
    }
    match bank.refund_own().await {
        Ok(list) => tracing::info!(count = list.len(), "tikishlar qaytarildi"),
        Err(e) => tracing::error!(error = ?e, "tikishlarni qaytarib bo'lmadi"),
    }
    registry.close_group_posts().await;
}

/// Server ishga tushdi: eski nusxa qoldirgan stollar yig'ib olinadi. Avval har soniyada; eski nusxa
/// kutilganidan kech o'chsa ham stol va tikish qolib ketmasligi uchun yana bir soat ora-orada qaraladi.
/// Undan keyin to'xtaydi: bo'sh turgan baza bekorga uyg'otilmaydi.
pub async fn take_over(registry: Arc<Registry>, bank: Bank) {
    let start = Instant::now();
    let mut wait = POLL;
    while !bank.is_closing() && wait < Duration::from_secs(3600) {
        registry.revive(None).await;
        sleep(wait).await;
        if start.elapsed() > WATCH {
            wait = (wait * 2).max(Duration::from_secs(60));
        }
    }
}
