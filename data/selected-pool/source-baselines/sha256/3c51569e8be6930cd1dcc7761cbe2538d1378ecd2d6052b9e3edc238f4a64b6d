//! The new catalogue adds only Bowmasters and its token, including printed subtypes.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    assert!(prior.remove("Orcish Bowmasters").is_some());
    assert!(prior.remove("Orc Army Token").is_some());
    let prior_hash = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        prior_hash,
        "21833a9a0274d026ce0f19ef3032ed43c1bc4e7ba4b15d2689263b7f409bf82b"
    );
    let damage = mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap();
    assert_eq!(
        damage,
        "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 32);
    println!(
        "{}",
        serde_json::json!({"prior_turns":prior_hash, "turns":mtg_replay::hash(&defs).unwrap(), "damage":damage, "engine":mtg_replay::rules::engine_source_hash()})
    );
}
