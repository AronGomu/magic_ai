use super::*;
use mtg_core::game::continuous::Duration;

const GATE: &str = "Silt Archive Gate";
const SEATS: [Player; 2] = [Player::One, Player::Two];

fn archive_rule(defs: &mut Definitions, name: &str, rule: StaticAbility) {
    defs.insert(
        name.into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [rule].into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
}

fn gate(defs: &mut Definitions, player: SearchPlayer) {
    archive_rule(defs, GATE, StaticAbility::CantSearchLibraries(player));
}

fn fixture(name: String, actor: Player, objects: Vec<SetupObject>, tape: Vec<u64>) -> Case {
    let mut fixture = case(name, actor, objects, tape);
    fixture.source.file = "crates/mtg-runner/tests/common/library_search.rs".into();
    fixture.source.method = "Project-original library search prohibition scenario".into();
    fixture
}

fn library(game: &Game<'_>, player: Player) -> Vec<Id> {
    serde_json::from_value(
        serde_json::to_value(game.snapshot()).unwrap()["turn"]["libraries"][player.index()].clone(),
    )
    .unwrap()
}

fn no_search(game: &Game<'_>, hidden: &[Id]) {
    for seat in SEATS {
        assert_eq!(game.resolution_prompt(seat).unwrap(), None);
        let view = game.observe(seat);
        assert!(view.revealed_hand.is_empty());
        assert!(
            hidden
                .iter()
                .all(|id| !view.characteristics.contains_key(id))
        );
    }
}

fn verify_serialized(game: &Game<'_>, case: &Case, defs: &Definitions) -> rules::Recording {
    let recording = verify(game, case, defs);
    assert_eq!(
        recording.checkpoints.last().unwrap().observations,
        SEATS.map(|seat| game.observe(seat)),
    );
    let saved = serde_json::to_vec(&recording).unwrap();
    let restored = serde_json::from_slice(&saved).unwrap();
    assert_eq!(recording, restored);
    rules::verify(&restored, defs).unwrap();
    restored
}

#[test]
fn forbidden_featured_search_pays_costs_and_shuffles_without_a_decision() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    gate(&mut defs, SearchPlayer::Opponent);
    let input = input();
    for fetch in &input.fetches {
        for actor in SEATS {
            let mut objects = vec![
                object(&fetch.name, actor, Zone::Battlefield),
                object(GATE, actor.opponent(), Zone::Battlefield),
            ];
            objects.extend(
                input
                    .library
                    .iter()
                    .map(|n| object(n, actor, Zone::Library)),
            );
            objects.push(object("Volcanic Island", actor.opponent(), Zone::Library));
            let mut expected_order: Vec<_> = (3..objects.len() as u64).map(Id).collect();
            let other_library = [Id(objects.len() as u64)];
            let mut case = fixture(
                format!("{} prohibited", fetch.ticket),
                actor,
                objects,
                vec![0; expected_order.len() - 1],
            );
            let mut game = start(&defs, &case);
            act(
                &mut game,
                &mut case,
                Action::ActivateFetch { source: Id(1) },
            );
            let activated = game.observe(actor);
            let grave = activated
                .state
                .public_objects
                .iter()
                .find(|o| o.zone == Zone::Graveyard)
                .unwrap();
            assert_eq!(grave.card, fetch.name);
            assert_ne!(grave.id, Id(1));
            assert_eq!(activated.state.life[actor.index()], 19);
            assert_eq!(activated.state.life[actor.opponent().index()], 20);
            assert_eq!(activated.stack.len(), 1);
            assert_ne!(activated.stack[0].object, grave.id);
            assert!(game.recorded_random_outcomes().is_empty());

            passes(&mut game, &mut case);
            let view = game.observe(actor);
            assert!(view.stack.is_empty());
            assert_eq!(view.state.life, activated.state.life);
            assert_eq!(view.state.public_objects, activated.state.public_objects);
            assert_eq!(view.state.library_sizes, activated.state.library_sizes);
            no_search(&game, &expected_order);
            for seat in SEATS {
                rejected(&mut game, seat, &resolve(None));
                rejected(&mut game, seat, &resolve(Some(expected_order[0])));
            }
            expected_order.rotate_left(1);
            assert_eq!(library(&game, actor), expected_order);
            assert_eq!(library(&game, actor.opponent()), other_library);
            assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
            let replay = verify_serialized(&game, &case, &defs);
            assert!(
                replay
                    .checkpoints
                    .iter()
                    .all(|cp| cp.resolution_prompt.is_none())
            );
        }
    }
}

