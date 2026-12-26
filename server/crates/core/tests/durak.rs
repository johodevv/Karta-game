use kartaxona_core::bot;
use kartaxona_core::card::{deck36, Card, Suit};
use kartaxona_core::durak::{beats, Durak, DurakAction, DurakConfig, DurakError, DurakEvent, RoundOutcome};

fn c(s: &str) -> Card {
    s.parse().unwrap()
}

/// Berilgan 6 kartali qo'llar va kozir bilan dasta.
fn deck_with(hands: &[[&str; 6]], trump: &str) -> Vec<Card> {
    let mut deck = Vec::new();
    for round in 0..6 {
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

fn cfg(players: usize, passing: bool) -> DurakConfig {
    DurakConfig { players, passing }
}

const A: [&str; 6] = ["8H", "8C", "7S", "QD", "6C", "9C"];
const B: [&str; 6] = ["10H", "KS", "AC", "9D", "JH", "6D"];

#[test]
fn beating_rule() {
    let t = Suit::Diamonds;
    assert!(beats(c("10H"), c("8H"), t));
    assert!(!beats(c("7H"), c("8H"), t));
    assert!(beats(c("6D"), c("AS"), t), "kozir oddiy kartani yopadi");
    assert!(!beats(c("AS"), c("6D"), t));
    assert!(beats(c("7D"), c("6D"), t));
    assert!(!beats(c("QS"), c("AC"), t), "boshqa mast yopmaydi");
    assert!(beats(c("JH"), c("10H"), t), "Durak'da 10 valetdan kichik");
}

#[test]
fn deal_and_first_attacker() {
    let g = Durak::new(cfg(2, false), deck_with(&[A, B], "AD"), None).unwrap();
    assert_eq!(g.trump(), Suit::Diamonds);
    // Kozir ♦: 0-o'rinda Q♦, 1-o'rinda 6♦, 9♦ — 1-o'rin boshlaydi.
    assert_eq!(g.attacker(), 1);
    assert_eq!(g.defender(), 0);
    assert_eq!(g.stock_len(), 24);
    assert_eq!(g.limit(), 5, "birinchi hujum 5 karta");
}

#[test]
fn beat_and_discard() {
    let mut g = Durak::new(cfg(2, false), deck_with(&[A, B], "AS"), Some(1)).unwrap();
    // 1-o'rin hujum qiladi, 0-o'rin himoyada. Kozir ♠.
    assert_eq!(g.awaiting(), vec![1]);
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("8H")])), Err(DurakError::NotYourRole));
    g.act(1, DurakAction::Attack(vec![c("JH")])).unwrap();
    assert_eq!(
        g.act(0, DurakAction::Beat { attack: c("JH"), with: c("8H") }),
        Err(DurakError::CannotBeat { attack: c("JH"), with: c("8H") })
    );
    assert_eq!(g.act(1, DurakAction::Done), Err(DurakError::NotAllBeaten));
    assert_eq!(g.awaiting(), vec![0], "himoyachini kutadi");
    g.act(0, DurakAction::Beat { attack: c("JH"), with: c("7S") }).unwrap();
    assert_eq!(g.awaiting(), vec![1], "hujumchidan qo'shish yoki tamom kutiladi");
    let events = g.act(1, DurakAction::Done).unwrap();
    assert!(events.contains(&DurakEvent::RoundEnded { outcome: RoundOutcome::Discarded, drawn: vec![1, 1] }));
    assert_eq!(g.attacker(), 0, "muvaffaqiyatli himoyachi keyingi hujumchi");
    assert_eq!(g.limit(), 6, "keyingi hujumlar 6 karta");
    assert_eq!(g.discarded(), 2);
}

