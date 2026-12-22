use kartaxona_core::bura::{
    penalty_for, set_beats, sum_points, BuraConfig, BuraError, Combination, ComboLead, Deal, Event, Series,
    SeriesStatus, Standing, TOTAL_POINTS,
};
use kartaxona_core::card::{deck36, Card, Suit};

fn c(s: &str) -> Card {
    s.parse().unwrap()
}
fn cs(list: &[&str]) -> Vec<Card> {
    list.iter().map(|s| c(s)).collect()
}

/// Berilgan qo'llar va kozir kartasi bilan dasta yasaydi. Qolgan kartalar
/// tartib bilan dastaga tushadi.
fn deck_with(hands: &[[&str; 4]], trump: &str) -> Vec<Card> {
    let mut deck = Vec::new();
    for round in 0..4 {
        for hand in hands {
            deck.push(c(hand[round]));
        }
    }
    deck.push(c(trump));
    for card in deck36() {
        if !deck.contains(&card) {
            deck.push(card);
        }
    }
    deck
}

fn two(closed: bool) -> BuraConfig {
    BuraConfig { players: 2, penalty_limit: 12, closed_discards: closed, teams: false }
}

#[test]
fn deck_has_120_points() {
    assert_eq!(sum_points(&deck36()), TOTAL_POINTS);
}

#[test]
fn set_beating_needs_a_full_matching() {
    let trump = Suit::Spades;
    assert!(set_beats(&cs(&["10H"]), &cs(&["KH"]), trump), "Bura'da 10 qiroldan kuchli");
    assert!(!set_beats(&cs(&["KH"]), &cs(&["10H"]), trump));
    assert!(set_beats(&cs(&["6S"]), &cs(&["AH"]), trump), "kozir oddiy kartani yopadi");
    assert!(!set_beats(&cs(&["AH"]), &cs(&["6S"]), trump));
    assert!(!set_beats(&cs(&["AD"]), &cs(&["6H"]), trump), "boshqa mast yopmaydi");
    // Oddiy tartibda K♥-7♥ mos kelmaydi, lekin 6♥←7♥ va K♥←A♥ ishlaydi.
    assert!(set_beats(&cs(&["7H", "AH"]), &cs(&["KH", "6H"]), trump));
    assert!(!set_beats(&cs(&["7H", "8H"]), &cs(&["KH", "6H"]), trump));
    assert!(!set_beats(&cs(&["AH"]), &cs(&["KH", "6H"]), trump), "soni teng bo'lishi kerak");
}

#[test]
fn lowest_trump_starts_first_deal() {
    // Kozir ♥. 0-o'rinda 9♥, 1-o'rinda 7♥ — 1-o'rin boshlaydi.
    let deck = deck_with(&[["9H", "AC", "KC", "QC"], ["7H", "AD", "KD", "QD"]], "8H");
    let deal = Deal::new(two(false), deck, None).unwrap();
    assert_eq!(deal.trump(), Suit::Hearts);
    assert_eq!(deal.trump_card(), c("8H"));
    assert_eq!(deal.turn(), 1);
    assert_eq!(deal.stock_len(), 28);
}

#[test]
fn trump_card_is_drawn_last() {
    let deck = deck_with(&[["6C", "7C", "8C", "9C"], ["6D", "7D", "8D", "9D"]], "AH");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    while deal.stock_len() > 0 {
        let seat = deal.combination_lead().map_or(deal.turn(), |c| c.seat);
        let lead = vec![deal.hand(seat)[0]];
        deal.play(seat, &lead).unwrap();
        let other = deal.turn();
        let resp = vec![deal.hand(other)[0]];
        deal.play(other, &resp).unwrap();
    }
    let all: Vec<Card> = [deal.hand(0), deal.hand(1)].concat();
    assert!(all.contains(&c("AH")), "ochiq kozir oxirgi olingan kartalar ichida");
}

