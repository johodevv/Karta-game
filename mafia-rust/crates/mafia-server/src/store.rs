use serde_json::Value;
use sqlx::{PgPool, Row};

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(716394201)")
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0001_initial.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0002_accounts_economy.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0003_rooms.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0004_administration.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0005_payments.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0006_social.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0007_bunker.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0008_trades.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0009_groups.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0010_telegram_games.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0011_communications.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0012_delivery_cooldowns.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0013_voice.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0014_feature_flags.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0015_room_chat.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0016_virtual_players.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(include_str!("../migrations/0017_refunds.sql"))
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

/// A duplicate Telegram update creates neither a second response nor a second profile mutation.
pub async fn enqueue(
    pool: &PgPool,
    bot_id: i64,
    update_id: i64,
    chat_id: i64,
    user: Option<(i64, &str)>,
    payload: Value,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO mafia.inbox(bot_id,update_id) VALUES ($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(bot_id)
    .bind(update_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if inserted == 0 {
        return Ok(());
    }
    if let Some((id, name)) = user {
        sqlx::query("INSERT INTO mafia.profiles(telegram_id,display_name) VALUES ($1,$2) ON CONFLICT DO NOTHING").bind(id).bind(name).execute(&mut *tx).await?;
    }
    sqlx::query("INSERT INTO mafia.outbox(bot_id,update_id,chat_id,payload) VALUES ($1,$2,$3,$4)")
        .bind(bot_id)
        .bind(update_id)
        .bind(chat_id)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

pub async fn next_offset(pool: &PgPool, bot_id: i64) -> Result<i64, sqlx::Error> {
    let max: Option<i64> =
        sqlx::query_scalar("SELECT max(update_id) FROM mafia.inbox WHERE bot_id=$1")
            .bind(bot_id)
            .fetch_one(pool)
            .await?;
    Ok(max.map_or(0, |id| id.saturating_add(1)))
}

/// Irrelevant updates must also advance the durable polling offset.
pub async fn acknowledge(pool: &PgPool, bot_id: i64, update_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO mafia.inbox(bot_id,update_id) VALUES ($1,$2) ON CONFLICT DO NOTHING")
        .bind(bot_id)
        .bind(update_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub struct PendingMessage {
    pub id: i64,
    pub payload: Value,
}

/// Single poller is enforced with a PostgreSQL session advisory lock in main.
pub async fn pending(pool: &PgPool, bot_id: i64) -> Result<Vec<PendingMessage>, sqlx::Error> {
    sqlx::query("SELECT id,payload FROM mafia.outbox WHERE bot_id=$1 AND delivered_at IS NULL AND failed_at IS NULL AND retry_at<=now() ORDER BY id LIMIT 10").bind(bot_id).fetch_all(pool).await?.into_iter().map(|row| Ok(PendingMessage { id: row.try_get("id")?, payload: row.try_get("payload")? })).collect()
}

pub async fn delivered(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE mafia.outbox SET delivered_at=now() WHERE id=$1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn retry(
    pool: &PgPool,
    id: i64,
    seconds: i64,
    terminal: bool,
) -> Result<(), sqlx::Error> {
    if terminal {
        // A blocked user or removed chat is terminal for this informational message.
        sqlx::query("UPDATE mafia.outbox SET attempts=attempts+1,failed_at=now() WHERE id=$1")
            .bind(id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query("UPDATE mafia.outbox SET attempts=attempts+1,retry_at=now()+($2 * interval '1 second') WHERE id=$1").bind(id).bind(seconds.clamp(1,86400)).execute(pool).await?;
    }
    Ok(())
}
