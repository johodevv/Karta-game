//! Opt-in matching, bounded searches, consent, and single-partner enforcement.
use crate::{
    auth::unix_now,
    economy::{self, EconomyError},
    settings,
};
use mafia_core::shop::Currency;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};

pub async fn view(pool: &PgPool, owner: i64) -> Result<Value, EconomyError> {
    let mut tx = pool.begin().await?;
    let config = settings::social(&mut tx).await?;
    let partner=sqlx::query("SELECT p.telegram_id,p.display_name,c.id FROM mafia.couple_members me JOIN mafia.couples c ON c.id=me.couple_id JOIN mafia.couple_members other ON other.couple_id=c.id AND other.owner<>me.owner JOIN mafia.profiles p ON p.telegram_id=other.owner WHERE me.owner=$1 AND c.ended_at IS NULL").bind(owner).fetch_optional(&mut *tx).await?;
    let partner=partner.map(|r|Ok::<_,sqlx::Error>(json!({"id":r.try_get::<i64,_>("telegram_id")?.to_string(),"name":r.try_get::<String,_>("display_name")?,"couple_id":r.try_get::<i64,_>("id")?.to_string()}))).transpose().map_err(EconomyError::from)?;
    let used:i32=sqlx::query_scalar("SELECT coalesce((SELECT searches FROM mafia.couple_searches WHERE owner=$1 AND day=(now() AT TIME ZONE 'Asia/Tashkent')::date),0)").bind(owner).fetch_one(&mut *tx).await?;
    let candidates=sqlx::query("SELECT p.telegram_id,p.display_name FROM mafia.couple_candidates c JOIN mafia.profiles p ON p.telegram_id=c.target WHERE c.owner=$1 AND c.expires_at>$2 AND p.active AND p.couple_opt_in AND NOT EXISTS(SELECT 1 FROM mafia.couple_members m WHERE m.owner=p.telegram_id) ORDER BY c.target LIMIT 10").bind(owner).bind(unix_now()).fetch_all(&mut *tx).await?;
    let candidates=candidates.into_iter().map(|r|Ok(json!({"id":r.try_get::<i64,_>("telegram_id")?.to_string(),"name":r.try_get::<String,_>("display_name")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    let requests=sqlx::query("SELECT r.id,p.display_name FROM mafia.couple_requests r JOIN mafia.profiles p ON p.telegram_id=r.sender WHERE r.recipient=$1 AND r.status='pending' AND r.expires_at>$2 AND p.active AND p.couple_opt_in AND NOT EXISTS(SELECT 1 FROM mafia.couple_members m WHERE m.owner=r.sender) ORDER BY r.created_at DESC LIMIT 20").bind(owner).bind(unix_now()).fetch_all(&mut *tx).await?;
    let requests=requests.into_iter().map(|r|Ok(json!({"id":r.try_get::<i64,_>("id")?.to_string(),"name":r.try_get::<String,_>("display_name")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    Ok(
        json!({"partner":partner,"free_remaining":(config.couple_free_searches-used).max(0),"free_daily":config.couple_free_searches,"search_diamonds":config.couple_search_diamonds,"enabled":config.couples_enabled,"candidates":candidates,"requests":requests}),
    )
}
pub async fn find(pool: &PgPool, owner: i64, key: &str) -> Result<Value, EconomyError> {
    if !economy::valid_request_key(key) {
        return Err(EconomyError::Invalid);
    }
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "couples").await?;
    economy::lock_owners(&mut tx, [owner]).await?;
    let config = settings::social(&mut tx).await?;
    if !config.couples_enabled {
        return Err(EconomyError::Invalid);
    }
    let opted: bool =
        sqlx::query_scalar("SELECT couple_opt_in FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_one(&mut *tx)
            .await?;
    let paired: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.couple_members WHERE owner=$1)")
            .bind(owner)
            .fetch_one(&mut *tx)
            .await?;
    if !opted || paired {
        return Err(EconomyError::Invalid);
    }
    let operation = format!("couple-search:{owner}:{key}");
    let old: Option<Value> = sqlx::query_scalar("SELECT result FROM mafia.operations WHERE id=$1")
        .bind(&operation)
        .fetch_optional(&mut *tx)
        .await?;
    if old.is_some() {
        tx.commit().await?;
        return view(pool, owner).await;
    }
    let candidates:Vec<i64>=sqlx::query_scalar("SELECT p.telegram_id FROM mafia.profiles p WHERE p.active AND p.couple_opt_in AND p.telegram_id<>$1 AND NOT EXISTS(SELECT 1 FROM mafia.couple_members m WHERE m.owner=p.telegram_id) ORDER BY random() LIMIT 10").bind(owner).fetch_all(&mut *tx).await?;
    let used:i32=sqlx::query_scalar("SELECT coalesce((SELECT searches FROM mafia.couple_searches WHERE owner=$1 AND day=(now() AT TIME ZONE 'Asia/Tashkent')::date),0)").bind(owner).fetch_one(&mut *tx).await?;
    let cost = if !candidates.is_empty() && used >= config.couple_free_searches {
        config.couple_search_diamonds
    } else {
        0
    };
    sqlx::query("INSERT INTO mafia.operations(id,owner,request_key,kind,payload,result) VALUES ($1,$2,$3,'couple_search','{}',$4)").bind(&operation).bind(owner).bind(format!("couple:{}",crate::auth::token_hash(key))).bind(json!({"charged":cost})).execute(&mut *tx).await?;
    if cost > 0 {
        economy::post(
            &mut tx,
            &operation,
            Currency::Diamond,
            vec![(Some(owner), -cost), (None, cost)],
        )
        .await?;
    }
    sqlx::query("DELETE FROM mafia.couple_candidates WHERE owner=$1")
        .bind(owner)
        .execute(&mut *tx)
        .await?;
    for target in &candidates {
        sqlx::query(
            "INSERT INTO mafia.couple_candidates(owner,target,expires_at) VALUES ($1,$2,$3)",
        )
        .bind(owner)
        .bind(target)
        .bind(unix_now() + config.couple_request_hours * 3600)
        .execute(&mut *tx)
        .await?;
    }
    if !candidates.is_empty() {
        sqlx::query("INSERT INTO mafia.couple_searches(owner,day,searches) VALUES ($1,(now() AT TIME ZONE 'Asia/Tashkent')::date,1) ON CONFLICT(owner,day) DO UPDATE SET searches=mafia.couple_searches.searches+1").bind(owner).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    view(pool, owner).await
}
async fn eligible_pair(
    tx: &mut Transaction<'_, Postgres>,
    a: i64,
    b: i64,
) -> Result<(), EconomyError> {
    if a == b {
        return Err(EconomyError::Invalid);
    }
    economy::lock_owners(tx, [a, b]).await?;
    let available:i64=sqlx::query_scalar("SELECT count(*) FROM mafia.profiles p WHERE p.telegram_id=ANY($1) AND p.active AND p.couple_opt_in AND NOT EXISTS(SELECT 1 FROM mafia.couple_members m WHERE m.owner=p.telegram_id)").bind(vec![a,b]).fetch_one(&mut **tx).await?;
    if available != 2 {
        return Err(EconomyError::Invalid);
    }
    Ok(())
}
pub async fn request(pool: &PgPool, owner: i64, target: i64) -> Result<Value, EconomyError> {
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "couples").await?;
    eligible_pair(&mut tx, owner, target).await?;
    let config = settings::social(&mut tx).await?;
    if !config.couples_enabled {
        return Err(EconomyError::Invalid);
    }
    let seen:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.couple_candidates WHERE owner=$1 AND target=$2 AND expires_at>$3)").bind(owner).bind(target).bind(unix_now()).fetch_one(&mut *tx).await?;
    if !seen {
        return Err(EconomyError::Invalid);
    }
    sqlx::query("UPDATE mafia.couple_requests SET status='cancelled' WHERE sender=$1 AND status='pending' AND expires_at<=$2").bind(owner).bind(unix_now()).execute(&mut *tx).await?;
    if let Some(id)=sqlx::query_scalar::<_,i64>("SELECT id FROM mafia.couple_requests WHERE sender=$1 AND recipient=$2 AND status='pending'").bind(owner).bind(target).fetch_optional(&mut *tx).await?{return Ok(json!({"id":id.to_string(),"ok":true}));}
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mafia.couple_requests WHERE sender=$1 AND status='pending'",
    )
    .bind(owner)
    .fetch_one(&mut *tx)
    .await?;
    if pending >= 10 {
        return Err(EconomyError::Invalid);
    }
    let id:i64=sqlx::query_scalar("INSERT INTO mafia.couple_requests(sender,recipient,expires_at) VALUES ($1,$2,$3) RETURNING id").bind(owner).bind(target).bind(unix_now()+config.couple_request_hours*3600).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(json!({"ok":true,"id":id.to_string()}))
}
pub async fn accept(pool: &PgPool, owner: i64, request: i64) -> Result<(), EconomyError> {
    let mut tx = pool.begin().await?;
    crate::features::require_in(&mut tx, "couples").await?;
    let sender:Option<i64>=sqlx::query_scalar("SELECT sender FROM mafia.couple_requests WHERE id=$1 AND recipient=$2 AND status='pending' AND expires_at>$3").bind(request).bind(owner).bind(unix_now()).fetch_optional(&mut *tx).await?;
    let sender = sender.ok_or(EconomyError::Invalid)?;
    eligible_pair(&mut tx, owner, sender).await?;
    if !settings::social(&mut tx).await?.couples_enabled {
        return Err(EconomyError::Invalid);
    }
    let changed=sqlx::query("UPDATE mafia.couple_requests SET status='accepted' WHERE id=$1 AND recipient=$2 AND status='pending' AND expires_at>$3").bind(request).bind(owner).bind(unix_now()).execute(&mut *tx).await?.rows_affected();
    if changed != 1 {
        return Err(EconomyError::Invalid);
    }
    let couple: i64 = sqlx::query_scalar(
        "INSERT INTO mafia.couples(first_owner,second_owner) VALUES ($1,$2) RETURNING id",
    )
    .bind(owner.min(sender))
    .bind(owner.max(sender))
    .fetch_one(&mut *tx)
    .await?;
    for id in [owner, sender] {
        sqlx::query("INSERT INTO mafia.couple_members(owner,couple_id) VALUES ($1,$2)")
            .bind(id)
            .bind(couple)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE mafia.couple_requests SET status='cancelled' WHERE status='pending' AND (sender=ANY($1) OR recipient=ANY($1))").bind(vec![owner,sender]).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}
pub async fn decline(pool: &PgPool, owner: i64, request: i64) -> Result<(), EconomyError> {
    sqlx::query("UPDATE mafia.couple_requests SET status='declined' WHERE id=$1 AND recipient=$2 AND status='pending'").bind(request).bind(owner).execute(pool).await?;
    Ok(())
}
pub async fn end_for(tx: &mut Transaction<'_, Postgres>, owner: i64) -> Result<(), EconomyError> {
    let expected: Option<i64> =
        sqlx::query_scalar("SELECT couple_id FROM mafia.couple_members WHERE owner=$1")
            .bind(owner)
            .fetch_optional(&mut **tx)
            .await?;
    let members:Vec<i64>=sqlx::query_scalar("SELECT other.owner FROM mafia.couple_members me JOIN mafia.couple_members other ON other.couple_id=me.couple_id WHERE me.owner=$1").bind(owner).fetch_all(&mut **tx).await?;
    if members.is_empty() {
        return Ok(());
    }
    economy::lock_owners_allow_inactive(tx, members).await?;
    let id: Option<i64> =
        sqlx::query_scalar("SELECT couple_id FROM mafia.couple_members WHERE owner=$1")
            .bind(owner)
            .fetch_optional(&mut **tx)
            .await?;
    if let Some(id) = id {
        // A concurrent breakup/re-pair must never remove the new partner whose
        // profile was not part of the originally acquired ordered lock set.
        if Some(id) != expected {
            return Err(EconomyError::Invalid);
        }
        sqlx::query("UPDATE mafia.couples SET ended_at=now() WHERE id=$1 AND ended_at IS NULL")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE FROM mafia.couple_members WHERE couple_id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
pub async fn leave(pool: &PgPool, owner: i64) -> Result<(), EconomyError> {
    let mut tx = pool.begin().await?;
    end_for(&mut tx, owner).await?;
    tx.commit().await?;
    Ok(())
}
