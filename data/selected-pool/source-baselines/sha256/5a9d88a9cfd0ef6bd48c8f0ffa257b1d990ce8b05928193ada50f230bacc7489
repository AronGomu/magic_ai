use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};
fn setup(spells: &[&str], library: &[&str]) -> Setup {
    let mut objects = vec![];
    for _ in 0..3 {
        objects.push(SetupObject {
            card: "Island".into(),
            owner: A,
            zone: Zone::Battlefield,
        });
    }
    for name in spells {
        objects.push(SetupObject {
            card: (*name).into(),
            owner: A,
            zone: Zone::Hand,
        });
    }
    for name in library {
        objects.push(SetupObject {
            card: (*name).into(),
            owner: A,
            zone: Zone::Library,
        });
    }
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn act(g: &mut Game<'_>, p: Player, a: Action) {
    g.act(p, &a).unwrap();
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let actor = g.decision_actor().unwrap();
        act(g, actor, Action::Pass)
    }
}
fn cast(g: &mut Game<'_>, id: u64, lands: &[u64]) {
    for land in lands {
        act(g, A, Action::TapForMana { source: Id(*land) })
    }
    let mut payment = [0; 6];
    payment[1] = lands.len() as u16;
    act(
        g,
        A,
        Action::CastSpell {
            spell: Id(id),
            payment,
        },
    );
    passes(g);
}
fn choose(g: &mut Game<'_>, choice: ResolutionChoice) {
    act(g, A, Action::Resolve { choice });
}
fn reject(g: &mut Game<'_>, actor: Player, action: Action) {
    let before = g.snapshot().clone();
    assert!(g.act(actor, &action).is_err());
    assert_eq!(g.snapshot(), &before);
}
fn names(g: &Game<'_>) -> Vec<String> {
    g.observe(A)
        .state
        .own_hand
        .into_iter()
        .map(|o| o.card)
        .collect()
}
#[test]
fn brainstorm_can_return_old_hand_cards_and_ponder_sees_chosen_top_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    let s = setup(
        &["Brainstorm", "Ponder", "Craw Wurm"],
        &[
            "Mountain",
            "Forest",
            "Grizzly Bears",
            "Child of Night",
            "Anaba Bodyguard",
            "Stock Up",
        ],
    );
    let mut g = Game::with_turns(&defs, &s).unwrap();
    cast(&mut g, 4, &[1]);
    let Some(ResolutionPrompt::HandToTop {
        candidates, count, ..
    }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 2);
    assert_eq!(candidates.len(), 5);
    assert!(g.observe(A).resolving.is_some());
    assert_eq!(g.observe(A).stack.len(), 1);
    assert_eq!(
        g.observe(A).stack[0].object,
        g.observe(A).resolving.unwrap().object
    );
    assert!(g.resolution_prompt(B).is_err());
    reject(&mut g, A, Action::Pass);
    reject(
        &mut g,
        A,
        Action::Resolve {
            choice: ResolutionChoice::Order {
                cards: vec![Id(6), Id(6)],
            },
        },
    );
    choose(
        &mut g,
        ResolutionChoice::Order {
            cards: vec![Id(6), Id(15)],
        },
    );
    assert!(g.observe(A).resolving.is_none());
    cast(&mut g, 5, &[2]);
    let Some(ResolutionPrompt::OrderTop { cards, .. }) = g.resolution_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(
        cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
        vec!["Craw Wurm", "Forest", "Child of Night"]
    );
    choose(
        &mut g,
        ResolutionChoice::Order {
            cards: cards.iter().rev().map(|o| o.id).collect(),
        },
    );
    choose(&mut g, ResolutionChoice::Shuffle { shuffle: false });
    assert_eq!(
        names(&g),
        vec!["Mountain", "Grizzly Bears", "Child of Night"]
    );
    assert!(g.observe(B).state.own_hand.is_empty());
}
#[test]
fn failed_draw_is_not_a_loss_until_brainstorm_finishes_even_if_cards_return() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(&["Brainstorm", "Craw Wurm"], &["Forest"])).unwrap();
    cast(&mut g, 4, &[1]);
    assert_eq!(g.observe(A).progress, Progress::Active);
    let Some(ResolutionPrompt::HandToTop {
        candidates, count, ..
    }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 2);
    choose(&mut g, ResolutionChoice::Order { cards: candidates });
    assert_eq!(g.observe(A).progress, Progress::Winner(B));
    assert_eq!(g.observe(A).state.library_sizes[0], 2);
    assert!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Brainstorm" && o.zone == Zone::Graveyard)
    );
}
#[test]
fn brainstorm_does_as_much_as_possible_with_only_one_card_left() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(&["Brainstorm"], &["Forest"])).unwrap();
    cast(&mut g, 4, &[1]);
    let Some(ResolutionPrompt::HandToTop {
        candidates, count, ..
    }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 1);
    choose(&mut g, ResolutionChoice::Order { cards: candidates });
    assert_eq!(g.observe(A).progress, Progress::Winner(B));
}
#[test]
fn stock_up_looks_privately_and_moves_cards_without_drawing() {
    let defs = mtg_cards::turn_scenario_definitions();
    let s = setup(
        &["Stock Up"],
        &[
            "Forest",
            "Mountain",
            "Grizzly Bears",
            "Craw Wurm",
            "Child of Night",
            "Anaba Bodyguard",
        ],
    );
    let mut changed = s.clone();
    changed.objects[4].card = "Ponder".into();
    let mut g = Game::with_turns(&defs, &s).unwrap();
    let mut other = Game::with_turns(&defs, &changed).unwrap();
    cast(&mut g, 4, &[1, 2, 3]);
    cast(&mut other, 4, &[1, 2, 3]);
    assert_eq!(g.observe(B), other.observe(B));
    assert_ne!(
        g.resolution_prompt(A).unwrap(),
        other.resolution_prompt(A).unwrap()
    );
    let Some(ResolutionPrompt::Keep { cards, count, .. }) = g.resolution_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(count, 2);
    assert_eq!(cards.len(), 5);
    reject(
        &mut g,
        A,
        Action::Resolve {
            choice: ResolutionChoice::Keep {
                hand: vec![cards[0].id, cards[0].id],
                bottom: cards[2..].iter().map(|o| o.id).collect(),
            },
        },
    );
    choose(
        &mut g,
        ResolutionChoice::Keep {
            hand: vec![cards[0].id, cards[4].id],
            bottom: cards[1..4].iter().rev().map(|o| o.id).collect(),
        },
    );
    assert_eq!(names(&g), vec!["Forest", "Child of Night"]);
    assert_eq!(g.observe(A).state.library_sizes[0], 4);
    assert_eq!(g.observe(A).progress, Progress::Active);
    // An empty library is not itself a loss when no draw is attempted.
    let mut g = Game::with_turns(&defs, &setup(&["Stock Up"], &[])).unwrap();
    cast(&mut g, 4, &[1, 2, 3]);
    assert_eq!(g.observe(A).progress, Progress::Active);
    assert!(g.observe(A).resolving.is_none());
}
#[test]
fn ponder_shuffle_consumes_explicit_outcomes_and_failure_preserves_pending_choice() {
    let defs = mtg_cards::turn_scenario_definitions();
    let s = setup(&["Ponder"], &["Forest", "Mountain", "Grizzly Bears"]);
    for outcomes in [&[][..], &[0, 0][..]] {
        let mut g = Game::with_turns_and_random(&defs, &s, outcomes).unwrap();
        cast(&mut g, 4, &[1]);
        let Some(ResolutionPrompt::OrderTop { cards, .. }) = g.resolution_prompt(A).unwrap() else {
            panic!()
        };
        choose(
            &mut g,
            ResolutionChoice::Order {
                cards: cards.iter().map(|o| o.id).collect(),
            },
        );
        if outcomes.is_empty() {
            reject(
                &mut g,
                A,
                Action::Resolve {
                    choice: ResolutionChoice::Shuffle { shuffle: true },
                },
            );
            choose(&mut g, ResolutionChoice::Shuffle { shuffle: false });
            assert_eq!(names(&g), vec!["Forest"]);
        } else {
            choose(&mut g, ResolutionChoice::Shuffle { shuffle: true });
            assert_eq!(names(&g), vec!["Mountain"]);
        }
    }
}
#[test]
fn sorcery_timing_is_enforced_and_stock_up_takes_all_if_fewer_than_two() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g = Game::with_turns(&defs, &setup(&["Ponder"], &["Forest"])).unwrap();
    passes(&mut g);
    act(&mut g, A, Action::TapForMana { source: Id(1) });
    reject(
        &mut g,
        A,
        Action::CastSpell {
            spell: Id(4),
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    assert!(g.priority_prompt(A).unwrap().untargeted_spells.is_empty());
    let mut g = Game::with_turns(&defs, &setup(&["Stock Up"], &["Forest"])).unwrap();
    cast(&mut g, 4, &[1, 2, 3]);
    let Some(ResolutionPrompt::Keep { cards, count, .. }) = g.resolution_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(count, 1);
    choose(
        &mut g,
        ResolutionChoice::Keep {
            hand: vec![cards[0].id],
            bottom: vec![],
        },
    );
    assert_eq!(names(&g), vec!["Forest"]);
    assert_eq!(g.observe(A).progress, Progress::Active);
}

#[test]
fn responding_brainstorm_resolves_for_nonactive_player_before_older_spell() {
    let defs = mtg_cards::turn_scenario_definitions();
    let objects = [
        ("Mountain", A, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
        ("Brainstorm", B, Zone::Hand),
        ("Lightning Bolt", A, Zone::Hand),
        ("Forest", B, Zone::Library),
        ("Mountain", B, Zone::Library),
        ("Grizzly Bears", B, Zone::Library),
    ]
    .into_iter()
    .map(|(card, owner, zone)| SetupObject {
        card: card.into(),
        owner,
        zone,
    })
    .collect();
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects,
        },
    )
    .unwrap();
    act(&mut g, A, Action::TapForMana { source: Id(1) });
    act(
        &mut g,
        A,
        Action::Cast {
            spell: Id(4),
            target: Target::Player(B),
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(&mut g, A, Action::Pass);
    act(&mut g, B, Action::TapForMana { source: Id(2) });
    act(
        &mut g,
        B,
        Action::CastSpell {
            spell: Id(3),
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    passes(&mut g);
    assert_eq!(g.decision_actor(), Some(B));
    assert_eq!(g.observe(A).stack.len(), 2);
    assert_eq!(
        g.observe(A).stack[1].object,
        g.observe(A).resolving.unwrap().object
    );
    let Some(ResolutionPrompt::HandToTop { candidates, .. }) = g.resolution_prompt(B).unwrap()
    else {
        panic!()
    };
    reject(
        &mut g,
        A,
        Action::Resolve {
            choice: ResolutionChoice::Order {
                cards: candidates[..2].to_vec(),
            },
        },
    );
    act(
        &mut g,
        B,
        Action::Resolve {
            choice: ResolutionChoice::Order {
                cards: candidates[..2].to_vec(),
            },
        },
    );
    assert_eq!(g.decision_actor(), Some(A));
    assert_eq!(g.observe(A).state.life, [20, 20]);
    passes(&mut g);
    assert_eq!(g.observe(A).state.life, [20, 17]);
}

#[test]
fn counterspell_only_targets_stack_spells_and_prevents_cantrip_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    let objects = [
        ("Island", A, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
        ("Island", B, Zone::Battlefield),
        ("Brainstorm", A, Zone::Hand),
        ("Counterspell", B, Zone::Hand),
        ("Forest", A, Zone::Library),
        ("Mountain", A, Zone::Library),
        ("Grizzly Bears", A, Zone::Library),
    ]
    .into_iter()
    .map(|(card, owner, zone)| SetupObject {
        card: card.into(),
        owner,
        zone,
    })
    .collect();
    let mut g = Game::with_turns(
        &defs,
        &Setup {
            active: A,
            life: [20, 20],
            objects,
        },
    )
    .unwrap();
    act(&mut g, A, Action::TapForMana { source: Id(1) });
    act(
        &mut g,
        A,
        Action::CastSpell {
            spell: Id(4),
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    act(&mut g, A, Action::Pass);
    for id in [2, 3] {
        act(&mut g, B, Action::TapForMana { source: Id(id) });
    }
    assert_eq!(
        g.cast_prompt(B, Id(5)).unwrap().targets,
        vec![Target::Object(Id(9))]
    );
    for target in [
        Target::Player(A),
        Target::Object(Id(1)),
        Target::Object(Id(4)),
    ] {
        reject(
            &mut g,
            B,
            Action::Cast {
                spell: Id(5),
                target,
                payment: [0, 2, 0, 0, 0, 0],
            },
        );
    }
    act(
        &mut g,
        B,
        Action::Cast {
            spell: Id(5),
            target: Target::Object(Id(9)),
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    passes(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.observe(A).resolving.is_none());
    assert_eq!(g.observe(A).state.library_sizes, [3, 0]);
    assert_eq!(g.observe(A).state.hand_sizes, [0, 0]);
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Graveyard)
            .count(),
        2
    );
}
#[test]
fn countering_a_counter_and_losing_a_target_have_distinct_results() {
    let defs = mtg_cards::turn_scenario_definitions();
    for counter_the_counter in [false, true] {
        let objects = [
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Island", A, Zone::Battlefield),
            ("Island", B, Zone::Battlefield),
            ("Island", B, Zone::Battlefield),
            ("Brainstorm", A, Zone::Hand),
            ("Counterspell", A, Zone::Hand),
            ("Counterspell", B, Zone::Hand),
            ("Forest", A, Zone::Library),
            ("Mountain", A, Zone::Library),
            ("Grizzly Bears", A, Zone::Library),
        ]
        .into_iter()
        .map(|(card, owner, zone)| SetupObject {
            card: card.into(),
            owner,
            zone,
        })
        .collect();
        let mut g = Game::with_turns(
            &defs,
            &Setup {
                active: A,
                life: [20, 20],
                objects,
            },
        )
        .unwrap();
        act(&mut g, A, Action::TapForMana { source: Id(1) });
        act(
            &mut g,
            A,
            Action::CastSpell {
                spell: Id(6),
                payment: [0, 1, 0, 0, 0, 0],
            },
        );
        act(&mut g, A, Action::Pass);
        for id in [4, 5] {
            act(&mut g, B, Action::TapForMana { source: Id(id) });
        }
        act(
            &mut g,
            B,
            Action::Cast {
                spell: Id(8),
                target: Target::Object(Id(12)),
                payment: [0, 2, 0, 0, 0, 0],
            },
        );
        act(&mut g, B, Action::Pass);
        for id in [2, 3] {
            act(&mut g, A, Action::TapForMana { source: Id(id) });
        }
        act(
            &mut g,
            A,
            Action::Cast {
                spell: Id(7),
                target: Target::Object(Id(if counter_the_counter { 13 } else { 12 })),
                payment: [0, 2, 0, 0, 0, 0],
            },
        );
        passes(&mut g);
        passes(&mut g);
        if counter_the_counter {
            let Some(ResolutionPrompt::HandToTop { candidates, .. }) =
                g.resolution_prompt(A).unwrap()
            else {
                panic!()
            };
            choose(
                &mut g,
                ResolutionChoice::Order {
                    cards: candidates[..2].to_vec(),
                },
            );
            assert_eq!(g.observe(A).state.hand_sizes[0], 1);
        } else {
            assert!(g.observe(A).resolving.is_none());
            assert_eq!(g.observe(A).state.library_sizes[0], 3);
        }
        assert!(g.observe(A).stack.is_empty());
        assert_eq!(
            g.observe(A)
                .state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard)
                .count(),
            3
        );
    }
}
