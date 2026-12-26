use mtg_cards::turn_scenario_definitions;
use mtg_core::{Player, game::Progress};
use mtg_desktop::replay::{Content, Error, GamePrompt, Inspection, Position, Replay};
use mtg_policy::{
    WorkBudget,
    controlled::{ControlledPolicy, Prompt},
    match_play,
};
use mtg_replay::rules::{self, Case, Recording};
use mtg_runner::matches::{self, Event, MatchRecording};
use std::{path::PathBuf, sync::OnceLock};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn scenario(path: &str) -> Recording {
    let case: Case = serde_json::from_slice(&std::fs::read(root().join(path)).unwrap()).unwrap();
    let defs = match case.flow {
        rules::Flow::DamageBoundary => mtg_cards::damage_scenario_definitions(),
        _ => turn_scenario_definitions(),
    };
    rules::execute(&case, &defs).unwrap()
}
fn opening() -> Recording {
    scenario("fixtures/opening/londonMulliganIntoFirstTurn.json")
}

#[test]
fn replacement_and_opening_choices_are_visible_only_to_their_actor() {
    for (file, checkpoint, actor) in [
        ("replacementManaCost", 1, Player::One),
        ("leylineOpening", 2, Player::One),
        ("leylineOpening", 3, Player::Two),
    ] {
        let record = scenario(&format!("fixtures/graveyard-replacements/{file}.json"));
        let mut replay = Replay::game(record.clone(), &turn_scenario_definitions()).unwrap();
        replay.seek(checkpoint).unwrap();
        assert_game_views(&mut replay, &record, checkpoint);
        for perspective in [actor, actor.opponent()] {
            replay.set_perspective(perspective);
            let Content::Game(frame) = replay.frame().content else {
                panic!("game frame")
            };
            assert_eq!(frame.decision_actor, Some(actor));
            assert_eq!(frame.prompt.is_some(), perspective == actor);
            if let Some(prompt) = frame.prompt {
                assert!(matches!(
                    prompt,
                    GamePrompt::Replacement(_) | GamePrompt::Opening(_)
                ));
            }
        }
    }
}
fn full_match() -> &'static MatchRecording {
    static RECORD: OnceLock<MatchRecording> = OnceLock::new();
    RECORD.get_or_init(|| {
        matches::play_development(
            serde_json::from_str(include_str!(
                "../../../fixtures/matches/forest-creatures.json"
            ))
            .unwrap(),
            &turn_scenario_definitions(),
        )
        .unwrap()
    })
}
fn assert_game_views(replay: &mut Replay, record: &Recording, checkpoint: usize) {
    for actor in [Player::One, Player::Two] {
        let expected = &record.checkpoints[checkpoint].observations[actor.index()];
        assert_eq!(replay.game_observation(actor), Some(expected));
        replay.set_perspective(actor);
        for inspect in [true, false] {
            replay.set_inspection(inspect);
            let frame = replay.frame();
            let Content::Game(game) = &frame.content else {
                panic!("game frame")
            };
            assert_eq!(game.observation, expected);
            assert_eq!(replay.game_observation(actor), Some(expected));
            if let Some(prompt) = game.prompt {
                assert_eq!(prompt.actor(), actor);
            }
            if let Some(next) = &game.next_decision {
                assert_eq!(next.action.is_some(), next.actor == actor);
                assert_eq!(next.actor, record.case.decisions[checkpoint].actor);
            }
            if let Some(previous) = &game.previous_decision {
                assert_eq!(previous.action.is_some(), previous.actor == actor);
            }
            assert_eq!(replay.inspection().is_some(), inspect);
            if let Some(Inspection::Game {
                checkpoint: current,
                ..
            }) = replay.inspection()
            {
                assert_eq!(current, &record.checkpoints[checkpoint]);
            }
        }
    }
}

