#![cfg(feature = "gui-tests")]
use eframe::egui::{self, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use mtg_core::{Player, Zone};
use mtg_desktop::{
    replay::Replay,
    ui::{ReplayApp, configure},
};
use mtg_replay::rules::{self, Case, Recording};
use std::{
    path::PathBuf,
    sync::OnceLock,
    time::{Duration, Instant},
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn opening() -> Replay {
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    Replay::game(rules::execute(&case, &defs).unwrap(), &defs).unwrap()
}
fn board_record() -> &'static Recording {
    static RECORD: OnceLock<Recording> = OnceLock::new();
    RECORD.get_or_init(|| {
        let case: Case = serde_json::from_str(include_str!(
            "../../../fixtures/self-play/featured-izzet-mirror.json"
        ))
        .unwrap();
        mtg_runner::self_play_seeded(
            case,
            &mtg_cards::turn_scenario_definitions(),
            1,
            10000,
            10000,
        )
        .unwrap()
    })
}
fn harness(replay: Replay, size: [f32; 2]) -> Harness<'static, ReplayApp> {
    Harness::builder()
        .with_size(size)
        .with_context_setup(configure)
        .build_ui_state(
            |ui, app: &mut ReplayApp| app.show(ui),
            ReplayApp::from_replay(replay, "Featured Legacy replay"),
        )
}
fn capture(h: &mut Harness<'_, ReplayApp>, name: &str) {
    let dir = std::env::var_os("MAGIC_GUI_ARTIFACTS")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                root().join(path)
            }
        })
        .unwrap_or_else(|| std::env::temp_dir().join(format!("magic-gui-{}", std::process::id())));
    std::fs::create_dir_all(&dir).unwrap();
    h.render()
        .unwrap()
        .save(dir.join(format!("{name}.png")))
        .unwrap();
}

#[test]
fn public_revealed_hand_is_visible_without_inspection_and_closes_after_resolution() {
    let defs = mtg_cards::turn_scenario_definitions();
    for (source, viewer) in [
        (
            include_str!("../../../fixtures/thoughtseize/seizeOpponent.json"),
            Player::One,
        ),
        (
            include_str!("../../../fixtures/thoughtseize/seizeSelf.json"),
            Player::Two,
        ),
    ] {
        let case: Case = serde_json::from_str(source).unwrap();
        let mut replay = Replay::game(rules::execute(&case, &defs).unwrap(), &defs).unwrap();
        replay.seek_game(1, 4).unwrap();
        let mut h = harness(replay, [1440.0, 960.0]);
        h.run();
        if viewer == Player::Two {
            h.get_by_role_and_label(Role::Button, "Player 2").click();
            h.run();
        }
        assert!(h.state().replay().unwrap().inspection().is_none());
        assert!(h.query_by_label("OPPONENT HAND · REVEALED").is_some());
        assert!(h.query_by_role_and_label(Role::Button, "Island").is_some());
        let before = h
            .state()
            .replay()
            .unwrap()
            .game_observation(viewer)
            .unwrap()
            .clone();
        h.get_by_label("Private inspection").click();
        h.run();
        assert_eq!(
            h.state().replay().unwrap().game_observation(viewer),
            Some(&before)
        );
        h.get_by_label("Private inspection").click();
        h.run();
        h.get_by_label("Next").click();
        h.run();
        assert!(h.query_by_label("OPPONENT HAND · REVEALED").is_none());
        assert!(h.query_by_role_and_label(Role::Button, "Island").is_none());
    }
}

