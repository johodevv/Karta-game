//! Audited requests reserve the purchased grant before contacting Telegram.
//! Ambiguous network outcomes never restore spendable money or retry automatically.
use crate::{
    economy,
    payments::{Error, Receipt},
    telegram::Telegram,
};
use mafia_core::shop::Currency;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};

fn currency(value: &str) -> Result<Currency, Error> {
    match value {
        "sc" => Ok(Currency::Sc),
        "diamond" => Ok(Currency::Diamond),
        _ => Err(Error::Invalid),
    }
}

/// Called only inside the admin mutation transaction after payments.refund authorization.
pub(crate) async fn request(
    tx: &mut Transaction<'_, Postgres>,
    actor: i64,
    order: &str,
) -> Result<Value, Error> {
    let owner: i64 = sqlx::query_scalar("SELECT owner FROM mafia.payment_orders WHERE id=$1")
        .bind(order)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(Error::Invalid)?;
    economy::lock_owners_allow_inactive(tx, [owner]).await?;
    let row = sqlx::query("SELECT * FROM mafia.payment_orders WHERE id=$1 FOR UPDATE")
        .bind(order)
        .fetch_one(&mut **tx)
        .await?;
    if let Some(status) = sqlx::query_scalar::<_, String>(
        "SELECT status FROM mafia.refund_requests WHERE order_id=$1",
    )
    .bind(order)
    .fetch_optional(&mut **tx)
    .await?
    {
        return Ok(json!({"status":status,"replayed":true}));
    }
    if row.try_get::<String, _>("status")? != "paid"
        || row
            .try_get::<Option<String>, _>("telegram_charge_id")?
            .is_none()
    {
        return Err(Error::Invalid);
    }
    // An active party may have hydrated wallet state. Refund after it has finished.
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.room_members WHERE owner=$1 AND active)",
    )
    .bind(owner)
    .fetch_one(&mut **tx)
    .await?;
    if active {
        return Err(Error::Unavailable);
    }
    let amount: i64 = row.try_get("reward_amount")?;
    let currency = currency(&row.try_get::<String, _>("reward_currency")?)?;
    let operation = format!("refund-reserve:{order}");
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES($1,$2,$1,'refund_reserve',$3,'{}')").bind(&operation).bind(owner).bind(json!({"order":order})).execute(&mut **tx).await?;
    // Insufficient balance rolls back the request and this entire operation.
    economy::post(
        tx,
        &operation,
        currency,
        vec![(Some(owner), -amount), (None, amount)],
    )
    .await?;
    sqlx::query(
        "INSERT INTO mafia.refund_requests(order_id,requested_by,status) VALUES($1,$2,'queued')",
    )
    .bind(order)
    .bind(actor)
    .execute(&mut **tx)
    .await?;
    Ok(json!({"status":"queued","replayed":false}))
}

/// Trusted successful API response / refunded_payment only. No HTTP route exposes it.
pub async fn confirm(pool: &PgPool, owner: i64, receipt: &Receipt) -> Result<Value, Error> {
    let order = receipt
        .invoice_payload
        .strip_prefix("mafia:")
        .filter(|id| id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(Error::Invalid)?;
    if receipt.currency != "XTR" {
        return Err(Error::Invalid);
    }
    let mut tx = pool.begin().await?;
    economy::lock_owners_allow_inactive(&mut tx, [owner]).await?;
    let row = sqlx::query("SELECT * FROM mafia.payment_orders WHERE id=$1 AND owner=$2 FOR UPDATE")
        .bind(order)
        .bind(owner)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::Invalid)?;
    if i64::from(row.try_get::<i32, _>("stars")?) != receipt.total_amount
        || row
            .try_get::<Option<String>, _>("telegram_charge_id")?
            .as_deref()
            != Some(&receipt.telegram_payment_charge_id)
    {
        return Err(Error::Invalid);
    }
    if row.try_get::<String, _>("status")? == "refunded" {
        return Ok(json!({"ok":true,"replayed":true}));
    }
    let reserved: Option<bool> = sqlx::query_scalar(
        "SELECT reserved FROM mafia.refund_requests WHERE order_id=$1 FOR UPDATE",
    )
    .bind(order)
    .fetch_optional(&mut *tx)
    .await?;
    // External/manual refunds without a reservation require support reconciliation;
    // never acknowledge them as settled while leaving the grant spendable.
    if reserved != Some(true) {
        return Err(Error::Unavailable);
    }
    sqlx::query("UPDATE mafia.payment_orders SET status='refunded' WHERE id=$1")
        .bind(order)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE mafia.refund_requests SET status='refunded',updated_at=now() WHERE order_id=$1",
    )
    .bind(order)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(json!({"ok":true,"replayed":false}))
}

/// Only the dedicated guarded bot worker calls this when real payments are enabled.
pub async fn tick(pool: &PgPool, bot: &Telegram, enabled: bool) -> Result<(), Error> {
    if !enabled {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE mafia.refund_requests SET status='needs_review',updated_at=now() WHERE status='sending' AND updated_at<now()-interval '5 minutes'").execute(&mut *tx).await?;
    let Some(row)=sqlx::query("SELECT r.order_id,o.owner,o.stars,o.telegram_charge_id FROM mafia.refund_requests r JOIN mafia.payment_orders o ON o.id=r.order_id WHERE r.status='queued' ORDER BY r.id LIMIT 1 FOR UPDATE OF r SKIP LOCKED").fetch_optional(&mut *tx).await? else {tx.commit().await?;return Ok(());};
    let order: String = row.try_get("order_id")?;
    let owner: i64 = row.try_get("owner")?;
    let charge: String = row.try_get("telegram_charge_id")?;
    sqlx::query(
        "UPDATE mafia.refund_requests SET status='sending',updated_at=now() WHERE order_id=$1",
    )
    .bind(&order)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let accepted = matches!(
        bot.call(
            "refundStarPayment",
            json!({"user_id":owner,"telegram_payment_charge_id":charge})
        )
        .await,
        Ok(Value::Bool(true))
    );
    if accepted {
        confirm(
            pool,
            owner,
            &Receipt {
                currency: "XTR".into(),
                total_amount: i64::from(row.try_get::<i32, _>("stars")?),
                invoice_payload: format!("mafia:{order}"),
                telegram_payment_charge_id: charge,
            },
        )
        .await?;
    } else {
        sqlx::query("UPDATE mafia.refund_requests SET status='needs_review',updated_at=now() WHERE order_id=$1 AND status='sending'").bind(order).execute(pool).await?;
    }
    Ok(())
}
