//! Aqlli raqib («AI»): har yurishini ko'p marta xayolan o'ynab ko'rib tanlaydi.
//!
//! Halol o'ynaydi: raqiblarning yopiq kartalarini ham, dasta tartibini ham bilmaydi. Har xayoliy o'yindan
//! oldin `imagine` ko'rinmaydigan hamma kartani qaytadan tasodifiy taqsimlaydi, ya'ni tanlov faqat uning
//! o'zi ko'rgan narsalarga bog'liq. U faqat odam ham eslab qolishi mumkin bo'lganini biladi: chiqib ketgan
//! kartalar, ochiq olingan kartalar va dastaning tagidagi kozir.

use std::collections::HashMap;
use std::time::Instant;

use crate::bot;
use crate::bura::{penalty_for, Combination, Deal};
use crate::card::Card;
use crate::durak::{Durak, DurakAction};
use crate::quick::{b_known, b_mask, d_known, Budget, BuraWorld, DurakWorld, Hidden, QuickBura, QuickDurak, Step};
use crate::tree::think;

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
    /// Durakning oxirgi pallasini to'liq hisoblashda ko'riladigan holatlar soni.
    pub steps: u32,
    /// Necha foiz yurishi beparvo (tasodifiy) bo'ladi: yangi o'yinchi bilan odamdek adashadi.
    pub slip: u32,
    /// Yurishlar daraxti bilan (bir necha yurish oldinga) shuncha marta o'ynab ko'rish; 0: daraxtsiz.
    pub deep: u32,
    /// Server band bo'lsa ham shu paytdan keyin to'xtaydi va eng yaxshi topilganini yuradi.
    pub until: Option<Instant>,
}

/// Daraxtsiz o'ylashda foyda shu yerdan keyin deyarli sezilmaydi, undan kuchlisi daraxt bilan o'ylaydi.
const FULL: f64 = 300.0;
/// Daraxt: eng kam va eng ko'p urinish (`Effort::deep`).
const DEEP: (f64, f64) = (1000.0, 6000.0);
/// Sinab ko'rishga intilish (`think`). Bura'da bitta tarqatish natijasi mayda farqlanadi, shuning uchun kam.
const DURAK_CURIOUS: f64 = 0.7;
const BURA_CURIOUS: f64 = 0.2;

impl Effort {
    /// `skill` 0-100 (-20 gacha pasaysa beparvoligi 40% ga yetadi). 20 gacha oddiy botdek, ba'zan beparvo; undan keyin tobora ko'proq o'ylaydi
    /// (80 dan yuqorisi bir necha yurish oldinga hisoblaydi); 40 dan chiqqan kartalarni eslab, oxirini to'liq hisoblaydi.
    pub fn of(skill: i32, until: Option<Instant>) -> Effort {
        let s = skill.clamp(-20, 100);
        let worlds = if s < 20 { 0 } else { FULL.powf((f64::from(s - 15) / 65.0).min(1.0)).round() as u32 };
        // O'rta kuchda ham ozgina kutilmagan yurish: ikki raqib bir xil yurishlarni cheksiz takrorlab qolmaydi.
        let slip = if s < 40 { (20 - s).max(2) as u32 } else { 0 };
        let deep = if s <= 80 { 0 } else { (DEEP.0 * (DEEP.1 / DEEP.0).powf(f64::from(s - 80) / 20.0)).round() as u32 };
        Effort { worlds, steps: if s < 40 { 0 } else { 20_000 }, slip, deep, until }
    }
}

