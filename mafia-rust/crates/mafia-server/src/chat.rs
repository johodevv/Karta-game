//! Persistent room text chat. A private message keeps its original recipient set.
use crate::{
    auth::unix_now,
    economy::{self, EconomyError},
    room_game::Game,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub slow_seconds: i64,
    pub max_length: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            slow_seconds: 2,
            max_length: 500,
        }
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        (0..=30).contains(&self.slow_seconds) && (50..=1000).contains(&self.max_length)
    }
}
pub async fn settings(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    let value: Option<Value> =
        sqlx::query_scalar("SELECT value FROM mafia.app_settings WHERE key='chat'")
            .fetch_optional(pool)
            .await?;
    value
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| sqlx::Error::Protocol("invalid chat settings".into()))
        .map(|v| v.unwrap_or_default())
}
async fn room(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
) -> Result<(i64, Game), EconomyError> {
    let row=sqlx::query("SELECT r.id,r.mode,r.snapshot FROM mafia.rooms r JOIN mafia.room_members m ON m.room_id=r.id JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE r.code=$1 AND m.owner=$2 AND p.active FOR UPDATE OF r")
        .bind(code).bind(owner).fetch_optional(&mut **tx).await?.ok_or(EconomyError::Recipient)?;
    let mode: String = row.try_get("mode")?;
    let game = Game::restore(&mode, row.try_get("snapshot")?).map_err(|_| EconomyError::Invalid)?;
    Ok((row.try_get("id")?, game))
}
pub async fn view(pool: &PgPool, owner: i64, code: &str) -> Result<Value, EconomyError> {
    let cfg = settings(pool).await?;
    let mut tx = pool.begin().await?;
    let enabled = crate::features::enabled_in(&mut tx, "text_chat").await? && cfg.enabled;
    let (id, game) = room(&mut tx, owner, code).await?;
    let phase = serde_json::to_value(game.phase).map_err(|_| EconomyError::Invalid)?;
    let alive = game.player(owner).is_some_and(|p| p.alive);
    let ch = crate::voice::channel(
        game.mode(),
        phase.as_str().unwrap_or(""),
        &game.view(owner),
        alive,
    );
    let muted: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mafia.chat_mutes WHERE room_id=$1 AND owner=$2)",
    )
    .bind(id)
    .bind(owner)
    .fetch_one(&mut *tx)
    .await?;
    let rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',t.id::text,'owner',t.owner::text,'name',t.display_name,'body',CASE WHEN t.deleted THEN 'Xabar administrator tomonidan olib tashlangan.' ELSE t.body END,'channel',t.channel,'created_at',t.created_at,'deleted',t.deleted) FROM (SELECT m.*,p.display_name FROM mafia.room_messages m JOIN mafia.profiles p ON p.telegram_id=m.owner WHERE m.room_id=$1 AND $2=ANY(m.audience) ORDER BY m.id DESC LIMIT 50) t ORDER BY t.id")
        .bind(id).bind(owner).fetch_all(&mut *tx).await?;
    let active: bool = sqlx::query_scalar(
        "SELECT active AND NOT forfeited FROM mafia.room_members WHERE room_id=$1 AND owner=$2",
    )
    .bind(id)
    .bind(owner)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(
        json!({"messages":rows,"enabled":enabled,"can_send":enabled&&active&&ch!=0&&!muted,"channel":if ch==2{"mafia"}else if ch==1{"public"}else{"silent"},"max_length":cfg.max_length,"slow_seconds":cfg.slow_seconds,"muted":muted}),
    )
}
pub async fn post(
    pool: &PgPool,
    owner: i64,
    code: &str,
    key: &str,
    body: &str,
) -> Result<Value, EconomyError> {
    let cfg = settings(pool).await?;
    let body = body.trim();
    if !cfg.valid()
        || !economy::valid_request_key(key)
        || body.is_empty()
        || body.chars().count() > cfg.max_length
        || body.chars().any(|c| c.is_control() && c != '\n')
    {
        return Err(EconomyError::Invalid);
    }
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("mafia:chat:{owner}"))
        .execute(&mut *tx)
        .await?;
    let (id, game) = room(&mut tx, owner, code).await?;
    if let Some(row) = sqlx::query(
        "SELECT id,room_id,body FROM mafia.room_messages WHERE owner=$1 AND request_key=$2",
    )
    .bind(owner)
    .bind(key)
    .fetch_optional(&mut *tx)
    .await?
    {
        if row.try_get::<i64, _>("room_id")? != id || row.try_get::<String, _>("body")? != body {
            return Err(EconomyError::Conflict);
        }
        return Ok(json!({"id":row.try_get::<i64,_>("id")?.to_string(),"replayed":true}));
    }
    crate::features::require_in(&mut tx, "text_chat").await?;
    if !cfg.enabled {
        return Err(EconomyError::Disabled);
    }
    let phase = serde_json::to_value(game.phase).map_err(|_| EconomyError::Invalid)?;
    let alive = game.player(owner).is_some_and(|p| p.alive);
    let ch = crate::voice::channel(
        game.mode(),
        phase.as_str().unwrap_or(""),
        &game.view(owner),
        alive,
    );
    if ch == 0 || game.deadline.is_some_and(|d| d <= unix_now()) {
        return Err(EconomyError::Invalid);
    }
    let roster=sqlx::query("SELECT m.owner,coalesce(v.owner IS NOT NULL,false) AS muted FROM mafia.room_members m JOIN mafia.profiles p ON p.telegram_id=m.owner LEFT JOIN mafia.chat_mutes v ON v.room_id=m.room_id AND v.owner=m.owner WHERE m.room_id=$1 AND m.active AND NOT m.forfeited AND p.active").bind(id).fetch_all(&mut *tx).await?;
    let mut audience = Vec::new();
    let mut sender_allowed = false;
    for row in roster {
        let member: i64 = row.try_get("owner")?;
        let allowed = game.player(member).is_some_and(|p| p.alive);
        if crate::voice::channel(
            game.mode(),
            phase.as_str().unwrap_or(""),
            &game.view(member),
            allowed,
        ) == ch
        {
            audience.push(member);
            if member == owner {
                sender_allowed = !row.try_get::<bool, _>("muted")?;
            }
        }
    }
    if !sender_allowed {
        return Err(EconomyError::Invalid);
    }
    let recent:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.room_messages WHERE room_id=$1 AND owner=$2 AND created_at>$3)").bind(id).bind(owner).bind(unix_now()-cfg.slow_seconds).fetch_one(&mut *tx).await?;
    if recent {
        return Err(EconomyError::Invalid);
    }
    let message_id:i64=sqlx::query_scalar("INSERT INTO mafia.room_messages(room_id,owner,request_key,body,channel,audience,created_at) VALUES($1,$2,$3,$4,$5,$6,$7) RETURNING id")
        .bind(id).bind(owner).bind(key).bind(body).bind(i16::from(ch)).bind(audience).bind(unix_now()).fetch_one(&mut *tx).await?;
    sqlx::query("UPDATE mafia.room_members SET last_seen=$3 WHERE room_id=$1 AND owner=$2")
        .bind(id)
        .bind(owner)
        .bind(unix_now())
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(json!({"id":message_id.to_string(),"replayed":false}))
}
