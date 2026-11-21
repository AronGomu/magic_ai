use mtg_core::{
    ObjectId as Id,
    Player::{One as A, Two as B},
    Zone,
    game::*,
};

fn object(card: &str, owner: mtg_core::Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn setup(objects: Vec<SetupObject>) -> Setup {
    Setup {
        active: A,
        life: [20, 20],
        objects,
    }
}
fn pass_pair(game: &mut Game<'_>) {
    for _ in 0..2 {
        let actor = game.decision_actor().unwrap();
        game.act(actor, &Action::Pass).unwrap();
    }
}
fn resolve(game: &mut Game<'_>, choice: ResolutionChoice) -> Result<(), Error> {
    game.act(A, &Action::Resolve { choice })
}

#[test]
fn all_ten_lands_enter_tapped_trigger_and_have_their_printed_mana_types() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (name, colors) in [
        ("Meticulous Archive", vec![Mana::White, Mana::Blue]),
        ("Undercity Sewers", vec![Mana::Blue, Mana::Black]),
        ("Raucous Theater", vec![Mana::Black, Mana::Red]),
        ("Commercial District", vec![Mana::Red, Mana::Green]),
        ("Lush Portico", vec![Mana::White, Mana::Green]),
        ("Shadowy Backstreet", vec![Mana::White, Mana::Black]),
        ("Thundering Falls", vec![Mana::Blue, Mana::Red]),
        ("Underground Mortuary", vec![Mana::Black, Mana::Green]),
        ("Elegant Parlor", vec![Mana::White, Mana::Red]),
        ("Hedge Maze", vec![Mana::Blue, Mana::Green]),
    ] {
        let mut game = Game::with_turns(&defs, &setup(vec![object(name, A, Zone::Hand)])).unwrap();
        game.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
        let view = game.observe(A);
        let land = view
            .state
            .public_objects
            .iter()
            .find(|o| o.zone == Zone::Battlefield)
            .unwrap();
        assert!(land.tapped);
        assert_ne!(land.id, Id(1));
        assert_eq!(view.stack.len(), 1);
        assert!(
            matches!(&view.stack[0].kind, SpellKind::TriggeredAbility { source, .. } if *source == land.id)
        );
        assert!(game.mana_prompt(A, land.id).is_err());
        // Empty-library surveil doesn't draw, lose, or leave a meaningless choice.
        pass_pair(&mut game);
        assert_eq!(game.observe(A).progress, Progress::Active);
        assert!(game.resolution_prompt(A).unwrap().is_none());
        assert!(game.observe(A).stack.is_empty());
        // A preexisting, untapped permanent exposes both intrinsic abilities.
        let game =
            Game::with_turns(&defs, &setup(vec![object(name, A, Zone::Battlefield)])).unwrap();
        assert_eq!(game.mana_prompt(A, Id(1)).unwrap().choices, colors);
        assert!(game.observe(A).stack.is_empty()); // Setup is not an entry event.
    }
}

#[test]
fn surveil_is_private_optional_and_rejects_bad_partitions_atomically() {
    let defs = mtg_cards::turn_scenario_definitions();
    for mill in [false, true] {
        let mut game = Game::with_turns(
            &defs,
            &setup(vec![
                object("Thundering Falls", A, Zone::Hand),
                object("Lightning Bolt", A, Zone::Library),
            ]),
        )
        .unwrap();
        game.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
        pass_pair(&mut game);
        assert!(game.resolution_prompt(B).is_err());
        assert!(
            !game
                .observe(B)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Lightning Bolt")
        );
        let ResolutionPrompt::Surveil { actor, cards, .. } =
            game.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(actor, A);
        assert_eq!(cards[0].card, "Lightning Bolt");
        let id = cards[0].id;
        let before = game.snapshot().clone();
        for choice in [
            ResolutionChoice::Surveil {
                graveyard: vec![],
                top: vec![],
            },
            ResolutionChoice::Surveil {
                graveyard: vec![id],
                top: vec![id],
            },
            ResolutionChoice::Surveil {
                graveyard: vec![Id(999)],
                top: vec![],
            },
        ] {
            assert!(resolve(&mut game, choice).is_err());
            assert_eq!(game.snapshot(), &before);
        }
        assert!(game.act(A, &Action::Pass).is_err());
        resolve(
            &mut game,
            ResolutionChoice::Surveil {
                graveyard: if mill { vec![id] } else { vec![] },
                top: if mill { vec![] } else { vec![id] },
            },
        )
        .unwrap();
        assert_eq!(game.observe(A).state.library_sizes[0], usize::from(!mill));
        assert_eq!(game.observe(A).progress, Progress::Active);
        if mill {
            let view = game.observe(B);
            let grave = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Lightning Bolt")
                .unwrap();
            assert_eq!(grave.zone, Zone::Graveyard);
            assert_ne!(grave.id, id);
        }
    }
}

