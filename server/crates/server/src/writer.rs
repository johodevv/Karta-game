//! Taklif xabarlarini har kuni yangidan yozadigan AI (Google Gemini, bepul tarif yetadi). Kuniga bitta so'rov:
//! uch tilda 12 tadan matn, odamlarga shulardan boradi. So'rovda o'yinchi haqida hech narsa yo'q (ism ham, raqam ham).
//! Kalit bo'lmasa, limit tugasa yoki matn qoidadan chiqsa, o'rniga `inviter.rs` dagi tayyor matn ishlaydi.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aws_lc_rs::aead::{Aad, Nonce, RandomizedNonceKey, AES_256_GCM, NONCE_LEN};
use rand::seq::IndexedRandom;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::bank::{unix_secs, Bank, BankError, Store, DAY, DAY_SHIFT};
use crate::inviter::{BATTLE, COINS, GIFT, LETTERS};
use crate::protocol::{ApiError, ErrorCode};
use crate::telegram::Lang;

/// Xato bo'lsa shuncha vaqtdan keyin qayta so'raladi: bepul limit behuda sarflanmaydi.
const RETRY: Duration = Duration::from_secs(3_600);
const WAIT: Duration = Duration::from_secs(90);
/// Yangi kalitni tekshirish: egasi panelda kutib turadi.
const CHECK: Duration = Duration::from_secs(12);
/// Birinchisi aqlliroq, ikkinchisining bepul limiti kattaroq: birinchisi javob bermasa shu yozadi.
pub const MODELS: [&str; 2] = ["gemini-3.8-flash", "gemini-3.5-flash-lite"];

/// Kalitlar shuncha: bittasi ishlamay qolsa keyingisi olinadi.
pub const MAX_KEYS: usize = 4;
const GOOGLE: &str = "https://generativelanguage.googleapis.com";

pub struct Writer {
    base: String,
    seal: RandomizedNonceKey,
    bank: Bank,
    http: reqwest::Client,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// Matnlar qaysi kunniki.
    fresh: Option<(u64, Arc<Texts>)>,
    tried: Option<Instant>,
    busy: bool,
    /// Umuman kalit bormi: bo'lmasa bazaga ham, Google'ga ham murojaat qilinmaydi.
    keys: bool,
    /// Google qabul qilmagan kalitlar.
    bad: HashSet<i64>,
}

/// Admin paneldagi qator: kalitning o'zi hech qachon qaytarilmaydi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AiKeyRow {
    pub id: i64,
    pub tail: String,
    pub bad: bool,
}

/// Bazadagi qator.
#[derive(Clone, sqlx::FromRow)]
pub(crate) struct SealedKey {
    id: i64,
    sealed: String,
    tail: String,
}

struct Fail {
    /// Google kalitni tanimadi: boshqa kalit bilan urinib ko'rsa bo'ladi.
    refused: bool,
    /// So'rov Google'ga yetib bormadi yoki javobi yo'lda uzildi.
    lost: bool,
    text: String,
}

impl Fail {
    fn new(text: impl Into<String>) -> Fail {
        Fail { refused: false, lost: false, text: text.into() }
    }
}

/// Bir kunlik matnlar. `None`: bu o'rindagi matn yaroqsiz chiqqan, tayyori ishlatiladi.
#[derive(Default)]
pub struct Texts {
    uz: [Option<String>; LETTERS],
    ru: [Option<String>; LETTERS],
    en: [Option<String>; LETTERS],
}

impl Texts {
    pub fn get(&self, lang: Lang, pick: usize) -> Option<&str> {
        let list = match lang {
            Lang::Uz => &self.uz,
            Lang::Ru => &self.ru,
            Lang::En => &self.en,
        };
        list.get(pick)?.as_deref()
    }

    pub fn count(&self) -> usize {
        [&self.uz, &self.ru, &self.en].iter().flat_map(|l| l.iter()).flatten().count()
    }
}

/// Toshkent bo'yicha kun.
fn day(now: u64) -> u64 {
    (now + DAY_SHIFT) / DAY
}

