//! Aqlli raqib: halolligi, qoidaga mosligi va oddiy botdan kuchliligi.

use std::collections::BTreeSet;

use kartaxona_core::ai::{self, Dice, Effort};
use kartaxona_core::bot;
use kartaxona_core::bura::{BuraConfig, Deal, Series, SeriesStatus};
use kartaxona_core::card::{deck36, Card};
use kartaxona_core::durak::{Durak, DurakConfig};

struct Lcg(u64);
impl Lcg {
    fn deck(&mut self) -> Vec<Card> {
        let mut v = deck36();
        for i in (1..v.len()).rev() {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            v.swap(i, ((self.0 >> 33) % (i as u64 + 1)) as usize);
        }
        v
    }
}

/// `DEEP` dan yuqorisi: daraxt bilan, shuncha urinish.
const DEEP: u32 = 1000;

fn effort(worlds: u32) -> Effort {
    if worlds > DEEP {
        return Effort { deep: worlds - DEEP, ..effort(1) };
    }
    Effort { worlds, steps: 20_000, slip: 0, deep: 0, until: None }
}

/// Bitta o'yin: `smart` o'rinda AI, qolganlari oddiy bot. Qaytadi: AI yutqazdimi (durang `None`).
fn durak_game(players: usize, passing: bool, seed: u64, smart: usize, worlds: u32) -> Option<bool> {
    let mut rng = Lcg(seed);
    let mut dice = Dice::new(seed);
    let mut g = Durak::new(DurakConfig { players, passing }, rng.deck(), Some(seed as usize % players)).unwrap();
    for _ in 0..600 {
        if g.is_finished() {
            return g.loser().map(|l| l == smart);
        }
        let waits = g.awaiting();
        let (who, a) = waits
            .iter()
            .copied()
            .chain((0..players).filter(|s| !waits.contains(s)))
            .find_map(|s| {
                let a = if s == smart {
                    ai::durak_move(&g, s, effort(worlds), &mut dice)
                } else {
                    bot::durak_move(&g.view(s))
                };
                Some((s, a?))
            })
            .expect("kimdir yurishi kerak");
        g.act(who, a.clone()).unwrap_or_else(|e| panic!("{who} {a:?}: {e}"));
    }
    panic!("o'yin tugamadi");
}

/// Bura seriyasi: AI 0-o'rinda. Qaytadi: yutdimi.
fn bura_series(config: BuraConfig, seed: u64, worlds: u32) -> bool {
    let mut rng = Lcg(seed);
    let mut dice = Dice::new(seed);
    let mut series = Series::new(config).unwrap();
    loop {
        if let SeriesStatus::Finished { winner } = series.status() {
            return *winner == 0;
        }
        let seats = series.active_seats().to_vec();
        let mut d = Deal::new(series.next_deal_config(), rng.deck(), series.next_first_leader()).unwrap();
        while !d.is_finished() {
            let who = d.combination_lead().map_or(d.turn(), |c| c.seat);
            let cards = if seats[who] == 0 {
                ai::bura_move(&d, who, effort(worlds), &mut dice)
            } else {
                bot::bura_move(&d.view(who))
            }
            .expect("navbatdagi yuradi");
            d.play(who, &cards).unwrap_or_else(|e| panic!("{who} {cards:?}: {e}"));
        }
        series.record_deal(&d.points(), d.last_trick_winner().unwrap()).unwrap();
    }
}

fn duel(players: usize) -> BuraConfig {
    BuraConfig { players, penalty_limit: 6, closed_discards: false, teams: false }
}

#[test]
fn ai_beats_the_plain_bot() {
    let games = 60;
    let lost = (0..games).filter(|&s| durak_game(2, false, s, (s / 2) as usize % 2, 24) == Some(true)).count();
    assert!(lost * 100 <= 40 * games as usize, "Durak: {lost}/{games} yutqazdi");
    let won = (0..games).filter(|&s| bura_series(duel(2), s, 24)).count();
    assert!(won * 100 >= 58 * games as usize, "Bura: {won}/{games} yutdi");
}

