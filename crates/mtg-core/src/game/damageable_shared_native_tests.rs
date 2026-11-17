//! Actual core target predicates and paid casts for authored native comparisons.
use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn row(g: &Game<'_>, label: &str) -> Value {
    let mut candidates = serde_json::Map::new();
    for (name, effect) in [
        ("Lightning Bolt", Effect::Damage { amount: 3 }),
        (
            "Unholy Heat",
            Effect::DamageToCreatureOrPlaneswalker {
                amount: DamageAmount::Fixed(2),
            },
        ),
    ] {
        let source = targeting::Source::card(g.definitions, Player::One, name);
        let mut valid = casting::legal_targets(g.definitions, &g.snapshot, &source, &effect)
            .into_iter()
            .map(|t| match t {
                Target::Player(p) => format!("Player:{p:?}"),
                Target::Object(id) => g.snapshot.state.objects[&id].card.clone(),
            })
            .collect::<Vec<_>>();
        valid.sort();
        candidates.insert(name.into(), json!(valid));
    }
    let counter = |name: &str, kind| {
        g.snapshot
            .state
            .objects
            .values()
            .find(|o| o.card == name)
            .unwrap()
            .counters
            .get(&kind)
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(
        g.observe(Player::One).state.public_objects,
        g.observe(Player::Two).state.public_objects
    );
    json!({"label":label,"loyalty":counter("Jace Beleren",crate::CounterKind::Loyalty),"defense":counter("Invasion of Belenon",crate::CounterKind::Defense),"protector":g.observe(Player::One).battles[0].protector,"stack_size":g.snapshot.stack.len(),"candidates":candidates})
}
#[test]
fn m03_authored_native_target_and_damage_traces() {
    let defs: Definitions = serde_json::from_str(include_str!(
        "../../../../fixtures/m03-native/domains-definitions.json"
    ))
    .unwrap();
    let case: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/m03-native/domains-case.json"
    ))
    .unwrap();
    let setup: Setup = serde_json::from_value(case["setup"].clone()).unwrap();
    let mut g = Game::with_turns(&defs, &setup).unwrap();
    let mut rows = vec![row(&g, "initial")];
    let mut hashes = vec![];
    for (i, decision) in case["decisions"].as_array().unwrap().iter().enumerate() {
        let actor: Player = serde_json::from_value(decision["actor"].clone()).unwrap();
        let action: Action = serde_json::from_value(decision["action"].clone()).unwrap();
        g.act(actor, &action).unwrap();
        hashes.push(sha(&serde_json::to_vec(g.snapshot()).unwrap()));
        if let Some(label) = match i + 1 {
            2 => Some("heat_stack"),
            4 => Some("heat_resolved"),
            6 => Some("bolt_stack"),
            8 => Some("bolt_resolved"),
            _ => None,
        } {
            rows.push(row(&g, label));
        }
    }
    assert_eq!(rows[4]["loyalty"], 1);
    assert_eq!(rows[4]["defense"], 2);
    if let Some(path) = std::env::var_os("MAGIC_M03_AUTHORED_RUST") {
        use std::io::Write;
        let out = std::path::PathBuf::from(path);
        std::fs::create_dir_all(&out).unwrap();
        let result = json!({"name":"authoredDamageDomains","checkpoints":rows,"snapshot_hashes":hashes,"compiled_core_sources":compiled_sources(),"probe_sha256":sha(include_bytes!("damageable_shared_native_tests.rs")),"input_sha256":sha(include_bytes!("../../../../fixtures/m03-native/domains-case.json")),"definitions_sha256":sha(include_bytes!("../../../../fixtures/m03-native/domains-definitions.json")),"both_observations_checked":true});
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(out.join("authoredDamageDomains.json"))
            .unwrap()
            .write_all(serde_json::to_string_pretty(&result).unwrap().as_bytes())
            .unwrap();
    }
}

