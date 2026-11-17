//! Bind the new catalogue and prove all prior definitions remain exact.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    prior.remove("Pashalik Mons").unwrap();
    prior.remove("Goblin Token").unwrap();
    let prior_hash = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        prior_hash,
        "b55616eff1b618c763af33b8f48131781b0d173971a597dac30652584aa1513f"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 35);
    println!(
        "{}",
        serde_json::json!({
            "prior_turns": prior_hash,
            "turns": mtg_replay::hash(&defs).unwrap(),
            "engine": mtg_replay::rules::engine_source_hash(),
            "damage": mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap(),
        })
    );
}
