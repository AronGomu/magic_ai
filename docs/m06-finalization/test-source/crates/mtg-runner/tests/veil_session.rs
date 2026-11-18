#[path = "common/veil.rs"]
mod fixture;
use mtg_core::Player;
use mtg_runner::{
    matches,
    session::{Control, Query, Session, Status},
};

fn complete(human: Player, perturb: bool) -> (Vec<u8>, usize) {
    let defs = fixture::definitions();
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session = Session::development(fixture::config(human), &defs, controls).unwrap();
    let mut restricted = 0;
    for response in fixture::responses(human) {
        loop {
            match session.status() {
                Status::Decision {
                    actor,
                    control: Control::Human,
                } if actor == human => break,
                Status::Failed(e) => panic!("{e}"),
                Status::Finished(_) => panic!("finished before scripted input"),
                _ => {
                    session.advance().unwrap();
                }
            }
        }
        let frame = session.observe(human).unwrap();
        let rev = frame.revision;
        if let Some((spell, protected)) = fixture::protected_counter(&frame, &response, human) {
            restricted += 1;
            let before = session.inspect().unwrap();
            let prompt = session
                .query(rev, human, Query::TargetedCast(spell))
                .unwrap();
            fixture::assert_legal(&prompt, &frame, protected, human);
            assert_eq!(session.inspect().unwrap(), before);
            if perturb {
                for (revision, reply) in [
                    (rev, fixture::invalid_target(&response, protected)),
                    (rev - 1, response.clone()),
                ] {
                    assert!(session.submit(revision, human, reply).is_err());
                    assert_eq!(session.inspect().unwrap(), before);
                    assert!(session.recording().is_none());
                }
                assert!(
                    session
                        .query(rev - 1, human, Query::TargetedCast(spell))
                        .unwrap_err()
                        .contains("stale")
                );
                session.advance().unwrap(); // Human wait and repeated inspection are neutral.
                assert_eq!(session.inspect().unwrap(), before);
            }
        }
        session.submit(rev, human, response).unwrap();
        assert_eq!(session.observe(human).unwrap().revision, rev + 1);
    }
    for _ in 0..20000 {
        if matches!(session.status(), Status::Finished(_)) {
            break;
        }
        session.advance().unwrap();
    }
    assert!(
        restricted > 0,
        "fixture did not exercise a legal counter target protected by player grant"
    );
    let recording = session.recording().expect("complete match");
    matches::verify(recording, &defs).unwrap();
    let prior: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/m02/priorM01Identity.json")).unwrap();
    let mut old_runtime = recording.clone();
    old_runtime.engine_source_hash = prior["engine_source_hash"].as_str().unwrap().into();
    assert_eq!(old_runtime.content_hash, recording.content_hash);
    assert_eq!(
        matches::verify(&old_runtime, &defs).unwrap_err(),
        "incompatible match recording"
    );
    let mut legacy = recording.clone();
    let game = legacy
        .events
        .iter_mut()
        .find_map(|e| match e {
            matches::Event::Game(game) => Some(game),
            _ => None,
        })
        .unwrap();
    game.schema = 41;
    let error = matches::verify(&legacy, &defs).unwrap_err();
    assert!(
        error.contains("schema 41")
            && error.contains(&format!("expected {}", mtg_replay::rules::SCHEMA_VERSION))
    );
    for event in &recording.events {
        if let matches::Event::Game(game) = event {
            assert_eq!(game.schema, mtg_replay::rules::SCHEMA_VERSION);
        }
    }
    (serde_json::to_vec(recording).unwrap(), restricted)
}
#[test]
fn veil_both_human_seats_target_protected_spells_and_rejections_preserve_verified_replay() {
    for human in [Player::One, Player::Two] {
        let (ordinary, count) = complete(human, false);
        let (perturbed, rejected) = complete(human, true);
        assert_eq!(count, rejected);
        assert_eq!(
            ordinary, perturbed,
            "inspection/rejections changed complete recording bytes"
        );
        if let Some(root) = std::env::var_os("MAGIC_VEIL_SESSION_ARTIFACTS") {
            use std::io::Write;
            let dir = std::path::PathBuf::from(root).join(format!("{human:?}"));
            std::fs::create_dir(&dir).unwrap();
            for (name, bytes) in [
                ("ordinary.json", &ordinary),
                ("rejected-inspected.json", &perturbed),
            ] {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(dir.join(name))
                    .unwrap()
                    .write_all(bytes)
                    .unwrap();
            }
            std::fs::write(dir.join("counts.json"),serde_json::to_vec(&serde_json::json!({"restricted_choices":count,"rejected_target_and_stale_pairs":rejected})).unwrap()).unwrap();
        }
    }
}
