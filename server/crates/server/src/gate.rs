//! Majburiy START, kanal va guruhlar: botda START bosmagan (yoki botni to'xtatgan) va qo'shilmagan odam o'ynay olmaydi. Hamma doimiy tekshiriladi: kirishda,
//! stolga o'tirishda, ilovada turgan paytida va guruhdan chiqqan zahoti.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::future::join_all;
use futures_util::{stream, StreamExt};
use serde::Serialize;

use crate::admin::Task;
use crate::app::AppState;
use crate::bank::{Bank, BankError, Store};
use crate::protocol::ServerMsg;
use crate::telegram::{Telegram, Update};

/// A'zolik tasdig'i shuncha vaqt eslab qolinadi; Telegram javob bermagan bo'lsa qisqaroq.
const MEMBER_TTL: Duration = Duration::from_secs(5 * 60);
const UNSURE_TTL: Duration = Duration::from_secs(60);
/// Bot yoza olishi tasdiqlangan odamdan shuncha vaqt qayta so'ralmaydi.
const START_TTL: Duration = Duration::from_secs(60 * 60);
/// Ilovada turganlar shu oraliqda qayta ko'riladi (tasdig'i eskirmaganlar uchun Telegram so'ralmaydi).
const ROUND: Duration = Duration::from_secs(45);
/// Telegram'ga bir vaqtda shuncha so'rov.
const AT_ONCE: usize = 4;
/// Oxirgi shuncha kunda o'ynaganlar sanaladi.
const CENSUS_DAYS: i64 = 7;
const CENSUS_EVERY: Duration = Duration::from_secs(3 * 60 * 60);
const CENSUS_MAX: i64 = 2_000;

#[derive(Default)]
pub struct Gate {
    /// A'zoligi yaqinda tasdiqlanganlar (qachongacha hisobga olinadi).
    members: Mutex<HashMap<i64, Instant>>,
    /// Botda START bosganlar.
    started: Mutex<HashMap<i64, Instant>>,
    census: Mutex<Option<Census>>,
}

/// So'nggi kunlarda o'ynaganlarning nechtasi majburiy guruhlarda bor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Census {
    pub played: usize,
    pub inside: usize,
    pub outside: usize,
    /// Telegram javob bermagan.
    pub unsure: usize,
}

/// Qo'shilmagan joylari.
#[derive(Default)]
pub struct Missing {
    /// Botda START bosmagan yoki botni to'xtatgan: bot unga yoza olmaydi.
    pub start: bool,
    pub channels: Vec<Task>,
    /// Hech birida Telegram bu odamni botga ko'rsatmadi: guruhda bo'lsa bitta xabar yozishi yetadi.
    pub unseen: bool,
    /// Telegram javob bermadi.
    unsure: bool,
}

impl Missing {
    pub fn any(&self) -> bool {
        self.start || !self.channels.is_empty()
    }
}

impl Gate {
    fn sure(&self, pid: i64) -> bool {
        self.members.lock().expect("qulf").get(&pid).is_some_and(|until| *until > Instant::now())
    }

    fn keep(&self, pid: i64, ttl: Duration) {
        let now = Instant::now();
        let mut m = self.members.lock().expect("qulf");
        m.retain(|_, until| *until > now);
        m.insert(pid, now + ttl);
    }

    /// Keyingi safar albatta Telegram'dan so'raladi.
    pub fn forget(&self, pid: i64) {
        self.members.lock().expect("qulf").remove(&pid);
    }

    /// Majburiy ro'yxat o'zgardi.
    pub fn reset(&self) {
        self.members.lock().expect("qulf").clear();
    }

    pub fn census(&self) -> Option<Census> {
        *self.census.lock().expect("qulf")
    }
}

/// O'yinchi hali qo'shilmagan majburiy kanal va guruhlar. Telegram javob bermasa (bot kanalda admin emas
/// va h.k.) o'yinchi to'xtatilmaydi, bir daqiqadan keyin yana so'raladi.
pub async fn missing(app: &AppState, pid: i64) -> Result<Missing, BankError> {
    if crate::auth::is_yandex(pid) || app.telegram.is_none() || app.owners.contains(&pid) || app.gate.sure(pid) {
        return Ok(Missing::default());
    }
    look(app, pid).await
}

