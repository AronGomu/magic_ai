use super::*;
use mtg_core::game::continuous::Duration;

const GATE: &str = "Silt Archive Gate";
const SEATS: [Player; 2] = [Player::One, Player::Two];

fn gate(defs: &mut Definitions, player: SearchPlayer) {
    defs.insert(
        GATE.into(),
        Definition::Enchantment {
            cost: ManaCost::default(),
            static_abilities: [StaticAbility::CantSearchLibraries(player)].into(),
            enter_triggers: vec![],
            cast_triggers: vec![],
        },
    );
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
    for actor in SEATS {
        for blocked in [true, false] {
            let gate_controller = if blocked { actor } else { actor.opponent() };
            let mut case = fixture(
                format!("index a note blocked={blocked}"),
                actor,
                vec![
                    object("Index a Note", actor, Zone::Hand),
                    object("Island", actor, Zone::Library),
                    object("Mountain", actor, Zone::Library),
                    object("Plains", actor, Zone::Library),
                    object("Swamp", actor, Zone::Library),
                    object(GATE, gate_controller, Zone::Battlefield),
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
                assert!(matches!(game.resolution_prompt(actor).unwrap(),
                    Some(ResolutionPrompt::SearchLibrary { cards, .. }) if cards.len() == 4));
                rejected(&mut game, actor, &choose(None));
                rejected(&mut game, actor.opponent(), &choose(Some(Id(3))));
                act(&mut game, &mut case, choose(Some(Id(3))));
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
    for actor in SEATS {
        let owner = actor.opponent();
        let mut case = fixture(
            "collect duplicates from permitted zones".into(),
            actor,
            vec![
                object("Collect Duplicates", actor, Zone::Hand),
                object(GATE, owner, Zone::Battlefield),
                object("Collect Duplicates", owner, Zone::Graveyard),
                object("Collect Duplicates", owner, Zone::Hand),
                object("Collect Duplicates", owner, Zone::Library),
                object("Mountain", owner, Zone::Library),
                object("Island", actor, Zone::Library),
            ],
            vec![0],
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
        }) = game.resolution_prompt(actor).unwrap()
        else {
            panic!("hand and graveyard should still be searchable");
        };
        assert_eq!(player, owner);
        assert_eq!(candidates, [Id(3), Id(4)]);
        assert_eq!(cards.iter().map(|c| c.id).collect::<Vec<_>>(), candidates);
        assert_eq!(game.resolution_prompt(owner), Err(Error::Priority));
        let choose = |cards| Action::Resolve {
            choice: ResolutionChoice::ExileNamed { cards },
        };
        rejected(&mut game, owner, &choose(vec![Id(3)]));
        rejected(&mut game, actor, &choose(vec![Id(4), Id(5)]));
        act(&mut game, &mut case, choose(vec![Id(4)]));
        assert_eq!(library(&game, owner), [Id(6), Id(5)]);
        assert_eq!(library(&game, actor), [Id(7)]);
        assert_eq!(game.recorded_random_outcomes(), [0]);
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
