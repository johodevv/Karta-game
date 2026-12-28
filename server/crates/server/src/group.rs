//! `/chaqir`: guruhdagi hammani belgilab chaqirish.
//!
//! Telegram botga guruh a'zolari ro'yxatini bermaydi, shuning uchun a'zolar uch manbadan yig'iladi:
//! guruhda yozgan yoki unga qo'shilganlar (`group_members`), guruh adminlari va o'yinni ochganlardan
//! shu guruhda borlari. Hali hech qayerda ko'rinmagan odamni bot bila olmaydi: nechta odam
//! chaqirilgani va guruhda nechta a'zo borligi chaqirgan odamning o'ziga yoziladi.
//!
//! - Faqat o'zimizning guruhda ishlaydi: admin panelga birinchi qo'shilgan guruh. Boshqa guruhlarda bot
//!   jim turadi va u yerdagilarni eslab qolmaydi.
//! - Faqat o'yin egasi va adminlari chaqira oladi.
//! - Telegram bir xabarda besh odamga bildirishnoma beradi: odamlar beshtadan bo'linadi.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::bank::{Bank, BankError, Store};
use crate::friends::Start;
use crate::telegram::{plain_name, wants, Lang, Telegram, TopAsk, Update, User};

/// Bir xabarda shuncha odam belgilanadi.
const PER_MESSAGE: usize = 5;
/// Bir chaqiruvda ko'pi bilan shuncha odam.
const MAX_CALLED: usize = 1000;
/// Telegram guruhga daqiqasiga 20 tadan ortiq xabarni o'tkazmaydi: kam bo'lsa tez, ko'p bo'lsa sekinroq.
const FEW: usize = 15;
const QUICK_GAP: Duration = Duration::from_millis(1100);
const SLOW_GAP: Duration = Duration::from_millis(3200);
/// A'zolik bir vaqtda shuncha odam uchun so'raladi.
const CHECKS: usize = 10;
const MAX_TEXT: usize = 500;
/// Xotirada shuncha odam eslab qolinadi (bazaga qayta-qayta yozilmasin).
const MAX_SEEN: usize = 50_000;

/// O'zimizning guruh raqami shuncha vaqt xotirada turadi.
const HOME_KEEP: Duration = Duration::from_secs(3600);

/// `(guruh, odam)`.
type Key = (i64, i64);

#[derive(Default)]
pub(crate) struct MemGroups(HashMap<Key, String>);

impl MemGroups {
    pub(crate) fn has(&self, chat: i64, user: i64) -> bool {
        self.0.contains_key(&(chat, user))
    }
}

/// Guruhda kim ko'ringani va qayerda chaqiruv ketayotgani.
#[derive(Default)]
pub struct Groups {
    seen: Mutex<HashMap<Key, String>>,
    calling: Mutex<HashSet<i64>>,
    home: Mutex<Option<(i64, Instant)>>,
}

/// Xabardan bilingan o'zgarish: kimlar guruhda bor, kim chiqib ketdi.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Change {
    chat: i64,
    here: Vec<(i64, String)>,
    gone: Option<i64>,
}

fn person(u: &User) -> Option<(i64, String)> {
    (!u.is_bot && u.id > 0 && !u.first_name.is_empty()).then(|| (u.id, u.first_name.chars().take(64).collect()))
}

pub fn change(update: &Update) -> Option<Change> {
    let is_group = |kind: &str| matches!(kind, "group" | "supergroup");
    if let Some(m) = update.message.as_ref().filter(|m| is_group(&m.chat.kind)) {
        let gone = m.left_chat_member.as_ref().map(|u| u.id);
        let here = m.from.iter().chain(&m.new_chat_members).filter_map(person).filter(|(id, _)| Some(*id) != gone);
        return Some(Change { chat: m.chat.id, here: here.collect(), gone });
    }
    let c = update.chat_member.as_ref().filter(|c| is_group(&c.chat.kind))?;
    let user = &c.new_chat_member.user;
    let inside = c.new_chat_member.inside();
    let here = person(user).filter(|_| inside).into_iter().collect();
    Some(Change { chat: c.chat.id, here, gone: (!inside).then_some(user.id) })
}

