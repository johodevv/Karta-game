use crate::{auth::unix_now, economy::EconomyError};
use mafia_core::shop::ACHIEVEMENTS;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfilePatch {
    pub display_name: Option<String>,
    pub language_code: Option<String>,
    pub couple_opt_in: Option<bool>,
}

pub async fn profile(pool: &PgPool, owner: i64) -> Result<Value, EconomyError> {
    let row=sqlx::query("SELECT telegram_id,display_name,telegram_username,language_code,games_played,games_won,xp,honor,vip_until,vip_permanent,couple_opt_in,selected_decoration FROM mafia.profiles WHERE telegram_id=$1 AND active")
        .bind(owner).fetch_optional(pool).await?.ok_or(EconomyError::Recipient)?;
    let wallets = sqlx::query("SELECT currency,balance FROM mafia.accounts WHERE owner=$1")
        .bind(owner)
        .fetch_all(pool)
        .await?;
    let mut balances = json!({"sc":0,"diamond":0});
    for wallet in wallets {
        let currency: String = wallet.try_get("currency")?;
        balances[currency] = json!(wallet.try_get::<i64, _>("balance")?);
    }
    let mut inventory = serde_json::Map::new();
    for item in sqlx::query("SELECT item_code,quantity FROM mafia.inventory WHERE owner=$1 AND quantity>0 ORDER BY item_code").bind(owner).fetch_all(pool).await?{
        inventory.insert(item.try_get::<String,_>("item_code")?,json!(item.try_get::<i32,_>("quantity")?));
    }
    let unlocked: Vec<String> =
        sqlx::query_scalar("SELECT code FROM mafia.achievements WHERE owner=$1 ORDER BY code")
            .bind(owner)
            .fetch_all(pool)
            .await?;
    let claimed:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.claims WHERE owner=$1 AND kind='daily_bonus' AND period=(now() AT TIME ZONE 'Asia/Tashkent')::date::text)").bind(owner).fetch_one(pool).await?;
    let refs: i64 = sqlx::query_scalar("SELECT count(*) FROM mafia.profiles WHERE referrer_id=$1")
        .bind(owner)
        .fetch_one(pool)
        .await?;
    let played: i64 = row.try_get("games_played")?;
    let won: i64 = row.try_get("games_won")?;
    let xp: i64 = row.try_get("xp")?;
    let vip_until: i64 = row.try_get("vip_until")?;
    let permanent: bool = row.try_get("vip_permanent")?;
    let partner = sqlx::query("SELECT p.telegram_id,p.display_name FROM mafia.couple_members me JOIN mafia.couple_members other ON other.couple_id=me.couple_id AND other.owner<>me.owner JOIN mafia.profiles p ON p.telegram_id=other.owner WHERE me.owner=$1").bind(owner).fetch_optional(pool).await?;
    let partner = partner.map(|p| Ok::<_, sqlx::Error>(json!({"id":p.try_get::<i64,_>("telegram_id")?.to_string(),"name":p.try_get::<String,_>("display_name")?}))).transpose()?;
    Ok(
        json!({"id":owner.to_string(),"display_name":row.try_get::<String,_>("display_name")?,"username":row.try_get::<Option<String>,_>("telegram_username")?,"language_code":row.try_get::<String,_>("language_code")?,"games_played":played,"games_won":won,"win_rate":if played>0{won as f64/played as f64*100.0}else{0.0},"xp":xp,"level":xp/100+1,"level_progress":xp%100,"level_target":100,"honor":row.try_get::<i64,_>("honor")?,"balances":balances,"inventory":inventory,"vip":{"active":permanent||vip_until>unix_now(),"until":vip_until,"permanent":permanent},"achievements":ACHIEVEMENTS,"unlocked_achievements":unlocked,"daily_bonus":{"amount":120,"claimed":claimed},"referrals":refs,"partner":partner,"couple_opt_in":row.try_get::<bool,_>("couple_opt_in")?,"decoration":row.try_get::<String,_>("selected_decoration")?}),
    )
}

