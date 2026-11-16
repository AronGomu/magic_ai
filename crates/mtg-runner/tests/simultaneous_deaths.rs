#[path = "common/simultaneous_deaths.rs"]
mod scenarios;

#[test]
fn simultaneous_death_fixtures_bind_apnap_last_known_sources_and_replacements() {
    let defs = mtg_cards::turn_scenario_definitions();
    let cases = scenarios::cases(&defs);
    assert_eq!(cases.len(), 9);
    for case in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/simultaneous-deaths")
            .join(format!("{}.json", case.name));
        let frozen: mtg_replay::rules::Case =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(case, frozen);
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        mtg_replay::rules::verify(&record, &defs).unwrap();
        if let Some(index) = record
            .checkpoints
            .iter()
            .position(|c| c.trigger_prompt.is_some())
        {
            let mut bad = record.clone();
            bad.checkpoints[index].trigger_prompt = None;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        if let Some(index) = record
            .checkpoints
            .iter()
            .position(|c| c.trigger_target_prompt.is_some())
        {
            let mut bad = record.clone();
            let prompt = bad.checkpoints[index]
                .trigger_target_prompt
                .as_mut()
                .unwrap();
            prompt.actor = prompt.actor.opponent();
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
        if let Some(index) = record
            .checkpoints
            .iter()
            .position(|c| c.replacement_prompt.is_some())
        {
            let mut bad = record.clone();
            bad.checkpoints[index].replacement_prompt = None;
            assert!(mtg_replay::rules::verify(&bad, &defs).is_err());
        }
    }
}
