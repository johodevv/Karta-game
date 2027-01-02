use super::*;

#[test]
fn skip_cancels_a_previously_selected_attack() {
    let mut g = game(&[(2, Role::Don)]);
    act(&mut g, 1, Action::Attack { target: 20 });
    act(&mut g, 1, Action::Skip);
    act(&mut g, 2, Action::Attack { target: 21 });
    act(&mut g, 2, Action::CheckCommissioner { target: 22 });
    act(&mut g, 2, Action::Skip);
    let c = step(&mut g);
    assert!(alive(&g, 20) && alive(&g, 21));
    assert!(
        !c.events
            .iter()
            .any(|e| matches!(e, Event::Private { owner: 2, .. }))
    );
}

struct Fixed(u32);
impl Chance for Fixed {
    fn pick(&mut self, upper: u32) -> u32 {
        self.0 % upper.max(1)
    }
}
fn game(roles: &[(Id, Role)]) -> Game {
    let mut g = Game::lobby(Rules {
        afk_limit: 0,
        hacker_after_day: None,
        ..Rules::default()
    })
    .unwrap();
    let mut assignment: BTreeMap<_, _> = roles.iter().copied().collect();
    assignment.entry(1).or_insert(Role::Mafia);
    for id in 20..30 {
        assignment.insert(id, Role::Civilian);
    }
    for &id in assignment.keys() {
        g.join(id, format!("P{id}")).unwrap();
    }
    g.start(&assignment, 100, &mut Fixed(0)).unwrap();
    g
}
fn act(g: &mut Game, id: Id, action: Action) -> Change {
    g.act(
        id,
        action,
        g.revision,
        g.deadline.unwrap() - 1,
        &mut Fixed(0),
    )
    .unwrap()
}
fn step(g: &mut Game) -> Change {
    g.tick(g.deadline.unwrap(), &mut Fixed(0)).unwrap().unwrap()
}
fn next_night(g: &mut Game) {
    step(g);
    step(g);
    assert_eq!(g.phase, Phase::Night);
}
fn alive(g: &Game, id: Id) -> bool {
    g.player(id).unwrap().alive
}
fn item(g: &mut Game, id: Id, code: &str) {
    g.players
        .get_mut(&id)
        .unwrap()
        .inventory
        .insert(code.into(), 1);
}

#[test]
fn every_catalog_role_is_supported_and_rosters_stay_valid() {
    let catalog = crate::catalog::Catalog::load().unwrap();
    for role in Role::ALL {
        assert!(catalog.role(role.code()).is_some(), "{}", role.code());
        assert_eq!(Role::from_code(role.code()), Some(role));
        let g = game(&[(2, role)]);
        let restored = Game::restore(g.snapshot().unwrap()).unwrap();
        assert_eq!(restored.view(2), g.view(2));
    }
    for n in 5..=40 {
        let ids: Vec<_> = (1..=n).collect();
        let mut g = Game::lobby(Rules::default()).unwrap();
        for &id in &ids {
            g.join(id, id.to_string()).unwrap();
        }
        let assignment = default_roster(&ids, &BTreeMap::new(), &mut Fixed(0));
        assert_eq!(assignment.len(), n as usize);
        g.start(&assignment, 0, &mut Fixed(0)).unwrap();
    }
}

