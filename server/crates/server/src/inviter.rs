//! Odam yoki AI ochgan stolga chaqirish. Ilovada bo'sh turgan odam taklif oynasini ko'radi,
//! anchadan beri kirmaganga AI nomidan qisqa xabar boradi. Xabarda ism doim «… AI» bo'lib turadi va uning o'zida
//! «Yozmang» tugmasi bor.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rand::RngExt;
use serde_json::json;

use crate::bank::{unix_now, unix_secs, Bank, BankError, Store, DAY, DAY_SHIFT};
use crate::friends::{Person, Start, REF_FIRST};
use crate::hub::Hub;
use crate::protocol::{ServerMsg, TableSummary};
use crate::telegram::{plain_name, thousands, Callback, Lang, Telegram};
use crate::writer::{Texts, Writer};

/// Taklifga kirmagan odam shuncha vaqtdan keyin yana chaqiriladi. O'ynab chiqqan odamga bu tegishli emas.
const CALL_EVERY: Duration = Duration::from_secs(10 * 60);
/// Odam ochgan stolga: u jonli raqib, shuning uchun tezroq va har bo'sh o'ringa bir nechta odam chaqiriladi
/// (hammasi ham kelavermaydi).
const HUMAN_SETTLE: Duration = Duration::from_secs(5);
const HUMAN_CALL_EVERY: Duration = Duration::from_secs(2 * 60);
const PER_SEAT: usize = 3;
/// Taklif oynasi ekranda 15 soniya turadi: shu orada o'sha stolga boshqa odam chaqirilmaydi, aks holda
/// ikkinchi kelgan odam «stol to'la» degan javob oladi.
const ROOM_HOLD: Duration = Duration::from_secs(17);
/// Bot xabarlari faqat kunduzi (Toshkent vaqti) ketadi.
const HOURS: std::ops::Range<u64> = 10..21;
/// Ro'yxat bazadan soatiga bir marta olinadi: uxlab yotgan baza har daqiqada uyg'otilmaydi.
const REFILL: Duration = Duration::from_secs(3_600);
const BATCH: i64 = 200;

/// Shuncha vaqt kirmagan odamgagina yoziladi, juda eskilarga tegilmaydi.
const AWAY: i64 = 3 * 3_600;
const LOST: i64 = 45 * DAY as i64;
/// Bir odamga kuniga ko'pi bilan bitta. 20 soat: kechagidan biroz ertaroq ham ketadi, soati kundan kunga surilib qolmasin.
const AGAIN: i64 = 20 * 3_600;
/// Xabarga ham kirmayotgan bo'lsa oraliq uzayib boradi: 1, 2, 3 kun, keyin haftada bir marta.
const GAPS: [i64; 4] = [AGAIN, AGAIN + DAY as i64, AGAIN + 2 * DAY as i64, AGAIN + 6 * DAY as i64];
/// Havola bilan kirgan do'st shuncha vaqt o'ynamasa taklif qilganga eslatiladi (har do'st uchun bir marta).
const REF_WAIT: i64 = 3 * 3_600;
/// Boshqa bot xabaridan keyin eslatmagacha shuncha vaqt o'tadi.
pub(crate) const QUIET: i64 = 3 * 3_600;
/// Botni to'xtatgan odam.
pub(crate) const BLOCKED: i32 = 1_000;

pub struct Inviter {
    bank: Bank,
    hub: Arc<Hub>,
    telegram: Option<Arc<Telegram>>,
    /// Ilovada bo'sh turganlar: qachondan beri va oxirgi taklif.
    idle: Mutex<HashMap<i64, Idle>>,
    /// Shuncha soniya o'ynamay turgan odamni AI chaqiradi. Admin paneldan o'zgaradi.
    settle: AtomicU64,
    /// Qaysi stolga oxirgi marta qachon chaqirilgan.
    rooms: Mutex<HashMap<String, Instant>>,
    letters: Mutex<Letters>,
    /// Kalit qo'shilgan bo'lsa matnlarni har kuni AI yozadi.
    pub writer: Arc<Writer>,
}

struct Idle {
    /// Ilovaga kirgan.
    since: Instant,
    /// Oxirgi marta stolda o'tirgan (hali o'ynamagan bo'lsa ilovaga kirgan) payti.
    rested: Instant,
    called: Option<Instant>,
    /// Chaqirishga ruxsati (bazadan bir marta o'qiladi): ilovasi ochiq qolgan odam uxlagan bazani har 10 daqiqada uyg'otmasin.
    allowed: Option<bool>,
}

impl Idle {
    fn new() -> Idle {
        let now = Instant::now();
        Idle { since: now, rested: now, called: None, allowed: None }
    }
}

#[derive(Default)]
struct Letters {
    filled: Option<Instant>,
    queue: VecDeque<(i64, Option<String>)>,
}

/// Toshkentda hozir soat nechi.
fn hour(now: u64) -> u64 {
    (now + DAY_SHIFT) % DAY / 3_600
}

/// Bot xabarlari yuborsa bo'ladigan payt.
pub(crate) fn day_time(now: u64) -> bool {
    HOURS.contains(&hour(now))
}

impl Inviter {
    pub fn new(bank: Bank, hub: Arc<Hub>, telegram: Option<Arc<Telegram>>, writer: Arc<Writer>) -> Inviter {
        Inviter {
            bank,
            hub,
            telegram,
            idle: Mutex::default(),
            settle: AtomicU64::new(crate::admin::AI_IDLE),
            rooms: Mutex::default(),
            letters: Mutex::default(),
            writer,
        }
    }

