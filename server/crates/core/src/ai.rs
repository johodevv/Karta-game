//! Aqlli raqib («AI»): har yurishini ko'p marta xayolan o'ynab ko'rib tanlaydi.
//!
//! Halol o'ynaydi: raqiblarning yopiq kartalarini ham, dasta tartibini ham bilmaydi. Har xayoliy o'yindan
//! oldin `imagine` ko'rinmaydigan hamma kartani qaytadan tasodifiy taqsimlaydi, ya'ni tanlov faqat uning
//! o'zi ko'rgan narsalarga bog'liq. U faqat odam ham eslab qolishi mumkin bo'lganini biladi: chiqib ketgan
//! kartalar, ochiq olingan kartalar va dastaning tagidagi kozir.

use std::time::Instant;

use crate::bot;
use crate::bura::{penalty_for, Combination, Deal};
use crate::card::Card;
use crate::durak::{Durak, DurakAction};

/// Kichik tasodifiy sonlar manbasi (splitmix64): crate tashqi kutubxonasiz qoladi.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub(crate) fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, (self.next() % (i as u64 + 1)) as usize);
        }
    }
}

/// Bitta yurish uchun qancha o'ylash mumkin.
#[derive(Clone, Copy, Debug)]
pub struct Effort {
    /// Xayoliy taqsimotlar soni (har birida hamma variant sinaladi).
    pub worlds: u32,
    /// Server band bo'lsa ham shu paytdan keyin to'xtaydi va eng yaxshi topilganini yuradi.
    pub until: Option<Instant>,
}

/// Ko'rinmaydigan kartalarni joylari orasida qayta taqsimlash.
pub(crate) fn redeal<'a>(slots: impl Iterator<Item = &'a mut Card>, known: impl Fn(Card) -> bool, dice: &mut Dice) {
    let slots: Vec<&mut Card> = slots.filter(|c| !known(**c)).collect();
    let mut cards: Vec<Card> = slots.iter().map(|c| **c).collect();
    dice.shuffle(&mut cards);
    for (slot, card) in slots.into_iter().zip(cards) {
        *slot = card;
    }
}

