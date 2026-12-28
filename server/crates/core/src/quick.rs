//! AI xayolidagi o'yin: qoidalar `durak.rs` va `bura` dagidek, lekin kartalar bitlarda turadi. Shuning uchun
//! bitta yurish oldidan minglab o'yinni oxirigacha o'ynab ko'rish mumkin. Qoidalar bir xilligi testda tekshiriladi.
//!
//! O'yinchilar bu yerda ham faqat o'z qo'li va stolda ko'rinib turganiga qarab yuradi. Dasta tugab, ikki kishi
//! qolganda esa chiqqan kartalarni sanagan odam raqib qo'lini aniq biladi: bunday oxirgi pallani AI to'liq hisoblaydi.

use std::collections::HashMap;
use std::time::Instant;

use crate::ai::Dice;
use crate::bura::{self, Deal};
use crate::card::Card;
#[cfg(test)]
use crate::card::{Rank, Suit};
use crate::durak::{Durak, DurakAction, FIRST_ROUND_CAP, HAND_SIZE, ROUND_CAP};
use crate::tree::World;

const SUIT: u64 = 0x1_1111_1111;
const NONE: u8 = 255;

fn low(m: u64) -> u8 {
    m.trailing_zeros() as u8
}
fn count(m: u64) -> usize {
    m.count_ones() as usize
}
fn bits(mut m: u64) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        let c = (m != 0).then(|| low(m))?;
        m &= m - 1;
        Some(c)
    })
}
/// Shu raqamdagi to'rttala karta.
fn rank_of(c: u8) -> u64 {
    0xF << (c / 4 * 4)
}
/// Shu mastdagi kuchliroq kartalar.
fn above(c: u8) -> u64 {
    (SUIT << (c % 4)) & !((2u64 << c) - 1)
}
fn beaters(c: u8, trump: u64) -> u64 {
    above(c) | if trump >> c & 1 == 1 { 0 } else { trump }
}
/// `set` ning hamma bo'sh bo'lmagan qismlari.
fn parts(set: u64) -> impl Iterator<Item = u64> {
    let mut m = set;
    std::iter::from_fn(move || {
        let now = m;
        m = m.wrapping_sub(1) & set;
        (now != 0).then_some(now)
    })
}

/// Hisoblash chegarasi: qadamlar soni va vaqt.
pub(crate) struct Budget {
    pub left: u32,
    /// Necha yurish oldinga qaraladi (o'tkazma Durakda holat takrorlanishi mumkin).
    pub depth: u32,
    pub until: Option<Instant>,
}

impl Budget {
    fn spend(&mut self) -> Option<()> {
        self.left = self.left.checked_sub(1)?;
        if self.left.is_multiple_of(512) && self.until.is_some_and(|t| Instant::now() >= t) {
            self.left = 0;
        }
        Some(())
    }
}

// ---------- Durak ----------

/// Durakda karta raqami: 6 lar 0–3, tuzlar 32–35.
fn d_bit(c: Card) -> u8 {
    c.rank as u8 * 4 + c.suit as u8
}
#[cfg(test)]
fn d_card(b: u8) -> Card {
    Card::new(Rank::ALL[(b / 4) as usize], Suit::ALL[(b % 4) as usize])
}
fn d_mask(cards: &[Card]) -> u64 {
    cards.iter().fold(0, |m, c| m | 1 << d_bit(*c))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Attack(u64),
    Beat(u8),
    Transfer(u64),
    Take,
    Done,
}

impl Step {
    pub(crate) fn of(a: &DurakAction) -> Step {
        match a {
            DurakAction::Attack(c) => Step::Attack(d_mask(c)),
            DurakAction::Beat { with, .. } => Step::Beat(d_bit(*with)),
            DurakAction::Transfer(c) => Step::Transfer(d_mask(c)),
            DurakAction::Take => Step::Take,
            DurakAction::Done => Step::Done,
        }
    }
}

#[derive(Clone)]
pub(crate) struct QuickDurak {
    n: usize,
    passing: bool,
    trump: u64,
    hands: [u64; 4],
    stock: [u8; 36],
    top: usize,
    end: usize,
    attack: [u8; ROUND_CAP],
    defense: [u8; ROUND_CAP],
    len: usize,
    /// Stoldagi raqamlarga mos hamma kartalar.
    ranks: u64,
    opener: usize,
    attacker: usize,
    defender: usize,
    limit: usize,
    taking: bool,
    first: bool,
    done: u8,
    out: u8,
    pub(crate) finished: bool,
    pub(crate) loser: Option<usize>,
}