    /// Ilovada bo'sh turganlarga taklif (AI stoliga bir vaqtda bitta odam). `busy`: stolda o'tirganlar, ularga xalaqit berilmaydi.
    pub async fn call(&self, room: &TableSummary, busy: &HashSet<i64>) -> bool {
        self.call_after(room, busy, if room.hosted { self.idle() } else { HUMAN_SETTLE }).await
    }

    pub fn idle(&self) -> Duration {
        Duration::from_secs(self.settle.load(Ordering::Relaxed))
    }

    pub fn set_idle(&self, time: Duration) {
        self.settle.store(time.as_secs(), Ordering::Relaxed);
    }

    /// Hozir stolda o'tirganlar (mashqda ham): bo'sh turish vaqti ular uchun o'yindan keyin sanaladi.
    pub fn playing(&self, busy: &HashSet<i64>) {
        let mut idle = self.idle.lock().expect("qulf");
        for id in busy {
            if let Some(i) = idle.get_mut(id) {
                i.rested = Instant::now();
            }
        }
    }

    pub async fn call_after(&self, room: &TableSummary, busy: &HashSet<i64>, settle: Duration) -> bool {
        let free: HashSet<i64> = self.hub.ids().into_iter().filter(|id| !busy.contains(id)).collect();
        let every = if room.hosted { CALL_EVERY } else { HUMAN_CALL_EVERY };
        let most = if room.hosted { 1 } else { (room.settings.players - room.seated) * PER_SEAT };
        let ready: Vec<i64> = {
            let mut idle = self.idle.lock().expect("qulf");
            // Ketgan odamning oxirgi taklifi biroz eslab turiladi: qayta kirishi bilan yana chaqirilmasin.
            idle.retain(|id, i| free.contains(id) || i.called.is_some_and(|t| t.elapsed() < CALL_EVERY));
            free.iter()
                .filter(|&&id| {
                    let i = idle.entry(id).or_insert_with(Idle::new);
                    // AI taklifidan keyin o'ynab chiqqan odam yana bo'sh tursa, uzoq kutilmay chaqiriladi.
                    let (from, again) =
                        if room.hosted { (i.rested, i.called.is_some_and(|t| t < i.rested)) } else { (i.since, false) };
                    from.elapsed() >= settle && (again || i.called.is_none_or(|t| t.elapsed() >= every))
                })
                .copied()
                .collect()
        };
        {
            let mut rooms = self.rooms.lock().expect("qulf");
            rooms.retain(|_, t| t.elapsed() < ROOM_HOLD);
            if rooms.contains_key(&room.code) {
                return false;
            }
        }
        let host = room.people.first().copied().filter(|_| !room.hosted).unwrap_or(crate::bank::HOUSE);
        let msg = ServerMsg::FriendCall {
            from: Person { id: host, name: room.host.clone(), photo: room.photo.clone() },
            code: room.code.clone(),
            game: room.settings.game,
            players: room.settings.players,
            stake: room.settings.stake,
            voice: false,
        };
        let mut called = 0;
        for id in ready {
            // Do'stlar chaqiruvini o'chirgan odamni AI ham chaqirmaydi.
            if self.allowed(id).await && self.hub.send(id, &msg) {
                self.rooms.lock().expect("qulf").insert(room.code.clone(), Instant::now());
                called += 1;
                if called == most {
                    break;
                }
            }
        }
        called > 0
    }

    /// Navbati kelgan odamni chaqirsa bo'ladimi. Bazadan faqat birinchi marta so'raladi.
    async fn allowed(&self, id: i64) -> bool {
        let known = self.idle.lock().expect("qulf").get_mut(&id).and_then(|i| {
            i.called = Some(Instant::now());
            i.allowed
        });
        if let Some(on) = known {
            return on;
        }
        let Ok(found) = self.bank.contact(id).await else { return false };
        let on = found.is_some_and(|(_, on)| on);
        if let Some(i) = self.idle.lock().expect("qulf").get_mut(&id) {
            // Shu orada odamning o'zi o'zgartirgan bo'lsa, uniki qoladi.
            return *i.allowed.get_or_insert(on);
        }
        on
    }

    /// Odam do'stlar chaqiruvini yoqdi yoki o'chirdi.
    pub fn allow(&self, id: i64, on: bool) {
        if let Some(i) = self.idle.lock().expect("qulf").get_mut(&id) {
            i.allowed = Some(on);
        }
    }

    /// Navbatdagi bitta odamga bot xabari (har chaqirilganda ko'pi bilan bitta).
    pub async fn write(&self) -> bool {
        HOURS.contains(&hour(unix_secs())) && self.write_now().await
    }

