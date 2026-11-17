//! Prove the content delta is exactly the newly registered Surgical definition.
fn main() {
    let definitions = mtg_cards::turn_scenario_definitions();
    let mut prior = definitions.clone();
    assert!(prior.remove("Surgical Extraction").is_some());
    let prior_hash = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        prior_hash,
        "965d5b8cb95f06ff83898abb455c4517e807d764b99ee3afd6919c3202612f50"
    );
    let damage = mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap();
    assert_eq!(
        damage,
        "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 30);
    println!(
        "{}",
        serde_json::json!({
            "prior_turns":prior_hash,"turns":mtg_replay::hash(&definitions).unwrap(),
            "damage":damage,"engine":mtg_replay::rules::engine_source_hash(),
        })
    );
}
