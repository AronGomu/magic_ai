//! Last-controller death triggers and owner-based graveyard replacements.
#[path = "common/supplier_control.rs"]
mod scenarios;
use mtg_core::{Player, game::SpellKind};
use mtg_replay::rules;

#[test]
fn exchanged_supplier_replays_and_mills_its_last_controllers_library() {
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/supplier-control")
            .join(format!("{}.json", case.name));
        let frozen: rules::Case = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, frozen);
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
    }
}

#[test]
fn replay_rejects_a_death_trigger_assigned_to_the_card_owner() {
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs).into_iter().take(2) {
        let mut record = rules::execute(&case, &defs).unwrap();
        let checkpoint = record.checkpoints.iter_mut().find(|c| c.observations[0].stack.iter()
            .any(|s| matches!(&s.kind, SpellKind::TriggeredAbility { source_card, .. } if source_card == "Stitcher's Supplier"))).unwrap();
        for view in &mut checkpoint.observations {
            view.stack[0].controller = Player::Two;
        }
        assert!(rules::verify(&record, &defs).is_err());
    }
}