    pub async fn write_now(&self) -> bool {
        let Some(tg) = self.telegram.as_ref() else { return false };
        // Yozadigan odam bor bo'lsagina AI'dan bugungi matnlar so'raladi; ular tayyor bo'lguncha navbat kutadi.
        let waiting = !self.letters.lock().expect("qulf").queue.is_empty();
        if waiting && !self.writer.ready(unix_secs()) {
            return false;
        }
        let next = {
            let mut l = self.letters.lock().expect("qulf");
            let stale = l.filled.is_none_or(|t| t.elapsed() >= REFILL);
            match l.queue.pop_front() {
                Some(p) => Some(p),
                None if stale => {
                    l.filled = Some(Instant::now());
                    None
                }
                None => return false,
            }
        };
        let Some((id, lang)) = next else {
            match self.bank.ai_letter_list(BATCH).await {
                Ok(list) => self.letters.lock().expect("qulf").queue.extend(list),
                Err(e) => tracing::warn!(error = ?e, "AI xabarlari ro'yxati olinmadi"),
            }
            return false;
        };
        // Faqat nomini bergan admin nomidan yoziladi.
        let faces = self.bank.ai_faces().await.unwrap_or_default();
        let names: Vec<String> = faces.iter().map(|f| plain_name(&f.name, 24)).filter(|n| !n.is_empty()).collect();
        if names.is_empty() || self.hub.is_online(id) || !matches!(self.bank.ai_letter_claim(id).await, Ok(true)) {
            return false;
        }
        let name = names[rand::rng().random_range(0..names.len())].clone();
        let lang = Lang::from_code(lang.as_deref());
        let now = unix_secs();
        let (wallet, battle) = (self.bank.wallet(id, now).await, self.bank.battle_latest().await);
        let facts = Facts {
            gift: wallet.as_ref().is_ok_and(|w| w.daily_ready),
            balance: wallet.map_or(0, |w| w.balance),
            battle: matches!(battle, Ok(Some(b)) if b.closed_at.is_none() && b.ends_at > now as i64),
        };
        // Majburiy guruhga qo'shilmagan odam o'ynay olmaydi: unga avval qo'shilish taklif qilinadi.
        let lacks = crate::gate::lacks(&self.bank, tg, id).await.map(|m| m.channels).unwrap_or_default();
        if let Some(group) = lacks.into_iter().find(|c| c.kind.ends_with("group")) {
            let done = self.bank.tasks(id).await.is_ok_and(|t| t.iter().any(|t| t.id == group.id && t.done));
            let reward = if done { 0 } else { group.reward };
            let (text, join, play) = join_letter(lang, &name, turn_of(id, now), &facts, reward);
            let rows = json!([
                [{"text": join, "url": group.link}],
                [{"text": play, "web_app": {"url": tg.app_url(&Start { online: true, ..Start::default() })}}],
                [switch(lang, true)],
            ]);
            let sent = self.post(tg, id, &text, rows).await;
            if sent {
                tracing::info!("guruhda yo'q o'yinchi guruhga chaqirildi");
            }
            return sent;
        }
        let fresh = self.writer.today(now);
        let few = self.bank.games_played(id).await.ok().filter(|_| own_turn(id, now)).and_then(|g| few_games(lang, g));
        let (mut text, play) = letter(lang, &name, turn(id, now), &facts, fresh.as_deref());
        if let Some(own) = few {
            text = format!("🃏 {name} 🤖: {own}");
        }
        let link = Start { online: true, ..Start::default() };
        let rows = json!([[{"text": play, "web_app": {"url": tg.app_url(&link)}}], [switch(lang, true)]]);
        self.post(tg, id, &text, rows).await
    }

    /// Havolasi bilan kirgan do'sti hali o'ynamagan odamlarga eslatma, soatiga bir marta qaraladi.
    pub async fn remind(&self) {
        if day_time(unix_secs()) {
            self.remind_now(REF_WAIT).await;
        }
    }

    /// Qaytadi: nechta xabar ketdi.
    pub async fn remind_now(&self, wait: i64) -> usize {
        let Some(tg) = self.telegram.as_ref() else { return 0 };
        let list = match self.bank.claim_idle_refs(wait, AGAIN, &self.hub.ids()).await {
            Ok(list) => list,
            Err(e) => {
                tracing::warn!(error = ?e, "o'ynamagan do'stlar ro'yxati olinmadi");
                return 0;
            }
        };
        let mut sent = 0;
        for r in list {
            let lang = Lang::from_code(r.lang.as_deref());
            let (text, call) = idle_friends(lang, &r.names);
            let link = Start { friends: true, ..Start::default() };
            let rows = json!([[{"text": call, "web_app": {"url": tg.app_url(&link)}}], [switch(lang, true)]]);
            sent += usize::from(self.post(tg, r.inviter, &text, rows).await);
        }
        if sent > 0 {
            tracing::info!(sent, "o'ynamagan do'stlari eslatildi");
        }
        sent
    }

    /// Aksiya xabari bitta odamga.
    pub(crate) async fn promo(&self, tg: &Telegram, id: i64, lang: Lang) -> bool {
        let (text, rows) = crate::promo::letter(tg, id, lang);
        self.post(tg, id, &text, rows).await
    }

    async fn post(&self, tg: &Telegram, id: i64, text: &str, rows: serde_json::Value) -> bool {
        let body = json!({"chat_id": id, "text": text, "reply_markup": {"inline_keyboard": rows}});
        match tg.call("sendMessage", body).await {
            Ok(_) => true,
            Err(e) => {
                tracing::debug!(error = %e, "AI xabari yuborilmadi");
                // Botni to'xtatgan yoki hech qachon START bosmagan (faqat ilovaga kirgan) odam.
                if crate::telegram::cannot_write(&e) {
                    let _ = self.bank.ai_letter_blocked(id).await;
                }
                false
            }
        }
    }