#[test]
fn controls_step_replay_and_inspector_does_not_leak_into_the_player_view() {
    let mut replay = opening();
    replay.set_perspective(Player::Two);
    replay.set_inspection(true);
    let mut h = harness(replay, [1440.0, 960.0]);
    h.run();
    assert_eq!(h.state().replay().unwrap().frame().perspective, Player::One);
    assert!(h.state().replay().unwrap().inspection().is_none());
    let before = h
        .state()
        .replay()
        .unwrap()
        .game_observation(Player::One)
        .unwrap()
        .clone();
    assert_eq!(h.query_all_by_label_contains("Forest").count(), 0);
    capture(&mut h, "opening");
    h.get_by_label("Private inspection").click();
    h.run();
    assert!(h.query_all_by_label_contains("Forest").count() > 0);
    assert_eq!(
        h.state().replay().unwrap().game_observation(Player::One),
        Some(&before)
    );
    capture(&mut h, "private-hands");
    h.query_all_by_role_and_label(Role::Button, "Forest")
        .next()
        .unwrap()
        .click();
    h.run();
    assert!(h.query_by_label("Owner: Player 2").is_some());
    h.get_by_label("Private inspection").click();
    h.run();
    assert_eq!(h.query_all_by_label_contains("Forest").count(), 0);
    h.get_by_label("Next").click();
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 1);
    h.get_by_label("Next").focus();
    h.run();
    h.key_press(egui::Key::Space);
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 2);
    assert!(h.query_by_label("Pause").is_none());
    h.get_by_label("Previous").click();
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 1);
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 2);
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 1);
    h.get_by_label("Timeline").set_value_accesskit(3.0);
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 3);
    h.get_by_label("Timeline").set_value_accesskit(1.0);
    h.run();
    h.get_by_label("Recording").click();
    h.key_press(egui::Key::Home);
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 1);
    h.get_by_label("Previous").click();
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 0);
    h.get_by_label("Last").click();
    h.run();
    assert!(h.state().replay().unwrap().frame().at_end);
    h.get_by_label("First").click();
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), 0);
    h.get_by_role_and_label(Role::Button, "Player 2").click();
    h.run();
    assert_eq!(h.state().replay().unwrap().frame().perspective, Player::Two);
    assert_eq!(h.query_all_by_label_contains("Mountain").count(), 0);
}

#[test]
fn featured_board_stack_card_details_and_narrow_layout_render() {
    let record = board_record();
    let index = record
        .checkpoints
        .iter()
        .position(|c| {
            let v = &c.observations[0];
            v.state
                .public_objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield)
                .count()
                >= 5
                && !v.stack.is_empty()
                && !v.creatures.is_empty()
                && v.state.own_hand.len() >= 2
        })
        .unwrap();
    let mut replay = Replay::game(record.clone(), &mtg_cards::turn_scenario_definitions()).unwrap();
    replay.seek(index).unwrap();
    let mut h = harness(replay, [1440.0, 960.0]);
    h.run();
    assert!(h.query_by_label_contains("Stack ·").is_some());
    assert_eq!(h.query_all_by_label_contains("Mountain\nLevel").count(), 0);
    capture(&mut h, "board-wide");
    h.set_size(egui::vec2(1100.0, 800.0));
    h.run();
    assert_eq!(h.query_all_by_label_contains("Stack ·").count(), 1);
    h.get_by_label_contains("Player 1 graveyard (").click();
    h.run();
    assert!(h.query_by_label("Player 1 · Graveyard").is_some());
    h.set_size(egui::vec2(860.0, 800.0));
    h.run();
    h.get_by_label_contains("Player 2 graveyard (").click();
    h.run();
    capture(&mut h, "board-narrow");
    h.get_by_label("Next").click();
    h.run();
    assert_eq!(h.state().replay().unwrap().cursor(), index + 1);
    let mut compact = Harness::builder()
        .with_size([800., 600.])
        .with_context_setup(|ctx| {
            configure(ctx);
            ctx.global_style_mut(|s| {
                for font in s.text_styles.values_mut() {
                    font.size *= 1.5;
                }
            });
        })
        .build_ui_state(
            |ui, a: &mut ReplayApp| a.show(ui),
            ReplayApp::from_replay(
                Replay::game(record.clone(), &mtg_cards::turn_scenario_definitions()).unwrap(),
                "Large replay",
            ),
        );
    compact
        .get_by_label("Timeline")
        .set_value_accesskit(index as f64);
    compact.run_steps(5);
    let before = compact.get_by_label("Recorded answer").rect().top();
    compact.get_by_label("Next");
    compact.get_by_label("YOUR HAND");
    assert!(compact.query_by_label("Pass priority").is_none());
    capture(&mut compact, "board-compact-large");
    compact.key_press(egui::Key::PageDown);
    compact.run_steps(5);
    assert!(compact.get_by_label("Recorded answer").rect().top() < before);
    assert_eq!(compact.state().replay().unwrap().cursor(), index);
    compact.key_press(egui::Key::PageUp);
    compact.run_steps(5);
    assert_eq!(compact.get_by_label("Recorded answer").rect().top(), before);
    compact.get_by_label("Phases").click_accesskit();
    compact.run_steps(5);
    compact.key_press(egui::Key::PageDown);
    compact.run_steps(5);
    compact.get_by_label("Return to battlefield");
    assert!(compact.get_by_label("Recorded answer").rect().top() < before);
    compact.key_press(egui::Key::Escape);
    compact.run_steps(5);
    assert_eq!(compact.state().replay().unwrap().cursor(), index);
}

