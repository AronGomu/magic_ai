//! Bind the five new definitions and require all prior content to remain exact.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    for name in [
        "Fracturing Gust",
        "Witch Hunt",
        "Guardian Automaton",
        "Darksteel Gargoyle",
        "Ornithopter",
    ] {
        prior.remove(name).unwrap();
    }
    let previous = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        previous,
        "8f8ce0331d7da9a8725ce81923ab9edd9d86d308051a21dd776a1a9bd2233a0b"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 37);
    println!(
        "{}",
        serde_json::json!({"prior_turns": previous, "turns": mtg_replay::hash(&defs).unwrap(),
        "engine": mtg_replay::rules::engine_source_hash(),
        "damage": mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()})
    );
}
