//! Authored mechanic recording, not a native original/card qualification.
use mtg_core::{CounterKind, ObjectId, Player, Zone, game::*};
use mtg_replay::rules::{self, Case};
#[test]
fn m03_replays_public_loyalty_defense_and_rejects_counter_tampering() {
    let defs = Definitions::from([
        (
            "walker".into(),
            Definition::Planeswalker {
                subtype: None,
                cost: ManaCost::default(),
                loyalty: 4,
                static_abilities: Default::default(),
            },
        ),
        (
            "battle".into(),
            Definition::NonSiegeBattle {
                cost: ManaCost::default(),
                defense: 3,
            },
        ),
        (
            "bolt".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::Damage { amount: 3 },
            },
        ),
        (
            "heat".into(),
            Definition::Instant {
                cost: ManaCost::default(),
                effect: Effect::DamageToCreatureOrPlaneswalker {
                    amount: DamageAmount::Fixed(2),
                },
            },
        ),
    ]);
    let case: Case =
        serde_json::from_str(include_str!("../../../fixtures/m03/damage.json")).unwrap();
    let recording = rules::execute(&case, &defs).unwrap();
    assert_eq!(rules::execute(&case, &defs).unwrap(), recording);
    rules::verify(&recording, &defs).unwrap();
    let checkpoint = &recording.checkpoints[0];
    let bolt = checkpoint
        .cast_prompts
        .iter()
        .find(|p| p.spell == ObjectId(1))
        .unwrap();
    let heat = checkpoint
        .cast_prompts
        .iter()
        .find(|p| p.spell == ObjectId(2))
        .unwrap();
    assert_eq!(bolt.targets.len(), 4);
    for t in [
        Target::Player(Player::One),
        Target::Player(Player::Two),
        Target::Object(ObjectId(3)),
        Target::Object(ObjectId(4)),
    ] {
        assert!(bolt.targets.contains(&t));
    }
    assert_eq!(heat.targets, vec![Target::Object(ObjectId(3))]);
    let final_views = &recording.checkpoints.last().unwrap().observations;
    assert_eq!(
        final_views[0].state.public_objects,
        final_views[1].state.public_objects
    );
    let walker = final_views[0]
        .state
        .public_objects
        .iter()
        .find(|o| o.id == ObjectId(3))
        .unwrap();
    assert_eq!(walker.counters[&CounterKind::Loyalty], 2);
    assert!(
        final_views[0]
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "battle" && o.zone == Zone::Graveyard)
    );
    let mut changed = recording.clone();
    changed.checkpoints.last_mut().unwrap().observations[0]
        .state
        .public_objects
        .iter_mut()
        .find(|o| o.id == ObjectId(3))
        .unwrap()
        .counters
        .clear();
    assert!(rules::verify(&changed, &defs).is_err());
}
