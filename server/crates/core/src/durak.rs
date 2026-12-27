//! 6 Krit / Durak: 36 karta, qo'lda 6 ta, 2–4 o'yinchi.
//!
//! Qoidalar manbasi: outputs/KartaXona-TZ.md, 12-bo'lim. Standart variant —
//! ustiga tashlash (podkidnoy), qo'shimcha variant — o'tkazish (perevodnoy).
//! Bu yerda navbat qat'iy emas: hujumchilar va himoyachi bir vaqtda harakat
//! qilishi mumkin, shuning uchun har bir harakat o'yinchining roliga qarab
//! tekshiriladi. Server harakatlarni bitta navbatga (stol jarayoniga) qo'yadi.

use crate::ai::{redeal, Dice};
use crate::card::{is_full_deck, Card, Suit};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fmt;

pub const HAND_SIZE: usize = 6;
/// Tarqatishdagi birinchi hujum chegarasi.
pub const FIRST_ROUND_CAP: usize = 5;
/// Keyingi hujumlar chegarasi.
pub const ROUND_CAP: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DurakConfig {
    /// 2, 3 yoki 4 o'yinchi.
    pub players: usize,
    /// O'tkazish varianti (perevodnoy).
    pub passing: bool,
}

impl Default for DurakConfig {
    fn default() -> Self {
        DurakConfig { players: 2, passing: false }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DurakAction {
    /// Birinchi hujum yoki ustiga tashlash. Birinchi hujumda kartalar bir xil
    /// qiymatda bo'ladi, ustiga tashlashda har bir karta qiymati stolda bo'lishi kerak.
    Attack(Vec<Card>),
    /// Himoyachi stoldagi `attack` kartasini `with` bilan yopadi.
    Beat { attack: Card, with: Card },
    /// O'tkazish: himoya boshlanmasdan bir xil qiymatli karta qo'yib, hujumni
    /// keyingi o'yinchiga o'tkazish.
    Transfer(Vec<Card>),
    /// «Olaman».
    Take,
    /// «Bito» yoki «boshqa qo'shmayman».
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DurakError {
    BadConfig(&'static str),
    BadDeck,
    GameOver,
    NoSuchSeat,
    NotYourRole,
    EmptyMove,
    DuplicateCard,
    CardNotInHand(Card),
    MixedRanks,
    RankNotOnTable(Card),
    TooManyCards { limit: usize },
    TableEmpty,
    AlreadyBeaten(Card),
    NotOnTable(Card),
    CannotBeat { attack: Card, with: Card },
    PassingDisabled,
    DefenceStarted,
    NextCannotTake,
    AlreadyTaking,
    NothingToTake,
    NotAllBeaten,
}

impl fmt::Display for DurakError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DurakError::BadConfig(why) => write!(f, "noto'g'ri sozlama: {why}"),
            DurakError::BadDeck => write!(f, "dasta 36 ta takrorsiz kartadan iborat bo'lishi kerak"),
            DurakError::GameOver => write!(f, "o'yin tugagan"),
            DurakError::NoSuchSeat => write!(f, "bunday o'rin yo'q"),
            DurakError::NotYourRole => write!(f, "hozir bu harakat sizga tegishli emas"),
            DurakError::EmptyMove => write!(f, "kamida bitta karta tanlang"),
            DurakError::DuplicateCard => write!(f, "bitta karta ikki marta tanlangan"),
            DurakError::CardNotInHand(c) => write!(f, "{c} qo'lingizda yo'q"),
            DurakError::MixedRanks => write!(f, "bir xil qiymatdagi kartalar bilan yuriladi"),
            DurakError::RankNotOnTable(c) => write!(f, "{c} qiymati stolda yo'q"),
            DurakError::TooManyCards { limit } => write!(f, "bu hujumda ko'pi bilan {limit} ta karta"),
            DurakError::TableEmpty => write!(f, "stolda karta yo'q"),
            DurakError::AlreadyBeaten(c) => write!(f, "{c} allaqachon yopilgan"),
            DurakError::NotOnTable(c) => write!(f, "{c} stolda yo'q"),
            DurakError::CannotBeat { attack, with } => write!(f, "{with} bilan {attack} ni yopib bo'lmaydi"),
            DurakError::PassingDisabled => write!(f, "bu stolda o'tkazish yo'q"),
            DurakError::DefenceStarted => write!(f, "himoya boshlangan, endi o'tkazib bo'lmaydi"),
            DurakError::NextCannotTake => write!(f, "keyingi o'yinchida kartalar yetarli emas"),
            DurakError::AlreadyTaking => write!(f, "himoyachi kartalarni olyapti"),
            DurakError::NothingToTake => write!(f, "hamma karta yopilgan"),
            DurakError::NotAllBeaten => write!(f, "hali yopilmagan karta bor"),
        }
    }
}

impl std::error::Error for DurakError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundOutcome {
    /// Hamma karta yopildi, kartalar o'yindan chiqdi.
    Discarded,
    /// Himoyachi kartalarni oldi.
    Taken { seat: usize, count: usize },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DurakEvent {
    Attacked {
        seat: usize,
        cards: Vec<Card>,
    },
    Beaten {
        attack: Card,
        with: Card,
    },
    Transferred {
        from: usize,
        to: usize,
        cards: Vec<Card>,
    },
    Taking {
        seat: usize,
    },
    Done {
        seat: usize,
    },
    RoundEnded {
        outcome: RoundOutcome,
        drawn: Vec<usize>,
    },
    PlayerOut {
        seat: usize,
    },
    NewRound {
        attacker: usize,
        defender: usize,
        limit: usize,
    },
    /// `loser: None` — durang.
    GameOver {
        loser: Option<usize>,
    },
}

/// Bitta kartaning boshqasini yopishi: o'sha mastdagi kattaroq yoki kozir.
pub fn beats(with: Card, attack: Card, trump: Suit) -> bool {
    if with.suit == attack.suit {
        with.rank > attack.rank
    } else {
        with.suit == trump
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pair {
    pub attack: Card,
    pub defense: Option<Card>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Durak {
    pub(crate) config: DurakConfig,
    pub(crate) trump_card: Card,
    pub(crate) hands: Vec<Vec<Card>>,
    pub(crate) stock: VecDeque<Card>,
    pub(crate) table: Vec<Pair>,
    pub(crate) attacker: usize,
    /// Raundni boshlagan: o'tkazilsa ham dastadan birinchi bo'lib shu oladi.
    #[serde(default)]
    pub(crate) opener: Option<usize>,
    pub(crate) defender: usize,
    pub(crate) limit: usize,
    pub(crate) taking: bool,
    pub(crate) done: Vec<bool>,
    pub(crate) out: Vec<bool>,
    pub(crate) first_round: bool,
    pub(crate) discarded: usize,
    pub(crate) finished: bool,
    pub(crate) loser: Option<usize>,
    /// Tugagan raundlar soni va oxirgisining stoli: mijoz oxirgi kartani ham ko'rsatadi
    /// (himoyachi oxirgi kartani yopganda raund shu zahoti tugaydi va stol bo'shaydi).
    #[serde(default)]
    pub(crate) rounds: u32,
    #[serde(default)]
    pub(crate) last_table: Vec<Pair>,
    #[serde(default)]
    pub(crate) last_taker: Option<usize>,
    /// Raundni tugatgan harakatni kim qilgan.
    #[serde(default)]
    pub(crate) last_by: Option<usize>,
    /// Stoldan ochiq olingan kartalar: qo'lda turganicha hamma kimda ekanini eslab qolishi mumkin.
    #[serde(default)]
    pub(crate) open: Vec<Card>,
}

impl Durak {
    /// Yangi o'yin. Kartalar birma-bir beriladi, keyingi karta kozirni
    /// belgilaydi va dastaning ostiga qo'yiladi. `first_attacker` berilmasa,
    /// eng kichik kozir egasi boshlaydi.
    pub fn new(config: DurakConfig, deck: Vec<Card>, first_attacker: Option<usize>) -> Result<Durak, DurakError> {
        if !(2..=4).contains(&config.players) {
            return Err(DurakError::BadConfig("o'yinchilar soni 2, 3 yoki 4 bo'lishi kerak"));
        }
        if !is_full_deck(&deck) {
            return Err(DurakError::BadDeck);
        }
        let n = config.players;
        if first_attacker.is_some_and(|s| s >= n) {
            return Err(DurakError::NoSuchSeat);
        }
        let mut stock: VecDeque<Card> = deck.into();
        let mut hands = vec![Vec::with_capacity(HAND_SIZE); n];
        for _ in 0..HAND_SIZE {
            for hand in hands.iter_mut() {
                hand.push(stock.pop_front().expect("36 karta yetadi"));
            }
        }
        let trump_card = stock.pop_front().expect("36 karta yetadi");
        stock.push_back(trump_card);
        let trump = trump_card.suit;
        let attacker = first_attacker.unwrap_or_else(|| {
            hands
                .iter()
                .enumerate()
                .flat_map(|(s, h)| h.iter().filter(|c| c.suit == trump).map(move |c| (c.rank, s)))
                .min()
                .map(|(_, s)| s)
                .unwrap_or(0)
        });
        let mut game = Durak {
            config,
            trump_card,
            hands,
            stock,
            table: Vec::new(),
            attacker,
            opener: None,
            defender: attacker,
            limit: 0,
            taking: false,
            done: vec![false; n],
            out: vec![false; n],
            first_round: true,
            discarded: 0,
            finished: false,
            loser: None,
            rounds: 0,
            last_table: Vec::new(),
            last_taker: None,
            last_by: None,
            open: Vec::new(),
        };
        game.start_round(attacker);
        Ok(game)
    }

    pub fn config(&self) -> DurakConfig {
        self.config
    }
    pub fn trump(&self) -> Suit {
        self.trump_card.suit
    }
    pub fn trump_card(&self) -> Card {
        self.trump_card
    }
    pub fn hand(&self, seat: usize) -> &[Card] {
        &self.hands[seat]
    }
    pub fn stock_len(&self) -> usize {
        self.stock.len()
    }
    pub fn table(&self) -> &[Pair] {
        &self.table
    }
    pub fn attacker(&self) -> usize {
        self.attacker
    }
    pub fn defender(&self) -> usize {
        self.defender
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn is_taking(&self) -> bool {
        self.taking
    }
    pub fn is_finished(&self) -> bool {
        self.finished
    }
    pub fn loser(&self) -> Option<usize> {
        self.loser
    }
    pub fn is_out(&self, seat: usize) -> bool {
        self.out[seat]
    }
    pub fn discarded(&self) -> usize {
        self.discarded
    }

    /// O'yin kimning javobini kutayapti. Taymer va mijozdagi "navbat"
    /// belgisi shundan olinadi. Himoya paytida hujumchilar ham karta
    /// qo'shishi mumkin, lekin o'yin ularni kutmaydi.
    pub fn awaiting(&self) -> Vec<usize> {
        if self.finished {
            return Vec::new();
        }
        if self.table.is_empty() {
            return vec![self.attacker];
        }
        if !self.taking && !self.all_beaten() {
            return vec![self.defender];
        }
        (0..self.config.players)
            .filter(|&s| self.is_attacker_side(s) && !self.done[s] && !self.needs_no_answer(s))
            .collect()
    }

    fn next_active(&self, seat: usize) -> usize {
        let n = self.config.players;
        let mut s = (seat + 1) % n;
        while self.out[s] && s != seat {
            s = (s + 1) % n;
        }
        s
    }

    fn start_round(&mut self, attacker: usize) {
        self.attacker = attacker;
        self.opener = Some(attacker);
        self.defender = self.next_active(attacker);
        let cap = if self.first_round { FIRST_ROUND_CAP } else { ROUND_CAP };
        self.limit = cap.min(self.hands[self.defender].len());
        self.table.clear();
        self.taking = false;
        self.done = vec![false; self.config.players];
    }

    fn cap(&self) -> usize {
        if self.first_round {
            FIRST_ROUND_CAP
        } else {
            ROUND_CAP
        }
    }

    fn all_beaten(&self) -> bool {
        self.table.iter().all(|p| p.defense.is_some())
    }

    fn on_table(&self, card: Card) -> bool {
        self.table.iter().any(|p| p.attack.rank == card.rank || p.defense.is_some_and(|d| d.rank == card.rank))
    }

    /// Bu o'yinchi hozir hujumchi sifatida qatnasha oladimi: himoyachiga faqat ikki yonidagi
    /// o'yinchi (yurgan va himoyachidan keyingi) tashlaydi. To'rt kishida qarshisidagi kutadi.
    fn is_attacker_side(&self, seat: usize) -> bool {
        seat != self.defender
            && !self.out[seat]
            && (self.next_active(seat) == self.defender || self.next_active(self.defender) == seat)
    }

    /// O'yinchi qo'shishni kutmasa ham bo'ladigan holat: qo'li bo'sh yoki
    /// chegara to'lgan. Qo'lida mos karta bor-yo'qligi bu yerda hisobga
    /// olinmaydi, aks holda raqiblarga yashirin ma'lumot ochiladi.
    fn needs_no_answer(&self, seat: usize) -> bool {
        self.hands[seat].is_empty() || self.table.len() >= self.limit
    }

    fn check_cards(&self, seat: usize, cards: &[Card]) -> Result<(), DurakError> {
        if cards.is_empty() {
            return Err(DurakError::EmptyMove);
        }
        for (i, c) in cards.iter().enumerate() {
            if cards[..i].contains(c) {
                return Err(DurakError::DuplicateCard);
            }
            if !self.hands[seat].contains(c) {
                return Err(DurakError::CardNotInHand(*c));
            }
        }
        Ok(())
    }

    /// Harakat qilish.
    pub fn act(&mut self, seat: usize, action: DurakAction) -> Result<Vec<DurakEvent>, DurakError> {
        if self.finished {
            return Err(DurakError::GameOver);
        }
        if seat >= self.config.players {
            return Err(DurakError::NoSuchSeat);
        }
        if self.out[seat] {
            return Err(DurakError::NotYourRole);
        }
        let mut events = match action {
            DurakAction::Attack(cards) => self.attack(seat, cards)?,
            DurakAction::Beat { attack, with } => self.beat(seat, attack, with)?,
            DurakAction::Transfer(cards) => self.transfer(seat, cards)?,
            DurakAction::Take => self.take(seat)?,
            DurakAction::Done => self.declare_done(seat)?,
        };
        let ended = self.maybe_end_round();
        if !ended.is_empty() {
            self.last_by = Some(seat);
        }
        events.extend(ended);
        Ok(events)
    }

    fn attack(&mut self, seat: usize, cards: Vec<Card>) -> Result<Vec<DurakEvent>, DurakError> {
        self.check_cards(seat, &cards)?;
        if self.table.is_empty() {
            if seat != self.attacker {
                return Err(DurakError::NotYourRole);
            }
            if cards.iter().any(|c| c.rank != cards[0].rank) {
                return Err(DurakError::MixedRanks);
            }
        } else {
            if !self.is_attacker_side(seat) {
                return Err(DurakError::NotYourRole);
            }
            if let Some(c) = cards.iter().find(|c| !self.on_table(**c)) {
                return Err(DurakError::RankNotOnTable(*c));
            }
        }
        if self.table.len() + cards.len() > self.limit {
            return Err(DurakError::TooManyCards { limit: self.limit });
        }
        self.hands[seat].retain(|c| !cards.contains(c));
        self.table.extend(cards.iter().map(|&attack| Pair { attack, defense: None }));
        self.done = vec![false; self.config.players];
        Ok(vec![DurakEvent::Attacked { seat, cards }])
    }

    fn beat(&mut self, seat: usize, attack: Card, with: Card) -> Result<Vec<DurakEvent>, DurakError> {
        if seat != self.defender {
            return Err(DurakError::NotYourRole);
        }
        if self.taking {
            return Err(DurakError::AlreadyTaking);
        }
        self.check_cards(seat, &[with])?;
        let trump = self.trump();
        let pair = self.table.iter_mut().find(|p| p.attack == attack).ok_or(DurakError::NotOnTable(attack))?;
        if pair.defense.is_some() {
            return Err(DurakError::AlreadyBeaten(attack));
        }
        if !beats(with, attack, trump) {
            return Err(DurakError::CannotBeat { attack, with });
        }
        pair.defense = Some(with);
        self.hands[seat].retain(|c| *c != with);
        self.done = vec![false; self.config.players];
        Ok(vec![DurakEvent::Beaten { attack, with }])
    }

    fn transfer(&mut self, seat: usize, cards: Vec<Card>) -> Result<Vec<DurakEvent>, DurakError> {
        if !self.config.passing {
            return Err(DurakError::PassingDisabled);
        }
        if seat != self.defender {
            return Err(DurakError::NotYourRole);
        }
        if self.taking {
            return Err(DurakError::AlreadyTaking);
        }
        if self.table.is_empty() {
            return Err(DurakError::TableEmpty);
        }
        if self.table.iter().any(|p| p.defense.is_some()) {
            return Err(DurakError::DefenceStarted);
        }
        self.check_cards(seat, &cards)?;
        let rank = self.table[0].attack.rank;
        if let Some(c) = cards.iter().find(|c| c.rank != rank) {
            return Err(DurakError::RankNotOnTable(*c));
        }
        let to = self.next_active(seat);
        let total = self.table.len() + cards.len();
        if total > self.cap() {
            return Err(DurakError::TooManyCards { limit: self.cap() });
        }
        if self.hands[to].len() < total {
            return Err(DurakError::NextCannotTake);
        }
        self.hands[seat].retain(|c| !cards.contains(c));
        self.table.extend(cards.iter().map(|&attack| Pair { attack, defense: None }));
        self.attacker = seat;
        self.defender = to;
        self.limit = self.cap().min(self.hands[to].len());
        self.done = vec![false; self.config.players];
        Ok(vec![DurakEvent::Transferred { from: seat, to, cards }])
    }

    fn take(&mut self, seat: usize) -> Result<Vec<DurakEvent>, DurakError> {
        if seat != self.defender {
            return Err(DurakError::NotYourRole);
        }
        if self.taking {
            return Err(DurakError::AlreadyTaking);
        }
        if self.table.is_empty() {
            return Err(DurakError::TableEmpty);
        }
        if self.all_beaten() {
            return Err(DurakError::NothingToTake);
        }
        self.taking = true;
        self.done = vec![false; self.config.players];
        Ok(vec![DurakEvent::Taking { seat }])
    }

    fn declare_done(&mut self, seat: usize) -> Result<Vec<DurakEvent>, DurakError> {
        if !self.is_attacker_side(seat) {
            return Err(DurakError::NotYourRole);
        }
        if self.table.is_empty() {
            return Err(DurakError::TableEmpty);
        }
        if !self.taking && !self.all_beaten() {
            return Err(DurakError::NotAllBeaten);
        }
        self.done[seat] = true;
        Ok(vec![DurakEvent::Done { seat }])
    }

    fn maybe_end_round(&mut self) -> Vec<DurakEvent> {
        if self.table.is_empty() || !(self.taking || self.all_beaten()) {
            return Vec::new();
        }
        let n = self.config.players;
        let everyone_answered =
            (0..n).filter(|&s| self.is_attacker_side(s)).all(|s| self.done[s] || self.needs_no_answer(s));
        if !everyone_answered {
            return Vec::new();
        }
        self.end_round()
    }

    fn end_round(&mut self) -> Vec<DurakEvent> {
        let n = self.config.players;
        self.rounds += 1;
        self.last_table = self.table.clone();
        self.last_taker = self.taking.then_some(self.defender);
        let cards: Vec<Card> = self.table.drain(..).flat_map(|p| std::iter::once(p.attack).chain(p.defense)).collect();
        let defender = self.defender;
        let outcome = if self.taking {
            let count = cards.len();
            self.open.retain(|c| !cards.contains(c));
            self.open.extend(&cards);
            self.hands[defender].extend(cards);
            RoundOutcome::Taken { seat: defender, count }
        } else {
            self.discarded += cards.len();
            RoundOutcome::Discarded
        };

        // Avval raundni boshlagan, keyin qolganlar navbat bilan, oxirida himoyachi. Hujum aylanib boshlaganning
        // o'ziga qaytgan bo'lsa ham u birinchi oladi.
        let first = self.opener.unwrap_or(self.attacker);
        let mut order: Vec<usize> = (0..n).map(|k| (first + k) % n).collect();
        if defender != first {
            order.retain(|&x| x != defender);
            order.push(defender);
        }
        let mut drawn = vec![0; n];
        for seat in order {
            if self.out[seat] {
                continue;
            }
            while self.hands[seat].len() < HAND_SIZE {
                match self.stock.pop_front() {
                    Some(card) => {
                        self.hands[seat].push(card);
                        drawn[seat] += 1;
                    }
                    None => break,
                }
            }
        }

        let mut events = vec![DurakEvent::RoundEnded { outcome: outcome.clone(), drawn }];
        if self.stock.is_empty() {
            for seat in 0..n {
                if !self.out[seat] && self.hands[seat].is_empty() {
                    self.out[seat] = true;
                    events.push(DurakEvent::PlayerOut { seat });
                }
            }
        }
        self.first_round = false;

        let remaining: Vec<usize> = (0..n).filter(|&s| !self.out[s]).collect();
        if remaining.len() <= 1 {
            self.finished = true;
            self.loser = remaining.first().copied();
            events.push(DurakEvent::GameOver { loser: self.loser });
            return events;
        }

        let mut next = match outcome {
            RoundOutcome::Taken { .. } => (defender + 1) % n,
            RoundOutcome::Discarded => defender,
        };
        while self.out[next] {
            next = (next + 1) % n;
        }
        self.start_round(next);
        events.push(DurakEvent::NewRound { attacker: self.attacker, defender: self.defender, limit: self.limit });
        events
    }

    /// Shu o'rinda o'tirgan odam ko'z oldiga keltira oladigan holat: unga ko'rinmaydigan hamma karta
    /// (raqiblar qo'li va dasta) qaytadan tasodifiy taqsimlanadi. Haqiqiy joylashuv oshkor bo'lmaydi.
    pub fn imagine(&self, seat: usize, dice: &mut Dice) -> Durak {
        let mut g = self.clone();
        let (trump_card, open) = (self.trump_card, &self.open);
        let others = g.hands.iter_mut().enumerate().filter(|(s, _)| *s != seat).flat_map(|(_, h)| h.iter_mut());
        redeal(others.chain(g.stock.iter_mut()), |c| c == trump_card || open.contains(&c), dice);
        g
    }

    /// Bitta o'yinchiga yuboriladigan holat. Boshqalarning qo'li yuborilmaydi.
    pub fn view(&self, viewer: usize) -> DurakView {
        DurakView {
            seat: viewer,
            passing: self.config.passing,
            hand: self.hands.get(viewer).cloned().unwrap_or_default(),
            hand_counts: self.hands.iter().map(Vec::len).collect(),
            trump_card: self.trump_card,
            stock: self.stock.len(),
            table: self.table.clone(),
            attacker: self.attacker,
            opener: self.opener.unwrap_or(self.attacker),
            defender: self.defender,
            throwers: (0..self.config.players).filter(|&s| self.is_attacker_side(s)).collect(),
            limit: self.limit,
            cap: self.cap(),
            taking: self.taking,
            done: self.done.clone(),
            out: self.out.clone(),
            finished: self.finished,
            loser: self.loser,
            rounds: self.rounds,
            last_table: self.last_table.clone(),
            last_taker: self.last_taker,
            last_by: self.last_by,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DurakView {
    pub seat: usize,
    pub passing: bool,
    pub hand: Vec<Card>,
    pub hand_counts: Vec<usize>,
    pub trump_card: Card,
    pub stock: usize,
    pub table: Vec<Pair>,
    pub attacker: usize,
    /// Raundni boshlagan (o'tkazilgan bo'lsa ham): dastadan birinchi oladi.
    #[serde(default)]
    pub opener: usize,
    pub defender: usize,
    /// Himoyachiga karta tashlay oladiganlar: uning ikki yonidagi o'yinchilar.
    #[serde(default)]
    pub throwers: Vec<usize>,
    pub limit: usize,
    /// Shu hujum uchun umumiy chegara (5 yoki 6), o'tkazishda kerak.
    pub cap: usize,
    pub taking: bool,
    pub done: Vec<bool>,
    pub out: Vec<bool>,
    pub finished: bool,
    pub loser: Option<usize>,
    /// Tugagan raundlar soni; oxirgi raundda stolda nima bo'lgani (hammaga ochiq edi),
    /// kartalarni kim olgani (`None`: «Bito») va raundni tugatgan harakat kimniki.
    #[serde(default)]
    pub rounds: u32,
    #[serde(default)]
    pub last_table: Vec<Pair>,
    #[serde(default)]
    pub last_taker: Option<usize>,
    #[serde(default)]
    pub last_by: Option<usize>,
}
