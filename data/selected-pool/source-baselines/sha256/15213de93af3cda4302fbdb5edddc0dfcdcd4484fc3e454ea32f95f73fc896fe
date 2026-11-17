//! Prove the catalogue adds only the justified Reaver/Zombie Army fixture.
fn main() {
    let defs = mtg_cards::turn_scenario_definitions();
    let mut prior = defs.clone();
    prior.remove("Lazotep Reaver").unwrap();
    prior.remove("Zombie Army Token").unwrap();
    let prior_hash = mtg_replay::hash(&prior).unwrap();
    assert_eq!(
        prior_hash,
        "7e37a67fa9f412014b8f219b6103923ebd505f432e81f65f99bf298d1bf28101"
    );
    assert_eq!(mtg_replay::rules::SCHEMA_VERSION, 32);
    let engine = mtg_replay::rules::engine_source_hash();
    assert_eq!(
        engine,
        "e46eb32d632a5b4252b31391d988b362bce39139a0f054e05dbf357247b7748e"
    );
    println!(
        "{}",
        serde_json::json!({"prior_turns":prior_hash,"turns":mtg_replay::hash(&defs).unwrap(),"engine":engine,"damage":mtg_replay::hash(&mtg_cards::damage_scenario_definitions()).unwrap()})
    );
}