impl QuickDurak {
    pub(crate) fn of(g: &Durak) -> QuickDurak {
        let mut q = QuickDurak {
            n: g.config.players,
            passing: g.config.passing,
            trump: SUIT << g.trump_card.suit as u8,
            hands: [0; 4],
            stock: [0; 36],
            top: 0,
            end: g.stock.len(),
            attack: [NONE; ROUND_CAP],
            defense: [NONE; ROUND_CAP],
            len: g.table.len(),
            ranks: 0,
            opener: g.opener.unwrap_or(g.attacker),
            attacker: g.attacker,
            defender: g.defender,
            limit: g.limit,
            taking: g.taking,
            first: g.first_round,
            done: 0,
            out: 0,
            finished: g.finished,
            loser: g.loser,
        };
        for s in 0..q.n {
            q.hands[s] = d_mask(&g.hands[s]);
            q.done |= u8::from(g.done[s]) << s;
            q.out |= u8::from(g.out[s]) << s;
        }
        for (i, c) in g.stock.iter().enumerate() {
            q.stock[i] = d_bit(*c);
        }
        for (i, p) in g.table.iter().enumerate() {
            q.attack[i] = d_bit(p.attack);
            q.ranks |= rank_of(q.attack[i]);
            if let Some(d) = p.defense {
                q.defense[i] = d_bit(d);
                q.ranks |= rank_of(q.defense[i]);
            }
        }
        q
    }

    fn next(&self, seat: usize) -> usize {
        let mut s = (seat + 1) % self.n;
        while self.out >> s & 1 == 1 && s != seat {
            s = (s + 1) % self.n;
        }
        s
    }
    fn stock_len(&self) -> usize {
        self.end - self.top
    }
    fn cap(&self) -> usize {
        if self.first {
            FIRST_ROUND_CAP
        } else {
            ROUND_CAP
        }
    }
    fn open(&self) -> Option<usize> {
        (0..self.len).find(|&i| self.defense[i] == NONE)
    }
    fn throws(&self, s: usize) -> bool {
        s != self.defender && self.out >> s & 1 == 0 && (self.next(s) == self.defender || self.next(self.defender) == s)
    }
    fn silent(&self, s: usize) -> bool {
        self.done >> s & 1 == 1 || self.hands[s] == 0 || self.len >= self.limit
    }

    /// Hozir kim yuradi.
    pub(crate) fn mover(&self) -> usize {
        if self.len == 0 {
            self.attacker
        } else if !self.taking && self.open().is_some() {
            self.defender
        } else {
            (0..self.n).find(|&s| self.throws(s) && !self.silent(s)).unwrap_or(self.attacker)
        }
    }

    pub(crate) fn act(&mut self, seat: usize, step: Step) {
        self.done = 0;
        match step {
            Step::Attack(cards) => self.put(seat, cards),
            Step::Transfer(cards) => {
                self.put(seat, cards);
                self.attacker = seat;
                self.defender = self.next(seat);
                self.limit = self.cap().min(count(self.hands[self.defender]));
            }
            Step::Beat(card) => {
                let i = self.open().expect("yopilmagan karta bor");
                self.defense[i] = card;
                self.hands[seat] &= !(1 << card);
                self.ranks |= rank_of(card);
            }
            Step::Take => self.taking = true,
            Step::Done => self.done = 1 << seat,
        }
    }

    fn put(&mut self, seat: usize, cards: u64) {
        self.hands[seat] &= !cards;
        for c in bits(cards) {
            self.attack[self.len] = c;
            self.defense[self.len] = NONE;
            self.len += 1;
            self.ranks |= rank_of(c);
        }
    }

    /// Yurish va undan keyin raund tugagan bo'lsa yangisini boshlash.
    pub(crate) fn play(&mut self, seat: usize, step: Step) {
        let done = self.done;
        self.act(seat, step);
        if step == Step::Done {
            self.done |= done;
        }
        if self.len > 0
            && (self.taking || self.open().is_none())
            && (0..self.n).all(|s| !self.throws(s) || self.silent(s))
        {
            self.end_round();
        }
    }

