//! Compile the exact Worker/selection sources with a test-only catalogue binding.
//! No test transport, copied command loop or Session injection. The public
//! worker constructor otherwise has no way to inject authored mechanic definitions.
extern crate mtg_cards as production_cards;
extern crate self as mtg_cards;
pub use production_cards::*;
pub fn turn_scenario_definitions() -> mtg_core::game::Definitions {
    fixture::definitions()
}
#[path = "../../mtg-runner/tests/common/m03b_host.rs"]
mod fixture;
#[allow(dead_code)]
#[path = "../src/live.rs"]
mod live;
#[allow(dead_code)]
#[path = "../src/replay.rs"]
mod replay;
#[allow(dead_code)]
#[path = "../src/selection.rs"]
mod selection;
#[allow(dead_code)]
#[path = "../src/worker_process.rs"]
mod worker_process;
use live::{Command, State, Update, Worker};
use mtg_core::Player;
use mtg_runner::{
    matches,
    session::{Control, Query, Status},
};
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};
fn wait(worker: &Worker, predicate: impl Fn(&Update) -> bool) -> Update {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let update = worker.snapshot();
        assert_ne!(update.state, State::Failed, "worker failed: {update:?}");
        if predicate(&update) {
            return update;
        }
        assert!(Instant::now() < deadline, "worker timeout: {update:?}");
        thread::sleep(Duration::from_millis(1));
    }
}
fn command(worker: &Worker, cmd: Command) -> Update {
    let ack = worker.send(cmd).unwrap();
    wait(worker, |u| u.acknowledged >= ack)
}
fn advance_local(session: &mut mtg_runner::session::Session<'_>, human: Player) {
    for _ in 0..20000 {
        if matches!(session.status(), Status::Decision { actor, control: Control::Human } if actor == human)
            || matches!(session.status(), Status::Finished(_))
        {
            return;
        }
        session.advance().unwrap();
    }
    panic!("local Session failed to reach boundary");
}
fn complete(human: Player, perturb: bool, output: &Path) -> Vec<u8> {
    let defs = fixture::definitions();
    let reference = fixture::reference(human);
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session =
        mtg_runner::session::Session::development(reference.config.clone(), &defs, controls)
            .unwrap();
    let worker = Worker::development(reference.config.clone(), human, || {});
    let mut last = None;
    let mut seen = 0;
    for response in fixture::responses(reference, human) {
        advance_local(&mut session, human);
        let update = wait(&worker, |u| {
            u.frame.as_ref().is_some_and(|f|
            Some(f.revision) != last && matches!(f.status, Status::Decision { actor, control: Control::Human } if actor == human))
        });
        let frame = update.frame.unwrap();
        assert_eq!(
            frame,
            session.observe_for_payment(human, true).unwrap(),
            "Worker differs from authoritative Session"
        );
        let rev = frame.revision;
        last = Some(rev);
        if let Some(mtg_runner::session::Prompt::SiegeCast(p)) = &frame.prompt {
            seen += 1;
            let queried = command(
                &worker,
                Command::Query {
                    revision: rev,
                    query: Query::SiegeCast,
                },
            );
            assert!(queried.error.is_none(), "{queried:?}");
            assert_eq!(queried.frame.as_ref(), Some(&frame));
            assert_eq!(
                queried.query,
                Some(session.query(rev, human, Query::SiegeCast).unwrap())
            );
            if perturb {
                let inspected = command(&worker, Command::Inspect(true));
                assert_eq!(inspected.frame.as_ref(), Some(&frame));
                assert_eq!(
                    inspected.inspection,
                    Some(session.observe(human.opponent()).unwrap())
                );
                assert!(inspected.inspection.as_ref().unwrap().prompt.is_none());
                assert_eq!(inspected.query, queried.query);
                for (revision, invalid) in fixture::invalid_responses(p)
                    .into_iter()
                    .map(|r| (rev, r))
                    .chain(std::iter::once((rev - 1, response.clone())))
                {
                    let rejected = command(
                        &worker,
                        Command::Submit {
                            revision,
                            response: invalid,
                        },
                    );
                    assert!(rejected.error.is_some(), "invalid Siege input accepted");
                    assert_eq!(rejected.frame.as_ref(), Some(&frame));
                    assert_eq!(rejected.query, queried.query);
                    assert_eq!(
                        rejected.inspection,
                        Some(session.observe(human.opponent()).unwrap())
                    );
                    assert!(rejected.saved.is_none());
                }
                let stale = command(
                    &worker,
                    Command::Query {
                        revision: rev - 1,
                        query: Query::SiegeCast,
                    },
                );
                assert!(stale.error.as_ref().unwrap().contains("stale"));
                assert_eq!(stale.frame.as_ref(), Some(&frame));
                assert_eq!(stale.query, queried.query);
                let hidden = command(&worker, Command::Inspect(false));
                assert!(hidden.inspection.is_none());
                assert_eq!(hidden.frame.as_ref(), Some(&frame));
            }
        }
        session.submit(rev, human, response.clone()).unwrap();
        worker
            .send(Command::Submit {
                revision: rev,
                response,
            })
            .unwrap();
    }
    advance_local(&mut session, human);
    assert!(matches!(session.status(), Status::Finished(_)));
    let finished = wait(&worker, |u| u.state == State::Finished);
    assert_eq!(
        finished.frame,
        Some(session.observe_for_payment(human, true).unwrap())
    );
    assert!(seen > 0);
    let saved = command(&worker, Command::Save(output.into()));
    assert!(saved.error.is_none(), "{saved:?}");
    let bytes = std::fs::read(output).unwrap();
    let record: matches::MatchRecording = serde_json::from_slice(&bytes).unwrap();
    matches::verify(&record, &defs).unwrap();
    assert_eq!(
        serde_json::to_vec(&record).unwrap(),
        serde_json::to_vec(session.recording().unwrap()).unwrap()
    );
    let rejected = command(&worker, Command::Save(output.into()));
    assert!(rejected.error.is_some());
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    worker.join().unwrap();
    bytes
}
fn cancel_at_siege(human: Player, incomplete: &Path) {
    let reference = fixture::reference(human);
    let worker = Worker::development(reference.config.clone(), human, || {});
    let mut last = None;
    let mut reached = false;
    for response in fixture::responses(reference, human) {
        let update = wait(&worker, |u| {
            u.frame.as_ref().is_some_and(|f|
            Some(f.revision) != last && matches!(f.status, Status::Decision { actor, control: Control::Human } if actor == human))
        });
        let frame = update.frame.unwrap();
        last = Some(frame.revision);
        if matches!(
            frame.prompt,
            Some(mtg_runner::session::Prompt::SiegeCast(_))
        ) {
            reached = true;
            let q = command(
                &worker,
                Command::Query {
                    revision: frame.revision,
                    query: Query::SiegeCast,
                },
            );
            assert!(q.query.is_some());
            let save = command(&worker, Command::Save(incomplete.into()));
            assert!(save.error.is_some());
            assert!(!incomplete.exists());
            let pid = worker.child_process_id().expect("actual U02 process");
            worker.cancel();
            let cancelled = worker.snapshot();
            assert_eq!(cancelled.state, State::Cancelled);
            assert!(
                cancelled.frame.is_none()
                    && cancelled.query.is_none()
                    && cancelled.inspection.is_none()
            );
            assert!(
                worker
                    .send(Command::Submit {
                        revision: frame.revision,
                        response
                    })
                    .is_err()
            );
            worker.join().unwrap();
            assert!(
                !std::path::PathBuf::from(format!("/proc/{pid}")).exists(),
                "child running/zombie after cancellation"
            );
            break;
        }
        worker
            .send(Command::Submit {
                revision: frame.revision,
                response,
            })
            .unwrap();
    }
    assert!(reached, "must cancel an actual Siege prompt");
}
#[test]
fn seeded_siege_both_seats_actual_worker_export_rejection_inspection_cancel_and_fresh_recovery() {
    let _shutdown = worker_process::ShutdownGuard;
    let dir = std::env::var_os("MAGIC_M03B_LIVE_ARTIFACTS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("magic-m03b-live-{}", std::process::id()))
        });
    std::fs::create_dir(&dir).unwrap(); // Fresh only; retain even failed runs.
    for human in [Player::One, Player::Two] {
        let baseline = complete(human, false, &dir.join(format!("{human:?}-ordinary.json")));
        let perturbed = complete(human, true, &dir.join(format!("{human:?}-perturbed.json")));
        assert_eq!(
            baseline, perturbed,
            "inspection/rejections changed export bytes"
        );
        cancel_at_siege(human, &dir.join(format!("{human:?}-incomplete.json")));
        // Fresh authoritative Session also reconstructs and finishes after the
        // cancelled process is reaped, then a new Worker reaches Siege and ends.
        let recovered_session = fixture::session_record(human, true);
        let recovered = complete(human, false, &dir.join(format!("{human:?}-recovered.json")));
        assert_eq!(baseline, recovered);
        assert_eq!(
            std::fs::read(dir.join(format!("{human:?}-ordinary.json"))).unwrap(),
            baseline,
            "cancellation/recovery must preserve the already published export"
        );
        let recovered_record: matches::MatchRecording = serde_json::from_slice(&recovered).unwrap();
        assert_eq!(recovered_record, recovered_session);
        let c = fixture::coverage(&recovered_record, human);
        assert!(c.cast > 0 && c.paid_cast > 0 && c.decline > 0 && c.mana > 0 && c.taxed > 0);
        std::fs::write(
            dir.join(format!("{human:?}-coverage.json")),
            serde_json::to_vec(
                &serde_json::json!({"seed": recovered_record.config.setup.seed,
                "cast":c.cast,"paid_cast":c.paid_cast,"decline":c.decline,"mana":c.mana,"taxed":c.taxed}),
            )
            .unwrap(),
        )
        .unwrap();
    }
}