impl Writer {
    /// `secret`: kalitlar shu bilan shifrlanadi (bot tokeni). `base`: testdagi soxta server.
    pub fn new(bank: Bank, secret: &str, base: Option<String>) -> Arc<Writer> {
        let seal = Sha256::digest(format!("kartaxona ai kalitlari:{secret}"));
        Arc::new(Writer {
            base: base.unwrap_or_else(|| GOOGLE.into()),
            seal: RandomizedNonceKey::new(&AES_256_GCM, &seal).expect("32 bayt"),
            bank,
            http: reqwest::Client::builder().timeout(WAIT).build().expect("HTTP mijoz"),
            state: Mutex::default(),
        })
    }

    /// Server yonganda: saqlangan kalit bormi.
    pub async fn load(&self) -> Result<(), BankError> {
        let some = !self.bank.ai_keys().await?.is_empty();
        self.state.lock().expect("qulf").keys = some;
        Ok(())
    }

    pub async fn keys(&self) -> Result<Vec<AiKeyRow>, BankError> {
        let keys = self.bank.ai_keys().await?;
        let s = self.state.lock().expect("qulf");
        let row =
            |k: SealedKey| AiKeyRow { bad: s.bad.contains(&k.id) || self.open(&k).is_none(), id: k.id, tail: k.tail };
        Ok(keys.into_iter().map(row).collect())
    }

