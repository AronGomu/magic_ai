//! The controlled three-card delta leaves every previous definition unchanged.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    for name in ["Glowing One", "Infesting Radroach", "Goblin Piker"] {
        prior.remove(name).unwrap();
    }
    let previous = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        previous,
        "1984989b9e8b0104138880e13cda400f13a74b5b10b97e5b6656d2efd6af7000"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 39);
    println!(
        "{}",
        serde_json::json!({"prior_turns":previous,"turns":mtg_replay::hash(&defs).unwrap(),"engine":mtg_replay::rules::engine_source_hash(),"damage":mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()})
    );
}