    fn end_round(&mut self) {
        let d = self.defender;
        if self.taking {
            for i in 0..self.len {
                self.hands[d] |= 1 << self.attack[i];
                if self.defense[i] != NONE {
                    self.hands[d] |= 1 << self.defense[i];
                }
            }
        }
        if self.top < self.end {
            let first = self.opener;
            for k in 0..=self.n {
                // Himoyachi oxirida oladi (o'zi boshlagan bo'lsa navbatida).
                let s = if k == self.n { d } else { (first + k) % self.n };
                if self.out >> s & 1 == 1 || (s == d && k < self.n && d != first) {
                    continue;
                }
                while count(self.hands[s]) < HAND_SIZE && self.top < self.end {
                    self.hands[s] |= 1 << self.stock[self.top];
                    self.top += 1;
                }
            }
        }
        if self.top == self.end {
            for s in 0..self.n {
                self.out |= u8::from(self.hands[s] == 0) << s;
            }
        }
        self.first = false;
        let mut rest = (0..self.n).filter(|s| self.out >> s & 1 == 0);
        let one = rest.next();
        if rest.next().is_none() {
            (self.finished, self.loser) = (true, one);
            return;
        }
        let mut a = if self.taking { (d + 1) % self.n } else { d };
        while self.out >> a & 1 == 1 {
            a = (a + 1) % self.n;
        }
        self.opener = a;
        self.attacker = a;
        self.defender = self.next(a);
        self.limit = self.cap().min(count(self.hands[self.defender]));
        (self.len, self.ranks, self.taking, self.done) = (0, 0, false, 0);
    }

    /// Odamdek tez yurish: arzon va juft kartalarni sarflaydi, dasta bor paytda katta kozirni
    /// arzimagan kartaga bermaydi, olayotgan raqibga keraksizini qo'shib yuboradi.
    pub(crate) fn habit(&self, s: usize) -> Step {
        let (hand, stock) = (self.hands[s], self.stock_len());
        let plain = hand & !self.trump;
        if self.len == 0 {
            if plain == 0 {
                return Step::Attack(1 << low(hand));
            }
            let c = low(plain);
            let mut set = plain & rank_of(c);
            while count(set) > self.limit {
                set &= set - 1;
            }
            return Step::Attack(set);
        }
        if s == self.defender {
            if self.passing && self.defense[..self.len].iter().all(|&d| d == NONE) && self.len < self.cap() {
                let same = plain & rank_of(self.attack[0]);
                if same != 0 && count(self.hands[self.next(s)]) > self.len {
                    return Step::Transfer(1 << low(same));
                }
            }
            // Hamma ochiq kartani yopa oladimi: avval qiyinlari, har biriga eng arzoni.
            let mut left = hand;
            let mut first = NONE;
            let mut price = 0;
            let start = self.open().expect("yopilmagan karta bor");
            let mut open: [u8; ROUND_CAP] = self.attack;
            let mut k = 0;
            for i in 0..self.len {
                if self.defense[i] == NONE {
                    open[k] = self.attack[i];
                    k += 1;
                }
            }
            let hard = |c: u8| (self.trump >> c & 1, c);
            open[..k].sort_unstable_by_key(|&c| std::cmp::Reverse(hard(c)));
            for &c in &open[..k] {
                let can = left & beaters(c, self.trump);
                if can == 0 {
                    return Step::Take;
                }
                let with = low(if can & !self.trump != 0 { can & !self.trump } else { can });
                left &= !(1 << with);
                if self.trump >> with & 1 == 1 {
                    price += 6 + i32::from(with / 4) * 2 - i32::from(c / 4);
                }
                if c == self.attack[start] {
                    first = with;
                }
            }
            // Olib qo'yish arzonroq tushadigan payt: dasta hali qalin, stolda karta kam, kozir esa katta.
            if stock > 6 && self.len <= 2 && price > 15 {
                return Step::Take;
            }
            return Step::Beat(first);
        }
        let room = self.limit - self.len;
        let fit = plain
            & self.ranks
            & if stock > 0 {
                if self.taking {
                    (1 << 20) - 1
                } else {
                    (1 << 24) - 1
                }
            } else {
                !0
            };
        if fit == 0 || room == 0 {
            return Step::Done;
        }
        Step::Attack(1 << low(fit))
    }

    /// Shu holatdan oxirigacha o'ynab ko'rish: `me` uchun natija (yutdi 1, durang 0,5, yutqazdi 0).
    pub(crate) fn finish(mut self, me: usize) -> f64 {
        for _ in 0..400 {
            if self.finished {
                return match self.loser {
                    Some(l) if l == me => 0.0,
                    Some(_) => 1.0,
                    None => 0.5,
                };
            }
            if self.out >> me & 1 == 1 {
                return 1.0; // qo'li bo'shadi, endi yutqaza olmaydi (qolganlar ham birga tugatsa yuqorida ushlanadi)
            }
            let s = self.mover();
            let step = self.habit(s);
            self.play(s, step);
        }
        0.5
    }