#[test]
fn lead_validation() {
    let deck = deck_with(&[["AH", "10H", "KC", "6D"], ["7H", "8H", "9C", "QD"]], "6S");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    assert_eq!(deal.play(1, &cs(&["7H"])), Err(BuraError::NotYourTurn));
    assert_eq!(deal.play(0, &[]), Err(BuraError::EmptyMove));
    assert_eq!(deal.play(0, &cs(&["AH", "KC"])), Err(BuraError::MixedSuits));
    assert_eq!(deal.play(0, &cs(&["AH", "AH"])), Err(BuraError::DuplicateCard));
    assert_eq!(deal.play(0, &cs(&["AS"])), Err(BuraError::CardNotInHand(c("AS"))));
    assert_eq!(deal.play(5, &cs(&["AH"])), Err(BuraError::NoSuchSeat));
    let events = deal.play(0, &cs(&["AH", "10H"])).unwrap();
    assert_eq!(events, vec![Event::Led { seat: 0, count: 2, combination: None }]);
    assert_eq!(deal.required_count(), Some(2));
    assert_eq!(deal.play(1, &cs(&["7H"])), Err(BuraError::WrongCount { expected: 2 }));
}

#[test]
fn winner_takes_points_draws_first_and_leads() {
    let deck = deck_with(&[["KH", "QH", "6C", "6D"], ["AH", "10H", "7C", "7D"]], "6S");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    deal.play(0, &cs(&["KH", "QH"])).unwrap();
    let events = deal.play(1, &cs(&["AH", "10H"])).unwrap();
    assert_eq!(events[0], Event::Responded { seat: 1, beat: true });
    assert_eq!(events[1], Event::TrickTaken { winner: 1, points: 4 + 3 + 11 + 10, drawn: vec![2, 2] });
    assert_eq!(deal.turn(), 1);
    assert_eq!(deal.view(1).my_points, 28);
    assert_eq!(deal.view(0).my_points, 0);
    assert_eq!(deal.hand(0).len(), 4);
    assert_eq!(deal.hand(1).len(), 4);
}

#[test]
fn failed_response_loses_cards_to_leader() {
    let deck = deck_with(&[["AH", "6C", "7C", "8C"], ["KH", "9D", "10D", "JD"]], "6S");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    deal.play(0, &cs(&["AH"])).unwrap();
    let events = deal.play(1, &cs(&["10D"])).unwrap();
    assert_eq!(events[0], Event::Responded { seat: 1, beat: false });
    assert!(matches!(events[1], Event::TrickTaken { winner: 0, points: 21, .. }));
}

#[test]
fn closed_discards_hide_losing_cards_from_others() {
    let deck = deck_with(&[["AH", "6C", "7C", "8C"], ["KD", "9D", "10D", "9H"], ["6H", "7H", "8H", "JD"]], "6S");
    let config = BuraConfig { players: 3, penalty_limit: 12, closed_discards: true, teams: false };
    let mut deal = Deal::new(config, deck, Some(0)).unwrap();
    deal.play(0, &cs(&["AH"])).unwrap();
    deal.play(1, &cs(&["10D"])).unwrap();
    let seen_by_2 = deal.view(2).trick.unwrap();
    assert_eq!(seen_by_2.plays[0].cards, Some(cs(&["AH"])), "yurish ochiq");
    assert_eq!(seen_by_2.plays[1].cards, None, "yutmagan javob yopiq");
    assert_eq!(seen_by_2.plays[1].count, 1);
    let seen_by_1 = deal.view(1).trick.unwrap();
    assert_eq!(seen_by_1.plays[1].cards, Some(cs(&["10D"])), "o'z kartasi o'ziga ko'rinadi");
    // Ochiq rejimda hammaga ko'rinadi.
    let deck = deck_with(&[["AH", "6C", "7C", "8C"], ["KD", "9D", "10D", "9H"], ["6H", "7H", "8H", "JD"]], "6S");
    let mut open = Deal::new(BuraConfig { closed_discards: false, ..config }, deck, Some(0)).unwrap();
    open.play(0, &cs(&["AH"])).unwrap();
    open.play(1, &cs(&["10D"])).unwrap();
    assert_eq!(open.view(2).trick.unwrap().plays[1].cards, Some(cs(&["10D"])));

    // Yurish olingandan keyin ham oxirgi yurish shu qoida bilan ko'rinadi.
    assert!(deal.view(2).last_trick.is_none());
    deal.play(2, &cs(&["6H"])).unwrap();
    let after = deal.view(2);
    assert!(after.trick.is_none(), "yurish olindi");
    let last = after.last_trick.expect("oxirgi yurish ko'rinadi");
    assert_eq!(last.plays.len(), 3);
    assert_eq!(last.best_seat, 0);
    assert_eq!(last.plays[1].cards, None, "yopiq javob olingandan keyin ham yopiq");
    assert_eq!(last.plays[2].cards, Some(cs(&["6H"])), "o'z kartasi");
    assert_eq!(deal.view(1).last_trick.unwrap().plays[1].cards, Some(cs(&["10D"])));
}