/// `/chaqir` buyrug'i: kim, qayerda va qanday matn bilan.
#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    pub ask: TopAsk,
    pub text: String,
    /// Admin guruhda yashirin (anonim) yozgan: kimligi ko'rinmaydi.
    pub hidden: bool,
}

pub fn wants_call(update: &Update, bot: Option<&str>) -> Option<Call> {
    let msg = update.message.as_ref()?;
    let ask = wants(update, bot, &["/chaqir"]).filter(|_| msg.chat.kind != "private")?;
    let own = msg.text.as_deref()?.trim().split_once(char::is_whitespace).map_or("", |(_, rest)| rest.trim());
    let text = if own.is_empty() {
        match ask.lang {
            Lang::Uz => "Bura va Durak o‘ynaymiz, stolga keling!",
            Lang::Ru => "Играем в Буру и Дурака, давайте за стол!",
            Lang::En => "Let’s play Bura and Durak, come to the table!",
        }
        .to_string()
    } else {
        own.chars().take(MAX_TEXT).collect()
    };
    let hidden = msg.sender_chat.as_ref().is_some_and(|c| c.id == msg.chat.id);
    Some(Call { ask, text, hidden })
}

/// Matn va ostida belgilangan odamlar. Joylar UTF-16 birligida (Telegram shunday sanaydi).
fn call_body(chat: i64, text: &str, people: &[(i64, String)], button: &Value) -> Value {
    let mut out = format!("📣 {text}\n\n");
    let mut entities = Vec::new();
    for (i, (id, name)) in people.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let name = Some(plain_name(name, 24)).filter(|n| !n.is_empty()).unwrap_or_else(|| "🙂".into());
        entities.push(json!({
            "type": "text_mention",
            "offset": out.encode_utf16().count(),
            "length": name.encode_utf16().count(),
            "user": {"id": id, "is_bot": false, "first_name": name},
        }));
        out.push_str(&name);
    }
    json!({
        "chat_id": chat,
        "text": out,
        "entities": entities,
        "link_preview_options": {"is_disabled": true},
        "reply_markup": {"inline_keyboard": [[button]]},
    })
}