#[test]
fn navigation_preserves_opening_history_and_distinguishes_end_from_game_result() {
    let record = opening();
    let mut replay = Replay::game(record.clone(), &turn_scenario_definitions()).unwrap();
    assert_eq!(replay.game_count(), 1);
    assert_eq!(replay.frame_count(), record.case.decisions.len() + 1);
    assert!(!replay.step_back());
    for i in 0..replay.frame_count() {
        assert_eq!(replay.cursor(), i);
        assert_game_views(&mut replay, &record, i);
        if i + 1 < replay.frame_count() {
            assert!(replay.step_forward());
        }
    }
    assert!(replay.frame().at_end);
    assert!(!replay.step_forward());
    assert_eq!(
        replay.game_observation(Player::One).unwrap().progress,
        Progress::Active
    );
    let last = replay.cursor();
    assert!(matches!(
        replay.seek(usize::MAX),
        Err(Error::Position { .. })
    ));
    assert!(matches!(replay.seek_game(0, 0), Err(Error::Game(0))));
    assert!(replay.seek_game(2, 0).is_err());
    assert!(replay.seek_game(1, usize::MAX).is_err());
    assert_eq!(replay.cursor(), last);
    while replay.step_back() {
        let cursor = replay.cursor();
        assert_game_views(&mut replay, &record, cursor);
    }
    replay.seek_game(1, 2).unwrap();
    replay.set_perspective(Player::Two);
    let Content::Game(frame) = replay.frame().content else {
        unreachable!()
    };
    assert!(frame.prompt.is_none()); // Player One's private mulligan-bottom choices.
    assert!(frame.next_decision.unwrap().action.is_none());
}

#[test]
fn hidden_resolution_choices_require_the_actor_or_explicit_inspection() {
    let defs = turn_scenario_definitions();
    for (file, expected) in [
        ("fixtures/cantrips/brainstormReturn.json", 1),
        ("fixtures/cantrips/ponderExplicitShuffle.json", 2),
        ("fixtures/preordain/replay.json", 1),
        ("fixtures/delver/replay.json", 1),
    ] {
        let record = scenario(file);
        let mut replay = Replay::game(record.clone(), &defs).unwrap();
        let mut checked = 0;
        for (i, checkpoint) in record.checkpoints.iter().enumerate() {
            let Some(prompt) = checkpoint.resolution_prompt.as_ref() else {
                continue;
            };
            let decision = &record.case.decisions[i];
            let actor = decision.actor;
            replay.seek(i).unwrap();
            replay.set_perspective(actor.opponent());
            replay.set_inspection(false);
            let ordinary = serde_json::to_vec(&replay.frame()).unwrap();
            let Content::Game(frame) = replay.frame().content else {
                unreachable!()
            };
            assert!(frame.prompt.is_none());
            assert!(frame.next_decision.unwrap().action.is_none());
            assert!(replay.inspection().is_none());

            replay.set_inspection(true);
            assert_eq!(ordinary, serde_json::to_vec(&replay.frame()).unwrap());
            let Some(Inspection::Game {
                checkpoint,
                next_decision,
                ..
            }) = replay.inspection()
            else {
                unreachable!()
            };
            assert_eq!(checkpoint.resolution_prompt.as_ref(), Some(prompt));
            assert_eq!(next_decision, Some(decision));

            replay.set_perspective(actor);
            let Content::Game(frame) = replay.frame().content else {
                unreachable!()
            };
            let Some(GamePrompt::Resolution(actual)) = frame.prompt else {
                panic!("private resolution prompt missing for the actor");
            };
            assert_eq!(actual, prompt);
            assert_eq!(frame.next_decision.unwrap().action, Some(&decision.action));
            replay.seek(i + 1).unwrap();
            replay.set_perspective(actor.opponent());
            let Content::Game(frame) = replay.frame().content else {
                unreachable!()
            };
            assert!(frame.previous_decision.unwrap().action.is_none());
            checked += 1;
        }
        assert_eq!(checked, expected, "{file}");
    }
}