#[test]
fn throw_in_needs_rank_on_table_and_respects_limit() {
    let a = ["8H", "8C", "8D", "8S", "6C", "9C"];
    let b = ["10H", "KS", "AC", "9D", "JH", "6D"];
    let mut g = Durak::new(cfg(2, false), deck_with(&[a, b], "AH"), Some(0)).unwrap();
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("8H"), c("6C")])), Err(DurakError::MixedRanks));
    g.act(0, DurakAction::Attack(vec![c("8H"), c("8C")])).unwrap();
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("9C")])), Err(DurakError::RankNotOnTable(c("9C"))));
    g.act(0, DurakAction::Attack(vec![c("8D"), c("8S")])).unwrap();
    assert_eq!(g.table().len(), 4);
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("6C")])), Err(DurakError::RankNotOnTable(c("6C"))));
}

#[test]
fn first_attack_limit_is_five_and_defender_hand() {
    let a = ["8H", "8C", "8D", "8S", "9H", "9C"];
    let b = ["10H", "KS", "AC", "9D", "JH", "6D"];
    let mut g = Durak::new(cfg(2, false), deck_with(&[a, b], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H"), c("8C"), c("8D"), c("8S")])).unwrap();
    // Himoyachi 9♦ ni olmadi. 9 qiymati stolda yo'q, faqat 8.
    g.act(1, DurakAction::Take).unwrap();
    // «Olaman»dan keyin ham chegaragacha qo'shish mumkin, lekin 9 stolda yo'q.
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("9H")])), Err(DurakError::RankNotOnTable(c("9H"))));
    let events = g.act(0, DurakAction::Done).unwrap();
    assert!(events
        .contains(&DurakEvent::RoundEnded { outcome: RoundOutcome::Taken { seat: 1, count: 4 }, drawn: vec![4, 0] }));
    assert_eq!(g.hand(1).len(), 10);
    assert_eq!(g.attacker(), 0, "olgan himoyachi navbatni o'tkazib yuboradi");
}

#[test]
fn limit_counts_cards_even_after_take() {
    let a = ["8H", "8C", "8D", "8S", "6H", "6C"];
    let b = ["10H", "6S", "6D", "9D", "JH", "AD"];
    let mut g = Durak::new(cfg(2, false), deck_with(&[a, b], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("6H"), c("6C")])).unwrap();
    g.act(1, DurakAction::Beat { attack: c("6H"), with: c("10H") }).unwrap();
    g.act(1, DurakAction::Take).unwrap();
    assert_eq!(g.act(1, DurakAction::Take), Err(DurakError::AlreadyTaking));
    assert_eq!(g.act(1, DurakAction::Beat { attack: c("6C"), with: c("AD") }), Err(DurakError::AlreadyTaking));
    // 6, 10 qiymatlari stolda. 8 yo'q.
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("8H")])), Err(DurakError::RankNotOnTable(c("8H"))));
}

