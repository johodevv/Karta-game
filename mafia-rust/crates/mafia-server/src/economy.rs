use crate::auth::unix_now;
use mafia_core::{
    catalog::Catalog,
    shop::{self, Currency},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, thiserror::Error)]
pub enum EconomyError {
    #[error("Bu funksiya administrator tomonidan vaqtincha o‘chirilgan.")]
    Disabled,
    #[error("So‘rov ma’lumotlari yaroqsiz.")]
    Invalid,
    #[error("Balans yetarli emas.")]
    Funds,
    #[error("So‘rov kaliti boshqa amal uchun ishlatilgan.")]
    Conflict,
    #[error("Bu sovrin allaqachon olingan.")]
    Claimed,
    #[error("Qabul qiluvchi topilmadi yoki hisob cheklangan.")]
    Recipient,
    #[error("Buyum yetarli emas.")]
    Inventory,
    #[error("Amal vaqtincha bajarilmadi.")]
    Database,
}
impl From<sqlx::Error> for EconomyError {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Mutation {
    DailyBonus,
    BuyItem {
        code: String,
        quantity: i32,
        #[serde(default)]
        confirm_reset: bool,
        #[serde(default)]
        expected_unit_price: Option<i64>,
    },
    BuyRole {
        code: String,
    },
    Exchange {
        from: Currency,
        diamonds: i64,
    },
    Transfer {
        recipient_id: i64,
        currency: Currency,
        amount: i64,
    },
    GiftItem {
        recipient_id: i64,
        code: String,
        quantity: i32,
    },
    GiftVip {
        recipient_id: i64,
        period: String,
    },
}
impl Mutation {
    fn kind(&self) -> &'static str {
        match self {
            Self::DailyBonus => "daily_bonus",
            Self::BuyItem { .. } => "buy_item",
            Self::BuyRole { .. } => "buy_role",
            Self::Exchange { .. } => "exchange",
            Self::Transfer { .. } => "transfer",
            Self::GiftItem { .. } => "gift_item",
            Self::GiftVip { .. } => "gift_vip",
        }
    }
    fn recipient(&self) -> Option<i64> {
        match self {
            Self::Transfer { recipient_id, .. }
            | Self::GiftItem { recipient_id, .. }
            | Self::GiftVip { recipient_id, .. } => Some(*recipient_id),
            _ => None,
        }
    }
}

pub fn valid_request_key(key: &str) -> bool {
    (16..=96).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-:.".contains(&b))
}
pub fn account(owner: i64, currency: Currency) -> String {
    format!("u:{owner}:{}", currency.code())
}
fn treasury(currency: Currency) -> String {
    format!("s:treasury:{}", currency.code())
}

pub async fn lock_owners(
    tx: &mut Transaction<'_, Postgres>,
    owners: impl IntoIterator<Item = i64>,
) -> Result<(), EconomyError> {
    for owner in owners.into_iter().collect::<BTreeSet<_>>() {
        if owner <= 0 {
            return Err(EconomyError::Invalid);
        }
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
            .bind(format!("mafia:economy:{owner}"))
            .execute(&mut **tx)
            .await?;
        let active: Option<bool> = sqlx::query_scalar(
            "SELECT active FROM mafia.profiles WHERE telegram_id=$1 FOR NO KEY UPDATE",
        )
        .bind(owner)
        .fetch_optional(&mut **tx)
        .await?;
        if active != Some(true) {
            return Err(EconomyError::Recipient);
        }
        for currency in [Currency::Sc, Currency::Diamond] {
            sqlx::query("INSERT INTO mafia.accounts(account_key,owner,currency) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING").bind(account(owner,currency)).bind(owner).bind(currency.code()).execute(&mut **tx).await?;
        }
    }
    Ok(())
}

