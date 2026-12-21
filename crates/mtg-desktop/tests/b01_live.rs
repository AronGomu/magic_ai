//! B01 through the U02 process/helper boundary. No windows or host input.
use mtg_core::Player;
use mtg_desktop::live::{Command, State, Update, Worker};
use mtg_runner::{
    matches::{self, Config, Event, MatchRecording},
    session::{Control, Response, Status},
};
use std::{
    path::Path,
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
        assert!(Instant::now() < deadline, "B01 worker timeout: {update:?}");
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn complete(reference: &MatchRecording, human: Player, inspect: bool, output: &Path) -> Vec<u8> {
    let worker = Worker::development(reference.config.clone(), human, || {});
    let responses: Vec<_> = reference
        .events
        .iter()
        .flat_map(|event| match event {
            Event::Decision { actor, action } if *actor == human => {
                vec![Response::Match(action.clone())]
            }
            Event::Game(game) => game
                .case
                .decisions
                .iter()
                .filter(|d| d.actor == human)
                .map(|d| Response::Game(d.action.clone()))
                .collect(),
            _ => vec![],
        })
        .collect();
    let mut revision = None;
    for response in responses {
        let update = wait(&worker, |u| {
            u.frame.as_ref().is_some_and(|f| {
                Some(f.revision) != revision
                    && matches!(f.status,
                Status::Decision { actor, control: Control::Human } if actor == human)
            })
        });
        assert!(update.error.is_none(), "{:?}", update.error);
        let frame = update.frame.unwrap();
        revision = Some(frame.revision);
        if inspect {
            for enabled in [true, false] {
                let ack = worker.send(Command::Inspect(enabled)).unwrap();
                let update = wait(&worker, |u| u.acknowledged >= ack);
                assert_eq!(update.frame.as_ref(), Some(&frame));
                let sideboarding = matches!(
                    response,
                    Response::Match(mtg_policy::match_play::Action::Sideboard { .. })
                );
                assert_eq!(update.inspection.is_some(), enabled && !sideboarding);
            }
            let ack = worker
                .send(Command::Submit {
                    revision: frame.revision + 1,
                    response: response.clone(),
                })
                .unwrap();
            let rejected = wait(&worker, |u| u.acknowledged >= ack);
            assert!(rejected.error.is_some());
            assert_eq!(rejected.frame.as_ref(), Some(&frame));
        }
        worker
            .send(Command::Submit {
                revision: frame.revision,
                response,
            })
            .unwrap();
    }
    let finished = wait(&worker, |u| u.state == State::Finished);
    assert!(finished.error.is_none());
    assert_eq!(
        finished.frame.unwrap().match_view.wins,
        reference.result.wins
    );
    let ack = worker.send(Command::Save(output.to_path_buf())).unwrap();
    let saved = wait(&worker, |u| u.acknowledged >= ack);
    assert!(saved.error.is_none(), "{:?}", saved.error);
    worker.join().unwrap();
    let bytes = std::fs::read(output).unwrap();
    let mut record: MatchRecording = serde_json::from_slice(&bytes).unwrap();
    matches::verify(&record, &mtg_cards::turn_scenario_definitions()).unwrap();
    // Human provenance differs honestly. Every action/checkpoint/tape/result is
    // equal to headless; inspection comparisons below normalize nothing.
    for (actual, expected) in record.events.iter_mut().zip(&reference.events) {
        if let (Event::Game(a), Event::Game(b)) = (actual, expected) {
            assert!(a.case.source.engine.contains("human/bot"));
            a.case.source = b.case.source.clone();
            a.case.name = b.case.name.clone();
        }
    }
    assert_eq!(&record, reference);
    bytes
}
#[test]
fn featured_both_human_seats_share_headless_policy_and_inspection_invariant_exports() {
    let retained = std::env::var_os("MAGIC_B01_WORKER_ARTIFACTS");
    let dir = retained
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("magic-b01-worker-{}", std::process::id()))
        });
    std::fs::create_dir(&dir).unwrap();
    let mut config: Config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/featured-izzet-mirror.json"
    ))
    .unwrap();
    config.setup.seed = 7;
    let reference =
        matches::play_development(config, &mtg_cards::turn_scenario_definitions()).unwrap();
    std::fs::write(
        dir.join("headless.json"),
        serde_json::to_vec(&reference).unwrap(),
    )
    .unwrap();
    for human in [Player::One, Player::Two] {
        let ordinary = complete(
            &reference,
            human,
            false,
            &dir.join(format!("{human:?}-ordinary.json")),
        );
        let inspected = complete(
            &reference,
            human,
            true,
            &dir.join(format!("{human:?}-inspected-rejected.json")),
        );
        assert_eq!(ordinary, inspected);
    }
    if retained.is_none() {
        std::fs::remove_dir_all(dir).unwrap();
    }
}