#[test]
fn borrower_replay_shows_the_targeted_adventure_and_its_permission_in_both_seats() {
    use mtg_core::{ObjectId, Zone, game::Target};

    let defs = turn_scenario_definitions();
    let base = scenario("fixtures/brazen-borrower/replay.json").case;
    for actor in [Player::One, Player::Two] {
        let mut case = base.clone();
        if actor == Player::Two {
            let setup = case.setup.as_mut().unwrap();
            setup.active = actor;
            for object in &mut setup.objects {
                object.owner = object.owner.opponent();
            }
            for decision in &mut case.decisions {
                decision.actor = decision.actor.opponent();
            }
        }
        let record = rules::execute(&case, &defs).unwrap();
        let mut replay = Replay::game(record.clone(), &defs).unwrap();
        replay.seek(2).unwrap();
        assert_game_views(&mut replay, &record, 2);
        assert!(record.checkpoints[2].adventure_cast_prompts.is_empty());
        for viewer in [actor, actor.opponent()] {
            replay.set_perspective(viewer);
            let Content::Game(frame) = replay.frame().content else {
                unreachable!()
            };
            if viewer == actor {
                let Some(GamePrompt::Priority { prompt, casts, .. }) = frame.prompt else {
                    panic!("expected priority")
                };
                assert_eq!(prompt.adventure_spells[&ObjectId(1)], "Petty Theft");
                let [cast] = casts else {
                    panic!("expected one targeted cast")
                };
                assert_eq!(cast.adventure.as_deref(), Some("Petty Theft"));
                assert_eq!(cast.targets, [Target::Object(ObjectId(4))]);
            } else {
                assert!(frame.prompt.is_none());
                assert!(!frame.observation.characteristics.contains_key(&ObjectId(1)));
            }
        }
        replay.seek(3).unwrap();
        assert_game_views(&mut replay, &record, 3);
        for viewer in [actor, actor.opponent()] {
            let view = replay.game_observation(viewer).unwrap();
            let [spell] = view.stack.as_slice() else {
                panic!("expected Adventure stack entry")
            };
            assert_eq!(view.characteristics[&spell.object].name, "Petty Theft");
        }
        replay.seek(5).unwrap();
        assert_game_views(&mut replay, &record, 5);
        for viewer in [actor, actor.opponent()] {
            let view = replay.game_observation(viewer).unwrap();
            let exile = view
                .state
                .public_objects
                .iter()
                .find(|o| o.card == "Brazen Borrower" && o.zone == Zone::Exile)
                .unwrap();
            assert_eq!(view.adventure_permissions[&exile.id], actor);
            assert!(!view.characteristics.contains_key(&ObjectId(4)));
            assert_eq!(
                view.state.own_hand.iter().any(|o| o.card == "Goblin Piker"),
                viewer == actor.opponent()
            );
        }
    }
}

#[test]
fn delver_replay_delivers_public_reveal_only_after_acceptance_in_both_seats() {
    use mtg_core::{
        ObjectId,
        game::{Action, ResolutionChoice, ResolutionPrompt},
    };

    let defs = turn_scenario_definitions();
    let base = scenario("fixtures/delver/replay.json").case;
    for actor in [Player::One, Player::Two] {
        for reveal in [false, true] {
            let mut case = base.clone();
            let setup = case.setup.as_mut().unwrap();
            setup.active = actor;
            for object in &mut setup.objects {
                object.owner = actor;
            }
            if actor == Player::Two {
                for decision in &mut case.decisions {
                    decision.actor = decision.actor.opponent();
                }
            }
            case.decisions[3].action = Action::Resolve {
                choice: ResolutionChoice::RevealTop { reveal },
            };
            let record = rules::execute(&case, &defs).unwrap();
            let mut replay = Replay::game(record.clone(), &defs).unwrap();
            replay.seek(3).unwrap();
            assert_game_views(&mut replay, &record, 3);
            for perspective in [actor, actor.opponent()] {
                replay.set_perspective(perspective);
                let Content::Game(frame) = replay.frame().content else {
                    unreachable!()
                };
                assert!(frame.observation.revealed_cards.is_empty());
                if perspective == actor {
                    assert!(matches!(
                        frame.prompt,
                        Some(GamePrompt::Resolution(ResolutionPrompt::RevealTop { card, .. }))
                            if card.card == "Preordain"
                    ));
                } else {
                    assert!(frame.prompt.is_none());
                }
            }
            replay.seek(4).unwrap();
            assert_game_views(&mut replay, &record, 4);
            for perspective in [actor, actor.opponent()] {
                let view = replay.game_observation(perspective).unwrap();
                if reveal {
                    assert_eq!(view.revealed_cards, ["Preordain"]);
                    assert_eq!(view.transformed_fronts[&ObjectId(1)], "Delver of Secrets");
                } else {
                    assert!(view.revealed_cards.is_empty());
                    assert!(view.transformed_fronts.is_empty());
                }
                assert!(!view.characteristics.contains_key(&ObjectId(2)));
                assert!(!view.characteristics.contains_key(&ObjectId(3)));
            }
        }
    }
}