/// Variantlarni bir xil xayoliy taqsimotlarda solishtirish. Orqada qolganlari yo'l-yo'lakay tashlab
/// yuboriladi, vaqt kuchlilariga sarflanadi. `try_one`: shu taqsimotda variant qanchalik yaxshi (`None`: sig'maydi).
fn best<W, M: PartialEq>(
    moves: Vec<M>,
    usual: &M,
    effort: Effort,
    mut world: impl FnMut() -> Option<W>,
    try_one: impl Fn(&W, &M) -> Option<f64>,
) -> Option<M> {
    // Teng bo'lsa odatdagi (oddiy bot tanlagan) yurish olinadi.
    let mut left: Vec<(M, f64)> =
        moves.into_iter().map(|m| (if m == *usual { 1e-6 } else { 0.0 }, m)).map(|(b, m)| (m, b)).collect();
    if left.len() < 2 {
        return left.pop().map(|x| x.0);
    }
    let mut cut = (effort.worlds / 4).max(6);
    for i in 1..=effort.worlds {
        if effort.until.is_some_and(|t| Instant::now() >= t) {
            break;
        }
        let Some(w) = world() else { continue };
        let scores: Vec<Option<f64>> = left.iter().map(|(m, _)| try_one(&w, m)).collect();
        if scores.iter().any(Option::is_none) {
            continue;
        }
        for (x, s) in left.iter_mut().zip(scores) {
            x.1 += s.expect("tekshirildi");
        }
        if i >= cut && left.len() > 2 {
            left.sort_by(|a, b| b.1.total_cmp(&a.1));
            left.truncate(left.len().div_ceil(2).max(2));
            cut += (effort.worlds / 4).max(6);
        }
    }
    left.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

/// Bura'da AI yurishi. Kutish kerak bo'lsa `None`.
pub fn bura_move(deal: &Deal, seat: usize, effort: Effort, dice: &mut Dice) -> Option<Vec<Card>> {
    let view = deal.view(seat);
    let usual = bot::bura_move(&view)?;
    let combo = Combination::of(&view.hand, view.trump_card.suit);
    if view.trick.is_none() && combo.is_some() {
        return Some(usual); // kombinatsiya to'liq yuriladi
    }
    let need = view.trick.as_ref().map(|t| t.plays[0].count);
    let mut moves: Vec<Vec<Card>> = Vec::new();
    for mask in 1u32..(1 << view.hand.len()) {
        let set: Vec<Card> = (0..view.hand.len()).filter(|i| mask & (1 << i) != 0).map(|i| view.hand[i]).collect();
        let fits = match need {
            Some(k) => set.len() == k,
            None => set.iter().all(|c| c.suit == set[0].suit),
        };
        if fits {
            moves.push(set);
        }
    }
    let same = |a: &Vec<Card>, b: &Vec<Card>| a.len() == b.len() && a.iter().all(|c| b.contains(c));
    let usual = moves.iter().find(|m| same(m, &usual)).cloned().unwrap_or(usual);
    let n = deal.config().players;
    let teams = deal.config().teams;
    let world = || {
        // Bu yerda hech kim kombinatsiya bilan chiqmagan: bunday taqsimot bo'lishi mumkin emas.
        (0..12).map(|_| deal.imagine(seat, dice)).find(|d| d.can_act(seat))
    };
    let mine = |d: &Deal| -> u32 {
        let p = d.points();
        p[seat] + if teams { p[(seat + 2) % 4] } else { 0 }
    };
    // Raqibning yopiq to'plagan ochkosi ma'lum emas: o'z ochkomiz ko'rinishdan, qolgani xayoldan.
    let partner = if teams && !deal.config().closed_discards { deal.points()[(seat + 2) % 4] } else { 0 };
    let so_far = view.my_points + partner;
    best(moves, &usual, effort, world, |d, cards| {
        let mut d = d.clone();
        let before = mine(&d);
        d.play(seat, cards).ok()?;
        while !d.is_finished() {
            let who = d.combination_lead().map_or(d.turn(), |c| c.seat);
            let cards = bot::bura_move(&d.view(who))?;
            d.play(who, &cards).ok()?;
        }
        let p = (so_far + mine(&d) - before).min(120);
        let small = f64::from(p) / 120.0;
        Some(if n == 2 || teams {
            let (me, they) = if p == 60 { (0, 0) } else { (penalty_for(p, 2), penalty_for(120 - p, 2)) };
            f64::from(they) - f64::from(me) + small
        } else {
            small * 2.0 - f64::from(penalty_for(p, n))
        })
    })
}

/// Durak'da shu o'rinning hamma yurishlari (qoidaga mosligini dvigatelning o'zi tekshiradi).
fn durak_moves(game: &Durak, seat: usize) -> Vec<DurakAction> {
    let hand = game.hand(seat);
    let mut all: Vec<DurakAction> = vec![DurakAction::Take, DurakAction::Done];
    for (i, &card) in hand.iter().enumerate() {
        all.push(DurakAction::Attack(vec![card]));
        all.push(DurakAction::Transfer(vec![card]));
        // Bir xil raqamlilar birga: juft va hammasi.
        let same: Vec<Card> = hand[i..].iter().copied().filter(|c| c.rank == card.rank).collect();
        if same.len() >= 2 {
            if same.len() > 2 {
                all.extend(same[1..].iter().map(|&c| DurakAction::Attack(vec![card, c])));
            }
            all.push(DurakAction::Attack(same.clone()));
            all.push(DurakAction::Transfer(same));
        }
    }
    // Birinchi yopilmagan karta: tartib natijani o'zgartirmaydi, variantlar esa kamayadi.
    if let Some(p) = game.table().iter().find(|p| p.defense.is_none()) {
        all.extend(hand.iter().map(|&with| DurakAction::Beat { attack: p.attack, with }));
    }
    all.retain(|a| game.clone().act(seat, a.clone()).is_ok());
    all
}

/// Durak'da AI harakati. Kutish kerak bo'lsa `None`.
pub fn durak_move(game: &Durak, seat: usize, effort: Effort, dice: &mut Dice) -> Option<DurakAction> {
    let usual = bot::durak_move(&game.view(seat))?;
    let mut moves = durak_moves(game, seat);
    if !moves.contains(&usual) {
        moves.push(usual.clone());
    }
    let n = game.config().players;
    best(
        moves,
        &usual,
        effort,
        || Some(game.imagine(seat, dice)),
        |g, action| {
            let mut g = g.clone();
            g.act(seat, action.clone()).ok()?;
            for _ in 0..400 {
                if g.is_finished() {
                    return Some(match g.loser() {
                        Some(l) if l == seat => 0.0,
                        Some(_) => 1.0,
                        None => 0.5,
                    });
                }
                let waits = g.awaiting();
                let (who, a) = waits
                    .iter()
                    .copied()
                    .chain((0..n).filter(|s| !waits.contains(s)))
                    .find_map(|s| Some((s, bot::durak_move(&g.view(s))?)))?;
                g.act(who, a).ok()?;
            }
            Some(0.5)
        },
    )
}
