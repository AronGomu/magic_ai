//! Actual bounded Liliana +1/-2; authored boundaries, not renamed originals.
use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};
fn obj(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn passes(g: &mut Game<'_>) {
    for _ in 0..2 {
        let p = g.decision_actor().unwrap();
        g.act(p, &Action::Pass).unwrap();
    }
}
fn setup(owner: mtg_core::Player) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            obj("Veil of Summer", A, Zone::Hand),
            obj("Liliana Vess", owner, Zone::Battlefield),
            obj("Forest", A, Zone::Battlefield),
            obj("Memnite", A, Zone::Hand),
            obj("Forest", A, Zone::Library),
            obj("Swamp", A, Zone::Library),
            obj("Mountain", A, Zone::Library),
        ],
    }
}
#[test]
fn real_own_liliana_can_discard_memnite_after_veil_without_opponent_reveal() {
    let d = mtg_cards::veil_original_definitions();
    let mut g = Game::with_turns(&d, &setup(A)).unwrap();
    g.act(A, &Action::TapForMana { source: Id(3) }).unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 0, 0, 0, 1, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let a = Action::ActivateLoyalty {
        source: Id(2),
        ability: 0,
        target: Some(Target::Player(A)),
    };
    assert!(g.priority_prompt(A).unwrap().loyalty_actions.contains(&a));
    g.act(A, &a).unwrap();
    assert!(g.act(A, &a).is_err());
    passes(&mut g);
    let Some(ResolutionPrompt::DiscardHand {
        actor,
        cards,
        count,
    }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(actor, A);
    assert_eq!(count, 1);
    assert_eq!(cards[0].card, "Memnite");
    assert!(g.resolution_prompt(B).is_err());
    let before = g.snapshot().clone();
    assert!(
        g.act(
            B,
            &Action::Resolve {
                choice: ResolutionChoice::DiscardCards { cards: vec![Id(4)] }
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::DiscardCards { cards: vec![Id(4)] },
        },
    )
    .unwrap();
    let v = g.observe(A);
    assert_eq!(
        v.state
            .public_objects
            .iter()
            .filter(|o| o.zone == Zone::Graveyard && o.owner == A)
            .count(),
        2
    );
    assert_eq!(
        v.state
            .public_objects
            .iter()
            .find(|o| o.card == "Liliana Vess")
            .unwrap()
            .counters[&mtg_core::CounterKind::Loyalty],
        6
    );
}
#[test]
fn real_search_is_private_mandatory_atomic_and_shuffle_precedes_top() {
    let d = mtg_cards::veil_original_definitions();
    let mut g = Game::with_turns_and_random(&d, &setup(A), &[1]).unwrap();
    g.act(
        A,
        &Action::ActivateLoyalty {
            source: Id(2),
            ability: 1,
            target: None,
        },
    )
    .unwrap();
    passes(&mut g);
    let Some(ResolutionPrompt::SearchLibrary { cards, .. }) = g.resolution_prompt(A).unwrap()
    else {
        panic!()
    };
    assert_eq!(cards.len(), 3);
    assert!(g.resolution_prompt(B).is_err());
    assert!(g.observe(B).revealed_hand.is_empty());
    let before = g.snapshot().clone();
    for card in [None, Some(Id(4)), Some(Id(999))] {
        assert!(
            g.act(
                A,
                &Action::Resolve {
                    choice: ResolutionChoice::SearchLibrary { card }
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before)
    }
    g.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::SearchLibrary { card: Some(Id(6)) },
        },
    )
    .unwrap();
    let state = serde_json::to_value(g.snapshot()).unwrap();
    assert_eq!(state["turn"]["libraries"][0][0], 6);
    assert_eq!(g.recorded_random_outcomes(), &[1]);
    assert_eq!(state["state"]["objects"]["2"]["counters"]["Loyalty"], 3);
}
#[test]
fn opponent_and_restriction_timing_cost_atomicity_and_metadata_lifecycle() {
    let mut d = mtg_cards::veil_original_definitions();
    let before = d.clone();
    assert_eq!(d.loyalty_abilities("Liliana Vess").len(), 2);
    d.insert(
        "Liliana Vess".into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost::default(),
            loyalty: 5,
            static_abilities: Default::default(),
        },
    );
    assert!(d.loyalty_abilities("Liliana Vess").is_empty());
    d = before;
    let mut g = Game::with_turns(&d, &setup(B)).unwrap();
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::ActivateLoyalty {
                source: Id(2),
                ability: 0,
                target: Some(Target::Player(A))
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
    g.act(A, &Action::TapForMana { source: Id(3) }).unwrap();
    g.act(
        A,
        &Action::CastSpell {
            spell: Id(1),
            payment: [0, 0, 0, 0, 1, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    // Opponent needs their own sorcery-speed turn, not a fixture permission bypass.
    assert!(
        g.act(
            B,
            &Action::ActivateLoyalty {
                source: Id(2),
                ability: 0,
                target: Some(Target::Player(A))
            }
        )
        .is_err()
    );
}

#[test]
fn real_liliana_target_is_rechecked_after_opposing_veil_resolves() {
    let d = mtg_cards::veil_original_definitions();
    let mut s = setup(A);
    s.objects.extend([
        obj("Veil of Summer", B, Zone::Hand),
        obj("Forest", B, Zone::Battlefield),
        obj("Memnite", B, Zone::Hand),
    ]);
    let mut g = Game::with_turns(&d, &s).unwrap();
    g.act(
        A,
        &Action::ActivateLoyalty {
            source: Id(2),
            ability: 0,
            target: Some(Target::Player(B)),
        },
    )
    .unwrap();
    g.act(A, &Action::Pass).unwrap();
    g.act(B, &Action::TapForMana { source: Id(9) }).unwrap();
    g.act(
        B,
        &Action::CastSpell {
            spell: Id(8),
            payment: [0, 0, 0, 0, 1, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    passes(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.resolution_prompt(A).unwrap().is_none());
    assert_eq!(
        g.observe(B)
            .state
            .own_hand
            .iter()
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>(),
        ["Memnite"]
    );
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == Id(2))
            .unwrap()
            .counters[&mtg_core::CounterKind::Loyalty],
        6
    );
    // Activating the black loyalty ability is not casting a black spell.
    assert!(g.observe(B).cast_colors_this_turn[A.index()].is_empty());
}

#[test]
fn search_random_failure_restores_choice_library_and_tape_atomically() {
    let d = mtg_cards::veil_original_definitions();
    let mut g = Game::with_turns_and_random(&d, &setup(A), &[]).unwrap();
    g.act(
        A,
        &Action::ActivateLoyalty {
            source: Id(2),
            ability: 1,
            target: None,
        },
    )
    .unwrap();
    passes(&mut g);
    let before = g.snapshot().clone();
    assert!(
        g.act(
            A,
            &Action::Resolve {
                choice: ResolutionChoice::SearchLibrary { card: Some(Id(6)) }
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), &before);
}

#[test]
fn unrestricted_multi_discard_is_chosen_by_target_and_empty_hands_finish() {
    // Authored real-planeswalker primitive probe, never a Liliana/original alias.
    let mut d = mtg_cards::veil_original_definitions();
    d.insert(
        "VEIL discard probe".into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost::default(),
            loyalty: 5,
            static_abilities: Default::default(),
        },
    );
    d.set_loyalty_abilities(
        "VEIL discard probe",
        vec![LoyaltyAbility {
            variable: None,
            delta: 0,
            effect: Some(Effect::TargetPlayerDiscard { count: 3 }),
            instructions: vec![],
        }],
    )
    .unwrap();
    let mut s = Setup {
        active: A,
        life: [20, 20],
        objects: vec![
            obj("VEIL discard probe", A, Zone::Battlefield),
            obj("Swamp", B, Zone::Hand),
            obj("Forest", B, Zone::Hand),
            obj("Memnite", A, Zone::Hand),
        ],
    };
    let activate = Action::ActivateLoyalty {
        source: Id(1),
        ability: 0,
        target: Some(Target::Player(B)),
    };
    let mut g = Game::with_turns(&d, &s).unwrap();
    g.act(A, &activate).unwrap();
    passes(&mut g);
    assert_eq!(g.decision_actor(), Some(B));
    let Some(ResolutionPrompt::DiscardHand {
        actor,
        count,
        cards,
    }) = g.resolution_prompt(B).unwrap()
    else {
        panic!()
    };
    assert_eq!(actor, B);
    assert_eq!(count, 2);
    assert_eq!(cards.len(), 2);
    assert!(g.resolution_prompt(A).is_err());
    let before = g.snapshot().clone();
    for (actor, cards) in [
        (B, vec![Id(2)]),
        (B, vec![Id(2), Id(2)]),
        (B, vec![Id(2), Id(4)]),
        (A, vec![Id(2), Id(3)]),
    ] {
        assert!(
            g.act(
                actor,
                &Action::Resolve {
                    choice: ResolutionChoice::DiscardCards { cards }
                }
            )
            .is_err()
        );
        assert_eq!(g.snapshot(), &before);
    }
    g.act(
        B,
        &Action::Resolve {
            choice: ResolutionChoice::DiscardCards {
                cards: vec![Id(2), Id(3)],
            },
        },
    )
    .unwrap();
    assert!(g.observe(B).state.own_hand.is_empty());
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .filter(|o| o.owner == B && o.zone == Zone::Graveyard)
            .count(),
        2
    );
    s.objects.retain(|o| o.zone == Zone::Battlefield);
    let mut g = Game::with_turns(&d, &s).unwrap();
    g.act(A, &activate).unwrap();
    passes(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.resolution_prompt(A).unwrap().is_none());
}

#[cfg(feature = "qualification")]
#[test]
fn loyalty_use_follows_exact_object_across_control_and_resets_on_new_identity() {
    // Explicit authored control/zone boundary through shared rules functions.
    // These fixture transitions are never exact-original translation credit.
    let mut d = mtg_cards::veil_original_definitions();
    d.insert(
        "VEIL loyalty probe".into(),
        Definition::Planeswalker {
            subtype: None,
            cost: ManaCost::default(),
            loyalty: 3,
            static_abilities: Default::default(),
        },
    );
    d.set_loyalty_abilities(
        "VEIL loyalty probe",
        vec![LoyaltyAbility {
            variable: None,
            delta: 0,
            effect: None,
            instructions: vec![Instruction::GainLife { amount: 1 }],
        }],
    )
    .unwrap();
    d.insert(
        "VEIL test black spring".into(),
        Definition::ManaLand {
            ability: ManaAbility {
                choices: vec![Mana::Black],
                amount: 3,
                cost: ManaActivationCost::Tap,
                damage_controller: 0,
            },
        },
    );
    let mut g = Game::with_turns(
        &d,
        &Setup {
            active: A,
            life: [20, 20],
            objects: vec![
                obj("Liliana Vess", A, Zone::Battlefield),
                obj("VEIL loyalty probe", A, Zone::Battlefield),
                obj("VEIL test black spring", A, Zone::Battlefield),
                obj("VEIL test black spring", A, Zone::Battlefield),
            ],
        },
    )
    .unwrap();
    let activate = |source| Action::ActivateLoyalty {
        source,
        ability: 0,
        target: Some(Target::Player(A)),
    };
    g.act(A, &activate(Id(1))).unwrap();
    passes(&mut g);
    g.act(
        A,
        &Action::ActivateLoyalty {
            source: Id(2),
            ability: 0,
            target: None,
        },
    )
    .unwrap();
    passes(&mut g);
    g.qualification_control(Id(1), B).unwrap();
    let before = g.snapshot().clone();
    assert!(g.act(A, &activate(Id(1))).is_err());
    assert_eq!(g.snapshot(), &before);
    g.qualification_control(Id(1), A).unwrap();
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &activate(Id(1))), Err(Error::Timing));
    assert_eq!(g.snapshot(), &before);
    let hand = g.qualification_move(Id(1), Zone::Hand).unwrap();
    // Re-enter through an actual paid five-mana cast, which initializes printed
    // loyalty. A raw fixture zone move is not ordinary planeswalker entry.
    for source in [Id(3), Id(4)] {
        g.act(
            A,
            &Action::TapLand {
                source,
                mana: Mana::Black,
            },
        )
        .unwrap();
    }
    g.act(
        A,
        &Action::CastSpell {
            spell: hand,
            payment: [0, 0, 5, 0, 0, 0],
        },
    )
    .unwrap();
    passes(&mut g);
    let fresh = g
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Liliana Vess" && o.zone == Zone::Battlefield)
        .unwrap()
        .id;
    assert_ne!(fresh, Id(1));
    assert_eq!(
        g.observe(A)
            .state
            .public_objects
            .iter()
            .find(|o| o.id == fresh)
            .unwrap()
            .counters[&mtg_core::CounterKind::Loyalty],
        5
    );
    g.act(A, &activate(fresh)).unwrap();
    passes(&mut g);
    assert!(g.observe(A).stack.is_empty());
}

#[test]
fn real_liliana_empty_library_search_has_no_spurious_choice_and_main_timing_is_required() {
    let d = mtg_cards::veil_original_definitions();
    let s = Setup {
        active: A,
        life: [20, 20],
        objects: vec![obj("Liliana Vess", A, Zone::Battlefield)],
    };
    let mut g = Game::with_beginning_turns(&d, &s, &[]).unwrap();
    let activate = Action::ActivateLoyalty {
        source: Id(1),
        ability: 1,
        target: None,
    };
    let before = g.snapshot().clone();
    assert_eq!(g.act(A, &activate), Err(Error::Timing));
    assert_eq!(g.snapshot(), &before);
    for _ in 0..20 {
        if g.observe(A).turn.as_ref().unwrap().step == Step::PrecombatMain {
            break;
        }
        let p = g.decision_actor().unwrap();
        g.act(p, &Action::Pass).unwrap();
    }
    g.act(A, &activate).unwrap();
    passes(&mut g);
    assert!(g.observe(A).stack.is_empty());
    assert!(g.resolution_prompt(A).unwrap().is_none());
    assert_eq!(g.observe(A).state.library_sizes[A.index()], 0);
    assert_eq!(
        g.observe(A).state.public_objects[0].counters[&mtg_core::CounterKind::Loyalty],
        3
    );
}