fn compiled_sources() -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        (
            "crates/mtg-core/src/game/loyalty.rs",
            sha(include_bytes!("loyalty.rs")),
        ),
        (
            "crates/mtg-core/src/game/qualification.rs",
            sha(include_bytes!("qualification.rs")),
        ),
        (
            "crates/mtg-core/src/game/amass.rs",
            sha(include_bytes!("amass.rs")),
        ),
        (
            "crates/mtg-core/src/game/artifacts.rs",
            sha(include_bytes!("artifacts.rs")),
        ),
        (
            "crates/mtg-core/src/game/casting.rs",
            sha(include_bytes!("casting.rs")),
        ),
        (
            "crates/mtg-core/src/game/characteristics.rs",
            sha(include_bytes!("characteristics.rs")),
        ),
        (
            "crates/mtg-core/src/game/classes.rs",
            sha(include_bytes!("classes.rs")),
        ),
        (
            "crates/mtg-core/src/game/combat.rs",
            sha(include_bytes!("combat.rs")),
        ),
        (
            "crates/mtg-core/src/game/combat_triggers.rs",
            sha(include_bytes!("combat_triggers.rs")),
        ),
        (
            "crates/mtg-core/src/game/control.rs",
            sha(include_bytes!("control.rs")),
        ),
        (
            "crates/mtg-core/src/game/countering.rs",
            sha(include_bytes!("countering.rs")),
        ),
        (
            "crates/mtg-core/src/game/damageable.rs",
            sha(include_bytes!("damageable.rs")),
        ),
        (
            "crates/mtg-core/src/game/deaths.rs",
            sha(include_bytes!("deaths.rs")),
        ),
        (
            "crates/mtg-core/src/game/definitions.rs",
            sha(include_bytes!("definitions.rs")),
        ),
        (
            "crates/mtg-core/src/game/destruction.rs",
            sha(include_bytes!("destruction.rs")),
        ),
        (
            "crates/mtg-core/src/game/devour.rs",
            sha(include_bytes!("devour.rs")),
        ),
        (
            "crates/mtg-core/src/game/divided.rs",
            sha(include_bytes!("divided.rs")),
        ),
        (
            "crates/mtg-core/src/game/draws.rs",
            sha(include_bytes!("draws.rs")),
        ),
        (
            "crates/mtg-core/src/game/entries.rs",
            sha(include_bytes!("entries.rs")),
        ),
        (
            "crates/mtg-core/src/game/equipment.rs",
            sha(include_bytes!("equipment.rs")),
        ),
        (
            "crates/mtg-core/src/game/lands.rs",
            sha(include_bytes!("lands.rs")),
        ),
        (
            "crates/mtg-core/src/game/legends.rs",
            sha(include_bytes!("legends.rs")),
        ),
        (
            "crates/mtg-core/src/game/life.rs",
            sha(include_bytes!("life.rs")),
        ),
        (
            "crates/mtg-core/src/game/mana.rs",
            sha(include_bytes!("mana.rs")),
        ),
        (
            "crates/mtg-core/src/game/mills.rs",
            sha(include_bytes!("mills.rs")),
        ),
        (
            "crates/mtg-core/src/game/named.rs",
            sha(include_bytes!("named.rs")),
        ),
        (
            "crates/mtg-core/src/game/named_search.rs",
            sha(include_bytes!("named_search.rs")),
        ),
        (
            "crates/mtg-core/src/game/opening.rs",
            sha(include_bytes!("opening.rs")),
        ),
        (
            "crates/mtg-core/src/game/payments.rs",
            sha(include_bytes!("payments.rs")),
        ),
        (
            "crates/mtg-core/src/game/permissions.rs",
            sha(include_bytes!("permissions.rs")),
        ),
        (
            "crates/mtg-core/src/game/phase_triggers.rs",
            sha(include_bytes!("phase_triggers.rs")),
        ),
        (
            "crates/mtg-core/src/game/phyrexian.rs",
            sha(include_bytes!("phyrexian.rs")),
        ),
        (
            "crates/mtg-core/src/game/radiation.rs",
            sha(include_bytes!("radiation.rs")),
        ),
        (
            "crates/mtg-core/src/game/replicate.rs",
            sha(include_bytes!("replicate.rs")),
        ),
        (
            "crates/mtg-core/src/game/resolution.rs",
            sha(include_bytes!("resolution.rs")),
        ),
        (
            "crates/mtg-core/src/game/sacrifice.rs",
            sha(include_bytes!("sacrifice.rs")),
        ),
        (
            "crates/mtg-core/src/game/siege.rs",
            sha(include_bytes!("siege.rs")),
        ),
        (
            "crates/mtg-core/src/game/targeting.rs",
            sha(include_bytes!("targeting.rs")),
        ),
        (
            "crates/mtg-core/src/game/triggers.rs",
            sha(include_bytes!("triggers.rs")),
        ),
        (
            "crates/mtg-core/src/game/turns.rs",
            sha(include_bytes!("turns.rs")),
        ),
        (
            "crates/mtg-core/src/game/zones.rs",
            sha(include_bytes!("zones.rs")),
        ),
        (
            "crates/mtg-core/src/game.rs",
            sha(include_bytes!("../game.rs")),
        ),
        (
            "crates/mtg-core/src/lib.rs",
            sha(include_bytes!("../lib.rs")),
        ),
    ])
}