#[test]
fn match_setup_and_invalid_load_keep_verified_state_readable() {
    let defs = mtg_cards::turn_scenario_definitions();
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let record = mtg_runner::matches::play_development(config, &defs).unwrap();
    let mut replay = Replay::game_match(record, &defs).unwrap();
    let mut private = vec![];
    while replay.step_forward() {
        if let mtg_desktop::replay::Content::Match(m) = replay.frame().content
            && matches!(m.phase, mtg_runner::matches::Phase::Sideboarding { .. })
        {
            private.push(replay.cursor());
        }
    }
    assert!(private.len() >= 2);
    let index = replay.navigation();
    replay.seek(0).unwrap();
    let mut h = harness(replay, [1100.0, 800.0]);
    h.run();
    assert!(
        h.query_by_label("Player 1 chooses who plays first")
            .is_some()
    );
    capture(&mut h, "match-setup");
    h.get_by_label("Private inspection").click();
    h.run();
    for cursor in private {
        h.get_by_label("Timeline")
            .set_value_accesskit(cursor as f64);
        h.run();
        for player in ["Player 2", "Player 1"] {
            h.get_by_role_and_label(Role::Button, player).click();
            h.run();
            assert_eq!(h.state().replay().unwrap().cursor(), cursor);
            h.get_by_label("Decks stay private until sideboarding is complete.");
            assert!(h.query_by_label_contains("Main deck ·").is_none());
            assert!(h.query_by_label_contains("Grizzly Bears").is_none());
            assert!(h.query_by_label_contains("opponent's deck").is_none());
        }
    }
    capture(&mut h, "sealed-partitions");
    h.get_by_label("Private inspection").click();
    h.run();
    h.get_by_label("First").click();
    h.run();
    h.get_by_label("Jump to a game").click();
    h.run();
    h.get_by_label("Game 2").click();
    h.run();
    assert!(matches!(
        h.state().replay().unwrap().frame().position,
        mtg_desktop::replay::Position::Game {
            number: 2,
            checkpoint: 0
        }
    ));
    h.get_by_label("First").click();
    h.run();
    for (key, game) in [
        (egui::Key::CloseBracket, 0),
        (egui::Key::CloseBracket, 1),
        (egui::Key::OpenBracket, 0),
    ] {
        h.key_press(key);
        h.run_steps(3);
        assert_eq!(h.state().replay().unwrap().cursor(), index.games[game]);
    }
    h.key_press(egui::Key::D);
    h.run_steps(3);
    h.get_by_label("Player 1 decisions").click();
    h.run_steps(3);
    h.get_by_label("Hide visible passes").click();
    h.run_steps(3);
    let at = h.state().replay().unwrap().cursor();
    let included: Vec<_> = index
        .decisions
        .iter()
        .filter(|d| d.actor == Player::One && !h.state().replay().unwrap().visible_pass(d.cursor))
        .map(|d| d.cursor)
        .collect();
    h.get_by_label_contains(&format!("{} decisions · Page", included.len()));
    let next = included.partition_point(|&c| c <= at);
    for (key, target) in [
        (egui::Key::ArrowRight, included[next]),
        (egui::Key::ArrowLeft, included[next - 1]),
    ] {
        h.key_press_modifiers(egui::Modifiers::SHIFT, key);
        h.run_steps(3);
        assert_eq!(h.state().replay().unwrap().cursor(), target);
    }
    capture(&mut h, "decisions-filtered");
    let t = &index.turns[0];
    h.get_by_label("Jump to turn").click();
    h.run_steps(3);
    h.get_by_label(&format!(
        "Game {} · Turn {} · Player {}",
        t.game,
        t.number,
        t.active.index() + 1
    ))
    .click();
    h.run_steps(3);
    assert_eq!(h.state().replay().unwrap().cursor(), t.cursor);
    assert!(h.query_by_label("Decision list").is_none());
    h.key_press(egui::Key::D);
    h.run_steps(3);
    h.get_by_label("Decision list");
    h.get_by_label("Play").click();
    h.run_steps(3);
    assert!(h.query_by_label("Decision list").is_none());
    h.get_by_label("Pause").click();
    h.run_steps(3);
    h.get_by_label("First").click();
    h.run();
    let ctx = egui::Context::default();
    h.state_mut()
        .open_path("/this-path-does-not-exist/magic.json".into(), &ctx);
    let deadline = Instant::now() + Duration::from_secs(10);
    while h.state().is_loading() {
        assert!(Instant::now() < deadline);
        h.run_steps(1);
        std::thread::sleep(Duration::from_millis(10));
    }
    h.run();
    assert!(h.state().error().unwrap().contains("Cannot open recording"));
    assert_eq!(h.state().replay().unwrap().cursor(), 0);
    capture(&mut h, "load-error");
}

