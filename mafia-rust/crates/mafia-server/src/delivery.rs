//! Durable multi-message delivery, committed in the same transaction as a game.
use serde_json::Value;
use sqlx::{PgPool, Postgres, Row, Transaction};

/// Telegram's retry_after applies to both message queues for this bot.
pub async fn cooling_down(pool: &PgPool, bot: i64) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.delivery_cooldowns WHERE bot_id=$1 AND retry_at>now())",
    )
    .bind(bot)
    .fetch_one(pool)
    .await
}

pub async fn pause(pool: &PgPool, bot: i64, seconds: i64) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO mafia.delivery_cooldowns(bot_id,retry_at) VALUES($1,now()+($2*interval '1 second')) ON CONFLICT(bot_id) DO UPDATE SET retry_at=GREATEST(mafia.delivery_cooldowns.retry_at,EXCLUDED.retry_at)")
        .bind(bot).bind(seconds.clamp(1,86_400)).execute(pool).await?;
    Ok(())
}
pub async fn enqueue(
    tx: &mut Transaction<'_, Postgres>,
    bot: i64,
    key: &str,
    chat: i64,
    mut payload: Value,
) -> Result<(), sqlx::Error> {
    payload["chat_id"] = serde_json::json!(chat);
    let characters = payload["text"]
        .as_str()
        .unwrap_or("")
        .chars()
        .collect::<Vec<_>>();
    let chunks = characters
        .chunks(3800)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>();
    for (n, chunk) in chunks.iter().enumerate() {
        let mut part = payload.clone();
        part["text"] = serde_json::json!(chunk);
        if n + 1 < chunks.len() {
            part.as_object_mut().map(|p| p.remove("reply_markup"));
        }
        let part_key = if n == 0 {
            key.to_owned()
        } else {
            format!("{key}:part:{n}")
        };
        sqlx::query("INSERT INTO mafia.deliveries(bot_id,event_key,chat_id,payload) VALUES ($1,$2,$3,$4) ON CONFLICT(bot_id,event_key) DO NOTHING").bind(bot).bind(part_key).bind(chat).bind(part).execute(&mut **tx).await?;
    }
    Ok(())
}
pub async fn drain(
    bot: &crate::telegram::Telegram,
    pool: &PgPool,
    bot_id: i64,
) -> Result<(), sqlx::Error> {
    if cooling_down(pool, bot_id).await? {
        return Ok(());
    }
    sqlx::query("UPDATE mafia.deliveries d SET failed_at=now() WHERE d.bot_id=$1 AND d.campaign_id IS NOT NULL AND d.delivered_at IS NULL AND d.failed_at IS NULL AND ((d.chat_id>0 AND NOT EXISTS(SELECT 1 FROM mafia.profiles p WHERE p.telegram_id=d.chat_id AND p.active AND p.bot_chat_allowed)) OR (d.chat_id<0 AND NOT EXISTS(SELECT 1 FROM mafia.groups g WHERE g.chat_id=d.chat_id AND g.active)))").bind(bot_id).execute(pool).await?;
    let rows=sqlx::query("SELECT id,payload,chat_id,campaign_id FROM mafia.deliveries d WHERE bot_id=$1 AND delivered_at IS NULL AND failed_at IS NULL AND retry_at<=now() AND (campaign_id IS NULL OR EXISTS(SELECT 1 FROM mafia.broadcasts b WHERE b.id=d.campaign_id AND b.status IN ('queued','draining') AND NOT b.paused)) ORDER BY id LIMIT 25").bind(bot_id).fetch_all(pool).await?;
    for row in rows {
        let id: i64 = row.try_get("id")?;
        if !crate::broadcast::may_deliver(
            pool,
            row.try_get("campaign_id")?,
            row.try_get("chat_id")?,
        )
        .await?
        {
            continue;
        }
        match bot.call("sendMessage", row.try_get("payload")?).await {
            Ok(_) => {
                sqlx::query("UPDATE mafia.deliveries SET delivered_at=now() WHERE id=$1")
                    .bind(id)
                    .execute(pool)
                    .await?;
            }
            Err(crate::telegram::BotError::Telegram { code, retry_after }) => {
                sqlx::query("UPDATE mafia.deliveries SET attempts=attempts+1,failed_at=CASE WHEN $2 THEN now() ELSE failed_at END,retry_at=now()+($3*interval '1 second') WHERE id=$1").bind(id).bind(matches!(code,400|403)).bind(retry_after.clamp(1,86400)).execute(pool).await?;
                if code == 429 {
                    pause(pool, bot_id, retry_after).await?;
                    break;
                }
                if code == 403 {
                    sqlx::query(
                        "UPDATE mafia.profiles SET bot_chat_allowed=false WHERE telegram_id=$1",
                    )
                    .bind(row.try_get::<i64, _>("chat_id")?)
                    .execute(pool)
                    .await?;
                }
            }
            Err(_) => {
                sqlx::query("UPDATE mafia.deliveries SET attempts=attempts+1,retry_at=now()+interval '10 seconds' WHERE id=$1").bind(id).execute(pool).await?;
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    }
    Ok(())
}