#[test]
fn inspector_and_perspective_never_change_policy_inputs_or_decisions() {
    let defs = turn_scenario_definitions();
    let record = scenario("fixtures/cantrips/ponderExplicitShuffle.json");
    let mut replay = Replay::game(record.clone(), &defs).unwrap();
    for (i, checkpoint) in record.checkpoints.iter().enumerate() {
        let Some(prompt) = checkpoint.priority_prompt.as_ref() else {
            continue;
        };
        replay.seek(i).unwrap();
        let actor = prompt.actor;
        let mut before = ControlledPolicy::new(&defs);
        let choice = before
            .choose(
                replay.game_observation(actor).unwrap(),
                Prompt::Priority(prompt),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
        replay.set_perspective(actor.opponent());
        replay.set_inspection(true);
        assert!(replay.inspection().is_some());
        let mut after = ControlledPolicy::new(&defs);
        let changed = after
            .choose(
                replay.game_observation(actor).unwrap(),
                Prompt::Priority(prompt),
                &mut WorkBudget { remaining: 10000 },
            )
            .unwrap();
        assert_eq!(choice, changed);
        assert_eq!(
            replay.game_observation(actor),
            Some(&checkpoint.observations[actor.index()])
        );
    }
}

#[test]
fn loading_rejects_incompatible_corrupt_truncated_and_forged_evidence() {
    let defs = turn_scenario_definitions();
    let original = opening();
    for change in 0..8 {
        let mut r = original.clone();
        match change {
            0 => r.schema -= 1,
            1 => r.engine_source_hash = "different engine".into(),
            2 => r.content_hash = "different definitions".into(),
            3 => r.checkpoints[0].observations[0].state.life[0] += 1,
            4 => r.checkpoints[0].state_hash = "forged".into(),
            5 => r.checkpoints.clear(),
            6 => r.case.decisions[0].actor = Player::Two,
            7 => r.checkpoints[0].opening_prompt = None,
            _ => unreachable!(),
        }
        assert!(Replay::game(r, &defs).is_err(), "mutation {change}");
    }
    assert!(matches!(
        Replay::from_json("{", &defs),
        Err(Error::Parse(_))
    ));
    assert!(matches!(
        Replay::from_json(r#"{"schema":2,"case":{}}"#, &defs),
        Err(Error::Unsupported)
    ));
    let mut value = serde_json::to_value(&original).unwrap();
    value["unrecognized"] = true.into();
    assert!(Replay::from_json(&value.to_string(), &defs).is_err());
    value.as_object_mut().unwrap().remove("unrecognized");
    value["events"] = serde_json::json!([]);
    assert!(matches!(
        Replay::from_json(&value.to_string(), &defs),
        Err(Error::Unsupported)
    ));
}

#[test]
fn full_match_navigation_retains_scores_private_proposals_and_all_game_checkpoints() {
    let r = full_match();
    let defs = turn_scenario_definitions();
    let mut replay = Replay::game_match(r.clone(), &defs).unwrap();
    let game_records: Vec<_> = r
        .events
        .iter()
        .filter_map(|e| {
            if let Event::Game(g) = e {
                Some(g)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(replay.game_count(), r.result.games as usize);
    let index = replay.navigation();
    assert_eq!(replay.cursor(), 0);
    assert_eq!(index.games.len(), game_records.len());
    assert_eq!(
        index.decisions.len(),
        r.events.len() - game_records.len()
            + game_records
                .iter()
                .map(|g| g.case.decisions.len())
                .sum::<usize>()
    );
    assert!(
        index
            .decisions
            .windows(2)
            .all(|d| d[0].cursor < d[1].cursor)
    );
    for (number, &start) in index.games.iter().enumerate() {
        replay.seek_game(number as u32 + 1, 0).unwrap();
        assert_eq!(replay.cursor(), start);
    }
    assert!(!index.turns.is_empty());
    for first in &index.turns {
        replay.seek(first.cursor).unwrap();
        let turn = replay
            .game_observation(Player::One)
            .unwrap()
            .turn
            .as_ref()
            .unwrap();
        assert_eq!((turn.number, turn.active), (first.number, first.active));
    }
    let mut passes = 0;
    for marker in index.decisions {
        replay.seek(marker.cursor).unwrap();
        replay.set_perspective(marker.actor);
        match replay.frame().content {
            Content::Match(f) => {
                assert_eq!(marker.actor, f.next_decision.unwrap().actor);
                assert_eq!(marker.game, f.score.games + 1);
            }
            Content::Game(f) => {
                let choice = f.next_decision.unwrap();
                assert_eq!(choice.actor, marker.actor);
                let pass = matches!(choice.action, Some(mtg_core::game::Action::Pass));
                passes += usize::from(pass);
                assert_eq!(replay.visible_pass(marker.cursor), pass);
            }
        }
        replay.set_perspective(marker.actor.opponent());
        assert!(!replay.visible_pass(marker.cursor));
    }
    assert!(passes > 0);
    replay.set_perspective(Player::One);
    assert_eq!(
        replay.frame_count(),
        r.events.len()
            + 1
            + game_records
                .iter()
                .map(|g| g.checkpoints.len())
                .sum::<usize>()
    );
    for (n, game) in game_records.iter().enumerate() {
        for index in 0..game.checkpoints.len() {
            replay.seek_game(n as u32 + 1, index).unwrap();
            assert_game_views(&mut replay, game, index);
            let Content::Game(frame) = replay.frame().content else {
                unreachable!()
            };
            assert_eq!(frame.match_score.unwrap().games, n as u32);
        }
    }
    let (event, actor) = r
        .events
        .iter()
        .enumerate()
        .find_map(|(i, e)| match e {
            Event::Decision {
                actor,
                action: match_play::Action::Sideboard { .. },
            } => Some((i, *actor)),
            _ => None,
        })
        .unwrap();
    replay.seek(0).unwrap();
    while replay.frame().position
        != (Position::Match {
            applied_events: event,
        })
    {
        assert!(replay.step_forward());
    }
    let opponent_before = replay.match_observation(actor.opponent()).unwrap().clone();
    replay.set_perspective(actor.opponent());
    let Content::Match(frame) = replay.frame().content else {
        unreachable!()
    };
    assert!(frame.next_decision.unwrap().action.is_none());
    assert!(replay.step_forward());
    assert_eq!(
        replay.match_observation(actor.opponent()),
        Some(&opponent_before)
    );
    assert_eq!(
        replay.match_observation(actor).unwrap().own_main["Grizzly Bears"],
        4
    );
    let Content::Match(frame) = replay.frame().content else {
        unreachable!()
    };
    assert!(frame.previous_decision.unwrap().action.is_none());
    replay.set_inspection(true);
    assert!(matches!(
        replay.inspection(),
        Some(Inspection::Match {
            previous_decision: Some(_),
            ..
        })
    ));
    replay.seek(replay.frame_count() - 1).unwrap();
    let Content::Match(frame) = replay.frame().content else {
        unreachable!()
    };
    assert_eq!(frame.score, &r.result);
    assert!(frame.prompt.is_none());
    assert!(matches!(frame.phase, matches::Phase::Finished { .. }));
    assert!(!replay.step_forward());
    let mut corrupt = r.clone();
    corrupt.result.wins[0] += 1;
    assert!(Replay::game_match(corrupt, &defs).is_err());
}

#[test]
fn every_shared_scenario_navigates_with_exact_actor_views_and_prompts() {
    let families = [
        "rules",
        "combat",
        "counter",
        "fetch",
        "lands",
        "removal",
        "daze",
        "force",
        "surveil",
        "channeler",
        "heat",
        "bauble",
        "lessons",
        "cutter",
        "talent",
        "cantrips",
        "negation",
        "modals",
        "control",
        "price",
        "divided",
        "replicate",
        "karakas",
    ];
    let mut total = 0;
    for family in families {
        for entry in std::fs::read_dir(root().join("fixtures").join(family)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let case: Case = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            let defs = match case.flow {
                rules::Flow::DamageBoundary => mtg_cards::damage_scenario_definitions(),
                _ => turn_scenario_definitions(),
            };
            let record = rules::execute(&case, &defs).unwrap();
            let mut replay = Replay::game(record.clone(), &defs).unwrap();
            for checkpoint in 0..record.checkpoints.len() {
                replay.seek(checkpoint).unwrap();
                assert_game_views(&mut replay, &record, checkpoint);
            }
            total += 1;
        }
    }
    assert_eq!(total, 127);
}

#[test]
fn featured_registered_seventy_five_match_replays_through_the_presentation_interface() {
    let defs = turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    let record = matches::play_development(config, &defs).unwrap();
    let mut replay = Replay::from_json(&serde_json::to_string(&record).unwrap(), &defs).unwrap();
    let mut number = 0;
    for event in &record.events {
        if let Event::Game(game) = event {
            number += 1;
            for checkpoint in 0..game.checkpoints.len() {
                replay.seek_game(number, checkpoint).unwrap();
                assert_game_views(&mut replay, game, checkpoint);
            }
        }
    }
    assert!(number >= 2);
    replay.seek(replay.frame_count() - 1).unwrap();
    let Content::Match(frame) = replay.frame().content else {
        unreachable!()
    };
    assert_eq!(frame.score, &record.result);
}

#[test]
fn diagnostic_binary_verifies_before_output_and_requires_explicit_inspection() {
    let dir = std::env::temp_dir().join(format!("magic-desktop-replay-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("opening.json");
    std::fs::write(&path, serde_json::to_vec(&opening()).unwrap()).unwrap();
    for inspect in [false, true] {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_mtg-desktop"));
        command
            .arg(&path)
            .args(["--game", "1", "--checkpoint", "2", "--player", "two"]);
        if inspect {
            command.arg("--inspect");
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["verified"], true);
        assert_eq!(!report["inspection"].is_null(), inspect);
        assert!(report["frame"]["content"]["Game"]["prompt"].is_null());
    }
    std::fs::write(&path, r#"{"schema":21,"case":{}}"#).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mtg-desktop"))
        .arg(&path)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported recording"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn single_pass_parser_handles_game_match_errors_and_transparent_gzip() {
    use flate2::{Compression, write::GzEncoder};
    use mtg_desktop::replay::{
        load_development, load_development_file, load_development_reader, load_development_slice,
    };
    use std::io::Write;

    let defs = turn_scenario_definitions();
    let damage_record = scenario("fixtures/rules/testDamageOpponent.json");
    let opening_record = opening();
    let match_record = full_match();

    // 1. Both struct key order and alphabetical (serde_json::Value) key order load identically.
    let damage_json = serde_json::to_string(&damage_record).unwrap();
    let loaded_damage = load_development(&damage_json).unwrap();
    assert_eq!(loaded_damage.frame_count(), damage_record.checkpoints.len());

    let opening_alpha = serde_json::to_value(&opening_record).unwrap().to_string();
    let loaded_opening = load_development(&opening_alpha).unwrap();
    assert_eq!(
        loaded_opening.frame_count(),
        opening_record.checkpoints.len()
    );

    let match_json = serde_json::to_string(match_record).unwrap();
    let match_alpha = serde_json::to_value(match_record).unwrap().to_string();
    let loaded_match = load_development(&match_json).unwrap();
    let loaded_match_alpha = Replay::from_json(&match_alpha, &defs).unwrap();
    assert_eq!(loaded_match.game_count(), match_record.result.games as usize);
    assert_eq!(loaded_match.frame_count(), loaded_match_alpha.frame_count());

    // 2. Unsupported schemas, missing discriminators, and conflicting case+events.
    for unsupported in [
        r#"{"schema":2,"case":{}}"#,
        r#"{"schema":99,"events":[]}"#,
        r#"{"schema":1}"#,
        &format!(r#"{{"schema":{}}}"#, rules::SCHEMA_VERSION),
        r#"{"schema":1,"events":[],"case":{}}"#,
        &format!(
            r#"{{"schema":{},"events":[],"case":{{}}}}"#,
            rules::SCHEMA_VERSION
        ),
    ] {
        assert!(
            matches!(load_development(unsupported), Err(Error::Unsupported)),
            "expected Unsupported for {unsupported}"
        );
        assert!(
            matches!(Replay::from_json(unsupported, &defs), Err(Error::Unsupported)),
            "expected Unsupported for {unsupported}"
        );
    }

    // 3. Unknown fields and malformed JSON return Error::Parse.
    let mut bad_match = serde_json::to_value(match_record).unwrap();
    bad_match["extra_field"] = true.into();
    assert!(matches!(
        load_development(&bad_match.to_string()),
        Err(Error::Parse(_))
    ));
    for malformed in ["{", "[]", "null", r#"{"case":{}}"#] {
        assert!(
            matches!(load_development(malformed), Err(Error::Parse(_))),
            "expected Parse for {malformed}"
        );
    }

    // 4. Transparent gzip decompression via slice, reader, file, and CLI binary.
    let compress = |bytes: &[u8]| -> Vec<u8> {
        let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
        enc.write_all(bytes).unwrap();
        enc.finish().unwrap()
    };
    let opening_gz = compress(serde_json::to_vec(&opening_record).unwrap().as_slice());
    let match_gz = compress(match_json.as_bytes());
    assert_eq!(
        load_development_slice(&opening_gz).unwrap().frame_count(),
        opening_record.checkpoints.len()
    );
    assert_eq!(
        Replay::from_reader(opening_gz.as_slice(), &defs)
            .unwrap()
            .frame_count(),
        opening_record.checkpoints.len()
    );
    assert_eq!(
        load_development_reader(match_gz.as_slice())
            .unwrap()
            .frame_count(),
        loaded_match.frame_count()
    );

    // Corrupt gzip stream fails cleanly with Error::Parse.
    assert!(matches!(
        load_development_slice(&[0x1f, 0x8b, 0x08, 0x00, 0xff]),
        Err(Error::Parse(_))
    ));

    let dir = std::env::temp_dir().join(format!(
        "magic-desktop-replay-gz-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let gz_path = dir.join("match.json.gz");
    std::fs::write(&gz_path, &match_gz).unwrap();
    assert_eq!(
        load_development_file(&gz_path).unwrap().frame_count(),
        loaded_match.frame_count()
    );
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mtg-desktop"))
        .arg(&gz_path)
        .args(["--frame", "0"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["verified"], true);
    assert_eq!(report["games"], match_record.result.games);
    std::fs::remove_dir_all(dir).unwrap();
}
