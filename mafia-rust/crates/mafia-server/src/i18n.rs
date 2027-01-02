//! Shared reviewed locale data. Only controlled UI strings are translated.
//! Player names, IDs, game state, prices and callback codes remain unchanged.
use mafia_core::catalog::{Catalog, RoleReference};
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use std::sync::OnceLock;

fn messages() -> Option<&'static Value> {
    static DATA: OnceLock<Option<Value>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../web/locales/strings.json")).ok()
    })
    .as_ref()
}
fn roles() -> Option<&'static Value> {
    static DATA: OnceLock<Option<Value>> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../../web/locales/roles.json")).ok())
        .as_ref()
}
pub fn supported(language: &str) -> bool {
    matches!(language, "uz" | "ru" | "en")
}
pub fn text(language: &str, source: &str) -> String {
    if language == "uz" || !supported(language) {
        return source.into();
    }
    messages()
        .and_then(|data| data.get(source))
        .and_then(|entry| entry.get(language))
        .and_then(Value::as_str)
        .unwrap_or(source)
        .into()
}
pub async fn language(pool: &PgPool, owner: i64) -> Result<String, sqlx::Error> {
    let value: Option<String> =
        sqlx::query_scalar("SELECT language_code FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_optional(pool)
            .await?;
    Ok(value
        .filter(|value| supported(value))
        .unwrap_or_else(|| "uz".into()))
}
pub async fn language_in(
    tx: &mut Transaction<'_, Postgres>,
    owner: i64,
) -> Result<String, sqlx::Error> {
    let value: Option<String> =
        sqlx::query_scalar("SELECT language_code FROM mafia.profiles WHERE telegram_id=$1")
            .bind(owner)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(value
        .filter(|value| supported(value))
        .unwrap_or_else(|| "uz".into()))
}
/// One pass over the trusted template: inserted player data is never reparsed.
pub fn format(language: &str, source: &str, values: &[(&str, &str)]) -> String {
    let template = text(language, source);
    let mut rest = template.as_str();
    let mut output = String::with_capacity(template.len());
    while let Some(start) = rest.find('{') {
        output.push_str(&rest[..start]);
        let Some(end) = rest[start + 1..].find('}') else {
            output.push_str(&rest[start..]);
            return output;
        };
        let end = start + 1 + end;
        let key = &rest[start + 1..end];
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) {
            output.push_str(value);
        } else {
            output.push_str(&rest[start..=end]);
        }
        rest = &rest[end + 1..];
    }
    output.push_str(rest);
    output
}
fn role_translation(language: &str, role: &RoleReference, field: &str) -> Option<&'static str> {
    if language == "uz" || !supported(language) {
        return None;
    }
    let entry = roles()?.get(&role.code)?;
    if entry["source"]["name"] != role.name
        || entry["source"]["text"] != role.card_text
        || entry["source"]["summary"] != role.observed_summary
    {
        return None;
    }
    entry.get(language)?.get(field)?.as_str()
}
pub fn role_name(language: &str, catalog: &Catalog, code: &str) -> String {
    catalog
        .role(code)
        .map(|role| {
            role_translation(language, role, "name")
                .unwrap_or(&role.name)
                .to_string()
        })
        .unwrap_or_else(|| code.into())
}
pub fn role_text(language: &str, role: &RoleReference) -> String {
    role_translation(language, role, "text")
        .unwrap_or(if role.card_text.is_empty() {
            &role.observed_summary
        } else {
            &role.card_text
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reviewed_locales_cover_roles_without_changing_user_values() {
        let catalog = Catalog::load().unwrap();
        let data = messages().unwrap().as_object().unwrap();
        assert!(data.len() > 500);
        for language in ["ru", "en"] {
            for role in &catalog.roles {
                assert!(role_translation(language, role, "name").is_some());
                assert!(role_translation(language, role, "text").is_some());
                assert_ne!(role_text(language, role), role.card_text);
            }
        }
        assert_eq!(text("ru", "Profil"), "Профиль");
        assert_eq!(text("en", "Profil"), "Profile");
        assert_eq!(text("invalid", "Profil"), "Profil");
        assert_eq!(
            format("en", "{name} / {id}", &[("name", "{id}"), ("id", "123")]),
            "{id} / 123"
        );
    }
}