/// START va kanallar, ikkalasi birdan so'raladi.
async fn look(app: &AppState, pid: i64) -> Result<Missing, BankError> {
    if crate::auth::is_yandex(pid) {
        return Ok(Missing::default());
    }
    let (out, started) = tokio::join!(ask(app, pid), started(app, pid));
    let mut out = out?;
    if !started {
        app.gate.forget(pid);
        tracing::info!("START bosmagan odamdan START so'raldi");
        out.start = true;
    }
    Ok(out)
}

/// Bot bu odamga yoza oladimi. Telegram javob bermasa odam to'xtatilmaydi.
async fn started(app: &AppState, pid: i64) -> bool {
    let Some(tg) = app.telegram.as_ref() else { return true };
    let now = Instant::now();
    if app.gate.started.lock().expect("qulf").get(&pid).is_some_and(|until| *until > now) {
        return true;
    }
    let (ok, ttl) = match tg.can_write(pid).await {
        Ok(ok) => (ok, START_TTL),
        Err(e) => {
            tracing::warn!(error = %e, "START bosilganini tekshirib bo'lmadi");
            (true, UNSURE_TTL)
        }
    };
    let mut m = app.gate.started.lock().expect("qulf");
    m.retain(|_, until| *until > now);
    if ok {
        m.insert(pid, now + ttl);
    }
    ok
}

async fn ask(app: &AppState, pid: i64) -> Result<Missing, BankError> {
    let Some(tg) = app.telegram.as_ref() else { return Ok(Missing::default()) };
    let out = lacks(&app.bank, tg, pid).await?;
    if out.channels.is_empty() {
        app.gate.keep(pid, if out.unsure { UNSURE_TTL } else { MEMBER_TTL });
    } else {
        app.gate.forget(pid);
    }
    Ok(out)
}

/// Telegram'ning hozirgi javobi, eslab qolinmaydi.
pub(crate) async fn lacks(bank: &Bank, tg: &Telegram, pid: i64) -> Result<Missing, BankError> {
    let mut out = Missing::default();
    let list = bank.required_channels().await?;
    if list.is_empty() {
        return Ok(out);
    }
    out.unseen = true;
    let answers = join_all(list.iter().map(|ch| tg.membership(ch.chat_id, pid))).await;
    for (ch, answer) in list.into_iter().zip(answers) {
        let inside = match answer {
            Ok(Some(inside)) => {
                out.unseen &= inside;
                inside
            }
            // Telegram tanimadi, lekin bot uni shu guruhda ko'rgan.
            Ok(None) => bank.group_has(ch.chat_id, pid).await?,
            Err(e) => {
                out.unsure = true;
                tracing::warn!(error = %e, channel = ch.id, "majburiy kanal a'zoligini tekshirib bo'lmadi");
                true
            }
        };
        if !inside {
            out.channels.push(Task {
                id: ch.id,
                kind: ch.kind,
                title: ch.title,
                link: ch.link,
                reward: ch.reward,
                done: false,
            });
        }
    }
    Ok(out)
}

/// Ilovadagi odamga qo'shilish oynasini ko'rsatish.
async fn show(app: &AppState, pid: i64) {
    match missing(app, pid).await {
        Ok(m) if m.any() => {
            app.hub.send(pid, &ServerMsg::must_join(m, true));
        }
        Ok(_) => {}
        Err(e) => tracing::warn!(error = ?e, "a'zolik tekshirilmadi"),
    }
}

/// Ilovada turgan hamma odamni aylanib tekshirib turadi.
pub async fn watch(app: Arc<AppState>) {
    loop {
        tokio::time::sleep(ROUND).await;
        // Hech kim yo'q bo'lsa baza uyg'otilmaydi.
        round(&app).await;
    }
}

pub async fn round(app: &AppState) {
    let ids = app.hub.ids().into_iter().filter(|id| !app.gate.sure(*id) && !app.owners.contains(id));
    stream::iter(ids).for_each_concurrent(AT_ONCE, |id| show(app, id)).await;
}

/// Shu xabar kimning a'zoligini o'zgartirgan bo'lishi mumkin: kirgan, chiqqan yoki guruhda yozgan.
pub fn touched(update: &Update) -> Vec<i64> {
    if let Some(c) = &update.chat_member {
        return vec![c.new_chat_member.user.id];
    }
    // Botga yozgan (START bosgan) odam ham: ochiq turgan oyna o'zi yopiladi.
    let Some(m) = update.message.as_ref() else { return Vec::new() };
    let mut ids: Vec<i64> = m.new_chat_members.iter().chain(&m.left_chat_member).map(|u| u.id).collect();
    if ids.is_empty() {
        ids.extend(m.from.iter().map(|u| u.id));
    }
    ids
}

