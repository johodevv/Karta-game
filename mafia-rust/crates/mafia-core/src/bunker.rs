//! Bunker mechanics from the observed rules. Cards and mission plans are supplied
//! as versioned server data: the original full decks have not yet been observed.
//! No invented production deck is bundled or silently substituted.
use crate::city::{Chance, Effect, Id};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Woman,
    Man,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub code: String,
    pub label: String,
    pub value: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub gender: Gender,
    pub cards: Vec<Card>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    pub code: String,
    pub title: String,
    #[serde(default)]
    pub hint: Option<String>,
    pub specialist: Id,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub title: String,
    pub description: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Id,
    pub name: String,
    pub alive: bool,
    packet: Option<Packet>,
    revealed: BTreeSet<String>,
    protection_used: bool,
    inventory: BTreeMap<String, i32>,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Lobby,
    Reveal,
    Discussion,
    Vote,
    Revote,
    Finished,
    Cancelled,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Survived,
    Lost,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rules {
    pub max_players: usize,
    pub reveal_seconds: u32,
    #[serde(default = "default_discussion_seconds")]
    pub discussion_seconds: u32,
    pub vote_seconds: u32,
    #[serde(default = "default_revote_seconds")]
    pub revote_seconds: u32,
}
fn default_discussion_seconds() -> u32 {
    45
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            max_players: 17,
            reveal_seconds: 35,
            discussion_seconds: 45,
            vote_seconds: 35,
            revote_seconds: 20,
        }
    }
}
impl Rules {
    fn valid(&self) -> bool {
        (4..=25).contains(&self.max_players)
            && [
                self.reveal_seconds,
                self.discussion_seconds,
                self.vote_seconds,
                self.revote_seconds,
            ]
            .iter()
            .all(|n| (1..=600).contains(n))
    }
}
#[derive(Debug, Clone, Default)]
pub struct Change {
    pub events: Vec<String>,
    pub effects: Vec<Effect>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    version: u16,
    pub revision: u64,
    pub phase: Phase,
    pub round: usize,
    pub deadline: Option<i64>,
    pub outcome: Option<Outcome>,
    #[serde(default)]
    scenario: Option<Scenario>,
    rules: Rules,
    players: BTreeMap<Id, Player>,
    shelter: usize,
    missions: Vec<Mission>,
    revealed_this_round: BTreeSet<Id>,
    votes: BTreeMap<Id, Id>,
    candidates: BTreeSet<Id>,
    room_protection_used: bool,
    events: Vec<String>,
}
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Bunker tarkibi, kartalar yoki vazifalar yaroqsiz.")]
    Setup,
    #[error("Bosqich o‘zgargan yoki vaqt tugagan.")]
    Phase,
    #[error("Bu harakat yoki nishon mumkin emas.")]
    Action,
    #[error("Bunker holati yaroqsiz.")]
    Snapshot,
}
impl Game {
    pub fn set_scenario(&mut self, scenario: Option<Scenario>) -> Result<(), Error> {
        if self.phase != Phase::Lobby
            || scenario.as_ref().is_some_and(|s| {
                s.title.trim().is_empty()
                    || s.title.chars().count() > 64
                    || s.description.trim().is_empty()
                    || s.description.chars().count() > 1000
            })
        {
            return Err(Error::Setup);
        }
        self.scenario = scenario;
        Ok(())
    }
    pub fn players(&self) -> impl Iterator<Item = &Player> {
        self.players.values()
    }
    pub fn player(&self, id: Id) -> Option<&Player> {
        self.players.get(&id)
    }
    pub fn lobby(rules: Rules) -> Result<Self, Error> {
        if !rules.valid() {
            return Err(Error::Setup);
        }
        Ok(Self {
            version: 1,
            revision: 0,
            phase: Phase::Lobby,
            round: 0,
            deadline: None,
            outcome: None,
            scenario: None,
            rules,
            players: BTreeMap::new(),
            shelter: 0,
            missions: vec![],
            revealed_this_round: BTreeSet::new(),
            votes: BTreeMap::new(),
            candidates: BTreeSet::new(),
            room_protection_used: false,
            events: vec![],
        })
    }
    pub fn join(&mut self, id: Id, name: String) -> Result<(), Error> {
        if self.phase != Phase::Lobby
            || id <= 0
            || (!self.players.contains_key(&id) && self.players.len() >= self.rules.max_players)
        {
            return Err(Error::Setup);
        }
        self.players.entry(id).or_insert(Player {
            id,
            name,
            alive: true,
            packet: None,
            revealed: BTreeSet::new(),
            protection_used: false,
            inventory: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn hydrate(&mut self, id: Id, inventory: BTreeMap<String, i32>) -> Result<(), Error> {
        if inventory.values().any(|q| *q < 0) {
            return Err(Error::Setup);
        }
        self.players.get_mut(&id).ok_or(Error::Action)?.inventory = inventory;
        Ok(())
    }
    /// This is a trusted server setup API, not a client-provided role assignment.
    pub fn start(
        &mut self,
        packets: BTreeMap<Id, Packet>,
        missions: Vec<Mission>,
        now: i64,
    ) -> Result<Change, Error> {
        if self.phase != Phase::Lobby
            || self.players.len() < 4
            || packets.len() != self.players.len()
            || packets.keys().any(|id| !self.players.contains_key(id))
        {
            return Err(Error::Setup);
        }
        let shelter = self.players.len().div_ceil(2);
        if missions.len() < self.players.len() - shelter
            || missions.iter().any(|m| {
                !self.players.contains_key(&m.specialist)
                    || m.code.is_empty()
                    || m.title.len() > 1000
                    || m.hint
                        .as_ref()
                        .is_some_and(|h| h.len() > 1000 || h.trim().is_empty())
            })
        {
            return Err(Error::Setup);
        }
        for packet in packets.values() {
            let unique = packet
                .cards
                .iter()
                .map(|c| c.code.as_str())
                .collect::<BTreeSet<_>>();
            if packet.cards.len() < 3
                || packet.cards.len() > 16
                || unique.len() != packet.cards.len()
                || !["profession", "age", "gender"]
                    .iter()
                    .all(|c| unique.contains(c))
                || packet.cards.iter().any(|c| {
                    c.code.is_empty()
                        || c.code.len() > 32
                        || !c.code.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
                        || c.label.chars().count() > 64
                        || c.value.chars().count() > 200
                })
            {
                return Err(Error::Setup);
            }
        }
        for (id, packet) in packets {
            let p = self.players.get_mut(&id).ok_or(Error::Setup)?;
            p.packet = Some(packet);
            p.revealed.insert("profession".into());
        }
        self.shelter = shelter;
        self.missions = missions;
        self.round = 1;
        let mut c = Change::default();
        if !self.check_loss(&mut c) {
            self.enter_reveal(now, &mut c);
        }
        self.remember(&c);
        Ok(c)
    }
    fn remember(&mut self, c: &Change) {
        self.events.extend(c.events.iter().cloned());
        if self.events.len() > 200 {
            self.events.drain(..self.events.len() - 200);
        }
    }
    fn alive(&self, id: Id) -> bool {
        self.players.get(&id).is_some_and(|p| p.alive)
    }
    fn enter(&mut self, phase: Phase, now: i64, seconds: u32) {
        self.phase = phase;
        self.revision += 1;
        self.deadline = Some(now.saturating_add(i64::from(seconds)));
        self.votes.clear();
    }
    fn enter_reveal(&mut self, now: i64, c: &mut Change) {
        self.enter(Phase::Reveal, now, self.rules.reveal_seconds);
        self.room_protection_used = false;
        self.revealed_this_round.clear();
        self.candidates.clear();
        for p in self.players.values().filter(|p| p.alive) {
            if p.packet
                .as_ref()
                .is_some_and(|d| d.cards.iter().all(|card| p.revealed.contains(&card.code)))
            {
                self.revealed_this_round.insert(p.id);
            }
        }
        if let Some(m) = self.missions.get(self.round - 1)
            && let Some(hint) = &m.hint
        {
            c.events
                .push(format!("{}-kun ishorasi: {}", self.round, hint));
        }
        c.events
            .push("Har kim bitta yashirin kartasini ochadi.".into());
    }
    fn enter_vote(&mut self, now: i64, phase: Phase, c: &mut Change) {
        self.enter(
            phase,
            now,
            if phase == Phase::Revote {
                self.rules.revote_seconds
            } else {
                self.rules.vote_seconds
            },
        );
        c.events.push(
            if phase == Phase::Revote {
                "Qayta yashirin ovoz berish."
            } else {
                "Yashirin ovoz berish boshlandi."
            }
            .into(),
        );
    }
    fn enter_discussion(&mut self, now: i64, c: &mut Change) {
        self.enter(Phase::Discussion, now, self.rules.discussion_seconds);
        c.events
            .push("Muhokama boshlandi. Ochiq kartalar va ishorani muhokama qiling.".into());
    }
    /// Authorization to skip discussion belongs to the trusted room owner layer.
    pub fn start_vote(&mut self, revision: u64, now: i64) -> Result<Change, Error> {
        if self.phase != Phase::Discussion
            || self.revision != revision
            || self.deadline.is_none_or(|d| now >= d)
        {
            return Err(Error::Phase);
        }
        let mut c = Change::default();
        self.enter_vote(now, Phase::Vote, &mut c);
        self.remember(&c);
        Ok(c)
    }
    fn valid_action(&self, id: Id, revision: u64, now: i64) -> Result<(), Error> {
        if self.revision != revision || self.deadline.is_none_or(|d| now >= d) {
            return Err(Error::Phase);
        }
        if !self.alive(id) {
            return Err(Error::Action);
        }
        Ok(())
    }
    pub fn reveal(&mut self, id: Id, code: &str, revision: u64, now: i64) -> Result<Change, Error> {
        self.valid_action(id, revision, now)?;
        if self.phase != Phase::Reveal || self.revealed_this_round.contains(&id) {
            return Err(Error::Phase);
        }
        let p = self.players.get_mut(&id).ok_or(Error::Action)?;
        let card = p
            .packet
            .as_ref()
            .and_then(|d| d.cards.iter().find(|c| c.code == code))
            .ok_or(Error::Action)?;
        if p.revealed.contains(code) {
            return Err(Error::Action);
        }
        let mut c = Change {
            events: vec![format!("{}: {} — {}", p.name, card.label, card.value)],
            effects: vec![],
        };
        p.revealed.insert(code.into());
        self.revealed_this_round.insert(id);
        if self
            .players
            .values()
            .filter(|p| p.alive)
            .all(|p| self.revealed_this_round.contains(&p.id))
        {
            self.enter_discussion(now, &mut c);
        }
        self.remember(&c);
        Ok(c)
    }
    pub fn vote(&mut self, id: Id, target: Id, revision: u64, now: i64) -> Result<(), Error> {
        self.valid_action(id, revision, now)?;
        if !matches!(self.phase, Phase::Vote | Phase::Revote)
            || id == target
            || !self.alive(target)
            || (!self.candidates.is_empty() && !self.candidates.contains(&target))
        {
            return Err(Error::Action);
        }
        self.votes.insert(id, target);
        Ok(())
    }
    fn finish(&mut self, outcome: Outcome, c: &mut Change, reason: &str) {
        self.phase = Phase::Finished;
        self.outcome = Some(outcome);
        self.deadline = None;
        self.revision += 1;
        self.votes.clear();
        self.candidates.clear();
        c.events.push(reason.into());
    }
    fn check_loss(&mut self, c: &mut Change) -> bool {
        let living = self
            .players
            .values()
            .filter(|p| p.alive)
            .collect::<Vec<_>>();
        let woman = living
            .iter()
            .any(|p| p.packet.as_ref().is_some_and(|p| p.gender == Gender::Woman));
        let man = living
            .iter()
            .any(|p| p.packet.as_ref().is_some_and(|p| p.gender == Gender::Man));
        if !woman || !man {
            self.finish(
                Outcome::Lost,
                c,
                "Bir jins vakillari qolmadi. Guruh mag‘lub bo‘ldi.",
            );
            return true;
        }
        if self
            .missions
            .get(self.round.saturating_sub(1))
            .is_some_and(|m| !self.alive(m.specialist))
        {
            self.finish(
                Outcome::Lost,
                c,
                "Vazifani bajara oladigan mutaxassis chiqarildi. Guruh mag‘lub bo‘ldi.",
            );
            return true;
        }
        false
    }
    fn eliminate(
        &mut self,
        target: Id,
        lottery: bool,
        now: i64,
        rng: &mut impl Chance,
        c: &mut Change,
    ) -> Result<(), Error> {
        let critical = self
            .missions
            .get(self.round - 1)
            .is_some_and(|m| m.specialist == target);
        let p = self.players.get_mut(&target).ok_or(Error::Action)?;
        if !p.protection_used && !self.room_protection_used {
            let candidates = [
                ("bunker_lottery", 40, lottery),
                ("bunker_key", 70, critical),
                ("bunker_vote", 100, true),
            ];
            if let Some((code, _, _)) = candidates
                .into_iter()
                .filter(|(code, _, fits)| *fits && p.inventory.get(*code).copied().unwrap_or(0) > 0)
                .min_by_key(|(_, cost, _)| *cost)
            {
                if let Some(q) = p.inventory.get_mut(code) {
                    *q -= 1;
                }
                p.protection_used = true;
                self.room_protection_used = true;
                c.effects.push(Effect::Item {
                    owner: target,
                    code: code.into(),
                    delta: -1,
                });
                c.events
                    .push(format!("{} Bunker himoyasi bilan omon qoldi.", p.name));
                self.candidates = self
                    .players
                    .values()
                    .filter(|p| p.alive && p.id != target)
                    .map(|p| p.id)
                    .collect();
                self.enter_vote(now, Phase::Revote, c);
                return Ok(());
            }
        }
        p.alive = false;
        c.events.push(format!("{} Bunkerdan chiqarildi.", p.name));
        if self.check_loss(c) {
            return Ok(());
        }
        if let Some(m) = self.missions.get(self.round - 1) {
            c.events
                .push(format!("Tonggi vazifa bajarildi: {}", m.title));
        }
        if self.players.values().filter(|p| p.alive).count() <= self.shelter {
            self.finish(
                Outcome::Survived,
                c,
                "Yakuniy vazifa bajarildi. Bunker saqlanib qoldi!",
            );
            return Ok(());
        }
        self.round += 1;
        // A new morning task is chosen from surviving specialists. An already
        // removed, non-critical player cannot become tomorrow's impossible task.
        let available = self
            .missions
            .iter()
            .enumerate()
            .filter(|(_, m)| self.alive(m.specialist))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        if !available.is_empty() {
            let i = available[rng.pick(available.len() as u32) as usize % available.len()];
            self.missions.swap(self.round - 1, i);
        }
        if self.check_loss(c) {
            return Ok(());
        }
        self.enter_reveal(now, c);
        Ok(())
    }
    pub fn tick(&mut self, now: i64, rng: &mut impl Chance) -> Result<Option<Change>, Error> {
        if self.deadline.is_none_or(|d| now < d) {
            return Ok(None);
        }
        let mut c = Change::default();
        match self.phase {
            Phase::Reveal => {
                for p in self
                    .players
                    .values_mut()
                    .filter(|p| p.alive && !self.revealed_this_round.contains(&p.id))
                {
                    let choices = p
                        .packet
                        .as_ref()
                        .ok_or(Error::Snapshot)?
                        .cards
                        .iter()
                        .filter(|card| !p.revealed.contains(&card.code))
                        .collect::<Vec<_>>();
                    if !choices.is_empty() {
                        let card = choices[rng.pick(choices.len() as u32) as usize % choices.len()];
                        p.revealed.insert(card.code.clone());
                        c.events
                            .push(format!("{}: {} — {}", p.name, card.label, card.value));
                    }
                }
                self.enter_discussion(now, &mut c);
            }
            Phase::Discussion => self.enter_vote(now, Phase::Vote, &mut c),
            Phase::Vote | Phase::Revote => {
                let mut counts = BTreeMap::<Id, usize>::new();
                for (&id, &target) in &self.votes {
                    if self.alive(id) && self.alive(target) {
                        *counts.entry(target).or_default() += 1;
                    }
                }
                let max = counts.values().copied().max().unwrap_or(0);
                let tops = counts
                    .into_iter()
                    .filter(|(_, n)| *n == max)
                    .map(|(id, _)| id)
                    .collect::<Vec<_>>();
                if tops.is_empty() {
                    self.cancel();
                    c.events
                        .push("Hech kim ovoz bermadi. Bunker bekor qilindi.".into());
                } else if tops.len() > 1 && self.phase == Phase::Vote {
                    self.candidates = tops.into_iter().collect();
                    self.enter_vote(now, Phase::Revote, &mut c);
                } else {
                    let lottery = tops.len() > 1;
                    let target = tops[rng.pick(tops.len() as u32) as usize % tops.len()];
                    self.eliminate(target, lottery, now, rng, &mut c)?;
                }
            }
            Phase::Lobby | Phase::Finished | Phase::Cancelled => return Err(Error::Snapshot),
        }
        self.remember(&c);
        Ok(Some(c))
    }
    pub fn leave(&mut self, id: Id) -> Result<Change, Error> {
        if self.phase == Phase::Lobby {
            self.players.remove(&id).ok_or(Error::Action)?;
            return Ok(Change::default());
        }
        if !self.alive(id) || matches!(self.phase, Phase::Finished | Phase::Cancelled) {
            return Err(Error::Action);
        }
        self.players.get_mut(&id).ok_or(Error::Action)?.alive = false;
        self.votes
            .retain(|voter, target| *voter != id && *target != id);
        self.candidates.remove(&id);
        let mut c = Change {
            events: vec!["O‘yinchi Bunkerdan chiqdi.".into()],
            effects: vec![],
        };
        self.check_loss(&mut c);
        if !matches!(self.phase, Phase::Finished | Phase::Cancelled)
            && self.players.values().filter(|p| p.alive).count() <= self.shelter
        {
            self.finish(
                Outcome::Survived,
                &mut c,
                "Yakuniy vazifa bajarildi. Bunker saqlanib qoldi!",
            );
        }
        self.remember(&c);
        Ok(c)
    }
    pub fn cancel(&mut self) {
        if !matches!(self.phase, Phase::Finished | Phase::Cancelled) {
            self.phase = Phase::Cancelled;
            self.deadline = None;
            self.votes.clear();
            self.revision += 1;
        }
    }
    pub fn view(&self, viewer: Id) -> serde_json::Value {
        use serde_json::json;
        let ended = self.phase == Phase::Finished;
        let players=self.players.values().map(|p|json!({"id":p.id.to_string(),"name":p.name,"alive":p.alive,"cards":p.packet.as_ref().map(|d|d.cards.iter().filter(|card|ended||p.revealed.contains(&card.code)).collect::<Vec<_>>()).unwrap_or_default()})).collect::<Vec<_>>();
        let own = self.players.get(&viewer);
        let cards=own.and_then(|p|p.packet.as_ref().map(|d|d.cards.iter().map(|card|json!({"code":card.code,"label":card.label,"value":card.value,"revealed":p.revealed.contains(&card.code)})).collect::<Vec<_>>())).unwrap_or_default();
        json!({"scenario":self.scenario,"phase":self.phase,"round":self.round,"revision":self.revision,"deadline":self.deadline,"outcome":self.outcome,"players":players,"shelter":self.shelter,"own_cards":cards,"can_reveal":self.phase==Phase::Reveal&&self.alive(viewer)&&!self.revealed_this_round.contains(&viewer),"can_vote":matches!(self.phase,Phase::Vote|Phase::Revote)&&self.alive(viewer),"voted":self.votes.contains_key(&viewer),"candidates":self.candidates.iter().map(|id|id.to_string()).collect::<Vec<_>>(),"events":self.events})
    }
    pub fn snapshot(&self) -> Result<serde_json::Value, Error> {
        serde_json::to_value(self).map_err(|_| Error::Snapshot)
    }
    pub fn restore(value: serde_json::Value) -> Result<Self, Error> {
        let mut g: Self = serde_json::from_value(value).map_err(|_| Error::Snapshot)?;
        // Older terminal snapshots could retain candidates eliminated by the final lottery.
        // They no longer affect a finished game or any entitlement.
        if g.phase == Phase::Finished {
            g.candidates.clear();
        }
        if g.version != 1
            || !g.rules.valid()
            || g.players.len() > g.rules.max_players
            || g.players
                .iter()
                .any(|(id, p)| *id <= 0 || *id != p.id || p.inventory.values().any(|q| *q < 0))
            || matches!(g.phase, Phase::Lobby | Phase::Finished | Phase::Cancelled)
                != g.deadline.is_none()
            || (g.phase == Phase::Finished) != g.outcome.is_some()
            || (!matches!(g.phase, Phase::Lobby | Phase::Cancelled)
                && (g.round == 0
                    || g.missions.len() < g.round
                    || g.players.values().any(|p| p.packet.is_none())))
            || g.players.values().any(|p| {
                p.packet.as_ref().is_some_and(|packet| {
                    let codes = packet
                        .cards
                        .iter()
                        .map(|c| c.code.as_str())
                        .collect::<BTreeSet<_>>();
                    !(3..=16).contains(&packet.cards.len())
                        || codes.len() != packet.cards.len()
                        || !["profession", "age", "gender"]
                            .iter()
                            .all(|code| codes.contains(code))
                        || p.revealed.iter().any(|code| !codes.contains(code.as_str()))
                })
            })
            || g.votes
                .iter()
                .any(|(id, target)| id == target || !g.alive(*id) || !g.alive(*target))
            || g.candidates.iter().any(|id| !g.alive(*id))
            || g.missions
                .iter()
                .any(|m| !g.players.contains_key(&m.specialist))
        {
            return Err(Error::Snapshot);
        }
        Ok(g)
    }
}

fn default_revote_seconds() -> u32 {
    20
}

#[cfg(test)]
mod tests {
    use super::*;
    struct First;
    impl Chance for First {
        fn pick(&mut self, _: u32) -> u32 {
            0
        }
    }
    fn fixture() -> Game {
        let mut g = Game::lobby(Rules::default()).unwrap();
        let mut packets = BTreeMap::new();
        for id in 1..=4 {
            g.join(id, format!("Test{id}")).unwrap();
            let gender = if id % 2 == 0 {
                Gender::Woman
            } else {
                Gender::Man
            };
            packets.insert(
                id,
                Packet {
                    gender,
                    cards: vec![
                        Card {
                            code: "profession".into(),
                            label: "Kasb".into(),
                            value: format!("Fixture profession {id}"),
                        },
                        Card {
                            code: "age".into(),
                            label: "Yosh".into(),
                            value: (20 + id).to_string(),
                        },
                        Card {
                            code: "gender".into(),
                            label: "Jins".into(),
                            value: format!("{gender:?}"),
                        },
                        Card {
                            code: "health".into(),
                            label: "Sog‘liq".into(),
                            value: "Fixture healthy".into(),
                        },
                    ],
                },
            );
        }
        let missions = (1..=3)
            .map(|n| Mission {
                code: format!("fixture_{n}"),
                title: format!("Owned fixture task {n}"),
                hint: Some(format!("Owned fixture hint {n}")),
                specialist: 1,
            })
            .collect();
        g.start(packets, missions, 100).unwrap();
        g
    }
    fn tick(g: &mut Game) -> Change {
        g.tick(g.deadline.unwrap(), &mut First).unwrap().unwrap()
    }
    fn vote(g: &mut Game, id: Id, target: Id) {
        if g.phase == Phase::Discussion {
            tick(g);
        }
        g.vote(id, target, g.revision, g.deadline.unwrap() - 1)
            .unwrap();
    }

    #[test]
    fn private_cards_and_votes_are_not_visible_to_other_players() {
        let mut g = fixture();
        let v = g.view(2);
        assert_eq!(v["own_cards"].as_array().unwrap().len(), 4);
        for p in v["players"].as_array().unwrap() {
            assert_eq!(p["cards"].as_array().unwrap().len(), 1);
            assert_eq!(p["cards"][0]["code"], "profession");
        }
        assert_eq!(g.view(999)["own_cards"], serde_json::json!([]));
        tick(&mut g);
        tick(&mut g);
        let before = g.view(3);
        vote(&mut g, 2, 4);
        assert_eq!(g.view(3), before);
        assert_eq!(g.view(2)["voted"], true);
        assert!(g.view(2).get("votes").is_none());
    }
    #[test]
    fn one_reveal_per_day_and_automatic_timeout() {
        let mut g = fixture();
        g.reveal(2, "age", g.revision, 101).unwrap();
        assert!(g.reveal(2, "gender", g.revision, 101).is_err());
        assert!(g.reveal(3, "profession", g.revision, 101).is_err());
        tick(&mut g);
        assert_eq!(g.phase, Phase::Discussion);
        for p in g.players.values() {
            assert_eq!(p.revealed.len(), 2);
        }
    }
    #[test]
    fn all_cards_revealed_advances_to_full_discussion_then_vote_deadline() {
        let mut g = fixture();
        for id in 1..=4 {
            g.reveal(id, "age", g.revision, 101).unwrap();
        }
        assert_eq!(g.phase, Phase::Discussion);
        assert_eq!(g.deadline, Some(146));
        assert!(g.vote(2, 3, g.revision, 102).is_err());
        tick(&mut g);
        assert_eq!(g.phase, Phase::Vote);
        assert_eq!(g.deadline, Some(181));
        assert!(g.vote(2, 2, g.revision, 102).is_err());
        assert!(g.vote(2, 999, g.revision, 102).is_err());
        assert!(g.vote(2, 3, g.revision - 1, 102).is_err());
        assert!(g.vote(2, 3, g.revision, 181).is_err());
    }
    #[test]
    fn no_votes_cancels_without_awarding_survival() {
        let mut g = fixture();
        tick(&mut g);
        tick(&mut g);
        tick(&mut g);
        assert_eq!(g.phase, Phase::Cancelled);
        assert_eq!(g.outcome, None);
        assert_eq!(g.deadline, None);
        assert!(g.tick(9999, &mut First).unwrap().is_none());
    }
    #[test]
    fn tie_revotes_then_lottery_uses_cheapest_matching_protection_once() {
        let mut g = fixture();
        for id in [3, 4] {
            g.hydrate(
                id,
                BTreeMap::from([("bunker_lottery".into(), 1), ("bunker_vote".into(), 1)]),
            )
            .unwrap();
        }
        tick(&mut g);
        vote(&mut g, 1, 3);
        vote(&mut g, 2, 4);
        tick(&mut g);
        assert_eq!(g.phase, Phase::Revote);
        assert_eq!(g.candidates, BTreeSet::from([3, 4]));
        vote(&mut g, 1, 3);
        vote(&mut g, 2, 4);
        let c = tick(&mut g);
        assert_eq!(g.phase, Phase::Revote);
        assert!(g.alive(3));
        assert!(g.room_protection_used);
        assert!(
            c.effects
                .iter()
                .any(|e| matches!(e,Effect::Item{owner:3,code,delta:-1} if code=="bunker_lottery"))
        );
        assert_eq!(g.players[&3].inventory["bunker_vote"], 1);
        assert!(g.vote(1, 3, g.revision, g.deadline.unwrap() - 1).is_err());
        vote(&mut g, 1, 4);
        let c = tick(&mut g);
        assert!(!g.alive(4));
        assert!(c.effects.is_empty());
    }
    #[test]
    fn final_lottery_losing_specialist_restores_without_dead_candidates() {
        let mut g = fixture();
        tick(&mut g);
        vote(&mut g, 2, 1);
        vote(&mut g, 1, 2);
        tick(&mut g);
        assert_eq!(g.phase, Phase::Revote);
        vote(&mut g, 2, 1);
        vote(&mut g, 1, 2);
        tick(&mut g);
        assert_eq!(g.phase, Phase::Finished);
        assert_eq!(g.outcome, Some(Outcome::Lost));
        assert!(g.candidates.is_empty());
        let mut snapshot = g.snapshot().unwrap();
        assert!(Game::restore(snapshot.clone()).is_ok());
        // Backward compatibility for snapshots written before the cleanup fix.
        snapshot["candidates"] = serde_json::json!([1, 2]);
        assert!(Game::restore(snapshot).is_ok());
    }
    #[test]
    fn critical_specialist_uses_seventy_coin_card_before_general_shield() {
        let mut g = fixture();
        g.hydrate(
            1,
            BTreeMap::from([("bunker_key".into(), 1), ("bunker_vote".into(), 1)]),
        )
        .unwrap();
        tick(&mut g);
        vote(&mut g, 2, 1);
        let c = tick(&mut g);
        assert!(g.alive(1));
        assert_eq!(g.phase, Phase::Revote);
        assert!(
            c.effects
                .iter()
                .any(|e| matches!(e,Effect::Item{owner:1,code,delta:-1} if code=="bunker_key"))
        );
        assert_eq!(g.players[&1].inventory["bunker_vote"], 1);
    }
    #[test]
    fn losing_specialist_or_all_of_one_gender_loses_group() {
        let mut g = fixture();
        tick(&mut g);
        vote(&mut g, 2, 1);
        tick(&mut g);
        assert_eq!(g.outcome, Some(Outcome::Lost));
        let mut g = fixture();
        g.leave(2).unwrap();
        g.leave(4).unwrap();
        assert_eq!(g.outcome, Some(Outcome::Lost));
    }
    #[test]
    fn full_party_survives_at_shelter_capacity_and_restores_mid_vote() {
        let mut g = fixture();
        tick(&mut g);
        vote(&mut g, 1, 4);
        g = Game::restore(g.snapshot().unwrap()).unwrap();
        assert!(g.votes.contains_key(&1));
        tick(&mut g);
        assert_eq!(g.phase, Phase::Reveal);
        assert_eq!(g.round, 2);
        tick(&mut g);
        vote(&mut g, 1, 3);
        tick(&mut g);
        assert_eq!(g.outcome, Some(Outcome::Survived));
        assert_eq!(g.phase, Phase::Finished);
        assert_eq!(g.players.values().filter(|p| p.alive).count(), 2);
        let restored = Game::restore(g.snapshot().unwrap()).unwrap();
        assert_eq!(restored.view(1), g.view(1));
    }
    #[test]
    fn invalid_or_missing_deck_is_never_started() {
        let mut g = Game::lobby(Rules::default()).unwrap();
        for id in 1..=4 {
            g.join(id, "Test".into()).unwrap();
        }
        let before = g.snapshot().unwrap();
        assert!(g.start(BTreeMap::new(), vec![], 0).is_err());
        assert_eq!(g.snapshot().unwrap(), before);
        let mut bad = fixture().snapshot().unwrap();
        bad["players"]["1"]["inventory"] = serde_json::json!({"bunker_vote":-1});
        assert!(Game::restore(bad).is_err());
        let mut bad = fixture().snapshot().unwrap();
        bad["players"]["1"]["revealed"] = serde_json::json!(["profession", "not_a_card"]);
        assert!(Game::restore(bad).is_err());
    }
    #[test]
    fn morning_task_is_hidden_until_resolved_and_revote_has_twenty_seconds() {
        let mut g = fixture();
        let v = g.view(2).to_string();
        assert!(v.contains("Owned fixture hint 1"));
        assert!(!v.contains("Owned fixture task 1"));
        tick(&mut g);
        tick(&mut g);
        vote(&mut g, 1, 3);
        vote(&mut g, 2, 4);
        let now = g.deadline.unwrap();
        g.tick(now, &mut First).unwrap();
        assert_eq!(g.phase, Phase::Revote);
        assert_eq!(g.deadline, Some(now + 20));
        vote(&mut g, 1, 4);
        tick(&mut g);
        assert!(g.view(1).to_string().contains("Tonggi vazifa bajarildi"));
    }
}