    /// Yangi kalit: avval Google'dan ishlashi so'raladi (bu so'rov limitni sarflamaydi), keyin shifrlab saqlanadi.
    pub async fn add_key(self: &Arc<Self>, key: &str, by: i64) -> Result<(), ApiError> {
        let bad = |m: &str| ApiError::new(ErrorCode::BadRequest, m);
        let key = key.trim();
        if !(20..=300).contains(&key.len()) || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(bad("bu API kalitga o'xshamaydi"));
        }
        let have = self.bank.ai_keys().await?;
        if have.iter().any(|k| self.open(k).as_deref() == Some(key)) {
            return Err(bad("bu kalit allaqachon qo'shilgan"));
        }
        if have.len() >= MAX_KEYS {
            return Err(bad("ko'pi bilan 4 ta kalit"));
        }
        let url = format!("{}/v1beta/models?pageSize=1", self.base);
        let res = self.http.get(url).header("x-goog-api-key", key).timeout(CHECK).send().await;
        match res.map(|r| r.status().as_u16()) {
            // 429: kalit to'g'ri, faqat limiti hozircha tugagan.
            Ok(200 | 429) => {}
            Ok(400 | 401 | 403) => return Err(bad("Google bu kalitni qabul qilmadi")),
            _ => {
                return Err(ApiError::new(
                    ErrorCode::Unavailable,
                    "Google javob bermadi, birozdan keyin urinib ko'ring",
                ))
            }
        }
        if !self.bank.add_ai_key(&self.close(key), &key[key.len() - 4..], by).await? {
            return Err(bad("ko'pi bilan 4 ta kalit"));
        }
        {
            let mut s = self.state.lock().expect("qulf");
            s.keys = true;
            s.tried = None;
        }
        // Bugungi matnlar darhol yozilsin: egasi natijani panelda ko'radi.
        self.ready(unix_secs());
        Ok(())
    }

    pub async fn remove_key(&self, id: i64) -> Result<(), BankError> {
        self.bank.remove_ai_key(id).await?;
        self.load().await
    }

    fn close(&self, key: &str) -> String {
        let mut data = key.as_bytes().to_vec();
        let nonce = self.seal.seal_in_place_append_tag(Aad::empty(), &mut data).expect("shifrlash");
        hex::encode([nonce.as_ref().as_slice(), &data].concat())
    }

    /// Bot tokeni almashtirilgan bo'lsa eski kalitlar ochilmaydi: egasi ularni qaytadan qo'shadi.
    fn open(&self, key: &SealedKey) -> Option<String> {
        let mut data = hex::decode(&key.sealed).ok().filter(|d| d.len() > NONCE_LEN)?;
        let mut body = data.split_off(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(&data).ok()?;
        let plain = self.seal.open_in_place(nonce, Aad::empty(), &mut body).ok()?;
        String::from_utf8(plain.to_vec()).ok()
    }

    /// Bugungi matnlar tayyor bo'lsa beradi.
    pub fn today(&self, now: u64) -> Option<Arc<Texts>> {
        let s = self.state.lock().expect("qulf");
        s.fresh.as_ref().filter(|(d, _)| *d == day(now)).map(|(_, t)| Arc::clone(t))
    }

    /// Xabar yuborsa bo'ladimi. Bugungi matnlar hali yo'q bo'lsa yozishni boshlaydi va tugaguncha `false` qaytaradi.
    pub fn ready(self: &Arc<Self>, now: u64) -> bool {
        {
            let mut s = self.state.lock().expect("qulf");
            if s.busy {
                return false;
            }
            let have = s.fresh.as_ref().is_some_and(|(d, _)| *d == day(now));
            if !s.keys || have || s.tried.is_some_and(|t| t.elapsed() < RETRY) {
                return true;
            }
            s.busy = true;
            s.tried = Some(Instant::now());
        }
        let me = Arc::clone(self);
        tokio::spawn(async move {
            let texts = me.compose(now).await;
            let mut s = me.state.lock().expect("qulf");
            s.busy = false;
            if let Some(t) = texts {
                s.fresh = Some((day(now), Arc::new(t)));
            }
        });
        false
    }

    async fn compose(&self, now: u64) -> Option<Texts> {
        let keys = match self.bank.ai_keys().await {
            Ok(k) => k,
            Err(e) => {
                tracing::warn!(error = ?e, "AI kalitlari o'qilmadi");
                return None;
            }
        };
        let body = request(now);
        'keys: for (id, key) in keys.iter().filter_map(|k| Some((k.id, self.open(k)?))) {
            for model in MODELS {
                let mut got = self.ask(&key, model, &body).await;
                if got.as_ref().is_err_and(|e| e.lost) {
                    tokio::time::sleep(Duration::from_secs(1)).await; // aloqa uzildi: bir marta qayta so'raladi
                    got = self.ask(&key, model, &body).await;
                }
                match got {
                    Ok(t) if t.count() > 0 => {
                        tracing::info!(model, texts = t.count(), "AI bugungi taklif matnlarini yozdi");
                        self.state.lock().expect("qulf").bad.remove(&id);
                        return Some(t);
                    }
                    Ok(_) => tracing::warn!(model, "AI yozgan matnlar yaroqsiz"),
                    Err(e) if e.refused => {
                        tracing::warn!(id, error = %e.text, "Google AI kalitini qabul qilmadi");
                        self.state.lock().expect("qulf").bad.insert(id);
                        continue 'keys;
                    }
                    Err(e) => tracing::warn!(model, error = %e.text, "AI matn yozib bermadi"),
                }
            }
            // Kalit joyida, lekin limit tugagan yoki Google ishlamayapti: bir soatdan keyin yana so'raladi.
            return None;
        }
        None
    }

    async fn ask(&self, key: &str, model: &str, body: &Value) -> Result<Texts, Fail> {
        let url = format!("{}/v1beta/models/{model}:generateContent", self.base);
        let send = self.http.post(url).header("x-goog-api-key", key).json(body).send();
        let res = send.await.map_err(|e| Fail { lost: !e.is_timeout(), ..Fail::new(e.without_url().to_string()) })?;
        let status = res.status();
        let answer: Value = res.json().await.map_err(|e| Fail::new(format!("{status}: {}", e.without_url())))?;
        if !status.is_success() {
            let error = &answer["error"];
            let about_key = error["message"].as_str().is_some_and(|m| m.contains("API key"));
            return Err(Fail {
                refused: matches!(status.as_u16(), 401 | 403) || (status.as_u16() == 400 && about_key),
                lost: false,
                // Faqat qisqa holat nomi: xato matni jurnalga to'liq yozilmaydi.
                text: format!("{status} {}", error["status"].as_str().unwrap_or_default()),
            });
        }
        let first = &answer["candidates"][0];
        if first["finishReason"] != "STOP" {
            return Err(Fail::new(format!("tugallanmagan javob: {}", first["finishReason"])));
        }
        let parts = first["content"]["parts"].as_array().map(Vec::as_slice).unwrap_or_default();
        let text: String = parts.iter().filter(|p| p["thought"] != true).filter_map(|p| p["text"].as_str()).collect();
        let draft: Draft = serde_json::from_str(&text).map_err(|e| Fail::new(format!("javob JSON emas: {e}")))?;
        Ok(draft.check())
    }
}

