//! Owner-managed module switches. Existing games and balances are never deleted.
use crate::economy::EconomyError;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
pub const ALL: &[(&str, &str)] = &[
    ("mafia", "Yangi Mafia o‘yinlari"),
    ("bunker", "Yangi Bunker o‘yinlari"),
    ("voice", "Ovozli suhbat"),
    ("virtual_players", "Virtual ishtirokchilar bilan mashq"),
    ("text_chat", "Xona matnli suhbati"),
    ("shop", "Do‘kon xaridlari"),
    ("roles", "Rol xaridi"),
    ("bonus", "Kunlik bonus"),
    ("transfers", "Pul o‘tkazmalari"),
    ("gifts", "Buyum sovg‘alari"),
    ("vip", "VIP xaridi va sovg‘asi"),
    ("exchange", "SC/olmos ayirboshlash"),
    ("league", "Liga mukofotlari"),
    ("families", "Yangi oila va oilaga qo‘shilish"),
    ("couples", "Yangi juftlik qidiruvi va taklifi"),
    ("referrals", "Yangi referral bonuslari"),
    ("decorations", "Bezak tanlash"),
    ("premium_groups", "Premium guruh xaridi"),
    ("payments", "Yangi Stars buyurtmalari"),
    ("broadcast", "Xabar tarqatish"),
    ("subscriptions", "Majburiy obuna tekshiruvi"),
];
pub fn known(code: &str) -> bool {
    ALL.iter().any(|(key, _)| *key == code)
}
pub async fn enabled(pool: &PgPool, code: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT coalesce((SELECT enabled FROM mafia.feature_flags WHERE code=$1),false)",
    )
    .bind(code)
    .fetch_one(pool)
    .await
}
pub async fn require_in(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
) -> Result<(), EconomyError> {
    if enabled_in(tx, code).await? {
        Ok(())
    } else {
        Err(EconomyError::Disabled)
    }
}
pub async fn enabled_in(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
) -> Result<bool, sqlx::Error> {
    let enabled: Option<bool> =
        sqlx::query_scalar("SELECT enabled FROM mafia.feature_flags WHERE code=$1 FOR SHARE")
            .bind(code)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(enabled == Some(true))
}
pub async fn list(pool: &PgPool) -> Result<Value, sqlx::Error> {
    let rows: Vec<(String, bool)> = sqlx::query_as("SELECT code,enabled FROM mafia.feature_flags")
        .fetch_all(pool)
        .await?;
    Ok(json!(ALL.iter().map(|(code,label)|json!({"code":code,"label":label,"enabled":rows.iter().find(|(k,_)|k==code).is_some_and(|(_,v)|*v)})).collect::<Vec<_>>()))
}
