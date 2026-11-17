//! Last-controller death triggers and owner-based graveyard replacements.
#[path = "common/supplier_control_overlap.rs"]
mod scenarios;
use mtg_replay::rules;

#[test]
fn overlapping_replacements_are_chosen_by_the_last_controller_before_exile() {
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/supplier-control-overlap")
            .join(format!("{}.json", case.name));
        let frozen: rules::Case = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, frozen);
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record, rules::execute(&case, &defs).unwrap());
    }
}