    /// Oxirgi palla: dasta tugagan va ikki kishi qolgan.
    pub(crate) fn duel(&self) -> bool {
        !self.finished && self.top == self.end && count(u64::from(!self.out) & ((1 << self.n) - 1)) == 2
    }

    pub(crate) fn steps(&self, s: usize, out: &mut Vec<Step>) {
        let hand = self.hands[s];
        out.clear();
        if self.len == 0 {
            let mut rest = hand;
            while rest != 0 {
                let same = rest & rank_of(low(rest));
                rest &= !same;
                out.extend(parts(same).filter(|p| count(*p) <= self.limit).map(Step::Attack));
            }
            // Avval kozirsiz, arzonidan.
            out.sort_by_key(|x| match x {
                Step::Attack(m) => (m & self.trump != 0, low(*m)),
                _ => (true, 0),
            });
        } else if s == self.defender {
            let i = self.open().expect("yopilmagan karta bor");
            let can = hand & beaters(self.attack[i], self.trump);
            out.extend(bits(can & !self.trump).map(Step::Beat));
            out.extend(bits(can & self.trump).map(Step::Beat));
            if self.passing && self.defense[..self.len].iter().all(|&d| d == NONE) {
                let room = self.cap().min(count(self.hands[self.next(s)]));
                let same = parts(hand & rank_of(self.attack[0]));
                out.extend(same.filter(|p| self.len + count(*p) <= room).map(Step::Transfer));
            }
            out.push(Step::Take);
        } else {
            if self.len < self.limit {
                out.extend(bits(hand & self.ranks & !self.trump).map(|c| Step::Attack(1 << c)));
                out.extend(bits(hand & self.ranks & self.trump).map(|c| Step::Attack(1 << c)));
            }
            out.push(Step::Done);
        }
    }

    /// Ikki kishilik oxirgi pallada `me` kamida `want` natijaga (2 yutuq, 1 durang) erisha oladimi. `None`: ulgurmadi.
    pub(crate) fn reaches(
        &self,
        me: usize,
        want: u8,
        budget: &mut Budget,
        seen: &mut HashMap<(u64, u64, bool, u8), bool>,
    ) -> Option<bool> {
        if self.finished {
            let got = match self.loser {
                Some(l) if l == me => 0,
                Some(_) => 2,
                None => 1,
            };
            return Some(got >= want);
        }
        if budget.depth == 0 {
            return Some(false);
        }
        budget.spend()?;
        let s = self.mover();
        let key = (self.len == 0).then(|| (self.hands[me], self.hands[self.next(me)], s == me, want));
        if let Some(&r) = key.as_ref().and_then(|k| seen.get(k)) {
            return Some(r);
        }
        // Shu holatga qaytib kelinsa u yutuq hisoblanmaydi.
        if let Some(k) = key {
            seen.insert(k, false);
        }
        let mut steps = Vec::with_capacity(12);
        self.steps(s, &mut steps);
        let mine = s == me;
        let mut result = !mine;
        budget.depth -= 1;
        for step in steps {
            let mut next = self.clone();
            next.play(s, step);
            if next.reaches(me, want, budget, seen)? == mine {
                result = mine;
                break;
            }
        }
        budget.depth += 1;
        if let Some(k) = key {
            seen.insert(k, result);
        }
        Some(result)
    }
}

// ---------- Bura ----------

/// Bura kuch tartibi: 6 7 8 9 J Q K 10 A.
#[cfg(test)]
const B_RANK: [Rank; 9] =
    [Rank::Six, Rank::Seven, Rank::Eight, Rank::Nine, Rank::Jack, Rank::Queen, Rank::King, Rank::Ten, Rank::Ace];
const B_POINTS: [u32; 9] = [0, 0, 0, 0, 2, 3, 4, 10, 11];
const ACES: u64 = 0xF << 32;
const TENS: u64 = 0xF << 28;

fn b_bit(c: Card) -> u8 {
    bura::strength(c.rank) * 4 + c.suit as u8
}
#[cfg(test)]
fn b_card(b: u8) -> Card {
    Card::new(B_RANK[(b / 4) as usize], Suit::ALL[(b % 4) as usize])
}
pub(crate) fn b_mask(cards: &[Card]) -> u64 {
    cards.iter().fold(0, |m, c| m | 1 << b_bit(*c))
}
#[cfg(test)]
pub(crate) fn b_cards(m: u64) -> Vec<Card> {
    bits(m).map(b_card).collect()
}
fn b_points(m: u64) -> u32 {
    bits(m).map(|c| B_POINTS[(c / 4) as usize]).sum()
}

