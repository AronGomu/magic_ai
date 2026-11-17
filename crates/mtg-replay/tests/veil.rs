//! Actual registered Veil replay inputs; authored, no original translation credit.
use mtg_replay::rules::{self, Case};
#[test]
fn veil_full_card_replay_binds_history_and_rejects_observation_tampering() {
    let defs = mtg_cards::turn_scenario_definitions();
    for text in [
        include_str!("../../../fixtures/veil/veilNoDraw.json"),
        include_str!("../../../fixtures/veil/veilBlueCounter.json"),
    ] {
        let case: Case = serde_json::from_str(text).unwrap();
        let record = rules::execute(&case, &defs).unwrap();
        assert_eq!(rules::execute(&case, &defs).unwrap(), record);
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record.schema, mtg_replay::rules::SCHEMA_VERSION);
        let last = record.checkpoints.last().unwrap();
        assert_eq!(last.observations[0].uncounterable_players.len(), 1);
        assert_eq!(
            last.observations[0].cast_colors_this_turn,
            last.observations[1].cast_colors_this_turn
        );
        let draw = record.case.name == "veilBlueCounter";
        assert_eq!(
            last.observations[0].state.library_sizes[0],
            if draw { 1 } else { 2 }
        );
        let mut changed = record.clone();
        changed.checkpoints.last_mut().unwrap().observations[0].cast_colors_this_turn =
            Default::default();
        assert!(rules::verify(&changed, &defs).is_err());
    }
}
