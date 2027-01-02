//! Telegram group authority is verified through Bot API, never a client claim.
use crate::{admin, auth::unix_now, economy::EconomyError, telegram::Telegram};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub night_seconds: u32,
    pub discussion_seconds: u32,
    pub vote_seconds: u32,
    pub allow_users: bool,
    pub reveal_roles: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            night_seconds: 60,
            discussion_seconds: 90,
            vote_seconds: 45,
            allow_users: false,
            reveal_roles: true,
        }
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        (30..=120).contains(&self.night_seconds)
            && (30..=300).contains(&self.discussion_seconds)
            && (30..=120).contains(&self.vote_seconds)
    }
}
fn is_admin(v: &Value, id: i64) -> bool {
    v["user"]["id"].as_i64() == Some(id)
        && matches!(v["status"].as_str(), Some("creator" | "administrator"))
}
/// Only called with the response of the trusted Telegram transport.
pub async fn sync(
    bot: &Telegram,
    pool: &PgPool,
    chat_id: i64,
    title: &str,
    actor: i64,
) -> Result<(), EconomyError> {
    if chat_id >= 0 || title.trim().is_empty() || title.chars().count() > 128 {
        return Err(EconomyError::Invalid);
    }
    let bot_id = bot.id().ok_or(EconomyError::Invalid)?;
    let bot_membership = bot
        .call("getChatMember", json!({"chat_id":chat_id,"user_id":bot_id}))
        .await
        .map_err(|_| EconomyError::Invalid)?;
    if !is_admin(&bot_membership, bot_id) {
        return Err(EconomyError::Invalid);
    }
    let membership = bot
        .call("getChatMember", json!({"chat_id":chat_id,"user_id":actor}))
        .await
        .map_err(|_| EconomyError::Invalid)?;
    if !is_admin(&membership, actor) {
        return Err(EconomyError::Invalid);
    }
    let admins = bot
        .call("getChatAdministrators", json!({"chat_id":chat_id}))
        .await
        .map_err(|_| EconomyError::Invalid)?;
    let admins = admins.as_array().ok_or(EconomyError::Invalid)?;
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO mafia.groups(chat_id,title,settings) VALUES ($1,$2,$3) ON CONFLICT(chat_id) DO UPDATE SET title=excluded.title,updated_at=now()").bind(chat_id).bind(title).bind(json!(Settings::default())).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM mafia.group_admins WHERE chat_id=$1")
        .bind(chat_id)
        .execute(&mut *tx)
        .await?;
    for m in admins {
        if let Some(id) = m["user"]["id"].as_i64().filter(|id| *id > 0)
            && m["user"]["is_bot"] != true
            && is_admin(m, id)
        {
            sqlx::query("INSERT INTO mafia.group_admins(chat_id,owner,verified_at) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING").bind(chat_id).bind(id).bind(unix_now()).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(())
}
async fn permit(
    tx: &mut Transaction<'_, Postgres>,
    owners: &BTreeSet<i64>,
    actor: i64,
    chat_id: i64,
    bot: Option<&Telegram>,
) -> Result<(), admin::Error> {
    match admin::require(tx, owners, actor, "groups.manage").await {
        Ok(()) => return Ok(()),
        Err(admin::Error::Forbidden) => {}
        Err(e) => return Err(e),
    }
    let bot = bot.ok_or(admin::Error::Forbidden)?;
    let member = bot
        .call("getChatMember", json!({"chat_id":chat_id,"user_id":actor}))
        .await
        .map_err(|_| admin::Error::Forbidden)?;
    if !is_admin(&member, actor) {
        return Err(admin::Error::Forbidden);
    }
    Ok(())
}
pub async fn list(
    pool: &PgPool,
    owners: &BTreeSet<i64>,
    actor: i64,
) -> Result<Value, admin::Error> {
    let access = admin::access(pool, owners, actor).await?;
    let all = access.is_owner || access.permissions.iter().any(|p| p == "groups.manage");
    let rows=sqlx::query("SELECT g.chat_id,g.title,g.premium_until FROM mafia.groups g WHERE g.active AND ($2 OR EXISTS(SELECT 1 FROM mafia.group_admins a WHERE a.chat_id=g.chat_id AND a.owner=$1)) ORDER BY g.title,g.chat_id LIMIT 100").bind(actor).bind(all).fetch_all(pool).await?;
    Ok(
        json!({"groups":rows.into_iter().map(|r|Ok::<_,sqlx::Error>(json!({"id":r.try_get::<i64,_>("chat_id")?.to_string(),"title":r.try_get::<String,_>("title")?,"premium":r.try_get::<i64,_>("premium_until")?>unix_now()}))).collect::<Result<Vec<_>,_>>()?}),
    )
}
pub async fn get(
    pool: &PgPool,
    owners: &BTreeSet<i64>,
    actor: i64,
    chat_id: i64,
    bot: Option<&Telegram>,
) -> Result<Value, admin::Error> {
    let mut tx = pool.begin().await?;
    permit(&mut tx, owners, actor, chat_id, bot).await?;
    let r = sqlx::query("SELECT * FROM mafia.groups WHERE chat_id=$1 AND active")
        .bind(chat_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(admin::Error::Invalid)?;
    Ok(
        json!({"id":chat_id.to_string(),"title":r.try_get::<String,_>("title")?,"premium":r.try_get::<i64,_>("premium_until")?>unix_now(),"settings":r.try_get::<Value,_>("settings")?}),
    )
}
pub struct Context<'a> {
    pub pool: &'a PgPool,
    pub owners: &'a BTreeSet<i64>,
    pub actor: i64,
    pub bot: Option<&'a Telegram>,
}
pub async fn buy_premium(
    context: Context<'_>,
    chat_id: i64,
    key: &str,
) -> Result<serde_json::Value, admin::Error> {
    let Context {
        pool,
        owners,
        actor,
        bot,
    } = context;
    if !crate::economy::valid_request_key(key) {
        return Err(admin::Error::Invalid);
    }
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "premium_groups").await?;
    permit(&mut tx, owners, actor, chat_id, bot).await?;
    crate::economy::lock_owners(&mut tx, [actor]).await?;
    let op = format!("group-premium:{actor}:{key}");
    if let Some(r) = sqlx::query("SELECT payload,result FROM mafia.operations WHERE id=$1")
        .bind(&op)
        .fetch_optional(&mut *tx)
        .await?
    {
        if r.try_get::<Value, _>("payload")? != json!({"chat":chat_id}) {
            return Err(admin::Error::Economy(EconomyError::Conflict));
        }
        return Ok(r.try_get("result")?);
    }
    let until: i64 = sqlx::query_scalar(
        "SELECT premium_until FROM mafia.groups WHERE chat_id=$1 AND active FOR UPDATE",
    )
    .bind(chat_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(admin::Error::Invalid)?;
    let until = until
        .max(unix_now())
        .checked_add(30 * 86400)
        .ok_or(admin::Error::Invalid)?;
    let result = json!({"premium_until":until,"diamonds":10,"days":30});
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES($1,$2,$3,'group_premium',$4,$5)").bind(&op).bind(actor).bind(format!("group-premium:{}",crate::auth::token_hash(key))).bind(json!({"chat":chat_id})).bind(&result).execute(&mut *tx).await?;
    crate::economy::post(
        &mut tx,
        &op,
        mafia_core::shop::Currency::Diamond,
        vec![(Some(actor), -10), (None, 10)],
    )
    .await?;
    sqlx::query("UPDATE mafia.groups SET premium_until=$2,updated_at=now() WHERE chat_id=$1")
        .bind(chat_id)
        .bind(until)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result)
}
pub async fn patch(
    context: Context<'_>,
    chat_id: i64,
    settings: Settings,
    key: &str,
) -> Result<(), admin::Error> {
    let Context {
        pool,
        owners,
        actor,
        bot,
    } = context;
    if !settings.valid() {
        return Err(admin::Error::Invalid);
    }
    // All settings writes, including group-admin writes, use the same audited,
    // idempotent request path. Telegram authority is rechecked for every write.
    let mut tx = pool.begin().await?;
    permit(&mut tx, owners, actor, chat_id, bot).await?;
    if !crate::economy::valid_request_key(key) {
        return Err(admin::Error::Invalid);
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("mafia:admin:{actor}"))
        .execute(&mut *tx)
        .await?;
    let payload = json!({"chat_id":chat_id,"settings":settings});
    if let Some(old) = sqlx::query_scalar::<_, Value>(
        "SELECT payload FROM mafia.admin_audit WHERE actor=$1 AND request_key=$2",
    )
    .bind(actor)
    .bind(key)
    .fetch_optional(&mut *tx)
    .await?
    {
        if old != payload {
            return Err(admin::Error::Economy(EconomyError::Conflict));
        }
        return Ok(());
    }
    let n = sqlx::query(
        "UPDATE mafia.groups SET settings=$2,updated_at=now() WHERE chat_id=$1 AND active",
    )
    .bind(chat_id)
    .bind(json!(settings))
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n != 1 {
        return Err(admin::Error::Invalid);
    }
    sqlx::query("INSERT INTO mafia.admin_audit(actor,request_key,action,reason,payload,result) VALUES ($1,$2,'group_settings','Guruh admini sozlamasi',$3,'{}')").bind(actor).bind(key).bind(payload).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authority_requires_matching_telegram_identity_and_role() {
        assert!(is_admin(&json!({"user":{"id":17},"status":"creator"}), 17));
        for v in [
            json!({"user":{"id":18},"status":"administrator"}),
            json!({"user":{"id":17},"status":"member"}),
            json!({"status":"creator"}),
        ] {
            assert!(!is_admin(&v, 17));
        }
    }
}
