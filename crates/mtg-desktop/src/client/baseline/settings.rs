use super::*;
use crate::ui::preferences::{Layout, Motion, Pane, Preferences, store};
use egui::Key;
use std::time::{Duration, Instant};

type Window = Harness<'static, ClientApp>;

fn open(dir: &std::path::Path) -> Window {
    let dir = dir.to_owned();
    let mut h = Harness::builder()
        .with_size([1440., 950.])
        .with_context_setup(move |ctx| {
            ui::configure(ctx);
            store::init(ctx, Some(dir));
        })
        .build_ui_state(
            |ui, a: &mut ClientApp| a.show(&mut viewport(ui)),
            ClientApp::default(),
        );
    h.run_steps(3);
    press(&mut h, "Settings");
    h
}
fn press(h: &mut Window, name: &str) {
    h.get_by_label(name).click_accesskit();
    h.run_steps(4);
    assert!(h.state().match_app().is_none() && !h.state().is_loading());
}
fn hold(h: &mut Window, key: Key) {
    for _ in 0..2 {
        h.key_down(key);
        h.run_steps(3);
    }
    h.key_up(key);
    h.run_steps(2);
}
fn save(h: &mut Window) {
    press(h, "Apply settings");
    let deadline = Instant::now() + Duration::from_secs(8);
    while h.query_by_label("Set up a match").is_none() {
        assert!(Instant::now() < deadline, "settings did not save");
        std::thread::sleep(Duration::from_millis(5));
        h.run_steps(2);
    }
}
fn capture(h: &mut Window, name: &str) {
    if let Some(dir) = std::env::var_os("MAGIC_UI_TEST_OUTPUT") {
        h.render()
            .unwrap()
            .save(PathBuf::from(dir).join(format!("settings-{name}.png")))
            .unwrap();
    }
}

#[test]
fn rearrange_undo_preview_and_reopen_separate_live_and_replay_settings() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = open(dir.path());
    press(&mut h, "Large text");
    press(&mut h, "Reduced");
    capture(&mut h, "display");
    press(&mut h, "Arrange");
    press(&mut h, "Move Hand");
    h.key_press(Key::ArrowUp);
    h.run_steps(4);
    h.get_by_label("Destination 1 of 2 · Top");
    capture(&mut h, "moving");
    h.key_press(Key::Escape);
    h.run_steps(4);
    press(&mut h, "Move Hand");
    h.get_by_label("Destination 2 of 2 · Bottom");
    press(&mut h, "Top · Battlefield");
    press(&mut h, "Place here");
    press(&mut h, "Undo");
    press(&mut h, "Move Hand");
    h.get_by_label("Destination 2 of 2 · Bottom");
    press(&mut h, "Put back");
    press(&mut h, "Move Hand");
    h.get_by_label("Bottom · Hand").focus();
    h.run_steps(3);
    hold(&mut h, Key::ArrowDown);
    assert!(h.get_by_label("Top · Battlefield").is_focused());
    press(&mut h, "Place here");
    h.get_by_role_and_label(Role::Slider, "Log height")
        .set_value_accesskit(22.);
    h.run_steps(4);
    capture(&mut h, "arranged");
    press(&mut h, "Replay layout");
    press(&mut h, "Display");
    press(&mut h, "Compact");
    press(&mut h, "Live layout");
    press(&mut h, "Preview table");
    h.get_by_label("You have priority");
    assert!(
        h.get_by_label("YOUR HAND").rect().top()
            < h.get_by_label_contains("River Scout").rect().top()
    );
    capture(&mut h, "top-hand");
    h.set_size(egui::vec2(800., 600.));
    h.run_steps(6);
    press(&mut h, "Two choices");
    for key in [Key::Num2, Key::Num3, Key::Num1] {
        h.key_press(key);
        h.run_steps(3);
    }
    h.get_by_label("2 of 2 chosen");
    capture(&mut h, "compact");
    press(&mut h, "Keyboard help");
    h.key_press(Key::Num2);
    h.run_steps(4);
    h.key_press(Key::Escape);
    h.run_steps(5);
    h.get_by_label("2 of 2 chosen");
    h.set_size(egui::vec2(1440., 950.));
    h.run_steps(4);
    h.get_by_label("2 of 2 chosen");
    assert!(h.query_by_label("Pass priority").is_none());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(Preferences::applied(&h.ctx), Preferences::default());
    press(&mut h, "Edit settings");
    save(&mut h);
    drop(h);
    let mut reopened = open(dir.path());
    let saved = Preferences::applied(&reopened.ctx);
    assert_eq!(saved.replay, Layout::compact());
    assert_eq!(saved.live.rows, [Pane::Hand, Pane::Battlefield]);
    assert_eq!(saved.live.log_height, 22);
    assert_eq!(saved.live.decision_text, 150);
    assert_eq!(saved.motion, Motion::Reduced);
    assert_eq!(reopened.ctx.style_of(egui::Theme::Dark).animation_time, 0.);
    press(&mut reopened, "Reset layout");
    press(&mut reopened, "Cancel");
    assert_eq!(Preferences::applied(&reopened.ctx), saved);
    assert_eq!(Preferences::applied(&open(dir.path()).ctx), saved);
}