#[test]
fn view_never_leaks_other_hands() {
    let deck = deck_with(&[["AH", "6C", "7C", "8C"], ["KD", "9D", "10D", "JD"]], "6S");
    let deal = Deal::new(two(false), deck, Some(0)).unwrap();
    let view = deal.view(0);
    assert_eq!(view.hand, deal.hand(0));
    assert_eq!(view.hand_counts, vec![4, 4]);
    let json = format!("{view:?}");
    for card in deal.hand(1) {
        assert!(!json.contains(&format!("{card:?}")), "raqib kartasi ko'rinmasligi kerak");
    }
}

#[test]
fn three_player_trick_must_beat_current_best() {
    let deck = deck_with(&[["9H", "6C", "7C", "8C"], ["KH", "9D", "10D", "JD"], ["QH", "7H", "8H", "AD"]], "6S");
    let config = BuraConfig { players: 3, penalty_limit: 12, closed_discards: false, teams: false };
    let mut deal = Deal::new(config, deck, Some(0)).unwrap();
    deal.play(0, &cs(&["9H"])).unwrap();
    deal.play(1, &cs(&["KH"])).unwrap();
    // Q♥ 9♥ ni yopar edi, lekin hozirgi eng kuchlisi K♥.
    let events = deal.play(2, &cs(&["QH"])).unwrap();
    assert_eq!(events[0], Event::Responded { seat: 2, beat: false });
    assert!(matches!(events[1], Event::TrickTaken { winner: 1, .. }));
}

#[test]
fn combinations_are_detected() {
    let t = Suit::Spades;
    assert_eq!(Combination::of(&cs(&["6S", "7S", "QS", "AS"]), t), Some(Combination::FourTrumps));
    assert_eq!(Combination::of(&cs(&["6H", "7H", "QH", "AH"]), t), Some(Combination::Molodka));
    assert_eq!(Combination::of(&cs(&["AS", "AH", "AD", "6C"]), t), Some(Combination::ThreeAces));
    assert_eq!(Combination::of(&cs(&["AC", "AH", "AD", "6C"]), t), None, "kozir tuzisiz uch tuz emas");
    assert_eq!(Combination::of(&cs(&["AC", "10H", "AD", "10S"]), t), Some(Combination::AcesAndTens));
    assert_eq!(Combination::of(&cs(&["AC", "10H", "KD", "10S"]), t), None);
    assert_eq!(Combination::of(&cs(&["6S", "7S", "QS"]), t), None, "faqat to'liq qo'l");
}