#[test]
fn ai_follows_the_rules_at_every_table() {
    for seed in 0..12 {
        let worlds = if seed < 6 { 6 } else { DEEP + 40 };
        for players in 2..=4 {
            durak_game(players, seed % 2 == 0, seed, seed as usize % players, worlds);
            bura_series(BuraConfig { closed_discards: seed % 2 == 0, ..duel(players) }, seed, worlds);
        }
        bura_series(BuraConfig { teams: true, closed_discards: seed % 2 == 0, ..duel(4) }, seed, worlds);
    }
}

/// AI ko'rmagan narsa uning tanloviga ta'sir qilmaydi: raqib qo'li va dasta almashsa ham tanlov tarqalishi
/// bir xil. Buni to'g'ridan-to'g'ri tekshiramiz: `imagine` ko'rinadigan hamma narsani saqlaydi, ko'rinmaydigani
/// esa haqiqiy joylashuvdan qat'i nazar har xil chiqadi.
#[test]
fn imagined_world_keeps_only_what_the_seat_can_see() {
    let mut dice = Dice::new(7);
    for seed in 0..40 {
        let mut rng = Lcg(seed);
        let mut g = Durak::new(DurakConfig { players: 3, passing: false }, rng.deck(), None).unwrap();
        let config = BuraConfig { closed_discards: seed % 2 == 0, ..duel(3) };
        let mut d = Deal::new(config, rng.deck(), None).unwrap();
        for _ in 0..(seed % 14) {
            if let Some((s, a)) = (0..3).find_map(|s| Some((s, bot::durak_move(&g.view(s))?))) {
                g.act(s, a).unwrap();
            }
            if !d.is_finished() {
                let who = d.combination_lead().map_or(d.turn(), |c| c.seat);
                d.play(who, &bot::bura_move(&d.view(who)).unwrap()).unwrap();
            }
        }
        let (mut hands, mut deals) = (BTreeSet::new(), BTreeSet::new());
        for _ in 0..30 {
            let w = g.imagine(0, &mut dice);
            assert_eq!(w.view(0), g.view(0));
            hands.insert(format!("{:?}", w.hand(1)));
            let w = d.imagine(0, &mut dice);
            let (mut a, mut b) = (w.view(0), d.view(0));
            // Bular raqib qo'liga bog'liq: AI ularni taqsimotdan o'zi chiqaradi.
            (a.combination_claimant, a.combination_lead) = (None, None);
            (b.combination_claimant, b.combination_lead) = (None, None);
            if config.closed_discards {
                a.my_points = b.my_points; // yopiq to'plamlar tarkibi taxminiy, ochko ko'rinishdan olinadi
            }
            assert_eq!(a, b);
            deals.insert(format!("{:?}", w.hand(1)));
        }
        assert!(hands.len() > 1 && deals.len() > 1, "seed {seed}: yashirin kartalar aralashmadi");
    }
}

/// Daraxt bilan o'ylaydigan AI ham yashirin kartalarni bilmaydi: raqiblar qo'li va dasta butunlay boshqa bo'lsa
/// ham (ko'rinadigani bir xil), xuddi shu yurishni tanlaydi.
#[test]
fn deep_ai_ignores_what_it_cannot_see() {
    let effort = Effort { deep: 120, ..effort(300) };
    let (mut durak, mut bura) = (0, 0);
    for seed in 0..40u64 {
        let players = 2 + seed as usize % 3;
        let (mut rng, mut dice) = (Lcg(seed), Dice::new(seed));
        let mut g = Durak::new(DurakConfig { players, passing: seed % 2 == 0 }, rng.deck(), None).unwrap();
        let mut d = Deal::new(duel(players), rng.deck(), None).unwrap();
        for step in 0..25 {
            for s in 0..players {
                let Some(mv) = ai::durak_move(&g, s, effort, &mut Dice::new(step)) else { continue };
                assert_eq!(Some(mv), ai::durak_move(&g.imagine(s, &mut dice), s, effort, &mut Dice::new(step)));
                durak += 1;
            }
            if let Some((s, a)) = (0..players).find_map(|s| Some((s, bot::durak_move(&g.view(s))?))) {
                g.act(s, a).unwrap();
            }
            if d.is_finished() {
                continue;
            }
            let who = d.combination_lead().map_or(d.turn(), |c| c.seat);
            let other = d.imagine(who, &mut dice);
            // Ikki kishida: ko'pchilikda daraxt ishlatilmaydi.
            if players == 2 && other.combination_lead().map_or(other.turn(), |c| c.seat) == who {
                let mv = ai::bura_move(&d, who, effort, &mut Dice::new(step));
                assert_eq!(mv, ai::bura_move(&other, who, effort, &mut Dice::new(step)));
                bura += 1;
            }
            d.play(who, &bot::bura_move(&d.view(who)).unwrap()).unwrap();
        }
    }
    assert!(durak > 500 && bura > 100, "{durak} {bura}");
}

