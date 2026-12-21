#![cfg(feature = "gui-tests")]
use eframe::egui::{self, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use mtg_desktop::{client::ClientApp, live::State, ui::configure};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

fn harness() -> Harness<'static, ClientApp> {
    Harness::builder()
        .with_size([1100.0, 960.0])
        .with_context_setup(configure)
        .build_ui_state(|ui, app: &mut ClientApp| app.show(ui), ClientApp::default())
}
fn click(h: &mut Harness<'_, ClientApp>, label: &str) {
    h.get_by_label(label).click_accesskit();
    h.run_steps(2);
}
fn text(h: &mut Harness<'_, ClientApp>, label: &str, value: &str) {
    h.get_by_label(label).focus();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_label(label).type_text(value);
    h.run_steps(2);
}
fn wait(h: &mut Harness<'_, ClientApp>, ready: impl Fn(&ClientApp) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        h.run_steps(2);
        if ready(h.state()) {
            break;
        }
        assert!(Instant::now() < deadline, "client did not settle");
        std::thread::sleep(Duration::from_millis(2));
    }
    h.run_steps(2);
}
fn capture(h: &mut Harness<'_, ClientApp>, name: &str) {
    let dir = std::env::var_os("MAGIC_IMPORT_GUI_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("magic-import-gui-{}", std::process::id()))
        });
    let dir = if dir.is_absolute() {
        dir
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(dir)
    };
    std::fs::create_dir_all(&dir).unwrap();
    h.render()
        .unwrap()
        .save(dir.join(format!("{name}.png")))
        .unwrap();
}
struct Files(PathBuf);
impl Files {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "magic-import-ui-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn write(&self, name: &str, text: &str) -> String {
        let p = self.0.join(name);
        std::fs::write(&p, text).unwrap();
        p.to_str().unwrap().into()
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn rejected_imports_report_card_errors_and_never_offer_start() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let files = Files::new();
    let deck = files.write("forest.txt", "60 Forest\n");
    let catalog = files.write("catalog.json", r#"{"cards":{}}"#);
    let mut h = harness();
    click(&mut h, "Set up a match");
    capture(&mut h, "selection");
    text(&mut h, "Your deck file", &deck);
    text(&mut h, "Opponent deck file", &deck);
    text(&mut h, "Card catalog", &catalog);
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    assert!(h.query_by_label("Match not admitted").is_some());
    assert!(
        h.query_by_role_and_label(Role::Button, "Start match")
            .is_none()
    );
    assert!(h.state().match_app().is_none());
    capture(&mut h, "rejected");
    text(&mut h, "Seed", "invalid");
    click(&mut h, "Load and validate");
    assert!(
        h.query_by_label("Seed must be a whole number from 0 to 18446744073709551615.")
            .is_some()
    );
}

#[test]
fn review_is_invalidated_by_edits_and_development_start_and_return_are_explicit() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let mut h = harness();
    click(&mut h, "Set up a match");
    click(&mut h, "Development fixture");
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/matches/forest-creatures.json");
    text(&mut h, "Match fixture file", p.to_str().unwrap());
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    assert!(h.query_by_label("Development fixture ready").is_some());
    capture(&mut h, "development-review");
    click(&mut h, "Player 2");
    assert!(
        h.query_by_role_and_label(Role::Button, "Start development match")
            .is_none()
    );
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    h.set_size(egui::vec2(860.0, 800.0));
    h.run_steps(2);
    capture(&mut h, "selection-narrow");
    click(&mut h, "Start development match");
    wait(&mut h, |a| {
        a.match_app()
            .is_some_and(|p| p.update().state == State::Running)
    });
    assert!(h.query_by_label("Development match").is_some());
    assert!(h.query_by_label("You are Player 2").is_some());
    click(&mut h, "Choose another match");
    assert!(h.state().match_app().is_some());
    h.run_steps(2); // Modal sizing pass
    click(&mut h, "End session");
    wait(&mut h, |a| a.match_app().is_none());
    assert!(h.query_by_label("Magic AI — Choose a match").is_some());
    assert!(
        h.query_by_role_and_label(Role::Button, "Start development match")
            .is_none()
    );
}

