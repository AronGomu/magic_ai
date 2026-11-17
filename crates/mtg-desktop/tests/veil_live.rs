//! Compile the exact Worker/selection sources with a test-only catalogue binding.
//! No test transport, copied command loop or desktop runtime edits. The public
//! worker constructor otherwise has no way to inject authored mechanic definitions.
extern crate mtg_cards as production_cards;
extern crate self as mtg_cards;
pub use production_cards::*;
pub fn turn_scenario_definitions() -> mtg_core::game::Definitions {
    fixture::definitions()
}
#[path = "../../mtg-runner/tests/common/veil.rs"]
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
fn complete(human: Player, perturb: bool, output: &Path) -> (Vec<u8>, usize) {
    let worker = Worker::development(fixture::config(human), human, || {});
    let mut last = None;
    let mut restricted = 0;
    for response in fixture::responses(human) {
        let update = wait(&worker, |u| {
            u.frame.as_ref().is_some_and(|f| {
                Some(f.revision) != last
                    && matches!(
                        f.status,
                        Status::Decision {
                            actor,
                            control: Control::Human
                        } if actor == human
                    )
            })
        });
        let frame = update.frame.unwrap();
        let rev = frame.revision;
        last = Some(rev);
        if let Some((spell, protected)) = fixture::protected_counter(&frame, &response, human) {
            restricted += 1;
            let queried = command(
                &worker,
                Command::Query {
                    revision: rev,
                    query: Query::TargetedCast(spell),
                },
            );
            assert!(queried.error.is_none());
            assert_eq!(queried.frame.as_ref(), Some(&frame));
            fixture::assert_legal(queried.query.as_ref().unwrap(), &frame, protected, human);
            if perturb {
                let inspected = command(&worker, Command::Inspect(true));
                assert_eq!(inspected.frame.as_ref(), Some(&frame));
                assert_eq!(inspected.query, queried.query);
                assert!(inspected.inspection.is_some());
                assert_eq!(
                    inspected
                        .inspection
                        .as_ref()
                        .unwrap()
                        .game
                        .as_ref()
                        .unwrap()
                        .uncounterable_players,
                    frame.game.as_ref().unwrap().uncounterable_players
                );
                for (revision, reply) in [
                    (rev, fixture::invalid_target(&response, protected)),
                    (rev - 1, response.clone()),
                ] {
                    let rejected = command(
                        &worker,
                        Command::Submit {
                            revision,
                            response: reply,
                        },
                    );
                    assert!(rejected.error.is_some());
                    assert_eq!(rejected.frame.as_ref(), Some(&frame));
                    assert_eq!(rejected.query, queried.query);
                    assert!(rejected.saved.is_none());
                }
                let stale = command(
                    &worker,
                    Command::Query {
                        revision: rev - 1,
                        query: Query::TargetedCast(spell),
                    },
                );
                assert!(stale.error.as_ref().unwrap().contains("stale"));
                assert_eq!(stale.frame.as_ref(), Some(&frame));
                assert_eq!(stale.query, queried.query);
                let inspected = command(&worker, Command::Inspect(false));
                assert!(inspected.inspection.is_none());
                assert_eq!(inspected.frame.as_ref(), Some(&frame));
            }
        }
        worker
            .send(Command::Submit {
                revision: rev,
                response,
            })
            .unwrap();
    }
    wait(&worker, |u| u.state == State::Finished);
    assert!(restricted > 0, "no protected counter target exercised");
    let saved = command(&worker, Command::Save(output.into()));
    assert!(saved.error.is_none(), "{saved:?}");
    let bytes = std::fs::read(output).unwrap();
    let recording: matches::MatchRecording = serde_json::from_slice(&bytes).unwrap();
    matches::verify(&recording, &fixture::definitions()).unwrap();
    let rejected = command(&worker, Command::Save(output.into()));
    assert!(rejected.error.is_some());
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    worker.join().unwrap();
    (bytes, restricted)
}
#[test]
fn veil_live_legal_counter_queries_rejections_and_inspection_preserve_verified_export() {
    let retained = std::env::var_os("MAGIC_VEIL_LIVE_ARTIFACTS");
    let dir = retained
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("magic-veil-live-{}", std::process::id()))
        });
    std::fs::create_dir(&dir).unwrap();
    for human in [Player::One, Player::Two] {
        let seat = dir.join(format!("{human:?}"));
        std::fs::create_dir(&seat).unwrap();
        let (a, count) = complete(human, false, &seat.join("ordinary.json"));
        let (b, rejected) = complete(human, true, &seat.join("rejected-inspected.json"));
        assert_eq!(a, b);
        assert_eq!(count, rejected);
        std::fs::write(seat.join("counts.json"),serde_json::to_vec(&serde_json::json!({"restricted_choices":count,"rejected_target_and_stale_pairs":rejected})).unwrap()).unwrap();
    }
    if retained.is_none() {
        std::fs::remove_dir_all(dir).unwrap();
    }
}
