//! Do'st chaqirish aksiyasi haqida hammaga bir martalik bot xabari. Kimga borishi bazadagi navbatda
//! (`promo_letters`): bir odamga ikki marta ketmaydi, server qayta yonsa qolgan joyidan davom etadi.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use crate::bank::{unix_secs, Bank, BankError, Store};
use crate::friends::{Start, GOLD_DAYS, GOLD_EVERY, REF_FIRST, REF_GOAL, REF_REWARD};
use crate::inviter::{day_time, switch, BLOCKED};
use crate::social::Social;
use crate::telegram::{enc, thousands, Lang, Telegram};

/// Yangi server yonib, eskisi o'chib, hammasi tekshirilguncha kutiladi.
const START_AFTER: Duration = Duration::from_secs(12 * 60);
const EVERY: Duration = Duration::from_secs(10 * 60);
/// Telegram soniyasiga 30 tagacha qabul qiladi: o'yin xabarlariga joy qolsin.
const PACE: Duration = Duration::from_millis(200);

pub async fn worker(social: Arc<Social>, bank: Bank) {
    let Some(tg) = social.telegram() else { return };
    if !bank.is_persistent() {
        return;
    }
    tokio::time::sleep(START_AFTER).await;
    while !bank.is_closing() {
        if day_time(unix_secs()) && tg.username().is_some() {
            match send_all(&social, &tg, &bank, || day_time(unix_secs())).await {
                Ok((0, 0)) => return,
                Ok((sent, lost)) => tracing::info!(sent, lost, "aksiya xabari yuborildi"),
                Err(e) => tracing::warn!(error = ?e, "aksiya xabari to'xtab qoldi"),
            }
        }
        tokio::time::sleep(EVERY).await;
    }
}

/// Navbat tugaguncha yoki kech bo'lguncha. Qaytadi: yetib borgani va bormagani.
pub async fn send_all(
    social: &Social,
    tg: &Telegram,
    bank: &Bank,
    open: impl Fn() -> bool,
) -> Result<(usize, usize), BankError> {
    let (mut sent, mut lost) = (0, 0);
    while !bank.is_closing() && open() {
        let Some((id, lang)) = bank.promo_claim().await? else { break };
        if social.inviter.promo(tg, id, Lang::from_code(lang.as_deref())).await {
            bank.promo_delivered(id).await?;
            sent += 1;
        } else {
            lost += 1;
        }
        tokio::time::sleep(PACE).await;
    }
    Ok((sent, lost))
}

/// Xabar matni va tugmalari. Birinchi tugma darhol odamning o'z taklif havolasini ulashadi.
pub(crate) fn letter(tg: &Telegram, id: i64, lang: Lang) -> (String, serde_json::Value) {
    let (first, rest) = (thousands(REF_FIRST), thousands(REF_REWARD - REF_FIRST));
    let (text, call, share, play) = match lang {
        Lang::Uz => (
            format!(
                "🎁 Aksiya: do‘st chaqiring, ikkalangiz ham tanga oling!\n\n\
                 1️⃣ Pastdagi tugma bilan havolangizni do‘stingizga yuboring\n\
                 2️⃣ U 1 ta o‘yin o‘ynasa: ikkalangizga {first} tangadan\n\
                 3️⃣ {REF_GOAL} ta o‘yindan keyin: yana {rest} tangadan\n\n\
                 👑 Har {GOLD_EVERY} ta do‘st uchun {GOLD_DAYS} kunlik oltin a’zolik.\n\n\
                 Do‘stingiz botga birinchi marta kirayotgan bo‘lishi kerak."
            ),
            "👥 Do‘st chaqirish",
            "🃏 Kel, Bura yoki Durak o‘ynaymiz! To‘g‘ridan-to‘g‘ri Telegram ichida, bepul.",
            "🃏 O‘ynash",
        ),
        Lang::Ru => (
            format!(
                "🎁 Акция: зовите друзей, монеты получите оба!\n\n\
                 1️⃣ Отправьте другу свою ссылку кнопкой ниже\n\
                 2️⃣ Он сыграет 1 партию: каждому из вас по {first} монет\n\
                 3️⃣ После {REF_GOAL} партий: ещё по {rest}\n\n\
                 👑 За каждых {GOLD_EVERY} друзей золотой статус, дней: {GOLD_DAYS}.\n\n\
                 Друг должен зайти в бота впервые."
            ),
            "👥 Позвать друга",
            "🃏 Давай сыграем в Буру или Дурака! Прямо в Telegram, бесплатно.",
            "🃏 Играть",
        ),
        Lang::En => (
            format!(
                "🎁 Invite a friend and you both get coins!\n\n\
                 1️⃣ Send your link to a friend with the button below\n\
                 2️⃣ They play 1 game: {first} coins for each of you\n\
                 3️⃣ After {REF_GOAL} games: {rest} more each\n\n\
                 👑 Gold membership for {GOLD_DAYS} days for every {GOLD_EVERY} friends.\n\n\
                 Your friend must be new to the bot."
            ),
            "👥 Invite a friend",
            "🃏 Let’s play Bura or Durak! Right inside Telegram, free.",
            "🃏 Play",
        ),
    };
    let mut rows = Vec::new();
    if let Some(bot) = tg.username() {
        let link = tg.link_url(&bot, &Start { inviter: Some(id), ..Start::default() });
        let url = format!("https://t.me/share/url?url={}&text={}", enc(&link), enc(share));
        rows.push(json!([{"text": call, "url": url}]));
    }
    rows.push(json!([{"text": play, "web_app": {"url": tg.app_url(&Start::default())}}]));
    rows.push(json!([switch(lang, true)]));
    (text, json!(rows))
}

impl Bank {
    /// Navbatdagi odam (darhol belgilanadi). «Yozmang» degan va botni to'xtatganlar olinmaydi. Shu odamga
    /// bugungi boshqa bot xabari ketmasligi uchun xabar vaqti ham yoziladi.
    pub async fn promo_claim(&self) -> Result<Option<(i64, Option<String>)>, BankError> {
        let Store::Pg(pool) = &self.store else { return Ok(None) };
        Ok(sqlx::query_as(
            "with next as (
                select l.player_id from promo_letters l join players p on p.id = l.player_id
                 where l.sent_at is null and p.ai_letters
                   and not (p.ai_letter_n >= $1 and p.last_seen <= coalesce(p.ai_letter_at, p.last_seen))
                 order by p.last_seen desc limit 1 for update of l skip locked),
             done as (update promo_letters l set sent_at = now() from next
                 where l.player_id = next.player_id returning l.player_id)
             update players p set ai_letter_at = now() from done where p.id = done.player_id returning p.id, p.lang",
        )
        .bind(BLOCKED)
        .fetch_optional(pool)
        .await?)
    }

    async fn promo_delivered(&self, id: i64) -> Result<(), BankError> {
        if let Store::Pg(pool) = &self.store {
            sqlx::query("update promo_letters set delivered = true where player_id = $1")
                .bind(id)
                .execute(pool)
                .await?;
        }
        Ok(())
    }
}
