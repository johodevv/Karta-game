//! Admin panel ma'lumotlari: adminlar, obuna vazifalari (kanal va guruhlar)
//! va statistika. Tanga daftari bilan bir bazada: `Bank` orqali.
//!
//! Egalar `ADMIN_IDS` muhit o'zgaruvchisidan keladi va olib tashlanmaydi.
//! Ular boshqa adminlarni qo'shadi va o'chiradi. Adminlar statistikani
//! ko'radi va kanallarni boshqaradi.

use serde::Serialize;

use crate::bank::{unix_now, Bank, BankError, Store, MINTED};

/// Bir o'yinchiga beriladigan eng katta obuna mukofoti.
pub const MAX_REWARD: i64 = 100_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlayerRow {
    pub id: i64,
    pub name: String,
    pub username: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AdminRow {
    pub id: i64,
    pub name: String,
    pub username: Option<String>,
    /// `ADMIN_IDS` dagi ega: o'chirib bo'lmaydi.
    pub owner: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Channel {
    pub id: i64,
    pub chat_id: i64,
    /// `channel`, `group` yoki `supergroup`.
    pub kind: String,
    pub title: String,
    pub username: Option<String>,
    pub link: String,
    pub reward: i64,
    pub active: bool,
    /// Majburiy: a'zo bo'lmagan o'yinchi stolga o'tira olmaydi.
    pub required: bool,
    /// Mukofot olgan o'yinchilar soni.
    pub claimed: i64,
}

/// O'yinchiga ko'rinadigan vazifa.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Task {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub link: String,
    pub reward: i64,
    pub done: bool,
}

/// O'yin belgisini telefon ekraniga qo'ygani uchun bir martalik mukofot. Qo'yilganini faqat Telegram
/// ilovasi biladi, server tekshira olmaydi: shuning uchun mukofot kichik.
pub const ICON_REWARD: i64 = 1_000;

/// Telefon ekraniga belgi qo'yish vazifasi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct IconTask {
    pub reward: i64,
    pub done: bool,
}

/// Telegram'dan tekshirib olingan yangi kanal yoki guruh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewChannel {
    pub chat_id: i64,
    pub kind: String,
    pub title: String,
    pub username: Option<String>,
    pub link: String,
    pub reward: i64,
}

/// Tugagan o'yin (statistika uchun).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameRecord {
    pub code: String,
    pub game: String,
    pub mode: String,
    pub stake: i64,
    pub players: i32,
    pub humans: i32,
    pub commission: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Stats {
    pub players: i64,
    pub players_new_24h: i64,
    pub active_24h: i64,
    pub active_7d: i64,
    pub games_total: i64,
    pub games_24h: i64,
    pub stake_games_24h: i64,
    /// O'yinchilar hamyonidagi tangalar.
    pub coins_wallets: i64,
    /// Stollarda muzlatilgan tangalar.
    pub coins_held: i64,
    pub commission_total: i64,
    pub commission_24h: i64,
    /// Bonus va vazifalar orqali berilgan jami tanga.
    pub minted_total: i64,
    pub tasks_total: i64,
    pub tasks_24h: i64,
    /// Do'st havolasi bilan kelganlar va ulardan o'ynab, mukofot olib kelganlari.
    pub invited: i64,
    pub invited_active: i64,
    /// Hozir ulangan (server o'zi to'ldiradi).
    pub online: i64,
    /// Hozir ochiq stollar (server o'zi to'ldiradi).
    pub tables: i64,
}

/// Xotiradagi daftar uchun admin ma'lumotlari.
#[derive(Default)]
pub(crate) struct MemAdmin {
    admins: Vec<i64>,
    channels: Vec<Channel>,
    games: Vec<(GameRecord, i64)>,
}

fn task_key(channel: i64, player: i64) -> String {
    format!("task:{channel}:{player}")
}

fn icon_key(player: i64) -> String {
    format!("icon:{player}")
}

/// Qidiruv so'rovi: raqam, `@username` yoki ism bo'lagi.
fn query_parts(q: &str) -> (Option<i64>, String) {
    let q = q.trim();
    let id = q.parse::<i64>().ok();
    let text = q.trim_start_matches('@').to_lowercase();
    (id, text)
}