/// Telegram «sekinroq» desa necha soniya kutish kerakligi.
fn retry_after(error: &str) -> Option<u64> {
    error.split_once("retry after ")?.1.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

fn report(lang: Lang, called: usize, total: Option<i64>) -> String {
    let of = total.map(|n| n.to_string()).unwrap_or_else(|| "?".into());
    match lang {
        Lang::Uz => format!(
            "📣 Chaqirildi: {called} kishi. Guruhda jami {of} a’zo (botlar bilan).\n\n\
             Telegram botga a’zolar ro‘yxatini bermaydi. Qolganlar guruhda biror narsa yozsa yoki o‘yinni ochsa, keyingi safar ular ham chaqiriladi."
        ),
        Lang::Ru => format!(
            "📣 Позвали: {called}. Всего в группе: {of} (вместе с ботами).\n\n\
             Telegram не даёт боту список участников. Остальные попадут в следующий вызов, когда напишут в группе или откроют игру."
        ),
        Lang::En => format!(
            "📣 Called: {called}. Members in the group: {of} (bots included).\n\n\
             Telegram does not give bots the member list. The rest will be called next time, once they write in the group or open the game."
        ),
    }
}

impl Groups {
    /// Shu guruh o'zimiznikimi.
    pub async fn is_home(&self, bank: &Bank, chat: i64) -> bool {
        self.home(bank).await == Some(chat)
    }

    /// O'zimizning guruh raqami (admin panelga birinchi qo'shilgan guruh).
    pub async fn home(&self, bank: &Bank) -> Option<i64> {
        let kept = *self.home.lock().expect("qulf");
        if let Some((id, _)) = kept.filter(|(_, at)| at.elapsed() < HOME_KEEP) {
            return Some(id);
        }
        let list = match bank.channels().await {
            Ok(list) => list,
            Err(e) => {
                tracing::warn!(error = ?e, "guruh sozlamasi olinmadi");
                return kept.map(|(id, _)| id);
            }
        };
        let home = list.iter().filter(|c| matches!(c.kind.as_str(), "group" | "supergroup")).min_by_key(|c| c.id);
        *self.home.lock().expect("qulf") = home.map(|c| (c.chat_id, Instant::now()));
        home.map(|c| c.chat_id)
    }

    /// Guruhdagi xabardan odamlarni eslab qolish. Bir odam bazaga bir marta yoziladi.
    pub async fn note(&self, bank: &Bank, c: Change) {
        let fresh: Vec<(i64, String)> = {
            let mut seen = self.seen.lock().expect("qulf");
            if seen.len() > MAX_SEEN {
                seen.clear();
            }
            if let Some(id) = c.gone {
                seen.remove(&(c.chat, id));
            }
            c.here.into_iter().filter(|(id, n)| seen.insert((c.chat, *id), n.clone()).as_ref() != Some(n)).collect()
        };
        if fresh.is_empty() && c.gone.is_none() || !self.is_home(bank, c.chat).await {
            return;
        }
        let mut done = Ok(());
        for (id, name) in &fresh {
            done = done.and(bank.group_seen(c.chat, *id, name).await);
        }
        if let Some(id) = c.gone {
            done = done.and(bank.group_left(c.chat, id).await);
        }
        if let Err(e) = done {
            // Keyingi xabarida yana yoziladi.
            let mut seen = self.seen.lock().expect("qulf");
            fresh.iter().for_each(|(id, _)| drop(seen.remove(&(c.chat, *id))));
            tracing::warn!(error = ?e, "guruh a'zosi yozilmadi");
        }
    }

    /// Hammani chaqirish. Shu guruhda chaqiruv ketayotgan bo'lsa ikkinchisi boshlanmaydi.
    pub async fn call(&self, tg: &Telegram, bank: &Bank, call: &Call) {
        let chat = call.ask.chat_id;
        if !self.calling.lock().expect("qulf").insert(chat) {
            return;
        }
        let called = summon(tg, bank, call).await;
        self.calling.lock().expect("qulf").remove(&chat);
        let total = tg.ask("getChatMemberCount", json!({"chat_id": chat})).await.ok().and_then(|v| v.as_i64());
        let body = json!({"chat_id": call.ask.from, "text": report(call.ask.lang, called, total)});
        if let Err(e) = tg.call("sendMessage", body).await {
            tracing::info!(error = %e, "chaqiruv hisobi yuborilmadi");
        }
    }
}

/// Anonim admin: kimligini bilmaymiz, nima qilish kerakligini aytamiz.
pub async fn tell_hidden(tg: &Telegram, ask: &TopAsk) {
    let text = match ask.lang {
        Lang::Uz => "Siz anonim yozdingiz, kimligingiz menga ko‘rinmaydi. Guruh sozlamasida anonimlikni o‘chirib, /chaqir ni qayta yozing.",
        Lang::Ru => "Вы написали анонимно, я не вижу, кто вы. Отключите анонимность в настройках группы и повторите /chaqir.",
        Lang::En => "You wrote anonymously, so I cannot see who you are. Turn anonymity off in the group settings and send /chaqir again.",
    };
    let _ = tg.call("sendMessage", json!({"chat_id": ask.chat_id, "text": text})).await;
}

/// Shu guruhda hozir bor odamlar (chaqirgan odamning o'zi va botlarsiz).
async fn people(tg: &Telegram, bank: &Bank, chat: i64, caller: i64) -> Vec<(i64, String)> {
    let mut known: BTreeMap<i64, Option<String>> = BTreeMap::new();
    match bank.group_candidates(chat, MAX_CALLED).await {
        Ok(list) => known.extend(list),
        Err(e) => tracing::warn!(error = ?e, "guruh a'zolari olinmadi"),
    }
    let mut found: BTreeMap<i64, String> = BTreeMap::new();
    if let Ok(Value::Array(admins)) = tg.ask("getChatAdministrators", json!({"chat_id": chat})).await {
        for u in admins.iter().filter_map(|a| serde_json::from_value::<User>(a.get("user")?.clone()).ok()) {
            known.remove(&u.id);
            found.extend(person(&u));
        }
    }
    known.remove(&caller);
    let checks = known.into_iter().map(|(id, name)| async move {
        match tg.member(chat, id).await {
            Ok(m) => person(&m.user).filter(|_| m.inside()),
            // Javob kelmadi: guruhda ko'ringan odam baribir chaqiriladi.
            Err(_) => name.map(|n| (id, n)),
        }
    });
    found.extend(
        futures_util::stream::iter(checks).buffer_unordered(CHECKS).filter_map(async |p| p).collect::<Vec<_>>().await,
    );
    found.remove(&caller);
    found.into_iter().take(MAX_CALLED).collect()
}

/// Beshtadan belgilab yuboradi. Nechta odam chaqirilgani qaytadi.
async fn summon(tg: &Telegram, bank: &Bank, call: &Call) -> usize {
    let chat = call.ask.chat_id;
    let people = people(tg, bank, chat, call.ask.from).await;
    let Some(bot) = tg.username() else { return 0 };
    let play = match call.ask.lang {
        Lang::Uz => "🃏 O‘ynash",
        Lang::Ru => "🃏 Играть",
        Lang::En => "🃏 Play",
    };
    let button = json!({"text": play, "url": tg.link_url(&bot, &Start::default())});
    let gap = if people.len() <= FEW * PER_MESSAGE { QUICK_GAP } else { SLOW_GAP };
    let mut called = 0;
    for (i, part) in people.chunks(PER_MESSAGE).enumerate() {
        if i > 0 {
            tokio::time::sleep(gap).await;
        }
        let body = call_body(chat, &call.text, part, &button);
        let mut sent = tg.call("sendMessage", body.clone()).await;
        if let Some(wait) = sent.as_ref().err().and_then(|e| retry_after(e)) {
            tokio::time::sleep(Duration::from_secs(wait.min(60) + 1)).await;
            sent = tg.call("sendMessage", body).await;
        }
        match sent {
            Ok(_) => called += part.len(),
            Err(e) => {
                // Bot chiqarilgan yoki yozish taqiqlangan: davom etish befoyda.
                tracing::warn!(error = %e, "chaqiruv to'xtadi");
                break;
            }
        }
    }
    called
}

impl Bank {
    pub async fn group_seen(&self, chat: i64, user: i64, name: &str) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                m.lock().expect("qulf").groups.0.insert((chat, user), name.into());
            }
            Store::Pg(pool) => {
                sqlx::query(
                    "insert into group_members (chat_id, user_id, name) values ($1, $2, $3)
                     on conflict (chat_id, user_id) do update set name = excluded.name",
                )
                .bind(chat)
                .bind(user)
                .bind(name)
                .execute(pool)
                .await?;
            }
        }
        Ok(())
    }

    pub async fn group_left(&self, chat: i64, user: i64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => {
                m.lock().expect("qulf").groups.0.remove(&(chat, user));
            }
            Store::Pg(pool) => {
                sqlx::query("delete from group_members where chat_id = $1 and user_id = $2")
                    .bind(chat)
                    .bind(user)
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }

    /// Guruhda bo'lishi mumkin bo'lganlar: u yerda ko'ringanlar (ismi bilan) va so'nggi o'yinchilar
    /// (ismsiz: guruhda bor-yo'qligi hali noma'lum). Har biridan ko'pi bilan `max` ta.
    pub async fn group_candidates(&self, chat: i64, max: usize) -> Result<BTreeMap<i64, Option<String>>, BankError> {
        let mut out: BTreeMap<i64, Option<String>> = BTreeMap::new();
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                out.extend(m.players.keys().filter(|&&id| id > 0).take(max).map(|&id| (id, None)));
                let seen = m.groups.0.iter().filter(|((c, _), _)| *c == chat).take(max);
                out.extend(seen.map(|((_, id), name)| (*id, Some(name.clone()))));
            }
            Store::Pg(pool) => {
                let max = i64::try_from(max).unwrap_or(i64::MAX);
                let players: Vec<i64> =
                    sqlx::query_scalar("select id from players where id > 0 order by last_seen desc limit $1")
                        .bind(max)
                        .fetch_all(pool)
                        .await?;
                let seen: Vec<(i64, String)> =
                    sqlx::query_as("select user_id, name from group_members where chat_id = $1 limit $2")
                        .bind(chat)
                        .bind(max)
                        .fetch_all(pool)
                        .await?;
                out.extend(players.into_iter().map(|id| (id, None)));
                out.extend(seen.into_iter().map(|(id, name)| (id, Some(name))));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(kind: &str, extra: Value) -> Update {
        let mut m = json!({"message_id": 5, "chat": {"id": -100, "type": kind},
                           "from": {"id": 7, "first_name": "Ali", "language_code": "uz"}});
        m.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        serde_json::from_value(json!({"message": m})).unwrap()
    }

    #[test]
    fn call_is_a_group_command_with_optional_text() {
        let bot = Some("Kartaxona_bot");
        let call = |kind, text: &str| wants_call(&message(kind, json!({"text": text})), bot);
        let c = call("supergroup", "/chaqir").unwrap();
        assert_eq!((c.ask.chat_id, c.ask.from, c.hidden), (-100, 7, false));
        assert!(c.text.starts_with("Bura va Durak"));
        assert_eq!(
            call("group", "/chaqir@kartaxona_bot  Turnir 21:00 da!\nKeling").unwrap().text,
            "Turnir 21:00 da!\nKeling"
        );
        assert_eq!(call("group", &format!("/chaqir {}", "a".repeat(900))).unwrap().text.len(), MAX_TEXT);
        for text in ["/chaqir@boshqa_bot", "chaqir", "/chaqirish", "salom /chaqir"] {
            assert_eq!(call("supergroup", text), None, "{text}");
        }
        assert_eq!(call("private", "/chaqir"), None);
        let hidden =
            message("supergroup", json!({"text": "/chaqir", "sender_chat": {"id": -100, "type": "supergroup"}}));
        assert!(wants_call(&hidden, bot).unwrap().hidden);
    }

    #[test]
    fn group_people_are_noticed() {
        let c = change(&message("supergroup", json!({"text": "salom"}))).unwrap();
        assert_eq!(c, Change { chat: -100, here: vec![(7, "Ali".into())], gone: None });
        let bots = json!({"new_chat_members": [{"id": 8, "first_name": "Vali"}, {"id": 9, "is_bot": true, "first_name": "B"}]});
        let c = change(&message("group", bots)).unwrap();
        assert_eq!(c.here.iter().map(|p| p.0).collect::<Vec<_>>(), [7, 8], "bot sanalmaydi");
        // O'zi chiqib ketdi: yozgan odam ham o'sha, ro'yxatda qolmaydi.
        let c = change(&message("group", json!({"left_chat_member": {"id": 7, "first_name": "Ali"}}))).unwrap();
        assert_eq!((c.here.len(), c.gone), (0, Some(7)));
        assert_eq!(change(&message("private", json!({"text": "salom"}))), None);
        let member = |status: &str, kind: &str| {
            change(
                &serde_json::from_value(json!({"chat_member": {"chat": {"id": -5, "type": kind},
                "new_chat_member": {"status": status, "user": {"id": 3, "first_name": "Gani"}}}}))
                .unwrap(),
            )
        };
        assert_eq!(member("member", "supergroup").unwrap().here, [(3, "Gani".to_string())]);
        assert_eq!(member("left", "supergroup").unwrap().gone, Some(3));
        assert_eq!(member("kicked", "group").unwrap().gone, Some(3));
        assert_eq!(member("member", "channel"), None);
    }

    #[test]
    fn mentions_point_at_the_names() {
        let people = [(1, "Ali".to_string()), (2, "🔥 Vali @reklama".to_string()), (3, "@".to_string())];
        let body = call_body(-1, "Keling 🃏", &people, &json!({}));
        let units: Vec<u16> = body["text"].as_str().unwrap().encode_utf16().collect();
        let marked: Vec<String> = body["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let at = e["offset"].as_u64().unwrap() as usize;
                String::from_utf16(&units[at..at + e["length"].as_u64().unwrap() as usize]).unwrap()
            })
            .collect();
        assert_eq!(marked, ["Ali", "🔥 Vali reklama", "🙂"]);
        assert_eq!(body["entities"][1]["user"]["id"], 2);
    }

    #[test]
    fn flood_wait_is_read() {
        assert_eq!(retry_after("sendMessage: Too Many Requests: retry after 17"), Some(17));
        assert_eq!(retry_after("sendMessage: Forbidden: bot was kicked"), None);
    }
}