/// Guruhdagi o'zgarishdan keyin: chiqib ketgan odamga oyna darhol chiqadi, qo'shilganda esa o'zi yopiladi.
pub async fn recheck(app: &AppState, ids: Vec<i64>, moved: bool) {
    for id in ids.into_iter().filter(|id| !app.owners.contains(id)) {
        if !moved && app.gate.sure(id) {
            continue; // guruhda oddiy xabar yozgan a'zo
        }
        app.gate.forget(id);
        if !app.hub.is_online(id) {
            continue;
        }
        match look(app, id).await {
            Ok(m) if !m.any() => app.hub.send(id, &ServerMsg::JoinOk),
            Ok(m) => app.hub.send(id, &ServerMsg::must_join(m, true)),
            Err(_) => false,
        };
    }
}

/// So'nggi kunlarda o'ynaganlardan nechtasi guruhda emasligini vaqti-vaqti bilan sanash.
pub async fn count(app: Arc<AppState>) {
    tokio::time::sleep(Duration::from_secs(90)).await;
    loop {
        if let Err(e) = take_census(&app).await {
            tracing::warn!(error = ?e, "obunasizlar sanalmadi");
        }
        tokio::time::sleep(CENSUS_EVERY).await;
    }
}

pub async fn take_census(app: &AppState) -> Result<Census, BankError> {
    let mut out = Census::default();
    if app.telegram.is_none() || app.bank.required_channels().await?.is_empty() {
        return Ok(out);
    }
    let ids = app.bank.recent_players(CENSUS_DAYS, CENSUS_MAX).await?;
    out.played = ids.len();
    // So'nggi bir kunda o'ynagan-u, hozir guruhda yo'qlar: faqat o'ynab bo'lib chiqib ketganlar bo'lishi kerak.
    let mut late = 0;
    let day_ago = crate::bank::unix_now() - 86_400;
    let mut answers =
        stream::iter(ids).map(|(id, at)| async move { (ask(app, id).await, at >= day_ago) }).buffer_unordered(AT_ONCE);
    while let Some((m, today)) = answers.next().await {
        let m = m?;
        match (m.channels.is_empty(), m.unsure) {
            (false, _) => {
                out.outside += 1;
                late += usize::from(today);
            }
            (true, true) => out.unsure += 1,
            (true, false) => out.inside += 1,
        }
    }
    drop(answers);
    let Census { played, inside, outside, unsure } = out;
    tracing::info!(played, inside, outside, late, unsure, "so'nggi kunlarda o'ynaganlar guruhda bormi");
    *app.gate.census.lock().expect("qulf") = Some(out);
    Ok(out)
}

impl Bank {
    /// Bot bu odamni guruhda ko'rganmi (yozgan yoki qo'shilgan, chiqib ketmagan).
    pub async fn group_has(&self, chat: i64, user: i64) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").groups.has(chat, user)),
            Store::Pg(pool) => {
                Ok(sqlx::query_scalar("select exists(select 1 from group_members where chat_id = $1 and user_id = $2)")
                    .bind(chat)
                    .bind(user)
                    .fetch_one(pool)
                    .await?)
            }
        }
    }

    /// So'nggi `days` kunda tikish bilan o'ynaganlar va oxirgi tikish vaqti.
    async fn recent_players(&self, days: i64, max: i64) -> Result<Vec<(i64, i64)>, BankError> {
        let since = crate::bank::unix_now() - days * 86_400;
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let mut last: HashMap<i64, i64> = HashMap::new();
                for (p, e) in m.ledger.iter().filter(|(_, e)| e.kind == "stake" && e.at >= since) {
                    if let Some(p) = p {
                        let at = last.entry(*p).or_insert(e.at);
                        *at = e.at.max(*at);
                    }
                }
                Ok(last.into_iter().collect())
            }
            Store::Pg(pool) => Ok(sqlx::query_as(
                "select player_id, extract(epoch from max(created_at))::bigint from ledger
                 where kind = 'stake' and player_id > 0 and created_at >= to_timestamp($1::bigint)
                 group by player_id limit $2",
            )
            .bind(since)
            .bind(max)
            .fetch_all(pool)
            .await?),
        }
    }
}