#[test]
fn unavailable_shuffle_randomness_rolls_back_the_resolving_pass() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    gate(&mut defs, SearchPlayer::Any);
    let mut case = fixture(
        "blocked fetch with short shuffle tape".into(),
        Player::One,
        vec![
            object("Flooded Strand", Player::One, Zone::Battlefield),
            object(GATE, Player::One, Zone::Battlefield),
            object("Island", Player::One, Zone::Library),
            object("Mountain", Player::One, Zone::Library),
            object("Plains", Player::One, Zone::Library),
        ],
        vec![0],
    );
    let mut game = start(&defs, &case);
    act(
        &mut game,
        &mut case,
        Action::ActivateFetch { source: Id(1) },
    );
    act(&mut game, &mut case, Action::Pass);
    let actor = game.decision_actor().unwrap();
    assert!(matches!(
        rejected(&mut game, actor, &Action::Pass),
        Error::Random(_)
    ));
    assert_eq!(game.observe(actor).state.life, [19, 20]);
    assert_eq!(game.observe(actor).stack.len(), 1);
    assert!(game.recorded_random_outcomes().is_empty());
    assert_eq!(library(&game, Player::One), [Id(3), Id(4), Id(5)]);
    no_search(&game, &[Id(3), Id(4), Id(5)]);
    verify_serialized(&game, &case, &defs);
}

fn instant(defs: &mut Definitions, name: &str, instructions: Vec<Instruction>) {
    defs.insert(
        name.into(),
        Definition::Spell {
            cost: ManaCost::default(),
            timing: SpellTiming::Instant,
            instructions,
        },
    );
}

#[test]
fn source_departure_ability_loss_and_control_change_reopen_the_search() {
    for actor in SEATS {
        for change in [
            None,
            Some(Change::RemoveAbilities),
            Some(Change::Control(actor)),
        ] {
            let mut defs = mtg_cards::turn_scenario_definitions();
            gate(&mut defs, SearchPlayer::Opponent);
            let name = format!("archive gate response {change:?}");
            let response = if let Some(change) = change {
                instant(
                    &mut defs,
                    &name,
                    vec![Instruction::ContinuousEffect {
                        selection: Selection::Object(Id(2)),
                        changes: vec![change],
                        duration: Duration::UntilCleanup,
                    }],
                );
                Action::CastSpell {
                    spell: Id(3),
                    payment: [0; 6],
                }
            } else {
                defs.insert(
                    name.clone(),
                    Definition::Instant {
                        cost: ManaCost::default(),
                        effect: Effect::DestroyPermanent {
                            can_regenerate: true,
                        },
                    },
                );
                Action::Cast {
                    spell: Id(3),
                    target: Target::Object(Id(2)),
                    payment: [0; 6],
                }
            };
            let mut case = fixture(
                name.clone(),
                actor,
                vec![
                    object("Flooded Strand", actor, Zone::Battlefield),
                    object(GATE, actor.opponent(), Zone::Battlefield),
                    object(&name, actor, Zone::Hand),
                    object("Island", actor, Zone::Library),
                    object("Mountain", actor, Zone::Library),
                    object("Plains", actor.opponent(), Zone::Library),
                ],
                vec![0],
            );
            let mut game = start(&defs, &case);
            act(
                &mut game,
                &mut case,
                Action::ActivateFetch { source: Id(1) },
            );
            act(&mut game, &mut case, response);
            passes(&mut game, &mut case);
            passes(&mut game, &mut case);
            let Some(ResolutionPrompt::SearchLand { cards, .. }) =
                game.resolution_prompt(actor).unwrap()
            else {
                panic!("search should reopen after {name}");
            };
            assert_eq!(cards.iter().map(|c| c.id).collect::<Vec<_>>(), [Id(4)]);
            rejected(&mut game, actor, &resolve(Some(Id(5))));
            rejected(&mut game, actor, &resolve(Some(Id(6))));
            rejected(&mut game, actor.opponent(), &resolve(Some(Id(4))));
            act(&mut game, &mut case, resolve(None));
            assert_eq!(library(&game, actor), [Id(5), Id(4)]);
            assert_eq!(game.recorded_random_outcomes(), [0]);
            verify_serialized(&game, &case, &defs);
        }
    }
}

