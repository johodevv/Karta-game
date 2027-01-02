use crate::economy::EconomyError;
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Social {
    pub league_enabled: bool,
    pub couples_enabled: bool,
    pub families_enabled: bool,
    pub family_capacity: i64,
    pub season_days: i64,
    pub couple_free_searches: i32,
    pub couple_search_diamonds: i64,
    pub couple_request_hours: i64,
    pub referral_sc: i64,
    pub weekly_rewards: Vec<i64>,
}
impl Default for Social {
    fn default() -> Self {
        Self {
            league_enabled: true,
            couples_enabled: true,
            families_enabled: true,
            family_capacity: 30,
            season_days: 30,
            couple_free_searches: 3,
            couple_search_diamonds: 1,
            couple_request_hours: 24,
            referral_sc: 25,
            weekly_rewards: vec![150, 100, 75, 25, 25, 25, 25, 25, 25, 25],
        }
    }
}
impl Social {
    pub fn valid(&self) -> bool {
        (2..=100).contains(&self.family_capacity)
            && (1..=365).contains(&self.season_days)
            && (0..=100).contains(&self.couple_free_searches)
            && (0..=100).contains(&self.couple_search_diamonds)
            && (1..=168).contains(&self.couple_request_hours)
            && (0..=100000).contains(&self.referral_sc)
            && self.weekly_rewards.len() == 10
            && self.weekly_rewards.iter().all(|v| (0..=100000).contains(v))
    }
}
pub async fn social(tx: &mut Transaction<'_, Postgres>) -> Result<Social, EconomyError> {
    let v: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT value FROM mafia.app_settings WHERE key='social'")
            .fetch_optional(&mut **tx)
            .await?;
    v.map(|v| serde_json::from_value(v).map_err(|_| EconomyError::Invalid))
        .unwrap_or_else(|| Ok(Social::default()))
}