    /// Xabar ostidagi «Yozmang» / «Yana yozing» tugmasi.
    pub async fn pressed(&self, cb: &Callback) {
        let Some(tg) = self.telegram.as_ref() else { return };
        let on = match cb.data.as_deref() {
            Some("ai_off") => false,
            Some("ai_on") => true,
            _ => return,
        };
        let saved = self.bank.set_ai_letters(cb.from.id, on).await.is_ok();
        let lang = Lang::from_code(cb.from.language_code.as_deref());
        let text = match (saved, on, lang) {
            (false, _, Lang::Uz) => "Hozir bo‘lmadi, birozdan keyin bosing",
            (false, _, Lang::Ru) => "Не получилось, попробуйте чуть позже",
            (false, _, Lang::En) => "That didn’t work, try again a bit later",
            (_, false, Lang::Uz) => "Yaxshi, endi yozmayman",
            (_, false, Lang::Ru) => "Хорошо, больше не пишу",
            (_, false, Lang::En) => "OK, no more messages",
            (_, true, Lang::Uz) => "Yaxshi, yana yozib turaman",
            (_, true, Lang::Ru) => "Хорошо, буду писать",
            (_, true, Lang::En) => "OK, I’ll write again",
        };
        let _ = tg.call("answerCallbackQuery", json!({"callback_query_id": cb.id, "text": text})).await;
        if let (true, Some(m)) = (saved, cb.message.as_ref()) {
            let play = letter(lang, "", 0, &Facts::default(), None).1;
            let link = Start { online: true, ..Start::default() };
            let body = json!({
                "chat_id": m.chat.id,
                "message_id": m.message_id,
                "reply_markup": {"inline_keyboard": [
                    [{"text": play, "web_app": {"url": tg.app_url(&link)}}],
                    [switch(lang, on)],
                ]},
            });
            let _ = tg.call("editMessageReplyMarkup", body).await;
        }
    }
}

pub(crate) fn switch(lang: Lang, on: bool) -> serde_json::Value {
    let text = match (lang, on) {
        (Lang::Uz, true) => "🔕 Menga yozmang",
        (Lang::Ru, true) => "🔕 Не писать мне",
        (Lang::En, true) => "🔕 Don’t write to me",
        (Lang::Uz, false) => "🔔 Yana yozing",
        (Lang::Ru, false) => "🔔 Писать снова",
        (Lang::En, false) => "🔔 Write again",
    };
    json!({"text": text, "callback_data": if on { "ai_off" } else { "ai_on" }})
}

/// «Do'stingiz kirdi, lekin hali o'ynamadi» xabari va tugmasi.
fn idle_friends(lang: Lang, names: &[String]) -> (String, &'static str) {
    let known: Vec<String> = names.iter().map(|n| plain_name(n, 24)).filter(|n| !n.is_empty()).take(3).collect();
    let (one, rest) = (names.len() == 1, names.len() - known.len());
    let coins = thousands(REF_FIRST);
    let mut who = known.join(", ");
    if who.is_empty() {
        who = match (lang, one) {
            (Lang::Uz, true) => "Do‘stingiz".into(),
            (Lang::Uz, false) => format!("{rest} ta do‘stingiz"),
            (Lang::Ru, true) => "Ваш друг".into(),
            (Lang::Ru, false) => format!("Ваши друзья ({rest})"),
            (Lang::En, true) => "Your friend".into(),
            (Lang::En, false) => format!("{rest} of your friends"),
        };
    } else if rest > 0 {
        who += &match lang {
            Lang::Uz => format!(" va yana {rest} do‘stingiz"),
            Lang::Ru => format!(" и ещё {rest}"),
            Lang::En => format!(" and {rest} more"),
        };
    }
    match (lang, one) {
        (Lang::Uz, true) => (format!("👋 {who} havolangiz bilan kirdi, lekin hali o‘ynamadi.\n\nStolga chaqiring: birinchi o‘yinidan keyin ikkalangizga {coins} tangadan!"), "🃏 Stolga chaqirish"),
        (Lang::Uz, false) => (format!("👋 {who} havolangiz bilan kirdi, lekin hali o‘ynamadi.\n\nStolga chaqiring: har birining birinchi o‘yinidan keyin sizga ham, unga ham {coins} tangadan!"), "🃏 Stolga chaqirish"),
        (Lang::Ru, true) => (format!("👋 По вашей ссылке: {who}. Но первой партии ещё не было.\n\nПозовите за стол: после неё вам обоим по {coins} монет!"), "🃏 Позвать за стол"),
        (Lang::Ru, false) => (format!("👋 По вашей ссылке: {who}. Но первой партии у них ещё не было.\n\nПозовите за стол: за первую партию каждого и вам, и другу по {coins} монет!"), "🃏 Позвать за стол"),
        (Lang::En, true) => (format!("👋 {who} joined with your link but hasn’t played yet.\n\nCall them to a table: after their first game you both get {coins} coins!"), "🃏 Call to a table"),
        (Lang::En, false) => (format!("👋 {who} joined with your link but haven’t played yet.\n\nCall them to a table: for each friend’s first game you both get {coins} coins!"), "🃏 Call to a table"),
    }
}

/// Xabarda faqat rost gap aytiladi: shu odam uchun hozir nimalar bor.
#[derive(Default)]
struct Facts {
    /// Bugungi sovg'a hali olinmagan.
    gift: bool,
    balance: i64,
    /// Viloyatlar jangi ketyapti.
    battle: bool,
}

