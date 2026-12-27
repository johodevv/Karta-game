//! Bitta tarqatish: kartalarni berish, yurishlar va olish.

use super::{set_beats, sum_points, BuraConfig, BuraError, HAND_SIZE};
use crate::ai::{redeal, Dice};
use crate::card::{is_full_deck, Card, Rank, Suit};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Navbatsiz yurish huquqini beradigan qo'llar (TZ 12-bo'lim).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Combination {
    /// To'rtta kozir.
    FourTrumps,
    /// Molodka: kozir bo'lmagan bitta mastdagi to'rt karta.
    Molodka,
    /// Kozir tuzi qatnashgan uch tuz.
    ThreeAces,
    /// To'rtalasi tuz yoki o'nlikdan iborat qo'l.
    AcesAndTens,
}

impl Combination {
    /// To'liq 4 kartali qo'l uchun kombinatsiya. Bir nechta mos kelsa,
    /// eng kuchlisi qaytariladi.
    pub fn of(hand: &[Card], trump: Suit) -> Option<Combination> {
        if hand.len() != HAND_SIZE {
            return None;
        }
        let first = hand[0].suit;
        if hand.iter().all(|c| c.suit == trump) {
            return Some(Combination::FourTrumps);
        }
        if hand.iter().all(|c| c.suit == first) {
            return Some(Combination::Molodka);
        }
        let aces = hand.iter().filter(|c| c.rank == Rank::Ace).count();
        let trump_ace = hand.iter().any(|c| c.rank == Rank::Ace && c.suit == trump);
        if aces >= 3 && trump_ace {
            return Some(Combination::ThreeAces);
        }
        if hand.iter().all(|c| matches!(c.rank, Rank::Ace | Rank::Ten)) {
            return Some(Combination::AcesAndTens);
        }
        None
    }

