//! Exactly two new definitions; prior catalogue content is unchanged.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    prior.remove("Zulaport Cutthroat").unwrap();
    prior.remove("Gluttonous Slime").unwrap();
    let previous = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        previous,
        "6258df3d7ad4d1fa16ea5b25d6124007d3ceadc0875049a8ce211cd4b7673540"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 41);
    println!(
        "{}",
        serde_json::json!({"prior_turns":previous,"turns":mtg_replay::hash(&defs).unwrap(),"engine":mtg_replay::rules::engine_source_hash(),"damage":mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()})
    );
}
