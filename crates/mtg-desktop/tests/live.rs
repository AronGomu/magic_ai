use mtg_core::Player;
use mtg_desktop::live::{Command, State, Update, Worker};
use mtg_runner::{
    matches::{self, Config, Event},
    session::{Control, Response, Status},
};
use std::{
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};
fn config() -> Config {
    serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap()
}
fn wait(worker: &Worker, predicate: impl Fn(&Update) -> bool) -> Update {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let update = worker.snapshot();
        if predicate(&update) {
            return update;
        }
        assert!(Instant::now() < deadline, "worker timeout: {update:?}");
        thread::sleep(Duration::from_millis(2));
    }
}
fn complete(inspect: bool, reject: bool, output: &std::path::Path) -> Vec<u8> {
    static RECORD: OnceLock<matches::MatchRecording> = OnceLock::new();
    let record = RECORD.get_or_init(|| {
        matches::play_development(config(), &mtg_cards::turn_scenario_definitions()).unwrap()
    });
    let worker = Worker::development(config(), Player::One, || {});
    let mut responses = vec![];
    for event in &record.events {
        match event {
            Event::Decision {
                actor: Player::One,
                action,
            } => responses.push(Response::Match(action.clone())),
            Event::Game(game) => responses.extend(
                game.case
                    .decisions
                    .iter()
                    .filter(|d| d.actor == Player::One)
                    .map(|d| Response::Game(d.action.clone())),
            ),
            _ => (),
        }
    }
    let mut last_revision = None;
    for response in responses {
        let update = wait(&worker, |u| {
            u.frame.as_ref().is_some_and(|f| {
                Some(f.revision) != last_revision
                    && matches!(
                        f.status,
                        Status::Decision {
                            actor: Player::One,
                            control: Control::Human
                        }
                    )
            })
        });
        assert_eq!(update.state, State::Running);
        assert!(update.error.is_none());
        let frame = update.frame.unwrap();
        let rev = frame.revision;
        last_revision = Some(rev);
        if inspect {
            let ack = worker.send(Command::Inspect(true)).unwrap();
            let update = wait(&worker, |u| u.acknowledged >= ack);
            assert_eq!(update.frame.as_ref(), Some(&frame));
            let sideboarding = matches!(
                response,
                Response::Match(mtg_policy::match_play::Action::Sideboard { .. })
            );
            assert_eq!(update.inspection.is_some(), !sideboarding);
            let ack = worker.send(Command::Inspect(false)).unwrap();
            let update = wait(&worker, |u| u.acknowledged >= ack);
            assert!(update.inspection.is_none());
        }
        if reject {
            // Use a current-revision invalid choice, then a stale valid choice.
            // The subsequent complete recording detects hidden/random/log mutation.
            let invalid = match &response {
                Response::Match(_) => Some(Response::Game(mtg_core::game::Action::Pass)),
                Response::Game(mtg_core::game::Action::Mulligan { .. }) => {
                    Some(Response::Game(mtg_core::game::Action::Bottom {
                        cards: vec![],
                    }))
                }
                _ => None,
            };
            for (revision, response) in invalid
                .into_iter()
                .map(|r| (rev, r))
                .chain(std::iter::once((rev + 1, response.clone())))
            {
                let ack = worker.send(Command::Submit { revision, response }).unwrap();
                let update = wait(&worker, |u| u.acknowledged >= ack);
                assert!(update.error.is_some());
                assert_eq!(update.state, State::Running);
                assert_eq!(update.frame.as_ref(), Some(&frame));
            }
        }
        worker
            .send(Command::Submit {
                revision: rev,
                response,
            })
            .unwrap();
    }
    let update = wait(&worker, |u| u.state == State::Finished);
    assert_eq!(update.frame.unwrap().match_view.wins, record.result.wins);
    let ack = worker.send(Command::Save(output.to_path_buf())).unwrap();
    let update = wait(&worker, |u| u.acknowledged >= ack);
    assert!(update.error.is_none(), "{:?}", update.error);
    assert_eq!(update.saved.as_deref(), Some(output));
    let bytes = std::fs::read(output).unwrap();
    use sha2::{Digest, Sha256};
    assert_eq!(update.saved_sha256, Some(Sha256::digest(&bytes).into()));
    let recording = serde_json::from_slice(&bytes).unwrap();
    matches::verify(&recording, &mtg_cards::turn_scenario_definitions()).unwrap();
    let ack = worker.send(Command::Save(output.to_path_buf())).unwrap();
    let update = wait(&worker, |u| u.acknowledged >= ack);
    assert!(update.error.is_some());
    assert_eq!(bytes, std::fs::read(output).unwrap());
    worker.join().unwrap();
    bytes
}
#[test]
fn complete_worker_matches_preserve_bot_choices_and_export_without_overwriting() {
    let dir = std::env::temp_dir().join(format!("magic-live-worker-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = complete(false, false, &dir.join("ordinary.json"));
    let b = complete(true, false, &dir.join("inspected.json"));
    assert_eq!(a, b);
    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        2,
        "temporary export files leaked"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn waits_do_not_republish_and_invalid_commands_and_cancellation_never_save_a_match() {
    let worker = Worker::development(config(), Player::One, || {});
    let first = wait(&worker, |u| u.state == State::Running);
    thread::sleep(Duration::from_millis(60));
    assert_eq!(first.sequence, worker.snapshot().sequence);
    let ack = worker
        .send(Command::Submit {
            revision: first.frame.as_ref().unwrap().revision + 1,
            response: Response::Game(mtg_core::game::Action::Pass),
        })
        .unwrap();
    let update = wait(&worker, |u| u.acknowledged >= ack);
    assert!(update.error.unwrap().contains("stale"));
    assert_eq!(first.frame, update.frame);
    let path = std::env::temp_dir().join(format!("magic-unfinished-{}.json", std::process::id()));
    assert!(!path.exists());
    let ack = worker.send(Command::Save(path.clone())).unwrap();
    let update = wait(&worker, |u| u.acknowledged >= ack);
    assert!(update.error.unwrap().contains("completed"));
    assert!(!path.exists());
    worker.cancel();
    wait(&worker, |u| u.state == State::Cancelled);
    worker.join().unwrap();
    let mut bad = config();
    bad.work_per_decision = 1;
    let worker = Worker::development(bad, Player::Two, || {});
    let update = wait(&worker, |u| u.state == State::Failed);
    assert!(update.error.is_some());
    assert!(update.saved.is_none());
    worker.join().unwrap();
}

#[test]
fn rejected_live_inputs_and_inspection_preserve_the_complete_verified_recording() {
    let retained = std::env::var_os("MAGIC_P03_ARTIFACTS");
    let dir = retained
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("magic-p03-contract-{}", std::process::id()))
        });
    std::fs::create_dir(&dir).unwrap(); // Never overwrite another attempt.
    let ordinary = complete(false, false, &dir.join("ordinary.json"));
    let rejected = complete(true, true, &dir.join("rejected-inspected.json"));
    assert_eq!(ordinary, rejected);
    if retained.is_none() {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn human_choice_cancellation_clears_input_and_new_session_uses_its_own_revision() {
    let worker = Worker::development(config(), Player::One, || {});
    let before = wait(&worker, |u| u.state == State::Running);
    let revision = before.frame.unwrap().revision;
    worker.cancel();
    let cancelled = worker.snapshot();
    assert_eq!(cancelled.state, State::Cancelled);
    assert!(cancelled.frame.is_none());
    assert!(cancelled.query.is_none());
    assert!(cancelled.inspection.is_none());
    assert!(
        worker
            .send(Command::Submit {
                revision,
                response: Response::Game(mtg_core::game::Action::Pass),
            })
            .is_err()
    );
    worker.join().unwrap();
    let next = Worker::development(config(), Player::One, || {});
    let fresh = wait(&next, |u| u.state == State::Running);
    assert!(fresh.error.is_none());
    assert_eq!(fresh.acknowledged, 0);
    assert!(fresh.query.is_none());
    next.join().unwrap();
}

#[test]
fn inspecting_every_revision_preserves_both_bots_prompts_and_recording_bytes() {
    use mtg_runner::session::Session;
    let definitions = mtg_cards::turn_scenario_definitions();
    let start = || Session::development(config(), &definitions, [Control::Bot; 2]).unwrap();
    let (mut reference, mut inspected) = (start(), start());
    let mut decisions = [0; 2];
    for _ in 0..20000 {
        // The extra projection uses the same API as the worker's inspection path.
        let views = inspected.inspect().unwrap();
        assert_eq!(reference.status(), inspected.status());
        match reference.status() {
            Status::Decision { actor, .. } => {
                let plain = reference.observe(actor).unwrap();
                assert!(plain.prompt.is_some());
                assert_eq!(plain, views[actor.index()]);
                assert_eq!(plain, inspected.observe(actor).unwrap());
                decisions[actor.index()] += 1;
            }
            Status::Finished(_) => break,
            Status::Failed(error) => panic!("{error}"),
            Status::Transition => {}
        }
        reference.advance().unwrap();
        inspected.advance().unwrap();
    }
    assert!(decisions.into_iter().all(|n| n > 0));
    let bytes = |s: &Session<'_>| serde_json::to_vec(s.recording().expect("finished")).unwrap();
    assert_eq!(bytes(&reference), bytes(&inspected));
}
