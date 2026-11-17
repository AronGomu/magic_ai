//! Real Siege and original companions for the bounded pinned Stifle method.
//! This translates the exercised original branch, not whole-card qualifications.
use mtg_core::{CounterKind, Zone, game::*};
use mtg_replay::rules::{self, Case};
use serde_json::{Value, json};
fn project(v: &View) -> Value {
    let siege = v
        .state
        .public_objects
        .iter()
        .find(|o| o.card == "Invasion of Kaladesh")
        .unwrap();
    let token = v
        .creatures
        .iter()
        .filter(|c| {
            v.state
                .public_objects
                .iter()
                .any(|o| o.id == c.object && o.card == "Thopter Token")
        })
        .map(|c| json!({"power":c.power,"toughness":c.toughness,"damage":c.damage}))
        .collect::<Vec<_>>();
    let mut grave = v
        .state
        .public_objects
        .iter()
        .filter(|o| o.zone == Zone::Graveyard)
        .map(|o| o.card.clone())
        .collect::<Vec<_>>();
    grave.sort();
    json!({"siege_zone":siege.zone,"defense":siege.counters.get(&CounterKind::Defense).copied().unwrap_or(0),"protector":v.battles.iter().find(|b|b.object==siege.id).map(|b|b.protector),"thopters":token,"graveyard":grave,"stack_size":v.stack.len(),"step":v.turn.as_ref().unwrap().step})
}
#[test]
fn m03_pinned_kaladesh_stifle_original_replays_both_views_and_defense_lifetime() {
    let defs: Definitions = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/kaladesh-definitions.json"
    ))
    .unwrap();
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/kaladesh-case.json"
    ))
    .unwrap();
    let r = rules::execute(&case, &defs).unwrap();
    rules::verify(&r, &defs).unwrap();
    assert_eq!(rules::execute(&case, &defs).unwrap(), r);
    let mut stages = serde_json::Map::new();
    for cp in &r.checkpoints {
        assert_eq!(
            cp.observations[0].state.public_objects,
            cp.observations[1].state.public_objects
        );
        assert_eq!(cp.observations[0].battles, cp.observations[1].battles);
        let v = &cp.observations[0];
        if !v
            .state
            .public_objects
            .iter()
            .any(|o| o.card == "Invasion of Kaladesh")
        {
            continue;
        }
        let p = project(v);
        if p["siege_zone"] == "Battlefield"
            && p["defense"] == 4
            && p["thopters"].as_array().unwrap().len() == 1
            && v.stack.is_empty()
        {
            stages.insert("entered".into(), p.clone());
        }
        if p["siege_zone"] == "Battlefield"
            && p["defense"] == 0
            && v.stack.len() == 1
            && v.stack[0].kind.is_triggered_ability()
        {
            stages.insert("defeated".into(), p.clone());
        }
        if p["siege_zone"] == "Battlefield" && p["defense"] == 0 && v.stack.len() == 2 {
            stages.insert("stifle".into(), p.clone());
        }
    }
    stages.insert(
        "final".into(),
        project(&r.checkpoints.last().unwrap().observations[0]),
    );
    assert_eq!(stages.len(), 4);
    assert_eq!(stages["final"]["siege_zone"], "Graveyard");
    assert_eq!(
        stages["final"]["thopters"],
        json!([{"power":1,"toughness":1,"damage":0}])
    );
    let defeated = r
        .checkpoints
        .iter()
        .find(|c| {
            c.observations[0].stack.len() == 1
                && matches!(
                    c.observations[0].stack[0].kind,
                    SpellKind::TriggeredAbility { .. }
                )
                && c.observations[0].battles.iter().any(|b| b.defense == 0)
                && !c.cast_prompts.is_empty()
        })
        .unwrap();
    assert!(defeated.cast_prompts.iter().any(|p| {
        p.targets
            .contains(&Target::Object(defeated.observations[0].stack[0].object))
    }));
    if let Some(output) = std::env::var_os("MAGIC_M03_ORIGINAL_RUST") {
        use std::io::Write;
        let out = std::path::PathBuf::from(output);
        std::fs::create_dir_all(&out).unwrap();
        let result = json!({"original_method":"testDefeatedStifle","stages":stages,"both_observations_checked":true,"recording":r,"probe_sha256":probe_sha256(),"input_sha256":sha_bytes(include_bytes!("../../../fixtures/m03-native/kaladesh-case.json")),"definitions_sha256":sha_bytes(include_bytes!("../../../fixtures/m03-native/kaladesh-definitions.json"))});
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(out.join("testDefeatedStifle.json"))
            .unwrap()
            .write_all(serde_json::to_string_pretty(&result).unwrap().as_bytes())
            .unwrap();
    }
}

fn sha_bytes(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}
fn probe_sha256() -> String {
    sha_bytes(include_bytes!("m03_originals.rs"))
}
#[test]
fn m03_authored_native_paid_damage_domains_replay() {
    let defs: Definitions = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/domains-definitions.json"
    ))
    .unwrap();
    let case: Case = serde_json::from_str(include_str!(
        "../../../fixtures/m03-native/domains-case.json"
    ))
    .unwrap();
    let r = rules::execute(&case, &defs).unwrap();
    rules::verify(&r, &defs).unwrap();
    assert_eq!(rules::execute(&case, &defs).unwrap(), r);
    for cp in &r.checkpoints {
        assert_eq!(
            cp.observations[0].state.public_objects,
            cp.observations[1].state.public_objects
        );
        assert_eq!(cp.observations[0].battles, cp.observations[1].battles);
    }
}