    /// Kombinatsiya bilan birga tashlanadigan kartalar: Moskvada tuzlar, qolganlarida butun qo'l.
    /// Bu kartalar har xil mastda bo'lsa ham bitta yurish bo'ladi.
    pub fn cards(self, hand: &[Card]) -> Vec<Card> {
        match self {
            Combination::ThreeAces => hand.iter().copied().filter(|c| c.rank == Rank::Ace).collect(),
            _ => hand.to_vec(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Play {
    pub(crate) seat: usize,
    pub(crate) cards: Vec<Card>,
    /// O'ynalgan paytda shu to'plam eng kuchli bo'lganmi.
    winning: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Trick {
    pub(crate) leader: usize,
    combination: Option<Combination>,
    pub(crate) plays: Vec<Play>,
    pub(crate) best: usize,
}

/// Yurishdan keyin nima bo'lgani. Server bundan animatsiya va xabarlar yasaydi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Led { seat: usize, count: usize, combination: Option<Combination> },
    Responded { seat: usize, beat: bool },
    TrickTaken { winner: usize, points: u32, drawn: Vec<usize> },
    DealFinished { points: Vec<u32>, last_trick_winner: usize },
}

/// Bitta tarqatish holati.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Deal {
    pub(crate) config: BuraConfig,
    pub(crate) trump_card: Card,
    pub(crate) hands: Vec<Vec<Card>>,
    pub(crate) stock: VecDeque<Card>,
    pub(crate) taken: Vec<Vec<Card>>,
    pub(crate) trick: Option<Trick>,
    /// Oxirgi olingan yurish: mijoz javob kartalarini ko'rib ulgurishi uchun.
    #[serde(default)]
    pub(crate) last_trick: Option<Trick>,
    pub(crate) turn: usize,
    pub(crate) last_trick_winner: Option<usize>,
    pub(crate) finished: bool,
}

impl Deal {
    /// Yangi tarqatish. `deck` allaqachon aralashtirilgan 36 karta.
    /// Kartalar birma-bir navbat bilan beriladi, keyingi karta ochilib kozirni
    /// belgilaydi va dastaning eng ostiga qo'yiladi (oxirida olinadi).
    /// `first_leader` berilmasa, eng kichik kozir egasi boshlaydi.
    pub fn new(config: BuraConfig, deck: Vec<Card>, first_leader: Option<usize>) -> Result<Deal, BuraError> {
        config.validate()?;
        if !is_full_deck(&deck) {
            return Err(BuraError::BadDeck);
        }
        let n = config.players;
        if first_leader.is_some_and(|s| s >= n) {
            return Err(BuraError::NoSuchSeat);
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
        let leader = first_leader.unwrap_or_else(|| lowest_trump_holder(&hands, trump).unwrap_or(0));
        Ok(Deal {
            config,
            trump_card,
            hands,
            stock,
            taken: vec![Vec::new(); n],
            trick: None,
            last_trick: None,
            turn: leader,
            last_trick_winner: None,
            finished: false,
        })
    }

    pub fn config(&self) -> BuraConfig {
        self.config
    }
    pub fn trump(&self) -> Suit {
        self.trump_card.suit
    }
    pub fn trump_card(&self) -> Card {
        self.trump_card
    }
    pub fn turn(&self) -> usize {
        self.turn
    }
    pub fn is_finished(&self) -> bool {
        self.finished
    }
    pub fn hand(&self, seat: usize) -> &[Card] {
        &self.hands[seat]
    }
    pub fn stock_len(&self) -> usize {
        self.stock.len()
    }
    pub fn last_trick_winner(&self) -> Option<usize> {
        self.last_trick_winner
    }
    /// Hozir kimdir yurish boshlashi kerakmi (stol bo'sh).
    pub fn awaiting_lead(&self) -> bool {
        !self.finished && self.trick.is_none()
    }
    /// Yurishda yopilishi kerak bo'lgan kartalar soni.
    pub fn required_count(&self) -> Option<usize> {
        self.trick.as_ref().map(|t| t.plays[0].cards.len())
    }

    /// Har bir o'yinchi to'plagan ochko.
    pub fn points(&self) -> Vec<u32> {
        self.taken.iter().map(|t| sum_points(t)).collect()
    }

    fn next(&self, seat: usize) -> usize {
        (seat + 1) % self.config.players
    }

    /// Navbatsiz yurishga haqli o'yinchi: stol bo'sh paytda navbatdagi
    /// o'yinchida kombinatsiya bo'lmasa, undan keyin navbat bo'yicha eng yaqin
    /// kombinatsiya egasi.
    pub fn combination_claimant(&self) -> Option<(usize, Combination)> {
        if !self.awaiting_lead() || Combination::of(&self.hands[self.turn], self.trump()).is_some() {
            return None;
        }
        let mut seat = self.next(self.turn);
        while seat != self.turn {
            if let Some(c) = Combination::of(&self.hands[seat], self.trump()) {
                return Some((seat, c));
            }
            seat = self.next(seat);
        }
        None
    }

    /// Stol bo'sh paytda kombinatsiya bilan yuradigan o'yinchi: navbatdagi
    /// o'yinchida kombinatsiya bo'lsa o'zi, aks holda navbatsiz da'vogar.
    /// Bunday paytda faqat shu o'yinchi yura oladi (server uni ogohlantirib,
    /// o'zi yurib beradi).
    pub fn combination_lead(&self) -> Option<ComboLead> {
        if !self.awaiting_lead() {
            return None;
        }
        if let Some(kind) = Combination::of(&self.hands[self.turn], self.trump()) {
            return Some(ComboLead { seat: self.turn, kind });
        }
        self.combination_claimant().map(|(seat, kind)| ComboLead { seat, kind })
    }

    /// Shu o'yinchi hozir yura oladimi (navbat yoki kombinatsiya bilan).
    pub fn can_act(&self, seat: usize) -> bool {
        if self.finished || seat >= self.config.players {
            return false;
        }
        match self.combination_lead() {
            Some(c) => c.seat == seat,
            None => seat == self.turn,
        }
    }

    /// Yurish qilish. Stol bo'sh bo'lsa bu boshlash, aks holda javob.
    pub fn play(&mut self, seat: usize, cards: &[Card]) -> Result<Vec<Event>, BuraError> {
        if self.finished {
            return Err(BuraError::DealOver);
        }
        if seat >= self.config.players {
            return Err(BuraError::NoSuchSeat);
        }
        if !self.can_act(seat) {
            return Err(BuraError::NotYourTurn);
        }
        self.check_cards(seat, cards)?;
        if self.trick.is_none() {
            self.lead(seat, cards)
        } else {
            self.respond(seat, cards)
        }
    }

    fn check_cards(&self, seat: usize, cards: &[Card]) -> Result<(), BuraError> {
        if cards.is_empty() {
            return Err(BuraError::EmptyMove);
        }
        if cards.len() > HAND_SIZE {
            return Err(BuraError::TooManyCards);
        }
        for (i, c) in cards.iter().enumerate() {
            if cards[..i].contains(c) {
                return Err(BuraError::DuplicateCard);
            }
            if !self.hands[seat].contains(c) {
                return Err(BuraError::CardNotInHand(*c));
            }
        }
        Ok(())
    }

    fn remove_from_hand(&mut self, seat: usize, cards: &[Card]) {
        self.hands[seat].retain(|c| !cards.contains(c));
    }

    fn lead(&mut self, seat: usize, cards: &[Card]) -> Result<Vec<Event>, BuraError> {
        let combination = if seat == self.turn {
            Combination::of(&self.hands[seat], self.trump())
        } else {
            self.combination_claimant().map(|(_, c)| c)
        };
        let suit = cards[0].suit;
        if cards.iter().any(|c| c.suit != suit) {
            // Har xil mast faqat kombinatsiyaning o'zi bilan (Moskva: uch tuz, to'rt konca va h.k.).
            let combo = combination.map(|c| c.cards(&self.hands[seat])).unwrap_or_default();
            let same = combo.len() == cards.len() && cards.iter().all(|c| combo.contains(c));
            if !same {
                return Err(BuraError::MixedSuits);
            }
        }
        self.remove_from_hand(seat, cards);
        self.trick = Some(Trick {
            leader: seat,
            combination,
            plays: vec![Play { seat, cards: cards.to_vec(), winning: true }],
            best: 0,
        });
        self.turn = self.next(seat);
        Ok(vec![Event::Led { seat, count: cards.len(), combination }])
    }

    fn respond(&mut self, seat: usize, cards: &[Card]) -> Result<Vec<Event>, BuraError> {
        let trump = self.trump();
        let trick = self.trick.as_ref().expect("javob faqat yurishdan keyin");
        let expected = trick.plays[0].cards.len();
        if cards.len() != expected {
            return Err(BuraError::WrongCount { expected });
        }
        let beat = set_beats(cards, &trick.plays[trick.best].cards, trump);
        self.remove_from_hand(seat, cards);
        let trick = self.trick.as_mut().expect("tekshirildi");
        trick.plays.push(Play { seat, cards: cards.to_vec(), winning: beat });
        if beat {
            trick.best = trick.plays.len() - 1;
        }
        let leader = trick.leader;
        let mut events = vec![Event::Responded { seat, beat }];
        let next = self.next(seat);
        if next == leader {
            events.extend(self.take_trick());
        } else {
            self.turn = next;
        }
        Ok(events)
    }

    fn take_trick(&mut self) -> Vec<Event> {
        let trick = self.trick.take().expect("olish faqat yurish oxirida");
        let winner = trick.plays[trick.best].seat;
        let cards: Vec<Card> = trick.plays.iter().flat_map(|p| p.cards.iter().copied()).collect();
        self.last_trick = Some(trick);
        let points = sum_points(&cards);
        self.taken[winner].extend(cards);
        self.last_trick_winner = Some(winner);

        // Yutgan odamdan boshlab birma-bir 4 tagacha to'ldiriladi.
        let mut drawn = vec![0; self.config.players];
        let mut seat = winner;
        let mut idle_round = 0;
        while !self.stock.is_empty() && idle_round < self.config.players {
            if self.hands[seat].len() < HAND_SIZE {
                let card = self.stock.pop_front().expect("bo'sh emas");
                self.hands[seat].push(card);
                drawn[seat] += 1;
                idle_round = 0;
            } else {
                idle_round += 1;
            }
            seat = self.next(seat);
        }
        self.turn = winner;
        let mut events = vec![Event::TrickTaken { winner, points, drawn }];
        if self.hands.iter().all(|h| h.is_empty()) {
            self.finished = true;
            events.push(Event::DealFinished { points: self.points(), last_trick_winner: winner });
        }
        events
    }

    /// Shu o'rinda o'tirgan odam ko'z oldiga keltira oladigan holat: unga ko'rinmaydigan hamma karta
    /// (raqiblar qo'li, dasta, yopiq tashlangan kartalar) qaytadan tasodifiy taqsimlanadi.
    pub fn imagine(&self, seat: usize, dice: &mut Dice) -> Deal {
        let mut d = self.clone();
        let trump_card = self.trump_card;
        let closed = self.config.closed_discards;
        let others = d.hands.iter_mut().enumerate().filter(|(s, _)| *s != seat).flat_map(|(_, h)| h.iter_mut());
        let piles = d.taken.iter_mut().flatten().filter(|_| closed);
        let table = d.trick.iter_mut().flat_map(|t| t.plays.iter_mut());
        let hidden = table.filter(|p| closed && !p.winning && p.seat != seat).flat_map(|p| p.cards.iter_mut());
        redeal(others.chain(d.stock.iter_mut()).chain(piles).chain(hidden), |c| c == trump_card, dice);
        d
    }

    /// Bitta o'yinchiga yuboriladigan holat. Boshqalarning qo'li va dasta
    /// tarkibi yuborilmaydi. Yopiq tashlashda yutmagan javoblar yashiriladi.
    fn trick_view(&self, t: &Trick, viewer: usize) -> TrickView {
        TrickView {
            leader: t.leader,
            combination: t.combination,
            best_seat: t.plays[t.best].seat,
            plays: t
                .plays
                .iter()
                .map(|p| {
                    let hidden = self.config.closed_discards && !p.winning && p.seat != viewer;
                    PlayView {
                        seat: p.seat,
                        count: p.cards.len(),
                        cards: if hidden { None } else { Some(p.cards.clone()) },
                        winning: p.winning,
                    }
                })
                .collect(),
        }
    }

    pub fn view(&self, viewer: usize) -> DealView {
        let trick = self.trick.as_ref().map(|t| self.trick_view(t, viewer));
        DealView {
            seat: viewer,
            hand: self.hands.get(viewer).cloned().unwrap_or_default(),
            hand_counts: self.hands.iter().map(Vec::len).collect(),
            my_points: self.points().get(viewer).copied().unwrap_or(0),
            trump_card: self.trump_card,
            stock: self.stock.len(),
            turn: self.turn,
            trick,
            last_trick: self.last_trick.as_ref().map(|t| self.trick_view(t, viewer)),
            combination_claimant: self.combination_claimant().map(|(s, _)| s),
            combination_lead: self.combination_lead(),
            finished: self.finished,
            teams: self.config.teams,
        }
    }
}

fn lowest_trump_holder(hands: &[Vec<Card>], trump: Suit) -> Option<usize> {
    hands
        .iter()
        .enumerate()
        .flat_map(|(seat, hand)| hand.iter().filter(|c| c.suit == trump).map(move |c| (super::strength(c.rank), seat)))
        .min()
        .map(|(_, seat)| seat)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayView {
    pub seat: usize,
    pub count: usize,
    /// `None` — karta orqasi bilan ko'rinadi.
    pub cards: Option<Vec<Card>>,
    pub winning: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrickView {
    pub leader: usize,
    pub combination: Option<Combination>,
    pub best_seat: usize,
    pub plays: Vec<PlayView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealView {
    pub seat: usize,
    pub hand: Vec<Card>,
    pub hand_counts: Vec<usize>,
    /// Faqat o'z ochkosi. Boshqalarning ochkosi tarqatish oxirida ochiladi.
    pub my_points: u32,
    pub trump_card: Card,
    pub stock: usize,
    pub turn: usize,
    pub trick: Option<TrickView>,
    /// Oxirgi olingan yurish (yangi yurish boshlanguncha ko'rsatish uchun).
    pub last_trick: Option<TrickView>,
    pub combination_claimant: Option<usize>,
    /// Kombinatsiya bilan yuradigan o'yinchi va kombinatsiya turi (ikkala
    /// tomon ham ogohlantiriladi).
    pub combination_lead: Option<ComboLead>,
    pub finished: bool,
    /// Sheriklik 2×2: sherik qarama-qarshi o'rinda (`seat + 2`).
    #[serde(default)]
    pub teams: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComboLead {
    pub seat: usize,
    pub kind: Combination,
}