pub(crate) const LETTERS: usize = 12;
/// Sharti bor matnlarning o'rni: sovg'a, viloyatlar jangi, hisobdagi tanga.
pub(crate) const GIFT: usize = 1;
pub(crate) const BATTLE: usize = 3;
pub(crate) const COINS: usize = 5;

/// Har kuni navbatdagi matn, har kimga o'zinikidan boshlab: bir odamga ketma-ket ikki marta bir xil gap bormaydi.
fn turn(id: i64, now: u64) -> usize {
    turn_of(id, now) % LETTERS
}

fn turn_of(id: i64, now: u64) -> usize {
    (id as u64 % LETTERS as u64 + (now + DAY_SHIFT) / DAY) as usize
}

/// Guruhda yo'q o'yinchiga: qiziqarli sabab va ikki qadam (qo'shilish, keyin o'ynash).
/// `reward`: qo'shilgani uchun hali olinmagan tanga.
fn join_letter(
    lang: Lang,
    name: &str,
    pick: usize,
    facts: &Facts,
    reward: i64,
) -> (String, &'static str, &'static str) {
    let coins = thousands(facts.balance);
    let gift = thousands(reward);
    let (mut texts, steps) = match lang {
        Lang::Uz => (
            vec![
                "Hamma o‘yinchilar endi bitta guruhda 🔥\n\nQo‘shiling, u yerda raqib topish oson!".to_string(),
                "Davramizda siz yetishmayapsiz 😄\n\nGuruhga qo‘shiling, keyin bir qo‘l o‘ynaymiz!".to_string(),
            ],
            ("1️⃣ Guruhga qo‘shilish", "2️⃣ Kirib o‘ynash"),
        ),
        Lang::Ru => (
            vec![
                "Все игроки теперь в одной группе 🔥\n\nВступайте, там легко найти соперника!".to_string(),
                "В нашей компании не хватает вас 😄\n\nВступайте в группу, и сыграем партию!".to_string(),
            ],
            ("1️⃣ Вступить в группу", "2️⃣ Зайти и сыграть"),
        ),
        Lang::En => (
            vec![
                "All the players are in one group now 🔥\n\nJoin us, it’s easy to find an opponent there!".to_string(),
                "Our circle is missing you 😄\n\nJoin the group and let’s play a game!".to_string(),
            ],
            ("1️⃣ Join the group", "2️⃣ Come and play"),
        ),
    };
    if reward > 0 {
        texts.push(match lang {
            Lang::Uz => format!("Guruhga qo‘shilganga {gift} tanga sovg‘a 🎁\n\nQo‘shiling va o‘yindagi «Vazifalar»dan oling, keyin o‘ynaymiz!"),
            Lang::Ru => format!("За вступление в группу дарим монеты: {gift} 🎁\n\nВступите, заберите их в разделе «Задания», и сыграем!"),
            Lang::En => format!("Join the group and get {gift} coins 🎁\n\nCollect them in “Tasks” inside the game, then let’s play!"),
        });
    }
    if facts.battle {
        texts.push(match lang {
            Lang::Uz => "Viloyatlar jangi ketyapti ⚔️ Viloyatingizga sizning g‘alabangiz kerak!\n\nGuruhga qo‘shiling va ochko qo‘shing.".into(),
            Lang::Ru => "Идёт битва областей ⚔️ Вашей области нужна ваша победа!\n\nВступайте в группу и приносите очки.".into(),
            Lang::En => "The battle of regions is on ⚔️ Your region needs your win!\n\nJoin the group and score points.".into(),
        });
    }
    if facts.balance >= 1_000 {
        texts.push(match lang {
            Lang::Uz => {
                format!("Hisobingizda {coins} tanga kutib turibdi 💰\n\nGuruhga qo‘shiling va o‘yinni davom ettiring!")
            }
            Lang::Ru => format!("На вашем счету ждут монеты: {coins} 💰\n\nВступайте в группу и продолжайте игру!"),
            Lang::En => format!("Your balance has {coins} coins waiting 💰\n\nJoin the group and keep playing!"),
        });
    }
    let text = &texts[pick % texts.len()];
    (format!("🃏 {name} 🤖: {text}"), steps.0, steps.1)
}

