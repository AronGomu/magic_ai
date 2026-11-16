#[path = "common/bowmasters_boundaries.rs"]
mod scenarios;
#[test]
fn real_turn_draw_boundaries_and_zombie_army_replay() {
    let defs = mtg_cards::turn_scenario_definitions();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for case in scenarios::cases(&defs) {
        let saved: mtg_replay::rules::Case = serde_json::from_slice(
            &std::fs::read(root.join(format!("fixtures/bowmasters-boundaries/{}.json", case.name)))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(case, saved);
        let record = mtg_replay::rules::execute(&case, &defs).unwrap();
        mtg_replay::rules::verify(&record, &defs).unwrap();
        assert_eq!(record, mtg_replay::rules::execute(&case, &defs).unwrap());
        if let Some(index) = record.checkpoints.iter().position(|c| {
            c.observations[0]
                .turn
                .as_ref()
                .unwrap()
                .draws_this_draw_step
                != [0; 2]
        }) {
            let mut corrupt = record.clone();
            corrupt.checkpoints[index].observations[0]
                .turn
                .as_mut()
                .unwrap()
                .draws_this_draw_step = [0; 2];
            assert!(mtg_replay::rules::verify(&corrupt, &defs).is_err());
        }
        if case.name == "bowRetainsZombieArmy" {
            for seat in 0..2 {
                let mut corrupt = record.clone();
                let token = corrupt.checkpoints.last_mut().unwrap().observations[seat]
                    .state
                    .public_objects
                    .iter_mut()
                    .find(|o| o.card == "Zombie Army Token")
                    .unwrap();
                assert!(token.added_subtypes.remove("Orc"));
                assert!(mtg_replay::rules::verify(&corrupt, &defs).is_err());
            }
        }
    }
}
