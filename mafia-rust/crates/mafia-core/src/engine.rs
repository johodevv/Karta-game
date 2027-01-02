//! Internal classic-rule prototype, NOT a claim of parity with the reference.
//! Only four mechanics are enabled until the expanded interaction table is verified.
//! Versioned snapshots permit testing restart/replay without touching live players.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type PlayerId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Mafia,
    Commissioner,
    Doctor,
    Civilian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Lobby,
    Night,
    Discussion,
    Vote,
    Finished,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Winner {
    Mafia,
    Civilians,
    Draw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Player {
    role: Role,
    alive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rules {
    pub night_seconds: u32,
    pub discussion_seconds: u32,
    pub vote_seconds: u32,
    pub max_days: u16,
}

impl Default for Rules {
    fn default() -> Self {
        // Development defaults, not verified reference values.
        Self {
            night_seconds: 60,
            discussion_seconds: 90,
            vote_seconds: 45,
            max_days: 15,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    schema_version: u16,
    revision: u64,
    phase: Phase,
    day: u16,
    deadline: Option<i64>,
    rules: Rules,
    members: BTreeSet<PlayerId>,
    players: BTreeMap<PlayerId, Player>,
    actions: BTreeMap<PlayerId, NightAction>,
    votes: BTreeMap<PlayerId, Option<PlayerId>>,
    winner: Option<Winner>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "target", rename_all = "snake_case")]
pub enum NightAction {
    Attack(PlayerId),
    Heal(PlayerId),
    Inspect(PlayerId),
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicState {
    pub phase: Phase,
    pub revision: u64,
    pub day: u16,
    pub deadline: Option<i64>,
    pub alive: Vec<PlayerId>,
    pub winner: Option<Winner>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Investigation {
    pub recipient: PlayerId,
    pub target: PlayerId,
    pub is_mafia: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Transition {
    pub eliminated: Vec<PlayerId>,
    pub private_investigations: Vec<Investigation>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("wrong phase")]
    Phase,
    #[error("invalid member, target, role or roster")]
    Player,
    #[error("lobby capacity or minimum not met")]
    Capacity,
    #[error("stale phase revision")]
    Stale,
    #[error("action deadline has passed")]
    Expired,
    #[error("invalid snapshot or rules")]
    Snapshot,
}

impl Game {
    pub fn lobby(rules: Rules) -> Result<Self, RuleError> {
        if [
            rules.night_seconds,
            rules.discussion_seconds,
            rules.vote_seconds,
        ]
        .iter()
        .any(|v| !(1..=3600).contains(v))
            || !(1..=100).contains(&rules.max_days)
        {
            return Err(RuleError::Snapshot);
        }
        Ok(Self {
            schema_version: 1,
            revision: 0,
            phase: Phase::Lobby,
            day: 0,
            deadline: None,
            rules,
            members: BTreeSet::new(),
            players: BTreeMap::new(),
            actions: BTreeMap::new(),
            votes: BTreeMap::new(),
            winner: None,
        })
    }

    pub fn join(&mut self, id: PlayerId) -> Result<(), RuleError> {
        if self.phase != Phase::Lobby {
            return Err(RuleError::Phase);
        }
        if id == 0 || id > i64::MAX as u64 {
            return Err(RuleError::Player);
        }
        if self.members.contains(&id) {
            return Ok(());
        }
        if self.members.len() >= 25 {
            return Err(RuleError::Capacity);
        }
        self.members.insert(id);
        Ok(())
    }

    pub fn leave_lobby(&mut self, id: PlayerId) -> Result<(), RuleError> {
        if self.phase != Phase::Lobby {
            return Err(RuleError::Phase);
        }
        self.members.remove(&id);
        Ok(())
    }

    /// Trusted caller supplies a securely shuffled role assignment. Never accept it from clients.
    pub fn start(&mut self, roster: &[(PlayerId, Role)], now: i64) -> Result<(), RuleError> {
        if self.phase != Phase::Lobby {
            return Err(RuleError::Phase);
        }
        if !(5..=25).contains(&self.members.len()) {
            return Err(RuleError::Capacity);
        }
        let ids: BTreeSet<_> = roster.iter().map(|r| r.0).collect();
        let count = |role| roster.iter().filter(|r| r.1 == role).count();
        let mafia = count(Role::Mafia);
        if ids != self.members
            || ids.len() != roster.len()
            || mafia == 0
            || mafia * 2 >= roster.len()
            || count(Role::Commissioner) != 1
            || count(Role::Doctor) != 1
        {
            return Err(RuleError::Player);
        }
        self.players = roster
            .iter()
            .map(|&(id, role)| (id, Player { role, alive: true }))
            .collect();
        self.day = 1;
        self.enter(Phase::Night, now);
        Ok(())
    }

    pub fn public_state(&self) -> PublicState {
        PublicState {
            phase: self.phase,
            revision: self.revision,
            day: self.day,
            deadline: self.deadline,
            alive: if self.phase == Phase::Lobby {
                self.members.iter().copied().collect()
            } else {
                self.players
                    .iter()
                    .filter(|(_, p)| p.alive)
                    .map(|(&id, _)| id)
                    .collect()
            },
            winner: self.winner,
        }
    }

    pub fn own_role(&self, id: PlayerId) -> Option<Role> {
        self.players.get(&id).map(|p| p.role)
    }

    fn alive(&self, id: PlayerId) -> Result<&Player, RuleError> {
        self.players
            .get(&id)
            .filter(|p| p.alive)
            .ok_or(RuleError::Player)
    }

    fn validate_action(
        &self,
        phase: Phase,
        revision: u64,
        now: i64,
        id: PlayerId,
    ) -> Result<(), RuleError> {
        if revision != self.revision {
            return Err(RuleError::Stale);
        }
        if self.phase != phase {
            return Err(RuleError::Phase);
        }
        if self.deadline.is_none_or(|end| now >= end) {
            return Err(RuleError::Expired);
        }
        self.alive(id)?;
        Ok(())
    }

    pub fn act(
        &mut self,
        id: PlayerId,
        action: NightAction,
        revision: u64,
        now: i64,
    ) -> Result<(), RuleError> {
        self.validate_action(Phase::Night, revision, now, id)?;
        let actor = self.alive(id)?;
        let target = match action {
            NightAction::Attack(t) | NightAction::Heal(t) | NightAction::Inspect(t) => t,
        };
        let target_role = self.alive(target)?.role;
        let allowed = match (actor.role, action) {
            (Role::Mafia, NightAction::Attack(_)) => target_role != Role::Mafia,
            (Role::Doctor, NightAction::Heal(_)) => true,
            (Role::Commissioner, NightAction::Inspect(_)) => target != id,
            _ => false,
        };
        if !allowed {
            return Err(RuleError::Player);
        }
        self.actions.insert(id, action);
        Ok(())
    }

    pub fn vote(
        &mut self,
        id: PlayerId,
        target: Option<PlayerId>,
        revision: u64,
        now: i64,
    ) -> Result<(), RuleError> {
        self.validate_action(Phase::Vote, revision, now, id)?;
        if let Some(target) = target {
            self.alive(target)?;
            if target == id {
                return Err(RuleError::Player);
            }
        }
        self.votes.insert(id, target);
        Ok(())
    }

    /// Called with a DB lock by the scheduler. Repeated or early ticks are no-ops.
    /// Exactly one phase advances after downtime, with a full fresh next deadline.
    pub fn tick(&mut self, now: i64) -> Result<Option<Transition>, RuleError> {
        if self.deadline.is_none_or(|end| now < end) {
            return Ok(None);
        }
        let mut event = Transition::default();
        match self.phase {
            Phase::Night => {
                let attacks = self.actions.values().filter_map(|a| match a {
                    NightAction::Attack(t) => Some(Some(*t)),
                    _ => None,
                });
                if let Some(Some(target)) = unique_plurality(attacks) {
                    let saved = self
                        .actions
                        .values()
                        .any(|a| *a == NightAction::Heal(target));
                    if !saved {
                        self.eliminate(target, &mut event);
                    }
                }
                for (&actor, action) in &self.actions {
                    if let NightAction::Inspect(target) = action
                        && self.alive(actor).is_ok()
                    {
                        event.private_investigations.push(Investigation {
                            recipient: actor,
                            target: *target,
                            is_mafia: self.players[target].role == Role::Mafia,
                        });
                    }
                }
                if !self.finish_if_won() {
                    self.enter(Phase::Discussion, now);
                }
            }
            Phase::Discussion => self.enter(Phase::Vote, now),
            Phase::Vote => {
                if let Some(Some(target)) = unique_plurality(self.votes.values().copied()) {
                    self.eliminate(target, &mut event);
                }
                if !self.finish_if_won() {
                    if self.day >= self.rules.max_days {
                        self.finish(Winner::Draw);
                    } else {
                        self.day += 1;
                        self.enter(Phase::Night, now);
                    }
                }
            }
            Phase::Lobby | Phase::Finished | Phase::Cancelled => return Err(RuleError::Snapshot),
        }
        Ok(Some(event))
    }

    pub fn cancel(&mut self) -> Result<(), RuleError> {
        if matches!(self.phase, Phase::Finished | Phase::Cancelled) {
            return Err(RuleError::Phase);
        }
        self.phase = Phase::Cancelled;
        self.deadline = None;
        self.revision += 1;
        self.actions.clear();
        self.votes.clear();
        Ok(())
    }

    fn eliminate(&mut self, id: PlayerId, event: &mut Transition) {
        if let Some(p) = self.players.get_mut(&id)
            && p.alive
        {
            p.alive = false;
            event.eliminated.push(id);
        }
    }

    fn enter(&mut self, phase: Phase, now: i64) {
        self.phase = phase;
        self.revision += 1;
        self.actions.clear();
        self.votes.clear();
        let seconds = match phase {
            Phase::Night => self.rules.night_seconds,
            Phase::Discussion => self.rules.discussion_seconds,
            Phase::Vote => self.rules.vote_seconds,
            _ => 0,
        };
        self.deadline = (seconds > 0).then(|| now.saturating_add(i64::from(seconds)));
    }

    fn finish_if_won(&mut self) -> bool {
        let mafia = self
            .players
            .values()
            .filter(|p| p.alive && p.role == Role::Mafia)
            .count();
        let others = self
            .players
            .values()
            .filter(|p| p.alive && p.role != Role::Mafia)
            .count();
        if mafia == 0 {
            self.finish(Winner::Civilians);
            true
        } else if mafia >= others {
            self.finish(Winner::Mafia);
            true
        } else {
            false
        }
    }

    fn finish(&mut self, winner: Winner) {
        self.winner = Some(winner);
        self.phase = Phase::Finished;
        self.deadline = None;
        self.revision += 1;
        self.actions.clear();
        self.votes.clear();
    }

    pub fn snapshot(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Storage-only interface: snapshots contain secret roles and must never be public API data.
    pub fn restore(raw: &str) -> Result<Self, RuleError> {
        let game: Self = serde_json::from_str(raw).map_err(|_| RuleError::Snapshot)?;
        let timing_valid = [
            game.rules.night_seconds,
            game.rules.discussion_seconds,
            game.rules.vote_seconds,
        ]
        .iter()
        .all(|s| (1..=3600).contains(s));
        let terminal = matches!(
            game.phase,
            Phase::Lobby | Phase::Finished | Phase::Cancelled
        );
        if game.schema_version != 1
            || !timing_valid
            || !(1..=100).contains(&game.rules.max_days)
            || game.members.len() > 25
            || game
                .members
                .iter()
                .any(|&id| id == 0 || id > i64::MAX as u64)
            || terminal != game.deadline.is_none()
        {
            return Err(RuleError::Snapshot);
        }
        if game.phase != Phase::Lobby
            && game.phase != Phase::Cancelled
            && game.members != game.players.keys().copied().collect()
        {
            return Err(RuleError::Snapshot);
        }
        if (game.phase == Phase::Finished) != game.winner.is_some() {
            return Err(RuleError::Snapshot);
        }
        // Validate the saved commands using the same authorization checks as fresh ones.
        let mut check = game.clone();
        check.actions.clear();
        check.votes.clear();
        let before = game.deadline.unwrap_or(1).saturating_sub(1);
        for (&actor, &action) in &game.actions {
            check
                .act(actor, action, game.revision, before)
                .map_err(|_| RuleError::Snapshot)?;
        }
        for (&actor, &target) in &game.votes {
            check
                .vote(actor, target, game.revision, before)
                .map_err(|_| RuleError::Snapshot)?;
        }
        Ok(game)
    }
}

fn unique_plurality(votes: impl Iterator<Item = Option<PlayerId>>) -> Option<Option<PlayerId>> {
    let mut counts = BTreeMap::<Option<PlayerId>, usize>::new();
    for target in votes {
        *counts.entry(target).or_default() += 1;
    }
    let max = counts.values().max().copied()?;
    let mut winners = counts.iter().filter(|(_, n)| **n == max);
    let winner = winners.next()?.0;
    winners.next().is_none().then_some(*winner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running() -> Game {
        let mut g = Game::lobby(Rules::default()).unwrap();
        for id in 1..=6 {
            g.join(id).unwrap();
        }
        g.start(
            &[
                (1, Role::Mafia),
                (2, Role::Doctor),
                (3, Role::Commissioner),
                (4, Role::Civilian),
                (5, Role::Civilian),
                (6, Role::Civilian),
            ],
            100,
        )
        .unwrap();
        g
    }

    #[test]
    fn rejects_forged_actors_roles_targets_and_late_actions() {
        let mut g = running();
        let r = g.revision;
        assert_eq!(
            g.act(99, NightAction::Attack(4), r, 101),
            Err(RuleError::Player)
        );
        assert_eq!(
            g.act(4, NightAction::Attack(1), r, 101),
            Err(RuleError::Player)
        );
        assert_eq!(
            g.act(1, NightAction::Attack(1), r, 101),
            Err(RuleError::Player)
        );
        assert_eq!(
            g.act(1, NightAction::Attack(99), r, 101),
            Err(RuleError::Player)
        );
        assert_eq!(
            g.act(1, NightAction::Attack(4), r, 160),
            Err(RuleError::Expired)
        );
        assert!(g.act(1, NightAction::Attack(4), r, 101).is_ok());
    }

    #[test]
    fn doctor_saves_and_investigation_is_not_public() {
        let mut g = running();
        let r = g.revision;
        g.act(1, NightAction::Attack(4), r, 101).unwrap();
        g.act(2, NightAction::Heal(4), r, 101).unwrap();
        g.act(3, NightAction::Inspect(1), r, 101).unwrap();
        let out = g.tick(160).unwrap().unwrap();
        assert!(out.eliminated.is_empty());
        assert_eq!(
            out.private_investigations,
            vec![Investigation {
                recipient: 3,
                target: 1,
                is_mafia: true
            }]
        );
        let public = serde_json::to_value(g.public_state()).unwrap();
        assert!(public.get("players").is_none());
        assert!(public.get("actions").is_none());
        assert!(public.get("roles").is_none());
    }

    #[test]
    fn dead_commissioner_gets_no_investigation() {
        let mut g = running();
        let r = g.revision;
        g.act(1, NightAction::Attack(3), r, 101).unwrap();
        g.act(3, NightAction::Inspect(1), r, 101).unwrap();
        let out = g.tick(160).unwrap().unwrap();
        assert_eq!(out.eliminated, vec![3]);
        assert!(out.private_investigations.is_empty());
        assert_eq!(g.vote(3, Some(1), g.revision, 161), Err(RuleError::Phase));
    }

    #[test]
    fn restart_resolves_once_and_gives_full_next_phase_time() {
        let mut g = running();
        g.act(1, NightAction::Attack(4), g.revision, 101).unwrap();
        let mut restored = Game::restore(&g.snapshot().unwrap()).unwrap();
        assert_eq!(restored.tick(1000).unwrap().unwrap().eliminated, vec![4]);
        assert_eq!(restored.deadline, Some(1090));
        assert_eq!(restored.tick(1000).unwrap(), None);
        assert_eq!(
            restored.act(1, NightAction::Attack(5), 1, 1001),
            Err(RuleError::Stale)
        );
    }

    #[test]
    fn votes_can_change_ties_skip_and_finish_once() {
        let mut g = running();
        g.tick(160).unwrap();
        g.tick(250).unwrap();
        let r = g.revision;
        g.vote(2, Some(1), r, 251).unwrap();
        g.vote(3, Some(4), r, 251).unwrap();
        g.vote(3, Some(1), r, 252).unwrap();
        assert_eq!(g.tick(295).unwrap().unwrap().eliminated, vec![1]);
        assert_eq!(g.winner, Some(Winner::Civilians));
        assert_eq!(g.tick(10000).unwrap(), None);
        assert_eq!(g.cancel(), Err(RuleError::Phase));
        assert_eq!(unique_plurality([Some(1), Some(2)].into_iter()), None);
        assert_eq!(
            unique_plurality([None, None, Some(1)].into_iter()),
            Some(None)
        );
    }

    #[test]
    fn lobby_is_unlimited_in_time_and_cancel_never_awards_a_winner() {
        let mut g = Game::lobby(Rules::default()).unwrap();
        assert!(g.tick(i64::MAX).unwrap().is_none());
        g.join(1).unwrap();
        g.join(1).unwrap();
        assert_eq!(g.members.len(), 1);
        assert_eq!(g.start(&[], 0), Err(RuleError::Capacity));
        g.cancel().unwrap();
        assert!(g.winner.is_none());
        assert_eq!(g.join(2), Err(RuleError::Phase));
    }

    #[test]
    fn invalid_snapshot_cannot_be_used_to_grant_a_forged_action() {
        let g = running();
        let mut value = serde_json::to_value(g).unwrap();
        value["actions"] = serde_json::json!({"4":{"kind":"attack","target":1}});
        assert_eq!(
            Game::restore(&value.to_string()).unwrap_err(),
            RuleError::Snapshot
        );
        value["actions"] = serde_json::json!({});
        value["schema_version"] = serde_json::json!(999);
        assert_eq!(
            Game::restore(&value.to_string()).unwrap_err(),
            RuleError::Snapshot
        );
    }

    #[test]
    fn mafia_parity_and_day_limit_are_terminal() {
        let mut g = running();
        // Keep the mafia alive, remove civilians over four nights.
        for target in [4, 5, 6, 2] {
            let now = g.deadline.unwrap() - 1;
            g.act(1, NightAction::Attack(target), g.revision, now)
                .unwrap();
            g.tick(now + 1).unwrap();
            if g.phase == Phase::Finished {
                break;
            }
            g.tick(g.deadline.unwrap()).unwrap();
            g.tick(g.deadline.unwrap()).unwrap();
        }
        assert_eq!(g.winner, Some(Winner::Mafia));
        assert_eq!(g.tick(i64::MAX).unwrap(), None);
        let mut draw = running();
        draw.rules.max_days = 1;
        draw.tick(draw.deadline.unwrap()).unwrap();
        draw.tick(draw.deadline.unwrap()).unwrap();
        draw.tick(draw.deadline.unwrap()).unwrap();
        assert_eq!(draw.winner, Some(Winner::Draw));
    }

    #[test]
    fn dead_players_cannot_vote_and_duplicate_rosters_are_rejected() {
        let mut g = running();
        g.act(1, NightAction::Attack(4), g.revision, 101).unwrap();
        g.tick(160).unwrap();
        g.tick(250).unwrap();
        assert_eq!(g.vote(4, Some(1), g.revision, 251), Err(RuleError::Player));
        assert_eq!(g.vote(2, Some(2), g.revision, 251), Err(RuleError::Player));
        assert_eq!(g.vote(2, Some(4), g.revision, 251), Err(RuleError::Player));
        let mut lobby = Game::lobby(Rules::default()).unwrap();
        for id in 1..=5 {
            lobby.join(id).unwrap();
        }
        let duplicate = [
            (1, Role::Mafia),
            (2, Role::Doctor),
            (3, Role::Commissioner),
            (4, Role::Civilian),
            (4, Role::Civilian),
        ];
        assert_eq!(lobby.start(&duplicate, 0), Err(RuleError::Player));
        assert_eq!(lobby.phase, Phase::Lobby);
    }
}
