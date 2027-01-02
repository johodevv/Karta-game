use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const REFERENCE: &str = include_str!("../../../docs/mafia-reference/catalog.json");

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Mafia,
    Civilian,
    Neutral,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoleReference {
    pub code: String,
    pub name: String,
    pub shop_category: Category,
    pub telegram_category: Category,
    pub minimum_players: Option<u16>,
    pub price_diamonds: Option<u16>,
    pub observed_summary: String,
    #[serde(default)]
    pub card_text: String,
    #[serde(default)]
    pub card_verified: bool,
    pub mechanics_verified: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Catalog {
    pub source: String,
    pub observed_date: String,
    pub description_scope: String,
    pub roles: Vec<RoleReference>,
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("reference JSON is invalid")]
    Json(#[from] serde_json::Error),
    #[error("reference must contain 34 unique nonempty role codes")]
    InvalidRoles,
}

impl Catalog {
    pub fn load() -> Result<Self, CatalogError> {
        let value: Self = serde_json::from_str(REFERENCE)?;
        let codes: HashSet<_> = value.roles.iter().map(|r| r.code.as_str()).collect();
        if value.roles.len() != 34 || codes.len() != 34 || codes.contains("") {
            return Err(CatalogError::InvalidRoles);
        }
        Ok(value)
    }

    pub fn role(&self, code: &str) -> Option<&RoleReference> {
        self.roles.iter().find(|r| r.code == code)
    }
}

/// Rows match the reference Telegram menu. Labels and brand remain independent.
pub const MAIN_MENU: &[&[(&str, &str)]] = &[
    &[("🌐 Shaxsiy kabinet", "cabinet")],
    &[("🪙 Sales Coin · O‘tkazma", "transfer")],
    &[("👤 Profilim", "profile"), ("🛒 Do‘kon", "shop")],
    &[
        ("🏅 Yutuqlarim", "achievements"),
        ("🤝 Taklif qilish", "invite"),
    ],
    &[("🎮 Guruhga qo‘shish", "add_group")],
    &[("🎭 Rollar", "roles"), ("🏠 Bunker", "bunker")],
    &[("📘 Qo‘llanma", "help"), ("✍️ Ismni sozlash", "rename")],
    &[("🌍 Til / Language", "language")],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_observed_prices_and_category_disagreements() {
        let c = Catalog::load().expect("owned reference must parse");
        assert_eq!(c.roles.len(), 34);
        let don = c.role("don").expect("Don");
        assert_eq!(don.price_diamonds, Some(5));
        assert_eq!(don.minimum_players, Some(7));
        let wolf = c.role("werewolf").expect("Bo‘ri odam");
        assert_eq!(wolf.telegram_category, Category::Civilian);
        assert_eq!(wolf.shop_category, Category::Neutral);
        let president = c.role("president").expect("Rais");
        assert_eq!(president.telegram_category, Category::Neutral);
        assert_eq!(president.shop_category, Category::Civilian);
        assert!(c.roles.iter().all(|r| !r.mechanics_verified));
        assert!(c.role("not-a-role").is_none());
    }
}
