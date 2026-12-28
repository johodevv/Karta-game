//! Ikki xil AI bir-biri bilan (qo'lda):
//! A="deep=2000" B="worlds=300" N=400 cargo test --release -p kartaxona-core --test arena -- --ignored --nocapture

use std::time::Instant;

use kartaxona_core::ai::{self, Dice, Effort};
use kartaxona_core::bura::{penalty_for, BuraConfig, Deal, Series, SeriesStatus};
use kartaxona_core::card::{deck36, Card};
use kartaxona_core::durak::{Durak, DurakConfig};

fn effort(name: &str) -> Effort {
    let mut e = Effort { worlds: 300, steps: 20_000, slip: 0, deep: 0, until: None };
    for part in std::env::var(name).unwrap_or_default().split(',').filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=').expect("nom=son");
        let v: u32 = v.parse().expect("son");
        match k {
            "worlds" => e.worlds = v,
            "steps" => e.steps = v,
            "deep" => e.deep = v,
            _ => panic!("{k}?"),
        }
    }
    e
}

fn deck(seed: u64) -> Vec<Card> {
    let mut v = deck36();
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x1234_5678;
    for i in (1..v.len()).rev() {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        v.swap(i, ((x >> 33) % (i as u64 + 1)) as usize);
    }
    v
}

/// `a`: A o'ynaydigan o'rin, qolganlari B. A ning natijasi: yutqazmadi 1, durang 0,5.
fn durak(players: usize, passing: bool, seed: u64, a: usize, e: &[Effort; 2], t: &mut [(f64, u32); 2]) -> f64 {
    let mut dice = Dice::new(seed * 7 + a as u64);
    let cfg = DurakConfig { players, passing };
    let mut g = Durak::new(cfg, deck(seed), Some((seed % players as u64) as usize)).unwrap();
    for _ in 0..800 {
        if g.is_finished() {
            return g.loser().map_or(0.5, |l| f64::from(u8::from(l != a)));
        }
        let waits = g.awaiting();
        let order = waits.iter().copied().chain((0..players).filter(|s| !waits.contains(s)));
        let (who, m) = order
            .into_iter()
            .find_map(|s| {
                let k = usize::from(s != a);
                let at = Instant::now();
                let m = ai::durak_move(&g, s, e[k], &mut dice)?;
                t[k].0 += at.elapsed().as_secs_f64();
                t[k].1 += 1;
                Some((s, m))
            })
            .expect("kimdir yuradi");
        g.act(who, m).unwrap();
    }
    0.5
}

fn bura(players: usize, teams: bool, seed: u64, a: usize, e: &[Effort; 2], t: &mut [(f64, u32); 2]) -> f64 {
    let mut dice = Dice::new(seed * 7 + a as u64);
    let cfg = BuraConfig { players, penalty_limit: 6, closed_discards: false, teams };
    let mut series = Series::new(cfg).unwrap();
    let mut n = 0;
    loop {
        if let SeriesStatus::Finished { winner } = series.status() {
            let mine = *winner == a || (teams && *winner % 2 == a % 2);
            return f64::from(u8::from(mine));
        }
        let seats = series.active_seats().to_vec();
        n += 1;
        let first = series.next_first_leader().or(Some((seed % 2) as usize));
        let mut d = Deal::new(series.next_deal_config(), deck(seed * 100 + n), first).unwrap();
        while !d.is_finished() {
            let who = d.combination_lead().map_or(d.turn(), |c| c.seat);
            let ours = seats[who] == a || (teams && seats[who] % 2 == a % 2);
            let k = usize::from(!ours);
            let at = Instant::now();
            let cards = ai::bura_move(&d, who, e[k], &mut dice).expect("navbatdagi yuradi");
            t[k].0 += at.elapsed().as_secs_f64();
            t[k].1 += 1;
            d.play(who, &cards).unwrap();
        }
        series.record_deal(&d.points(), d.last_trick_winner().unwrap()).unwrap();
    }
}

/// Bitta tarqatish: jarima farqi (0,5 teng).
fn deal(players: usize, seed: u64, a: usize, e: &[Effort; 2], t: &mut [(f64, u32); 2]) -> f64 {
    let mut dice = Dice::new(seed * 7 + a as u64);
    let cfg = BuraConfig { players, penalty_limit: 12, closed_discards: false, teams: false };
    let mut d = Deal::new(cfg, deck(seed), Some((seed % 2) as usize)).unwrap();
    while !d.is_finished() {
        let who = d.combination_lead().map_or(d.turn(), |c| c.seat);
        let k = usize::from(who != a);
        let at = Instant::now();
        let cards = ai::bura_move(&d, who, e[k], &mut dice).expect("navbatdagi yuradi");
        t[k].0 += at.elapsed().as_secs_f64();
        t[k].1 += 1;
        d.play(who, &cards).unwrap();
    }
    let p = d.points()[a];
    0.5 + (f64::from(penalty_for(120 - p, 2)) - f64::from(penalty_for(p, 2))) / 12.0
}

#[test]
#[ignore]
fn arena() {
    let games: u64 = std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(200);
    let only = std::env::var("G").unwrap_or_default();
    let e = [effort("A"), effort("B")];
    let run = |name: &str, players: usize, f: &(dyn Fn(u64, usize, &mut [(f64, u32); 2]) -> f64 + Sync)| {
        if !only.is_empty() && !only.split(',').any(|o| name.starts_with(o)) {
            return;
        }
        // Har dasta A bilan har o'rinda bir marta: omad tenglashadi.
        let parts: Vec<(f64, f64, u32, [(f64, u32); 2])> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..4u64)
                .map(|k| {
                    sc.spawn(move || {
                        let mut out = (0.0, 0.0, 0u32, [(0.0, 0u32); 2]);
                        for seed in (k..games / players as u64).step_by(4) {
                            for a in 0..players {
                                let r = f(seed, a, &mut out.3);
                                out.0 += r;
                                out.1 += r * r;
                                out.2 += 1;
                            }
                        }
                        out
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let (sum, sq, n) = parts.iter().fold((0.0, 0.0, 0), |x, p| (x.0 + p.0, x.1 + p.1, x.2 + p.2));
        let n = f64::from(n);
        let mean = sum / n;
        let err = ((sq / n - mean * mean) / n).sqrt();
        let ms = |k: usize| {
            let (t, c) = parts.iter().fold((0.0, 0), |x, p| (x.0 + p.3[k].0, x.1 + p.3[k].1));
            1000.0 * t / f64::from(c.max(1))
        };
        let (a, b) = (ms(0), ms(1));
        println!("{name}: A {:.1}% ±{:.1} | yurishiga A {a:.2} ms, B {b:.2} ms", mean * 100.0, err * 100.0);
    };
    run("durak2", 2, &|s, a, t| durak(2, false, s, a, &e, t));
    run("durak2p", 2, &|s, a, t| durak(2, true, s, a, &e, t));
    run("durak3", 3, &|s, a, t| durak(3, false, s, a, &e, t));
    run("deal2", 2, &|s, a, t| deal(2, s, a, &e, t));
    run("bura2", 2, &|s, a, t| bura(2, false, s, a, &e, t));
    run("bura3", 3, &|s, a, t| bura(3, false, s, a, &e, t));
}
