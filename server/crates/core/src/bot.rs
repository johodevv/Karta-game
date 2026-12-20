//! Bot bilan mashq uchun oddiy raqib.
//!
//! Bot faqat o'z ko'rinishini (`DealView`, `DurakView`) oladi. Shu sababli u
//! raqiblarning yopiq kartalarini va dasta tartibini tuzilishi bo'yicha
//! ko'ra olmaydi. Strategiya sodda: arzon kartalarni sarflaydi, kozirni
//! qadrlaydi va ochkoli yurishlarni yopishga harakat qiladi.

use crate::bura::{self, DealView};
use crate::card::{Card, Suit};
use crate::durak::{beats, DurakAction, DurakView};

fn cheapness(card: Card, trump: Suit) -> (bool, u32, u8) {
    (card.suit == trump, bura::points(card.rank), bura::strength(card.rank))
}

fn subsets(hand: &[Card], k: usize) -> Vec<Vec<Card>> {
    let n = hand.len();
    let mut out = Vec::new();
    for mask in 0u32..(1 << n) {
        if mask.count_ones() as usize == k {
            out.push((0..n).filter(|i| mask & (1 << i) != 0).map(|i| hand[i]).collect());
        }
    }
    out
}

/// Bura'da bot yurishi. Bot harakat qilishi kerak bo'lmasa `None`.
pub fn bura_move(view: &DealView) -> Option<Vec<Card>> {
    if view.finished || view.hand.is_empty() {
        return None;
    }
    let me = view.seat;
    let trump = view.trump_card.suit;
    match &view.trick {
        None => {
            let claim = view.combination_claimant == Some(me);
            if view.turn != me && !claim {
                return None;
            }
            if claim || bura_combo(&view.hand, trump) {
                // Kombinatsiya bilan eng ko'p kartali mastdan yuradi.
                let suit = view
                    .hand
                    .iter()
                    .map(|c| c.suit)
                    .max_by_key(|s| view.hand.iter().filter(|c| c.suit == *s).count())
                    .expect("qo'l bo'sh emas");
                return Some(view.hand.iter().copied().filter(|c| c.suit == suit).collect());
            }
            let card = *view.hand.iter().min_by_key(|c| cheapness(**c, trump)).expect("qo'l bo'sh emas");
            Some(vec![card])
        }
        Some(trick) => {
            if view.turn != me {
                return None;
            }
            let k = trick.plays[0].count;
            let best = trick
                .plays
                .iter()
                .rev()
                .find(|p| p.seat == trick.best_seat && p.winning)
                .and_then(|p| p.cards.clone())
                .expect("eng kuchli to'plam doim ochiq");
            let on_table: u32 = trick.plays.iter().filter_map(|p| p.cards.as_ref()).map(|c| bura::sum_points(c)).sum();
            let cost = |set: &Vec<Card>| -> u32 {
                set.iter().map(|c| bura::points(c.rank) + if c.suit == trump { 15 } else { 0 }).sum()
            };
            let beating = subsets(&view.hand, k)
                .into_iter()
                .filter(|s| bura::set_beats(s, &best, trump))
                .min_by_key(|s| (cost(s), s.iter().map(|c| bura::strength(c.rank) as u32).sum::<u32>()));
            if let Some(set) = beating {
                let uses_trump = set.iter().any(|c| c.suit == trump);
                if !uses_trump || on_table + bura::sum_points(&set) >= 10 {
                    return Some(set);
                }
            }
            let mut hand = view.hand.clone();
            hand.sort_by_key(|c| cheapness(*c, trump));
            Some(hand[..k].to_vec())
        }
    }
}

fn bura_combo(hand: &[Card], trump: Suit) -> bool {
    bura::Combination::of(hand, trump).is_some()
}

fn durak_value(card: Card, trump: Suit) -> (bool, crate::card::Rank) {
    (card.suit == trump, card.rank)
}

fn next_active(view: &DurakView, seat: usize) -> usize {
    let n = view.hand_counts.len();
    let mut s = (seat + 1) % n;
    while view.out[s] && s != seat {
        s = (s + 1) % n;
    }
    s
}

/// Durak'da bot harakati. Kutish kerak bo'lsa `None`.
pub fn durak_move(view: &DurakView) -> Option<DurakAction> {
    let me = view.seat;
    if view.finished || view.out[me] {
        return None;
    }
    let trump = view.trump_card.suit;
    let all_beaten = view.table.iter().all(|p| p.defense.is_some());

    if me == view.defender {
        if view.taking || view.table.is_empty() || all_beaten {
            return None;
        }
        // O'tkazish: himoya boshlanmagan, mos qiymatli arzon karta bor.
        if view.passing && view.table.iter().all(|p| p.defense.is_none()) {
            let rank = view.table[0].attack.rank;
            let to = next_active(view, me);
            let total = view.table.len() + 1;
            if let Some(card) = view.hand.iter().find(|c| c.rank == rank && c.suit != trump) {
                if total <= view.cap && view.hand_counts[to] >= total {
                    return Some(DurakAction::Transfer(vec![*card]));
                }
            }
        }
        // Hamma yopilmagan kartani yopish rejasi: qiyinlaridan boshlab eng arzon karta.
        let mut open: Vec<Card> = view.table.iter().filter(|p| p.defense.is_none()).map(|p| p.attack).collect();
        open.sort_by_key(|c| std::cmp::Reverse(durak_value(*c, trump)));
        let mut hand = view.hand.clone();
        let mut plan = Vec::new();
        for attack in open {
            let choice = hand
                .iter()
                .copied()
                .filter(|w| beats(*w, attack, trump))
                .min_by_key(|w| durak_value(*w, trump));
            match choice {
                Some(with) => {
                    hand.retain(|c| *c != with);
                    plan.push((attack, with));
                }
                None => return Some(DurakAction::Take),
            }
        }
        let (attack, with) = plan[0];
        return Some(DurakAction::Beat { attack, with });
    }

    if view.table.is_empty() {
        if me != view.attacker || view.hand.is_empty() {
            return None;
        }
        let card = *view.hand.iter().min_by_key(|c| durak_value(**c, trump)).expect("qo'l bo'sh emas");
        return Some(DurakAction::Attack(vec![card]));
    }
    if !(view.taking || all_beaten) || view.done[me] {
        return None;
    }
    if view.table.len() < view.limit {
        let ranks: Vec<_> = view
            .table
            .iter()
            .flat_map(|p| std::iter::once(p.attack).chain(p.defense))
            .map(|c| c.rank)
            .collect();
        let cheap = view
            .hand
            .iter()
            .copied()
            .filter(|c| c.suit != trump && ranks.contains(&c.rank) && c.rank < crate::card::Rank::Queen)
            .min_by_key(|c| c.rank);
        if let Some(card) = cheap {
            return Some(DurakAction::Attack(vec![card]));
        }
    }
    Some(DurakAction::Done)
}