#[test]
fn search_then_top_preserves_the_shuffle_and_requires_a_card_when_permitted() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    gate(&mut defs, SearchPlayer::You);
    instant(
        &mut defs,
        "Index a Note",
        vec![Instruction::SearchLibraryShuffleTop],
    );
    archive_rule(
        &mut defs,
        "Archive Seal",
        StaticAbility::LimitLibrarySearch {
            player: SearchPlayer::You,
            cards: 2,
        },
    );
    archive_rule(
        &mut defs,
        "Archive Keeper",
        StaticAbility::ChooseOpponentLibrarySearch,
    );
    for actor in SEATS {
        for (gate, gate_controller, window, transferred) in [
            (GATE, actor, 0, false),
            (GATE, actor, 0, true),
            ("Archive Seal", actor, 2, false),
            ("Archive Seal", actor, 2, true),
            (GATE, actor.opponent(), 4, false),
        ] {
            let blocked = window == 0;
            let mut case = fixture(
                format!("index a note window={window} transferred={transferred}"),
                actor,
                vec![
                    object("Index a Note", actor, Zone::Hand),
                    object("Island", actor, Zone::Library),
                    object("Mountain", actor, Zone::Library),
                    object("Plains", actor, Zone::Library),
                    object("Swamp", actor, Zone::Library),
                    object(gate, gate_controller, Zone::Battlefield),
                    object(
                        "Archive Keeper",
                        if transferred { actor.opponent() } else { actor },
                        Zone::Battlefield,
                    ),
                ],
                if blocked { vec![1, 0, 1] } else { vec![1, 0] },
            );
            let mut game = start(&defs, &case);
            act(
                &mut game,
                &mut case,
                Action::CastSpell {
                    spell: Id(1),
                    payment: [0; 6],
                },
            );
            passes(&mut game, &mut case);
            let choose = |card| Action::Resolve {
                choice: ResolutionChoice::SearchLibrary { card },
            };
            if blocked {
                no_search(&game, &[Id(2), Id(3), Id(4), Id(5)]);
                rejected(&mut game, actor, &choose(Some(Id(3))));
                assert_eq!(library(&game, actor), [Id(4), Id(5), Id(2), Id(3)]);
            } else {
                let chooser = if transferred { actor.opponent() } else { actor };
                assert!(matches!(game.resolution_prompt(chooser).unwrap(),
                    Some(ResolutionPrompt::SearchLibrary { cards, .. }) if cards.iter().map(|card| card.id).eq((2..2 + window as u64).map(Id))));
                rejected(&mut game, chooser, &choose(None));
                if window == 2 {
                    rejected(&mut game, chooser, &choose(Some(Id(4))));
                }
                rejected(&mut game, chooser.opponent(), &choose(Some(Id(3))));
                act(&mut game, &mut case, choose(Some(Id(3))));
                assert!(library(&game, actor.opponent()).is_empty());
                assert_eq!(library(&game, actor), [Id(3), Id(5), Id(2), Id(4)]);
            }
            assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
            verify_serialized(&game, &case, &defs);
        }
    }
}