#[test]
fn passing_variant() {
    let a = ["8H", "8C", "7S", "QD", "6C", "9C"];
    let b = ["8S", "KS", "AC", "9D", "JH", "6D"];
    let mut plain = Durak::new(cfg(2, false), deck_with(&[a, b], "AH"), Some(0)).unwrap();
    plain.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    assert_eq!(plain.act(1, DurakAction::Transfer(vec![c("8S")])), Err(DurakError::PassingDisabled));

    let mut g = Durak::new(cfg(2, true), deck_with(&[a, b], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    assert_eq!(g.act(1, DurakAction::Transfer(vec![c("9D")])), Err(DurakError::RankNotOnTable(c("9D"))));
    let events = g.act(1, DurakAction::Transfer(vec![c("8S")])).unwrap();
    assert_eq!(events[0], DurakEvent::Transferred { from: 1, to: 0, cards: vec![c("8S")] });
    assert_eq!(g.defender(), 0);
    assert_eq!(g.attacker(), 1);
    // Yangi himoyachi ham o'tkaza oladi, himoya boshlanmagan.
    g.act(0, DurakAction::Transfer(vec![c("8C")])).unwrap();
    assert_eq!(g.defender(), 1);
    assert_eq!(g.table().len(), 3);
    // Himoya boshlangach o'tkazib bo'lmaydi.
    g.act(1, DurakAction::Beat { attack: c("8H"), with: c("JH") }).unwrap();
    assert_eq!(g.act(1, DurakAction::Transfer(vec![c("9D")])), Err(DurakError::DefenceStarted));
}

#[test]
fn transfer_needs_next_player_to_hold_enough() {
    let a = ["8H", "8C", "8D", "QD", "6C", "9C"];
    let b = ["8S", "KS", "AC", "9D", "JH", "6D"];
    let cc = ["7H", "7C", "7D", "QS", "QH", "QC"];
    let mut g = Durak::new(cfg(3, true), deck_with(&[a, b, cc], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H"), c("8C"), c("8D")])).unwrap();
    // 3-o'yinchida 6 karta, 4 karta o'tkazish mumkin.
    g.act(1, DurakAction::Transfer(vec![c("8S")])).unwrap();
    assert_eq!(g.defender(), 2);
    assert_eq!(g.attacker(), 1);
}

#[test]
fn three_players_others_throw_in() {
    let a = ["8H", "6C", "7S", "QD", "6S", "9C"];
    let b = ["10H", "KS", "AC", "9D", "JH", "6D"];
    let cc = ["8C", "10C", "7D", "QS", "QH", "8D"];
    let mut g = Durak::new(cfg(3, false), deck_with(&[a, b, cc], "AH"), Some(0)).unwrap();
    assert_eq!(g.act(2, DurakAction::Attack(vec![c("8C")])), Err(DurakError::NotYourRole), "avval asosiy hujumchi");
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    g.act(2, DurakAction::Attack(vec![c("8C")])).unwrap();
    g.act(1, DurakAction::Beat { attack: c("8H"), with: c("10H") }).unwrap();
    g.act(1, DurakAction::Beat { attack: c("8C"), with: c("AC") }).unwrap();
    // 10 qiymati endi stolda — 3-o'yinchi 10♣ tashlay oladi.
    g.act(0, DurakAction::Done).unwrap();
    g.act(2, DurakAction::Attack(vec![c("10C")])).unwrap();
    g.act(1, DurakAction::Take).unwrap();
    g.act(0, DurakAction::Done).unwrap();
    let events = g.act(2, DurakAction::Done).unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(e, DurakEvent::RoundEnded { outcome: RoundOutcome::Taken { seat: 1, count: 5 }, .. })));
    assert_eq!(g.attacker(), 2, "olgan himoyachidan keyingi o'yinchi hujum qiladi");
}

#[test]
fn view_hides_other_hands() {
    let g = Durak::new(cfg(2, false), deck_with(&[A, B], "AS"), Some(0)).unwrap();
    let v = g.view(0);
    assert_eq!(v.hand, g.hand(0));
    assert_eq!(v.hand_counts, vec![6, 6]);
    let text = format!("{v:?}");
    for card in g.hand(1) {
        assert!(!text.contains(&format!("{card:?}")));
    }
}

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

/// Faqat botlar o'ynaydigan to'liq o'yin. Har bir harakat qonuniy bo'lishi va
/// o'yin tugashi kerak.
fn play_bots(players: usize, passing: bool, seed: u64) -> Durak {
    let mut rng = Lcg(seed);
    let mut deck = deck36();
    rng.shuffle(&mut deck);
    let mut g = Durak::new(cfg(players, passing), deck, None).unwrap();
    let mut steps = 0;
    while !g.is_finished() {
        let mut acted = false;
        for seat in 0..players {
            if let Some(action) = bot::durak_move(&g.view(seat)) {
                assert!(
                    g.awaiting().contains(&seat),
                    "bot faqat kutilganda yuradi: {seat} {:?} {action:?}",
                    g.awaiting()
                );
                g.act(seat, action.clone())
                    .unwrap_or_else(|e| panic!("{players} kishi, seed {seed}, {seat}-o'rin {action:?}: {e}"));
                acted = true;
                break;
            }
        }
        assert!(g.is_finished() || !g.awaiting().is_empty());
        assert!(acted, "{players} kishi, seed {seed}: hech kim harakat qilmadi, o'yin qotib qoldi");
        steps += 1;
        assert!(steps < 2000, "o'yin tugashi kerak");
    }
    g
}

#[test]
fn bot_games_finish_and_keep_all_cards() {
    for players in 2..=4 {
        for passing in [false, true] {
            for seed in 0..200 {
                let g = play_bots(players, passing, seed * 31 + players as u64);
                let in_hands: usize = (0..players).map(|s| g.hand(s).len()).sum();
                assert_eq!(in_hands + g.discarded(), 36, "kartalar yo'qolmaydi");
                match g.loser() {
                    Some(l) => {
                        assert!(!g.hand(l).is_empty());
                        assert_eq!((0..players).filter(|&s| !g.hand(s).is_empty()).count(), 1);
                    }
                    None => assert_eq!(in_hands, 0, "durangda hech kimda karta qolmaydi"),
                }
            }
        }
    }
}

/// Himoyachi oxirgi kartani yopganda (hujumchining qo'li bo'sh yoki chegara to'lgan) raund shu
/// zahoti tugaydi. Mijoz bu kartani ham ko'rsatishi uchun oxirgi stol ko'rinishda qoladi.
#[test]
fn last_round_table_stays_in_view() {
    for (seed_first, take) in [(1usize, false), (1, true)] {
        let mut g = Durak::new(cfg(2, false), deck_with(&[A, B], "AS"), Some(seed_first)).unwrap();
        assert_eq!((g.view(0).rounds, g.view(0).last_table.len()), (0, 0));
        // 1-o'rin JH bilan yuradi: 0-o'rinda ♥ dan faqat 8H bor, kozir 7S yopadi.
        g.act(1, DurakAction::Attack(vec![c("JH")])).unwrap();
        assert_eq!(g.view(0).rounds, 0);
        if take {
            g.act(0, DurakAction::Take).unwrap();
        } else {
            g.act(0, DurakAction::Beat { attack: c("JH"), with: c("7S") }).unwrap();
        }
        g.act(1, DurakAction::Done).unwrap();
        for seat in 0..2 {
            let v = g.view(seat);
            assert_eq!(v.rounds, 1);
            assert!(v.table.is_empty());
            assert_eq!(v.last_table.len(), 1);
            assert_eq!(v.last_table[0].attack, c("JH"));
            assert_eq!(v.last_table[0].defense, (!take).then(|| c("7S")));
            assert_eq!(v.last_taker, take.then_some(0));
            assert_eq!(v.last_by, Some(1), "raundni hujumchining «bo'ldi»si tugatdi");
        }
    }
}

/// Butun o'yin davomida: raund tugagan har xabarda oxirgi stol bor va undagi kartalar soni
/// qo'llar o'zgarishiga mos (mijoz shundan animatsiya tuzadi, flow.js).
#[test]
fn round_history_matches_hands_in_bot_games() {
    use kartaxona_core::card::Card as C;
    for seed in 0..60usize {
        let players = 2 + seed % 3;
        let mut deck: Vec<C> = deck36();
        // Oddiy aralashtirish (rand kutubxonasisiz).
        let mut x = seed as u64 * 7919 + 13;
        for i in (1..deck.len()).rev() {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            deck.swap(i, (x >> 33) as usize % (i + 1));
        }
        let mut g = Durak::new(cfg(players, seed % 2 == 0), deck, None).unwrap();
        for _ in 0..2000 {
            if g.is_finished() {
                break;
            }
            let before = g.view(0);
            let (seat, action) = (0..players)
                .chain(0..players)
                .find_map(|s| bot::durak_move(&g.view(s)).map(|a| (s, a)))
                .expect("kimdir yura oladi");
            g.act(seat, action).unwrap();
            let after = g.view(0);
            if after.rounds == before.rounds {
                continue;
            }
            assert_eq!(after.rounds, before.rounds + 1);
            assert_eq!(after.last_by, Some(seat));
            assert!(!after.last_table.is_empty());
            let count =
                |t: &[kartaxona_core::durak::Pair]| t.iter().map(|p| 1 + p.defense.is_some() as usize).sum::<usize>();
            let fresh = count(&after.last_table) - count(&before.table);
            let mut hands = before.hand_counts.clone();
            hands[seat] -= fresh;
            if let Some(t) = after.last_taker {
                hands[t] += count(&after.last_table);
            }
            let drawn = before.stock - after.stock;
            assert_eq!(hands.iter().sum::<usize>() + drawn, after.hand_counts.iter().sum::<usize>());
            assert!(hands.iter().zip(&after.hand_counts).all(|(a, b)| a <= b), "qo'llar faqat dastadan to'ladi");
        }
        assert!(g.is_finished());
    }
}

/// Himoyachiga faqat ikki yonidagi o'yinchi tashlaydi: to'rt kishida qarshisidagi kutadi va uning
/// «Bito» sini ham hech kim kutmaydi.
#[test]
fn only_neighbours_throw_in() {
    let a = ["8H", "6C", "7S", "QD", "6S", "9C"];
    let b = ["10H", "KS", "AC", "9D", "JH", "6D"];
    let cc = ["8C", "10C", "7D", "QS", "QH", "JC"];
    let d = ["8D", "10D", "7C", "KD", "KH", "AS"];
    let mut g = Durak::new(cfg(4, false), deck_with(&[a, b, cc, d], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    assert_eq!(g.view(3).throwers, [0, 2]);
    g.act(1, DurakAction::Beat { attack: c("8H"), with: c("10H") }).unwrap();
    assert_eq!(g.awaiting(), [0, 2]);
    assert_eq!(g.act(3, DurakAction::Attack(vec![c("10D")])), Err(DurakError::NotYourRole));
    assert_eq!(g.act(3, DurakAction::Done), Err(DurakError::NotYourRole));
    assert_eq!(bot::durak_move(&g.view(3)), None);
    g.act(2, DurakAction::Attack(vec![c("10C")])).unwrap();
    g.act(1, DurakAction::Take).unwrap();
    assert_eq!(g.act(3, DurakAction::Attack(vec![c("8D")])), Err(DurakError::NotYourRole), "olayotganga ham");
    g.act(2, DurakAction::Attack(vec![c("8C")])).unwrap();
    g.act(0, DurakAction::Done).unwrap();
    g.act(2, DurakAction::Done).unwrap();
    // Olgan o'tkazib yuboradi: 2 yuradi, 3 himoyada, endi tashlaydiganlar 2 va 0.
    assert_eq!((g.attacker(), g.defender()), (2, 3));
    assert_eq!(g.view(0).throwers, [0, 2]);
}

/// O'tkazilgach yonidagilar yangi himoyachiga qarab hisoblanadi.
#[test]
fn neighbours_follow_the_transfer() {
    let a = ["8H", "6C", "7S", "QD", "6S", "9C"];
    let b = ["8S", "KS", "AC", "9D", "JH", "6D"];
    let cc = ["9H", "10C", "7D", "QS", "QH", "JC"];
    let d = ["8D", "10D", "7C", "KD", "KH", "AS"];
    let mut g = Durak::new(cfg(4, true), deck_with(&[a, b, cc, d], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    g.act(1, DurakAction::Transfer(vec![c("8S")])).unwrap();
    assert_eq!((g.defender(), g.view(0).throwers), (2, vec![1, 3]));
    assert_eq!(g.act(0, DurakAction::Attack(vec![c("8H")])), Err(DurakError::CardNotInHand(c("8H"))));
    g.act(3, DurakAction::Attack(vec![c("8D")])).unwrap();
}

/// Bir o'yinchi chiqib uch kishi qolsa hamma yonma-yon: ikkalasi ham tashlaydi. Butun o'yin davomida
/// tashlaydiganlar har doim himoyachining faol qo'shnilari va kutilayotganlar shulardan.
#[test]
fn throwers_are_always_the_active_neighbours() {
    for seed in 0..120u64 {
        let players = 2 + (seed % 3) as usize;
        let mut rng = Lcg(seed * 97 + 5);
        let mut deck = deck36();
        rng.shuffle(&mut deck);
        let mut g = Durak::new(cfg(players, seed % 2 == 0), deck, None).unwrap();
        while !g.is_finished() {
            let v = g.view(0);
            let active: Vec<usize> = (0..players).filter(|&s| !v.out[s]).collect();
            let at = active.iter().position(|&s| s == v.defender).unwrap();
            let n = active.len();
            let mut near = vec![active[(at + n - 1) % n], active[(at + 1) % n]];
            near.sort_unstable();
            near.dedup();
            assert_eq!(v.throwers, near);
            assert!(near.contains(&v.attacker));
            assert!(g.awaiting().iter().all(|s| near.contains(s) || *s == v.defender));
            let (s, a) = (0..players).find_map(|s| bot::durak_move(&g.view(s)).map(|a| (s, a))).unwrap();
            g.act(s, a).unwrap();
        }
    }
}

/// Kesa olmay olgan o'yinchi yurmaydi: keyingisi undan keyingiga yuradi, to'rt kishida olgan odam
/// o'sha yurishga karta ham qo'sha olmaydi.
#[test]
fn who_takes_loses_the_turn() {
    let a = ["8H", "6C", "7S", "QD", "6S", "9C"];
    let b = ["10H", "KS", "AC", "9D", "JH", "6D"];
    let cc = ["8C", "10C", "7D", "QS", "QH", "JC"];
    let d = ["8D", "10D", "7C", "KD", "KH", "AS"];
    let mut g = Durak::new(cfg(4, false), deck_with(&[a, b, cc, d], "AH"), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    g.act(1, DurakAction::Take).unwrap();
    g.act(0, DurakAction::Done).unwrap();
    g.act(2, DurakAction::Done).unwrap();
    assert_eq!(g.awaiting(), [2], "olganning navbati o'tdi");
    assert_eq!(g.act(1, DurakAction::Attack(vec![c("6D")])), Err(DurakError::NotYourRole));
    g.act(2, DurakAction::Attack(vec![c("8C")])).unwrap();
    assert_eq!(g.defender(), 3);
    assert_eq!(g.act(1, DurakAction::Attack(vec![c("8H")])), Err(DurakError::NotYourRole));
}

/// Dastadan: raundni boshlagan birinchi, keyin navbat bilan, himoyachi oxirida. O'tkazilgani tartibni o'zgartirmaydi.
#[test]
fn opener_draws_first_even_after_transfer() {
    let a = ["8H", "6C", "7S", "QD", "6S", "9C"];
    let b = ["8S", "KS", "AC", "9D", "JH", "6D"];
    let cc = ["9H", "10C", "7D", "QS", "QH", "JC"];
    let deck = deck_with(&[a, b, cc], "AH");
    let mut g = Durak::new(cfg(3, true), deck.clone(), Some(0)).unwrap();
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    g.act(1, DurakAction::Transfer(vec![c("8S")])).unwrap();
    assert_eq!((g.view(0).attacker, g.view(0).opener), (1, 0));
    g.act(2, DurakAction::Beat { attack: c("8H"), with: c("9H") }).unwrap();
    g.act(2, DurakAction::Beat { attack: c("8S"), with: c("QS") }).unwrap();
    g.act(0, DurakAction::Done).unwrap();
    g.act(1, DurakAction::Done).unwrap();
    let rest: Vec<Card> = deck[19..].to_vec();
    assert_eq!(g.hand(0).last(), Some(&rest[0]), "boshlagan birinchi oladi");
    assert_eq!(g.hand(1).last(), Some(&rest[1]));
    assert_eq!(g.hand(2)[4..], rest[2..4], "himoyachi oxirida");

    // Ikki kishida hujum boshlaganning o'ziga qaytdi: baribir u birinchi oladi.
    let mut g = Durak::new(cfg(2, true), deck_with(&[a, b], "AH"), Some(0)).unwrap();
    let top = deck_with(&[a, b], "AH")[13];
    g.act(0, DurakAction::Attack(vec![c("8H")])).unwrap();
    g.act(1, DurakAction::Transfer(vec![c("8S")])).unwrap();
    g.act(0, DurakAction::Take).unwrap();
    g.act(1, DurakAction::Done).unwrap();
    assert_eq!(g.hand(0).len(), 7);
    assert_eq!(g.hand(1).last(), Some(&top));
}