/// Kuch va tezlikni o'lchash (qo'lda): cargo test --release -p kartaxona-core --test ai measure -- --ignored --nocapture
#[test]
#[ignore]
fn measure() {
    let games = 200u64;
    for worlds in [0, 16, 40] {
        let t = std::time::Instant::now();
        for (players, passing) in [(2, false), (2, true), (3, false), (4, false)] {
            let r: Vec<_> =
                (0..games).map(|s| durak_game(players, passing, s, (s / 7) as usize % players, worlds)).collect();
            let lost = r.iter().filter(|x| **x == Some(true)).count();
            println!("durak {players} {passing} worlds={worlds}: yutqazdi {:.1}%", lost as f64 * 100.0 / games as f64);
        }
        println!("  {:.0} ms/o'yin", t.elapsed().as_millis() as f64 / (4 * games) as f64);
        let t = std::time::Instant::now();
        for players in 2..=4 {
            let won = (0..games).filter(|&s| bura_series(duel(players), s, worlds)).count();
            println!("bura {players} worlds={worlds}: yutdi {:.1}%", won as f64 * 100.0 / games as f64);
        }
        println!("  {:.0} ms/seriya", t.elapsed().as_millis() as f64 / (3 * games) as f64);
    }
}

/// Kuch shkalasi: yangi o'yinchiga oddiy botdek, yuqorisida ancha kuchli. O'yin hech qaysi kuchda cho'zilib ketmaydi.
#[test]
fn skill_scale_grows() {
    let lost = |skill: i32| {
        (0..300u64)
            .filter(|&i| {
                let (mut rng, mut dice, me) = (Lcg(i / 2), Dice::new(i / 2), (i % 2) as usize);
                let cfg = DurakConfig { players: 2, passing: i % 4 < 2 };
                let mut g = Durak::new(cfg, rng.deck(), Some(0)).unwrap();
                let mut moves = 0;
                while !g.is_finished() {
                    moves += 1;
                    assert!(moves < 2_000, "o'yin tugamadi: {skill} {i}");
                    let waits = g.awaiting();
                    let order = waits.iter().copied().chain((0..2).filter(|s| !waits.contains(s)));
                    let (who, a) = order
                        .into_iter()
                        .find_map(|s| {
                            let e = Effort::of(skill, None);
                            let a =
                                if s == me { ai::durak_move(&g, s, e, &mut dice) } else { bot::durak_move(&g.view(s)) };
                            Some((s, a?))
                        })
                        .expect("kimdir yurishi kerak");
                    g.act(who, a).unwrap();
                }
                g.loser() == Some(me)
            })
            .count()
    };
    let (easy, new, mid, top) = (lost(-20), lost(10), lost(45), lost(80));
    println!("300 o'yindan yutqazdi: {easy} {new} {mid} {top}");
    assert!((120..190).contains(&new) && mid + 25 < new && top < mid, "{new} {mid} {top}");
    assert!(easy > new + 15, "juda oson: {easy} {new}");
}