#[test]
fn named_search_excludes_only_the_library_and_checks_the_searchers_permission() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    gate(&mut defs, SearchPlayer::Opponent);
    defs.insert(
        "Collect Duplicates".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::SearchGraveyardCardName,
        },
    );
    archive_rule(
        &mut defs,
        "Archive Seal",
        StaticAbility::LimitLibrarySearch {
            player: SearchPlayer::Opponent,
            cards: 2,
        },
    );
    archive_rule(
        &mut defs,
        "Archive Keeper",
        StaticAbility::ChooseOpponentLibrarySearch,
    );
    for actor in SEATS {
        for (restriction, limited, transfer) in [
            (GATE, false, true),
            ("Archive Seal", true, false),
            ("Archive Seal", true, true),
        ] {
            let owner = actor.opponent();
            let chooser = if limited && transfer { owner } else { actor };
            let mut case = fixture(
                format!(
                    "collect duplicates from permitted zones limited={limited} transfer={transfer}"
                ),
                actor,
                vec![
                    object("Collect Duplicates", actor, Zone::Hand),
                    object(restriction, owner, Zone::Battlefield),
                    object("Collect Duplicates", owner, Zone::Graveyard),
                    object("Collect Duplicates", owner, Zone::Hand),
                    object("Collect Duplicates", owner, Zone::Library),
                    object("Mountain", owner, Zone::Library),
                    object("Island", actor, Zone::Library),
                    object("Collect Duplicates", owner, Zone::Library),
                    object(
                        "Archive Keeper",
                        if transfer { owner } else { actor },
                        Zone::Battlefield,
                    ),
                ],
                vec![0; if limited { 1 } else { 2 }],
            );
            let mut game = start(&defs, &case);
            act(
                &mut game,
                &mut case,
                Action::Cast {
                    spell: Id(1),
                    target: Target::Object(Id(3)),
                    payment: [0; 6],
                },
            );
            passes(&mut game, &mut case);
            let Some(ResolutionPrompt::SearchNameAndExile {
                player,
                cards,
                candidates,
                ..
            }) = game.resolution_prompt(chooser).unwrap()
            else {
                panic!("hand and graveyard should still be searchable");
            };
            assert_eq!(player, owner);
            let expected_candidates = if limited {
                vec![Id(3), Id(4), Id(5)]
            } else {
                vec![Id(3), Id(4)]
            };
            let expected_cards = if limited {
                vec![Id(3), Id(4), Id(5), Id(6)]
            } else {
                expected_candidates.clone()
            };
            assert_eq!(candidates, expected_candidates);
            assert_eq!(
                cards.iter().map(|c| c.id).collect::<Vec<_>>(),
                expected_cards
            );
            assert_eq!(
                game.resolution_prompt(chooser.opponent()),
                Err(Error::Priority)
            );
            let choose = |cards| Action::Resolve {
                choice: ResolutionChoice::ExileNamed { cards },
            };
            rejected(&mut game, chooser.opponent(), &choose(vec![Id(3)]));
            rejected(&mut game, chooser, &choose(vec![Id(4), Id(8)]));
            let (selection, shuffled) = if limited {
                (vec![Id(4), Id(5)], vec![Id(8), Id(6)])
            } else {
                rejected(&mut game, chooser, &choose(vec![Id(4), Id(5)]));
                (vec![Id(4)], vec![Id(6), Id(8), Id(5)])
            };
            assert_eq!(game.decision_actor(), Some(chooser));
            act(&mut game, &mut case, choose(selection));
            assert_eq!(library(&game, owner), shuffled);
            assert_eq!(library(&game, actor), [Id(7)]);
            assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
            assert!(
                game.observe(actor)
                    .state
                    .public_objects
                    .iter()
                    .any(|o| o.zone == Zone::Exile
                        && o.owner == owner
                        && o.card == "Collect Duplicates")
            );
            verify_serialized(&game, &case, &defs);
        }
    }
}

#[derive(Deserialize)]
struct ProhibitionInput {
    gate: String,
    remover: String,
    reopen: String,
    choose: String,
    opponent_library: Vec<String>,
}

