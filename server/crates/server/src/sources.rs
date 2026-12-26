//! Reklama havolalari: har kanalga alohida havola. Qaysi kanaldan nechta odam kelgani admin panelda
//! ko'rinadi, pullik reklamani qayerga berishni shu hisob aytadi.
//!
//! - Havola: `t.me/<bot>?start=k_<KOD>`. Bosgan odamga odatdagi salom boradi, kod faqat hisob uchun.
//! - Bir odam bir havolada bir marta sanaladi. «Yangi»: o'yinni hali ochmagan va boshqa kanal havolasi
//!   bilan ham yangi bo'lib sanalmagan, ya'ni bir odam ikki kanalga yozilmaydi.
//! - Havola o'chirilsa hisobi ko'rinmaydi, lekin kanaldagi eski post o'yinni ochishda davom etadi.

use std::collections::HashMap;

use serde::Serialize;

use crate::bank::{Bank, BankError, Store};
use crate::registry::{normalize_code, random_code};

/// Havola nomi (kanal nomi) shuncha belgidan oshmaydi.
const MAX_NAME: usize = 40;

/// Havola va u orqali kelganlar hisobi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Source {
    pub id: i32,
    pub name: String,
    pub code: String,
    /// Havola bilan botga kelgan odamlar.
    pub came: i64,
    /// Shulardan o'yinga birinchi marta kelganlari.
    pub fresh: i64,
    /// Yangi kelib, kamida bitta o'yinni oxirigacha o'ynaganlari.
    pub played: i64,
}

type SourceRow = (i32, String, String, i64, i64, i64);

struct MemSource {
    id: i32,
    name: String,
    code: String,
    active: bool,
    /// Kelgan odam va u yangi edimi.
    visits: HashMap<i64, bool>,
}

#[derive(Default)]
pub(crate) struct MemSources(Vec<MemSource>);

/// `/start` qiymatidagi reklama kodi: `k_ABC234`.
pub fn source_code(arg: &str) -> Option<String> {
    normalize_code(arg.strip_prefix("k_")?)
}

/// Admin yozgan nom: bitta qator, ortiqcha bo'shliqlarsiz. Bo'sh bo'lsa `None`.
pub fn source_name(raw: &str) -> Option<String> {
    let words = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = words.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    let name = name.trim_end().to_string();
    (!name.is_empty()).then_some(name)
}

impl Bank {
    /// Havolalar va hisobi, yangisi tepada.
    pub async fn sources(&self) -> Result<Vec<Source>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let live = m.sources.0.iter().rev().filter(|s| s.active);
                Ok(live
                    .map(|s| {
                        let fresh = || s.visits.iter().filter(|(_, fresh)| **fresh).map(|(who, _)| *who);
                        Source {
                            id: s.id,
                            name: s.name.clone(),
                            code: s.code.clone(),
                            came: s.visits.len() as i64,
                            fresh: fresh().count() as i64,
                            played: fresh().filter(|&who| m.friends.games(who) > 0).count() as i64,
                        }
                    })
                    .collect())
            }
            Store::Pg(pool) => {
                let rows: Vec<SourceRow> = sqlx::query_as(
                    "select s.id, s.name, s.code, count(v.player_id),
                            count(*) filter (where v.fresh), count(*) filter (where v.fresh and p.games > 0)
                       from sources s
                       left join source_visits v on v.source_id = s.id
                       left join players p on p.id = v.player_id
                      where s.active group by s.id order by s.id desc",
                )
                .fetch_all(pool)
                .await?;
                let from = |(id, name, code, came, fresh, played)| Source { id, name, code, came, fresh, played };
                Ok(rows.into_iter().map(from).collect())
            }
        }
    }

    /// Yangi havola. Shu nomdagisi turgan bo'lsa ikkinchisi ochilmaydi (tugma ikki marta bosilgan).
    pub async fn add_source(&self, name: &str, by: i64) -> Result<(), BankError> {
        let same = name.to_lowercase();
        if self.sources().await?.iter().any(|s| s.name.to_lowercase() == same) {
            return Ok(());
        }
        let code = random_code();
        match &self.store {
            Store::Memory(m) => {
                let list = &mut m.lock().expect("qulf").sources.0;
                let id = list.len() as i32 + 1;
                list.push(MemSource { id, name: name.into(), code, active: true, visits: HashMap::new() });
            }
            Store::Pg(pool) => {
                sqlx::query("insert into sources (code, name, created_by) values ($1, $2, $3)")
                    .bind(code)
                    .bind(name)
                    .bind(by)
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }

    pub async fn remove_source(&self, id: i32) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let list = &mut m.lock().expect("qulf").sources.0;
                list.iter_mut().filter(|s| s.id == id).for_each(|s| s.active = false);
            }
            Store::Pg(pool) => {
                sqlx::query("update sources set active = false where id = $1").bind(id).execute(pool).await?;
            }
        }
        Ok(())
    }

    /// Odam havolani bosib botga keldi. O'yinga kirishidan oldin yoziladi: yangi ekani shunda bilinadi.
    pub async fn source_visit(&self, code: &str, player: i64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = &mut *m.lock().expect("qulf");
                let list = &mut m.sources.0;
                let known =
                    m.players.contains_key(&player) || list.iter().any(|s| s.visits.get(&player) == Some(&true));
                if let Some(s) = list.iter_mut().find(|s| s.active && s.code == code) {
                    s.visits.entry(player).or_insert(!known);
                }
            }
            Store::Pg(pool) => {
                sqlx::query(
                    "insert into source_visits (source_id, player_id, fresh)
                     select id, $2, not exists (select 1 from players where id = $2)
                                and not exists (select 1 from source_visits where player_id = $2 and fresh)
                       from sources where code = $1 and active
                     on conflict do nothing",
                )
                .bind(code)
                .bind(player)
                .execute(pool)
                .await?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_come_from_start_links() {
        assert_eq!(source_code("k_ab23cd").as_deref(), Some("AB23CD"));
        for other in ["", "k_", "k_AB23C", "k_AB23CO1", "K_AB23CD", "AB23CD", "ref_5", "viloyat", "join_AB23CD"] {
            assert_eq!(source_code(other), None, "{other}");
        }
        assert_eq!(source_code(&format!("k_{}", random_code())).map(|c| c.len()), Some(6));
    }

    #[test]
    fn names_are_one_short_line() {
        assert_eq!(source_name("  @samarqand_24 \n kanali\t").as_deref(), Some("@samarqand_24 kanali"));
        assert_eq!(source_name("Toshkent\u{0} 💬").as_deref(), Some("Toshkent 💬"));
        assert_eq!(source_name(&"ab ".repeat(30)).map(|n| n.chars().count()), Some(40));
        assert_eq!((source_name(" \n "), source_name("\u{1}")), (None, None));
    }
}
