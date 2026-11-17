#[path = "common/leyline_opening.rs"]
mod scenarios;

#[test]
fn shared_opening_fixtures_are_exact_replayable_and_bind_pending_choices() {
    let defs = mtg_cards::turn_scenario_definitions();
    for case in scenarios::cases(&defs) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/leyline-opening")
            .join(format!("{}.json", case.name));
        let fixture: mtg_replay::rules::Case =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, fixture);
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        for (index, checkpoint) in record.checkpoints.iter().enumerate() {
            if checkpoint.opening_prompt.is_some() {
                let mut changed = record.clone();
                changed.checkpoints[index].opening_prompt = None;
                assert!(mtg_replay::rules::verify(&changed, &defs).is_err());
            }
        }
    }
}
