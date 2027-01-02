use crate::rooms::Error;
use mafia_core::{bunker, city};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Lobby,
    Night,
    Discussion,
    Vote,
    Retaliation,
    Reveal,
    Revote,
    Finished,
    Cancelled,
}
enum Inner {
    Mafia(city::Game),
    Bunker(bunker::Game),
}
pub struct Game {
    inner: Inner,
    pub phase: Phase,
    pub revision: u64,
    pub deadline: Option<i64>,
}
pub struct Participant {
    pub id: i64,
    pub alive: bool,
    pub initial_role: Option<city::Role>,
    pub role_queue: Vec<city::Role>,
}
impl Game {
    fn wrap(inner: Inner) -> Self {
        let mut g = Self {
            inner,
            phase: Phase::Lobby,
            revision: 0,
            deadline: None,
        };
        g.sync();
        g
    }
    fn sync(&mut self) {
        match &self.inner {
            Inner::Mafia(g) => {
                self.revision = g.revision;
                self.deadline = g.deadline;
                self.phase = match g.phase {
                    city::Phase::Lobby => Phase::Lobby,
                    city::Phase::Night => Phase::Night,
                    city::Phase::Discussion => Phase::Discussion,
                    city::Phase::Vote => Phase::Vote,
                    city::Phase::Retaliation => Phase::Retaliation,
                    city::Phase::Finished => Phase::Finished,
                    city::Phase::Cancelled => Phase::Cancelled,
                };
            }
            Inner::Bunker(g) => {
                self.revision = g.revision;
                self.deadline = g.deadline;
                self.phase = match g.phase {
                    bunker::Phase::Lobby => Phase::Lobby,
                    bunker::Phase::Reveal => Phase::Reveal,
                    bunker::Phase::Discussion => Phase::Discussion,
                    bunker::Phase::Vote => Phase::Vote,
                    bunker::Phase::Revote => Phase::Revote,
                    bunker::Phase::Finished => Phase::Finished,
                    bunker::Phase::Cancelled => Phase::Cancelled,
                };
            }
        }
    }
    pub fn mafia(rules: city::Rules) -> Result<Self, Error> {
        Ok(Self::wrap(Inner::Mafia(city::Game::lobby(rules)?)))
    }
    pub fn bunker(rules: bunker::Rules) -> Result<Self, Error> {
        Ok(Self::wrap(Inner::Bunker(bunker::Game::lobby(rules)?)))
    }
    pub fn mode(&self) -> &'static str {
        match self.inner {
            Inner::Mafia(_) => "mafia",
            Inner::Bunker(_) => "bunker",
        }
    }
    pub fn restore(mode: &str, value: Value) -> Result<Self, Error> {
        match mode {
            "mafia" => Ok(Self::wrap(Inner::Mafia(city::Game::restore(value)?))),
            "bunker" => Ok(Self::wrap(Inner::Bunker(bunker::Game::restore(value)?))),
            _ => Err(Error::Invalid),
        }
    }
    pub fn snapshot(&self) -> Result<Value, Error> {
        match &self.inner {
            Inner::Mafia(g) => Ok(g.snapshot()?),
            Inner::Bunker(g) => Ok(g.snapshot()?),
        }
    }
    pub fn view(&self, id: i64) -> Value {
        match &self.inner {
            Inner::Mafia(g) => g.view(id),
            Inner::Bunker(g) => g.view(id),
        }
    }
    pub fn players(&self) -> std::vec::IntoIter<Participant> {
        match &self.inner {
            Inner::Mafia(g) => g
                .players()
                .map(|p| Participant {
                    id: p.id,
                    alive: p.alive,
                    initial_role: Some(p.initial_role),
                    role_queue: p.role_queue.clone(),
                })
                .collect::<Vec<_>>(),
            Inner::Bunker(g) => g
                .players()
                .map(|p| Participant {
                    id: p.id,
                    alive: p.alive,
                    initial_role: None,
                    role_queue: vec![],
                })
                .collect(),
        }
        .into_iter()
    }
    pub fn player(&self, id: i64) -> Option<Participant> {
        self.players().find(|p| p.id == id)
    }
    pub fn join(&mut self, id: i64, name: String) -> Result<(), Error> {
        match &mut self.inner {
            Inner::Mafia(g) => g.join(id, name)?,
            Inner::Bunker(g) => g.join(id, name)?,
        };
        self.sync();
        Ok(())
    }
    pub fn hydrate(
        &mut self,
        id: i64,
        items: BTreeMap<String, i32>,
        queue: Vec<city::Role>,
        sc: i64,
        diamonds: i64,
    ) -> Result<(), Error> {
        match &mut self.inner {
            Inner::Mafia(g) => g.hydrate(id, items, queue, sc, diamonds)?,
            Inner::Bunker(g) => g.hydrate(id, items)?,
        };
        Ok(())
    }
    pub fn start(
        &mut self,
        roles: &BTreeMap<i64, city::Role>,
        now: i64,
        rng: &mut impl city::Chance,
    ) -> Result<city::Change, Error> {
        let c = match &mut self.inner {
            Inner::Mafia(g) => g.start(roles, now, rng)?,
            _ => return Err(Error::Invalid),
        };
        self.sync();
        Ok(c)
    }
    pub fn start_bunker(
        &mut self,
        packets: BTreeMap<i64, bunker::Packet>,
        missions: Vec<bunker::Mission>,
        scenario: Option<bunker::Scenario>,
        now: i64,
    ) -> Result<city::Change, Error> {
        let c = match &mut self.inner {
            Inner::Bunker(g) => {
                g.set_scenario(scenario)?;
                convert(g.start(packets, missions, now)?)
            }
            _ => return Err(Error::Invalid),
        };
        self.sync();
        Ok(c)
    }
    pub fn available_actions(&self, id: i64) -> Vec<&'static str> {
        match &self.inner {
            Inner::Mafia(g) => g.available_actions(id),
            Inner::Bunker(g) => {
                if g.player(id).is_some_and(|p| p.alive)
                    && matches!(self.phase, Phase::Vote | Phase::Revote)
                {
                    vec!["vote"]
                } else {
                    vec![]
                }
            }
        }
    }
    pub fn act(
        &mut self,
        id: i64,
        a: city::Action,
        revision: u64,
        now: i64,
        rng: &mut impl city::Chance,
    ) -> Result<city::Change, Error> {
        let c = match &mut self.inner {
            Inner::Mafia(g) => g.act(id, a, revision, now, rng)?,
            _ => return Err(Error::Invalid),
        };
        self.sync();
        Ok(c)
    }
    pub fn bunker_action(
        &mut self,
        id: i64,
        req: crate::rooms::Command,
        is_owner: bool,
        now: i64,
    ) -> Result<city::Change, Error> {
        let Inner::Bunker(g) = &mut self.inner else {
            return Err(Error::Invalid);
        };
        if req.cave.is_some() || req.item.is_some() {
            return Err(Error::Invalid);
        }
        let c = match req.action.as_str() {
            "start_vote" if is_owner && req.target.is_none() && req.card.is_none() => {
                convert(g.start_vote(req.revision, now)?)
            }
            "reveal" if req.target.is_none() => convert(g.reveal(
                id,
                req.card.as_deref().ok_or(Error::Invalid)?,
                req.revision,
                now,
            )?),
            "vote" if req.card.is_none() => {
                g.vote(id, req.target.ok_or(Error::Invalid)?, req.revision, now)?;
                city::Change::default()
            }
            _ => return Err(Error::Invalid),
        };
        self.sync();
        Ok(c)
    }
    pub fn tick(
        &mut self,
        now: i64,
        rng: &mut impl city::Chance,
    ) -> Result<Option<city::Change>, Error> {
        let c = match &mut self.inner {
            Inner::Mafia(g) => g.tick(now, rng)?,
            Inner::Bunker(g) => g.tick(now, rng)?.map(convert),
        };
        self.sync();
        Ok(c)
    }
    pub fn leave(
        &mut self,
        id: i64,
        now: i64,
        rng: &mut impl city::Chance,
    ) -> Result<city::Change, Error> {
        let c = match &mut self.inner {
            Inner::Mafia(g) => g.leave(id, now, rng)?,
            Inner::Bunker(g) => convert(g.leave(id)?),
        };
        self.sync();
        Ok(c)
    }
    pub fn cancel(&mut self) -> city::Change {
        let c = match &mut self.inner {
            Inner::Mafia(g) => g.cancel(),
            Inner::Bunker(g) => {
                g.cancel();
                city::Change {
                    events: vec![city::Event::Public {
                        text: "Bunker bekor qilindi.".into(),
                    }],
                    effects: vec![],
                }
            }
        };
        self.sync();
        c
    }
    pub fn winners(&self) -> Vec<i64> {
        match &self.inner {
            Inner::Mafia(g) => g.winners(),
            Inner::Bunker(g) => {
                if g.outcome == Some(bunker::Outcome::Survived) {
                    g.players().filter(|p| p.alive).map(|p| p.id).collect()
                } else {
                    vec![]
                }
            }
        }
    }
}
fn convert(c: bunker::Change) -> city::Change {
    city::Change {
        events: c
            .events
            .into_iter()
            .map(|text| city::Event::Public { text })
            .collect(),
        effects: c.effects,
    }
}