// Compile the real form/play shell against the same authored catalogue binding.
// Production sources are included by path, never copied or rewritten.
#[cfg(feature = "gui-tests")]
pub use mtg_desktop::decisions;
#[cfg(feature = "gui-tests")]
#[allow(dead_code)]
#[path = "../src/play.rs"]
mod play;
#[cfg(feature = "gui-tests")]
#[allow(dead_code)]
#[path = "../src/ui.rs"]
mod ui;

#[cfg(feature = "gui-tests")]
#[test]
fn seeded_paid_siege_play_form_stages_undoes_and_commits_exact_cast() {
    use eframe::egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::NodeT, kittest::Queryable};
    use mtg_core::game::{Action, ResolutionChoice};
    use mtg_runner::session::{Prompt, Response};
    let _shutdown = worker_process::ShutdownGuard;
    // Both human seats reach this form by replaying only real Session inputs.
    for human in [Player::One, Player::Two] {
        let record = fixture::reference(human);
        let worker = Worker::development(record.config.clone(), human, || {});
        let responses = fixture::responses(record, human);
        let mut last = None;
        let mut at = None;
        for (i, response) in responses.iter().enumerate() {
            let u = wait(&worker, |u| {
                u.frame.as_ref().is_some_and(|f|
                Some(f.revision) != last && matches!(f.status, Status::Decision { actor, control: Control::Human } if actor == human))
            });
            let frame = u.frame.unwrap();
            last = Some(frame.revision);
            if let (
                Some(Prompt::SiegeCast(p)),
                Response::Game(Action::Resolve {
                    choice: ResolutionChoice::TapMana { source, mana },
                }),
            ) = (&frame.prompt, response)
            {
                assert!(p.cost.generic > 0);
                let mana_prompt = p.mana_sources.iter().find(|s| s.source == *source).unwrap();
                assert_eq!(mana_prompt.amount, 1);
                assert_eq!(
                    p.mana_sources.first().unwrap().source,
                    *source,
                    "first equal-cost Mountain is the bounded policy's chosen source"
                );
                assert!(mana_prompt.choices.contains(mana));
                assert!(p.cost.mana_payment(p.available).is_none());
                at = Some((i, frame.clone(), *source, *mana));
                break;
            }
            worker
                .send(Command::Submit {
                    revision: frame.revision,
                    response: response.clone(),
                })
                .unwrap();
        }
        let (i, before, source, mana) = at.expect("taxed real Siege mana choice");
        let Some(Prompt::SiegeCast(siege)) = &before.prompt else {
            unreachable!()
        };
        let revision = before.revision;
        let app = play::PlayApp::siege_test_worker(worker, human);
        let mut h = Harness::builder()
            .with_size([1500.0, 1600.0])
            .with_context_setup(ui::configure)
            .build_ui_state(|ui, app: &mut play::PlayApp| app.show(ui), app);
        h.run();
        let click = |h: &mut Harness<'_, play::PlayApp>, label: &str| {
            h.get_by_role_and_label(Role::Button, label)
                .click_accesskit();
            let deadline = Instant::now() + Duration::from_secs(60);
            loop {
                h.run_steps(2);
                let u = h.state().update();
                assert_ne!(u.state, State::Failed, "{u:?}");
                assert!(u.error.is_none(), "{u:?}");
                if !h.state().is_busy() {
                    break;
                }
                assert!(Instant::now() < deadline, "worker response timeout");
                thread::sleep(Duration::from_millis(1));
            }
        };
        click(&mut h, "Cast transformed");
        assert!(
            h.get_by_role_and_label(Role::Button, "Confirm payment")
                .accesskit_node()
                .is_disabled()
        );
        let label = format!("Mountain (#{}): Add {mana:?}", source.0);
        click(&mut h, &label);
        assert_eq!(h.state().update().frame.as_ref(), Some(&before));
        let Some(Prompt::ManaPayment(funded)) = h.state().update().query.clone() else {
            panic!("missing projected mana")
        };
        assert!(funded.cost.mana_payment(funded.available).is_some());
        assert!(
            !h.get_by_role_and_label(Role::Button, "Confirm payment")
                .accesskit_node()
                .is_disabled()
        );
        click(&mut h, "Undo last mana ability");
        assert!(
            h.get_by_role_and_label(Role::Button, "Confirm payment")
                .accesskit_node()
                .is_disabled()
        );
        click(&mut h, &label);
        click(&mut h, "Back to actions");
        assert_eq!(h.state().update().frame.as_ref(), Some(&before));
        assert!(h.state().update().query.is_none() && h.state().update().payment_draft.is_none());
        click(&mut h, "Cast transformed");
        click(&mut h, &label);
        assert!(matches!(
            responses.get(i + 1),
            Some(Response::Game(Action::ResolveSiege { cast: true, .. }))
        ));
        click(&mut h, "Confirm payment");
        assert!(h.state().update().frame.as_ref().unwrap().revision > revision);
        let expected = record
            .events
            .iter()
            .find_map(|event| {
                let matches::Event::Game(game) = event else {
                    return None;
                };
                game.case.decisions.iter().enumerate().find_map(|(j, d)| {
                    // Exact prompt identity avoids matching a later cast in another game.
                    (game.checkpoints[j]
                        .siege_cast_prompt
                        .as_ref()
                        .is_some_and(|prior| {
                            prior.card == siege.card
                                && prior.available == funded.available
                                && prior.cost == funded.cost
                        })
                        && d.actor == human
                        && matches!(d.action, Action::ResolveSiege { cast: true, .. }))
                    .then_some(game.checkpoints[j + 1].observations[human.index()].clone())
                })
            })
            .expect("reference post-cast observation");
        // Next actor may already have passed via the bot; spell identity and
        // face must still be the actual transformed back on the stack.
        let actual = h
            .state()
            .update()
            .frame
            .as_ref()
            .unwrap()
            .game
            .as_ref()
            .unwrap();
        assert_eq!(actual.stack, expected.stack);
        assert_eq!(
            actual.mana, expected.mana,
            "cast must spend the exact refreshed payment"
        );
        assert_eq!(actual.state.public_objects, expected.state.public_objects);
        assert!(actual.siege_cast.is_none());
        assert!(
            actual
                .state
                .public_objects
                .iter()
                .any(|o| o.card == "back" && o.zone == mtg_core::Zone::Stack)
        );
        h.state_mut().cancel();
        let deadline = Instant::now() + Duration::from_secs(60);
        while !h.state().is_stopped() {
            h.run_steps(2);
            assert!(Instant::now() < deadline, "GUI worker cancellation timeout");
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(h.state().update().state, State::Cancelled);
    }
}
