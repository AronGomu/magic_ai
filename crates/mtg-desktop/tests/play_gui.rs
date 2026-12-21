#![cfg(feature = "gui-tests")]
use eframe::egui::{self, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use mtg_core::{ObjectId, Player, game::*};
use mtg_desktop::{
    live::State,
    play::PlayApp,
    ui::{ReplayApp, configure},
};
use mtg_runner::{
    matches::{self, Config},
    session::{Control, Prompt, Status},
};
use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

fn config() -> Config {
    serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap()
}
fn harness() -> Harness<'static, PlayApp> {
    Harness::builder()
        .with_size([1500.0, 960.0])
        .with_context_setup(configure)
        .build_ui_state(
            |ui, app: &mut PlayApp| app.show(ui),
            PlayApp::development(config(), Player::One, &egui::Context::default()),
        )
}
fn wait(h: &mut Harness<'_, PlayApp>) {
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        h.run_steps(2);
        let u = h.state().update();
        assert!(u.error.is_none(), "{:?}", u.error);
        if !h.state().is_busy()
            && (u.state == State::Finished
                || u.state == State::Cancelled
                || u.frame.as_ref().is_some_and(|f| {
                    matches!(
                        f.status,
                        Status::Decision {
                            control: Control::Human,
                            ..
                        }
                    )
                }))
        {
            break;
        }
        assert!(Instant::now() < deadline, "live UI timeout: {u:?}");
        thread::sleep(Duration::from_millis(2));
    }
    h.run_steps(2);
}
fn click(h: &mut Harness<'_, PlayApp>, label: &str) {
    h.query_all_by_role_and_label(Role::Button, label)
        .next()
        .unwrap_or_else(|| panic!("missing {label}"))
        .click_accesskit();
    h.run_steps(2);
}
fn capture<T>(h: &mut Harness<'_, T>, name: &str) {
    let p = std::env::var_os("MAGIC_LIVE_GUI_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("magic-live-gui-{}", std::process::id()))
        });
    let p = if p.is_absolute() {
        p
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(p)
    };
    std::fs::create_dir_all(&p).unwrap();
    h.render()
        .unwrap()
        .save(p.join(format!("{name}.png")))
        .unwrap();
}
fn select(h: &mut Harness<'_, PlayApp>, ids: &[ObjectId]) {
    let view = h
        .state()
        .update()
        .frame
        .as_ref()
        .unwrap()
        .game
        .as_ref()
        .unwrap();
    let mut counts = std::collections::BTreeMap::new();
    let names: Vec<_> = ids
        .iter()
        .map(|id| {
            view.state
                .public_objects
                .iter()
                .chain(&view.state.own_hand)
                .find(|o| o.id == *id)
                .unwrap()
                .card
                .clone()
        })
        .collect();
    for name in names {
        let i = counts.entry(name.clone()).or_insert(0);
        h.query_all_by_role_and_label(Role::CheckBox, &name)
            .nth(*i)
            .unwrap()
            .click_accesskit();
        *i += 1;
        h.run_steps(2);
    }
}
#[test]
fn native_controls_drive_a_complete_development_match_and_export_a_verified_replay() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let mut h = harness();
    let history = tempfile::tempdir().unwrap();
    h.state_mut()
        .set_history_directory(history.path().to_owned());
    let defs = mtg_cards::turn_scenario_definitions();
    let mut mulligan = false;
    let mut decisions = 0;
    let mut captured = false;
    let mut damage_choices = 0;
    let mut creature_casts = 0;
    loop {
        wait(&mut h);
        if h.state().update().state == State::Finished {
            break;
        }
        decisions += 1;
        assert!(decisions < 20000, "UI failed to progress");
        let u = h.state().update();
        let frame = u.frame.as_ref().unwrap();
        let prompt = u.query.as_ref().or(frame.prompt.as_ref()).unwrap().clone();
        let view = frame.game.clone();
        match prompt {
            Prompt::Match(mtg_policy::match_play::Prompt::ChooseStarter { .. }) => {
                click(&mut h, "Play first")
            }
            Prompt::Match(mtg_policy::match_play::Prompt::Sideboard { .. }) => {
                h.get_by_role_and_label(Role::SpinButton, "Forest").focus();
                h.run();
                h.key_press(egui::Key::ArrowUp);
                h.run();
                h.get_by_label("Main: 60 · Sideboard: 4");
                for _ in 0..2 {
                    h.key_press(egui::Key::ArrowDown);
                    h.run();
                }
                h.get_by_label("Main: 58 · Sideboard: 6");
                assert!(
                    h.get_by_role_and_label(Role::Button, "Submit sideboard")
                        .accesskit_node()
                        .is_disabled()
                );
                h.get_by_role_and_label(Role::SpinButton, "Grizzly Bears")
                    .focus();
                h.run();
                for _ in 0..2 {
                    h.key_press(egui::Key::ArrowUp);
                    h.run();
                }
                h.get_by_label("Main: 60 · Sideboard: 4");
                capture(&mut h, "sideboarding");
                click(&mut h, "Submit sideboard");
            }
            Prompt::Opening(OpeningPrompt::Mulligan { may_mulligan, .. }) => {
                if !mulligan && may_mulligan {
                    capture(&mut h, "opening");
                    click(&mut h, "Take a mulligan");
                    mulligan = true;
                } else {
                    click(&mut h, "Keep hand");
                }
            }
            Prompt::Opening(OpeningPrompt::Bottom {
                candidates, count, ..
            }) => {
                select(&mut h, &candidates[..count]);
                click(&mut h, "Confirm bottom cards");
            }
            Prompt::Priority(p) => {
                let view = view.unwrap();
                let name = |id| {
                    view.state
                        .public_objects
                        .iter()
                        .chain(&view.state.own_hand)
                        .find(|o| o.id == id)
                        .unwrap()
                        .card
                        .clone()
                };
                if !captured && view.state.public_objects.len() > 5 {
                    capture(&mut h, "board");
                    captured = true;
                }
                if let Some(id) = p.lands.first() {
                    click(&mut h, &format!("Play {}", name(*id)));
                } else if let Some(id) = p.creature_spells.iter().find(|id| {
                    let mut available = view.mana[Player::One.index()];
                    available[Mana::Green.index()] += u16::try_from(p.mana_sources.len()).unwrap();
                    defs[&name(**id)]
                        .mana_cost()
                        .is_some_and(|cost| cost.mana_payment(available).is_some())
                }) {
                    click(&mut h, &format!("Cast creature: {}", name(*id)));
                } else {
                    click(&mut h, "Pass priority");
                }
            }
            Prompt::CreatureCast(_) => click(&mut h, "Cast spell"),
            Prompt::ManaPayment(p) => {
                if p.cost.mana_payment(p.available).is_some() {
                    if creature_casts == 0 {
                        capture(&mut h, "payment");
                    }
                    creature_casts += 1;
                    click(&mut h, "Confirm payment");
                } else {
                    click(
                        &mut h,
                        &format!("Forest (#{}): Add Green", p.mana_sources[0].source.0),
                    );
                }
            }
            Prompt::Turn(TurnPrompt::Attackers(p)) => {
                select(&mut h, &p.candidates);
                click(&mut h, "Confirm attackers");
            }
            Prompt::Turn(TurnPrompt::Blockers(_)) => click(&mut h, "Confirm blockers"),
            Prompt::Turn(TurnPrompt::CombatDamage(p)) => {
                let mut index = 0;
                for source in p.sources {
                    for (i, _) in source.recipients.iter().enumerate() {
                        h.query_all_by_role(Role::SpinButton)
                            .nth(index)
                            .unwrap()
                            .set_value_accesskit(if i == 0 {
                                f64::from(source.power)
                            } else {
                                0.0
                            });
                        index += 1;
                    }
                }
                h.run_steps(2);
                damage_choices += 1;
                click(&mut h, "Confirm damage");
            }
            Prompt::Turn(TurnPrompt::Discard(p)) => {
                select(&mut h, &p.candidates[..p.count]);
                click(&mut h, "Confirm discard");
            }
            p => panic!("unexpected controlled prompt: {p:?}"),
        }
    }
    assert!(mulligan && creature_casts > 0 && damage_choices > 0 && decisions > 100);
    capture(&mut h, "finished");
    let path = std::env::temp_dir().join(format!("magic-ui-match-{}.json", std::process::id()));
    assert!(!path.exists());
    let occupied = path.with_extension("occupied.json");
    std::fs::write(&occupied, b"existing recording").unwrap();
    let entry = h.get_by_label("Recording filename");
    let entry_rect = entry.rect();
    entry.click();
    h.run_steps(2);
    h.get_by_label("Recording filename")
        .type_text(occupied.to_str().unwrap());
    h.run_steps(2);
    click(&mut h, "Save verified replay");
    let deadline = Instant::now() + Duration::from_secs(40);
    while h.state().is_busy() {
        assert!(Instant::now() < deadline, "overwrite rejection timed out");
        h.run_steps(2);
        thread::sleep(Duration::from_millis(2));
    }
    assert!(
        h.state()
            .update()
            .error
            .as_deref()
            .is_some_and(|error| error.contains("File exists"))
    );
    assert_eq!(std::fs::read(&occupied).unwrap(), b"existing recording");
    assert_eq!(h.get_by_label("Recording filename").rect(), entry_rect);
    std::fs::remove_file(occupied).unwrap();
    h.get_by_label("Recording filename").click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_label("Recording filename")
        .type_text(path.to_str().unwrap());
    h.run_steps(2);
    assert_eq!(
        h.get_by_label("Recording filename").value().as_deref(),
        path.to_str()
    );
    click(&mut h, "Save verified replay");
    let deadline = Instant::now() + Duration::from_secs(40);
    while h.state().is_busy() {
        assert!(Instant::now() < deadline, "export retry timed out");
        h.run_steps(2);
        thread::sleep(Duration::from_millis(2));
    }
    assert!(h.state().update().error.is_none());
    assert_eq!(h.state().update().saved.as_deref(), Some(path.as_path()));
    let record: matches::MatchRecording =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    matches::verify(&record, &mtg_cards::turn_scenario_definitions()).unwrap();
    assert!(record.events.iter().any(|event| matches!(
        event,
        matches::Event::Decision {
            actor: Player::One,
            action: mtg_policy::match_play::Action::Sideboard { main },
        } if main.get("Forest") == Some(&54) && main.get("Grizzly Bears") == Some(&4)
    )));
    eprintln!(
        "Live GUI match: {decisions} UI choices, {creature_casts} creature casts, {damage_choices} combat damage choices, {} games",
        record.result.games
    );
    if let Some(dir) = std::env::var_os("MAGIC_LIVE_GUI_ARTIFACTS") {
        let dir = PathBuf::from(dir);
        let dir = if dir.is_absolute() {
            dir
        } else {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(dir)
        };
        std::fs::write(
            dir.join("completed-match.json"),
            std::fs::read(&path).unwrap(),
        )
        .unwrap();
        std::fs::write(dir.join("match-inputs.json"),serde_json::to_vec_pretty(&serde_json::json!({"ui_choices":decisions,"creature_casts":creature_casts,"damage_choices":damage_choices,"games":record.result.games,"interaction":"Accessibility clicks and numeric input through PlayApp; automated development fixture acceptance"})).unwrap()).unwrap();
    }
    // Exercise the ordinary verified replay path after export, then return to
    // the completed session and cancel it without retaining private/old choices.
    click(&mut h, "Open replay");
    let deadline = Instant::now() + Duration::from_secs(40);
    while h.query_by_label("Follow every decision.").is_some()
        || h.query_by_label("Verifying recording…").is_some()
    {
        assert!(Instant::now() < deadline, "exported replay did not load");
        h.run_steps(2);
        thread::sleep(Duration::from_millis(2));
    }
    assert!(h.query_by_label("Back to finished match").is_some());
    capture(&mut h, "u02-exported-replay");
    click(&mut h, "Back to finished match");
    assert_eq!(h.state().update().state, State::Finished);
    click(&mut h, "Cancel session");
    assert!(h.state().update().frame.is_none());
    assert!(!h.state().is_busy());
    assert_eq!(h.state().update().saved.as_deref(), Some(path.as_path()));
    assert!(path.exists(), "cancellation removed a published recording");
    drop(h);
    check_history(history.path(), &path);
}

