//! Bind the three new definitions and require all prior content to remain exact.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    for name in ["Dauthi Voidwalker", "Balduvian Bears", "Cancel"] {
        prior.remove(name).unwrap();
    }
    let previous = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        previous,
        "64a1bcf902fea448cbbd01b5f33acbcd4b3912d3fe07a6376eead432c6387c36"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 38);
    println!(
        "{}",
        serde_json::json!({"prior_turns": previous, "turns": mtg_replay::hash(&defs).unwrap(),
        "engine": mtg_replay::rules::engine_source_hash(),
        "damage": mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()})
    );
}
