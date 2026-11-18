//! Authored Siege replay/transport/form contract. Native execution requires BUILD.
#[path = "../../mtg-runner/tests/common/m03b.rs"]
mod fixture;
use fixture::{A, B};
use mtg_core::game::*;
use mtg_desktop::replay::{Content, GamePrompt, Replay};
use mtg_runner::session::{Prompt, Query};

#[test]
fn siege_replay_exposes_typed_actor_prompt_and_preserves_export() {
    let defs = fixture::definitions();
    for tax in [false, true] {
        let (mut game, mut case) = fixture::pending(&defs, tax);
        let choice_index = case.decisions.len();
        fixture::apply(
            &mut game,
            &mut case,
            Action::ResolveSiege {
                cast: false,
                payment: [0; 6],
            },
        );
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        let bytes = serde_json::to_string(&record).unwrap();
        let mut replay = Replay::from_json(&bytes, &defs).unwrap();
        replay.seek_game(1, choice_index).unwrap();
        replay.set_perspective(A);
        let Content::Game(frame) = replay.frame().content else {
            panic!("game frame")
        };
        assert!(matches!(frame.prompt, Some(GamePrompt::SiegeCast(_))));
        replay.set_perspective(B);
        let ordinary = serde_json::to_vec(&replay.frame()).unwrap();
        let Content::Game(frame) = replay.frame().content else {
            panic!("game frame")
        };
        assert!(frame.prompt.is_none());
        assert!(frame.next_decision.unwrap().action.is_none());
        replay.set_inspection(true);
        assert_eq!(ordinary, serde_json::to_vec(&replay.frame()).unwrap());
        // Presentation and worker use serde for the owned prompt/query; the
        // recorded checkpoint uses the engine type, without reinterpretation.
        let p = record.checkpoints[choice_index]
            .siege_cast_prompt
            .clone()
            .unwrap();
        let prompt = Prompt::SiegeCast(p.clone());
        assert_eq!(
            serde_json::from_str::<Prompt>(&serde_json::to_string(&prompt).unwrap()).unwrap(),
            prompt
        );
        assert_eq!(
            serde_json::from_str::<Query>(&serde_json::to_string(&Query::SiegeCast).unwrap())
                .unwrap(),
            Query::SiegeCast
        );
        assert_eq!(GamePrompt::SiegeCast(&p).actor(), A);
        assert_eq!(
            record.checkpoints[choice_index].observations[0].siege_cast,
            record.checkpoints[choice_index].observations[1].siege_cast
        );
        assert_eq!(serde_json::to_string(&record).unwrap(), bytes);
    }
}

#[cfg(feature = "gui-tests")]
#[test]
fn siege_human_form_submits_free_cast_and_decline_or_announces_paid_cast() {
    use eframe::egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::Queryable};
    use mtg_desktop::decisions::{Form, Intent};
    use mtg_runner::session::{Control, Frame, Response, Session, Status};
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let mut defs = mtg_cards::turn_scenario_definitions();
    let mut authored = fixture::definitions();
    authored.remove("Mountain");
    defs.extend_disjoint(&authored).unwrap();
    for (tax, label, expected_cast) in [
        (false, "Cast transformed", Some(true)),
        (true, "Cast transformed", None),
        (false, "Decline transformed cast", Some(false)),
        (true, "Decline transformed cast", Some(false)),
    ] {
        let (mut game, _) = fixture::pending(&defs, tax);
        let config = serde_json::from_str(include_str!(
            "../../../fixtures/matches/forest-creatures.json"
        ))
        .unwrap();
        let session = Session::development(config, &defs, [Control::Human; 2]).unwrap();
        let prompt = Prompt::SiegeCast(game.siege_cast_prompt(A).unwrap().unwrap());
        let frame = Frame {
            revision: 1,
            status: Status::Decision {
                actor: A,
                control: Control::Human,
            },
            match_view: session.observe(A).unwrap().match_view,
            game: Some(game.observe(A)),
            prompt: Some(prompt.clone()),
        };
        let mut form = Form::default();
        let mut h = Harness::builder()
            .with_size([700.0, 1100.0])
            .with_context_setup(mtg_desktop::ui::configure)
            .build_ui_state(
                move |ui, output: &mut Option<Intent>| {
                    if let Some(intent) = form.show(ui, &frame, &prompt) {
                        *output = Some(intent);
                    }
                },
                None,
            );
        h.run();
        h.get_by_role_and_label(Role::Button, label)
            .click_accesskit();
        h.run();
        match (expected_cast, h.state()) {
            (Some(cast), Some(Intent::Submit(Response::Game(action)))) => {
                assert_eq!(
                    *action,
                    Action::ResolveSiege {
                        cast,
                        payment: [0; 6]
                    }
                );
                game.act(A, action).unwrap();
            }
            (None, Some(Intent::Query(Query::ManaPayment { action, abilities }))) => {
                assert_eq!(
                    **action,
                    Action::ResolveSiege {
                        cast: true,
                        payment: [0; 6]
                    }
                );
                assert!(abilities.is_empty());
                let before = game.snapshot().clone();
                let draft = game.mana_payment_prompt(A, action, abilities).unwrap();
                assert!(!draft.cost.is_zero());
                assert_eq!(game.snapshot(), &before);
            }
            _ => panic!("unexpected Siege form response"),
        }
    }
}