fn covers(with: u64, best: u64, trump: u64) -> bool {
    if best == 0 {
        return true;
    }
    // Eng kuchlisidan boshlab: yopadigani kam karta birinchi.
    let c = 63 - best.leading_zeros() as u8;
    bits(with & beaters(c, trump)).any(|w| covers(with & !(1 << w), best & !(1 << c), trump))
}

/// Navbatsiz yurish huquqini beradigan kartalar.
fn combo(hand: u64, trump: u64) -> Option<u64> {
    if count(hand) != bura::HAND_SIZE {
        return None;
    }
    if (0..4).any(|s| hand & !(SUIT << s) == 0) {
        return Some(hand);
    }
    let aces = hand & ACES;
    if count(aces) >= 3 && aces & trump != 0 {
        return Some(aces);
    }
    (hand & !(ACES | TENS) == 0).then_some(hand)
}

#[derive(Clone)]
pub(crate) struct QuickBura {
    n: usize,
    teams: bool,
    trump: u64,
    hands: [u64; 4],
    stock: [u8; 36],
    top: usize,
    end: usize,
    pub(crate) points: [u32; 4],
    /// Stoldagi yurish: nechta karta, eng kuchlisi kimniki, nechta odam yurdi, ochkosi.
    k: usize,
    best: u64,
    best_seat: usize,
    plays: usize,
    pile: u32,
    turn: usize,
    pub(crate) finished: bool,
}

impl QuickBura {
    pub(crate) fn of(d: &Deal) -> QuickBura {
        let mut q = QuickBura {
            n: d.config.players,
            teams: d.config.teams,
            trump: SUIT << d.trump_card.suit as u8,
            hands: [0; 4],
            stock: [0; 36],
            top: 0,
            end: d.stock.len(),
            points: [0; 4],
            k: 0,
            best: 0,
            best_seat: 0,
            plays: 0,
            pile: 0,
            turn: d.turn,
            finished: d.finished,
        };
        for (s, p) in d.points().into_iter().enumerate() {
            q.hands[s] = b_mask(&d.hands[s]);
            q.points[s] = p;
        }
        for (i, c) in d.stock.iter().enumerate() {
            q.stock[i] = b_bit(*c);
        }
        if let Some(t) = &d.trick {
            q.k = t.plays[0].cards.len();
            q.best = b_mask(&t.plays[t.best].cards);
            q.best_seat = t.plays[t.best].seat;
            q.plays = t.plays.len();
            q.pile = t.plays.iter().map(|p| b_points(b_mask(&p.cards))).sum();
        }
        q
    }

    /// Kim yuradi va stol bo'sh paytda kombinatsiyasi bo'lsa uning kartalari.
    pub(crate) fn mover(&self) -> (usize, Option<u64>) {
        if self.plays > 0 {
            return (self.turn, None);
        }
        (0..self.n)
            .map(|i| (self.turn + i) % self.n)
            .find_map(|s| Some((s, Some(combo(self.hands[s], self.trump)?))))
            .unwrap_or((self.turn, None))
    }

    pub(crate) fn play(&mut self, s: usize, cards: u64) {
        if self.plays == 0 {
            (self.k, self.best, self.best_seat, self.pile) = (count(cards), cards, s, 0);
        } else if covers(cards, self.best, self.trump) {
            (self.best, self.best_seat) = (cards, s);
        }
        self.hands[s] &= !cards;
        self.pile += b_points(cards);
        self.plays += 1;
        self.turn = (s + 1) % self.n;
        if self.plays < self.n {
            return;
        }
        let w = self.best_seat;
        self.points[w] += self.pile;
        self.plays = 0;
        self.turn = w;
        let mut idle = 0;
        let mut s = w;
        while self.top < self.end && idle < self.n {
            if count(self.hands[s]) < bura::HAND_SIZE {
                self.hands[s] |= 1 << self.stock[self.top];
                self.top += 1;
                idle = 0;
            } else {
                idle += 1;
            }
            s = (s + 1) % self.n;
        }
        self.finished = self.hands[..self.n].iter().all(|h| *h == 0);
    }

    fn cheap(&self, c: u8) -> (bool, u8) {
        (self.trump >> c & 1 == 1, c / 4)
    }

    /// Eng keraksiz `k` ta karta.
    fn junk(&self, hand: u64, k: usize) -> u64 {
        let (plain, trump) = (hand & !self.trump, hand & self.trump);
        bits(plain).chain(bits(trump)).take(k).fold(0, |m, c| m | 1 << c)
    }

