#[path = "common/m06.rs"]
mod fixture;
use mtg_core::{
    ObjectId, Player,
    game::{CardType, Color},
};
use mtg_replay::rules;
#[test]
fn paid_runtime_layers_both_observations_and_ordinary_replay() {
    if let Some(out) = std::env::var_os("MAGIC_M06_RUNTIME_OUTPUT") {
        std::fs::create_dir(out).unwrap();
    }
    for caster in [Player::One, Player::Two] {
        let (defs, case, checkpoints, views) = fixture::scenario(caster);
        let record = rules::execute(&case, &defs).unwrap();
        rules::verify(&record, &defs).unwrap();
        assert_eq!(record.schema, rules::SCHEMA_VERSION);
        let mut trace = vec![];
        for (i, index) in checkpoints.iter().enumerate() {
            let cp = &record.checkpoints[*index];
            assert_eq!(cp.observations, views[i]);
            let a = &cp.observations[0].characteristics[&ObjectId(1)];
            let b = &cp.observations[1].characteristics[&ObjectId(1)];
            assert_eq!(a, b);
            assert_eq!(
                a.stats,
                Some(if i == 2 || i == 3 { (1, 1) } else { (2, 2) })
            );
            assert_eq!(
                a.colors,
                if i == 2 || i == 3 {
                    [Color::Blue].into()
                } else {
                    [Color::Green].into()
                }
            );
            assert_eq!(a.abilities.contains("Flying"), i == 1 || i == 3);
            assert!(a.types.contains(&CardType::Creature));
            let state = &cp.observations[0].state;
            trace.push(serde_json::json!({"checkpoint":i,"power":a.stats.unwrap().0,"toughness":a.stats.unwrap().1,"blue":a.colors.contains(&Color::Blue),"green":a.colors.contains(&Color::Green),"flying":a.abilities.contains("Flying"),"frog":a.subtypes.contains("Frog"),"creature":a.types.contains(&CardType::Creature),"tapped_islands":state.public_objects.iter().filter(|o|o.card=="Island"&&o.tapped).count(),"controller":a.controller,"stack_size":cp.observations[0].stack.len()}));
            // Opponent hidden hand/library never enters the new characteristic map.
            let opponent_hand = &cp.observations[1 - caster.index()].state;
            assert!(opponent_hand.own_hand.iter().all(|o| o.owner != caster));
        }
        for side in 0..2 {
            let mut changed = record.clone();
            changed.checkpoints[checkpoints[2]].observations[side]
                .characteristics
                .get_mut(&ObjectId(1))
                .unwrap()
                .colors
                .clear();
            assert!(rules::verify(&changed, &defs).is_err());
        }
        let mut legacy = serde_json::to_value(&record).unwrap();
        legacy["schema"] = serde_json::json!(42);
        for cp in legacy["checkpoints"].as_array_mut().unwrap() {
            for view in cp["observations"].as_array_mut().unwrap() {
                view.as_object_mut().unwrap().remove("characteristics");
            }
        }
        let decoded: rules::Recording = serde_json::from_value(legacy).unwrap();
        assert!(
            rules::verify(&decoded, &defs)
                .unwrap_err()
                .contains("schema-42")
        );
        let mut old = record.clone();
        old.schema = 42;
        assert!(
            rules::verify(&old, &defs)
                .unwrap_err()
                .contains("incompatible")
        );
        if let Some(out) = std::env::var_os("MAGIC_M06_RUNTIME_OUTPUT") {
            let out = std::path::PathBuf::from(out);

            for (name, value) in [
                (
                    format!("case-{caster:?}.json"),
                    serde_json::to_value(&case).unwrap(),
                ),
                (
                    format!("definitions-{caster:?}.json"),
                    serde_json::to_value(&defs).unwrap(),
                ),
                (
                    format!("record-{caster:?}.json"),
                    serde_json::to_value(&record).unwrap(),
                ),
                (format!("trace-{caster:?}.json"), serde_json::json!(trace)),
            ] {
                std::fs::write(out.join(name), serde_json::to_vec_pretty(&value).unwrap()).unwrap();
            }
        }
    }
}
