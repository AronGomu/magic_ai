//! Prove that removing the two replacement cards restores the prior catalogue.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    prior.remove("Rest in Peace").unwrap();
    prior.remove("Leyline of the Void").unwrap();
    let prior_hash = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        prior_hash,
        "019b3c9cdcea89bf6fbce9585db12af0f4f3ad5fc650088c153ea3bf28f117db"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 33);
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