    /// Odamdek tez yurish: bir mastdagi ochkosiz kartalarni birga chiqaradi, ochkoli stolni kozir bilan oladi,
    /// sherigi olayotgan stolga ochko qo'shadi.
    pub(crate) fn habit(&self, s: usize) -> u64 {
        let hand = self.hands[s];
        if self.plays == 0 {
            let c = bits(hand).min_by_key(|&c| self.cheap(c)).expect("qo'l bo'sh emas");
            // Bir mastdagi ochkoli to'plam birga: hammasini urish qiyin.
            let plain = hand & !self.trump;
            let group = (0..4).map(|s| plain & SUIT << s).max_by_key(|&g| (count(g), b_points(g))).unwrap_or(0);
            if count(group) >= 2 && b_points(group) >= 10 {
                return group;
            }
            return 1 << c;
        }
        let k = self.k;
        if self.teams && self.best_seat == (s + 2) % 4 {
            if self.plays + 1 == self.n {
                let mut cards: [u8; 4] = [NONE; 4];
                let mut len = 0;
                for c in bits(hand) {
                    cards[len] = c;
                    len += 1;
                }
                cards[..len]
                    .sort_unstable_by_key(|&c| (self.trump >> c & 1, std::cmp::Reverse(B_POINTS[(c / 4) as usize]), c));
                return cards[..k].iter().fold(0, |m, c| m | 1 << c);
            }
            return self.junk(hand, k);
        }
        let price = |m: u64| b_points(m) + 15 * (m & self.trump).count_ones();
        let take = parts(hand)
            .filter(|m| count(*m) == k && covers(*m, self.best, self.trump))
            .min_by_key(|&m| (price(m), bits(m).map(|c| u32::from(c / 4)).sum::<u32>()));
        if let Some(m) = take {
            if m & self.trump == 0 || self.pile + b_points(m) >= 10 {
                return m;
            }
        }
        self.junk(hand, k)
    }

    fn mine(&self, me: usize) -> u32 {
        self.points[me] + if self.teams { self.points[(me + 2) % 4] } else { 0 }
    }

    /// Oxirigacha o'ynash: hammaning ochkosi.
    fn run(mut self) -> [u32; 4] {
        while !self.finished {
            if self.n == 2 && self.top == self.end {
                let rest = self.solve(0, 0, 200);
                self.points[0] += rest;
                self.points[1] = 120 - self.points[0].min(120);
                break;
            }
            let (s, c) = self.mover();
            let cards = c.unwrap_or_else(|| self.habit(s));
            self.play(s, cards);
        }
        self.points
    }

    /// Oxirigacha o'ynab ko'rish: `me` (sherikligida jufti) nechta ochko to'playdi.
    pub(crate) fn finish(mut self, me: usize) -> u32 {
        while !self.finished {
            if self.n == 2 && self.top == self.end {
                return self.points[me] + self.solve(me, 0, 200);
            }
            let (s, c) = self.mover();
            let cards = c.unwrap_or_else(|| self.habit(s));
            self.play(s, cards);
        }
        self.mine(me)
    }

    /// Ikki kishi, dasta tugagan: ikkala tomon ham bexato o'ynasa `me` yana nechta ochko oladi.
    pub(crate) fn solve(&self, me: usize, mut alpha: u32, mut beta: u32) -> u32 {
        if self.finished {
            return 0;
        }
        let (s, c) = self.mover();
        let hand = self.hands[s];
        let mut best = if s == me { 0 } else { u32::MAX };
        let mut moves = [0u64; 15];
        let mut len = 0;
        if let Some(c) = c {
            (moves[0], len) = (c, 1);
        } else {
            for m in parts(hand) {
                let fits = if self.plays > 0 { count(m) == self.k } else { (0..4).any(|s| m & !(SUIT << s) == 0) };
                if fits {
                    moves[len] = m;
                    len += 1;
                }
            }
        }
        for &m in &moves[..len] {
            let mut next = self.clone();
            next.play(s, m);
            let got = next.points[me] - self.points[me];
            let v = got + next.solve(me, alpha.saturating_sub(got), beta.saturating_sub(got));
            if s == me {
                best = best.max(v);
                alpha = alpha.max(v);
            } else {
                best = best.min(v);
                beta = beta.min(v);
            }
            if alpha >= beta {
                break;
            }
        }
        best
    }
}

// ---------- Ko'rinmaydigan kartalar va daraxt ----------

/// Ko'rinmaydigan kartalarni qayta-qayta tarqatish: raqiblar qo'lida nechta noma'lum karta borligi ma'lum,
/// qaysilari ekani emas. Haqiqiy joylashuv faqat «noma'lumlar to'plami» sifatida olinadi.
pub(crate) struct Hidden<Q> {
    base: Q,
    cards: Vec<u8>,
    /// O'rin va undagi noma'lum kartalar soni.
    hands: Vec<(usize, usize)>,
    /// Dastadagi noma'lum o'rinlar.
    stock: Vec<usize>,
}