/// Moderation must also be able to unlock a previously blocked account.
pub(crate) async fn lock_owners_allow_inactive(
    tx: &mut Transaction<'_, Postgres>,
    owners: impl IntoIterator<Item = i64>,
) -> Result<(), EconomyError> {
    for owner in owners.into_iter().collect::<BTreeSet<_>>() {
        if owner <= 0 {
            return Err(EconomyError::Invalid);
        }
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
            .bind(format!("mafia:economy:{owner}"))
            .execute(&mut **tx)
            .await?;
        let exists: Option<i64> = sqlx::query_scalar(
            "SELECT telegram_id FROM mafia.profiles WHERE telegram_id=$1 FOR NO KEY UPDATE",
        )
        .bind(owner)
        .fetch_optional(&mut **tx)
        .await?;
        if exists.is_none() {
            return Err(EconomyError::Recipient);
        }
    }
    Ok(())
}

pub async fn product_quote(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
) -> Result<(Currency, i64), EconomyError> {
    let product = shop::product(code).ok_or(EconomyError::Invalid)?;
    if let Some(row) =
        sqlx::query("SELECT price,enabled FROM mafia.shop_overrides WHERE code=$1 FOR SHARE")
            .bind(code)
            .fetch_optional(&mut **tx)
            .await?
    {
        if !row.try_get::<bool, _>("enabled")? {
            return Err(EconomyError::Invalid);
        }
        return Ok((product.currency, row.try_get("price")?));
    }
    Ok((product.currency, product.price))
}

/// All postings in one currency must balance. User wallets cannot become negative.
pub async fn post(
    tx: &mut Transaction<'_, Postgres>,
    operation: &str,
    currency: Currency,
    postings: Vec<(Option<i64>, i64)>,
) -> Result<(), EconomyError> {
    if postings
        .iter()
        .map(|(_, delta)| i128::from(*delta))
        .sum::<i128>()
        != 0
    {
        return Err(EconomyError::Invalid);
    }
    if postings.iter().any(|(owner, _)| owner.is_none()) {
        // Exchanges touch both currencies. Lock treasury rows in the same order
        // even when the first posting spends a different currency.
        for c in [Currency::Diamond, Currency::Sc] {
            let key = treasury(c);
            sqlx::query("INSERT INTO mafia.accounts(account_key,owner,currency) VALUES ($1,NULL,$2) ON CONFLICT DO NOTHING").bind(&key).bind(c.code()).execute(&mut **tx).await?;
            sqlx::query("SELECT account_key FROM mafia.accounts WHERE account_key=$1 FOR UPDATE")
                .bind(&key)
                .fetch_one(&mut **tx)
                .await?;
        }
    }
    let mut amounts = BTreeMap::<String, (Option<i64>, i64)>::new();
    for (owner, delta) in postings {
        let key = owner.map_or_else(|| treasury(currency), |id| account(id, currency));
        let entry = amounts.entry(key).or_insert((owner, 0));
        entry.1 = entry.1.checked_add(delta).ok_or(EconomyError::Invalid)?;
    }
    for (key, (owner, _)) in &amounts {
        sqlx::query("INSERT INTO mafia.accounts(account_key,owner,currency) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING").bind(key).bind(owner).bind(currency.code()).execute(&mut **tx).await?;
    }
    for (key, (owner, delta)) in amounts {
        if delta == 0 {
            continue;
        }
        let balance: i64 = sqlx::query_scalar(
            "SELECT balance FROM mafia.accounts WHERE account_key=$1 FOR UPDATE",
        )
        .bind(&key)
        .fetch_one(&mut **tx)
        .await?;
        let after = balance.checked_add(delta).ok_or(EconomyError::Invalid)?;
        if owner.is_some() && !(0..=9_000_000_000_000_000).contains(&after) {
            return Err(EconomyError::Funds);
        }
        sqlx::query("UPDATE mafia.accounts SET balance=$2 WHERE account_key=$1")
            .bind(&key)
            .bind(after)
            .execute(&mut **tx)
            .await?;
        sqlx::query("INSERT INTO mafia.ledger(operation_id,account_key,currency,delta,balance_after) VALUES ($1,$2,$3,$4,$5)").bind(operation).bind(key).bind(currency.code()).bind(delta).bind(after).execute(&mut **tx).await?;
    }
    Ok(())
}