#[test]
fn catalog_admitted_snapshot_starts_through_the_same_native_session() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let files = Files::new();
    let deck = files.write("forest.txt", "60 Forest\n");
    // Synthetic test evidence only. No production support flags are changed.
    let catalog=files.write("catalog.json",r#"{"cards":{"Forest":{"oracle_id":"synthetic-forest","legacy_legal":true,"copy_limit":null,"implementation":"validated"}}}"#);
    let mut h = harness();
    click(&mut h, "Set up a match");
    text(&mut h, "Your deck file", &deck);
    text(&mut h, "Opponent deck file", &deck);
    text(&mut h, "Card catalog", &catalog);
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    assert!(h.query_by_label("Decks passed catalog admission").is_some());
    std::fs::write(&deck, "invalid after review").unwrap();
    click(&mut h, "Start match");
    wait(&mut h, |a| {
        a.match_app()
            .is_some_and(|p| p.update().state == State::Running)
    });
    assert!(h.query_by_label("Catalog-validated match").is_some());
    assert_eq!(
        h.state()
            .match_app()
            .unwrap()
            .update()
            .frame
            .as_ref()
            .unwrap()
            .match_view
            .own_main["Forest"],
        60
    );
    click(&mut h, "Choose another match");
    assert!(h.state().match_app().is_some());
    h.run_steps(2); // Modal sizing pass
    click(&mut h, "End session");
    wait(&mut h, |a| a.match_app().is_none());
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    assert!(h.query_by_label("Match not admitted").is_some());
}

#[test]
fn shell_preserves_search_focus_and_file_edits_behind_modal() {
    let mut h = harness();
    h.run_steps(3);
    capture(&mut h, "home");
    h.get_by_label("Decks").click();
    h.run_steps(3);
    text(&mut h, "Search deck files", "opponent");
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert!(h.query_by_label("Edit Your deck").is_none());
    let edit = "Edit Opponent deck";
    h.get_by_label(edit).focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    text(&mut h, "Deck file path", "opponent.txt");
    click(&mut h, "Back");
    h.run_steps(2);
    h.get_by_label("Unsaved changes");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert_eq!(
        h.get_by_label("Deck file path")
            .accesskit_node()
            .value()
            .as_deref(),
        Some("opponent.txt")
    );
    click(&mut h, "Back");
    h.run_steps(2);
    click(&mut h, "Stay");
    click(&mut h, "Back");
    h.run_steps(2);
    click(&mut h, "Save");
    h.run_steps(2);
    assert!(h.get_by_label(edit).is_focused());
    h.get_by_label("opponent.txt");
    assert!(h.query_by_label("Edit Your deck").is_none());
    click(&mut h, edit);
    text(&mut h, "Deck file path", "wrong.txt");
    click(&mut h, "Back");
    h.run_steps(2);
    click(&mut h, "Discard");
    h.get_by_label("opponent.txt");
    click(&mut h, "Back");
    click(&mut h, "Set up a match");
    assert_eq!(
        h.get_by_label("Opponent deck file")
            .accesskit_node()
            .value()
            .as_deref(),
        Some("opponent.txt")
    );
    assert!(h.state().match_app().is_none());
}

#[test]
fn navigation_and_back_never_start_a_match() {
    let mut h = harness();
    h.set_size(egui::vec2(800., 600.));
    h.run_steps(3);
    capture(&mut h, "home-compact");
    for destination in ["Open replay", "Settings", "Decks", "Set up a match"] {
        click(&mut h, destination);
        click(&mut h, "Keyboard help");
        h.run_steps(2);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        h.get_by_label("Back");
        assert!(h.state().match_app().is_none());
        if destination == "Set up a match" {
            h.get_by_label("Seed").focus();
            h.run_steps(3);
            assert!(h.get_by_label("Seed").rect().bottom() <= 600.);
            h.key_press(egui::Key::Enter);
            h.run_steps(3);
            assert!(!h.state().is_loading());
            assert!(h.state().match_app().is_none());
        }
        click(&mut h, "Back");
        h.run_steps(2);
        assert!(h.get_by_label(destination).is_focused());
    }
}

#[test]
fn discard_on_window_close_allows_the_follow_up_close_event() {
    fn close_is_blocked(h: &mut Harness<'_, ClientApp>) -> bool {
        let root = egui::ViewportId::ROOT;
        h.input_mut()
            .viewports
            .entry(root)
            .or_default()
            .events
            .push(egui::ViewportEvent::Close);
        h.step();
        h.output().viewport_output[&root]
            .commands
            .contains(&egui::ViewportCommand::CancelClose)
    }
    let mut h = harness();
    click(&mut h, "Decks");
    click(&mut h, "Edit Your deck");
    text(&mut h, "Deck file path", "unsaved.txt");
    assert!(close_is_blocked(&mut h));
    h.run_steps(3);
    h.get_by_label("Discard").click_accesskit();
    h.step();
    assert!(
        h.output().viewport_output[&egui::ViewportId::ROOT]
            .commands
            .contains(&egui::ViewportCommand::Close)
    );
    assert!(!close_is_blocked(&mut h));
}
