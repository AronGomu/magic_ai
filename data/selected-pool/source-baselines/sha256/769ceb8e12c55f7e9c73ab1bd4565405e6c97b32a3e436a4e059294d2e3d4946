//! Prove that removing the Supplier definition restores the prior catalogue.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    prior.remove("Stitcher's Supplier").unwrap();
    let prior_hash = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        prior_hash,
        "3321b4df669b816bec440d25ed1fde0257b8740523ab68cf3545049aba50a214"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 34);
    println!(
        "{}",
        serde_json::json!({
            "prior_turns": prior_hash,
            "turns": mtg_replay::hash(&defs).unwrap(),
            "engine": mtg_replay::rules::engine_source_hash(),
            "damage": mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()
        })
    );
}
