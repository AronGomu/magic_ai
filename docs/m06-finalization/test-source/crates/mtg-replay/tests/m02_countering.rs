//! Authored mechanic recording, not a native original translation.
use mtg_core::{Player, game::*};
use mtg_replay::rules::{self, Case};
fn definitions() -> Definitions {
    Definitions::from([
        (
            "damage".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "counter".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Counter,
            },
        ),
        (
            "grant".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::SpellsCantBeCounteredUntilEndOfTurn],
            },
        ),
    ])
}
#[test]
fn m02_replays_grant_counter_failure_and_ordinary_damage_and_rejects_tampering() {
    let case: Case =
        serde_json::from_str(include_str!("../../../fixtures/m02/grantAboveCounter.json")).unwrap();
    let defs = definitions();
    let recording = rules::execute(&case, &defs).unwrap();
    assert_eq!(recording.schema, mtg_replay::rules::SCHEMA_VERSION);
    assert_eq!(rules::execute(&case, &defs).unwrap(), recording);
    rules::verify(&recording, &defs).unwrap();
    let checkpoint = &recording.checkpoints[7];
    assert_eq!(
        checkpoint.observations[0].uncounterable_players,
        std::collections::BTreeSet::from([Player::One])
    );
    assert_eq!(
        checkpoint.observations[0].uncounterable_players,
        checkpoint.observations[1].uncounterable_players
    );
    let mut changed = recording.clone();
    changed.checkpoints[7].observations[0]
        .uncounterable_players
        .clear();
    assert!(rules::verify(&changed, &defs).is_err());
    let mut changed = recording.clone();
    changed.case.decisions[4].action = Action::Pass;
    assert!(rules::verify(&changed, &defs).is_err());
    let mut changed = recording.clone();
    let legacy: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/m02/priorM01Identity.json")).unwrap();
    changed.engine_source_hash = legacy["engine_source_hash"].as_str().unwrap().into();
    assert_eq!(changed.schema, mtg_replay::rules::SCHEMA_VERSION);
    assert_eq!(changed.content_hash, recording.content_hash);
    assert_ne!(changed.engine_source_hash, recording.engine_source_hash);
    assert_eq!(
        rules::verify(&changed, &defs).unwrap_err(),
        "incompatible rules recording version, engine source, or content"
    );
    let mut changed = recording.clone();
    changed.content_hash = "prior-content".into();
    assert_eq!(
        rules::verify(&changed, &defs).unwrap_err(),
        "incompatible rules recording version, engine source, or content"
    );
}

#[test]
fn m02_rejects_actual_prior_schema42_recording_when_supplied() {
    // The historical fixture remains external/read-only; no migration or relabeling.
    if let Some(path) = std::env::var_os("MAGIC_M02_OLD_MATCH") {
        use sha2::{Digest, Sha256};
        let bytes = std::fs::read(path).unwrap();
        let identity: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/m02/priorM01Identity.json"))
                .unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            identity["original_sha256"].as_str().unwrap()
        );
        let old: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let mut count = 0;
        for event in old["events"].as_array().unwrap() {
            if let Some(game) = event.get("Game") {
                let recording: rules::Recording = serde_json::from_value(game.clone()).unwrap();
                assert_eq!(recording.schema, 42);
                assert_eq!(
                    recording.engine_source_hash,
                    identity["engine_source_hash"].as_str().unwrap()
                );
                let error = rules::verify(&recording, &definitions()).unwrap_err();
                assert!(
                    error.contains("schema 42")
                        && error.contains(&format!("expected {}", rules::SCHEMA_VERSION))
                );
                count += 1;
            }
        }
        assert!(count > 0);
    }
}
