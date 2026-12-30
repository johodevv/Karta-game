//! Admin panel ma'lumotlari: adminlar, obuna vazifalari (kanal va guruhlar)
//! va statistika. Tanga daftari bilan bir bazada: `Bank` orqali.
//!
//! Egalar `ADMIN_IDS` muhit o'zgaruvchisidan keladi va olib tashlanmaydi.
//! Ular boshqa adminlarni qo'shadi va o'chiradi. Adminlar statistikani
//! ko'radi va kanallarni boshqaradi.

use std::collections::HashMap;

use serde::Serialize;

use crate::bank::{unix_now, Bank, BankError, Store, MINTED};
use crate::skill::Power;
use crate::table::Face;
use crate::voice::VoiceMode;

/// Bir o'yinchiga beriladigan eng katta obuna mukofoti.
pub const MAX_REWARD: i64 = 100_000;

/// `Channel::kind`: Instagram sahifasi. Tanga obuna uchun emas, sahifani ochgani uchun beriladi:
/// bot Instagram obunasini tekshira olmaydi, Meta esa obunani mukofotga almashtirishni taqiqlaydi.
/// Shuning uchun u hech qachon majburiy bo'lmaydi.
pub const INSTAGRAM: &str = "instagram";
/// Telegram chat raqami 0 bo'lmaydi, shuning uchun yagona Instagram qatori shu raqamda turadi.
const INSTAGRAM_CHAT: i64 = 0;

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
    /// AI raqibga o'z ismi va rasmini bergan.
    pub ai: bool,
    /// AI shu admin nomidan o'ynasa: hamyonidagi tanga (AI tikishi shundan).
    pub coins: Option<i64>,
    /// Shu admin nomidan o'ynaydigan AI kuchi (o'zi tanlagan bo'lsa).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<Power>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Channel {
    pub id: i64,
    pub chat_id: i64,
    /// `channel`, `group`, `supergroup` yoki `instagram`.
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

impl NewChannel {
    /// Instagram sahifasi: nom, `@nom` yoki ilovadan nusxalangan havola. Havolani o'zimiz tuzamiz.
    pub fn instagram(input: &str, reward: i64) -> Option<Self> {
        let name = instagram_name(input)?;
        Some(Self {
            chat_id: INSTAGRAM_CHAT,
            kind: INSTAGRAM.into(),
            title: "Instagram".into(),
            link: format!("https://www.instagram.com/{name}/"),
            username: Some(name),
            reward,
        })
    }
}

/// Instagram qoidasi: 1-30 ta harf, raqam, nuqta va pastki chiziq; nuqta chetda yoki ketma-ket kelmaydi.
fn instagram_name(input: &str) -> Option<String> {
    let lower = input.trim().to_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://")).unwrap_or(&lower);
    let rest = rest.strip_prefix("www.").or_else(|| rest.strip_prefix("m.")).unwrap_or(rest);
    let name = match rest.strip_prefix("instagram.com") {
        // Videoning yoki hikoyaning havolasi sahifa nomi emas.
        Some(path) => path.strip_prefix('/')?.split(['/', '?', '#']).next().filter(|n| {
            !["p", "reel", "reels", "stories", "share", "explore", "tv", "accounts", "direct"].contains(n)
        })?,
        None => rest,
    };
    let name = name.strip_prefix('@').unwrap_or(name);
    let fits = (1..=30).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_')
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.contains("..");
    fits.then(|| name.to_string())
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
    /// Nechta AI o'tirgan va ularning sof natijasi.
    pub ai: i32,
    pub ai_profit: i64,
    /// O'ynaganlar va yutganlar ismi, vergul bilan.
    pub who: String,
    pub won: String,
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

/// Ega o'zgartirmagan bo'lsa AI shuncha soniyadan keyin chaqiradi.
pub const AI_IDLE: u64 = 15;

type AiSettingsRow = (Option<i32>, bool, bool, bool, i32, i32);

/// AI raqib sozlamalari (admin panel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AiSettings {
    /// Bo'sh stolga necha soniyadan keyin kiradi (0: kirmaydi); hali belgilanmagan bo'lsa `None`.
    pub wait: Option<u64>,
    pub yandex_wait: u64,
    /// Hech kim stol ochmagan bo'lsa o'zi ochib turadi.
    pub rooms: bool,
    /// O'yinchilarni o'z stoliga chaqiradi.
    pub calls: bool,
    /// Odam ochgan stolni guruhga va ilovadagilarga aytadi.
    pub announce: bool,
    /// Ilovada shuncha soniya o'ynamay turgan odamni AI o'z stoliga chaqiradi.
    pub idle: u64,
    /// Ovozli stol kimlarga ochiq.
    pub voice: VoiceMode,
}