#[test]
fn combination_holder_leads_out_of_turn() {
    // Kozir ♠. 1-o'rinda molodka (to'rtta ♥). Navbat 0-o'rinda.
    let deck = deck_with(&[["6C", "7C", "8C", "9D"], ["6H", "7H", "8H", "9H"]], "AS");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    assert_eq!(deal.combination_claimant(), Some((1, Combination::Molodka)));
    assert!(deal.can_act(1));
    let events = deal.play(1, &cs(&["6H", "7H", "8H", "9H"])).unwrap();
    assert_eq!(events, vec![Event::Led { seat: 1, count: 4, combination: Some(Combination::Molodka) }]);
    assert_eq!(deal.turn(), 0);
    // Kombinatsiya egasi bor paytda navbatdagi o'yinchi ham kutadi (server
    // ogohlantirib, kombinatsiyani o'zi yuradi).
    let deck = deck_with(&[["6C", "7C", "8C", "9D"], ["6H", "7H", "8H", "9H"]], "AS");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    assert_eq!(deal.combination_lead(), Some(ComboLead { seat: 1, kind: Combination::Molodka }));
    assert!(!deal.can_act(0));
    assert_eq!(deal.play(0, &cs(&["6C"])), Err(BuraError::NotYourTurn));
    // Kombinatsiyasiz o'yinchi navbatsiz yura olmaydi.
    let deck = deck_with(&[["6C", "7C", "8C", "9D"], ["6H", "7H", "8H", "9S"]], "AS");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    assert_eq!(deal.combination_claimant(), None);
    assert_eq!(deal.play(1, &cs(&["6H"])), Err(BuraError::NotYourTurn));
}

#[test]
fn closest_claimant_wins_tie() {
    let deck = deck_with(&[["6C", "7C", "8C", "9D"], ["10H", "AH", "AC", "10C"], ["6H", "7H", "8H", "9H"]], "AS");
    let config = BuraConfig { players: 3, penalty_limit: 12, closed_discards: false, teams: false };
    let deal = Deal::new(config, deck, Some(0)).unwrap();
    assert_eq!(deal.combination_claimant(), Some((1, Combination::AcesAndTens)));
    assert!(!deal.can_act(2));
}

#[test]
fn penalty_tables() {
    for (p, two, many) in [
        (0, 6, 6),
        (1, 4, 4),
        (20, 4, 4),
        (21, 4, 2),
        (30, 4, 2),
        (31, 2, 2),
        (39, 2, 2),
        (40, 2, 0),
        (59, 2, 0),
        (61, 0, 0),
        (120, 0, 0),
    ] {
        assert_eq!(penalty_for(p, 2), two, "2 kishi, {p} ochko");
        assert_eq!(penalty_for(p, 3), many, "3 kishi, {p} ochko");
        assert_eq!(penalty_for(p, 4), many, "4 kishi, {p} ochko");
    }
}

#[test]
fn two_player_series_with_draw_debt() {
    let mut s = Series::new(BuraConfig { players: 2, penalty_limit: 6, closed_discards: false, teams: false }).unwrap();
    assert_eq!(s.record_deal(&[60, 60], 1).unwrap(), vec![0, 0]);
    assert_eq!(s.draw_debt(), 4);
    assert_eq!(s.next_first_leader(), Some(1));
    // Keyingi yutqazgan 2 + 4 qarz oladi va chegaraga yetadi.
    assert_eq!(s.record_deal(&[80, 40], 0).unwrap(), vec![0, 6]);
    assert_eq!(s.draw_debt(), 0);
    assert_eq!(s.status(), &SeriesStatus::Finished { winner: 0 });
    assert_eq!(s.standings(), vec![Standing { place: 1, seats: vec![0] }, Standing { place: 2, seats: vec![1] }]);
    assert!(s.record_deal(&[60, 60], 0).is_err(), "tugagan seriyaga yozilmaydi");
}

#[test]
fn consecutive_draws_accumulate_debt() {
    let mut s =
        Series::new(BuraConfig { players: 2, penalty_limit: 12, closed_discards: false, teams: false }).unwrap();
    s.record_deal(&[60, 60], 0).unwrap();
    s.record_deal(&[60, 60], 0).unwrap();
    assert_eq!(s.draw_debt(), 8);
    assert_eq!(s.record_deal(&[0, 120], 1).unwrap(), vec![14, 0]);
}

