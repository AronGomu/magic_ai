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
    assert_eq!(recording.schema, 42);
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
    changed.engine_source_hash = "old-m01-source".into();
    assert!(rules::verify(&changed, &defs).is_err());
}