impl Bank {
    pub(crate) async fn ai_keys(&self) -> Result<Vec<SealedKey>, BankError> {
        match &self.store {
            Store::Memory(m) => Ok(m.lock().expect("qulf").ai_keys.clone()),
            Store::Pg(pool) => {
                Ok(sqlx::query_as("select id, sealed, tail from ai_keys order by id").fetch_all(pool).await?)
            }
        }
    }

    /// `false`: joy qolmagan.
    async fn add_ai_key(&self, sealed: &str, tail: &str, by: i64) -> Result<bool, BankError> {
        match &self.store {
            Store::Memory(m) => {
                let keys = &mut m.lock().expect("qulf").ai_keys;
                let id = keys.last().map_or(1, |k| k.id + 1);
                let room = keys.len() < MAX_KEYS;
                if room {
                    keys.push(SealedKey { id, sealed: sealed.into(), tail: tail.into() });
                }
                Ok(room)
            }
            Store::Pg(pool) => {
                let sql = "insert into ai_keys (sealed, tail, added_by)
                           select $1, $2, $3 where (select count(*) from ai_keys) < $4";
                let q = sqlx::query(sql).bind(sealed).bind(tail).bind(by).bind(MAX_KEYS as i64);
                Ok(q.execute(pool).await?.rows_affected() > 0)
            }
        }
    }