pub(crate) trait Table: Clone {
    fn hands(&mut self) -> &mut [u64; 4];
    fn stock(&mut self) -> &mut [u8; 36];
    fn shape(&self) -> (usize, std::ops::Range<usize>);
}

impl<Q: Table> Hidden<Q> {
    /// `known`: `me` biladigan kartalar (o'zinikidan tashqari): ochiq kozir va ochiq olinganlar.
    pub(crate) fn new(mut base: Q, me: usize, known: u64) -> Hidden<Q> {
        let (n, top) = base.shape();
        let (mut cards, mut hands, mut stock) = (Vec::new(), Vec::new(), Vec::new());
        for s in (0..n).filter(|&s| s != me) {
            let secret = base.hands()[s] & !known;
            if secret != 0 {
                cards.extend(bits(secret));
                hands.push((s, count(secret)));
                base.hands()[s] &= known;
            }
        }
        for i in top {
            let c = base.stock()[i];
            if known >> c & 1 == 0 {
                cards.push(c);
                stock.push(i);
            }
        }
        // Haqiqiy tartibidan iz qolmaydi.
        cards.sort_unstable();
        Hidden { base, cards, hands, stock }
    }

    pub(crate) fn deal(&mut self, dice: &mut Dice) -> Q {
        dice.shuffle(&mut self.cards);
        let mut q = self.base.clone();
        let mut next = self.cards.iter().copied();
        for &(s, k) in &self.hands {
            for c in next.by_ref().take(k) {
                q.hands()[s] |= 1 << c;
            }
        }
        for (&i, c) in self.stock.iter().zip(next) {
            q.stock()[i] = c;
        }
        q
    }
}

impl Table for QuickDurak {
    fn hands(&mut self) -> &mut [u64; 4] {
        &mut self.hands
    }
    fn stock(&mut self) -> &mut [u8; 36] {
        &mut self.stock
    }
    fn shape(&self) -> (usize, std::ops::Range<usize>) {
        (self.n, self.top..self.end)
    }
}

impl Table for QuickBura {
    fn hands(&mut self) -> &mut [u64; 4] {
        &mut self.hands
    }
    fn stock(&mut self) -> &mut [u8; 36] {
        &mut self.stock
    }
    fn shape(&self) -> (usize, std::ops::Range<usize>) {
        (self.n, self.top..self.end)
    }
}

/// Durak'da `me` biladigan kartalar.
pub(crate) fn d_known(g: &Durak) -> u64 {
    g.open.iter().fold(1 << d_bit(g.trump_card), |m, c| m | 1 << d_bit(*c))
}
pub(crate) fn b_known(d: &Deal) -> u64 {
    1 << b_bit(d.trump_card)
}

/// Daraxtdagi Durak: birinchi yurish albatta AI niki (bir nechta odam tashlashi mumkin bo'lgan payt ham).
#[derive(Clone)]
pub(crate) struct DurakWorld {
    pub q: QuickDurak,
    pub first: Option<usize>,
}

impl World for DurakWorld {
    type Move = Step;
    fn turn(&self) -> Option<usize> {
        (!self.q.finished).then(|| self.first.unwrap_or_else(|| self.q.mover()))
    }
    fn moves(&self, seat: usize, out: &mut Vec<Step>) {
        self.q.steps(seat, out);
    }
    fn usual(&self, seat: usize) -> Step {
        self.q.habit(seat)
    }
    fn step(&mut self, seat: usize, m: Step) {
        self.first = None;
        self.q.play(seat, m);
    }
    fn playout(self) -> [f64; 4] {
        let mut q = self.q;
        for _ in 0..400 {
            if q.finished {
                break;
            }
            let s = q.mover();
            let step = q.habit(s);
            q.play(s, step);
        }
        match q.loser {
            Some(l) if q.finished => std::array::from_fn(|s| if s == l { 0.0 } else { 1.0 }),
            _ => [0.5; 4],
        }
    }
}

/// Daraxtdagi ikki kishilik Bura. `extra`: AI ning ko'rinishdagi ochkosi bilan xayoldagisi farqi (yopiq to'plamlarda).
#[derive(Clone)]
pub(crate) struct BuraWorld {
    pub q: QuickBura,
    pub me: usize,
    pub extra: i64,
}

