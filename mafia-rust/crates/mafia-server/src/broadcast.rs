//! Campaigns are drafts until an authorized administrator explicitly queues them.
use crate::delivery;
use serde_json::json;
use sqlx::{PgPool, Row};
pub async fn tick(pool: &PgPool, bot: i64) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !crate::features::enabled_in(&mut tx, "broadcast").await? {
        return Ok(());
    }
    if let Some(c)=sqlx::query("SELECT * FROM mafia.broadcasts WHERE status='queued' AND NOT paused AND (bot_id IS NULL OR bot_id=$1) ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED").bind(bot).fetch_optional(&mut *tx).await?{
        let id:i64=c.try_get("id")?;let cursor:i64=c.try_get("cursor")?;let message:String=c.try_get("message")?;let audience:String=c.try_get("audience")?;
        let targets:Vec<i64>=if audience=="users"{sqlx::query_scalar("SELECT telegram_id FROM mafia.profiles WHERE telegram_id>$1 AND active AND bot_chat_allowed ORDER BY telegram_id LIMIT 100").bind(cursor).fetch_all(&mut *tx).await?}else{sqlx::query_scalar("SELECT -chat_id FROM mafia.groups WHERE -chat_id>$1 AND active ORDER BY -chat_id LIMIT 100").bind(cursor).fetch_all(&mut *tx).await?};
        for target in &targets{let chat=if audience=="users"{*target}else{-*target};let key=format!("broadcast:{id}:{chat}");delivery::enqueue(&mut tx,bot,&key,chat,json!({"text":message})).await?;sqlx::query("UPDATE mafia.deliveries SET campaign_id=$3 WHERE bot_id=$1 AND event_key=$2").bind(bot).bind(key).bind(id).execute(&mut *tx).await?;}
        sqlx::query("UPDATE mafia.broadcasts SET bot_id=$2,cursor=$3,status=CASE WHEN $4 THEN 'draining' ELSE status END WHERE id=$1").bind(id).bind(bot).bind(targets.last().copied().unwrap_or(cursor)).bind(targets.len()<100).execute(&mut *tx).await?;
    }
    sqlx::query("UPDATE mafia.broadcasts b SET status='sent' WHERE b.status='draining' AND b.bot_id=$1 AND NOT EXISTS(SELECT 1 FROM mafia.deliveries d WHERE d.campaign_id=b.id AND d.delivered_at IS NULL AND d.failed_at IS NULL)").bind(bot).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}
pub async fn may_deliver(
    pool: &PgPool,
    campaign: Option<i64>,
    chat: i64,
) -> Result<bool, sqlx::Error> {
    let Some(campaign) = campaign else {
        return Ok(true);
    };
    if !crate::features::enabled(pool, "broadcast").await? {
        return Ok(false);
    }
    let enabled:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.broadcasts WHERE id=$1 AND status IN ('queued','draining') AND NOT paused)").bind(campaign).fetch_one(pool).await?;
    if !enabled {
        return Ok(false);
    }
    if chat > 0 {
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.profiles WHERE telegram_id=$1 AND active AND bot_chat_allowed)").bind(chat).fetch_one(pool).await
    } else {
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.groups WHERE chat_id=$1 AND active)")
            .bind(chat)
            .fetch_one(pool)
            .await
    }
}
pub fn valid_text(s: &str) -> bool {
    let n = s.trim().chars().count();
    (1..=3000).contains(&n) && !s.contains('\0')
}
