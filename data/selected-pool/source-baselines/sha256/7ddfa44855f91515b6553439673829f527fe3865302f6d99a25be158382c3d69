use mtg_core::{
    ObjectId as Id,
    Player::{self, One as A, Two as B},
    Zone,
    game::*,
};

fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(library: &[&str], graveyard: &[(&str, Player)]) -> Setup {
    let mut objects = vec![
        object("Island", A, Zone::Battlefield),
        object("Island", A, Zone::Battlefield),
        object("Flow State", A, Zone::Hand),
    ];
    objects.extend(library.iter().map(|c| object(c, A, Zone::Library)));
    objects.extend(
        graveyard
            .iter()
            .map(|(c, p)| object(c, *p, Zone::Graveyard)),
    );
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn pair(g: &mut Game<'_>) {
    for _ in 0..2 {
        g.act(g.decision_actor().unwrap(), &Action::Pass).unwrap();
    }
}
fn cast(g: &mut Game<'_>) {
    for source in [Id(1), Id(2)] {
        g.act(A, &Action::TapForMana { source }).unwrap();
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(3),
            payment: [0, 2, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(g);
}
fn keep(g: &mut Game<'_>) -> (Vec<Id>, usize) {
    let Some(ResolutionPrompt::Keep {
        actor,
        cards,
        count,
    }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(actor, A);
    (cards.into_iter().map(|c| c.id).collect(), count)
}
fn choose(g: &mut Game<'_>, hand: Vec<Id>, bottom: Vec<Id>) {
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Keep { hand, bottom },
        },
    )
    .unwrap();
}

#[test]
fn needs_both_types_in_own_graveyard_and_does_not_count_itself_on_stack() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (grave, expected) in [
        (vec![], 1),
        (vec![("Lightning Bolt", A)], 1),
        (vec![("Lightning Bolt", A), ("Brainstorm", A)], 1),
        (vec![("Ponder", A), ("Flow State", A)], 1),
        (vec![("Lightning Bolt", A), ("Ponder", B)], 1),
        (vec![("Lightning Bolt", B), ("Ponder", B)], 1),
        (vec![("Lightning Bolt", A), ("Ponder", A)], 2),
        (vec![("Lightning Bolt", A), ("Boomerang Basics", A)], 2),
    ] {
        let mut g = Game::with_turns(
            &defs,
            &setup(&["Forest", "Mountain", "Grizzly Bears"], &grave),
        )
        .unwrap();
        cast(&mut g);
        let (cards, count) = keep(&mut g);
        assert_eq!(count, expected, "{grave:?}");
        choose(&mut g, cards[..count].to_vec(), cards[count..].to_vec());
        assert_eq!(g.observe(A).state.hand_sizes[0], count);
        assert_eq!(g.observe(A).state.library_sizes[0], 3 - count);
    }
}

#[test]
fn channeler_surveil_changes_condition_before_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut s = setup(
        &["Ponder", "Forest", "Mountain", "Grizzly Bears"],
        &[("Lightning Bolt", A)],
    );
    s.objects
        .push(object("Dragon's Rage Channeler", A, Zone::Battlefield));
    let mut g = Game::with_turns(&defs, &s).unwrap();
    cast(&mut g);
    let Some(ResolutionPrompt::Surveil { cards, .. }) = g.resolution_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(cards[0].card, "Ponder");
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Surveil {
                graveyard: vec![cards[0].id],
                top: vec![],
            },
        },
    )
    .unwrap();
    pair(&mut g);
    let (cards, count) = keep(&mut g);
    assert_eq!(count, 2);
    assert_eq!(cards, vec![Id(5), Id(6), Id(7)]);
    choose(&mut g, cards[..2].to_vec(), cards[2..].to_vec());
    assert_eq!(
        g.observe(A)
            .state
            .own_hand
            .iter()
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>(),
        vec!["Forest", "Mountain"]
    );
}

#[test]
fn selection_is_private_and_invalid_partitions_do_not_change_state() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut g =
        Game::with_turns(&defs, &setup(&["Forest", "Mountain", "Grizzly Bears"], &[])).unwrap();
    let mut other =
        Game::with_turns(&defs, &setup(&["Island", "Mountain", "Grizzly Bears"], &[])).unwrap();
    cast(&mut g);
    cast(&mut other);
    assert_eq!(g.observe(B), other.observe(B));
    assert_ne!(
        g.resolution_prompt(A).unwrap(),
        other.resolution_prompt(A).unwrap()
    );
    assert!(g.resolution_prompt(B).is_err());
    let (cards, _) = keep(&mut g);
    for (actor, hand, bottom) in [
        (A, vec![cards[0], cards[1]], vec![cards[2]]),
        (A, vec![cards[0]], vec![cards[0], cards[2]]),
        (A, vec![cards[0]], vec![cards[1]]),
        (A, vec![Id(1)], cards[1..].to_vec()),
        (B, vec![cards[0]], cards[1..].to_vec()),
    ] {
        let before = g.snapshot().clone();
        assert!(
            g.act(
                actor,
                &Action::Resolve {
                    choice: ResolutionChoice::Keep { hand, bottom }
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
    }
    assert!(g.act(A, &Action::Pass).is_err());
    choose(&mut g, vec![cards[1]], vec![cards[2], cards[0]]);
    assert_eq!(g.observe(A).state.own_hand[0].card, "Mountain");
}

#[test]
fn short_libraries_put_available_cards_into_hand_without_failed_draw() {
    let defs = mtg_cards::turn_scenario_definitions();
    for enhanced in [false, true] {
        let grave = if enhanced {
            vec![("Lightning Bolt", A), ("Ponder", A)]
        } else {
            vec![]
        };
        for n in 0..=3 {
            let mut g = Game::with_turns(
                &defs,
                &setup(&["Forest", "Mountain", "Grizzly Bears"][..n], &grave),
            )
            .unwrap();
            cast(&mut g);
            let expected = n.min(if enhanced { 2 } else { 1 });
            if n == 0 {
                assert!(g.resolution_prompt(A).unwrap().is_none());
            } else {
                let (cards, count) = keep(&mut g);
                assert_eq!(count, expected);
                choose(&mut g, cards[..count].to_vec(), cards[count..].to_vec());
            }
            assert_eq!(g.observe(A).state.hand_sizes[0], expected);
            assert_eq!(g.observe(A).progress, Progress::Active);
        }
    }
}

#[test]
fn unchosen_cards_go_below_the_remaining_library_in_chosen_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut s = setup(&["Forest", "Mountain", "Grizzly Bears", "Craw Wurm"], &[]);
    s.objects.extend([
        object("Island", A, Zone::Battlefield),
        object("Ponder", A, Zone::Hand),
    ]);
    let mut g = Game::with_turns(&defs, &s).unwrap();
    cast(&mut g);
    let (cards, _) = keep(&mut g);
    choose(&mut g, vec![cards[1]], vec![cards[2], cards[0]]);
    g.act(A, &Action::TapForMana { source: Id(8) }).unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(9),
            payment: [0, 1, 0, 0, 0, 0],
        },
    )
    .unwrap();
    pair(&mut g);
    let Some(ResolutionPrompt::OrderTop { cards, .. }) = g.resolution_prompt(A).unwrap() else {
        panic!()
    };
    assert_eq!(
        cards.iter().map(|o| o.card.as_str()).collect::<Vec<_>>(),
        vec!["Craw Wurm", "Grizzly Bears", "Forest"]
    );
}
