//! Membership checks fail closed. A short cache is bound to the exact config revision.
use crate::{auth::unix_now, telegram::Telegram};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
pub fn valid_url(raw: &str) -> bool {
    reqwest::Url::parse(raw).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str() == Some("t.me")
            && u.username().is_empty()
            && u.password().is_none()
            && u.path().len() > 1
    })
}
pub fn joined(v: &Value, owner: i64) -> bool {
    v["user"]["id"].as_i64() == Some(owner)
        && match v["status"].as_str() {
            Some("creator" | "administrator" | "member") => true,
            Some("restricted") => v["is_member"] == true,
            _ => false,
        }
}
pub async fn missing(
    pool: &PgPool,
    bot: Option<&Telegram>,
    owner: i64,
) -> Result<Vec<Value>, crate::economy::EconomyError> {
    if !crate::features::enabled(pool, "subscriptions").await? {
        return Ok(vec![]);
    }
    let revision: i64 =
        sqlx::query_scalar("SELECT revision FROM mafia.subscription_config WHERE singleton")
            .fetch_one(pool)
            .await?;
    let cached:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mafia.subscription_cache WHERE owner=$1 AND revision=$2 AND verified_until>$3)").bind(owner).bind(revision).bind(unix_now()).fetch_one(pool).await?;
    if cached {
        return Ok(vec![]);
    }
    let rows=sqlx::query("SELECT chat_id,title,join_url FROM mafia.required_channels WHERE active ORDER BY chat_id LIMIT 20").fetch_all(pool).await?;
    if rows.is_empty() {
        return Ok(vec![]);
    }
    let bot = bot.ok_or(crate::economy::EconomyError::Database)?;
    let mut missing = Vec::new();
    for r in rows {
        let id: i64 = r.try_get("chat_id")?;
        let m = bot
            .call("getChatMember", json!({"chat_id":id,"user_id":owner}))
            .await
            .map_err(|_| crate::economy::EconomyError::Database)?;
        if !joined(&m, owner) {
            missing.push(json!({"id":id.to_string(),"title":r.try_get::<String,_>("title")?,"url":r.try_get::<String,_>("join_url")?}));
        }
    }
    if missing.is_empty() {
        sqlx::query("INSERT INTO mafia.subscription_cache(owner,revision,verified_until) VALUES($1,$2,$3) ON CONFLICT(owner) DO UPDATE SET revision=excluded.revision,verified_until=excluded.verified_until").bind(owner).bind(revision).bind(unix_now()+15).execute(pool).await?;
    }
    Ok(missing)
}
pub fn explanation(channels: &[Value]) -> String {
    format!(
        "O‘yinga kirish uchun quyidagilarga obuna bo‘ling:\n{}\n\nObunadan keyin /start ni qayta yuboring yoki Mini Appni yangilang.",
        channels
            .iter()
            .map(|c| format!(
                "{}: {}",
                c["title"].as_str().unwrap_or("Kanal"),
                c["url"].as_str().unwrap_or("")
            ))
            .collect::<Vec<_>>()
            .join("\n")
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forged_membership_and_external_join_links_are_rejected() {
        assert!(valid_url("https://t.me/test_channel"));
        assert!(!valid_url("https://evil.example/t.me/test"));
        assert!(!joined(
            &json!({"user":{"id":2},"status":"administrator"}),
            1
        ));
        assert!(!joined(&json!({"user":{"id":1},"status":"left"}), 1));
        assert!(joined(
            &json!({"user":{"id":1},"status":"restricted","is_member":true}),
            1
        ));
    }
}
