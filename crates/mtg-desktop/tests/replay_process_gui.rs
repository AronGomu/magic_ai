#![cfg(feature = "gui-tests")]
//! Offscreen egui context + local AccessKit events. Never spawn a native window.
use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use mtg_desktop::ui::{ReplayApp, configure};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[test]
fn cancel_replay_load_then_open_verified_replay_without_restart() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let dir = std::env::temp_dir().join(format!("magic-u02-replay-ui-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let fifo = dir.join("blocked.fifo");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let mut app = ReplayApp::default();
    app.open_path(
        fifo.to_string_lossy().into_owned(),
        &egui::Context::default(),
    );
    let mut h = Harness::builder()
        .with_size([1500., 960.])
        .with_context_setup(configure)
        .build_ui_state(|ui, app: &mut ReplayApp| app.show(ui), app);
    h.run_steps(2);
    assert!(h.state().is_loading());
    h.get_by_label("Cancel replay load").click_accesskit();
    h.run_steps(2);
    assert!(!h.state().is_loading());
    assert!(h.state().replay().is_none());
    let captures = std::env::var_os("MAGIC_U02_GUI_ARTIFACTS").map(PathBuf::from);
    if let Some(path) = &captures {
        std::fs::create_dir(path).unwrap(); // Fresh per attempt; no screenshot overwrite.
        h.render()
            .unwrap()
            .save(path.join("cancelled-replay-load.png"))
            .unwrap();
    }
    let case = serde_json::from_str(include_str!(
        "../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    let recording =
        mtg_replay::rules::execute(&case, &mtg_cards::turn_scenario_definitions()).unwrap();
    let input = dir.join("verified.json");
    std::fs::write(&input, serde_json::to_vec(&recording).unwrap()).unwrap();
    h.get_by_label("Recording").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_label("Recording")
        .type_text(input.to_str().unwrap());
    h.run();
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert!(h.state().is_loading() || h.state().replay().is_some());
    let deadline = Instant::now() + Duration::from_secs(10);
    while h.state().is_loading() {
        assert!(Instant::now() < deadline, "fresh replay did not recover");
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(h.state().error().is_none(), "{:?}", h.state().error());
    assert!(h.state().replay().is_some());
    if let Some(path) = &captures {
        h.render()
            .unwrap()
            .save(path.join("replay-recovered.png"))
            .unwrap();
    }
    drop(h);
    std::fs::remove_dir_all(dir).unwrap();
}