#[test]
fn four_player_series_ends_when_first_player_reaches_limit() {
    let mut s = Series::new(BuraConfig { players: 4, penalty_limit: 6, closed_discards: false, teams: false }).unwrap();
    s.record_deal(&[10, 30, 40, 40], 1).unwrap(); // 4, 2, 0, 0
    assert_eq!(s.status(), &SeriesStatus::InProgress);
    assert_eq!(s.active_seats(), &[0, 1, 2, 3]);
    s.record_deal(&[20, 50, 25, 25], 1).unwrap(); // 4, 0, 2, 2 -> 0-o'rin 8 jarima, seriya tugaydi
    assert_eq!(s.penalties(), &[8, 2, 2, 2]);
    // 1, 2, 3 o'rinlar 2 jarimada teng: oxirgi tarqatishdagi ochko hal qiladi (50 > 25 = 25).
    assert_eq!(s.status(), &SeriesStatus::Finished { winner: 1 });
    assert_eq!(
        s.standings(),
        vec![
            Standing { place: 1, seats: vec![1] },
            Standing { place: 2, seats: vec![2, 3] },
            Standing { place: 4, seats: vec![0] },
        ],
        "to'liq tenglikda o'rin bo'linadi"
    );
}

#[test]
fn simultaneous_limit_ranks_by_penalty_then_points() {
    let mut s = Series::new(BuraConfig { players: 3, penalty_limit: 6, closed_discards: false, teams: false }).unwrap();
    s.record_deal(&[25, 25, 70], 0).unwrap(); // 2, 2, 0
    s.record_deal(&[10, 15, 95], 0).unwrap(); // 4, 4, 0 -> 0 va 1 bir vaqtda 6 jarimada
    assert_eq!(s.status(), &SeriesStatus::Finished { winner: 2 });
    let st = s.standings();
    assert_eq!(st[1], Standing { place: 2, seats: vec![1] }, "teng jarimada oxirgi tarqatishda ko'proq ochko ustun");
    assert_eq!(st[2], Standing { place: 3, seats: vec![0] });
}

#[test]
fn three_player_series_ranks_the_two_who_stay() {
    let mut s = Series::new(BuraConfig { players: 3, penalty_limit: 6, closed_discards: false, teams: false }).unwrap();
    s.record_deal(&[40, 40, 40], 0).unwrap(); // hech kimga jarima yo'q
    s.record_deal(&[30, 50, 40], 0).unwrap(); // 2, 0, 0
    s.record_deal(&[0, 15, 105], 0).unwrap(); // 6, 4, 0 -> 0-o'rin 8, tugaydi
    assert_eq!(s.status(), &SeriesStatus::Finished { winner: 2 });
    assert_eq!(
        s.standings(),
        vec![
            Standing { place: 1, seats: vec![2] },
            Standing { place: 2, seats: vec![1] },
            Standing { place: 3, seats: vec![0] }
        ]
    );
    assert!(s.record_deal(&[40, 40, 40], 0).is_err(), "tugagan seriyaga yozilmaydi");

    // Hamma bir vaqtda chegarada va to'liq teng: birinchi o'rin bo'linadi.
    let mut s = Series::new(BuraConfig { players: 4, penalty_limit: 6, closed_discards: false, teams: false }).unwrap();
    s.record_deal(&[10, 10, 10, 90], 0).unwrap(); // 4, 4, 4, 0
    s.record_deal(&[30, 30, 30, 30], 0).unwrap(); // 6, 6, 6, 2
    assert_eq!(s.status(), &SeriesStatus::Finished { winner: 3 });
    assert_eq!(s.standings()[1], Standing { place: 2, seats: vec![0, 1, 2] });
}

/// Oddiy aniq takrorlanadigan tasodifiy son generatori (testlar uchun).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn shuffle(&mut self, v: &mut [Card]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

