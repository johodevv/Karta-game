//! Standard Telegram Mini App verification and opaque server-side sessions.
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone, Default)]
pub struct AuthConfig {
    pub bot_token: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Telegram orqali qayta kiring.")]
    Invalid,
    #[error("Telegram kirish hali sozlanmagan.")]
    Disabled,
    #[error("Hisob cheklangan.")]
    Blocked,
    #[error("Kirish vaqtincha mavjud emas.")]
    Database,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TelegramIdentity {
    pub id: i64,
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub language_code: Option<String>,
    #[serde(default)]
    pub is_bot: bool,
}

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| t.as_secs().min(i64::MAX as u64) as i64)
}

pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
pub fn random_token() -> String {
    hex::encode(rand::random::<[u8; 32]>())
}

pub fn verify_init_data(
    raw: &str,
    token: Option<&str>,
    now: i64,
) -> Result<(TelegramIdentity, Option<i64>), AuthError> {
    let token = token.filter(|s| !s.is_empty()).ok_or(AuthError::Disabled)?;
    if raw.is_empty() || raw.len() > 8192 {
        return Err(AuthError::Invalid);
    }
    let mut fields = BTreeMap::new();
    for (key, value) in form_urlencoded::parse(raw.as_bytes()) {
        if fields.len() >= 32
            || fields
                .insert(key.into_owned(), value.into_owned())
                .is_some()
        {
            return Err(AuthError::Invalid);
        }
    }
    let hash = hex::decode(fields.remove("hash").ok_or(AuthError::Invalid)?)
        .map_err(|_| AuthError::Invalid)?;
    let check = fields
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut secret =
        <HmacSha256 as KeyInit>::new_from_slice(b"WebAppData").map_err(|_| AuthError::Invalid)?;
    secret.update(token.as_bytes());
    let mut mac = <HmacSha256 as KeyInit>::new_from_slice(&secret.finalize().into_bytes())
        .map_err(|_| AuthError::Invalid)?;
    mac.update(check.as_bytes());
    mac.verify_slice(&hash).map_err(|_| AuthError::Invalid)?;
    let date = fields
        .get("auth_date")
        .and_then(|s| s.parse::<i64>().ok())
        .filter(|d| *d >= 0)
        .ok_or(AuthError::Invalid)?;
    if date > now.saturating_add(30) || now.saturating_sub(date) > 300 {
        return Err(AuthError::Invalid);
    }
    let identity: TelegramIdentity =
        serde_json::from_str(fields.get("user").ok_or(AuthError::Invalid)?)
            .map_err(|_| AuthError::Invalid)?;
    if identity.id <= 0 || identity.is_bot {
        return Err(AuthError::Invalid);
    }
    let referrer = fields
        .get("start_param")
        .and_then(|s| s.strip_prefix("ref_"))
        .and_then(|s| s.parse().ok())
        .filter(|id| *id > 0 && *id != identity.id);
    Ok((identity, referrer))
}

pub fn clean_name(name: &str) -> String {
    let value = name
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(32)
        .collect::<String>();
    if value.is_empty() {
        "O‘yinchi".into()
    } else {
        value
    }
}

