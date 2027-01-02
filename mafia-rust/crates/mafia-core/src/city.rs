//! Full role engine derived from the observed Telegram cards.
//! Ambiguous precedence/defaults are versioned here, not claimed as source parity.
use crate::shop::Currency;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type Id = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Mafia,
    Don,
    Commissioner,
    Doctor,
    Civilian,
    Killer,
    Wanderer,
    Lawyer,
    Lucky,
    Suicide,
    Kamikaze,
    Sergeant,
    Observer,
    Guard,
    Mayor,
    Journalist,
    HiredKiller,
    Werewolf,
    Arsonist,
    Magician,
    Fraudster,
    Messenger,
    Diplomat,
    Merchant,
    Avenger,
    Conspirator,
    Executioner,
    President,
    Miner,
    Seducer,
    Mirror,
    Santa,
    Grinch,
    Hacker,
}
impl Role {
    pub const ALL: [Self; 34] = [
        Self::Mafia,
        Self::Don,
        Self::Commissioner,
        Self::Doctor,
        Self::Civilian,
        Self::Killer,
        Self::Wanderer,
        Self::Lawyer,
        Self::Lucky,
        Self::Suicide,
        Self::Kamikaze,
        Self::Sergeant,
        Self::Observer,
        Self::Guard,
        Self::Mayor,
        Self::Journalist,
        Self::HiredKiller,
        Self::Werewolf,
        Self::Arsonist,
        Self::Magician,
        Self::Fraudster,
        Self::Messenger,
        Self::Diplomat,
        Self::Merchant,
        Self::Avenger,
        Self::Conspirator,
        Self::Executioner,
        Self::President,
        Self::Miner,
        Self::Seducer,
        Self::Mirror,
        Self::Santa,
        Self::Grinch,
        Self::Hacker,
    ];
    pub fn code(self) -> &'static str {
        match self {
            Self::Mafia => "mafia",
            Self::Don => "don",
            Self::Commissioner => "commissioner",
            Self::Doctor => "doctor",
            Self::Civilian => "civilian",
            Self::Killer => "killer",
            Self::Wanderer => "wanderer",
            Self::Lawyer => "lawyer",
            Self::Lucky => "lucky",
            Self::Suicide => "suicide",
            Self::Kamikaze => "kamikaze",
            Self::Sergeant => "sergeant",
            Self::Observer => "observer",
            Self::Guard => "guard",
            Self::Mayor => "mayor",
            Self::Journalist => "journalist",
            Self::HiredKiller => "hired_killer",
            Self::Werewolf => "werewolf",
            Self::Arsonist => "arsonist",
            Self::Magician => "magician",
            Self::Fraudster => "fraudster",
            Self::Messenger => "messenger",
            Self::Diplomat => "diplomat",
            Self::Merchant => "merchant",
            Self::Avenger => "avenger",
            Self::Conspirator => "conspirator",
            Self::Executioner => "executioner",
            Self::President => "president",
            Self::Miner => "miner",
            Self::Seducer => "seducer",
            Self::Mirror => "mirror",
            Self::Santa => "santa",
            Self::Grinch => "grinch",
            Self::Hacker => "hacker",
        }
    }
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.code() == code)
    }
    pub fn mafia(self) -> bool {
        matches!(
            self,
            Self::Mafia
                | Self::Don
                | Self::Lawyer
                | Self::Journalist
                | Self::HiredKiller
                | Self::Conspirator
        )
    }
    pub fn side(self) -> Side {
        if self.mafia() {
            Side::Mafia
        } else if matches!(
            self,
            Self::Commissioner
                | Self::Doctor
                | Self::Civilian
                | Self::Wanderer
                | Self::Lucky
                | Self::Kamikaze
                | Self::Sergeant
                | Self::Observer
                | Self::Guard
                | Self::Mayor
                | Self::Werewolf
                | Self::Messenger
                | Self::Diplomat
                | Self::Avenger
                | Self::Executioner
        ) {
            Side::Town
        } else {
            Side::Neutral
        }
    }
    pub fn minimum(self) -> usize {
        match self {
            Self::Mafia | Self::Commissioner | Self::Doctor | Self::Civilian => 5,
            Self::Lucky => 6,
            Self::Don => 7,
            Self::Suicide => 8,
            Self::Wanderer => 9,
            Self::Killer => 10,
            Self::Sergeant => 11,
            Self::Kamikaze | Self::President => 12,
            Self::Mayor => 13,
            Self::Guard => 14,
            Self::Journalist => 15,
            Self::Observer => 16,
            Self::Lawyer => 18,
            Self::Messenger => 19,
            Self::Miner => 20,
            Self::Seducer => 21,
            Self::Mirror => 22,
            Self::Santa => 23,
            Self::Grinch => 24,
            Self::Werewolf => 26,
            Self::HiredKiller => 27,
            Self::Arsonist => 28,
            Self::Diplomat => 29,
            Self::Merchant => 30,
            Self::Magician => 31,
            Self::Fraudster => 32,
            Self::Avenger => 33,
            Self::Conspirator => 34,
            Self::Executioner => 35,
            Self::Hacker => usize::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Town,
    Mafia,
    Neutral,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Lobby,
    Night,
    Discussion,
    Vote,
    Retaliation,
    Finished,
    Cancelled,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Winner {
    Town,
    Mafia,
    Killer,
    Draw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rules {
    pub night_seconds: u32,
    pub discussion_seconds: u32,
    pub vote_seconds: u32,
    pub retaliation_seconds: u32,
    pub max_days: u16,
    pub afk_limit: u16,
    pub reveal_roles: bool,
    pub anonymous_votes: bool,
    pub hacker_after_day: Option<u16>,
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            night_seconds: 60,
            discussion_seconds: 90,
            vote_seconds: 45,
            retaliation_seconds: 30,
            max_days: 20,
            afk_limit: 3,
            reveal_roles: true,
            anonymous_votes: false,
            hacker_after_day: Some(3),
        }
    }
}
impl Rules {
    fn valid(&self) -> bool {
        [
            self.night_seconds,
            self.discussion_seconds,
            self.vote_seconds,
            self.retaliation_seconds,
        ]
        .iter()
        .all(|n| (1..=600).contains(n))
            && (1..=100).contains(&self.max_days)
            && self.afk_limit <= 10
            && self.hacker_after_day.is_none_or(|d| (1..=100).contains(&d))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Id,
    pub name: String,
    pub role: Role,
    pub initial_role: Role,
    pub side: Side,
    pub alive: bool,
    pub inventory: BTreeMap<String, i32>,
    pub role_queue: Vec<Role>,
    pub sc: i64,
    pub diamonds: i64,
    personal_win: bool,
    missed: u16,
    active: bool,
    last_self_heal: u16,
    magic_used: bool,
    revenge: BTreeSet<Id>,
    execution_target: Option<Id>,
    tempted: BTreeSet<Id>,
    burns: u16,
    last_shot_day: u16,
}
impl Player {
    fn item(&self, code: &str) -> i32 {
        self.inventory.get(code).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Attack { target: Id },
    Inspect { target: Id },
    CheckCommissioner { target: Id },
    Heal { target: Id },
    Block { target: Id },
    Lawyer { target: Id },
    Watch { target: Id },
    Guard { target: Id },
    Interview { target: Id },
    Burn { target: Id },
    Frame { target: Id },
    Diplomat { target: Id },
    Gift { target: Id },
    Steal { target: Id },
    Tempt { target: Id },
    Mine { cave: u8 },
    Trade { target: Id, item: String },
    HackObserve,
    HackRole { target: Id },
    HackBlock { target: Id },
    HackVote { target: Id },
    HackLock { target: Id },
    Vote { target: Option<Id> },
    Revenge { target: Id },
    Forgive,
    Explode { target: Id },
    Shoot { target: Id },
    Unlock,
    Skip,
}
impl Action {
    fn target(&self) -> Option<Id> {
        match self {
            Self::Attack { target }
            | Self::Inspect { target }
            | Self::CheckCommissioner { target }
            | Self::Heal { target }
            | Self::Block { target }
            | Self::Lawyer { target }
            | Self::Watch { target }
            | Self::Guard { target }
            | Self::Interview { target }
            | Self::Burn { target }
            | Self::Frame { target }
            | Self::Diplomat { target }
            | Self::Gift { target }
            | Self::Steal { target }
            | Self::Tempt { target }
            | Self::Trade { target, .. }
            | Self::HackRole { target }
            | Self::HackBlock { target }
            | Self::HackVote { target }
            | Self::HackLock { target }
            | Self::Revenge { target }
            | Self::Explode { target }
            | Self::Shoot { target } => Some(*target),
            Self::Vote { target } => *target,
            Self::Mine { .. } | Self::HackObserve | Self::Forgive | Self::Unlock | Self::Skip => {
                None
            }
        }
    }
    fn slot(&self, role: Role) -> &'static str {
        if matches!(self, Self::Attack { .. }) && matches!(role, Role::Mafia | Role::Don) {
            "mafia_attack"
        } else if matches!(self, Self::CheckCommissioner { .. }) {
            "don_check"
        } else {
            "special"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "audience", rename_all = "snake_case")]
pub enum Event {
    Public { text: String },
    Private { owner: Id, text: String },
    Mafia { text: String },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Effect {
    Credit {
        owner: Id,
        currency: Currency,
        amount: i64,
        reason: String,
    },
    Transfer {
        from: Id,
        to: Option<Id>,
        currency: Currency,
        amount: i64,
        reason: String,
    },
    Item {
        owner: Id,
        code: String,
        delta: i32,
    },
    RoleCard {
        owner: Id,
        role: Role,
        delta: i32,
    },
    TradeOffer {
        seller: Id,
        buyer: Id,
        item: String,
    },
}
#[derive(Debug, Clone, Default)]
pub struct Change {
    pub events: Vec<Event>,
    pub effects: Vec<Effect>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
enum Cave {
    Death,
    Diamond,
    Sc(i64),
}
pub trait Chance {
    fn pick(&mut self, upper: u32) -> u32;
}
struct Attack {
    source: Id,
    target: Id,
    role: Role,
    reflections: u8,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub version: u16,
    pub revision: u64,
    pub phase: Phase,
    pub day: u16,
    pub deadline: Option<i64>,
    pub winner: Option<Winner>,
    pub rules: Rules,
    players: BTreeMap<Id, Player>,
    actions: BTreeMap<String, Action>,
    votes: BTreeMap<Id, Option<Id>>,
    locked: BTreeSet<Id>,
    next_vote_block: BTreeSet<Id>,
    vote_block: BTreeSet<Id>,
    aliases: BTreeMap<Id, Id>,
    pending_explosions: BTreeSet<Id>,
    caves: Vec<Cave>,
    events: Vec<Event>,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("O‘yin bosqichi o‘zgargan. Oynani yangilang.")]
    Stale,
    #[error("Bu bosqichda bunday harakat mumkin emas.")]
    Phase,
    #[error("Nishon yoki ishtirokchi yaroqsiz.")]
    Target,
    #[error("Rol bu harakatni bajara olmaydi.")]
    Role,
    #[error("Vaqt tugagan.")]
    Expired,
    #[error("Ishtirokchilar soni yoki tarkib yaroqsiz.")]
    Roster,
    #[error("Buyum yoki balans yetarli emas.")]
    Inventory,
    #[error("Tizimingiz qulflangan.")]
    Locked,
    #[error("Saqlangan holat yaroqsiz.")]
    Snapshot,
}

impl Game {
    pub fn lobby(rules: Rules) -> Result<Self, Error> {
        if !rules.valid() {
            return Err(Error::Snapshot);
        }
        Ok(Self {
            version: 1,
            revision: 0,
            phase: Phase::Lobby,
            day: 0,
            deadline: None,
            winner: None,
            rules,
            players: BTreeMap::new(),
            actions: BTreeMap::new(),
            votes: BTreeMap::new(),
            locked: BTreeSet::new(),
            next_vote_block: BTreeSet::new(),
            vote_block: BTreeSet::new(),
            aliases: BTreeMap::new(),
            pending_explosions: BTreeSet::new(),
            caves: Vec::new(),
            events: Vec::new(),
        })
    }
    pub fn players(&self) -> impl Iterator<Item = &Player> {
        self.players.values()
    }
    pub fn player(&self, id: Id) -> Option<&Player> {
        self.players.get(&id)
    }
    pub fn join(&mut self, id: Id, name: String) -> Result<(), Error> {
        if self.phase != Phase::Lobby {
            return Err(Error::Phase);
        }
        if id <= 0 || (!self.players.contains_key(&id) && self.players.len() >= 40) {
            return Err(Error::Roster);
        }
        self.players.entry(id).or_insert(Player {
            id,
            name,
            role: Role::Civilian,
            initial_role: Role::Civilian,
            side: Side::Town,
            alive: true,
            inventory: BTreeMap::new(),
            role_queue: Vec::new(),
            sc: 0,
            diamonds: 0,
            personal_win: false,
            missed: 0,
            active: false,
            last_self_heal: 0,
            magic_used: false,
            revenge: BTreeSet::new(),
            execution_target: None,
            tempted: BTreeSet::new(),
            burns: 0,
            last_shot_day: 0,
        });
        Ok(())
    }
    pub fn hydrate(
        &mut self,
        id: Id,
        inventory: BTreeMap<String, i32>,
        queue: Vec<Role>,
        sc: i64,
        diamonds: i64,
    ) -> Result<(), Error> {
        if sc < 0 || diamonds < 0 || inventory.values().any(|q| *q < 0) {
            return Err(Error::Inventory);
        }
        let p = self.players.get_mut(&id).ok_or(Error::Target)?;
        p.inventory = inventory;
        p.role_queue = queue;
        p.sc = sc;
        p.diamonds = diamonds;
        Ok(())
    }
    pub fn start(
        &mut self,
        assignment: &BTreeMap<Id, Role>,
        now: i64,
        rng: &mut impl Chance,
    ) -> Result<Change, Error> {
        if self.phase != Phase::Lobby {
            return Err(Error::Phase);
        }
        if !(5..=40).contains(&self.players.len())
            || assignment.len() != self.players.len()
            || assignment.keys().any(|id| !self.players.contains_key(id))
            || !assignment.values().any(|r| r.mafia())
            || assignment.values().filter(|r| r.mafia()).count() * 2 >= assignment.len()
        {
            return Err(Error::Roster);
        }
        for (&id, &role) in assignment {
            let p = self.players.get_mut(&id).ok_or(Error::Target)?;
            p.role = role;
            p.initial_role = role;
            p.side = role.side();
        }
        let towns: Vec<_> = self
            .players
            .values()
            .filter(|p| p.side == Side::Town && p.role != Role::Executioner)
            .map(|p| p.id)
            .collect();
        for p in self.players.values_mut() {
            if p.role == Role::Executioner && !towns.is_empty() {
                p.execution_target =
                    Some(towns[(rng.pick(towns.len() as u32) as usize) % towns.len()]);
            }
        }
        self.day = 1;
        self.enter_night(now, rng);
        let mut change = Change::default();
        change.events.push(Event::Public {
            text: "O‘yin boshlandi. Shahar uxlaydi.".into(),
        });
        for p in self.players.values() {
            change.events.push(Event::Private {
                owner: p.id,
                text: format!("Rolingiz: {}", p.role.code()),
            });
            if let Some(target) = p.execution_target {
                change.events.push(Event::Private {
                    owner: p.id,
                    text: format!("Maxfiy nishoningiz: {}", self.name(target)),
                });
            }
        }
        self.remember(&change);
        Ok(change)
    }
    fn name(&self, id: Id) -> String {
        self.players
            .get(&id)
            .map_or_else(|| "O‘yinchi".into(), |p| p.name.clone())
    }
    fn alive(&self, id: Id) -> Result<&Player, Error> {
        self.players
            .get(&id)
            .filter(|p| p.alive)
            .ok_or(Error::Target)
    }
    fn remember(&mut self, c: &Change) {
        self.events.extend(c.events.iter().cloned());
        if self.events.len() > 300 {
            self.events.drain(..self.events.len() - 300);
        }
    }
    fn take_item(&mut self, id: Id, code: &str, c: &mut Change) -> bool {
        if let Some(p) = self.players.get_mut(&id)
            && p.item(code) > 0
        {
            *p.inventory.entry(code.into()).or_default() -= 1;
            c.effects.push(Effect::Item {
                owner: id,
                code: code.into(),
                delta: -1,
            });
            true
        } else {
            false
        }
    }
    fn add_item(&mut self, id: Id, code: &str, c: &mut Change) {
        if let Some(p) = self.players.get_mut(&id) {
            *p.inventory.entry(code.into()).or_default() += 1;
            c.effects.push(Effect::Item {
                owner: id,
                code: code.into(),
                delta: 1,
            });
        }
    }
    fn credit(&mut self, id: Id, currency: Currency, amount: i64, reason: &str, c: &mut Change) {
        if let Some(p) = self.players.get_mut(&id) {
            match currency {
                Currency::Sc => p.sc = p.sc.saturating_add(amount),
                Currency::Diamond => p.diamonds = p.diamonds.saturating_add(amount),
            }
            c.effects.push(Effect::Credit {
                owner: id,
                currency,
                amount,
                reason: reason.into(),
            });
        }
    }
    fn kill(&mut self, id: Id, reason: &str, c: &mut Change) {
        if let Some(p) = self.players.get_mut(&id)
            && p.alive
        {
            p.alive = false;
            let name = p.name.clone();
            let role = p.role;
            let hidden = p.item("mask") > 0;
            if hidden {
                self.take_item(id, "mask", c);
            }
            let suffix = if self.rules.reveal_roles && !hidden {
                format!(" · {}", role.code())
            } else {
                String::new()
            };
            c.events.push(Event::Public {
                text: format!("{name} o‘yindan chiqdi{suffix}. {reason}"),
            });
        }
    }
    fn change_role(&mut self, id: Id, role: Role, c: &mut Change) {
        if let Some(p) = self.players.get_mut(&id) {
            p.role = role;
            p.side = role.side();
            c.events.push(Event::Private {
                owner: id,
                text: format!("Yangi rolingiz: {}", role.code()),
            });
        }
    }
    fn enter(&mut self, phase: Phase, now: i64, seconds: u32) {
        self.phase = phase;
        self.revision += 1;
        self.deadline = Some(now.saturating_add(i64::from(seconds)));
        self.actions.clear();
        self.votes.clear();
        for p in self.players.values_mut() {
            p.active = false;
        }
    }
    fn enter_night(&mut self, now: i64, rng: &mut impl Chance) {
        self.enter(Phase::Night, now, self.rules.night_seconds);
        self.caves = vec![Cave::Death; 4];
        self.caves.extend([Cave::Diamond, Cave::Diamond]);
        for _ in 0..4 {
            self.caves
                .push(Cave::Sc(50 + i64::from(rng.pick(151) % 151)));
        }
        for i in (1..self.caves.len()).rev() {
            let j = (rng.pick((i + 1) as u32) as usize) % (i + 1);
            self.caves.swap(i, j);
        }
    }
    pub fn available_actions(&self, id: Id) -> Vec<&'static str> {
        let Some(p) = self.players.get(&id) else {
            return vec![];
        };
        if self.phase == Phase::Retaliation {
            return if self.pending_explosions.contains(&id) {
                vec!["explode"]
            } else {
                vec![]
            };
        }
        if !p.alive {
            return vec![];
        }
        if matches!(self.phase, Phase::Discussion | Phase::Vote) {
            let mut out = vec![];
            if self.phase == Phase::Vote && !self.vote_block.contains(&id) {
                out.push("vote")
            }
            if !p.revenge.is_empty() {
                out.extend(["revenge", "forgive"])
            }
            if p.item("rifle") > 0 && p.last_shot_day != self.day {
                out.push("shoot")
            }
            return out;
        }
        if self.phase != Phase::Night {
            return vec![];
        }
        if self.locked.contains(&id) {
            return vec!["unlock"];
        }
        match p.role {
            Role::Mafia => vec!["attack"],
            Role::Don => vec!["attack", "check_commissioner"],
            Role::Commissioner => vec!["inspect", "attack"],
            Role::Doctor => vec!["heal"],
            Role::Killer | Role::HiredKiller | Role::Avenger => vec!["attack"],
            Role::Wanderer => vec!["block"],
            Role::Lawyer => vec!["lawyer"],
            Role::Observer | Role::Messenger => vec!["watch"],
            Role::Guard => vec!["guard"],
            Role::Journalist => vec!["interview"],
            Role::Arsonist => vec!["burn"],
            Role::Diplomat => vec!["diplomat"],
            Role::Merchant => vec!["trade"],
            Role::Conspirator => vec!["frame"],
            Role::President | Role::Santa => vec!["gift"],
            Role::Miner => vec!["mine"],
            Role::Seducer => vec!["tempt"],
            Role::Grinch => vec!["steal"],
            Role::Hacker => vec![
                "hack_observe",
                "hack_role",
                "hack_block",
                "hack_vote",
                "hack_lock",
            ],
            Role::Civilian
            | Role::Lucky
            | Role::Suicide
            | Role::Kamikaze
            | Role::Sergeant
            | Role::Mayor
            | Role::Werewolf
            | Role::Magician
            | Role::Fraudster
            | Role::Executioner
            | Role::Mirror => vec![],
        }
    }
    pub fn act(
        &mut self,
        id: Id,
        action: Action,
        revision: u64,
        now: i64,
        rng: &mut impl Chance,
    ) -> Result<Change, Error> {
        if revision != self.revision {
            return Err(Error::Stale);
        }
        if self.deadline.is_some_and(|d| now >= d) {
            return Err(Error::Expired);
        }
        let actor = self.players.get(&id).ok_or(Error::Target)?.clone();
        let mut c = Change::default();
        if matches!(action, Action::Unlock) {
            if self.phase != Phase::Night
                || !actor.alive
                || !self.locked.contains(&id)
                || actor.sc < 50
            {
                return Err(Error::Inventory);
            }
            self.players.get_mut(&id).ok_or(Error::Target)?.sc -= 50;
            self.locked.remove(&id);
            c.effects.push(Effect::Transfer {
                from: id,
                to: None,
                currency: Currency::Sc,
                amount: 50,
                reason: "hacker_unlock".into(),
            });
            c.events.push(Event::Private {
                owner: id,
                text: "Tizim qulfi ochildi.".into(),
            });
            self.remember(&c);
            return Ok(c);
        }
        if self.phase == Phase::Retaliation {
            let Action::Explode { target } = action else {
                return Err(Error::Phase);
            };
            if !self.pending_explosions.contains(&id) {
                return Err(Error::Role);
            }
            self.alive(target)?;
            self.kill(target, "Kamikadze portlashi.", &mut c);
            self.pending_explosions.remove(&id);
            if self.pending_explosions.is_empty() {
                self.after_day(now, rng, &mut c);
            }
            self.remember(&c);
            return Ok(c);
        }
        self.alive(id)?;
        if let Some(target) = action.target() {
            self.alive(target)?;
        }
        if matches!(self.phase, Phase::Discussion | Phase::Vote) {
            match action {
                Action::Vote { target } => {
                    if self.phase != Phase::Vote
                        || self.vote_block.contains(&id)
                        || target == Some(id)
                    {
                        return Err(Error::Phase);
                    }
                    self.votes.insert(id, target);
                    if !self.rules.anonymous_votes {
                        let shown = self.aliases.get(&id).copied().unwrap_or(id);
                        c.events.push(Event::Public {
                            text: format!("{} ovoz berdi.", self.name(shown)),
                        });
                    }
                }
                Action::Shoot { target } => {
                    if target == id
                        || actor.last_shot_day == self.day
                        || !self.take_item(id, "rifle", &mut c)
                    {
                        return Err(Error::Inventory);
                    }
                    self.players
                        .get_mut(&id)
                        .ok_or(Error::Target)?
                        .last_shot_day = self.day;
                    self.kill(target, "Kunduzgi o‘q.", &mut c);
                    self.check_victory(&mut c);
                }
                Action::Revenge { target } => {
                    if !actor.revenge.contains(&target) {
                        return Err(Error::Target);
                    }
                    self.players
                        .get_mut(&id)
                        .ok_or(Error::Target)?
                        .revenge
                        .clear();
                    self.kill(target, "Sehrgarning qasosi.", &mut c);
                    self.check_victory(&mut c);
                }
                Action::Forgive => {
                    if actor.revenge.is_empty() {
                        return Err(Error::Role);
                    }
                    self.players
                        .get_mut(&id)
                        .ok_or(Error::Target)?
                        .revenge
                        .clear();
                }
                _ => return Err(Error::Phase),
            }
        } else if self.phase == Phase::Night {
            if self.locked.contains(&id) {
                return Err(Error::Locked);
            }
            let valid = match (&action, actor.role) {
                (Action::Attack { target }, Role::Mafia | Role::Don | Role::HiredKiller) => {
                    *target != id && self.alive(*target)?.side != Side::Mafia
                }
                (Action::Attack { target }, Role::Commissioner | Role::Killer | Role::Avenger) => {
                    *target != id
                }
                (Action::Inspect { target }, Role::Commissioner)
                | (Action::CheckCommissioner { target }, Role::Don) => *target != id,
                (Action::Heal { target }, Role::Doctor) => {
                    *target != id || actor.last_self_heal + 1 != self.day || self.day == 1
                }
                (Action::Lawyer { target }, Role::Lawyer) => {
                    self.alive(*target)?.side == Side::Mafia
                }
                (Action::Block { target }, Role::Wanderer)
                | (Action::Watch { target }, Role::Observer | Role::Messenger)
                | (Action::Guard { target }, Role::Guard)
                | (Action::Interview { target }, Role::Journalist)
                | (Action::Burn { target }, Role::Arsonist)
                | (Action::Frame { target }, Role::Conspirator)
                | (Action::Gift { target }, Role::President | Role::Santa)
                | (Action::Steal { target }, Role::Grinch)
                | (
                    Action::HackRole { target }
                    | Action::HackBlock { target }
                    | Action::HackVote { target }
                    | Action::HackLock { target },
                    Role::Hacker,
                ) => *target != id,
                (Action::Diplomat { .. }, Role::Diplomat) => true,
                (Action::Tempt { target }, Role::Seducer) => {
                    *target != id
                        || actor
                            .tempted
                            .iter()
                            .filter(|t| self.alive(**t).is_ok())
                            .count()
                            >= 3
                }
                (Action::Mine { cave }, Role::Miner) => (*cave >= 1) && (*cave <= 10),
                (Action::Trade { target, item }, Role::Merchant) => {
                    *target != id
                        && crate::shop::product(item).is_some_and(|p| p.category != "service")
                }
                (Action::HackObserve, Role::Hacker) => true,
                (Action::Skip, _) => true,
                _ => false,
            };
            if !valid {
                return Err(Error::Role);
            }
            let slot = action.slot(actor.role);
            if matches!(action, Action::Skip) {
                self.actions
                    .retain(|key, _| !key.starts_with(&format!("{id}:")));
            }
            self.actions.insert(format!("{id}:{slot}"), action);
        } else {
            return Err(Error::Phase);
        }
        let p = self.players.get_mut(&id).ok_or(Error::Target)?;
        p.active = true;
        p.missed = 0;
        self.remember(&c);
        Ok(c)
    }

    fn selected(&self, id: Id) -> Vec<Action> {
        self.actions
            .iter()
            .filter(|(key, _)| key.starts_with(&format!("{id}:")))
            .map(|(_, a)| a.clone())
            .collect()
    }
    pub fn tick(&mut self, now: i64, rng: &mut impl Chance) -> Result<Option<Change>, Error> {
        if self.deadline.is_none_or(|d| now < d) {
            return Ok(None);
        }
        let mut c = Change::default();
        match self.phase {
            Phase::Night => {
                self.resolve_night(rng, &mut c);
                self.promote_sergeant(&mut c);
                if !self.check_victory(&mut c) {
                    self.enter(Phase::Discussion, now, self.rules.discussion_seconds);
                    c.events.push(Event::Public {
                        text: "Shahar uyg‘ondi. Muhokama vaqti.".into(),
                    });
                }
            }
            Phase::Discussion => {
                self.enter(Phase::Vote, now, self.rules.vote_seconds);
                self.vote_block = std::mem::take(&mut self.next_vote_block);
                self.aliases.clear();
                let alive: Vec<_> = self
                    .players
                    .values()
                    .filter(|p| p.alive)
                    .map(|p| p.id)
                    .collect();
                for p in self
                    .players
                    .values()
                    .filter(|p| p.alive && p.role == Role::Fraudster)
                {
                    let others: Vec<_> = alive.iter().copied().filter(|id| *id != p.id).collect();
                    if !others.is_empty() {
                        self.aliases.insert(
                            p.id,
                            others[(rng.pick(others.len() as u32) as usize) % others.len()],
                        );
                    }
                }
                c.events.push(Event::Public {
                    text: "Ovoz berish boshlandi.".into(),
                });
            }
            Phase::Vote => {
                let mut counts = BTreeMap::<Option<Id>, u32>::new();
                for (&id, &target) in &self.votes {
                    if let Ok(p) = self.alive(id)
                        && !self.vote_block.contains(&id)
                    {
                        *counts.entry(target).or_default() +=
                            if p.role == Role::Mayor { 2 } else { 1 };
                    }
                }
                let max = counts.values().copied().max().unwrap_or(0);
                let tops: Vec<_> = counts
                    .into_iter()
                    .filter(|(_, n)| *n == max)
                    .map(|(id, _)| id)
                    .collect();
                if tops.len() == 1
                    && let Some(target) = tops[0]
                    && self.alive(target).is_ok()
                {
                    if self.take_item(target, "vote_protection", &mut c) {
                        c.events.push(Event::Public {
                            text: format!("{} ovoz himoyasi bilan omon qoldi.", self.name(target)),
                        });
                    } else {
                        let role = self.players[&target].role;
                        if role == Role::Suicide {
                            self.players
                                .get_mut(&target)
                                .ok_or(Error::Target)?
                                .personal_win = true;
                        }
                        for p in self.players.values_mut() {
                            if p.role == Role::Executioner && p.execution_target == Some(target) {
                                p.personal_win = true;
                            }
                        }
                        self.kill(target, "Kunduzgi ovoz.", &mut c);
                        if role == Role::Kamikaze {
                            self.pending_explosions.insert(target);
                        }
                    }
                } else {
                    c.events.push(Event::Public {
                        text: "Teng ovoz yoki o‘tkazib yuborish: hech kim chiqarilmadi.".into(),
                    });
                }
                self.apply_afk(&mut c, true);
                self.promote_sergeant(&mut c);
                if !self.pending_explosions.is_empty() {
                    self.enter(Phase::Retaliation, now, self.rules.retaliation_seconds);
                } else {
                    self.after_day(now, rng, &mut c);
                }
            }
            Phase::Retaliation => {
                self.pending_explosions.clear();
                self.after_day(now, rng, &mut c);
            }
            Phase::Lobby | Phase::Finished | Phase::Cancelled => return Err(Error::Snapshot),
        }
        self.remember(&c);
        Ok(Some(c))
    }
    fn after_day(&mut self, now: i64, rng: &mut impl Chance, c: &mut Change) {
        if self.check_victory(c) {
            return;
        }
        if self.day >= self.rules.max_days {
            self.finish(Winner::Draw, c);
            return;
        }
        self.day += 1;
        if self.rules.hacker_after_day.is_some_and(|d| self.day > d)
            && !self
                .players
                .values()
                .any(|p| p.alive && p.role == Role::Hacker)
        {
            let civilians: Vec<_> = self
                .players
                .values()
                .filter(|p| p.alive && p.role == Role::Civilian)
                .map(|p| p.id)
                .collect();
            if !civilians.is_empty() {
                self.change_role(
                    civilians[(rng.pick(civilians.len() as u32) as usize) % civilians.len()],
                    Role::Hacker,
                    c,
                );
            }
        }
        self.enter_night(now, rng);
        c.events.push(Event::Public {
            text: "Shahar uxlaydi. Tun boshlandi.".into(),
        });
    }
    fn apply_afk(&mut self, c: &mut Change, vote: bool) {
        if self.rules.afk_limit == 0 {
            return;
        }
        let ids: Vec<_> = self
            .players
            .values()
            .filter(|p| p.alive)
            .map(|p| p.id)
            .collect();
        for id in ids {
            let expected = vote || !self.available_actions(id).is_empty();
            if !expected {
                continue;
            }
            let Some(p) = self.players.get_mut(&id) else {
                continue;
            };
            if !p.active {
                p.missed += 1;
            }
            if p.missed >= self.rules.afk_limit {
                self.kill(id, "AFK.", c);
            }
        }
    }
    fn promote_sergeant(&mut self, c: &mut Change) {
        if !self
            .players
            .values()
            .any(|p| p.alive && p.role == Role::Commissioner)
            && let Some(id) = self
                .players
                .values()
                .find(|p| p.alive && p.role == Role::Sergeant)
                .map(|p| p.id)
        {
            self.change_role(id, Role::Commissioner, c);
        }
    }
    fn resolve_night(&mut self, rng: &mut impl Chance, c: &mut Change) {
        let alive: Vec<_> = self
            .players
            .values()
            .filter(|p| p.alive)
            .map(|p| p.id)
            .collect();
        let mut blocked = self.locked.clone();
        let mut selections = BTreeMap::<Id, Vec<Action>>::new();
        for &id in &alive {
            selections.insert(id, self.selected(id));
        }
        // Blocks are simultaneous: a selected block is effective even if its actor is also blocked.
        for (&actor, actions) in &selections {
            if self.locked.contains(&actor) {
                continue;
            }
            for a in actions {
                match a {
                    Action::Block { target } => {
                        if !self.take_item(*target, "wanderer_protection", c) {
                            blocked.insert(*target);
                        }
                    }
                    Action::HackBlock { target } => {
                        blocked.insert(*target);
                    }
                    _ => {}
                }
            }
        }
        selections.retain(|id, _| !blocked.contains(id));
        let mut protected = BTreeSet::new();
        let mut lawyer = BTreeSet::new();
        let mut framed = BTreeSet::new();
        let mut visits = BTreeMap::<Id, Vec<(Id, Role)>>::new();
        let mut attacks = Vec::<(Id, Id, Role)>::new();
        let mut mafia_votes = BTreeMap::<Id, u32>::new();
        let mut don_target = None;
        for (&id, actions) in &selections {
            let role = self.players[&id].role;
            for a in actions {
                if let Some(target) = a.target() {
                    visits.entry(target).or_default().push((id, role));
                }
                match a {
                    Action::Attack { target } if matches!(role, Role::Mafia | Role::Don) => {
                        *mafia_votes.entry(*target).or_default() += 1;
                        if role == Role::Don {
                            don_target = Some((id, *target));
                        }
                    }
                    Action::Attack { target } => attacks.push((id, *target, role)),
                    Action::Heal { target } => {
                        protected.insert(*target);
                        if *target == id
                            && let Some(p) = self.players.get_mut(&id)
                        {
                            p.last_self_heal = self.day;
                        }
                    }
                    Action::Guard { target } | Action::Diplomat { target } => {
                        protected.insert(*target);
                    }
                    Action::Lawyer { target } => {
                        lawyer.insert(*target);
                    }
                    Action::Frame { target } => {
                        framed.insert(*target);
                    }
                    Action::HackVote { target } => {
                        self.next_vote_block.insert(*target);
                    }
                    Action::HackLock { target } => {
                        self.locked.insert(*target);
                    }
                    _ => {}
                }
            }
        }
        if let Some((id, target)) = don_target {
            attacks.push((id, target, Role::Don));
        } else {
            let max = mafia_votes.values().copied().max().unwrap_or(0);
            let winners: Vec<_> = mafia_votes
                .into_iter()
                .filter(|(_, n)| *n == max)
                .map(|(id, _)| id)
                .collect();
            if winners.len() == 1 {
                let source = selections
                    .keys()
                    .find(|id| self.players[id].role == Role::Mafia)
                    .copied();
                if let Some(source) = source {
                    attacks.push((source, winners[0], Role::Mafia));
                }
            }
        }
        // Remove stolen defenses now; grant them after attacks. A thief cannot
        // activate the newly stolen defense in this same night.
        let mut stolen_items = Vec::new();
        for (&id, actions) in &selections {
            for a in actions {
                if let Action::Steal { target } = a
                    && let Some(code) = self.steal(id, *target, rng, c)
                {
                    stolen_items.push((id, code));
                }
            }
        }
        let mafia_target = attacks
            .iter()
            .find(|(_, _, r)| matches!(r, Role::Mafia | Role::Don))
            .map(|(_, target, _)| *target);
        let mut inspections = Vec::new();
        for (&id, actions) in &selections {
            for a in actions {
                match a {
                    Action::Inspect { target } => {
                        let actual = self.players[target].role;
                        let fake = self.players[target].item("fake_document") > 0;
                        let seen = if fake || lawyer.contains(target) {
                            if fake {
                                self.take_item(*target, "fake_document", c);
                            }
                            Role::Civilian
                        } else if framed.contains(target) {
                            Role::Mafia
                        } else {
                            actual
                        };
                        inspections.push((id, *target, seen));
                    }
                    Action::CheckCommissioner { target } => c.events.push(Event::Private {
                        owner: id,
                        text: format!(
                            "{}: {}",
                            self.name(*target),
                            if self.players[target].role == Role::Commissioner {
                                "Komissar"
                            } else {
                                "Komissar emas"
                            }
                        ),
                    }),
                    Action::HackObserve => c.events.push(Event::Private {
                        owner: id,
                        text: mafia_target.map_or_else(
                            || "Mafia nishon tanlamadi.".into(),
                            |target| format!("Mafia nishoni: {}", self.name(target)),
                        ),
                    }),
                    Action::HackRole { target } => c.events.push(Event::Private {
                        owner: id,
                        text: format!(
                            "{}: {}",
                            self.name(*target),
                            self.players[target].role.code()
                        ),
                    }),
                    Action::Watch { target } if self.players[&id].role == Role::Messenger => {
                        if self.players[target].side == Side::Mafia {
                            c.events.push(Event::Public {
                                text: format!(
                                    "Xabarchi xabari: {} — {}",
                                    self.name(*target),
                                    self.players[target].role.code()
                                ),
                            });
                        }
                    }
                    Action::Watch { target } | Action::Interview { target } => {
                        let with_roles = self.players[&id].role == Role::Journalist;
                        let names = visits.get(target).map_or_else(Vec::new, |list| {
                            list.iter()
                                .map(|(v, r)| {
                                    if with_roles {
                                        format!("{} ({})", self.name(*v), r.code())
                                    } else {
                                        self.name(*v)
                                    }
                                })
                                .collect::<Vec<_>>()
                        });
                        c.events.push(Event::Private {
                            owner: id,
                            text: format!(
                                "{} oldiga kelganlar: {}",
                                self.name(*target),
                                if names.is_empty() {
                                    "hech kim".into()
                                } else {
                                    names.join(", ")
                                }
                            ),
                        });
                    }
                    Action::Gift { target } => {
                        if self.players[&id].role == Role::President {
                            if rng.pick(100) % 100 < 90 {
                                self.credit(
                                    *target,
                                    Currency::Sc,
                                    1 + i64::from(rng.pick(300) % 300),
                                    "president",
                                    c,
                                );
                            } else {
                                self.credit(
                                    *target,
                                    Currency::Diamond,
                                    1 + i64::from(rng.pick(2) % 2),
                                    "president",
                                    c,
                                );
                            }
                        } else if rng.pick(2) % 2 == 0 {
                            let roles: Vec<_> = Role::ALL
                                .into_iter()
                                .filter(|r| !matches!(r, Role::Civilian | Role::Hacker))
                                .collect();
                            let role = roles[(rng.pick(roles.len() as u32) as usize) % roles.len()];
                            if let Some(p) = self.players.get_mut(target) {
                                p.role_queue.push(role);
                            }
                            c.effects.push(Effect::RoleCard {
                                owner: *target,
                                role,
                                delta: 1,
                            });
                        } else {
                            let items = [
                                "protection",
                                "fake_document",
                                "mask",
                                "rifle",
                                "vote_protection",
                                "killer_protection",
                                "wanderer_protection",
                                "gift_protection",
                                "helmet",
                            ];
                            let item = items[(rng.pick(items.len() as u32) as usize) % items.len()];
                            self.add_item(*target, item, c);
                        }
                    }
                    Action::Mine { cave } => match self.caves[usize::from(*cave) - 1] {
                        Cave::Death => {
                            if !self.take_item(id, "helmet", c) {
                                self.kill(id, "Konchining o‘lim g‘ori.", c);
                            }
                        }
                        Cave::Diamond => self.credit(id, Currency::Diamond, 1, "miner", c),
                        Cave::Sc(amount) => self.credit(id, Currency::Sc, amount, "miner", c),
                    },
                    Action::Burn { target } => attacks.push((id, *target, Role::Arsonist)),
                    Action::Tempt { target } => {
                        if *target == id {
                            let alive_targets: Vec<_> = self.players[&id]
                                .tempted
                                .iter()
                                .copied()
                                .filter(|target| self.alive(*target).is_ok())
                                .take(3)
                                .collect();
                            if alive_targets.len() == 3 {
                                if let Some(p) = self.players.get_mut(&id) {
                                    p.personal_win = true;
                                }
                                for target in alive_targets {
                                    self.kill(target, "Vasvasachi.", c);
                                }
                                self.kill(id, "Vasvasachining shaxsiy g‘alabasi.", c);
                            }
                        } else if self.players[target].role != Role::HiredKiller
                            && let Some(p) = self.players.get_mut(&id)
                        {
                            p.tempted.insert(*target);
                        }
                    }
                    Action::Trade { target, item } => c.effects.push(Effect::TradeOffer {
                        seller: id,
                        buyer: *target,
                        item: item.clone(),
                    }),
                    _ => {}
                }
            }
        }
        for (source, target, role) in attacks {
            let before = self.alive(target).is_ok();
            self.hit(
                Attack {
                    source,
                    target,
                    role,
                    reflections: 0,
                },
                &protected,
                rng,
                c,
            );
            if before
                && self.alive(target).is_err()
                && role == Role::Arsonist
                && let Some(p) = self.players.get_mut(&source)
            {
                p.burns += 1;
                if p.burns >= 3 {
                    p.personal_win = true;
                }
            }
        }
        for (source, target, role) in inspections {
            let recipients: Vec<_> = self
                .players
                .values()
                .filter(|p| p.alive && (p.id == source || p.role == Role::Sergeant))
                .map(|p| p.id)
                .collect();
            for recipient in recipients {
                c.events.push(Event::Private {
                    owner: recipient,
                    text: format!("Tekshiruv: {} — {}", self.name(target), role.code()),
                });
            }
        }
        for (owner, code) in stolen_items {
            self.add_item(owner, &code, c);
        }
        self.apply_afk(c, false);
    }
    fn steal(
        &mut self,
        source: Id,
        target: Id,
        rng: &mut impl Chance,
        c: &mut Change,
    ) -> Option<String> {
        if self.take_item(target, "gift_protection", c) {
            c.events.push(Event::Private {
                owner: target,
                text: "Sovg‘a himoyasi Grinchni to‘xtatdi.".into(),
            });
            return None;
        }
        let available: Vec<_> = self.players[&target]
            .inventory
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(code, _)| code.clone())
            .collect();
        if !available.is_empty() {
            let code = &available[(rng.pick(available.len() as u32) as usize) % available.len()];
            if self.take_item(target, code, c) {
                return Some(code.clone());
            }
            return None;
        }
        if !self.players[&target].role_queue.is_empty() {
            let role = self.players.get_mut(&target)?.role_queue.remove(0);
            self.players.get_mut(&source)?.role_queue.push(role);
            c.effects.extend([
                Effect::RoleCard {
                    owner: target,
                    role,
                    delta: -1,
                },
                Effect::RoleCard {
                    owner: source,
                    role,
                    delta: 1,
                },
            ]);
            return None;
        }
        let (currency, amount) = if self.players[&target].diamonds > 0 {
            (Currency::Diamond, 1)
        } else {
            (Currency::Sc, self.players[&target].sc.min(50))
        };
        if amount > 0 {
            match currency {
                Currency::Sc => {
                    self.players.get_mut(&target)?.sc -= amount;
                    self.players.get_mut(&source)?.sc += amount;
                }
                Currency::Diamond => {
                    self.players.get_mut(&target)?.diamonds -= amount;
                    self.players.get_mut(&source)?.diamonds += amount;
                }
            }
            c.effects.push(Effect::Transfer {
                from: target,
                to: Some(source),
                currency,
                amount,
                reason: "grinch".into(),
            });
        }
        None
    }
    fn hit(
        &mut self,
        attack: Attack,
        protected: &BTreeSet<Id>,
        rng: &mut impl Chance,
        c: &mut Change,
    ) {
        let Attack {
            source,
            target,
            role: attacking,
            reflections: depth,
        } = attack;
        if depth > 3 || self.alive(target).is_err() {
            return;
        }
        let role = self.players[&target].role;
        if attacking == Role::HiredKiller && role == Role::Commissioner {
            self.kill(source, "Komissarga hujum qilgan Yollanma qotil.", c);
            return;
        }
        if role == Role::HiredKiller {
            return;
        }
        if role == Role::Mirror {
            if self.alive(source).is_ok()
                && source != target
                && self.players[&source].role != Role::Mirror
            {
                self.hit(
                    Attack {
                        source: target,
                        target: source,
                        role: Role::Mirror,
                        reflections: depth + 1,
                    },
                    &BTreeSet::new(),
                    rng,
                    c,
                );
            }
            return;
        }
        if role == Role::Werewolf {
            if attacking.mafia() {
                self.change_role(target, Role::Mafia, c);
                return;
            }
            if attacking == Role::Commissioner {
                self.change_role(target, Role::Civilian, c);
                return;
            }
        }
        if role == Role::Magician && !self.players[&target].magic_used {
            let Some(p) = self.players.get_mut(&target) else {
                return;
            };
            p.magic_used = true;
            p.revenge.insert(source);
            c.events.push(Event::Private {
                owner: target,
                text: "Sehr bilan omon qoldingiz. Qasos yoki kechirishni tanlang.".into(),
            });
            return;
        }
        if role == Role::Lucky && rng.pick(2) % 2 == 0 {
            return;
        }
        if attacking != Role::HiredKiller {
            if protected.contains(&target) {
                return;
            }
            if attacking == Role::Killer && self.take_item(target, "killer_protection", c) {
                return;
            }
            if self.take_item(target, "protection", c) {
                return;
            }
        }
        self.kill(target, "Tungi hujum.", c);
        if attacking == Role::Avenger && self.players[&target].side != Side::Mafia {
            self.kill(source, "Begunohga o‘q uzgan Qasoskor.", c);
        }
    }
    fn check_victory(&mut self, c: &mut Change) -> bool {
        if matches!(self.phase, Phase::Finished | Phase::Cancelled) {
            return true;
        }
        let living: Vec<_> = self.players.values().filter(|p| p.alive).collect();
        let mafia = living.iter().filter(|p| p.side == Side::Mafia).count();
        let killer = living.iter().any(|p| p.role == Role::Killer);
        let hostile_arsonist = living
            .iter()
            .any(|p| p.role == Role::Arsonist && !p.personal_win);
        let winner = if living.is_empty() {
            Some(Winner::Draw)
        } else if killer && living.len() <= 2 {
            Some(Winner::Killer)
        } else if mafia > 0 && mafia * 2 >= living.len() {
            Some(Winner::Mafia)
        } else if mafia == 0 && !killer && !hostile_arsonist {
            Some(Winner::Town)
        } else {
            None
        };
        if let Some(winner) = winner {
            self.finish(winner, c);
            true
        } else {
            false
        }
    }
    fn finish(&mut self, winner: Winner, c: &mut Change) {
        self.phase = Phase::Finished;
        self.winner = Some(winner);
        self.deadline = None;
        self.revision += 1;
        self.actions.clear();
        self.votes.clear();
        c.events.push(Event::Public {
            text: match winner {
                Winner::Town => "Aholi g‘alaba qozondi!",
                Winner::Mafia => "Mafia g‘alaba qozondi!",
                Winner::Killer => "Qotil yakka g‘alaba qozondi!",
                Winner::Draw => "O‘yin durang tugadi.",
            }
            .into(),
        });
    }
    pub fn winners(&self) -> Vec<Id> {
        let Some(winner) = self.winner else {
            return vec![];
        };
        self.players
            .values()
            .filter(|p| {
                p.personal_win
                    || match p.role {
                        Role::Suicide | Role::Arsonist | Role::Seducer => false,
                        Role::Killer => winner == Winner::Killer && p.alive,
                        Role::President
                        | Role::Miner
                        | Role::Merchant
                        | Role::Magician
                        | Role::Fraudster
                        | Role::Mirror
                        | Role::Santa
                        | Role::Grinch
                        | Role::Hacker => p.alive && winner != Winner::Draw,
                        _ => match p.side {
                            Side::Mafia => winner == Winner::Mafia,
                            Side::Town => winner == Winner::Town,
                            Side::Neutral => false,
                        },
                    }
            })
            .map(|p| p.id)
            .collect()
    }
    pub fn leave(&mut self, id: Id, now: i64, rng: &mut impl Chance) -> Result<Change, Error> {
        if self.phase == Phase::Lobby {
            self.players.remove(&id).ok_or(Error::Target)?;
            return Ok(Change::default());
        }
        self.alive(id)?;
        let mut c = Change::default();
        self.kill(id, "O‘yindan chiqdi.", &mut c);
        self.promote_sergeant(&mut c);
        self.pending_explosions.remove(&id);
        if self.phase == Phase::Retaliation && self.pending_explosions.is_empty() {
            self.after_day(now, rng, &mut c);
        } else {
            self.check_victory(&mut c);
        }
        self.remember(&c);
        Ok(c)
    }
    pub fn cancel(&mut self) -> Change {
        if matches!(self.phase, Phase::Finished | Phase::Cancelled) {
            return Change::default();
        }
        self.phase = Phase::Cancelled;
        self.deadline = None;
        self.revision += 1;
        let c = Change {
            events: vec![Event::Public {
                text: "O‘yin bekor qilindi.".into(),
            }],
            effects: vec![],
        };
        self.remember(&c);
        c
    }
    pub fn view(&self, viewer: Id) -> serde_json::Value {
        let own = self.players.get(&viewer);
        let ended = matches!(self.phase, Phase::Finished);
        let mafia = own.is_some_and(|p| p.side == Side::Mafia);
        let events = self
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Public { text } => Some(text.clone()),
                Event::Private { owner, text } if *owner == viewer => Some(text.clone()),
                Event::Mafia { text } if mafia => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let players=self.players.values().map(|p|serde_json::json!({"id":p.id.to_string(),"name":p.name,"alive":p.alive,"role":if ended{Some(p.role.code())}else{None}})).collect::<Vec<_>>();
        serde_json::json!({"phase":self.phase,"day":self.day,"revision":self.revision,"deadline":self.deadline,"players":players,"own_side":own.map(|p|p.side),"own_role":if self.phase!=Phase::Lobby{own.map(|p|p.role.code())}else{None},"teammates":if mafia{self.players.values().filter(|p|p.side==Side::Mafia&&p.id!=viewer).map(|p|p.id.to_string()).collect::<Vec<_>>()}else{vec![]},"actions":self.available_actions(viewer),"events":events,"winner":self.winner,"winners":if ended{self.winners()}else{vec![]},"revenge_targets":own.map(|p|p.revenge.iter().map(|id|id.to_string()).collect::<Vec<_>>()).unwrap_or_default(),"locked":self.locked.contains(&viewer)})
    }
    pub fn snapshot(&self) -> Result<serde_json::Value, Error> {
        serde_json::to_value(self).map_err(|_| Error::Snapshot)
    }
    pub fn restore(value: serde_json::Value) -> Result<Self, Error> {
        let g: Self = serde_json::from_value(value).map_err(|_| Error::Snapshot)?;
        if g.version != 1
            || !g.rules.valid()
            || g.players.len() > 40
            || g.players.iter().any(|(id, p)| {
                *id <= 0
                    || *id != p.id
                    || p.inventory.values().any(|n| *n < 0)
                    || p.sc < 0
                    || p.diamonds < 0
            })
            || matches!(g.phase, Phase::Lobby | Phase::Finished | Phase::Cancelled)
                != g.deadline.is_none()
            || (g.phase == Phase::Finished) != g.winner.is_some()
            || (g.phase == Phase::Night && g.caves.len() != 10)
        {
            return Err(Error::Snapshot);
        }
        Ok(g)
    }
}

#[cfg(test)]
#[path = "city_tests.rs"]
mod tests;

/// Initial composition follows the visible shop thresholds. Exact source composition
/// is not exposed; callers may supply a tested group-specific assignment instead.
pub fn default_roster(
    ids: &[Id],
    queued: &BTreeMap<Id, Vec<Role>>,
    rng: &mut impl Chance,
) -> BTreeMap<Id, Role> {
    let n = ids.len();
    let mut roles: Vec<_> = Role::ALL
        .into_iter()
        .filter(|r| !matches!(r, Role::Civilian | Role::Hacker) && r.minimum() <= n)
        .collect();
    while roles.len() < n {
        let mafia = roles.iter().filter(|r| r.mafia()).count();
        roles.push(if mafia < (n / 5).max(1) {
            Role::Mafia
        } else {
            Role::Civilian
        });
    }
    roles.truncate(n);
    let mut assignment = BTreeMap::new();
    let mut remaining = ids.to_vec();
    for &id in ids {
        if let Some(queue) = queued.get(&id)
            && let Some(role) = queue.iter().copied().find(|r| r.minimum() <= n)
            && let Some(index) = roles.iter().position(|r| *r == role)
        {
            assignment.insert(id, roles.remove(index));
            remaining.retain(|p| *p != id);
        }
    }
    for i in (1..roles.len()).rev() {
        let j = (rng.pick((i + 1) as u32) as usize) % (i + 1);
        roles.swap(i, j);
    }
    for (id, role) in remaining.into_iter().zip(roles) {
        assignment.insert(id, role);
    }
    assignment
}
