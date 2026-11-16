//! Draw watchers are empty on all registered cards in this prerequisite.
fn main() {
    let turns = mtg_replay::hash(&mtg_cards::turn_scenario_definitions()).unwrap();
    let damage = mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap();
    assert_eq!(
        turns,
        "21833a9a0274d026ce0f19ef3032ed43c1bc4e7ba4b15d2689263b7f409bf82b"
    );
    assert_eq!(
        damage,
        "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 31);
    println!(
        "{}",
        serde_json::json!({"turns":turns,"damage":damage,"engine":mtg_replay::rules::engine_source_hash()})
    );
}