#[test]
fn fetching_finishes_shuffle_before_surveil_and_failed_shuffle_rolls_back_entry() {
    let defs = mtg_cards::turn_scenario_definitions();
    let input = setup(vec![
        object("Scalding Tarn", A, Zone::Battlefield),
        object("Thundering Falls", A, Zone::Library),
        object("Lightning Bolt", A, Zone::Library),
        object("Island", A, Zone::Library),
    ]);
    for tape in [vec![], vec![0]] {
        let mut game = Game::with_turns_and_random(&defs, &input, &tape).unwrap();
        game.act(A, &Action::ActivateFetch { source: Id(1) })
            .unwrap();
        pass_pair(&mut game);
        let before = game.snapshot().clone();
        let result = resolve(
            &mut game,
            ResolutionChoice::SearchLand { card: Some(Id(2)) },
        );
        if tape.is_empty() {
            assert!(matches!(result, Err(Error::Random(_))));
            assert_eq!(game.snapshot(), &before);
            continue;
        }
        result.unwrap();
        assert!(game.observe(A).resolving.is_none());
        assert!(game.resolution_prompt(A).unwrap().is_none());
        assert_eq!(game.observe(A).stack.len(), 1);
        assert!(
            game.observe(A)
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "Thundering Falls" && o.tapped)
        );
        pass_pair(&mut game);
        let ResolutionPrompt::Surveil { cards, .. } = game.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(cards[0].card, "Island"); // Explicit shuffle swapped the two remaining cards.
        resolve(
            &mut game,
            ResolutionChoice::Surveil {
                graveyard: vec![cards[0].id],
                top: vec![],
            },
        )
        .unwrap();
        assert_eq!(game.observe(A).state.library_sizes[0], 1);
        assert_eq!(game.observe(A).turn.unwrap().lands_played, 0);
    }
}

#[test]
fn stifle_counters_trigger_but_destroying_source_does_not() {
    let defs = mtg_cards::turn_scenario_definitions();
    for stifle in [false, true] {
        let mut game = Game::with_turns(
            &defs,
            &setup(vec![
                object("Thundering Falls", A, Zone::Hand),
                object("Lightning Bolt", A, Zone::Library),
                object("Island", B, Zone::Battlefield),
                object("Stifle", B, Zone::Hand),
                object("Wasteland", B, Zone::Battlefield),
                object("Counterspell", B, Zone::Hand),
                object("Island", B, Zone::Battlefield),
            ]),
        )
        .unwrap();
        game.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
        let view = game.observe(A);
        let ability = view.stack[0].object;
        let source = view
            .state
            .public_objects
            .iter()
            .find(|o| o.card == "Thundering Falls")
            .unwrap()
            .id;
        game.act(A, &Action::Pass).unwrap();
        for id in [3, 7] {
            game.act(
                B,
                &Action::TapLand {
                    source: Id(id),
                    mana: Mana::Blue,
                },
            )
            .unwrap();
        }
        assert!(game.cast_prompt(B, Id(6)).unwrap().targets.is_empty());
        let before = game.snapshot().clone();
        assert!(
            game.act(
                B,
                &Action::Cast {
                    spell: Id(6),
                    target: Target::Object(ability),
                    payment: [0, 2, 0, 0, 0, 0]
                }
            )
            .is_err()
        );
        assert_eq!(game.snapshot(), &before);
        if stifle {
            game.act(
                B,
                &Action::Cast {
                    spell: Id(4),
                    target: Target::Object(ability),
                    payment: [0, 1, 0, 0, 0, 0],
                },
            )
            .unwrap();
        } else {
            game.act(
                B,
                &Action::ActivateLand {
                    source: Id(5),
                    target: Target::Object(source),
                },
            )
            .unwrap();
        }
        pass_pair(&mut game);
        if stifle {
            assert!(game.observe(A).stack.is_empty());
            assert_eq!(game.observe(A).state.library_sizes[0], 1);
            assert!(
                !game
                    .observe(A)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.card == "Thundering Falls" && o.zone == Zone::Graveyard)
            );
        } else {
            assert_eq!(game.observe(A).stack[0].object, ability);
            pass_pair(&mut game);
            assert!(matches!(
                game.resolution_prompt(A).unwrap(),
                Some(ResolutionPrompt::Surveil { .. })
            ));
        }
    }
}

