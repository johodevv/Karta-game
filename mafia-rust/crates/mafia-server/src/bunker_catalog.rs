//! Configurable, versioned source data. An absent original deck is never replaced
//! with invented production facts. The owner can import the captured catalog.
use crate::{economy::EconomyError, rooms::Random};
use mafia_core::{
    bunker::{Card, Gender, Mission, Packet, Scenario as PublicScenario},
    city::Chance,
};
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profession {
    pub code: String,
    pub name: String,
    pub task: String,
    #[serde(default)]
    pub ability: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardType {
    pub code: String,
    pub label: String,
    pub values: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub title: String,
    pub hint: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub tasks: BTreeMap<String, Task>,
}
pub struct Assignment {
    pub packets: BTreeMap<i64, Packet>,
    pub missions: Vec<Mission>,
    pub scenario: Option<PublicScenario>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub revision: String,
    pub source_note: String,
    #[serde(default)]
    pub scenarios: Vec<Scenario>,
    pub professions: Vec<Profession>,
    pub cards: Vec<CardType>,
    pub min_age: u16,
    pub max_age: u16,
    #[serde(default)]
    pub age_values: Vec<u16>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub reveal_seconds: u32,
    #[serde(default = "default_discussion_seconds")]
    pub discussion_seconds: u32,
    pub vote_seconds: u32,
    #[serde(default = "default_revote_seconds")]
    pub revote_seconds: u32,
    pub catalog: Option<Catalog>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            reveal_seconds: 35,
            discussion_seconds: 45,
            vote_seconds: 35,
            revote_seconds: 20,
            catalog: None,
        }
    }
}
fn code(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
}
impl Catalog {
    pub fn valid(&self) -> bool {
        text(&self.revision, 64)
            && text(&self.source_note, 1000)
            && self.scenarios.len() <= 100
            && self.scenarios.iter().all(|s| {
                text(&s.title, 64)
                    && text(&s.description, 1000)
                    && s.tasks.iter().all(|(code, t)| {
                        self.professions.iter().any(|p| p.code == *code)
                            && text(&t.title, 500)
                            && text(&t.hint, 500)
                    })
            })
            && (4..=200).contains(&self.professions.len())
            && self.professions.iter().all(|p| {
                code(&p.code)
                    && text(&p.name, 200)
                    && text(&p.task, 500)
                    && p.ability.as_ref().is_none_or(|v| text(v, 200))
                    && p.hint.as_ref().is_none_or(|v| text(v, 500))
            })
            && self
                .professions
                .iter()
                .map(|p| &p.code)
                .collect::<BTreeSet<_>>()
                .len()
                == self.professions.len()
            && self.min_age >= 1
            && self.max_age <= 120
            && self.min_age <= self.max_age
            && self.age_values.len() <= 120
            && self.age_values.iter().all(|n| (1..=120).contains(n))
            && self.cards.len()
                <= if self.professions.iter().any(|p| p.ability.is_some()) {
                    12
                } else {
                    13
                }
            && self.cards.iter().all(|c| {
                code(&c.code)
                    && !["profession", "ability", "age", "gender"].contains(&c.code.as_str())
                    && text(&c.label, 64)
                    && (1..=100).contains(&c.values.len())
                    && c.values.iter().all(|v| text(v, 200))
            })
            && self
                .cards
                .iter()
                .map(|c| &c.code)
                .collect::<BTreeSet<_>>()
                .len()
                == self.cards.len()
    }
    pub fn assign(&self, ids: &[i64]) -> Result<Assignment, EconomyError> {
        if !self.valid() || ids.len() > self.professions.len() || ids.len() < 4 {
            return Err(EconomyError::Invalid);
        }
        let mut professions = self.professions.clone();
        let mut rng = Random;
        let scenario = if self.scenarios.is_empty() {
            None
        } else {
            Some(&self.scenarios[rng.pick(self.scenarios.len() as u32) as usize])
        };
        for i in (1..professions.len()).rev() {
            let j = rng.pick((i + 1) as u32) as usize;
            professions.swap(i, j);
        }
        let flip = rng.pick(2) as usize;
        let mut packets = BTreeMap::new();
        let mut missions = Vec::new();
        for (i, (&id, p)) in ids.iter().zip(professions).enumerate() {
            let gender = if (i + flip) % 2 == 0 {
                Gender::Woman
            } else {
                Gender::Man
            };
            let age = if self.age_values.is_empty() {
                self.min_age + rng.pick(u32::from(self.max_age - self.min_age) + 1) as u16
            } else {
                self.age_values[rng.pick(self.age_values.len() as u32) as usize]
            };
            let mut cards = vec![Card {
                code: "profession".into(),
                label: "Kasb".into(),
                value: p.name,
            }];
            if let Some(ability) = p.ability {
                cards.push(Card {
                    code: "ability".into(),
                    label: "Vakolat".into(),
                    value: ability,
                });
            }
            for c in &self.cards {
                cards.push(Card {
                    code: c.code.clone(),
                    label: c.label.clone(),
                    value: c.values[rng.pick(c.values.len() as u32) as usize].clone(),
                });
            }
            cards.push(Card {
                code: "age".into(),
                label: "Yosh".into(),
                value: age.to_string(),
            });
            cards.push(Card {
                code: "gender".into(),
                label: "Jins".into(),
                value: if gender == Gender::Woman {
                    "Ayol"
                } else {
                    "Erkak"
                }
                .into(),
            });
            packets.insert(id, Packet { gender, cards });
            let task = scenario.and_then(|s| s.tasks.get(&p.code));
            missions.push(Mission {
                code: p.code,
                title: task.map_or(p.task, |t| t.title.clone()),
                hint: task.map(|t| t.hint.clone()).or(p.hint),
                specialist: id,
            });
        }
        for i in (1..missions.len()).rev() {
            let j = rng.pick((i + 1) as u32) as usize;
            missions.swap(i, j);
        }
        Ok(Assignment {
            packets,
            missions,
            scenario: scenario.map(|s| PublicScenario {
                title: s.title.clone(),
                description: s.description.clone(),
            }),
        })
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        [
            self.reveal_seconds,
            self.discussion_seconds,
            self.vote_seconds,
            self.revote_seconds,
        ]
        .iter()
        .all(|n| (10..=600).contains(n))
            && self.catalog.as_ref().is_none_or(Catalog::valid)
            && (!self.enabled || self.catalog.is_some())
    }
}
fn default_discussion_seconds() -> u32 {
    45
}
pub async fn read(tx: &mut Transaction<'_, Postgres>) -> Result<Settings, EconomyError> {
    let value: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT value FROM mafia.app_settings WHERE key='bunker'")
            .fetch_optional(&mut **tx)
            .await?;
    value
        .map(|v| serde_json::from_value(v).map_err(|_| EconomyError::Invalid))
        .unwrap_or_else(|| {
            observed_catalog().map(|catalog| Settings {
                enabled: true,
                catalog: Some(catalog),
                ..Settings::default()
            })
        })
}

pub fn observed_catalog() -> Result<Catalog, EconomyError> {
    let catalog: Catalog = serde_json::from_str(include_str!(
        "../../../docs/mafia-reference/bunker_catalog_observed.json"
    ))
    .map_err(|_| EconomyError::Invalid)?;
    if !catalog.valid() {
        return Err(EconomyError::Invalid);
    }
    Ok(catalog)
}

fn default_revote_seconds() -> u32 {
    20
}