pub async fn add_inventory(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
    code: &str,
    quantity: i32,
) -> Result<(), EconomyError> {
    if quantity == 0 {
        return Ok(());
    }
    sqlx::query("INSERT INTO mafia.inventory(owner,item_code,quantity) VALUES ($1,$2,0) ON CONFLICT DO NOTHING").bind(owner).bind(code).execute(&mut **tx).await?;
    let before: i32 = sqlx::query_scalar(
        "SELECT quantity FROM mafia.inventory WHERE owner=$1 AND item_code=$2 FOR UPDATE",
    )
    .bind(owner)
    .bind(code)
    .fetch_one(&mut **tx)
    .await?;
    let after = before
        .checked_add(quantity)
        .filter(|n| (0..=10000).contains(n))
        .ok_or(EconomyError::Inventory)?;
    sqlx::query("UPDATE mafia.inventory SET quantity=$3 WHERE owner=$1 AND item_code=$2")
        .bind(owner)
        .bind(code)
        .bind(after)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn mutate(
    pool: &PgPool,
    catalog: &Catalog,
    owner: i64,
    key: &str,
    mutation: Mutation,
) -> Result<Value, EconomyError> {
    if !valid_request_key(key) {
        return Err(EconomyError::Invalid);
    }
    let recipient = mutation.recipient();
    if recipient == Some(owner) || recipient.is_some_and(|id| id <= 0) {
        return Err(EconomyError::Invalid);
    }
    let mut tx = pool.begin().await?;
    lock_owners(&mut tx, [Some(owner), recipient].into_iter().flatten()).await?;
    let payload = serde_json::to_value(&mutation).map_err(|_| EconomyError::Invalid)?;
    let operation = format!("{owner}:{key}");
    if let Some(previous) = sqlx::query("SELECT payload,result FROM mafia.operations WHERE id=$1")
        .bind(&operation)
        .fetch_optional(&mut *tx)
        .await?
    {
        let previous_payload: Value = previous.try_get("payload")?;
        if previous_payload != payload {
            return Err(EconomyError::Conflict);
        }
        let mut result: Value = previous.try_get("result")?;
        if result.is_null() {
            return Err(EconomyError::Conflict);
        }
        result["replayed"] = json!(true);
        return Ok(result);
    }
    let feature = match &mutation {
        Mutation::DailyBonus => "bonus",
        Mutation::BuyItem { .. } => "shop",
        Mutation::BuyRole { .. } => "roles",
        Mutation::Exchange { .. } => "exchange",
        Mutation::Transfer { .. } => "transfers",
        Mutation::GiftItem { .. } => "gifts",
        Mutation::GiftVip { .. } => "vip",
    };
    if let Some(recipient) = recipient {
        let virtual_recipient: bool =
            sqlx::query_scalar("SELECT is_virtual FROM mafia.profiles WHERE telegram_id=$1")
                .bind(recipient)
                .fetch_one(&mut *tx)
                .await?;
        if virtual_recipient {
            return Err(EconomyError::Recipient);
        }
    }
    crate::features::require_in(&mut tx, feature).await?;
    sqlx::query(
        "INSERT INTO mafia.operations(id,owner,request_key,kind,payload) VALUES ($1,$2,$3,$4,$5)",
    )
    .bind(&operation)
    .bind(owner)
    .bind(key)
    .bind(mutation.kind())
    .bind(&payload)
    .execute(&mut *tx)
    .await?;
    match &mutation {
        Mutation::DailyBonus => {
            let period: String =
                sqlx::query_scalar("SELECT (now() AT TIME ZONE 'Asia/Tashkent')::date::text")
                    .fetch_one(&mut *tx)
                    .await?;
            let inserted=sqlx::query("INSERT INTO mafia.claims(owner,kind,period,operation_id) VALUES ($1,'daily_bonus',$2,$3) ON CONFLICT DO NOTHING").bind(owner).bind(period).bind(&operation).execute(&mut *tx).await?.rows_affected();
            if inserted == 0 {
                return Err(EconomyError::Claimed);
            }
            post(
                &mut tx,
                &operation,
                Currency::Sc,
                vec![(None, -120), (Some(owner), 120)],
            )
            .await?;
        }
        Mutation::BuyItem {
            code,
            quantity,
            confirm_reset,
            expected_unit_price,
        } => {
            let (currency, price) = product_quote(&mut tx, code).await?;
            if expected_unit_price.is_some_and(|expected| expected != price) {
                return Err(EconomyError::Conflict);
            }
            if !(1..=100).contains(quantity) {
                return Err(EconomyError::Invalid);
            }
            if code == "reset_stats" && (!confirm_reset || *quantity != 1) {
                return Err(EconomyError::Invalid);
            }
            let cost = price
                .checked_mul(i64::from(*quantity))
                .ok_or(EconomyError::Invalid)?;
            post(
                &mut tx,
                &operation,
                currency,
                vec![(Some(owner), -cost), (None, cost)],
            )
            .await?;
            if code == "reset_stats" {
                sqlx::query("UPDATE mafia.profiles SET games_played=0,games_won=0,xp=0,honor=0 WHERE telegram_id=$1").bind(owner).execute(&mut *tx).await?;
                sqlx::query("UPDATE mafia.stat_totals SET played=0,won=0,streak=0,best_streak=0 WHERE owner=$1").bind(owner).execute(&mut *tx).await?;
                sqlx::query("UPDATE mafia.role_stats SET played=0 WHERE owner=$1")
                    .bind(owner)
                    .execute(&mut *tx)
                    .await?;
            } else {
                add_inventory(&mut tx, owner, code, *quantity).await?;
            }
        }
        Mutation::BuyRole { code } => {
            let role = catalog.role(code).ok_or(EconomyError::Invalid)?;
            let cost = i64::from(role.price_diamonds.ok_or(EconomyError::Invalid)?);
            post(
                &mut tx,
                &operation,
                Currency::Diamond,
                vec![(Some(owner), -cost), (None, cost)],
            )
            .await?;
            add_inventory(&mut tx, owner, &format!("role:{code}"), 1).await?;
        }
        Mutation::Exchange { from, diamonds } => {
            if !(1..=10000).contains(diamonds) {
                return Err(EconomyError::Invalid);
            }
            match from {
                Currency::Diamond => {
                    let sc = diamonds * 600;
                    post(
                        &mut tx,
                        &operation,
                        Currency::Diamond,
                        vec![(Some(owner), -diamonds), (None, *diamonds)],
                    )
                    .await?;
                    post(
                        &mut tx,
                        &operation,
                        Currency::Sc,
                        vec![(Some(owner), sc), (None, -sc)],
                    )
                    .await?;
                }
                Currency::Sc => {
                    let sc = diamonds * 700;
                    post(
                        &mut tx,
                        &operation,
                        Currency::Sc,
                        vec![(Some(owner), -sc), (None, sc)],
                    )
                    .await?;
                    post(
                        &mut tx,
                        &operation,
                        Currency::Diamond,
                        vec![(Some(owner), *diamonds), (None, -diamonds)],
                    )
                    .await?;
                }
            }
        }
        Mutation::Transfer {
            recipient_id,
            currency,
            amount,
        } => {
            if !(1..=1_000_000_000).contains(amount) {
                return Err(EconomyError::Invalid);
            }
            post(
                &mut tx,
                &operation,
                *currency,
                vec![(Some(owner), -amount), (Some(*recipient_id), *amount)],
            )
            .await?;
        }
        Mutation::GiftItem {
            recipient_id,
            code,
            quantity,
        } => {
            if !(1..=100).contains(quantity)
                || !(shop::product(code).is_some_and(|p| p.category != "service")
                    || code.strip_prefix("role:").is_some_and(|r| {
                        catalog.role(r).is_some_and(|r| r.price_diamonds.is_some())
                    }))
            {
                return Err(EconomyError::Invalid);
            }
            add_inventory(&mut tx, owner, code, -quantity).await?;
            add_inventory(&mut tx, *recipient_id, code, *quantity).await?;
        }
        Mutation::GiftVip {
            recipient_id,
            period,
        } => {
            let (cost, days) = match period.as_str() {
                "week" => (7, 7),
                "month" => (30, 30),
                "permanent" => (300, 0),
                _ => return Err(EconomyError::Invalid),
            };
            post(
                &mut tx,
                &operation,
                Currency::Diamond,
                vec![(Some(owner), -cost), (None, cost)],
            )
            .await?;
            if days == 0 {
                sqlx::query("UPDATE mafia.profiles SET vip_permanent=true WHERE telegram_id=$1")
                    .bind(recipient_id)
                    .execute(&mut *tx)
                    .await?;
            } else {
                sqlx::query("UPDATE mafia.profiles SET vip_until=greatest(vip_until,$2)+$3 WHERE telegram_id=$1").bind(recipient_id).bind(unix_now()).bind(days*86400_i64).execute(&mut *tx).await?;
            }
        }
    }
    let result = json!({"operation_id":operation,"kind":mutation.kind(),"replayed":false});
    refresh_achievements(&mut tx, owner).await?;
    if let Some(recipient) = recipient {
        refresh_achievements(&mut tx, recipient).await?;
    }
    sqlx::query("UPDATE mafia.operations SET result=$2 WHERE id=$1")
        .bind(&operation)
        .bind(&result)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn refresh_achievements(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
) -> Result<(), EconomyError> {
    let played: i64 =
        sqlx::query_scalar("SELECT games_played FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_one(&mut **tx)
            .await?;
    let won: i64 = sqlx::query_scalar("SELECT games_won FROM mafia.profiles WHERE telegram_id=$1")
        .bind(owner)
        .fetch_one(&mut **tx)
        .await?;
    let sc: i64 = sqlx::query_scalar(
        "SELECT coalesce((SELECT balance FROM mafia.accounts WHERE owner=$1 AND currency='sc'),0)",
    )
    .bind(owner)
    .fetch_one(&mut **tx)
    .await?;
    let streak: i32 = sqlx::query_scalar(
        "SELECT coalesce(max(best_streak),0) FROM mafia.stat_totals WHERE owner=$1",
    )
    .bind(owner)
    .fetch_one(&mut **tx)
    .await?;
    let refs: i64 = sqlx::query_scalar("SELECT count(*) FROM mafia.profiles WHERE referrer_id=$1")
        .bind(owner)
        .fetch_one(&mut **tx)
        .await?;
    let mut metrics = BTreeMap::from([
        ("played", played),
        ("won", won),
        ("sc", sc),
        ("streak", i64::from(streak)),
        ("referrals", refs),
    ]);
    for (role, metric) in [
        ("mafia", "role_mafia"),
        ("doctor", "role_doctor"),
        ("commissioner", "role_commissioner"),
    ] {
        let n:i32=sqlx::query_scalar("SELECT coalesce((SELECT played FROM mafia.role_stats WHERE owner=$1 AND role_code=$2),0)").bind(owner).bind(role).fetch_one(&mut **tx).await?;
        metrics.insert(metric, i64::from(n));
    }
    for achievement in shop::ACHIEVEMENTS {
        if metrics.get(achievement.metric).copied().unwrap_or(0) >= achievement.target {
            sqlx::query(
                "INSERT INTO mafia.achievements(owner,code) VALUES ($1,$2) ON CONFLICT DO NOTHING",
            )
            .bind(owner)
            .bind(achievement.code)
            .execute(&mut **tx)
            .await?;
        }
    }
    Ok(())
}
