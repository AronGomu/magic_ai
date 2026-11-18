//! Acceptance tests for graveyard replacements, entry triggers and opening actions.
use Player::{One as A, Two as B};
use mtg_core::{ObjectId, Player, Zone, game::*};

const DOG: &str = "Isamaru, Hound of Konda";
fn object(card: &str, owner: Player, zone: Zone) -> SetupObject {
    SetupObject {
        card: card.into(),
        owner,
        zone,
    }
}
fn id(game: &Game<'_>, actor: Player, card: &str, zone: Zone, owner: Player) -> ObjectId {
    let view = game.observe(actor);
    view.state
        .public_objects
        .iter()
        .chain(&view.state.own_hand)
        .find(|o| o.card == card && o.zone == zone && o.owner == owner)
        .unwrap()
        .id
}
fn pass(game: &mut Game<'_>) {
    game.act(game.decision_actor().unwrap(), &Action::Pass)
        .unwrap();
}
fn cast(game: &mut Game<'_>, card: &str, land: &str, mana: Mana, target: Target) {
    let land = game
        .observe(A)
        .state
        .public_objects
        .iter()
        .find(|o| o.card == land && o.controller == A && !o.tapped)
        .unwrap()
        .id;
    game.act(A, &Action::TapLand { source: land, mana })
        .unwrap();
    let mut payment = [0; 6];
    payment[match mana {
        Mana::Blue => 1,
        Mana::Red => 3,
        _ => unreachable!(),
    }] = 1;
    let spell = id(game, A, card, Zone::Hand, A);
    game.act(
        A,
        &Action::Cast {
            spell,
            target,
            payment,
        },
    )
    .unwrap();
    pass(game);
    pass(game);
    assert!(game.observe(A).stack.is_empty());
}
fn names(game: &Game<'_>, owner: Player, zone: Zone) -> Vec<String> {
    let mut names: Vec<_> = game
        .observe(owner)
        .state
        .public_objects
        .iter()
        .filter(|o| o.owner == owner && o.zone == zone)
        .map(|o| o.card.clone())
        .collect();
    names.sort();
    names
}