#[test]
fn surveil_multiple_cards_orders_the_next_draws() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    if let Definition::TriggeredLand { enter_triggers, .. } =
        defs.get_mut("Thundering Falls").unwrap()
    {
        enter_triggers[0].instructions = vec![
            Instruction::Look {
                count: 5,
                choice: LookChoice::Surveil,
            },
            Instruction::Draw { count: 2 },
        ];
    }
    let mut game = Game::with_turns(
        &defs,
        &setup(vec![
            object("Thundering Falls", A, Zone::Hand),
            object("Mountain", A, Zone::Library),
            object("Island", A, Zone::Library),
            object("Ponder", A, Zone::Library),
        ]),
    )
    .unwrap();
    game.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
    pass_pair(&mut game);
    resolve(
        &mut game,
        ResolutionChoice::Surveil {
            graveyard: vec![Id(3)],
            top: vec![Id(4), Id(2)],
        },
    )
    .unwrap();
    assert_eq!(game.observe(A).state.library_sizes[0], 0);
    assert_eq!(
        game.observe(A)
            .state
            .own_hand
            .iter()
            .map(|o| o.card.as_str())
            .collect::<Vec<_>>(),
        vec!["Ponder", "Mountain"]
    );
}

#[test]
fn controller_orders_entry_triggers_and_no_priority_is_granted_mid_ordering() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    if let Definition::TriggeredLand { enter_triggers, .. } =
        defs.get_mut("Thundering Falls").unwrap()
    {
        enter_triggers.push(TriggeredAbility {
            instructions: vec![Instruction::Draw { count: 1 }],
        });
    }
    for draw_first in [false, true] {
        let mut game = Game::with_turns(
            &defs,
            &setup(vec![
                object("Thundering Falls", A, Zone::Hand),
                object("Mountain", A, Zone::Library),
                object("Island", A, Zone::Library),
            ]),
        )
        .unwrap();
        game.act(A, &Action::PlayLand { land: Id(1) }).unwrap();
        let prompt = game.trigger_prompt(A).unwrap().unwrap();
        assert_eq!(prompt.abilities.len(), 2);
        assert!(game.trigger_prompt(B).is_err());
        assert!(game.observe(A).stack.is_empty());
        let before = game.snapshot().clone();
        assert!(game.act(A, &Action::Pass).is_err());
        assert!(
            game.act(
                A,
                &Action::OrderTriggers {
                    abilities: vec![prompt.abilities[0].object; 2]
                }
            )
            .is_err()
        );
        assert_eq!(game.snapshot(), &before);
        let mut ids: Vec<_> = prompt.abilities.iter().map(|t| t.object).collect();
        if !draw_first {
            ids.reverse();
        }
        game.act(A, &Action::OrderTriggers { abilities: ids })
            .unwrap();
        pass_pair(&mut game);
        if draw_first {
            assert_eq!(game.observe(A).state.own_hand[0].card, "Mountain");
            pass_pair(&mut game);
        }
        let ResolutionPrompt::Surveil { cards, .. } = game.resolution_prompt(A).unwrap().unwrap()
        else {
            panic!()
        };
        assert_eq!(
            cards[0].card,
            if draw_first { "Island" } else { "Mountain" }
        );
        resolve(
            &mut game,
            ResolutionChoice::Surveil {
                graveyard: vec![cards[0].id],
                top: vec![],
            },
        )
        .unwrap();
        if !draw_first {
            pass_pair(&mut game);
            assert_eq!(game.observe(A).state.own_hand[0].card, "Island");
        }
    }
}
