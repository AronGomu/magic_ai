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
            "grant".into(),
            Definition::Spell {
                cost: ManaCost::default(),
                timing: SpellTiming::Instant,
                instructions: vec![Instruction::GrantTargetingRestrictionUntilEndOfTurn {
                    restriction: TargetingRestriction::Hexproof,
                    player: true,
                    permanents: true,
                }],
            },
        ),
    ])
}
#[test]
fn m01_response_records_public_grants_and_rejects_tampered_observation_or_decision() {
    let case: Case =
        serde_json::from_str(include_str!("../../../fixtures/m01/hexproofResponse.json")).unwrap();
    let defs = definitions();
    let recording = rules::execute(&case, &defs).unwrap();
    assert_eq!(recording.schema, mtg_replay::rules::SCHEMA_VERSION);
    rules::verify(&recording, &defs).unwrap();
    let mut legacy = recording.clone();
    legacy.schema = 41;
    let error = rules::verify(&legacy, &defs).unwrap_err();
    assert!(
        error.contains("schema 41")
            && error.contains(&format!("expected {}", mtg_replay::rules::SCHEMA_VERSION))
    );
    assert_eq!(rules::execute(&case, &defs).unwrap(), recording);
    let grants = &recording.checkpoints[5].observations[0].targeting_restrictions;
    assert_eq!(
        grants,
        &recording.checkpoints[5].observations[1].targeting_restrictions
    );
    assert_eq!(
        grants,
        &vec![TargetingGrant {
            target: Target::Player(Player::Two),
            restriction: TargetingRestriction::Hexproof
        }]
    );
    let mut tampered = recording.clone();
    tampered.checkpoints[5].observations[0]
        .targeting_restrictions
        .clear();
    assert!(rules::verify(&tampered, &defs).is_err());
    let mut tampered = recording.clone();
    tampered.case.decisions[0].action = Action::Cast {
        spell: mtg_core::ObjectId(1),
        target: Target::Player(Player::One),
        payment: [0; 6],
    };
    assert!(rules::verify(&tampered, &defs).is_err());
}