fn random_move(deal: &Deal, rng: &mut Lcg) -> (usize, Vec<Card>) {
    if let Some((seat, _)) = deal.combination_claimant() {
        if rng.below(2) == 0 {
            let hand = deal.hand(seat);
            let suit = hand[rng.below(hand.len())].suit;
            return (seat, hand.iter().copied().filter(|c| c.suit == suit).collect());
        }
    }
    // Kombinatsiya bo'lsa faqat uning egasi yura oladi.
    let seat = deal.combination_lead().map_or(deal.turn(), |c| c.seat);
    let hand = deal.hand(seat).to_vec();
    match deal.required_count() {
        None => {
            let suit = hand[rng.below(hand.len())].suit;
            let same: Vec<Card> = hand.iter().copied().filter(|c| c.suit == suit).collect();
            let k = 1 + rng.below(same.len());
            (seat, same[..k].to_vec())
        }
        Some(k) => {
            let mut h = hand.clone();
            rng.shuffle(&mut h);
            (seat, h[..k].to_vec())
        }
    }
}

#[test]
fn random_full_games_keep_invariants() {
    for players in 2..=4 {
        for seed in 0..300u64 {
            let mut rng = Lcg(seed * 7919 + players as u64);
            let mut deck = deck36();
            rng.shuffle(&mut deck);
            let config = BuraConfig { players, penalty_limit: 12, closed_discards: seed % 2 == 0, teams: false };
            let mut deal = Deal::new(config, deck, None).unwrap();
            let mut steps = 0;
            while !deal.is_finished() {
                let (seat, cards) = random_move(&deal, &mut rng);
                deal.play(seat, &cards).unwrap_or_else(|e| panic!("{players} kishi, seed {seed}: {e}"));
                let counts: Vec<usize> = (0..players).map(|s| deal.hand(s).len()).collect();
                if deal.awaiting_lead() {
                    assert!(counts.iter().all(|&n| n == counts[0]), "qo'llar teng: {counts:?}");
                }
                assert!(counts.iter().all(|&n| n <= 4));
                steps += 1;
                assert!(steps < 500, "o'yin tugashi kerak");
            }
            assert_eq!(deal.points().iter().sum::<u32>(), TOTAL_POINTS);
            assert_eq!(deal.stock_len(), 0);
            assert!(deal.last_trick_winner().is_some());
            assert_eq!(deal.play(0, &[]), Err(BuraError::DealOver));
        }
    }
}

#[test]
fn random_series_finish() {
    for players in 2..=4 {
        for seed in 0..40u64 {
            let mut rng = Lcg(seed + 1000 * players as u64);
            let mut series =
                Series::new(BuraConfig { players, penalty_limit: 6, closed_discards: false, teams: false }).unwrap();
            let mut deals = 0;
            while !matches!(series.status(), SeriesStatus::Finished { .. }) {
                let mut deck = deck36();
                rng.shuffle(&mut deck);
                let mut deal = Deal::new(series.next_deal_config(), deck, series.next_first_leader()).unwrap();
                while !deal.is_finished() {
                    let (seat, cards) = random_move(&deal, &mut rng);
                    deal.play(seat, &cards).unwrap();
                }
                series.record_deal(&deal.points(), deal.last_trick_winner().unwrap()).unwrap();
                deals += 1;
                assert!(deals < 200);
            }
            let placed: usize = series.standings().iter().map(|s| s.seats.len()).sum();
            assert_eq!(placed, players, "har bir o'yinchi o'rin oladi");
        }
    }
}

#[test]
fn combination_cards_lead_together_even_mixed_suits() {
    // Kozir ♠. 0-o'rinda Moskva (A♠ A♥ A♦ va K♦): uch tuz birga tashlanadi.
    let deck = deck_with(&[["AS", "AH", "AD", "KD"], ["6C", "7C", "8C", "9C"]], "10S");
    let mut deal = Deal::new(two(false), deck.clone(), Some(0)).unwrap();
    assert_eq!(Combination::ThreeAces.cards(&cs(&["AS", "AH", "AD", "KD"])), cs(&["AS", "AH", "AD"]));
    let events = deal.play(0, &cs(&["AH", "AS", "AD"])).unwrap();
    assert_eq!(events, vec![Event::Led { seat: 0, count: 3, combination: Some(Combination::ThreeAces) }]);
    // Kombinatsiyadan tashqari aralash mast bo'lmaydi.
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    assert_eq!(deal.play(0, &cs(&["AH", "KD"])), Err(BuraError::MixedSuits));
    // To'rt konca: to'rtalasi birga.
    let deck = deck_with(&[["AC", "10H", "AD", "10S"], ["6C", "7C", "8C", "9C"]], "QS");
    let mut deal = Deal::new(two(false), deck, Some(0)).unwrap();
    assert!(deal.play(0, &cs(&["AC", "10H", "AD", "10S"])).is_ok());
}