#[path = "../../mtg-runner/tests/common/m03b_lifecycle.rs"]
mod lifecycle;
#[test]
fn source_death_and_reentry_lifecycle_loads_actual_desktop_replay_for_both_observers() {
    let mut defs = fixture::definitions();
    defs.insert(
        "bounce".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::ReturnNonlandPermanentAndDrawIfControlled,
        },
    );
    for transformed in [false, true] {
        let record = lifecycle::reentry_record(transformed);
        check_lifecycle_replay(&record, &defs);
    }
    let Definition::Siege { cost, .. } = defs.get_mut("siege").unwrap() else {
        unreachable!()
    };
    cost.required[3] = 1;
    defs.insert(
        "destroy-red".into(),
        Definition::Instant {
            cost: ManaCost::default(),
            effect: Effect::DestroyIfColor { color: Color::Red },
        },
    );
    check_lifecycle_replay(&lifecycle::destroyed_record(), &defs);
}
fn check_lifecycle_replay(record: &mtg_replay::rules::Recording, defs: &Definitions) {
    let mut replay = Replay::from_json(&serde_json::to_string(record).unwrap(), defs).unwrap();
    for (i, checkpoint) in record.checkpoints.iter().enumerate() {
        replay.seek_game(1, i).unwrap();
        for perspective in [A, B] {
            replay.set_perspective(perspective);
            let ordinary = serde_json::to_vec(&replay.frame()).unwrap();
            let Content::Game(frame) = replay.frame().content else {
                panic!("game frame")
            };
            assert_eq!(
                frame.observation,
                &checkpoint.observations[perspective.index()]
            );
            if let Some(prompt) = &checkpoint.siege_cast_prompt {
                assert_eq!(
                    matches!(frame.prompt, Some(GamePrompt::SiegeCast(_))),
                    prompt.actor == perspective
                );
            }
            replay.set_inspection(true);
            assert_eq!(ordinary, serde_json::to_vec(&replay.frame()).unwrap());
            replay.set_inspection(false);
        }
    }
}

#[test]
fn desktop_replay_reads_transformed_mana_value_for_both_seats() {
    let mut defs = fixture::definitions();
    let Definition::Siege { cost, .. } = defs.get_mut("siege").unwrap() else {
        unreachable!()
    };
    cost.generic = 5;
    let (mut game, mut case) = fixture::pending(&defs, false);
    fixture::apply(
        &mut game,
        &mut case,
        Action::ResolveSiege {
            cast: true,
            payment: [0; 6],
        },
    );
    let stack_checkpoint = case.decisions.len();
    let spell = game.observe(A).stack[0].object;
    fixture::apply(&mut game, &mut case, Action::Pass);
    fixture::apply(&mut game, &mut case, Action::Pass);
    let permanent_checkpoint = case.decisions.len();
    let permanent = *game.observe(A).transformed_fronts.keys().next().unwrap();
    assert_ne!(permanent, spell);

    let recording = mtg_replay::rules::execute(&case, &defs).unwrap();
    let mut replay = Replay::from_json(&serde_json::to_string(&recording).unwrap(), &defs).unwrap();
    for (checkpoint, id) in [(stack_checkpoint, spell), (permanent_checkpoint, permanent)] {
        replay.seek_game(1, checkpoint).unwrap();
        for viewer in [A, B] {
            replay.set_perspective(viewer);
            let Content::Game(frame) = replay.frame().content else {
                panic!("game frame")
            };
            assert_eq!(frame.observation.state.actor, viewer);
            assert_eq!(frame.observation.mana_values[&id], 5);
            assert_eq!(frame.observation.transformed_fronts[&id], "siege");
            assert_eq!(frame.observation.characteristics[&id].name, "back");
        }
    }
}