    async fn remove_ai_key(&self, id: i64) -> Result<(), BankError> {
        match &self.store {
            Store::Memory(m) => m.lock().expect("qulf").ai_keys.retain(|k| k.id != id),
            Store::Pg(pool) => {
                sqlx::query("delete from ai_keys where id = $1").bind(id).execute(pool).await?;
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Draft {
    uz: Part,
    ru: Part,
    en: Part,
}

#[derive(Deserialize)]
struct Part {
    general: Vec<String>,
    gift: String,
    battle: String,
    coins: String,
}

impl Draft {
    fn check(self) -> Texts {
        Texts { uz: self.uz.check(Lang::Uz), ru: self.ru.check(Lang::Ru), en: self.en.check(Lang::En) }
    }
}

impl Part {
    /// Tayyor matnlar bilan bir xil tartib: sovg'a, jang va tanga haqidagilar o'z o'rnida.
    fn check(self, lang: Lang) -> [Option<String>; LETTERS] {
        let mut general = self.general.into_iter();
        let mut out: [Option<String>; LETTERS] = Default::default();
        for i in 0..LETTERS {
            let raw = match i {
                GIFT => Some(self.gift.clone()),
                BATTLE => Some(self.battle.clone()),
                COINS => Some(self.coins.clone()),
                _ => general.next(),
            };
            let good = raw.and_then(|t| clean(&t, lang, i));
            if good.is_some() && !out.contains(&good) {
                out[i] = good;
            }
        }
        out
    }
}

/// Va'da, pul va tashqi havola haqidagi so'zlar: hech qaysi matnda bo'lmaydi.
const NEVER: [&str; 24] = [
    "http",
    "www.",
    ".uz",
    ".com",
    "t.me",
    "@",
    "<",
    "dollar",
    "so‘m",
    "so'm",
    "stars",
    "sovrin",
    "mukofot",
    "naqd",
    "казино",
    "casino",
    "kazino",
    "приз",
    "prize",
    "деньг",
    "money",
    "рубл",
    "cash",
    "stavka",
];
/// Sovg'a so'zi faqat sovg'a matnida: boshqasida yo'q narsa va'da qilingan bo'lardi.
const PRESENT: [&str; 7] = ["sovg", "bonus", "бонус", "подар", "gift", "🎁", "tekin"];
const FIGHT: [&str; 5] = ["viloyat", "област", "region", "регион", "⚔"];

/// Matn qoidaga to'g'ri kelsa tozalangan holda qaytadi.
fn clean(raw: &str, lang: Lang, pick: usize) -> Option<String> {
    let mut t = raw.trim().replace('\r', "");
    if lang == Lang::Uz {
        for (from, to) in [("o'", "o‘"), ("g'", "g‘"), ("O'", "O‘"), ("G'", "G‘"), ("oʻ", "o‘"), ("gʻ", "g‘")]
        {
            t = t.replace(from, to);
        }
        for (from, to) in [("o’", "o‘"), ("g’", "g‘"), ("O’", "O‘"), ("G’", "G‘"), ("Oʻ", "O‘"), ("Gʻ", "G‘")]
        {
            t = t.replace(from, to);
        }
    }
    let low = t.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
    let rest = t.replace("{n}", "");
    let cyrillic = rest.chars().filter(|c| ('\u{400}'..='\u{4ff}').contains(c)).count();
    let latin = rest.chars().filter(char::is_ascii_alphabetic).count();
    let ok = (20..=260).contains(&t.chars().count())
        && t.lines().count() <= 5
        && t.matches("{n}").count() == usize::from(pick == COINS)
        // Raqam: tekshirib bo'lmaydigan va'da (miqdor, vaqt, odam soni).
        && !rest.contains(|c: char| c.is_ascii_digit() || c == '{' || c == '}')
        && !has(&NEVER)
        && has(&PRESENT) == (pick == GIFT)
        && has(&FIGHT) == (pick == BATTLE)
        && if lang == Lang::Ru { cyrillic > latin * 5 } else { cyrillic == 0 };
    ok.then_some(t)
}

const MOODS: [&str; 12] = [
    "playful challenge",
    "friendly teasing",
    "a tiny card-game riddle or trick",
    "a cosy evening at home",
    "a coffee or tea break",
    "a mysterious sealed card",
    "sports-commentator excitement",
    "a one-line joke about trumps",
    "curiosity: something is about to happen at the table",
    "respect for a strong player",
    "a memory duel",
    "gathering friends around one table",
];

const RULES: &str = "You write short Telegram messages for Kartaxona, a free card-game mini app from Uzbekistan \
(games: Bura and Durak, played online with real people or with an AI opponent). You ARE the AI opponent and you \
write to a player who has not opened the game for a while. Goal: make them smile, get curious and open the game.\n\
Rules for every message:\n\
- One or two short sentences, then optionally an empty line and one more short sentence. 40 to 180 characters.\n\
- Sound like a witty friend, never like an advert. One or two emoji. Each message has a different idea and opening.\n\
- Polite form of address (Uzbek: siz; Russian: вы). Never guess the player's name or gender.\n\
- Never use digits, links, usernames, hashtags or markup.\n\
- Never promise prizes, bonuses, winnings or money, and never mention betting: coins in the game are only for play.\n\
- Never invent facts: no claims about who is online, how many people play, or what the player did before.\n\
- Never pressure, guilt-trip or fake urgency. Never claim to be a human.\n\
- Uzbek: natural everyday Uzbek in Latin script with o‘ and g‘, the way people in Tashkent write to friends, not a \
translation. Russian and English: natural too; write each language on its own, do not translate one from another.\n\
Fields, for each of uz, ru, en:\n\
- general: nine messages about playing. Do not mention gifts, coins, regions or battles in them.\n\
- gift: today's free daily gift is waiting in the app and has not been taken yet; use the word sovg‘a / подарок / gift.\n\
- battle: a friendly battle of regions is on, each win against a real player gives the player's region a point; use \
the word viloyat / область / region.\n\
- coins: the player has {n} coins on the balance; the text must contain {n} exactly once, literally. No gifts here.";

fn request(now: u64) -> Value {
    let days = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let (_, month, date) = civil(day(now) as i64);
    let moods: Vec<&str> = MOODS.sample(&mut rand::rng(), 5).copied().collect();
    let ask = format!(
        "Today is {}, {} {date} in Tashkent. You may hint at the weekday or season in one or two messages. \
         Lean on these moods today: {}.",
        days[(day(now) % 7) as usize],
        months[month as usize - 1],
        moods.join("; ")
    );
    let part = json!({
        "type": "object",
        "properties": {
            "general": {"type": "array", "items": {"type": "string"}, "minItems": 9, "maxItems": 9},
            "gift": {"type": "string"},
            "battle": {"type": "string"},
            "coins": {"type": "string"},
        },
        "required": ["general", "gift", "battle", "coins"],
    });
    json!({
        "systemInstruction": {"parts": [{"text": RULES}]},
        "contents": [{"role": "user", "parts": [{"text": ask}]}],
        "generationConfig": {
            "responseMimeType": "application/json",
            "responseJsonSchema": {
                "type": "object",
                "properties": {"uz": part, "ru": part, "en": part},
                "required": ["uz", "ru", "en"],
            },
            "thinkingConfig": {"thinkingLevel": "LOW"},
            "maxOutputTokens": 16_000,
        },
    })
}

/// 1970-yildan beri o'tgan kun → (yil, oy, sana).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_honest_texts_pass() {
        let uz = |t: &str, pick| clean(t, Lang::Uz, pick);
        assert_eq!(
            uz("Bir qo'l o'ynaymizmi? Kartalar allaqachon tayyor 😎", 0).unwrap(),
            "Bir qo‘l o‘ynaymizmi? Kartalar allaqachon tayyor 😎"
        );
        for bad in [
            "Qisqa",
            "Kiring, 5 daqiqada katta yutuq sizniki bo‘ladi!",
            "Kiring va sovg‘angizni oling, u sizni kutib turibdi!",
            "Yutsangiz sizga katta mukofot beriladi, kelib qoling!",
            "Bu yerga kiring: t.me/boshqa_bot, juda zo‘r o‘yin bor",
            "Давайте сыграем одну партию, карты уже на столе!",
            "Hisobingizda {n} tanga turibdi, bir qo‘l o‘ynaymizmi?",
            "Viloyatingiz sizni kutyapti, bir qo‘l o‘ynab bering!",
        ] {
            assert!(uz(bad, 0).is_none(), "{bad}");
        }
        assert!(uz("Hisobingizda {n} tanga turibdi, bir qo‘l o‘ynaymizmi?", COINS).is_some());
        assert!(uz("Hisobingizda ancha tanga turibdi, bir qo‘l o‘ynaymizmi?", COINS).is_none());
        assert!(uz("Bugungi sovg‘angiz hali joyida, kirib olib keting! 🎁", GIFT).is_some());
        assert!(uz("Viloyatlar jangi ketyapti, jamoangizga yordam bering!", BATTLE).is_some());
        assert!(clean("Давайте сыграем одну партию, карты уже на столе!", Lang::Ru, 0).is_some());
        assert!(clean("One quick game? The cards are already shuffled.", Lang::En, 0).is_some());
    }

    #[test]
    fn repeats_are_dropped() {
        let same = "Bir qo‘l o‘ynaymizmi? Kartalar allaqachon tayyor".to_string();
        let p = Part { general: vec![same; 9], gift: String::new(), battle: String::new(), coins: String::new() };
        assert_eq!(p.check(Lang::Uz).iter().flatten().count(), 1);
    }

    #[test]
    fn the_request_knows_the_day_but_not_the_player() {
        assert_eq!((civil(0), civil(20_814)), ((1970, 1, 1), (2026, 12, 27)));
        let r = request(20_814 * DAY).to_string();
        assert!(r.contains("Today is Sunday, December 27 in Tashkent"), "{r}");
    }

    #[tokio::test]
    async fn keys_are_sealed_with_the_bot_token() {
        let w = Writer::new(Bank::memory(), "token", None);
        let (a, b) = (w.close("AIza-juda-maxfiy-kalit"), w.close("AIza-juda-maxfiy-kalit"));
        assert!(a != b && !a.contains(&hex::encode("maxfiy")));
        let row = |sealed| SealedKey { id: 1, sealed, tail: "alit".into() };
        assert_eq!(w.open(&row(a.clone())).as_deref(), Some("AIza-juda-maxfiy-kalit"));
        assert_eq!(Writer::new(Bank::memory(), "boshqa", None).open(&row(a)), None);
        assert_eq!(w.open(&row("buzuq".into())), None);
    }
}