/// Statistika so'rovining 16 ta ustuni, `Stats` tartibida.
type StatsRow = (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64);

type ChannelRow = (i64, i64, String, String, Option<String>, String, i64, bool, i64, bool);

fn channel_from(r: ChannelRow) -> Channel {
    Channel {
        id: r.0,
        chat_id: r.1,
        kind: r.2,
        title: r.3,
        username: r.4,
        link: r.5,
        reward: r.6,
        active: r.7,
        claimed: r.8,
        required: r.9,
    }
}

const CHANNELS_SQL: &str = "select c.id, c.chat_id, c.kind, c.title, c.username, c.link, c.reward, c.active,
       (select count(*) from ledger l where l.key like 'task:' || c.id || ':%')::bigint, c.required
     from channels c order by c.id";

impl Bank {
    /// Bazadagi admin (egalar bu yerda emas).
    pub async fn is_admin(&self, player: i64) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").admin.admins.contains(&player)),
            Store::Pg(pool) => {
                let found: Option<i64> = sqlx::query_scalar("select player_id from admins where player_id = $1")
                    .bind(player)
                    .fetch_optional(pool)
                    .await?;
                Ok(found.is_some())
            }
        }
    }

    /// Egalar va adminlar ro'yxati.
    pub async fn admins(&self, owners: &[i64]) -> Result<Vec<AdminRow>, BankError> {
        let rows: Vec<(i64, Option<String>, Option<String>)> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut ids: Vec<i64> = owners.to_vec();
                ids.extend(m.admin.admins.iter().filter(|a| !owners.contains(a)));
                ids.into_iter()
                    .map(|id| {
                        let p = m.players.get(&id);
                        (id, p.map(|p| p.name.clone()), p.and_then(|p| p.username.clone()))
                    })
                    .collect()
            }
            Store::Pg(pool) => {
                sqlx::query_as(
                    "select ids.id, p.name, p.username
                     from (select unnest($1::bigint[]) as id union select player_id from admins) ids
                     left join players p on p.id = ids.id
                     order by ids.id",
                )
                .bind(owners)
                .fetch_all(pool)
                .await?
            }
        };
        let mut out: Vec<AdminRow> = rows
            .into_iter()
            .map(|(id, name, username)| AdminRow {
                id,
                name: name.unwrap_or_else(|| id.to_string()),
                username,
                owner: owners.contains(&id),
            })
            .collect();
        out.sort_by_key(|a| (!a.owner, a.id));
        Ok(out)
    }

    /// Admin qo'shish. O'yinchi Mini App'ni kamida bir marta ochgan bo'lishi kerak.
    pub async fn add_admin(&self, player: i64, by: i64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if !m.players.contains_key(&player) {
                    return Err(BankError::NotFound);
                }
                if !m.admin.admins.contains(&player) {
                    m.admin.admins.push(player);
                }
                Ok(())
            }
            Store::Pg(pool) => {
                let exists: Option<i64> = sqlx::query_scalar("select id from players where id = $1")
                    .bind(player)
                    .fetch_optional(pool)
                    .await?;
                if exists.is_none() {
                    return Err(BankError::NotFound);
                }
                sqlx::query("insert into admins (player_id, added_by) values ($1, $2) on conflict do nothing")
                    .bind(player)
                    .bind(by)
                    .execute(pool)
                    .await?;
                Ok(())
            }
        }
    }

    pub async fn remove_admin(&self, player: i64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                m.lock().expect("qulf").admin.admins.retain(|&a| a != player);
                Ok(())
            }
            Store::Pg(pool) => {
                sqlx::query("delete from admins where player_id = $1").bind(player).execute(pool).await?;
                Ok(())
            }
        }
    }

    /// O'yinchini topish: Telegram raqami, `@username` yoki ism bo'yicha.
    pub async fn find_players(&self, query: &str) -> Result<Vec<PlayerRow>, BankError> {
        let (id, text) = query_parts(query);
        if id.is_none() && text.chars().count() < 2 {
            return Ok(Vec::new());
        }
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut out: Vec<PlayerRow> = m
                    .players
                    .iter()
                    .filter(|(pid, p)| {
                        Some(**pid) == id
                            || p.username.as_deref().is_some_and(|u| u.to_lowercase().starts_with(&text))
                            || p.name.to_lowercase().contains(&text)
                    })
                    .map(|(pid, p)| PlayerRow { id: *pid, name: p.name.clone(), username: p.username.clone() })
                    .collect();
                out.sort_by_key(|p| p.id);
                out.truncate(10);
                Ok(out)
            }
            Store::Pg(pool) => {
                // LIKE belgilarini ekranlash (Postgres'da standart ekran belgisi `\`).
                let esc = text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
                let like = format!("{esc}%");
                let contains = format!("%{}", like);
                let rows: Vec<(i64, String, Option<String>)> = sqlx::query_as(
                    "select id, name, username from players
                     where id = $1 or lower(username) like $2 or lower(name) like $3
                     order by last_seen desc limit 10",
                )
                .bind(id.unwrap_or(0))
                .bind(&like)
                .bind(&contains)
                .fetch_all(pool)
                .await?;
                Ok(rows.into_iter().map(|(id, name, username)| PlayerRow { id, name, username }).collect())
            }
        }
    }

    pub async fn channels(&self) -> Result<Vec<Channel>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                Ok(m.admin
                    .channels
                    .iter()
                    .map(|c| {
                        let prefix = format!("task:{}:", c.id);
                        let claimed = m.keys.iter().filter(|k| k.starts_with(&prefix)).count() as i64;
                        Channel { claimed, ..c.clone() }
                    })
                    .collect())
            }
            Store::Pg(pool) => {
                let rows: Vec<ChannelRow> = sqlx::query_as(CHANNELS_SQL).fetch_all(pool).await?;
                Ok(rows.into_iter().map(channel_from).collect())
            }
        }
    }

    pub async fn channel(&self, id: i64) -> Result<Option<Channel>, BankError> {
        Ok(self.channels().await?.into_iter().find(|c| c.id == id))
    }

    /// Kanal yoki guruh qo'shish. Shu chat oldin qo'shilgan bo'lsa yangilanadi va yoqiladi.
    pub async fn add_channel(&self, c: &NewChannel, by: i64) -> Result<Channel, BankError> {
        let reward = c.reward.clamp(0, MAX_REWARD);
        let id = match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let list = &mut m.admin.channels;
                let next = list.len() as i64 + 1;
                let entry = match list.iter_mut().find(|x| x.chat_id == c.chat_id) {
                    Some(x) => x,
                    None => {
                        list.push(Channel {
                            id: next,
                            chat_id: c.chat_id,
                            kind: String::new(),
                            title: String::new(),
                            username: None,
                            link: String::new(),
                            reward: 0,
                            active: true,
                            required: false,
                            claimed: 0,
                        });
                        list.last_mut().expect("qo'shildi")
                    }
                };
                entry.kind = c.kind.clone();
                entry.title = c.title.clone();
                entry.username = c.username.clone();
                entry.link = c.link.clone();
                entry.reward = reward;
                entry.active = true;
                entry.id
            }
            Store::Pg(pool) => {
                sqlx::query_scalar(
                    "insert into channels (chat_id, kind, title, username, link, reward, added_by)
                     values ($1, $2, $3, $4, $5, $6, $7)
                     on conflict (chat_id) do update set kind = excluded.kind, title = excluded.title,
                        username = excluded.username, link = excluded.link, reward = excluded.reward, active = true
                     returning id",
                )
                .bind(c.chat_id)
                .bind(&c.kind)
                .bind(&c.title)
                .bind(&c.username)
                .bind(&c.link)
                .bind(reward)
                .bind(by)
                .fetch_one(pool)
                .await?
            }
        };
        self.channel(id).await?.ok_or(BankError::NotFound)
    }

    /// Kanalni yoqish/o'chirish, mukofotini o'zgartirish va majburiy qilish.
    /// `required` berilmasa (eski mijoz) o'zgarmaydi.
    pub async fn set_channel(
        &self,
        id: i64,
        active: bool,
        reward: i64,
        required: Option<bool>,
    ) -> Result<(), BankError> {
        let reward = reward.clamp(0, MAX_REWARD);
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let c = m.admin.channels.iter_mut().find(|c| c.id == id).ok_or(BankError::NotFound)?;
                c.active = active;
                c.reward = reward;
                if let Some(r) = required {
                    c.required = r;
                }
                Ok(())
            }
            Store::Pg(pool) => {
                let done = sqlx::query(
                    "update channels set active = $2, reward = $3, required = coalesce($4, required) where id = $1",
                )
                .bind(id)
                .bind(active)
                .bind(reward)
                .bind(required)
                .execute(pool)
                .await?;
                if done.rows_affected() == 0 {
                    return Err(BankError::NotFound);
                }
                Ok(())
            }
        }
    }

    /// Majburiy (va yoqilgan) kanallar.
    pub async fn required_channels(&self) -> Result<Vec<Channel>, BankError> {
        Ok(self.channels().await?.into_iter().filter(|c| c.active && c.required).collect())
    }

    /// O'yinchi uchun faol vazifalar.
    pub async fn tasks(&self, player: i64) -> Result<Vec<Task>, BankError> {
        let list = self.channels().await?;
        let done: Vec<bool> = match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                list.iter().map(|c| m.keys.contains(&task_key(c.id, player))).collect()
            }
            Store::Pg(pool) => {
                let keys: Vec<String> = list.iter().map(|c| task_key(c.id, player)).collect();
                let found: Vec<String> = sqlx::query_scalar("select key from ledger where key = any($1)")
                    .bind(&keys)
                    .fetch_all(pool)
                    .await?;
                keys.iter().map(|k| found.contains(k)).collect()
            }
        };
        Ok(list
            .into_iter()
            .zip(done)
            .filter(|(c, done)| c.active || *done)
            .map(|(c, done)| Task { id: c.id, kind: c.kind, title: c.title, link: c.link, reward: c.reward, done })
            .collect())
    }

    /// Obuna tasdiqlandi: mukofot bir marta. Qaytadi: yangi balans yoki
    /// `None` (oldin olingan).
    pub async fn claim_task(&self, channel: i64, player: i64, reward: i64) -> Result<Option<i64>, BankError> {
        let key = task_key(channel, player);
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                if m.keys.contains(&key) {
                    return Ok(None);
                }
                m.credit(&key, "task", Some(player), reward, None)
            }
            Store::Pg(pool) => {
                let mut tx = pool.begin().await?;
                let b = crate::bank::pg_credit(&mut tx, &key, "task", Some(player), reward, None).await?;
                tx.commit().await?;
                Ok(b)
            }
        }
    }

    pub async fn icon_task(&self, player: i64) -> Result<IconTask, BankError> {
        let key = icon_key(player);
        let done = match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").keys.contains(&key),
            Store::Pg(pool) => {
                sqlx::query_scalar("select exists(select 1 from ledger where key = $1)")
                    .bind(&key)
                    .fetch_one(pool)
                    .await?
            }
        };
        Ok(IconTask { reward: ICON_REWARD, done })
    }

    /// Belgi telefon ekraniga qo'yildi. Qaytadi: yangi balans yoki `None` (oldin olingan).
    pub async fn claim_icon(&self, player: i64) -> Result<Option<i64>, BankError> {
        self.grant(&icon_key(player), "icon", player, ICON_REWARD, None).await
    }

    pub async fn record_game(&self, g: &GameRecord) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                m.lock().expect("qulf").admin.games.push((g.clone(), unix_now()));
                Ok(())
            }
            Store::Pg(pool) => {
                sqlx::query(
                    "insert into games (table_code, game, mode, stake, players, humans, commission)
                     values ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(&g.code)
                .bind(&g.game)
                .bind(&g.mode)
                .bind(g.stake)
                .bind(g.players)
                .bind(g.humans)
                .bind(g.commission)
                .execute(pool)
                .await?;
                Ok(())
            }
        }
    }

    pub async fn stats(&self) -> Result<Stats, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let now = unix_now();
                let day = now - 86_400;
                let week = now - 7 * 86_400;
                let (wallets, held, house) = m.balances();
                let sum_kind = |kinds: &[&str], since: i64| -> (i64, i64) {
                    let rows = m.ledger.iter().filter(|(_, e)| kinds.contains(&e.kind.as_str()) && e.at >= since);
                    rows.fold((0, 0), |(n, s), (_, e)| (n + 1, s + e.amount))
                };
                Ok(Stats {
                    players: m.players.len() as i64,
                    players_new_24h: m.players.values().filter(|p| p.created >= day).count() as i64,
                    active_24h: m.players.values().filter(|p| p.seen >= day).count() as i64,
                    active_7d: m.players.values().filter(|p| p.seen >= week).count() as i64,
                    games_total: m.admin.games.len() as i64,
                    games_24h: m.admin.games.iter().filter(|g| g.1 >= day).count() as i64,
                    stake_games_24h: m.admin.games.iter().filter(|g| g.1 >= day && g.0.stake > 0).count() as i64,
                    coins_wallets: wallets,
                    coins_held: held,
                    commission_total: house,
                    commission_24h: sum_kind(&["fee"], day).1,
                    minted_total: sum_kind(&MINTED, 0).1,
                    tasks_total: sum_kind(&["task"], 0).0,
                    tasks_24h: sum_kind(&["task"], day).0,
                    invited: m.friends.invited().0,
                    invited_active: m.friends.invited().1,
                    online: 0,
                    tables: 0,
                })
            }
            Store::Pg(pool) => {
                let r: StatsRow = sqlx::query_as(
                    "select
                       (select count(*) from players)::bigint,
                       (select count(*) from players where created_at > now() - interval '1 day')::bigint,
                       (select count(*) from players where last_seen > now() - interval '1 day')::bigint,
                       (select count(*) from players where last_seen > now() - interval '7 days')::bigint,
                       (select count(*) from games)::bigint,
                       (select count(*) from games where finished_at > now() - interval '1 day')::bigint,
                       (select count(*) from games where stake > 0 and finished_at > now() - interval '1 day')::bigint,
                       (select coalesce(sum(balance), 0) from wallets)::bigint,
                       (select coalesce(sum(amount), 0) from escrows where status = 'held')::bigint,
                       (select coalesce(sum(amount), 0) from ledger where kind = 'fee')::bigint,
                       (select coalesce(sum(amount), 0) from ledger
                          where kind = 'fee' and created_at > now() - interval '1 day')::bigint,
                       (select coalesce(sum(amount), 0) from ledger where kind in ('welcome', 'daily', 'task', 'season', 'prize', 'level', 'quest', 'gift', 'friend', 'icon', 'battle'))::bigint,
                       (select count(*) from ledger where kind = 'task')::bigint,
                       (select count(*) from ledger where kind = 'task' and created_at > now() - interval '1 day')::bigint,
                       (select count(*) from referrals)::bigint,
                       (select count(*) from referrals where rewarded_at is not null)::bigint",
                )
                .fetch_one(pool)
                .await?;
                Ok(Stats {
                    players: r.0,
                    players_new_24h: r.1,
                    active_24h: r.2,
                    active_7d: r.3,
                    games_total: r.4,
                    games_24h: r.5,
                    stake_games_24h: r.6,
                    coins_wallets: r.7,
                    coins_held: r.8,
                    commission_total: r.9,
                    commission_24h: r.10,
                    minted_total: r.11,
                    tasks_total: r.12,
                    tasks_24h: r.13,
                    invited: r.14,
                    invited_active: r.15,
                    online: 0,
                    tables: 0,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_parts_accept_ids_and_usernames() {
        assert_eq!(query_parts(" 12345 "), (Some(12345), "12345".into()));
        assert_eq!(query_parts("@Ali_Bek"), (None, "ali_bek".into()));
    }
}