/// Xabar matni va o'yin tugmasi. `name` oxiriga «AI» shu yerda qo'shiladi. `fresh`: AI bugun yozgan matnlar.
fn letter(lang: Lang, name: &str, pick: usize, facts: &Facts, fresh: Option<&Texts>) -> (String, &'static str) {
    let coins = thousands(facts.balance);
    let (texts, play): ([&str; LETTERS], _) = match lang {
        Lang::Uz => (
            [
                "Stol ochdim, raqib kutyapman! Bir qo‘l o‘ynaymizmi?\n\nKartani yaxshi eslab qolaman, yutish oson bo‘lmaydi 😎",
                "Bugungi sovg‘angiz hali olinmagan 🎁\n\nKirib oling, keyin bir qo‘l o‘ynaymiz!",
                "Hali meni yutolmaganlar ko‘p 😄 Siz-chi, eplay olasizmi?\n\nBura yoki Durak, tanlang.",
                "Viloyatlar jangi ketyapti ⚔️\n\nHar bir g‘alabangiz viloyatingizga ochko qo‘shadi. Yordam bering!",
                "Kartalar aralashtirilgan, joyingiz tayyor!\n\nBitta o‘yin atigi bir necha daqiqa.",
                "Hisobingizda {n} tanga kutib turibdi 💰\n\nBir qo‘l o‘ynab, kim kuchli ekanini bilib olamizmi?",
                "Bugun omad kimda? 🍀\n\nBir qo‘l Bura, shunda bilamiz.",
                "Durakda oxirida kartasi bilan kim qoladi: menmi yoki sizmi? 😄\n\nKeling, tekshirib ko‘ramiz.",
                "Choy damlanguncha bir qo‘l karta o‘ynaymizmi? ☕\n\nMen tayyorman.",
                "Miyani charxlab olamizmi? 🧠\n\nChiqqan kozirlarni eslab qoling, men ham eslab qolaman.",
                "Do‘stlaringizni ham chaqiring 🔥\n\nTo‘rt kishi bo‘lib o‘ynash yanada qiziq, joy hammaga yetadi.",
                "Yutsangiz, tan beraman 🤝 Yutqazsangiz, qayta o‘ynaymiz.\n\nBoshladikmi?",
            ],
            "🃏 Kirib o‘ynash",
        ),
        Lang::Ru => (
            [
                "Я открыл стол и жду соперника! Сыграем партию?\n\nКарты я запоминаю хорошо, легко не будет 😎",
                "Ваш сегодняшний подарок ещё не получен 🎁\n\nЗаходите за ним, а потом сыграем партию!",
                "Многие меня ещё не обыграли 😄 А вы справитесь?\n\nБура или Дурак, выбирайте.",
                "Идёт битва областей ⚔️\n\nКаждая победа приносит очко вашей области. Помогите своим!",
                "Карты перетасованы, место для вас готово!\n\nОдна партия займёт всего несколько минут.",
                "На вашем счету ждут монеты: {n} 💰\n\nСыграем и узнаем, кто сильнее?",
                "Кому сегодня везёт? 🍀\n\nОдна партия в Буру, и узнаем.",
                "Кто останется с картами в Дураке: я или вы? 😄\n\nДавайте проверим.",
                "Пока заваривается чай, сыграем партию? ☕\n\nЯ на месте.",
                "Разомнём голову? 🧠\n\nЗапоминайте вышедшие козыри, я тоже запомню.",
                "Зовите и друзей 🔥\n\nВчетвером играть ещё интереснее, места хватит всем.",
                "Выиграете, признаю честно 🤝 Проиграете, сыграем ещё раз.\n\nНачнём?",
            ],
            "🃏 Зайти и сыграть",
        ),
        Lang::En => (
            [
                "I’ve opened a table and I’m waiting for an opponent! One game?\n\nI remember cards well, it won’t be easy 😎",
                "Today’s gift is still waiting for you 🎁\n\nCome and get it, then let’s play a game!",
                "Plenty of people haven’t beaten me yet 😄 Can you?\n\nBura or Durak, your choice.",
                "The battle of regions is on ⚔️\n\nEvery win gives your region a point. Help your team!",
                "The cards are shuffled and your seat is ready!\n\nOne game takes just a few minutes.",
                "Your balance has {n} coins waiting 💰\n\nOne game to find out who’s stronger?",
                "Who’s lucky today? 🍀\n\nOne game of Bura and we’ll know.",
                "Who’ll be left holding cards in Durak: me or you? 😄\n\nLet’s find out.",
                "One game while the tea is brewing? ☕\n\nI’m ready.",
                "Time to warm up the brain? 🧠\n\nKeep track of the trumps, I will too.",
                "Bring your friends 🔥\n\nFour players make it even more fun, there’s room for everyone.",
                "If you win, I’ll admit it 🤝 If you lose, we’ll play again.\n\nShall we start?",
            ],
            "🃏 Come and play",
        ),
    };
    let pick = pick % LETTERS;
    let fits = match pick {
        GIFT => facts.gift,
        BATTLE => facts.battle,
        COINS => facts.balance >= 1_000,
        _ => true,
    };
    // To'g'ri kelmasa o'rniga umumiy gap: 7, 9 yoki 11.
    let pick = if fits { pick } else { pick + 6 };
    let text = fresh.and_then(|t| t.get(lang, pick)).unwrap_or(texts[pick]).replace("{n}", &coins);
    (format!("🃏 {name} 🤖: {text}"), play)
}

/// Hali o'ynab ko'rmagan yoki bitta o'yindan keyin ketganga kunora o'ziga atalgan gap, orada umumiylari.
fn own_turn(id: i64, now: u64) -> bool {
    (id as u64 + (now + DAY_SHIFT) / DAY).is_multiple_of(2)
}

fn few_games(lang: Lang, games: i32) -> Option<&'static str> {
    Some(match (games, lang) {
        (0, Lang::Uz) => "Siz hali birinchi o‘yiningizni o‘ynamadingiz 🙂\n\nHech narsa yuklab olinmaydi, bir necha daqiqada tugaydi. Boshlaymizmi?",
        (0, Lang::Ru) => "Вы ещё не сыграли свою первую партию 🙂\n\nНичего скачивать не нужно, партия займёт пару минут. Начнём?",
        (0, Lang::En) => "You haven’t played your first game yet 🙂\n\nNothing to download, it takes just a few minutes. Shall we start?",
        (1, Lang::Uz) => "Bitta o‘yin o‘ynab ketib qoldingiz 🙂\n\nIkkinchisi doim qiziqroq bo‘ladi. Davom etamizmi?",
        (1, Lang::Ru) => "Вы сыграли одну партию и пропали 🙂\n\nВторая всегда интереснее. Продолжим?",
        (1, Lang::En) => "You played one game and disappeared 🙂\n\nThe second one is always more fun. Shall we go on?",
        _ => return None,
    })
}