#[test]
fn bot_leads_whole_combination() {
    use kartaxona_core::bot::bura_move;
    let deck = deck_with(&[["AS", "AH", "AD", "KD"], ["6C", "7C", "8C", "9C"]], "10S");
    let deal = Deal::new(two(false), deck, Some(0)).unwrap();
    let mut mv = bura_move(&deal.view(0)).unwrap();
    mv.sort_by_key(|c| c.to_string());
    let mut want = cs(&["AS", "AH", "AD"]);
    want.sort_by_key(|c| c.to_string());
    assert_eq!(mv, want, "bot Moskvani uch tuz bilan yuradi, tuz va qirol bilan emas");
}

fn teams(limit: u32) -> BuraConfig {
    BuraConfig { players: 4, penalty_limit: limit, closed_discards: false, teams: true }
}

#[test]
fn teams_only_with_four_players() {
    assert!(teams(12).validate().is_ok());
    assert!(BuraConfig { players: 3, ..teams(12) }.validate().is_err());
    assert!(BuraConfig { players: 2, ..teams(12) }.validate().is_err());
    assert_eq!(teams(12).partner(0), Some(2));
    assert_eq!(teams(12).partner(3), Some(1));
    assert_eq!(BuraConfig { teams: false, ..teams(12) }.partner(0), None);
}

#[test]
fn team_series_sums_partner_points_and_uses_two_sided_table() {
    let mut s = Series::new(teams(12)).unwrap();
    assert_eq!(s.team_of(2), Some(0));
    // 0+2 juft 20+30=50, 1+3 juft 40+30=70: 50 ochko uchun 2 jarima ikkala sherikka.
    assert_eq!(s.record_deal(&[20, 40, 30, 30], 1).unwrap(), vec![2, 0, 2, 0]);
    assert_eq!(s.penalties(), &[2, 0, 2, 0]);
    assert_eq!(s.active_seats(), &[0, 1, 2, 3], "sheriklikda hech kim chiqmaydi");
    assert_eq!(s.next_deal_config().players, 4);
    assert!(s.next_deal_config().teams);
    // 60–60: jarima yo'q, keyingi yutqazgan juftga qo'shimcha 4.
    assert_eq!(s.record_deal(&[30, 30, 30, 30], 2).unwrap(), vec![0, 0, 0, 0]);
    assert_eq!(s.draw_debt(), 4);
    // 1+3 juft 25 ochko: 4 + 4 qarz.
    assert_eq!(s.record_deal(&[50, 10, 45, 15], 0).unwrap(), vec![0, 8, 0, 8]);
    assert_eq!(s.draw_debt(), 0);
    assert_eq!(s.status(), &SeriesStatus::InProgress);
    // 0+2 juft 0 ochko: 6 jarima, jami 8; 1+3 hali 8. Keyin 1+3 yana 4 oladi -> 12, yutqazadi.
    s.record_deal(&[0, 60, 0, 60], 1).unwrap();
    assert_eq!(s.penalties(), &[8, 8, 8, 8]);
    s.record_deal(&[40, 10, 50, 20], 2).unwrap();
    assert_eq!(s.status(), &SeriesStatus::Finished { winner: 0 });
    assert_eq!(
        s.standings(),
        vec![Standing { place: 1, seats: vec![0, 2] }, Standing { place: 3, seats: vec![1, 3] }],
        "g'olib juft birinchi o'rinni bo'lishadi"
    );
    assert!(s.record_deal(&[30, 30, 30, 30], 0).is_err());
}