impl World for BuraWorld {
    type Move = u64;
    fn turn(&self) -> Option<usize> {
        // Dasta tugagach qolgani aniq hisoblanadi (`playout`).
        let sure = self.q.top == self.q.end;
        (!self.q.finished && !sure).then(|| self.q.mover().0)
    }
    fn moves(&self, seat: usize, out: &mut Vec<u64>) {
        if let (_, Some(c)) = self.q.mover() {
            out.push(c);
            return;
        }
        let plays = self.q.plays;
        out.extend(parts(self.q.hands[seat]).filter(|&m| {
            if plays > 0 {
                count(m) == self.q.k
            } else {
                (0..4).any(|s| m & !(SUIT << s) == 0)
            }
        }));
    }
    fn usual(&self, seat: usize) -> u64 {
        self.q.mover().1.unwrap_or_else(|| self.q.habit(seat))
    }
    fn step(&mut self, seat: usize, m: u64) {
        self.q.play(seat, m);
    }
    fn playout(self) -> [f64; 4] {
        let mine = i64::from(self.q.clone().run()[self.me]) + self.extra;
        let value = |p: i64| {
            let small = p as f64 / 120.0;
            let (me, they) = (bura::penalty_for(p as u32, 2), bura::penalty_for(120 - p as u32, 2));
            let gain = if p == 60 { 0.0 } else { f64::from(they) - f64::from(me) };
            0.5 + (gain + small - 0.5) / 14.0
        };
        let mine = mine.clamp(0, 120);
        std::array::from_fn(|s| value(if s == self.me { mine } else { 120 - mine }))
    }
}

#[cfg(test)]
pub(crate) fn durak_action(q: &QuickDurak, step: Step) -> DurakAction {
    let cards = |m: u64| bits(m).map(d_card).collect::<Vec<_>>();
    match step {
        Step::Attack(m) => DurakAction::Attack(cards(m)),
        Step::Transfer(m) => DurakAction::Transfer(cards(m)),
        Step::Beat(c) => DurakAction::Beat { attack: d_card(q.attack[q.open().expect("bor")]), with: d_card(c) },
        Step::Take => DurakAction::Take,
        Step::Done => DurakAction::Done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bura::BuraConfig;
    use crate::card::deck36;
    use crate::durak::DurakConfig;

    #[test]
    fn quick_durak_follows_the_real_rules() {
        let mut dice = Dice::new(5);
        for seed in 0..300usize {
            let mut deck = deck36();
            dice.shuffle(&mut deck);
            let n = 2 + seed % 3;
            let mut g = Durak::new(DurakConfig { players: n, passing: seed % 2 == 0 }, deck, None).unwrap();
            let mut q = QuickDurak::of(&g);
            let mut steps = Vec::new();
            while !g.is_finished() {
                let s = q.mover();
                assert!(g.awaiting().contains(&s));
                q.steps(s, &mut steps);
                dice.shuffle(&mut steps);
                // Yarmi tasodifiy, yarmi odatdagi yurish: ikkalasi ham qoidaga mos bo'lishi kerak.
                let step = if seed % 4 < 2 { q.habit(s) } else { steps[0] };
                g.act(s, durak_action(&q, step)).unwrap();
                q.play(s, step);
                let real = QuickDurak::of(&g);
                assert_eq!((q.hands, q.out, q.stock_len()), (real.hands, real.out, real.stock_len()));
                assert_eq!((q.finished, q.loser), (real.finished, real.loser));
                if !q.finished {
                    let of = |x: &QuickDurak| (x.attacker, x.defender, x.limit, x.len, x.ranks, x.taking, x.done);
                    assert_eq!(of(&q), of(&real));
                }
            }
        }
    }

    #[test]
    fn quick_bura_follows_the_real_rules() {
        let mut dice = Dice::new(6);
        for seed in 0..300usize {
            let mut deck = deck36();
            dice.shuffle(&mut deck);
            let n = 2 + seed % 3;
            let config = BuraConfig { players: n, teams: n == 4 && seed % 2 == 0, ..BuraConfig::default() };
            let mut d = Deal::new(config, deck, None).unwrap();
            let mut q = QuickBura::of(&d);
            while !d.is_finished() {
                let (s, c) = q.mover();
                assert!(d.can_act(s));
                assert_eq!(c.is_some(), d.combination_lead().is_some());
                let m = c.unwrap_or_else(|| q.habit(s));
                d.play(s, &b_cards(m)).unwrap();
                q.play(s, m);
                let real = QuickBura::of(&d);
                assert_eq!((q.hands, q.points, q.finished), (real.hands, real.points, real.finished));
                assert_eq!((q.turn, q.plays), (real.turn, real.plays));
            }
        }
    }
}
