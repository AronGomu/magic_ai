#![cfg(feature = "gui-tests")]
use eframe::egui::{self, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use mtg_desktop::{
    client::ClientApp,
    deck_document::{DeckDocument, DeckStore},
    live::State,
    ui::configure,
};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

fn harness() -> Harness<'static, ClientApp> {
    build(ClientApp::default())
}
fn isolated() -> (tempfile::TempDir, DeckStore, Harness<'static, ClientApp>) {
    let dir = tempfile::tempdir().unwrap();
    let store = DeckStore::open(dir.path().join("decks")).unwrap();
    let h = build(ClientApp::with_deck_store(store.clone()));
    (dir, store, h)
}
fn build(app: ClientApp) -> Harness<'static, ClientApp> {
    Harness::builder()
        .with_size([1100.0, 960.0])
        .with_context_setup(configure)
        .build_ui_state(|ui, app: &mut ClientApp| app.show(ui), app)
}
fn click(h: &mut Harness<'_, ClientApp>, label: &str) {
    h.get_by_label(label).click_accesskit();
    h.run_steps(2);
    if matches!(label, "Save" | "Save a copy") {
        wait(h, |a| !a.is_saving());
    }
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
fn shell_preserves_search_focus_and_deck_edits_behind_modal() {
    let (_dir, store, mut h) = isolated();
    let mut deck = DeckDocument::new("Forests").unwrap();
    deck.replace_text("60 Forest".into()).unwrap();
    store.save(&mut deck).unwrap();
    h.run_steps(3);
    capture(&mut h, "home");
    h.get_by_label("Decks").click();
    h.run_steps(3);
    text(&mut h, "Search decks", "forest");
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    h.get_by_label("Edit Forests").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    text(&mut h, "Deck title", "Village");
    click(&mut h, "Back");
    h.run_steps(2);
    h.get_by_label("Unsaved changes");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert_eq!(
        h.get_by_label("Deck title")
            .accesskit_node()
            .value()
            .as_deref(),
        Some("Village")
    );
    click(&mut h, "Back");
    h.run_steps(2);
    click(&mut h, "Stay");
    click(&mut h, "Back");
    h.run_steps(2);
    click(&mut h, "Save");
    h.run_steps(2);
    assert!(h.get_by_label("Edit Village").is_focused());
    click(&mut h, "Edit Village");
    text(&mut h, "Deck title", "Discarded");
    click(&mut h, "Back");
    h.run_steps(2);
    click(&mut h, "Discard");
    h.get_by_label("Edit Village");
    assert_eq!(store.load(&deck.id).unwrap().title, "Village");
    assert!(h.state().match_app().is_none());
}

#[test]
fn navigation_and_back_never_start_a_match() {
    let (_dir, _store, mut h) = isolated();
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
    let (_dir, _store, mut h) = isolated();
    click(&mut h, "Decks");
    click(&mut h, "New deck");
    text(&mut h, "Deck title", "unsaved");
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

#[test]
fn import_preview_edit_duplicate_and_restore_are_separate_operations() {
    let (dir, store, mut h) = isolated();
    h.set_size(egui::vec2(800., 600.));
    click(&mut h, "Decks");
    h.get_by_label("No saved decks yet");
    click(&mut h, "Import deck");
    let file = dir.path().join("list.txt");
    text(&mut h, "Import file", file.to_str().unwrap());
    click(&mut h, "Read file");
    h.get_by_label_contains("Cannot read file");
    std::fs::write(&file, "58 Forest\n2 Island\nSB: 10 Plains").unwrap();
    click(&mut h, "Read file");
    h.get_by_label("Preview · 60 main · 10 sideboard");
    capture(&mut h, "preview");
    assert!(store.scan().unwrap().documents.is_empty());
    click(&mut h, "Apply");
    text(&mut h, "Deck title", "Frontier");
    text(&mut h, "Folder", "Testing");
    click(&mut h, "Save");
    let original = store.scan().unwrap().documents.remove(0);
    assert_eq!(original.totals(), [60, 10]);
    text(&mut h, "Search decks", "Plains");
    click(&mut h, "Duplicate");
    click(&mut h, "Edit Frontier (copy)");
    text(&mut h, "Deck title", "Frontier");
    text(&mut h, "Folder", "Workshop");
    click(&mut h, "Save");
    assert_eq!(h.query_all_by_label("Edit Frontier").count(), 2);
    click(&mut h, "Folders");
    capture(&mut h, "library");
    text(&mut h, "Search decks", "Workshop");
    click(&mut h, "Edit Frontier");
    let saved = store
        .scan()
        .unwrap()
        .documents
        .into_iter()
        .find(|d| d.id != original.id)
        .unwrap();
    let path = dir.path().join(format!("decks/{}.json", saved.id));
    let before = std::fs::read(&path).unwrap();
    click(&mut h, "Import or edit text");
    text(&mut h, "List text", "1 Island\n2 Forest (SET) 44");
    h.get_by_label_contains("line 2");
    h.get_by_label("2 Forest (SET) 44");
    click(&mut h, "Cancel");
    h.get_by_label("60 main · 10 sideboard");
    click(&mut h, "Export text");
    let out = dir.path().join("new.txt");
    text(&mut h, "New file path", out.to_str().unwrap());
    click(&mut h, "Confirm export");
    assert_eq!(std::fs::read_to_string(out).unwrap(), saved.deck.text());
    click(&mut h, "Back");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    click(&mut h, "Delete");
    click(&mut h, "Move to Trash");
    h.get_by_label("No matching decks");
    click(&mut h, "Trash");
    click(&mut h, "Restore");
    let restored = store.load(&saved.id).unwrap();
    assert_eq!(restored.folder, saved.folder);
    assert!(!restored.trashed);
    assert_eq!(original, store.load(&original.id).unwrap());
    let mut again = build(ClientApp::with_deck_store(store));
    click(&mut again, "Decks");
    text(&mut again, "Search decks", "workshop");
    click(&mut again, "Edit Frontier");
    again.get_by_label("60 main · 10 sideboard");
    assert!(again.state().match_app().is_none());
}

#[test]
fn picker_is_bound_to_role_and_revision_and_cancel_keeps_both_choices() {
    let (_dir, store, mut h) = isolated();
    let mut mine = DeckDocument::new("Coast").unwrap();
    mine.replace_text("60 Island".into()).unwrap();
    let mut theirs = DeckDocument::new("Canopy").unwrap();
    theirs.format_hint = "Modern".into();
    theirs.replace_text("60 Forest".into()).unwrap();
    store.save(&mut mine).unwrap();
    store.save(&mut theirs).unwrap();
    click(&mut h, "Set up a match");
    click(&mut h, "Choose your deck");
    assert!(h.query_by_label("Use Canopy").is_none());
    click(&mut h, "Use Coast");
    click(&mut h, "Choose opponent deck");
    click(&mut h, "Show all formats");
    h.get_by_label("Tagged Modern. Match format is Legacy.");
    capture(&mut h, "picker");
    theirs.title = "Woods".into();
    store.save(&mut theirs).unwrap();
    click(&mut h, "Use Canopy");
    h.get_by_label_contains("saved deck changed");
    click(&mut h, "Use Woods");
    click(&mut h, "Choose opponent deck");
    click(&mut h, "Back");
    h.run_steps(2);
    assert!(h.get_by_label("Choose opponent deck").is_focused());
    h.get_by_label("Your deck · Coast · revision 1");
    h.get_by_label("Opponent deck · Woods · revision 2");
    click(&mut h, "Back");
    click(&mut h, "Decks");
    text(&mut h, "Search decks", "Woods");
    click(&mut h, "Delete");
    h.get_by_label("Opponent deck will be cleared.");
    click(&mut h, "Move to Trash");
    click(&mut h, "Back");
    click(&mut h, "Set up a match");
    h.get_by_label("Your deck · Coast · revision 1");
    h.get_by_label("Opponent deck file");
    assert!(h.state().match_app().is_none());
}

#[test]
fn stale_editor_can_save_a_copy_without_overwriting_the_new_revision() {
    let (_dir, store, mut h) = isolated();
    let mut deck = DeckDocument::new("Village").unwrap();
    store.save(&mut deck).unwrap();
    click(&mut h, "Decks");
    click(&mut h, "Edit Village");
    text(&mut h, "Deck title", "Mine");
    deck.title = "Other writer".into();
    store.save(&mut deck).unwrap();
    click(&mut h, "Save");
    h.get_by_label_contains("saved deck changed");
    click(&mut h, "Save a copy");
    h.get_by_label("Edit Mine (copy)");
    h.get_by_label("Edit Other writer");
    assert_eq!(store.load(&deck.id).unwrap(), deck);
    click(&mut h, "Manual");
    h.query_all_by_label("Move down")
        .next()
        .unwrap()
        .click_accesskit();
    h.run_steps(3);
    assert_eq!(store.order().unwrap()[0], deck.id);
    assert_eq!(store.load(&deck.id).unwrap(), deck);
}

fn wait_for_index(h: &mut Harness<'_, ClientApp>) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while h
        .query_by_label("Indexing the offline card list…")
        .is_some()
    {
        assert!(Instant::now() < deadline, "index did not arrive");
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(12));
    }
}

#[test]
fn editor_explicit_search_drag_undo_and_save_both_destinations() {
    let (_dir, store, mut h) = isolated();
    h.set_size(egui::vec2(1440., 950.));
    click(&mut h, "Decks");
    click(&mut h, "New deck");
    wait_for_index(&mut h);
    text(&mut h, "Find a card", "4 Lightning Bolt");
    h.get_by_label("Add 4 Lightning Bolt to Main");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.get_by_label("0 main · 0 sideboard");
    text(&mut h, "Find a card", "4 Lightning");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    h.get_by_label("0 main · 0 sideboard");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    h.get_by_label("4 main · 0 sideboard");
    click(&mut h, "Undo list edit");
    text(&mut h, "Find a card", "4 lightning bolt");
    capture(&mut h, "editor-search");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    h.get_by_label("4 main · 0 sideboard");
    let source = h.get_by_label("Lightning Bolt").rect().center();
    let dest = h.get_by_label("Sideboard").rect().center();
    h.hover_at(source);
    h.step();
    h.drag_at(source);
    h.step();
    h.hover_at(source + egui::vec2(16.0, 12.0));
    h.step();
    h.hover_at(dest);
    h.step();
    h.drop_at(dest);
    h.run_steps(3);
    h.get_by_label("3 main · 1 sideboard");
    click(&mut h, "Undo list edit");
    click(&mut h, "Move all");
    h.get_by_label("0 main · 4 sideboard");
    click(&mut h, "Undo list edit");
    click(&mut h, "Sideboard");
    text(&mut h, "Find a card", "4 Lightning Bolt");
    click(&mut h, "Add 4 Lightning Bolt to Sideboard");
    h.get_by_label("4 main · 4 sideboard");
    click(&mut h, "Save");
    let saved = store.scan().unwrap().documents.remove(0);
    assert_eq!(saved.deck.main["Lightning Bolt"], 4);
    assert_eq!(saved.deck.sideboard["Lightning Bolt"], 4);
    assert!(h.state().match_app().is_none());
}

#[test]
fn editor_views_inspect_faces_and_leave_the_original_bytes_untouched() {
    let (dir, store, mut h) = isolated();
    let mut deck = DeckDocument::new("Coastal survey").unwrap();
    deck.replace_text("52 Island\n4 Delver of Secrets\n3 Lightning Bolt\n1 A very long unknown name without an image or a type line\nSB: 10 Mountain".into()).unwrap();
    store.save(&mut deck).unwrap();
    h.set_size(egui::vec2(800., 600.));
    click(&mut h, "Decks");
    click(&mut h, "Edit Coastal survey");
    let original_fonts = h.ctx.global_style().text_styles.clone();
    h.ctx.global_style_mut(|s| {
        for (style, font) in &mut s.text_styles {
            font.size = font.size.max(
                1.5 * match style {
                    egui::TextStyle::Heading => 24.,
                    egui::TextStyle::Button => 15.,
                    _ => 16.,
                },
            );
        }
    });
    h.run_steps(3);
    wait_for_index(&mut h);
    click(&mut h, "Delver of Secrets");
    h.run_steps(4);
    h.get_by_label("Insectile Aberration");
    let rules = h
        .get_by_label_contains("At the beginning of your upkeep")
        .rect();
    assert!(rules.right() <= 800., "offscreen rules text {rules:?}");
    capture(&mut h, "editor-inspect");
    h.ctx.global_style_mut(|s| s.text_styles = original_fonts);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    click(&mut h, "Sideboard");
    h.get_by_label("Mountain");
    assert!(h.query_by_label("Island").is_none());
    click(&mut h, "Main");
    h.set_size(egui::vec2(1440., 950.));
    h.run_steps(3);
    for mode in ["List", "Stacks", "Gallery"] {
        click(&mut h, mode);
        for sort in ["Quantity", "Custom", "Name"] {
            click(&mut h, sort);
        }
        for size in [64., 240., 128.] {
            let slider = h.get_by_role(Role::Slider);
            slider.set_value_accesskit(size);
            h.run_steps(3);
            assert_eq!(
                h.get_by_role(Role::Slider).accesskit_node().numeric_value(),
                Some(size)
            );
            let side = h.get_by_label("Sideboard · 10").rect().left();
            assert!(h.get_by_label("Lightning Bolt").rect().right() <= side);
        }
        for group in ["Type", "Rarity", "Color", "Mana", "None"] {
            click(&mut h, group);
            h.get_by_label("60 main · 10 sideboard");
        }
        let side = h.get_by_label("Sideboard · 10").rect().left();
        for name in ["Island", "Lightning Bolt", "Delver of Secrets"] {
            assert!(
                h.get_by_label(name).rect().right() <= side,
                "main {name} crossed into sideboard in {mode}"
            );
        }
        capture(&mut h, &format!("editor-{}", mode.to_lowercase()));
    }
    click(&mut h, "Each copy");
    h.get_by_label("Page 1 of 2");
    click(&mut h, "Next page");
    h.get_by_label("Page 2 of 2");
    click(&mut h, "Each copy");
    let path = dir.path().join("catalog.json");
    std::fs::write(&path,r#"{"cards":{"Lightning Bolt":{"oracle_id":"local","legacy_legal":true,"copy_limit":2,"implementation":"validated"}}}"#).unwrap();
    click(&mut h, "Check a local catalog");
    h.run_steps(12);
    text(&mut h, "Check catalog path", path.to_str().unwrap());
    click(&mut h, "Check deck");
    let deadline = Instant::now() + Duration::from_secs(3);
    while h.query_by_label("Show Main Lightning Bolt").is_none() {
        assert!(Instant::now() < deadline, "missing card-specific link");
        h.run_steps(3);
    }
    click(&mut h, "Show Main Lightning Bolt");
    h.run_steps(8);
    assert!(h.get_by_label("Lightning Bolt").rect().top() < 950.);
    click(&mut h, "Back");
    h.get_by_label("Edit Coastal survey");
    assert_eq!(store.load(&deck.id).unwrap(), deck);
}

#[test]
fn setup_reviews_two_immutable_revisions_and_consumes_start_once() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let (_dir, store, mut h) = isolated();
    let mut deck = DeckDocument::new("Grove").unwrap();
    deck.replace_text("60 Forest".into()).unwrap();
    store.save(&mut deck).unwrap();
    let files = Files::new();
    let catalog = files.write("play.json", r#"{"cards":{"Forest":{"oracle_id":"synthetic-forest","legacy_legal":true,"copy_limit":null,"implementation":"validated"}}}"#);
    click(&mut h, "Set up a match");
    click(&mut h, "Player 2");
    for choice in ["Choose your deck", "Choose opponent deck"] {
        click(&mut h, choice);
        click(&mut h, "Use Grove");
    }
    text(&mut h, "Seed", &u64::MAX.to_string());
    text(&mut h, "Card catalog", &catalog);
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    h.get_by_label("Start match");
    assert!(h.state().match_app().is_none());
    click(&mut h, "Edit your deck");
    text(&mut h, "Deck title", "Forest path");
    click(&mut h, "Save");
    h.get_by_label("Your deck · Forest path · revision 2");
    h.get_by_label("Opponent deck · Grove · revision 1");
    assert!(h.query_by_label("Start match").is_none());
    click(&mut h, "Inspect your deck");
    h.run_steps(5);
    h.get_by_label("60 Forest");
    capture(&mut h, "seats");
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    h.get_by_label(
        "Seed 18446744073709551615 · You play as Player 2 · First choice goes to Player 2",
    );
    click(&mut h, "Your deck · 60 main / 0 sideboard");
    click(&mut h, "Loaded files and revisions");
    h.run_steps(15);
    h.get_by_label("synthetic-forest");
    h.set_size(egui::vec2(800., 600.));
    h.run_steps(12);
    capture(&mut h, "library-review");
    h.get_by_label("Start match").focus();
    h.run_steps(5);
    capture(&mut h, "library-start");
    let start = h.get_by_label("Start match");
    assert!(start.is_focused());
    assert!(start.rect().bottom() < 600., "{:?}", start.rect());
    assert!(h.state().match_app().is_none());
    let mut edited = store.load(&deck.id).unwrap();
    edited.replace_text("1 Forest".into()).unwrap();
    store.save(&mut edited).unwrap();
    std::fs::write(&catalog, "{}").unwrap();
    h.get_by_label("Start match").click_accesskit();
    h.get_by_label("Start match").click_accesskit();
    h.step();
    assert!(h.state().match_app().is_some());
    wait(&mut h, |a| {
        a.match_app()
            .is_some_and(|p| p.update().state == State::Running)
    });
    h.get_by_label("You are Player 2");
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
    h.run_steps(2);
    click(&mut h, "End session");
    wait(&mut h, |a| a.match_app().is_none());
    assert!(h.query_by_label("Start match").is_none());
}

#[test]
fn setup_edits_a_copy_of_the_reviewed_file() {
    let (_dir, store, mut h) = isolated();
    let files = Files::new();
    let deck = files.write("forest.txt", "60 Forest\n");
    let catalog = files.write("play.json", r#"{"cards":{"Forest":{"oracle_id":"synthetic-forest","legacy_legal":true,"copy_limit":null,"implementation":"validated"}}}"#);
    click(&mut h, "Set up a match");
    text(&mut h, "Your deck file", &deck);
    text(&mut h, "Opponent deck file", &deck);
    text(&mut h, "Card catalog", &catalog);
    click(&mut h, "Load and validate");
    wait(&mut h, |a| !a.is_loading());
    h.get_by_label("Start match");
    std::fs::write(&deck, "1 Forest").unwrap();
    click(&mut h, "Edit opponent deck");
    click(&mut h, "Save");
    h.get_by_label("Opponent deck · Opponent deck copy · revision 1");
    assert!(h.query_by_label("Start match").is_none());
    assert_eq!(store.scan().unwrap().documents[0].totals(), [60, 0]);
    assert_eq!(std::fs::read_to_string(deck).unwrap(), "1 Forest");
}