/// Beparvo yurish: ruxsat etilganlardan duch kelgani.
fn slipped<M: Clone>(moves: &[M], effort: Effort, dice: &mut Dice) -> Option<M> {
    let slip = effort.slip > 0 && dice.next() % 100 < u64::from(effort.slip);
    (slip && !moves.is_empty()).then(|| moves[(dice.next() % moves.len() as u64) as usize].clone())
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
    if let Some(any) = slipped(&moves, effort, dice) {
        return Some(any);
    }
    let usual = moves.iter().find(|m| same(m, &usual)).cloned().unwrap_or(usual);
    let n = deal.config().players;
    let teams = deal.config().teams;
    let mine = |q: &QuickBura| q.points[seat] + if teams { q.points[(seat + 2) % 4] } else { 0 };
    // Raqibning yopiq to'plagan ochkosi ma'lum emas: o'z ochkomiz ko'rinishdan, qolgani xayoldan.
    let partner = if teams && !deal.config().closed_discards { deal.points()[(seat + 2) % 4] } else { 0 };
    let so_far = view.my_points + partner;
    // Dasta tugagan ikki kishilik ochiq o'yinda raqib qo'li aniq: bitta to'liq hisob yetadi.
    let known = effort.worlds > 0 && n == 2 && deal.stock_len() == 0 && !deal.config().closed_discards;
    let effort = if known { Effort { worlds: 1, ..effort } } else { effort };
    // Uch-to'rt kishida daraxt oddiy solishtirishdan zaif chiqdi (o'lchangan), u faqat ikki kishida.
    if effort.deep > 0 && !known && n == 2 {
        let start = QuickBura::of(deal);
        let extra = i64::from(so_far) - i64::from(mine(&start));
        let closed = deal.config().closed_discards;
        let mut hidden = Hidden::new(start, seat, b_known(deal));
        // Bu yerda hech kim kombinatsiya bilan chiqmagan: bunday taqsimot bo'lishi mumkin emas.
        let world = || {
            let q = (0..12)
                .map(|_| if closed { QuickBura::of(&deal.imagine(seat, dice)) } else { hidden.deal(dice) })
                .find(|q| q.mover().0 == seat)?;
            let extra = if closed { i64::from(so_far) - i64::from(mine(&q)) } else { extra };
            Some(BuraWorld { q, me: seat, extra })
        };
        let best = think(seat, effort, BURA_CURIOUS, world);
        return best.and_then(|b| moves.into_iter().find(|c| b_mask(c) == b)).or(Some(usual));
    }
    let world = || {
        // Bu yerda hech kim kombinatsiya bilan chiqmagan: bunday taqsimot bo'lishi mumkin emas.
        let d = (0..12).map(|_| deal.imagine(seat, dice)).find(|d| d.can_act(seat))?;
        Some(QuickBura::of(&d))
    };
    best(moves, &usual, effort, world, |q, cards| {
        let before = mine(q);
        let mut q = q.clone();
        q.play(seat, b_mask(cards));
        let p = (so_far + q.finish(seat) - before).min(120);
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
    // Beparvo odam ham kesa oladigan kartani bekorga olmaydi va navbatini o'tkazib yubormaydi.
    let cards = |a: &&DurakAction| !matches!(a, DurakAction::Take | DurakAction::Done);
    if cards(&&usual) {
        let plays: Vec<DurakAction> = moves.iter().filter(cards).cloned().collect();
        if let Some(any) = slipped(&plays, effort, dice) {
            return Some(any);
        }
    }
    if moves.len() > 1 && effort.steps > 0 {
        if let Some(sure) = durak_endgame(game, seat, &moves, effort, dice) {
            return Some(sure);
        }
    }
    if effort.deep > 0 && moves.len() > 1 {
        let mut hidden = Hidden::new(QuickDurak::of(game), seat, d_known(game));
        let world = || Some(DurakWorld { q: hidden.deal(dice), first: Some(seat) });
        let best = think(seat, effort, DURAK_CURIOUS, world);
        return best.and_then(|b| moves.into_iter().find(|m| Step::of(m) == b)).or(Some(usual));
    }
    let steps = moves.iter().map(Step::of).collect::<Vec<_>>();
    let pick = |a: &DurakAction| steps[moves.iter().position(|m| m == a).expect("ro'yxatdan")];
    best(
        moves.clone(),
        &usual,
        effort,
        || Some(QuickDurak::of(&game.imagine(seat, dice))),
        |q, action| {
            let mut q = q.clone();
            q.play(seat, pick(action));
            Some(q.finish(seat))
        },
    )
}

/// Dasta tugab ikki kishi qolganda chiqqan kartalarni sanagan odam raqib qo'lini biladi: o'yin oxirigacha
/// hisoblanadi. Yutadigan (bo'lmasa durang qiladigan) yurish bo'lsa shu, aks holda `None`.
fn durak_endgame(
    game: &Durak,
    seat: usize,
    moves: &[DurakAction],
    effort: Effort,
    dice: &mut Dice,
) -> Option<DurakAction> {
    let q = QuickDurak::of(&game.imagine(seat, dice));
    if !q.duel() || q.mover() != seat {
        return None;
    }
    // Ulgurmasa xayoliy o'yinlarga ham vaqt qolsin: ko'pi bilan yarmi.
    let now = Instant::now();
    let until = effort.until.map(|t| now + t.saturating_duration_since(now) / 2);
    let mut budget = Budget { left: effort.steps, depth: 90, until };
    let mut seen = HashMap::new();
    for want in [2, 1] {
        for m in moves {
            let mut next = q.clone();
            next.play(seat, Step::of(m));
            if next.reaches(seat, want, &mut budget, &mut seen)? {
                return Some(m.clone());
            }
        }
    }
    None
}