fn check_history(dir: &std::path::Path, path: &std::path::Path) {
    use std::fs;
    fn wait_for(h: &mut Harness<'_, ReplayApp>, label: &str) {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            h.run_steps(3);
            if h.query_by_label(label).is_some() && !h.state().is_loading() {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "Waiting for {label}. {:?}",
                h.state().error()
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
    let history = || {
        Harness::builder()
            .with_size([1100., 800.])
            .with_context_setup(configure)
            .build_ui_state(
                |ui, app: &mut ReplayApp| app.show(ui),
                ReplayApp::history_in(Some(dir.to_owned())),
            )
    };
    let entry = fs::read_dir(dir).unwrap().next().unwrap().unwrap().path();
    let data = fs::read_to_string(&entry).unwrap();
    assert!(!data.contains("Forest") && !data.contains("Grizzly Bears"));
    let name = format!("Open {}", path.file_name().unwrap().to_str().unwrap());
    let bytes = fs::read(path).unwrap();
    let copy = tempfile::tempdir().unwrap();
    let moved = copy.path().join("moved.json");
    fs::rename(path, &moved).unwrap();
    let mut h = history();
    wait_for(&mut h, &name);
    capture(&mut h, "saved-matches");
    h.get_by_label(&name).click_accesskit();
    wait_for(&mut h, "Locate");
    assert!(h.state().error().unwrap().contains("Cannot open recording"));
    h.get_by_label("Back to saved matches").click_accesskit();
    wait_for(&mut h, &name);
    // This is still a valid recording. Its bytes no longer match the export.
    let mut different = bytes.clone();
    different.push(b' ');
    fs::write(path, different).unwrap();
    h.get_by_label(&name).click_accesskit();
    wait_for(&mut h, "Locate");
    assert!(
        h.state()
            .error()
            .unwrap()
            .contains("differs from the saved export")
    );
    assert!(h.state().replay().is_none());
    assert_eq!(fs::read_to_string(&entry).unwrap(), data);
    h.get_by_label("New location").focus();
    h.run_steps(3);
    h.get_by_label("New location")
        .type_text(moved.to_str().unwrap());
    h.run_steps(3);
    capture(&mut h, "locate-export");
    h.get_by_label("Locate").click_accesskit();
    wait_for(&mut h, "Timeline");
    h.get_by_label("Next").click_accesskit();
    h.run_steps(4);
    assert_eq!(h.state().replay().unwrap().cursor(), 1);
    assert!(fs::read_to_string(&entry).unwrap().contains("moved.json"));
    drop(h);
    fs::remove_file(path).unwrap();
    let mut h = history();
    wait_for(&mut h, "Open moved.json");
    fs::rename(&moved, path).unwrap();
    h.get_by_label("Open moved.json").click_accesskit();
    wait_for(&mut h, "Remove index entry");
    h.get_by_label("Remove index entry").click_accesskit();
    wait_for(
        &mut h,
        "No saved matches yet. Save a verified replay after a match to list it here.",
    );
    assert!(!entry.exists());
    assert_eq!(fs::read(path).unwrap(), bytes);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn live_inspector_toggle_and_cancel_work_in_a_narrow_window() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let mut h = harness();
    wait(&mut h);
    click(&mut h, "Play first");
    wait(&mut h);
    h.set_size(egui::vec2(860.0, 800.0));
    h.run_steps(3);
    let before = h.state().update().frame.clone();
    h.get_by_label("Private inspection").click_accesskit();
    wait(&mut h);
    assert_eq!(h.state().update().frame, before);
    assert!(h.state().update().inspection.is_some());
    capture(&mut h, "narrow-inspection");
    h.get_by_label("Private inspection").click_accesskit();
    wait(&mut h);
    assert!(h.state().update().inspection.is_none());
    click(&mut h, "Cancel session");
    wait(&mut h);
    assert_eq!(h.state().update().state, State::Cancelled);
    assert!(h.state().update().saved.is_none());
}

#[test]
fn cancellation_removes_human_controls_immediately() {
    let _shutdown = mtg_desktop::worker_process::ShutdownGuard;
    let mut h = harness();
    wait(&mut h);
    assert!(h.state().update().frame.is_some());
    click(&mut h, "Cancel session");
    assert_eq!(h.state().update().state, State::Cancelled);
    assert!(h.state().update().frame.is_none());
    assert!(!h.state().is_busy());
    assert!(h.query_by_label("Session cancelled").is_some());
    assert!(
        h.query_by_role_and_label(Role::Button, "Save verified replay")
            .is_none()
    );
    capture(&mut h, "u02-cancelled-choice");
}
