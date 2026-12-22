use kartaxona_core::bot;
use kartaxona_core::bura::{BuraConfig, Deal, Series, SeriesStatus, TOTAL_POINTS};
use kartaxona_core::card::{deck36, Card};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn shuffle(&mut self, v: &mut [Card]) {
        for i in (1..v.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

fn bot_step(deal: &mut Deal, players: usize) {
    // Kombinatsiya egasi birinchi so'raladi, keyin qolganlar.
    let mut seats: Vec<usize> = (0..players).collect();
    if let Some((s, _)) = deal.combination_claimant() {
        seats.retain(|&x| x != s);
        seats.insert(0, s);
    }
    for seat in seats {
        if let Some(cards) = bot::bura_move(&deal.view(seat)) {
            deal.play(seat, &cards).unwrap_or_else(|e| panic!("{seat}-o'rin {cards:?}: {e}"));
            return;
        }
    }
    panic!("hech bir bot yurmadi");
}

#[test]
fn bots_play_full_bura_series() {
    for players in 2..=4 {
        for seed in 0..60u64 {
            let mut rng = Lcg(seed * 13 + players as u64);
            let mut series =
                Series::new(BuraConfig { players, penalty_limit: 12, closed_discards: seed % 2 == 1, teams: false })
                    .unwrap();
            let mut deals = 0;
            while !matches!(series.status(), SeriesStatus::Finished { .. }) {
                let mut deck = deck36();
                rng.shuffle(&mut deck);
                let config = series.next_deal_config();
                let mut deal = Deal::new(config, deck, series.next_first_leader()).unwrap();
                while !deal.is_finished() {
                    bot_step(&mut deal, config.players);
                }
                assert_eq!(deal.points().iter().sum::<u32>(), TOTAL_POINTS);
                series.record_deal(&deal.points(), deal.last_trick_winner().unwrap()).unwrap();
                deals += 1;
                assert!(deals < 300);
            }
        }
    }
}

#[test]
fn bot_takes_a_valuable_trick() {
    // Raqib A♥ bilan yurdi, botda 10♥ va kozir 6♠ bor. Tuzni kozir bilan oladi.
    let mut deck: Vec<Card> =
        ["AH", "6S", "6C", "7C", "7D", "8C", "8D", "9C"].iter().map(|s| s.parse().unwrap()).collect();
    deck.push("AS".parse().unwrap());
    for card in deck36() {
        if !deck.contains(&card) {
            deck.push(card);
        }
    }
    let mut deal = Deal::new(BuraConfig::default(), deck, Some(0)).unwrap();
    deal.play(0, &["AH".parse().unwrap()]).unwrap();
    let answer = bot::bura_move(&deal.view(1)).unwrap();
    assert_eq!(answer, vec!["6S".parse::<Card>().unwrap()]);
}

#[test]
fn bot_does_not_beat_its_partner() {
    // Kozir ♠. 0-o'rin A♥ bilan yuradi, 1-o'rin ura olmaydi, 2-o'rin (sherik)
    // kozir 6♠ bilan ura oladi, lekin sherigining yurishini urmaydi.
    let hands =
        [["AH", "7C", "8C", "9C"], ["6D", "7D", "8H", "10D"], ["6S", "6C", "QD", "JD"], ["6H", "9D", "10C", "JC"]];
    let mut deck: Vec<Card> = Vec::new();
    for round in 0..4 {
        for h in &hands {
            deck.push(h[round].parse().unwrap());
        }
    }
    deck.push("AS".parse().unwrap());
    for card in deck36() {
        if !deck.contains(&card) {
            deck.push(card);
        }
    }
    let solo = BuraConfig { players: 4, penalty_limit: 12, closed_discards: false, teams: false };
    let paired = BuraConfig { teams: true, ..solo };
    for (config, should_beat) in [(solo, true), (paired, false)] {
        let mut deal = Deal::new(config, deck.clone(), Some(0)).unwrap();
        deal.play(0, &["AH".parse().unwrap()]).unwrap();
        let one = bot::bura_move(&deal.view(1)).unwrap();
        deal.play(1, &one).unwrap();
        let two = bot::bura_move(&deal.view(2)).unwrap();
        let six: Card = "6S".parse().unwrap();
        assert_eq!(two.contains(&six), should_beat, "teams={} javob {two:?}", config.teams);
    }
}

#[test]
fn bots_play_full_team_series() {
    for seed in 0..60u64 {
        let mut rng = Lcg(seed * 7 + 5);
        let mut series =
            Series::new(BuraConfig { players: 4, penalty_limit: 12, closed_discards: seed % 2 == 1, teams: true })
                .unwrap();
        let mut deals = 0;
        while !matches!(series.status(), SeriesStatus::Finished { .. }) {
            let mut deck = deck36();
            rng.shuffle(&mut deck);
            let config = series.next_deal_config();
            assert_eq!(config.players, 4);
            let mut deal = Deal::new(config, deck, series.next_first_leader()).unwrap();
            while !deal.is_finished() {
                bot_step(&mut deal, 4);
            }
            series.record_deal(&deal.points(), deal.last_trick_winner().unwrap()).unwrap();
            let p = series.penalties();
            assert_eq!((p[0], p[1]), (p[2], p[3]), "sheriklar jarimasi teng");
            deals += 1;
            assert!(deals < 300);
        }
        assert_eq!(series.standings()[0].seats.len(), 2);
    }
}