#[test]
fn rest_in_peace_replaces_both_owners_deaths_and_resolving_spells() {
    let defs = mtg_cards::turn_scenario_definitions();
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: vec![
            object("Rest in Peace", A, Zone::Battlefield),
            object(DOG, A, Zone::Battlefield),
            object(DOG, B, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Lightning Bolt", A, Zone::Hand),
            object("Lightning Bolt", A, Zone::Hand),
        ],
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    for owner in [B, A] {
        let target = id(&game, A, DOG, Zone::Battlefield, owner);
        cast(
            &mut game,
            "Lightning Bolt",
            "Mountain",
            Mana::Red,
            Target::Object(target),
        );
    }
    assert!(names(&game, A, Zone::Graveyard).is_empty());
    assert!(names(&game, B, Zone::Graveyard).is_empty());
    assert_eq!(
        names(&game, A, Zone::Exile),
        [DOG, "Lightning Bolt", "Lightning Bolt"]
    );
    assert_eq!(names(&game, B, Zone::Exile), [DOG]);
    assert_eq!(game.observe(A).state.life, [20; 2]);
}

#[test]
fn leyline_only_replaces_opponents_cards() {
    let defs = mtg_cards::turn_scenario_definitions();
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: vec![
            object("Leyline of the Void", A, Zone::Battlefield),
            object(DOG, A, Zone::Battlefield),
            object(DOG, B, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Lightning Bolt", A, Zone::Hand),
            object("Lightning Bolt", A, Zone::Hand),
        ],
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    for owner in [B, A] {
        let target = id(&game, A, DOG, Zone::Battlefield, owner);
        cast(
            &mut game,
            "Lightning Bolt",
            "Mountain",
            Mana::Red,
            Target::Object(target),
        );
    }
    assert!(names(&game, A, Zone::Exile).is_empty());
    assert_eq!(
        names(&game, A, Zone::Graveyard),
        [DOG, "Lightning Bolt", "Lightning Bolt"]
    );
    assert_eq!(names(&game, B, Zone::Exile), [DOG]);
    assert!(names(&game, B, Zone::Graveyard).is_empty());
}

#[test]
fn replacement_stops_when_rest_in_peace_leaves_before_the_next_zone_event() {
    let defs = mtg_cards::turn_scenario_definitions();
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: vec![
            object("Rest in Peace", B, Zone::Battlefield),
            object(DOG, B, Zone::Battlefield),
            object("Island", A, Zone::Battlefield),
            object("Mountain", A, Zone::Battlefield),
            object("Boomerang Basics", A, Zone::Hand),
            object("Lightning Bolt", A, Zone::Hand),
        ],
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    let rip = id(&game, A, "Rest in Peace", Zone::Battlefield, B);
    cast(
        &mut game,
        "Boomerang Basics",
        "Island",
        Mana::Blue,
        Target::Object(rip),
    );
    let target = id(&game, A, DOG, Zone::Battlefield, B);
    cast(
        &mut game,
        "Lightning Bolt",
        "Mountain",
        Mana::Red,
        Target::Object(target),
    );
    assert_eq!(
        names(&game, A, Zone::Graveyard),
        ["Boomerang Basics", "Lightning Bolt"]
    );
    assert_eq!(names(&game, B, Zone::Graveyard), [DOG]);
    assert!(names(&game, A, Zone::Exile).is_empty());
    assert!(names(&game, B, Zone::Exile).is_empty());
    assert_eq!(game.observe(B).state.own_hand[0].card, "Rest in Peace");
}

#[test]
fn leyline_opening_actions_are_optional_private_and_in_starting_player_order() {
    let defs = mtg_cards::turn_scenario_definitions();
    for starting_player in [A, B] {
        let mut deck = vec!["Leyline of the Void".to_string(); 2];
        deck.extend(vec!["Swamp".to_string(); 7]);
        let setup = OpeningSetup {
            starting_player,
            decks: [deck.clone(), deck],
            random_outcomes: (0..4).flat_map(|_| (1..9).rev()).collect(),
        };
        let mut game = Game::start(&defs, &setup).unwrap();
        for actor in [starting_player, starting_player.opponent()] {
            game.act(actor, &Action::Mulligan { take: false }).unwrap();
        }
        assert_eq!(game.decision_actor(), Some(starting_player));
        let Some(OpeningPrompt::BeginOnBattlefield { candidates, .. }) =
            game.opening_prompt(starting_player).unwrap()
        else {
            panic!()
        };
        assert_eq!(candidates.len(), 2);
        assert_eq!(
            game.opening_prompt(starting_player.opponent()),
            Err(Error::Priority)
        );
        let before = game.snapshot().clone();
        assert!(
            game.act(
                starting_player.opponent(),
                &Action::BeginOnBattlefield {
                    card: Some(candidates[0])
                }
            )
            .is_err()
        );
        assert_eq!(*game.snapshot(), before);
        game.act(
            starting_player,
            &Action::BeginOnBattlefield {
                card: Some(candidates[0]),
            },
        )
        .unwrap();
        assert_eq!(
            game.observe(starting_player).state.hand_sizes[starting_player.index()],
            6
        );
        assert_eq!(game.decision_actor(), Some(starting_player));
        // Declining the remaining copy does not expose that card or allow the
        // other player to select it.
        game.act(starting_player, &Action::BeginOnBattlefield { card: None })
            .unwrap();
        assert_eq!(game.decision_actor(), Some(starting_player.opponent()));
        game.act(
            starting_player.opponent(),
            &Action::BeginOnBattlefield { card: None },
        )
        .unwrap();
        assert!(game.observe(A).opening.is_none());
        assert_eq!(game.observe(A).turn.unwrap().step, Step::Upkeep);
        assert_eq!(
            names(&game, starting_player, Zone::Battlefield),
            ["Leyline of the Void"]
        );
        assert!(names(&game, starting_player.opponent(), Zone::Battlefield).is_empty());
        assert_eq!(game.observe(A).mana, [[0; 6]; 2]);
        assert!(
            game.act(
                starting_player,
                &Action::BeginOnBattlefield {
                    card: Some(candidates[1])
                }
            )
            .is_err()
        );
    }
}

#[test]
fn rest_in_peace_entry_trigger_exiles_both_graveyards_and_can_be_countered_separately() {
    let defs = mtg_cards::turn_scenario_definitions();
    for counter in [false, true] {
        let setup = Setup {
            active: A,
            life: [20; 2],
            objects: vec![
                object("Plains", A, Zone::Battlefield),
                object("Plains", A, Zone::Battlefield),
                object("Rest in Peace", A, Zone::Hand),
                object("Lightning Bolt", A, Zone::Graveyard),
                object("Island", B, Zone::Graveyard),
                object("Island", B, Zone::Battlefield),
                object("Consign to Memory", B, Zone::Hand),
            ],
        };
        let mut game = Game::with_turns(&defs, &setup).unwrap();
        for source in [ObjectId(1), ObjectId(2)] {
            game.act(
                A,
                &Action::TapLand {
                    source,
                    mana: Mana::White,
                },
            )
            .unwrap();
        }
        game.act(
            A,
            &Action::CastSpell {
                spell: ObjectId(3),
                payment: [2, 0, 0, 0, 0, 0],
            },
        )
        .unwrap();
        pass(&mut game);
        pass(&mut game);
        assert_eq!(names(&game, A, Zone::Graveyard), ["Lightning Bolt"]);
        assert_eq!(names(&game, B, Zone::Graveyard), ["Island"]);
        let trigger = game.observe(A).stack[0].object;
        if counter {
            pass(&mut game);
            game.act(
                B,
                &Action::TapLand {
                    source: ObjectId(6),
                    mana: Mana::Blue,
                },
            )
            .unwrap();
            game.act(
                B,
                &Action::CastReplicate {
                    spell: ObjectId(7),
                    target: Target::Object(trigger),
                    times: 0,
                    payment: [0, 1, 0, 0, 0, 0],
                },
            )
            .unwrap();
            pass(&mut game);
            pass(&mut game);
            assert_eq!(names(&game, A, Zone::Graveyard), ["Lightning Bolt"]);
            assert_eq!(names(&game, B, Zone::Graveyard), ["Island"]);
            assert_eq!(names(&game, B, Zone::Exile), ["Consign to Memory"]);
        } else {
            pass(&mut game);
            pass(&mut game);
            assert_eq!(names(&game, A, Zone::Exile), ["Lightning Bolt"]);
            assert_eq!(names(&game, B, Zone::Exile), ["Island"]);
        }
        assert!(game.observe(A).stack.is_empty());
    }
}

#[test]
fn replacement_during_a_mana_cost_is_recorded_private_and_resumes_exactly_once() {
    use mtg_replay::rules::{self, Case, Decision, Flow, Source};
    let defs = mtg_cards::turn_scenario_definitions();
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: vec![
            object("Rest in Peace", A, Zone::Battlefield),
            object("Rest in Peace", B, Zone::Battlefield),
            object("Lotus Petal", A, Zone::Battlefield),
        ],
    };
    let tap = Action::TapLand {
        source: ObjectId(3),
        mana: Mana::Blue,
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.act(A, &tap).unwrap();
    let prompt = game.replacement_prompt(A).unwrap().unwrap();
    assert!(
        matches!(prompt.event, mtg_core::game::ReplacementEvent::Zone { object, .. } if object == ObjectId(3))
    );
    assert_eq!(prompt.effects.len(), 2);
    assert_eq!(game.observe(A).mana, [[0; 6]; 2]);
    assert!(
        game.observe(A)
            .state
            .public_objects
            .iter()
            .any(|o| o.id == ObjectId(3) && o.tapped)
    );
    let choice = mtg_runner::policy_step(
        &mut game,
        &mut mtg_policy::controlled::ControlledPolicy::new(&defs),
        &mut mtg_policy::WorkBudget { remaining: 100 },
    )
    .unwrap();
    assert!(matches!(choice.action, Action::ChooseReplacement { .. }));
    assert_eq!(game.observe(A).mana[0], [0, 1, 0, 0, 0, 0]);
    assert_eq!(names(&game, A, Zone::Exile), ["Lotus Petal"]);
    let case = Case {
        schema: 5,
        flow: Flow::Turns,
        name: "replacementManaCost".into(),
        source: Source {
            engine: "project".into(),
            revision: "zone-replacements-v1".into(),
            file: file!().into(),
            method: "replacement_during_a_mana_cost_is_recorded_private_and_resumes_exactly_once"
                .into(),
            license: "project".into(),
        },
        setup: Some(setup),
        opening: None,
        random_outcomes: vec![],
        decisions: vec![
            Decision {
                actor: A,
                action: tap,
            },
            choice,
        ],
        assertions: vec![rules::Expected {
            checkpoint: 2,
            life: [20; 2],
            stack_size: 0,
            progress: Progress::Active,
            step: Some(Step::PrecombatMain),
            creatures: Some(vec![]),
            hand_sizes: Some([0; 2]),
            library_sizes: Some([0; 2]),
        }],
    };
    let recording = rules::execute(&case, &defs).unwrap();
    rules::verify(&recording, &defs).unwrap();
    assert_eq!(recording, rules::execute(&case, &defs).unwrap());
    assert_eq!(
        recording.checkpoints[1].replacement_prompt.as_ref(),
        Some(&prompt)
    );
    assert!(recording.checkpoints[1].priority_prompt.is_none());
    let mut bad = recording.clone();
    bad.checkpoints[1]
        .replacement_prompt
        .as_mut()
        .unwrap()
        .effects
        .pop();
    assert!(rules::verify(&bad, &defs).is_err());
    let mut bad = recording.clone();
    bad.checkpoints[1].replacement_prompt = None;
    assert!(rules::verify(&bad, &defs).is_err());
    let mut bad = recording.clone();
    bad.case.decisions[1].actor = B;
    assert!(rules::verify(&bad, &defs).is_err());
}

#[test]
fn discarded_card_owner_chooses_then_resolution_resumes_for_the_spell_controller() {
    let defs = mtg_cards::turn_scenario_definitions();
    let setup = Setup {
        active: A,
        life: [20; 2],
        objects: vec![
            object("Rest in Peace", A, Zone::Battlefield),
            object("Rest in Peace", B, Zone::Battlefield),
            object("Swamp", A, Zone::Battlefield),
            object("Thoughtseize", A, Zone::Hand),
            object(DOG, B, Zone::Hand),
        ],
    };
    let mut game = Game::with_turns(&defs, &setup).unwrap();
    game.act(
        A,
        &Action::TapLand {
            source: ObjectId(3),
            mana: Mana::Black,
        },
    )
    .unwrap();
    game.act(
        A,
        &Action::Cast {
            spell: ObjectId(4),
            target: Target::Player(B),
            payment: [0, 0, 1, 0, 0, 0],
        },
    )
    .unwrap();
    pass(&mut game);
    pass(&mut game);
    game.act(
        A,
        &Action::Resolve {
            choice: ResolutionChoice::Discard {
                card: Some(ObjectId(5)),
            },
        },
    )
    .unwrap();
    let prompt = game.replacement_prompt(B).unwrap().unwrap();
    assert!(
        matches!(prompt.event, mtg_core::game::ReplacementEvent::Zone { object, .. } if object == ObjectId(5))
    );
    assert!(matches!(
        prompt.event,
        mtg_core::game::ReplacementEvent::Zone {
            from: Zone::Hand,
            ..
        }
    ));
    assert_eq!(game.decision_actor(), Some(B));
    assert_eq!(game.observe(A).state.life, [20; 2]);
    assert!(game.resolution_prompt(A).unwrap().is_none());
    game.act(
        B,
        &Action::ChooseReplacement {
            effect: prompt.effects[1].id,
        },
    )
    .unwrap();
    // Thoughtseize's life loss happens once, before its separate zone event.
    assert_eq!(game.observe(A).state.life, [18, 20]);
    let prompt = game.replacement_prompt(A).unwrap().unwrap();
    assert!(matches!(
        prompt.event,
        mtg_core::game::ReplacementEvent::Zone {
            from: Zone::Stack,
            ..
        }
    ));
    game.act(
        A,
        &Action::ChooseReplacement {
            effect: prompt.effects[0].id,
        },
    )
    .unwrap();
    assert_eq!(game.observe(A).state.life, [18, 20]);
    assert_eq!(names(&game, A, Zone::Exile), ["Thoughtseize"]);
    assert_eq!(names(&game, B, Zone::Exile), [DOG]);
    assert!(game.observe(A).stack.is_empty());
    assert_eq!(game.decision_actor(), Some(A));
}

#[test]
fn a_leyline_bottomed_after_a_mulligan_is_not_an_opening_candidate() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut deck = vec!["Leyline of the Void".to_string()];
    deck.extend(vec!["Swamp".to_string(); 6]);
    let setup = OpeningSetup {
        starting_player: A,
        decks: [deck.clone(), deck],
        random_outcomes: (0..3).flat_map(|_| (1..7).rev()).collect(),
    };
    let mut game = Game::start(&defs, &setup).unwrap();
    game.act(A, &Action::Mulligan { take: true }).unwrap();
    game.act(B, &Action::Mulligan { take: false }).unwrap();
    let leyline = id(&game, A, "Leyline of the Void", Zone::Hand, A);
    game.act(
        A,
        &Action::Bottom {
            cards: vec![leyline],
        },
    )
    .unwrap();
    game.act(A, &Action::Mulligan { take: false }).unwrap();
    assert_eq!(game.decision_actor(), Some(B));
    assert!(matches!(
        game.opening_prompt(B).unwrap(),
        Some(OpeningPrompt::BeginOnBattlefield { .. })
    ));
    let before = game.snapshot().clone();
    assert!(
        game.act(
            A,
            &Action::BeginOnBattlefield {
                card: Some(leyline)
            }
        )
        .is_err()
    );
    assert_eq!(*game.snapshot(), before);
    let choice = mtg_runner::policy_step(
        &mut game,
        &mut mtg_policy::controlled::ControlledPolicy::new(&defs),
        &mut mtg_policy::WorkBudget { remaining: 100 },
    )
    .unwrap();
    assert!(matches!(
        choice.action,
        Action::BeginOnBattlefield { card: Some(_) }
    ));
    assert_eq!(choice.actor, B);
    assert!(names(&game, A, Zone::Battlefield).is_empty());
    assert_eq!(names(&game, B, Zone::Battlefield), ["Leyline of the Void"]);
    assert!(game.observe(A).opening.is_none());
}