#[test]
fn forbidden_fetch_native_projection() {
    let fixture_input: ProhibitionInput = serde_json::from_str(include_str!(
        "../../../../fixtures/featured-fetch/prohibition.json"
    ))
    .unwrap();
    let mut defs = mtg_cards::turn_scenario_definitions();
    assert_eq!(fixture_input.gate, GATE);
    gate(&mut defs, SearchPlayer::Opponent);
    defs.insert(
        fixture_input.remover.clone(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::DestroyPermanent {
                can_regenerate: true,
            },
        },
    );
    let input = input();
    let a = Player::One;
    let b = Player::Two;
    assert!(
        input
            .fetches
            .iter()
            .any(|fetch| fetch.ticket == fixture_input.reopen)
    );
    for fetch in &input.fetches {
        for reopen in [false, true] {
            if reopen && fetch.ticket != fixture_input.reopen {
                continue;
            }
            let branch = if reopen { "reopen" } else { "blocked" };
            let scenario = format!("{}-{branch}", fetch.ticket);
            let mut objects = vec![
                object(&fetch.name, a, Zone::Battlefield),
                object(GATE, b, Zone::Battlefield),
                object(&fixture_input.remover, a, Zone::Hand),
            ];
            let hidden_one: Vec<_> = (4..4 + input.library.len() as u64).map(Id).collect();
            objects.extend(input.library.iter().map(|n| object(n, a, Zone::Library)));
            let hidden_two: Vec<_> = (4 + input.library.len() as u64
                ..4 + (input.library.len() + fixture_input.opponent_library.len()) as u64)
                .map(Id)
                .collect();
            objects.extend(
                fixture_input
                    .opponent_library
                    .iter()
                    .map(|n| object(n, b, Zone::Library)),
            );
            let mut case = fixture(
                scenario.clone(),
                a,
                objects,
                vec![0; input.library.len() - 1 - usize::from(reopen)],
            );
            case.source.file = "fixtures/featured-fetch/prohibition.json".into();
            let mut game = start(&defs, &case);
            act(
                &mut game,
                &mut case,
                Action::ActivateFetch { source: Id(1) },
            );
            let activated = game.observe(a);
            let grave = |view: &View, owner| {
                view.state
                    .public_objects
                    .iter()
                    .filter(|o| o.owner == owner && o.zone == Zone::Graveyard)
                    .map(|o| o.card.clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(activated.state.life, [19, 20]);
            assert_eq!(activated.stack.len(), 1);
            assert_eq!(grave(&activated, a), [fetch.name.as_str()]);
            assert_eq!(library(&game, a), hidden_one);
            assert!(game.recorded_random_outcomes().is_empty());
            no_search(&game, &hidden_one);

            let response_stack = if reopen {
                act(
                    &mut game,
                    &mut case,
                    Action::Cast {
                        spell: Id(3),
                        target: Target::Object(Id(2)),
                        payment: [0; 6],
                    },
                );
                let count = game.observe(a).stack.len();
                assert_eq!(count, 2);
                passes(&mut game, &mut case);
                Some(count)
            } else {
                None
            };
            let before = game.observe(a);
            let gate_on_battlefield = before
                .state
                .public_objects
                .iter()
                .any(|o| o.owner == b && o.card == GATE && o.zone == Zone::Battlefield);
            assert_ne!(gate_on_battlefield, reopen);
            assert_eq!(before.stack, activated.stack);
            assert!(game.recorded_random_outcomes().is_empty());
            no_search(&game, &hidden_one);

            passes(&mut game, &mut case);
            let (mut candidates, selected) = if reopen {
                let Some(ResolutionPrompt::SearchLand { cards, actor, .. }) =
                    game.resolution_prompt(a).unwrap()
                else {
                    panic!("missing reopened decision for {scenario}");
                };
                assert_eq!(actor, a);
                assert_eq!(game.resolution_prompt(b), Err(Error::Priority));
                assert_eq!(
                    cards.iter().map(|c| &c.card).collect::<Vec<_>>(),
                    fetch.candidates.iter().collect::<Vec<_>>()
                );
                let selected = cards
                    .iter()
                    .find(|c| c.card == fixture_input.choose)
                    .unwrap();
                rejected(&mut game, b, &resolve(Some(selected.id)));
                act(&mut game, &mut case, resolve(Some(selected.id)));
                (
                    cards.into_iter().map(|c| c.card).collect::<Vec<_>>(),
                    Some(fixture_input.choose.as_str()),
                )
            } else {
                let hidden = [hidden_one.clone(), hidden_two.clone()].concat();
                no_search(&game, &hidden);
                for seat in SEATS {
                    rejected(&mut game, seat, &resolve(Some(hidden_one[0])));
                }
                (vec![], None)
            };
            candidates.sort();
            assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
            let order: Vec<_> = library(&game, a)
                .iter()
                .map(|id| input.library[id.0 as usize - 4].as_str())
                .collect();
            let mut expected: Vec<_> = input
                .library
                .iter()
                .map(String::as_str)
                .filter(|name| Some(*name) != selected)
                .collect();
            expected.rotate_left(1);
            assert_eq!(order, expected);
            assert_eq!(library(&game, b), hidden_two);

            let end = game.observe(a);
            let battlefield: Vec<_> = end
                .state
                .public_objects
                .iter()
                .filter(|o| o.owner == a && o.zone == Zone::Battlefield)
                .map(|o| format!("{}|{}", o.card, o.tapped))
                .collect();
            assert_eq!(
                battlefield,
                if reopen {
                    vec![format!("{}|false", fixture_input.choose)]
                } else {
                    vec![]
                }
            );
            assert!(end.stack.is_empty());
            assert_eq!(end.state.life, activated.state.life);
            assert_eq!(
                grave(&end, a),
                if reopen {
                    vec![fetch.name.as_str(), fixture_input.remover.as_str()]
                } else {
                    vec![fetch.name.as_str()]
                }
            );
            assert_eq!(grave(&end, b), if reopen { vec![GATE] } else { vec![] });
            let replay = verify_serialized(&game, &case, &defs);
            let prompts = replay
                .checkpoints
                .iter()
                .filter(|cp| cp.resolution_prompt.is_some())
                .count();
            assert_eq!(prompts, usize::from(reopen));
            if let Some(dir) = std::env::var_os("MAGIC_AI_FORBIDDEN_FETCH_EVIDENCE") {
                let path = std::path::Path::new(&dir);
                std::fs::write(
                    path.join(format!("{scenario}.json")),
                    serde_json::to_vec_pretty(&json!({
                        "activation": [activated.state.life[0], activated.state.life[1],
                            activated.stack.len(), grave(&activated, a), activated.state.library_sizes[0]],
                        "response_stack": response_stack,
                        "gate_on_battlefield_before_fetch": gate_on_battlefield,
                        "candidates": candidates,
                        "private_search_offer": prompts > 0,
                        "selected": selected,
                        "shuffle_calls": 1,
                        "entry_stack": end.stack.len(),
                        "battlefield": battlefield,
                        "library": order,
                        "opponent_library": fixture_input.opponent_library,
                        "life": end.state.life,
                        "graveyard": [grave(&end, a), grave(&end, b)],
                    }))
                    .unwrap(),
                )
                .unwrap();
                std::fs::write(
                    path.join(format!("{scenario}.recording.json")),
                    serde_json::to_vec(&replay).unwrap(),
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn limited_featured_search_reveals_only_the_top_window_and_shuffles_the_rest() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    for (name, cards) in [("Archive Lattice", 3), ("Archive Seal", 2)] {
        archive_rule(
            &mut defs,
            name,
            StaticAbility::LimitLibrarySearch {
                player: SearchPlayer::Opponent,
                cards,
            },
        );
    }

    for actor in SEATS {
        for selected in [Some(Id(5)), None] {
            let opponent = actor.opponent();
            let mut case = fixture(
                format!("limited fetch {actor:?} {selected:?}"),
                actor,
                vec![
                    object("Flooded Strand", actor, Zone::Battlefield),
                    object("Archive Lattice", opponent, Zone::Battlefield),
                    object("Archive Seal", opponent, Zone::Battlefield),
                    object("Lightning Bolt", actor, Zone::Library),
                    object("Island", actor, Zone::Library),
                    object("Volcanic Island", actor, Zone::Library),
                    object("Ponder", actor, Zone::Library),
                ],
                vec![0; if selected.is_some() { 2 } else { 3 }],
            );
            let mut game = start(&defs, &case);
            act(
                &mut game,
                &mut case,
                Action::ActivateFetch { source: Id(1) },
            );
            passes(&mut game, &mut case);
            let Some(ResolutionPrompt::SearchLand { cards, .. }) =
                game.resolution_prompt(actor).unwrap()
            else {
                panic!("expected the limited search");
            };
            assert_eq!(
                cards.iter().map(|card| card.id).collect::<Vec<_>>(),
                [Id(5)]
            );
            assert_eq!(game.resolution_prompt(opponent), Err(Error::Priority));
            for seat in SEATS {
                assert!(!game.observe(seat).characteristics.contains_key(&Id(6)));
            }
            rejected(&mut game, actor, &resolve(Some(Id(6))));
            rejected(&mut game, actor, &resolve(Some(Id(4))));
            rejected(&mut game, actor, &resolve(Some(Id(999))));
            act(&mut game, &mut case, resolve(selected));
            let mut expected = vec![Id(4), Id(5), Id(6), Id(7)];
            if let Some(id) = selected {
                expected.retain(|candidate| *candidate != id);
            }
            expected.rotate_left(1);
            assert_eq!(library(&game, actor), expected);
            assert_eq!(game.observe(actor).state.life[actor.index()], 19);
            assert_eq!(game.recorded_random_outcomes(), case.random_outcomes);
            verify_serialized(&game, &case, &defs);
        }
    }
}

#[test]
fn transferred_fetch_choice_preserves_original_library_and_window() {
    let mut defs = mtg_cards::turn_scenario_definitions();
    archive_rule(
        &mut defs,
        "Archive Keeper",
        StaticAbility::ChooseOpponentLibrarySearch,
    );
    archive_rule(
        &mut defs,
        "Archive Seal",
        StaticAbility::LimitLibrarySearch {
            player: SearchPlayer::Opponent,
            cards: 1,
        },
    );
    for searcher in SEATS {
        let chooser = searcher.opponent();
        let mut case = fixture(
            format!("transferred fetch {searcher:?}"),
            searcher,
            vec![
                object("Flooded Strand", searcher, Zone::Battlefield),
                object("Archive Keeper", chooser, Zone::Battlefield),
                object("Archive Seal", chooser, Zone::Battlefield),
                object("Island", searcher, Zone::Library),
                object("Volcanic Island", searcher, Zone::Library),
                object("Ponder", searcher, Zone::Library),
                object("Island", chooser, Zone::Library),
            ],
            vec![0],
        );
        let mut game = start(&defs, &case);
        act(
            &mut game,
            &mut case,
            Action::ActivateFetch { source: Id(1) },
        );
        passes(&mut game, &mut case);
        assert_eq!(game.decision_actor(), Some(chooser));
        assert_eq!(game.resolution_prompt(searcher), Err(Error::Priority));
        assert!(matches!(
            game.resolution_prompt(chooser).unwrap(),
            Some(ResolutionPrompt::SearchLand { actor, cards, .. })
                if actor == chooser && cards.iter().map(|card| card.id).eq([Id(4)])
        ));
        rejected(&mut game, searcher, &resolve(Some(Id(4))));
        rejected(&mut game, chooser, &resolve(Some(Id(5))));
        rejected(&mut game, chooser, &resolve(Some(Id(7))));
        act(&mut game, &mut case, resolve(Some(Id(4))));
        assert_eq!(library(&game, searcher), [Id(6), Id(5)]);
        assert_eq!(library(&game, chooser), [Id(7)]);
        assert!(
            game.observe(searcher)
                .state
                .public_objects
                .iter()
                .any(|card| card.card == "Island"
                    && card.zone == Zone::Battlefield
                    && card.controller == searcher)
        );
        verify_serialized(&game, &case, &defs);
    }
}