#[test]
fn secrets_are_filtered_and_reconnect_keeps_pending_choice() {
    let mut g = game(&[(2, Role::Commissioner), (3, Role::Don), (4, Role::Doctor)]);
    act(&mut g, 2, Action::Inspect { target: 3 });
    let snapshot = g.snapshot().unwrap();
    let mut restored = Game::restore(snapshot).unwrap();
    step(&mut restored);
    let own = restored.view(2);
    assert!(
        own["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e.as_str().unwrap().contains("P3 — don"))
    );
    for viewer in [4, 999] {
        let view = restored.view(viewer);
        assert!(
            view["players"]
                .as_array()
                .unwrap()
                .iter()
                .all(|p| p["role"].is_null())
        );
        assert!(
            !view["events"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e.as_str().unwrap().contains("Tekshiruv:"))
        );
        assert_eq!(view["teammates"], serde_json::json!([]));
        assert!(view.get("actions_pending").is_none());
    }
    assert_eq!(restored.view(1)["teammates"], serde_json::json!(["3"]));
}

#[test]
fn invalid_actions_and_late_callbacks_do_not_mutate() {
    let mut g = game(&[(2, Role::Civilian), (3, Role::Commissioner)]);
    let original = g.snapshot().unwrap();
    assert_eq!(
        g.act(
            2,
            Action::Attack { target: 1 },
            g.revision,
            101,
            &mut Fixed(0)
        )
        .unwrap_err(),
        Error::Role
    );
    assert_eq!(
        g.act(
            1,
            Action::Attack { target: 1 },
            g.revision,
            101,
            &mut Fixed(0)
        )
        .unwrap_err(),
        Error::Role
    );
    assert_eq!(
        g.act(
            3,
            Action::Inspect { target: 999 },
            g.revision,
            101,
            &mut Fixed(0)
        )
        .unwrap_err(),
        Error::Target
    );
    assert_eq!(
        g.act(
            3,
            Action::Inspect { target: 1 },
            g.revision + 1,
            101,
            &mut Fixed(0)
        )
        .unwrap_err(),
        Error::Stale
    );
    assert_eq!(
        g.act(
            3,
            Action::Inspect { target: 1 },
            g.revision,
            g.deadline.unwrap(),
            &mut Fixed(0)
        )
        .unwrap_err(),
        Error::Expired
    );
    assert_eq!(g.snapshot().unwrap(), original);
    step(&mut g);
    assert_eq!(
        g.act(3, Action::Inspect { target: 1 }, 1, 161, &mut Fixed(0))
            .unwrap_err(),
        Error::Stale
    );
}

#[test]
fn don_overrides_mafia_and_has_independent_commissioner_check() {
    let mut g = game(&[(2, Role::Don), (3, Role::Commissioner)]);
    act(&mut g, 1, Action::Attack { target: 20 });
    act(&mut g, 2, Action::Attack { target: 21 });
    act(&mut g, 2, Action::CheckCommissioner { target: 3 });
    step(&mut g);
    assert!(alive(&g, 20));
    assert!(!alive(&g, 21));
    assert!(
        g.view(2)["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e == "P3: Komissar")
    );
}

#[test]
fn commissioner_chooses_one_action_and_sergeant_receives_results_then_promotes() {
    let mut g = game(&[(2, Role::Commissioner), (3, Role::Sergeant)]);
    act(&mut g, 2, Action::Attack { target: 20 });
    act(&mut g, 2, Action::Inspect { target: 1 });
    step(&mut g);
    assert!(alive(&g, 20));
    assert!(
        g.view(3)["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e == "Tekshiruv: P1 — mafia")
    );
    g.leave(2, g.deadline.unwrap() - 1, &mut Fixed(0)).unwrap();
    assert_eq!(g.player(3).unwrap().role, Role::Commissioner);
}

#[test]
fn doctor_cannot_self_heal_consecutively_but_can_repeat_other_target() {
    let mut g = game(&[(2, Role::Doctor)]);
    act(&mut g, 2, Action::Heal { target: 2 });
    act(&mut g, 1, Action::Attack { target: 2 });
    step(&mut g);
    assert!(alive(&g, 2));
    next_night(&mut g);
    assert_eq!(
        g.act(
            2,
            Action::Heal { target: 2 },
            g.revision,
            g.deadline.unwrap() - 1,
            &mut Fixed(0)
        )
        .unwrap_err(),
        Error::Role
    );
    act(&mut g, 2, Action::Heal { target: 20 });
    step(&mut g);
    next_night(&mut g);
    act(&mut g, 2, Action::Heal { target: 20 });
    step(&mut g);
    next_night(&mut g);
    act(&mut g, 2, Action::Heal { target: 2 });
}

#[test]
fn guard_and_diplomat_protect_without_sacrificing_guard() {
    for role in [Role::Guard, Role::Diplomat] {
        let mut g = game(&[(2, role)]);
        act(
            &mut g,
            2,
            if role == Role::Guard {
                Action::Guard { target: 20 }
            } else {
                Action::Diplomat { target: 20 }
            },
        );
        act(&mut g, 1, Action::Attack { target: 20 });
        step(&mut g);
        assert!(alive(&g, 20));
        assert!(alive(&g, 2));
    }
}

#[test]
fn hired_killer_bypasses_defenses_but_dies_attacking_commissioner() {
    let mut g = game(&[
        (2, Role::HiredKiller),
        (3, Role::Doctor),
        (4, Role::Commissioner),
    ]);
    item(&mut g, 20, "protection");
    act(&mut g, 3, Action::Heal { target: 20 });
    act(&mut g, 2, Action::Attack { target: 20 });
    act(&mut g, 4, Action::Attack { target: 2 });
    step(&mut g);
    assert!(!alive(&g, 20));
    assert!(alive(&g, 2));
    next_night(&mut g);
    act(&mut g, 2, Action::Attack { target: 4 });
    step(&mut g);
    assert!(!alive(&g, 2));
    assert!(alive(&g, 4));
}

#[test]
fn wanderer_block_can_be_stopped_by_owned_protection() {
    for shield in [false, true] {
        let mut g = game(&[(2, Role::Wanderer)]);
        if shield {
            item(&mut g, 1, "wanderer_protection");
        }
        act(&mut g, 2, Action::Block { target: 1 });
        act(&mut g, 1, Action::Attack { target: 20 });
        step(&mut g);
        assert_eq!(alive(&g, 20), !shield);
        assert_eq!(g.player(1).unwrap().item("wanderer_protection"), 0);
    }
}

#[test]
fn lawyer_frame_fake_documents_and_hacker_true_role_have_distinct_effects() {
    let cases = [Role::Lawyer, Role::Conspirator, Role::Civilian];
    for modifier in cases {
        let mut g = game(&[(2, Role::Commissioner), (3, modifier), (4, Role::Hacker)]);
        let target = if modifier == Role::Conspirator { 20 } else { 1 };
        match modifier {
            Role::Lawyer => {
                act(&mut g, 3, Action::Lawyer { target });
            }
            Role::Conspirator => {
                act(&mut g, 3, Action::Frame { target });
            }
            _ => item(&mut g, target, "fake_document"),
        }
        act(&mut g, 2, Action::Inspect { target });
        act(&mut g, 4, Action::HackRole { target });
        step(&mut g);
        let seen = if modifier == Role::Conspirator {
            "mafia"
        } else {
            "civilian"
        };
        assert!(
            g.view(2)["events"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e == &format!("Tekshiruv: P{target} — {seen}"))
        );
        let actual = if target == 1 { "mafia" } else { "civilian" };
        assert!(
            g.view(4)["events"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e == &format!("P{target}: {actual}"))
        );
    }
}

#[test]
fn observer_journalist_and_messenger_reveal_only_their_promised_information() {
    let mut g = game(&[
        (2, Role::Observer),
        (3, Role::Journalist),
        (4, Role::Messenger),
        (5, Role::Doctor),
    ]);
    act(&mut g, 2, Action::Watch { target: 20 });
    act(&mut g, 3, Action::Interview { target: 20 });
    act(&mut g, 5, Action::Heal { target: 20 });
    act(&mut g, 4, Action::Watch { target: 1 });
    step(&mut g);
    let observed = g.view(2)["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e.as_str().unwrap().contains("oldiga kelganlar"))
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    assert!(observed.contains("P5"));
    assert!(!observed.contains("doctor"));
    assert!(
        g.view(3)["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e.as_str().unwrap().contains("P5 (doctor)"))
    );
    assert!(
        g.view(20)["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e == "Xabarchi xabari: P1 — mafia")
    );
}

#[test]
fn werewolf_converts_by_attacker_and_mirror_reflects() {
    for attacking in [Role::Mafia, Role::Commissioner, Role::Killer] {
        let mut g = game(&[(2, attacking), (3, Role::Werewolf)]);
        act(&mut g, 2, Action::Attack { target: 3 });
        step(&mut g);
        match attacking {
            Role::Mafia => assert_eq!(g.player(3).unwrap().role, Role::Mafia),
            Role::Commissioner => assert_eq!(g.player(3).unwrap().role, Role::Civilian),
            Role::Killer => assert!(!alive(&g, 3)),
            _ => unreachable!(),
        }
    }
    let mut g = game(&[(2, Role::Commissioner), (3, Role::Mirror)]);
    act(&mut g, 2, Action::Attack { target: 3 });
    step(&mut g);
    assert!(alive(&g, 3));
    assert!(!alive(&g, 2));
}

#[test]
fn lucky_probability_and_magician_first_hit_and_revenge() {
    for random in [0, 1] {
        let mut g = game(&[(2, Role::Lucky)]);
        act(&mut g, 1, Action::Attack { target: 2 });
        g.tick(g.deadline.unwrap(), &mut Fixed(random)).unwrap();
        assert_eq!(alive(&g, 2), random == 0);
    }
    let mut g = game(&[(2, Role::Magician)]);
    act(&mut g, 1, Action::Attack { target: 2 });
    step(&mut g);
    assert!(alive(&g, 2));
    assert!(g.available_actions(2).contains(&"revenge"));
    act(&mut g, 2, Action::Revenge { target: 1 });
    assert!(!alive(&g, 1));
    assert!(g.player(2).unwrap().revenge.is_empty());
}

#[test]
fn lynch_suicide_executioner_kamikaze_and_mayor_double_vote() {
    for role in [Role::Suicide, Role::Kamikaze] {
        let mut g = game(&[(2, role), (3, Role::Mayor), (4, Role::Executioner)]);
        g.players.get_mut(&4).unwrap().execution_target = Some(2);
        step(&mut g);
        step(&mut g);
        act(&mut g, 3, Action::Vote { target: Some(2) });
        act(&mut g, 20, Action::Vote { target: Some(21) });
        step(&mut g);
        assert!(!alive(&g, 2));
        assert!(g.player(4).unwrap().personal_win);
        if role == Role::Suicide {
            assert!(g.player(2).unwrap().personal_win);
        } else {
            assert_eq!(g.phase, Phase::Retaliation);
            act(&mut g, 2, Action::Explode { target: 1 });
            assert!(!alive(&g, 1));
            assert_eq!(g.phase, Phase::Finished);
        }
    }
}

#[test]
fn fraudster_changes_display_not_actual_vote_owner() {
    let mut g = game(&[(2, Role::Fraudster)]);
    step(&mut g);
    step(&mut g);
    let shown = g.aliases[&2];
    let c = act(&mut g, 2, Action::Vote { target: Some(1) });
    assert!(
        matches!(&c.events[0], Event::Public {text} if text == &format!("P{shown} ovoz berdi."))
    );
    assert_eq!(g.votes.get(&2), Some(&Some(1)));
}

#[test]
fn miner_caves_are_fixed_for_night_and_helmet_is_consumed_only_on_death() {
    for kind in 0..3 {
        let mut g = game(&[(2, Role::Miner)]);
        let index = g
            .caves
            .iter()
            .position(|c| {
                matches!(
                    (kind, c),
                    (0, Cave::Death) | (1, Cave::Diamond) | (2, Cave::Sc(_))
                )
            })
            .unwrap();
        item(&mut g, 2, "helmet");
        act(
            &mut g,
            2,
            Action::Mine {
                cave: index as u8 + 1,
            },
        );
        let c = step(&mut g);
        assert!(alive(&g, 2));
        assert_eq!(
            g.player(2).unwrap().item("helmet"),
            if kind == 0 { 0 } else { 1 }
        );
        assert_eq!(
            c.effects
                .iter()
                .any(|e| matches!(e, Effect::Credit { owner: 2, .. })),
            kind != 0
        );
    }
}

#[test]
fn president_and_santa_generate_server_effects_without_client_balance_input() {
    let mut g = game(&[(2, Role::President), (3, Role::Santa)]);
    act(&mut g, 2, Action::Gift { target: 20 });
    act(&mut g, 3, Action::Gift { target: 21 });
    let c = step(&mut g);
    assert_eq!(g.player(20).unwrap().sc, 1);
    assert_eq!(g.player(21).unwrap().role_queue.len(), 1);
    assert!(c.effects.iter().any(|e| matches!(
        e,
        Effect::RoleCard {
            owner: 21,
            delta: 1,
            ..
        }
    )));
}

#[test]
fn grinch_removes_target_shield_but_cannot_use_it_same_night() {
    let mut g = game(&[(2, Role::Grinch), (3, Role::Commissioner)]);
    item(&mut g, 20, "protection");
    act(&mut g, 2, Action::Steal { target: 20 });
    act(&mut g, 1, Action::Attack { target: 20 });
    act(&mut g, 3, Action::Attack { target: 2 });
    step(&mut g);
    assert!(!alive(&g, 20));
    assert!(!alive(&g, 2));
    assert_eq!(g.player(2).unwrap().item("protection"), 1);
}

#[test]
fn hacker_lock_costs_once_and_vote_block_applies_next_day() {
    let mut g = game(&[(2, Role::Hacker)]);
    g.players.get_mut(&20).unwrap().sc = 100;
    act(&mut g, 2, Action::HackLock { target: 20 });
    step(&mut g);
    next_night(&mut g);
    assert_eq!(g.available_actions(20), vec!["unlock"]);
    let c = act(&mut g, 20, Action::Unlock);
    assert_eq!(g.player(20).unwrap().sc, 50);
    assert_eq!(c.effects.len(), 1);
    assert!(
        g.act(
            20,
            Action::Unlock,
            g.revision,
            g.deadline.unwrap() - 1,
            &mut Fixed(0)
        )
        .is_err()
    );
    act(&mut g, 2, Action::HackVote { target: 20 });
    step(&mut g);
    step(&mut g);
    assert!(!g.available_actions(20).contains(&"vote"));
}

#[test]
fn arsonist_three_kills_seducer_three_targets_merchant_offer_and_avenger_recoil() {
    let mut g = game(&[(2, Role::Arsonist)]);
    for target in [20, 21, 22] {
        act(&mut g, 2, Action::Burn { target });
        step(&mut g);
        next_night(&mut g);
    }
    assert!(g.player(2).unwrap().personal_win);
    let mut g = game(&[(2, Role::Seducer)]);
    for target in [20, 21, 22] {
        act(&mut g, 2, Action::Tempt { target });
        step(&mut g);
        next_night(&mut g);
    }
    act(&mut g, 2, Action::Tempt { target: 2 });
    step(&mut g);
    assert!(g.player(2).unwrap().personal_win);
    assert!([2, 20, 21, 22].iter().all(|&id| !alive(&g, id)));
    let mut g = game(&[(2, Role::Merchant), (3, Role::Avenger)]);
    act(
        &mut g,
        2,
        Action::Trade {
            target: 20,
            item: "protection".into(),
        },
    );
    act(&mut g, 3, Action::Attack { target: 21 });
    let c = step(&mut g);
    assert!(!alive(&g, 3));
    assert!(!alive(&g, 21));
    assert!(c.effects.iter().any(|e| matches!(
        e,
        Effect::TradeOffer {
            seller: 2,
            buyer: 20,
            ..
        }
    )));
}

#[test]
fn delayed_worker_advances_only_one_phase_and_never_skips_player_deadline() {
    let mut g = game(&[(2, Role::Doctor)]);
    g.tick(1_000_000, &mut Fixed(0)).unwrap();
    assert_eq!(g.phase, Phase::Discussion);
    assert_eq!(g.deadline, Some(1_000_090));
    assert!(g.tick(1_000_000, &mut Fixed(0)).unwrap().is_none());
    let mut snapshot = g.snapshot().unwrap();
    snapshot["players"]["2"]["sc"] = serde_json::json!(-1);
    assert!(Game::restore(snapshot).is_err());
}
