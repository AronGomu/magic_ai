//! The hybrid representation must not change any existing card definition.
fn main() {
    let content = mtg_replay::hash(&mtg_cards::turn_scenario_definitions()).unwrap();
    assert_eq!(
        content,
        "8f8ce0331d7da9a8725ce81923ab9edd9d86d308051a21dd776a1a9bd2233a0b"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 36);
    println!(
        "{}",
        serde_json::json!({
            "prior_turns": content, "turns": content,
            "engine": mtg_replay::rules::engine_source_hash(),
            "damage": mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap(),
        })
    );
}