/// Xotiradagi daftar uchun: kimga qachon yozilgan.
#[derive(Clone, Copy, Default)]
pub(crate) struct MemLetter {
    off: bool,
    at: Option<i64>,
    n: i32,
}

impl MemLetter {
    /// Xabar olmayman degan, botni to'xtatgan (va shundan beri kirmagan) yoki hozirgina xabar olgan.
    pub(crate) fn silent(&self, seen: i64, now: i64) -> bool {
        self.off || self.at.is_some_and(|at| now - at < QUIET || self.n >= BLOCKED && seen <= at)
    }

    fn due(&self, seen: i64, now: i64) -> bool {
        let away = now - seen;
        let gap = match self.at {
            None => true,
            Some(at) if seen > at => now - at > AGAIN,
            Some(at) => now - at > GAPS[(self.n - 1).clamp(0, 3) as usize] && self.n < BLOCKED,
        };
        !self.off && (AWAY..LOST).contains(&away) && gap
    }
}

/// Kimga yozsa bo'ladi (`MemLetter::due` ning bazadagi ko'rinishi).
macro_rules! due {
    () => {
        "p.id > 0 and p.calls and p.ai_letters
    and p.last_seen < now() - make_interval(secs => $1) and p.last_seen > now() - make_interval(secs => $2)
    and (p.ai_letter_at is null
         or (p.last_seen > p.ai_letter_at and p.ai_letter_at < now() - make_interval(secs => $3))
         or (p.last_seen <= p.ai_letter_at and p.ai_letter_n < $5
             and p.ai_letter_at < now() - make_interval(secs => ($4::float8[])[greatest(least(p.ai_letter_n, 4), 1)])))"
    };
}

impl Bank {
    /// Sinov uchun (faqat xotiradagi daftar): odam oxirgi marta shuncha soniya oldin kirgan.
    #[doc(hidden)]
    pub fn age_player(&self, id: i64, seconds: i64) {
        if let Store::Memory(m) = &self.store {
            if let Some(p) = m.lock().expect("qulf").players.get_mut(&id) {
                p.seen = unix_now() - seconds;
            }
        }
    }