pub async fn patch(pool: &PgPool, owner: i64, value: ProfilePatch) -> Result<(), EconomyError> {
    let name = if let Some(name) = value.display_name {
        let name = name.trim();
        let count = name.chars().count();
        if !(2..=32).contains(&count)
            || name.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
        {
            return Err(EconomyError::Invalid);
        }
        Some(name.to_string())
    } else {
        None
    };
    if value
        .language_code
        .as_deref()
        .is_some_and(|s| !["uz", "ru", "en"].contains(&s))
    {
        return Err(EconomyError::Invalid);
    }
    sqlx::query("UPDATE mafia.profiles SET display_name=coalesce($2,display_name),custom_name=CASE WHEN $2 IS NULL THEN custom_name ELSE true END,language_code=coalesce($3,language_code),couple_opt_in=coalesce($4,couple_opt_in) WHERE telegram_id=$1 AND active")
        .bind(owner).bind(name).bind(value.language_code).bind(value.couple_opt_in).execute(pool).await?;
    Ok(())
}

pub async fn transactions(pool: &PgPool, owner: i64) -> Result<Value, EconomyError> {
    let rows=sqlx::query("SELECT l.id,l.currency,l.delta,l.balance_after,extract(epoch FROM l.created_at)::bigint AS created,o.kind,o.id AS operation_id FROM mafia.ledger l JOIN mafia.accounts a ON a.account_key=l.account_key JOIN mafia.operations o ON o.id=l.operation_id WHERE a.owner=$1 ORDER BY l.id DESC LIMIT 50")
        .bind(owner).fetch_all(pool).await?;
    let rows=rows.into_iter().map(|r|Ok(json!({"id":r.try_get::<i64,_>("id")?,"currency":r.try_get::<String,_>("currency")?,"delta":r.try_get::<i64,_>("delta")?,"balance_after":r.try_get::<i64,_>("balance_after")?,"created_at":r.try_get::<i64,_>("created")?,"kind":r.try_get::<String,_>("kind")?,"operation_id":r.try_get::<String,_>("operation_id")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    Ok(json!({"transactions":rows}))
}

pub async fn recipient(pool: &PgPool, search: &str) -> Result<Value, EconomyError> {
    if search.is_empty() || search.len() > 65 {
        return Err(EconomyError::Invalid);
    }
    let id = search.parse::<i64>().ok();
    let username = search.trim_start_matches('@');
    // Old usernames may remain on a previously logged-in account. Never select an
    // arbitrary recipient for a financial transfer when that name is ambiguous.
    let rows=sqlx::query("SELECT telegram_id,display_name FROM mafia.profiles WHERE active AND NOT is_virtual AND CASE WHEN $1::bigint IS NOT NULL THEN telegram_id=$1 ELSE lower(telegram_username)=lower($2) END ORDER BY telegram_id LIMIT 2")
        .bind(id).bind(username).fetch_all(pool).await?;
    if rows.len() != 1 {
        return Err(EconomyError::Recipient);
    }
    let row = &rows[0];
    Ok(
        json!({"id":row.try_get::<i64,_>("telegram_id")?.to_string(),"display_name":row.try_get::<String,_>("display_name")?}),
    )
}

pub async fn ranking(pool: &PgPool, mode: &str, metric: &str) -> Result<Value, EconomyError> {
    if !["mafia", "bunker"].contains(&mode) {
        return Err(EconomyError::Invalid);
    }
    if !["wins", "honor", "sc", "diamond"].contains(&metric) {
        return Err(EconomyError::Invalid);
    }
    let rows = sqlx::query("SELECT p.telegram_id,p.display_name,p.xp,coalesce(s.played,0) AS played,coalesce(s.won,0) AS won,CASE $2::text WHEN 'wins' THEN coalesce(s.won,0) WHEN 'honor' THEN p.honor WHEN 'sc' THEN coalesce(sc.balance,0) ELSE coalesce(d.balance,0) END AS score FROM mafia.profiles p LEFT JOIN mafia.stat_totals s ON s.owner=p.telegram_id AND s.mode=$1 LEFT JOIN mafia.accounts sc ON sc.owner=p.telegram_id AND sc.currency='sc' LEFT JOIN mafia.accounts d ON d.owner=p.telegram_id AND d.currency='diamond' WHERE p.active AND NOT p.is_virtual ORDER BY score DESC,p.telegram_id LIMIT 50").bind(mode).bind(metric).fetch_all(pool).await?;
    let entries=rows.into_iter().enumerate().map(|(i,r)|Ok(json!({"rank":i+1,"id":r.try_get::<i64,_>("telegram_id")?.to_string(),"display_name":r.try_get::<String,_>("display_name")?,"level":r.try_get::<i64,_>("xp")?/100+1,"played":r.try_get::<i64,_>("played")?,"won":r.try_get::<i64,_>("won")?,"score":r.try_get::<i64,_>("score")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    Ok(json!({"mode":mode,"metric":metric,"entries":entries}))
}