pub async fn login(
    pool: &PgPool,
    identity: &TelegramIdentity,
    referrer: Option<i64>,
) -> Result<String, AuthError> {
    let mut tx = pool.begin().await.map_err(|_| AuthError::Database)?;
    let name = clean_name(&format!("{} {}", identity.first_name, identity.last_name));
    let username = identity
        .username
        .as_deref()
        .filter(|s| s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    let language = identity
        .language_code
        .as_deref()
        .filter(|s| ["uz", "ru", "en"].contains(s))
        .unwrap_or("uz");
    let inserted=sqlx::query("INSERT INTO mafia.profiles(telegram_id,display_name,telegram_username,language_code) VALUES ($1,$2,$3,$4) ON CONFLICT DO NOTHING")
        .bind(identity.id).bind(&name).bind(username).bind(language).execute(&mut *tx).await.map_err(|_|AuthError::Database)?.rows_affected()>0;
    let active: bool = sqlx::query_scalar(
        "SELECT active AND NOT is_virtual FROM mafia.profiles WHERE telegram_id=$1 FOR NO KEY UPDATE",
    )
    .bind(identity.id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| AuthError::Database)?;
    if !active {
        return Err(AuthError::Blocked);
    }
    sqlx::query("UPDATE mafia.profiles SET telegram_username=$2,display_name=CASE WHEN custom_name THEN display_name ELSE $3 END WHERE telegram_id=$1")
        .bind(identity.id).bind(username).bind(&name).execute(&mut *tx).await.map_err(|_|AuthError::Database)?;
    if inserted && let Some(referrer) = referrer {
        sqlx::query("UPDATE mafia.profiles SET referrer_id=$2 WHERE telegram_id=$1 AND EXISTS(SELECT 1 FROM mafia.profiles WHERE telegram_id=$2 AND active)")
            .bind(identity.id).bind(referrer).execute(&mut *tx).await.map_err(|_|AuthError::Database)?;
    }
    for currency in ["sc", "diamond"] {
        sqlx::query("INSERT INTO mafia.accounts(account_key,owner,currency) VALUES ($1,$2,$3) ON CONFLICT DO NOTHING")
            .bind(format!("u:{}:{currency}",identity.id)).bind(identity.id).bind(currency).execute(&mut *tx).await.map_err(|_|AuthError::Database)?;
    }
    if inserted {
        let referrer: Option<i64> =
            sqlx::query_scalar("SELECT referrer_id FROM mafia.profiles WHERE telegram_id=$1")
                .bind(identity.id)
                .fetch_one(&mut *tx)
                .await
                .map_err(|_| AuthError::Database)?;
        if let Some(referrer) = referrer {
            crate::league::referral_joined(&mut tx, referrer, identity.id)
                .await
                .map_err(|_| AuthError::Database)?;
        }
    }
    let token = random_token();
    sqlx::query("INSERT INTO mafia.sessions(token_hash,owner,expires_at) VALUES ($1,$2,$3)")
        .bind(token_hash(&token))
        .bind(identity.id)
        .bind(unix_now() + 3600)
        .execute(&mut *tx)
        .await
        .map_err(|_| AuthError::Database)?;
    sqlx::query("DELETE FROM mafia.sessions WHERE owner=$1 AND expires_at<$2")
        .bind(identity.id)
        .bind(unix_now())
        .execute(&mut *tx)
        .await
        .map_err(|_| AuthError::Database)?;
    tx.commit().await.map_err(|_| AuthError::Database)?;
    Ok(token)
}

pub async fn actor(pool: &PgPool, token: &str) -> Result<i64, AuthError> {
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AuthError::Invalid);
    }
    sqlx::query("SELECT s.owner FROM mafia.sessions s JOIN mafia.profiles p ON p.telegram_id=s.owner WHERE s.token_hash=$1 AND s.expires_at>$2 AND p.active AND NOT p.is_virtual")
        .bind(token_hash(token)).bind(unix_now()).fetch_optional(pool).await.map_err(|_|AuthError::Database)?
        .and_then(|row|row.try_get("owner").ok()).ok_or(AuthError::Invalid)
}

#[cfg(test)]
pub(crate) fn owned_fixture(identity: serde_json::Value, date: i64, token: &str) -> String {
    let mut fields = BTreeMap::from([
        ("auth_date".to_string(), date.to_string()),
        ("user".to_string(), identity.to_string()),
    ]);
    let check = fields
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut secret = <HmacSha256 as KeyInit>::new_from_slice(b"WebAppData").unwrap();
    secret.update(token.as_bytes());
    let mut mac = <HmacSha256 as KeyInit>::new_from_slice(&secret.finalize().into_bytes()).unwrap();
    mac.update(check.as_bytes());
    fields.insert("hash".into(), hex::encode(mac.finalize().into_bytes()));
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(fields)
        .finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn accepts_owned_telegram_fixture_and_rejects_invalid_inputs() {
        let token = "123456:owned-fixture-only";
        let raw = owned_fixture(json!({"id":44,"first_name":"Ali"}), 1000, token);
        assert_eq!(verify_init_data(&raw, Some(token), 1000).unwrap().0.id, 44);
        for (value, now) in [
            (&raw, 1400),
            (&raw, 900),
            (&(raw.clone() + "&auth_date=1000"), 1000),
            (&(raw.clone() + "x"), 1000),
        ] {
            assert!(verify_init_data(value, Some(token), now).is_err());
        }
        assert!(matches!(
            verify_init_data(&raw, None, 1000),
            Err(AuthError::Disabled)
        ));
        let bot = owned_fixture(
            json!({"id":44,"first_name":"Bot","is_bot":true}),
            1000,
            token,
        );
        assert!(verify_init_data(&bot, Some(token), 1000).is_err());
    }
}