    /// Oxirigacha o'ynagan o'yinlari soni.
    pub async fn games_played(&self, id: i64) -> Result<i32, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").friends.games(id)),
            Store::Pg(pool) => {
                let games = sqlx::query_scalar("select games from players where id = $1").bind(id);
                Ok(games.fetch_optional(pool).await?.unwrap_or(0))
            }
        }
    }

    /// Bugun yozsa bo'ladigan odamlar, tillari bilan.
    pub async fn ai_letter_list(&self, limit: i64) -> Result<Vec<(i64, Option<String>)>, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let m = m.lock().expect("qulf");
                let now = unix_now();
                let due = |id: &i64, seen: i64| {
                    *id > 0
                        && !m.friends.no_calls.contains(id)
                        && m.letters.get(id).copied().unwrap_or_default().due(seen, now)
                };
                let list = m.players.iter().filter(|(id, p)| due(id, p.seen));
                Ok(list.map(|(id, p)| (*id, p.lang.clone())).take(limit as usize).collect())
            }
            Store::Pg(pool) => {
                let sql =
                    concat!("select p.id, p.lang from players p where ", due!(), " order by p.last_seen desc limit $6");
                Ok(sqlx::query_as(sql)
                    .bind(AWAY as f64)
                    .bind(LOST as f64)
                    .bind(AGAIN as f64)
                    .bind(GAPS.map(|g| g as f64))
                    .bind(BLOCKED)
                    .bind(limit)
                    .fetch_all(pool)
                    .await?)
            }
        }
    }

    /// Xabar yuborishdan oldin belgilab qo'yiladi: bir odamga ikki marta ketmaydi. `false`: endi kerak emas.
    pub async fn ai_letter_claim(&self, id: i64) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let mut m = m.lock().expect("qulf");
                let now = unix_now();
                let Some(seen) = m.players.get(&id).map(|p| p.seen) else { return Ok(false) };
                let l = m.letters.entry(id).or_default();
                if !l.due(seen, now) {
                    return Ok(false);
                }
                l.n = if l.at.is_none_or(|at| seen > at) { 1 } else { l.n + 1 };
                l.at = Some(now);
                Ok(true)
            }
            Store::Pg(pool) => {
                let sql = concat!(
                    "update players p set ai_letter_at = now(),
                        ai_letter_n = case when p.ai_letter_at is null or p.last_seen > p.ai_letter_at then 1
                                           else p.ai_letter_n + 1 end
                     where p.id = $6 and ",
                    due!()
                );
                let done = sqlx::query(sql)
                    .bind(AWAY as f64)
                    .bind(LOST as f64)
                    .bind(AGAIN as f64)
                    .bind(GAPS.map(|g| g as f64))
                    .bind(BLOCKED)
                    .bind(id)
                    .execute(pool)
                    .await?;
                Ok(done.rows_affected() > 0)
            }
        }
    }

    /// Odam botni to'xtatgan: o'zi qayta kirmaguncha yozilmaydi.
    pub async fn ai_letter_blocked(&self, id: i64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").letters.entry(id).or_default().n = BLOCKED,
            Store::Pg(pool) => {
                sqlx::query("update players set ai_letter_n = $2 where id = $1")
                    .bind(id)
                    .bind(BLOCKED)
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }

    /// Odamning o'zi AI xabarlarini o'chirdi yoki yoqdi.
    pub async fn set_ai_letters(&self, id: i64, on: bool) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").letters.entry(id).or_default().off = !on,
            Store::Pg(pool) => {
                sqlx::query("update players set ai_letters = $2 where id = $1").bind(id).bind(on).execute(pool).await?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ilovasi ochiq qolgan odam har chaqirilganda baza uyg'onmasin: ruxsat bir marta o'qiladi.
    #[tokio::test]
    async fn permission_is_read_once() {
        let bank = Bank::memory();
        bank.enter(&crate::auth::PlayerInfo::new(7, "Ali"), None, None, 1_000).await.unwrap();
        let inviter = Inviter::new(bank.clone(), Arc::default(), None, Writer::new(bank.clone(), "", None));
        inviter.idle.lock().unwrap().insert(7, Idle::new());
        assert!(inviter.allowed(7).await);
        bank.set_calls(7, false).await.unwrap();
        assert!(inviter.allowed(7).await, "bazadan qayta so'ralmaydi");
        inviter.allow(7, false);
        assert!(!inviter.allowed(7).await, "o'zi o'chirsa darhol to'xtaydi");
        assert!(!inviter.allowed(8).await, "notanish odam");
    }

    #[test]
    fn letters_never_pester() {
        let now = 1_000 * DAY as i64;
        let day = DAY as i64;
        let l = |at: Option<i64>, n| MemLetter { off: false, at, n };
        assert!(l(None, 0).due(now - day, now));
        assert!(!l(None, 0).due(now - 3_600, now), "bugun kirgan");
        assert!(!l(None, 0).due(now - 60 * day, now), "juda eski");
        assert!(!l(Some(now - day / 2), 1).due(now - day, now), "kuniga bittadan ko'p emas");
        assert!(l(Some(now - day), 1).due(now - 5 * day, now), "ertasiga yana");
        assert!(!l(Some(now - day), 2).due(now - 5 * day, now), "kirmasa oraliq uzayadi");
        assert!(!l(Some(now - 5 * day), 9).due(now - 30 * day, now), "keyin haftada bir");
        assert!(l(Some(now - 7 * day), 9).due(now - 30 * day, now));
        assert!(!l(Some(now - 7 * day), BLOCKED).due(now - 30 * day, now), "botni to'xtatgan");
        assert!(l(Some(now - 4 * day), BLOCKED).due(now - 2 * day, now), "o'zi qaytib kirgan");
        assert!(!MemLetter { off: true, at: None, n: 0 }.due(now - day, now));
    }

    #[test]
    fn letters_say_who_writes() {
        let all = Facts { gift: true, balance: 12_500, battle: true };
        for lang in [Lang::Uz, Lang::Ru, Lang::En] {
            let texts: HashSet<String> = (0..LETTERS).map(|p| letter(lang, "Sardor", p, &all, None).0).collect();
            assert_eq!(texts.len(), LETTERS, "hammasi har xil");
            assert!(texts.iter().all(|t| t.starts_with("🃏 Sardor 🤖: ") && !t.contains("{n}")));
            // Yo'q narsa va'da qilinmaydi.
            for (p, sign) in [(1, "🎁"), (3, "⚔️"), (5, "💰")] {
                assert!(letter(lang, "S", p, &all, None).0.contains(sign));
                assert!(!letter(lang, "S", p, &Facts::default(), None).0.contains(sign));
            }
        }
        // Kuniga bir marta yozilganda ketma-ket 12 xabar ham takrorlanmaydi; sovg'asi ham, jang ham yo'q bo'lsa,
        // yonma-yon kunlarda baribir boshqa gap.
        for facts in [&all, &Facts::default()] {
            let day = |d: u64| letter(Lang::Uz, "S", turn(777, d * DAY), facts, None).0;
            assert!((0..40).all(|d| day(d) != day(d + 1) && day(d) != day(d + 2) && day(d) != day(d + 3)));
        }
        assert_eq!((hour(0), hour(19 * 3_600)), (5, 0));
        // Guruhga chaqiruv: har kuni boshqa sabab, yo'q narsa aytilmaydi.
        for lang in [Lang::Uz, Lang::Ru, Lang::En] {
            let day = |d: u64, f: &Facts, reward| join_letter(lang, "Sardor", turn_of(777, d * DAY), f, reward).0;
            let full: HashSet<String> = (0..5).map(|d| day(d, &all, 1_000)).collect();
            assert_eq!(full.len(), 5);
            assert!(full.iter().all(|t| t.starts_with("🃏 Sardor 🤖: ")));
            for d in 0..10 {
                let bare = day(d, &Facts::default(), 0);
                assert!(!["🎁", "⚔️", "💰"].iter().any(|s| bare.contains(s)), "{bare}");
                assert_ne!(bare, day(d + 1, &Facts::default(), 0));
            }
        }
        // Kam o'ynaganga o'z gapi kunora boradi, ko'p o'ynaganga yo'q.
        assert_ne!(own_turn(777, 0), own_turn(777, DAY));
        for lang in [Lang::Uz, Lang::Ru, Lang::En] {
            assert!(few_games(lang, 0).is_some() && few_games(lang, 0) != few_games(lang, 1));
            assert_eq!(few_games(lang, 2), None);
        }
    }
}