#[test]
fn recording_path_loads_asynchronously_and_rejects_incompatible_files() {
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    let record = rules::execute(&case, &mtg_cards::turn_scenario_definitions()).unwrap();
    let path = std::env::temp_dir().join(format!("magic-gui-load-{}.json", std::process::id()));
    std::fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
    let mut h = Harness::builder()
        .with_size([1100.0, 800.0])
        .with_context_setup(configure)
        .build_ui_state(|ui, app: &mut ReplayApp| app.show(ui), ReplayApp::default());
    h.run();
    capture(&mut h, "empty");
    h.get_by_label("Recording").click();
    h.get_by_label("Recording")
        .type_text(path.to_str().unwrap());
    h.run();
    h.get_by_label("Open recording").click();
    h.run_steps(2);
    let wait = |h: &mut Harness<'_, ReplayApp>| {
        let deadline = Instant::now() + Duration::from_secs(20);
        while h.state().is_loading() {
            assert!(Instant::now() < deadline);
            h.run_steps(1);
            std::thread::sleep(Duration::from_millis(10));
        }
        h.run();
    };
    wait(&mut h);
    assert!(h.state().error().is_none());
    assert_eq!(
        h.state().replay().unwrap().frame_count(),
        record.checkpoints.len()
    );
    std::fs::write(&path, r#"{"schema":21,"case":{}}"#).unwrap();
    h.get_by_label("Open recording").click();
    h.run_steps(2);
    wait(&mut h);
    assert!(h.state().error().unwrap().contains("unsupported recording"));
    assert_eq!(
        h.state().replay().unwrap().frame_count(),
        record.checkpoints.len()
    );
    capture(&mut h, "incompatible");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn log_follows_perspective_and_never_looks_past_a_rewind() {
    let case: Case =
        serde_json::from_str(include_str!("../../../fixtures/delver/replay.json")).unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    let mut replay = Replay::game(rules::execute(&case, &defs).unwrap(), &defs).unwrap();
    replay.seek(4).unwrap();
    let mut h = harness(replay, [1100., 800.]);
    h.run_steps(3);
    for seat in ["Player 1", "Player 2"] {
        h.get_by_role_and_label(Role::Button, seat)
            .click_accesskit();
        h.run_steps(3);
        h.get_by_label("Log").click_accesskit();
        h.run_steps(3);
        h.get_by_label(&format!("Game 1 · {seat} · Newest first"));
        h.get_by_label("Revealed · Preordain");
        h.get_by_label("Search log").focus();
        h.run_steps(2);
        h.get_by_label("Search log").type_text("preordain");
        h.run_steps(2);
        for key in [egui::Key::ArrowLeft, egui::Key::Home] {
            h.key_press(key);
            h.run_steps(2);
            assert_eq!(h.state().replay().unwrap().cursor(), 4);
        }
        h.get_by_label("Previous").click_accesskit();
        h.run_steps(3);
        assert_eq!(h.state().replay().unwrap().cursor(), 3);
        h.get_by_label("Log").click_accesskit();
        h.run_steps(3);
        assert!(h.query_by_label_contains("Preordain").is_none());
        assert!(h.query_by_label_contains("Checkpoint 4").is_none());
        h.get_by_label("Reveals").click_accesskit();
        h.run_steps(3);
        h.get_by_label("No visible changes match these filters.");
        h.get_by_label("Next").click_accesskit();
        h.run_steps(3);
        assert_eq!(h.state().replay().unwrap().cursor(), 4);
    }
}
