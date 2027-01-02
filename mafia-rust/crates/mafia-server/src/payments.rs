//! Stars orders are priced on the server and fulfilled only from the trusted
//! Telegram polling path. There is deliberately no public fulfillment endpoint.
use crate::{
    economy::{self, EconomyError},
    telegram::Telegram,
};
use mafia_core::shop::{Currency, STAR_PACKAGES};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("To‘lov yoki buyurtma ma’lumotlari yaroqsiz.")]
    Invalid,
    #[error("To‘lov hozir mavjud emas.")]
    Unavailable,
    #[error("To‘lov holatini tekshirish vaqtincha bajarilmadi.")]
    Database,
}
impl From<sqlx::Error> for Error {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}
impl From<EconomyError> for Error {
    fn from(e: EconomyError) -> Self {
        match e {
            EconomyError::Database => Self::Database,
            _ => Self::Invalid,
        }
    }
}
#[derive(Debug, Deserialize)]
pub struct Receipt {
    pub currency: String,
    pub total_amount: i64,
    pub invoice_payload: String,
    pub telegram_payment_charge_id: String,
}
/// Preparing an order alone never credits a wallet or acknowledges a payment.
pub async fn prepare(pool: &PgPool, owner: i64, product: &str) -> Result<Value, Error> {
    let p = STAR_PACKAGES
        .iter()
        .find(|p| p.code == product)
        .ok_or(Error::Invalid)?;
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "payments").await?;
    economy::lock_owners(&mut tx, [owner]).await?;
    let count:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.payment_orders WHERE owner=$1 AND status='created' AND created_at>now()-interval '1 hour'").bind(owner).fetch_one(&mut *tx).await?;
    if count >= 20 {
        return Err(Error::Unavailable);
    }
    let id = hex::encode(rand::random::<[u8; 16]>());
    sqlx::query("INSERT INTO mafia.payment_orders(id,owner,product_code,stars,reward_currency,reward_amount) VALUES ($1,$2,$3,$4,$5,$6)").bind(&id).bind(owner).bind(p.code).bind(p.stars).bind(p.currency.code()).bind(p.amount).execute(&mut *tx).await?;
    tx.commit().await?;
    let label = format!(
        "{} {}",
        p.amount,
        if p.currency == Currency::Sc {
            "Sales Coin"
        } else {
            "olmos"
        }
    );
    Ok(
        json!({"id":id,"invoice":{"title":label,"description":format!("Mafia — {label}"),"payload":format!("mafia:{id}"),"provider_token":"","currency":"XTR","prices":[{"label":label,"amount":p.stars}]}}),
    )
}
pub async fn invoice(
    pool: &PgPool,
    bot: &Telegram,
    owner: i64,
    product: &str,
) -> Result<Value, Error> {
    let order = prepare(pool, owner, product).await?;
    let url = bot
        .call("createInvoiceLink", order["invoice"].clone())
        .await
        .map_err(|_| Error::Unavailable)?;
    let url = url
        .as_str()
        .filter(|u| u.starts_with("https://t.me/"))
        .ok_or(Error::Unavailable)?;
    sqlx::query("UPDATE mafia.payment_orders SET invoice_url=$2 WHERE id=$1 AND owner=$3")
        .bind(order["id"].as_str())
        .bind(url)
        .bind(owner)
        .execute(pool)
        .await?;
    Ok(json!({"id":order["id"],"url":url}))
}
fn order_id(payload: &str) -> Result<&str, Error> {
    payload
        .strip_prefix("mafia:")
        .filter(|id| id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(Error::Invalid)
}
pub async fn checkout(
    pool: &PgPool,
    payer: i64,
    payload: &str,
    currency: &str,
    amount: i64,
) -> Result<bool, Error> {
    let Ok(id) = order_id(payload) else {
        return Ok(false);
    };
    if currency != "XTR" || amount <= 0 {
        return Ok(false);
    }
    let valid:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.payment_orders o JOIN mafia.profiles p ON p.telegram_id=o.owner WHERE o.id=$1 AND o.owner=$2 AND o.stars=$3 AND o.status='created' AND o.invoice_url IS NOT NULL AND o.created_at>now()-interval '24 hours' AND p.active)").bind(id).bind(payer).bind(amount).fetch_one(pool).await?;
    Ok(valid)
}
pub async fn fulfill(pool: &PgPool, payer: i64, receipt: &Receipt) -> Result<Value, Error> {
    let id = order_id(&receipt.invoice_payload)?;
    if receipt.currency != "XTR"
        || receipt.total_amount <= 0
        || receipt.telegram_payment_charge_id.is_empty()
        || receipt.telegram_payment_charge_id.len() > 256
    {
        return Err(Error::Invalid);
    }
    let mut tx = pool.begin().await?;
    // A completed payment must still be delivered if moderation blocked the
    // account between checkout and confirmation. It does not unblock the user.
    economy::lock_owners_allow_inactive(&mut tx, [payer]).await?;
    let row = sqlx::query("SELECT * FROM mafia.payment_orders WHERE id=$1 AND owner=$2 FOR UPDATE")
        .bind(id)
        .bind(payer)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::Invalid)?;
    if i64::from(row.try_get::<i32, _>("stars")?) != receipt.total_amount {
        return Err(Error::Invalid);
    }
    let status: String = row.try_get("status")?;
    if status == "paid" {
        if row
            .try_get::<Option<String>, _>("telegram_charge_id")?
            .as_deref()
            != Some(&receipt.telegram_payment_charge_id)
        {
            return Err(Error::Invalid);
        }
        return Ok(json!({"ok":true,"replayed":true}));
    }
    if status != "created" {
        return Err(Error::Invalid);
    }
    let currency: String = row.try_get("reward_currency")?;
    let currency = match currency.as_str() {
        "sc" => Currency::Sc,
        "diamond" => Currency::Diamond,
        _ => return Err(Error::Invalid),
    };
    let amount: i64 = row.try_get("reward_amount")?;
    let operation = format!("stars:{id}");
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$1,'stars_purchase',$3,'{}')").bind(&operation).bind(payer).bind(json!({"order":id})).execute(&mut *tx).await?;
    economy::post(
        &mut tx,
        &operation,
        currency,
        vec![(Some(payer), amount), (None, -amount)],
    )
    .await?;
    sqlx::query("UPDATE mafia.payment_orders SET status='paid',telegram_charge_id=$2 WHERE id=$1")
        .bind(id)
        .bind(&receipt.telegram_payment_charge_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            if error.as_database_error().and_then(|e| e.code()).as_deref() == Some("23505") {
                Error::Invalid
            } else {
                Error::Database
            }
        })?;
    economy::refresh_achievements(&mut tx, payer).await?;
    tx.commit().await?;
    Ok(json!({"ok":true,"replayed":false,"currency":currency,"amount":amount}))
}
pub async fn status(pool: &PgPool, owner: i64, id: &str) -> Result<Value, Error> {
    if id.len() != 32 {
        return Err(Error::Invalid);
    }
    let r = sqlx::query(
        "SELECT id,product_code,stars,status FROM mafia.payment_orders WHERE id=$1 AND owner=$2",
    )
    .bind(id)
    .bind(owner)
    .fetch_optional(pool)
    .await?
    .ok_or(Error::Invalid)?;
    Ok(
        json!({"id":r.try_get::<String,_>("id")?,"product_code":r.try_get::<String,_>("product_code")?,"stars":r.try_get::<i32,_>("stars")?,"status":r.try_get::<String,_>("status")?}),
    )
}
pub async fn record_rejection(pool: &PgPool, payer: i64, payload: &Value) -> Result<(), Error> {
    // Keep a bounded, allowlisted receipt for support; never store the whole
    // Telegram update with arbitrary user-provided personal fields.
    let record = json!({"currency":payload["currency"].as_str().unwrap_or("").chars().take(16).collect::<String>(),"total_amount":payload["total_amount"].as_i64(),"invoice_payload":payload["invoice_payload"].as_str().unwrap_or("").chars().take(128).collect::<String>(),"charge_id":payload["telegram_payment_charge_id"].as_str().unwrap_or("").chars().take(256).collect::<String>()});
    sqlx::query("INSERT INTO mafia.payment_rejections(payer,receipt) VALUES ($1,$2)")
        .bind(payer)
        .bind(record)
        .execute(pool)
        .await?;
    Ok(())
}