#[test]
fn invalid_transfer_and_conflicting_shortcuts_leave_the_last_draft_intact() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = open(dir.path());
    press(&mut h, "Compact");
    press(&mut h, "Import / export");
    h.get_by_label("Settings text").focus();
    h.run_steps(3);
    h.get_by_label("Settings text").type_text("{");
    h.key_press(Key::D);
    h.key_press(Key::Num1);
    h.key_press(Key::ArrowLeft);
    h.run_steps(3);
    assert!(h.get_by_label("Settings text").is_focused());
    hold(&mut h, Key::Escape);
    press(&mut h, "Import settings");
    h.get_by_label_contains("Import rejected.");
    press(&mut h, "Export settings");
    let text = h.get_by_label("Settings text").value().unwrap();
    assert_eq!(
        Preferences::decode(text.as_bytes()).unwrap().live,
        Layout::compact()
    );
    for name in [
        "Twin Currents",
        "River Scout",
        "Island",
        "own_hand",
        "object_id",
        "recording",
    ] {
        assert!(!text.contains(name));
    }
    press(&mut h, "Shortcuts");
    h.get_by_role_and_label(Role::ComboBox, "Zones panel")
        .click();
    h.run_steps(4);
    h.get_by_label("D").click_accesskit();
    h.run_steps(4);
    h.get_by_label_contains("Shortcut conflict.");
    assert!(
        h.get_by_label("Apply settings")
            .accesskit_node()
            .is_disabled()
    );
    capture(&mut h, "conflict");
    press(&mut h, "Cancel");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn imported_letters_respect_the_recording_field_and_both_board_modes() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = open(dir.path());
    let mut draft = Preferences::default();
    (draft.zones, draft.log, draft.decisions) = ('V', 'G', 'X');
    draft.replay.swap(Pane::Hand, 0);
    draft.replay.swap(Pane::Players, 2);
    press(&mut h, "Import / export");
    h.get_by_label("Settings text").focus();
    h.run_steps(3);
    h.get_by_label("Settings text")
        .type_text(&serde_json::to_string(&draft).unwrap());
    h.run_steps(3);
    press(&mut h, "Import settings");
    h.get_by_label_contains("Imported into the draft");
    save(&mut h);
    assert_eq!(Preferences::applied(&h.ctx), draft);
    let sample = frames::update(Case::Priority, Player::One);
    let (tx, rx) = mpsc::channel();
    h.state_mut().active = Some(PlayApp::baseline(sample, Player::One, tx));
    h.run_steps(4);
    h.key_press(Key::Z);
    h.run_steps(3);
    assert!(h.query_by_label("Return to battlefield").is_none());
    h.key_press(Key::V);
    h.run_steps(3);
    h.get_by_label("Return to battlefield");
    h.key_press(Key::Escape);
    h.run_steps(4);
    assert!(h.query_by_label("Return to battlefield").is_none());
    assert!(rx.try_recv().is_err());

    let case: mtg_replay::rules::Case = serde_json::from_str(include_str!(
        "../../../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    let defs = mtg_cards::turn_scenario_definitions();
    let replay =
        crate::replay::Replay::game(mtg_replay::rules::execute(&case, &defs).unwrap(), &defs)
            .unwrap();
    let root = dir.path().to_owned();
    let mut viewer = Harness::builder()
        .with_size([1440., 950.])
        .with_context_setup(move |ctx| {
            ui::configure(ctx);
            store::init(ctx, Some(root));
        })
        .build_ui_state(
            |ui, a: &mut ui::ReplayApp| a.show(&mut viewport(ui)),
            ui::ReplayApp::from_replay(replay, "Remapped shortcuts"),
        );
    viewer.run_steps(4);
    assert!(
        viewer.get_by_label("YOUR HAND").rect().left()
            < viewer.get_by_label("Decision prompt").rect().left()
    );
    viewer.get_by_label("Recording").focus();
    viewer.run_steps(3);
    for key in [Key::ArrowRight, Key::X, Key::V, Key::G] {
        viewer.key_press(key);
        viewer.run_steps(3);
    }
    assert!(viewer.get_by_label("Recording").is_focused());
    assert_eq!(viewer.state().replay().unwrap().cursor(), 0);
    assert!(viewer.query_by_label("Decision list").is_none());
    assert!(viewer.query_by_label("Return to battlefield").is_none());
    viewer.key_press(Key::Escape);
    viewer.run_steps(4);
    viewer.key_press(Key::D);
    viewer.run_steps(3);
    assert!(viewer.query_by_label("Decision list").is_none());
    viewer.key_press(Key::X);
    viewer.run_steps(3);
    viewer.get_by_label("Decision list");
    assert_eq!(viewer.state().replay().unwrap().cursor(), 0);
}

#[test]
fn phase_stops_preserve_each_turn_and_load_older_settings_without_arming() {
    use mtg_core::game::Step;
    let dir = tempfile::tempdir().unwrap();
    let mut h = open(dir.path());
    let old = serde_json::to_value(Preferences::default()).unwrap();
    assert!(old.get("stops").is_none());
    assert_eq!(
        Preferences::decode(&serde_json::to_vec(&old).unwrap()).unwrap(),
        Preferences::default()
    );
    press(&mut h, "Phase stops");
    press(&mut h, "Stop at every step");
    press(&mut h, "Clear stops");
    press(&mut h, "Your turn · Upkeep");
    press(&mut h, "Opponent’s turn · End step");
    capture(&mut h, "phase-stops");
    press(&mut h, "Import / export");
    press(&mut h, "Export settings");
    let text = h.get_by_label("Settings text").value().unwrap();
    let next = Preferences::decode(text.as_bytes()).unwrap();
    assert!(next.stops.blocks(true, Step::Upkeep) && next.stops.blocks(false, Step::End));
    assert!(!next.stops.blocks(false, Step::Upkeep) && !next.stops.blocks(true, Step::End));
    let mut incomplete: serde_json::Value = serde_json::from_str(&text).unwrap();
    incomplete["stops"]["own"].as_array_mut().unwrap().pop();
    assert!(Preferences::decode(&serde_json::to_vec(&incomplete).unwrap()).is_err());
    save(&mut h);
    let mut again = open(dir.path());
    assert_eq!(Preferences::applied(&again.ctx), next);
    press(&mut again, "Phase stops");
    press(&mut again, "Clear stops");
    press(&mut again, "Cancel");
    assert_eq!(Preferences::applied(&again.ctx), next);
}