impl Default for AiSettings {
    fn default() -> Self {
        AiSettings {
            yandex_wait: 30,
            wait: None,
            rooms: true,
            calls: true,
            announce: true,
            idle: AI_IDLE,
            voice: VoiceMode::default(),
        }
    }
}

/// Xotiradagi daftar uchun admin ma'lumotlari.
#[derive(Default)]
pub(crate) struct MemAdmin {
    admins: Vec<i64>,
    faces: Vec<i64>,
    powers: HashMap<i64, Power>,
    pub(crate) ai: AiSettings,
    channels: Vec<Channel>,
    games: Vec<(GameRecord, i64)>,
}

impl MemAdmin {
    pub(crate) fn games(&self) -> &[(GameRecord, i64)] {
        &self.games
    }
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
        let faces = self.ai_faces().await?;
        let powers = self.ai_powers().await?;
        let mut out: Vec<AdminRow> = rows
            .into_iter()
            .map(|(id, name, username)| AdminRow {
                id,
                name: name.unwrap_or_else(|| id.to_string()),
                username,
                owner: owners.contains(&id),
                ai: faces.iter().any(|f| f.id == id),
                coins: faces.iter().find(|f| f.id == id).map(|f| f.balance),
                power: powers.get(&id).copied(),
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

    /// AI raqib nomidan o'ynaydigan adminlar: har biri o'zi rozi bo'lgan.
    pub async fn ai_faces(&self) -> Result<Vec<Face>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let face = |id: &i64| {
                    let p = m.players.get(id)?;
                    Some(Face {
                        id: *id,
                        name: p.name.clone(),
                        photo: p.photo.clone(),
                        balance: m.balances_of(*id),
                        power: m.admin.powers.get(id).copied(),
                    })
                };
                Ok(m.admin.faces.iter().filter_map(face).collect())
            }
            Store::Pg(pool) => {
                let rows: Vec<(i64, String, Option<String>, i64, Option<i32>)> = sqlx::query_as(
                    "select p.id, p.name, p.photo, coalesce(w.balance, 0), k.power from ai_faces f
                     join players p on p.id = f.player_id left join wallets w on w.player_id = p.id
                     left join ai_power k on k.player_id = p.id order by p.id",
                )
                .fetch_all(pool)
                .await?;
                let face = |(id, name, photo, balance, power): (i64, String, Option<String>, i64, Option<i32>)| Face {
                    id,
                    name,
                    photo,
                    balance,
                    power: power.map(|p| Power::from_code(p.into())),
                };
                Ok(rows.into_iter().map(face).collect())
            }
        }
    }

    pub async fn ai_settings(&self) -> Result<AiSettings, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").admin.ai),
            Store::Pg(pool) => {
                let row: Option<AiSettingsRow> =
                    sqlx::query_as("select wait_s, rooms, calls, announce, idle_s, voice from ai_settings")
                        .fetch_optional(pool)
                        .await?;
                let yandex_wait = self.yandex_ai_wait().await?;
                Ok(row.map_or_else(
                    || AiSettings { yandex_wait, ..AiSettings::default() },
                    |(wait, rooms, calls, announce, idle, voice)| AiSettings {
                        wait: wait.map(|s| s as u64),
                        yandex_wait,
                        rooms,
                        calls,
                        announce,
                        idle: idle as u64,
                        voice: VoiceMode::from_code(voice.into()),
                    },
                ))
            }
        }
    }

    pub async fn yandex_ai_wait(&self) -> Result<u64, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").admin.ai.yandex_wait),
            Store::Pg(pool) => Ok(sqlx::query_scalar::<_, i32>("select seconds from yandex_ai_settings where id = 1")
                .fetch_optional(pool)
                .await?
                .unwrap_or(30) as u64),
        }
    }

    pub async fn set_yandex_ai_wait(&self, seconds: u64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.yandex_wait = seconds,
            Store::Pg(pool) => {
                sqlx::query("insert into yandex_ai_settings(id, seconds) values (1, $1) on conflict(id) do update set seconds = excluded.seconds").bind(seconds as i32).execute(pool).await?;
            }
        }
        Ok(())
    }

    pub async fn set_ai_wait(&self, seconds: u64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.wait = Some(seconds),
            Store::Pg(pool) => {
                let sql = "insert into ai_settings (wait_s) values ($1)
                           on conflict (id) do update set wait_s = excluded.wait_s";
                sqlx::query(sql).bind(seconds as i32).execute(pool).await?;
            }
        }
        Ok(())
    }

    pub async fn set_ai_idle(&self, seconds: u64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.idle = seconds,
            Store::Pg(pool) => {
                let sql = "insert into ai_settings (idle_s) values ($1)
                           on conflict (id) do update set idle_s = excluded.idle_s";
                sqlx::query(sql).bind(seconds as i32).execute(pool).await?;
            }
        }
        Ok(())
    }

    /// Admin o'z nomidan o'ynaydigan AI kuchini tanlaydi.
    pub async fn set_ai_power(&self, admin: i64, power: Power) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                m.lock().expect("qulf").admin.powers.insert(admin, power);
            }
            Store::Pg(pool) => {
                let sql = "insert into ai_power (player_id, power) values ($1, $2)
                           on conflict (player_id) do update set power = excluded.power";
                sqlx::query(sql).bind(admin).bind(i32::from(power.code())).execute(pool).await?;
            }
        }
        Ok(())
    }

    /// Kim qaysi kuchni tanlagan.
    pub async fn ai_powers(&self) -> Result<HashMap<i64, Power>, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").admin.powers.clone()),
            Store::Pg(pool) => {
                let rows: Vec<(i64, i32)> =
                    sqlx::query_as("select player_id, power from ai_power").fetch_all(pool).await?;
                Ok(rows.into_iter().map(|(id, p)| (id, Power::from_code(p.into()))).collect())
            }
        }
    }

    pub async fn set_ai_rooms(&self, on: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.rooms = on,
            Store::Pg(pool) => {
                let sql = "insert into ai_settings (rooms) values ($1)
                           on conflict (id) do update set rooms = excluded.rooms";
                sqlx::query(sql).bind(on).execute(pool).await?;
            }
        }
        Ok(())
    }

    pub async fn set_ai_calls(&self, on: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.calls = on,
            Store::Pg(pool) => {
                let sql = "insert into ai_settings (calls) values ($1)
                           on conflict (id) do update set calls = excluded.calls";
                sqlx::query(sql).bind(on).execute(pool).await?;
            }
        }
        Ok(())
    }

    pub async fn set_announce(&self, on: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").admin.ai.announce = on,
            Store::Pg(pool) => {
                let sql = "insert into ai_settings (announce) values ($1)
                           on conflict (id) do update set announce = excluded.announce";
                sqlx::query(sql).bind(on).execute(pool).await?;
            }
        }
        Ok(())
    }

    /// Admin o'z ismi va rasmini AI raqibga beradi yoki qaytarib oladi.
    pub async fn set_ai_face(&self, player: i64, on: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                let faces = &mut m.lock().expect("qulf").admin.faces;
                faces.retain(|&f| f != player);
                if on {
                    faces.push(player);
                }
            }
            Store::Pg(pool) => {
                let sql = if on {
                    "insert into ai_faces (player_id) values ($1) on conflict do nothing"
                } else {
                    "delete from ai_faces where player_id = $1"
                };
                sqlx::query(sql).bind(player).execute(pool).await?;
            }
        }
        Ok(())
    }

    pub async fn remove_admin(&self, player: i64) -> Result<(), BankError> {
        self.set_ai_face(player, false).await?;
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
                    c.required = r && c.kind != INSTAGRAM;
                }
                Ok(())
            }
            Store::Pg(pool) => {
                let done = sqlx::query(
                    "update channels set active = $2, reward = $3,
                       required = coalesce($4, required) and kind <> $5
                     where id = $1",
                )
                .bind(id)
                .bind(active)
                .bind(reward)
                .bind(required)
                .bind(INSTAGRAM)
                .execute(pool)
                .await?;
                if done.rows_affected() == 0 {
                    return Err(BankError::NotFound);
                }
                Ok(())
            }
        }
    }

    /// Majburiy (va yoqilgan) kanallar. Instagram sahifasi hech qachon bular qatorida emas.
    pub async fn required_channels(&self) -> Result<Vec<Channel>, BankError> {
        Ok(self.channels().await?.into_iter().filter(|c| c.active && c.required && c.kind != INSTAGRAM).collect())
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
            // Bajarilgan obuna ro'yxatda qoladi, o'chirilgan Instagram tugmasi esa hammadan yo'qoladi.
            .filter(|(c, done)| c.active || (*done && c.kind != INSTAGRAM))
            .map(|(c, done)| Task { id: c.id, kind: c.kind, title: c.title, link: c.link, reward: c.reward, done })
            .collect())
    }

    /// Obuna tasdiqlandi yoki Instagram sahifasi ochildi: mukofot bir marta. Qaytadi: yangi balans
    /// yoki `None` (oldin olingan).
    pub async fn claim_task(&self, ch: &Channel, player: i64) -> Result<Option<i64>, BankError> {
        let kind = if ch.kind == INSTAGRAM {
            // Tangasiz tugma hech narsa yozmaydi: keyin tanga qo'shilsa, ochganlar ham oladi.
            if ch.reward == 0 {
                return Ok(None);
            }
            "visit"
        } else {
            "task"
        };
        self.grant(&task_key(ch.id, player), kind, player, ch.reward, None).await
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
                    "insert into games (table_code, game, mode, stake, players, humans, commission, ai, ai_profit, who, won)
                     values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
                )
                .bind(&g.code)
                .bind(&g.game)
                .bind(&g.mode)
                .bind(g.stake)
                .bind(g.players)
                .bind(g.humans)
                .bind(g.commission)
                .bind(g.ai)
                .bind(g.ai_profit)
                .bind(&g.who)
                .bind(&g.won)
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
                       (select coalesce(sum(amount), 0) from ledger where kind in ('welcome', 'daily', 'task', 'season', 'prize', 'level', 'quest', 'gift', 'friend', 'icon', 'battle', 'visit'))::bigint,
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
    fn instagram_name_takes_names_and_profile_links() {
        for good in [
            "kartaxona_bot",
            " @KartaXona_Bot ",
            "https://www.instagram.com/kartaxona_bot/",
            "https://www.instagram.com/kartaxona_bot?igsh=MWQ1ZGUxMzBkMA==&utm_source=qr",
            "http://m.instagram.com/kartaxona_bot#",
            "instagram.com/@kartaxona_bot",
        ] {
            assert_eq!(instagram_name(good).as_deref(), Some("kartaxona_bot"), "{good}");
        }
        assert_eq!(instagram_name("a.b_9").as_deref(), Some("a.b_9"));
        assert_eq!(instagram_name(&"a".repeat(30)).map(|n| n.len()), Some(30));
        let long = "a".repeat(31);
        for bad in [
            "",
            "@",
            "https://www.instagram.com/",
            "instagram.com",
            "https://www.instagram.com/reel/DAbc123/",
            "https://www.instagram.com/stories/kartaxona_bot/1",
            "https://t.me/kartaxona_bot",
            "https://instagram.com.example.uz/kartaxona_bot",
            "karta xona",
            "karta\"xona",
            "кarta",
            ".karta",
            "karta.",
            "karta..xona",
            &long,
        ] {
            assert_eq!(instagram_name(bad), None, "{bad}");
        }
        let page = NewChannel::instagram("@kartaxona_bot", 1_000).unwrap();
        assert_eq!((page.kind.as_str(), page.link.as_str()), ("instagram", "https://www.instagram.com/kartaxona_bot/"));
    }

    #[test]
    fn query_parts_accept_ids_and_usernames() {
        assert_eq!(query_parts(" 12345 "), (Some(12345), "12345".into()));
        assert_eq!(query_parts("@Ali_Bek"), (None, "ali_bek".into()));
    }
}
