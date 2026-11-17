//! The controlled three-card delta leaves every previous definition unchanged.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    for name in ["Glowing One", "Infesting Radroach"] {
        prior
            .set_combat_damage_player_abilities(name, vec![])
            .unwrap();
    }
    let previous = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        previous,
        "317015d0ed33e13a10be1e02529c625b466c78c02cab4f1a6e3b830bbfdc99b8"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 40);
    println!(
        "{}",
        serde_json::json!({"prior_turns":previous,"turns":mtg_replay::hash(&defs).unwrap(),"engine":mtg_replay::rules::engine_source_hash(),"damage":mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()})
    );
}
