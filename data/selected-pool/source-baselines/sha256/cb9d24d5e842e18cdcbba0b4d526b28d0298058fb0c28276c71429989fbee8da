//! Bounded schema-37 preservation audit, never an old-recording playback loader.
//! Independently reconstructs tap readiness from identities, types, control and turns.
use mtg_core::game::{CardType, Definitions, Game};
use mtg_replay::rules::{self, Flow, Recording};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
};
const ENGINE: &str = "3b313d4f32d5977ac4a401cfe3bfa51fa99812f88ef7773defb6068036c9859d";
const CONTENT: &str = "64a1bcf902fea448cbbd01b5f33acbcd4b3912d3fe07a6376eead432c6387c36";
const DAMAGE: &str = "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78";
fn readiness(v: &Value) -> BTreeSet<u64> {
    v.get("tap_unready")
        .map(|v| serde_json::from_value(v.clone()).unwrap())
        .unwrap_or_default()
}
fn strip_new_fields(v: &mut Value) {
    if let Some(o) = v.as_object_mut() {
        assert!(!o.contains_key("exile_play_permissions"));
        o.remove("tap_unready");
        for value in o.values_mut() {
            strip_new_fields(value);
        }
    } else if let Some(a) = v.as_array_mut() {
        for value in a {
            strip_new_fields(value);
        }
    }
}
fn legacy_bytes(raw: &str) -> String {
    let mut result = String::new();
    let mut rest = raw;
    while let Some(start) = rest.find("\"tap_unready\":[") {
        result.push_str(&rest[..start]);
        let tail = &rest[start + 15..];
        let end = tail
            .find("],")
            .expect("readiness is a non-final Snapshot field");
        assert!(tail[..end].bytes().all(|b| b.is_ascii_digit() || b == b','));
        rest = &tail[end + 2..];
    }
    result.push_str(rest);
    result
}
fn derive(before: &Value, after: &Value, defs: &Definitions) -> BTreeSet<u64> {
    let prior = before["state"]["objects"].as_object().unwrap();
    let mut expected = readiness(before);
    let objects = after["state"]["objects"].as_object().unwrap();
    expected.retain(|id| {
        objects
            .get(&id.to_string())
            .is_some_and(|o| o["zone"] == "Battlefield")
    });
    for (id, o) in objects {
        if o["zone"] != "Battlefield" {
            continue;
        }
        let old = prior.get(id);
        let entered = old.is_none_or(|v| v["zone"] != "Battlefield");
        let changed =
            old.is_some_and(|v| v["zone"] == "Battlefield" && v["controller"] != o["controller"]);
        if changed
            || (entered
                && defs[o["card"].as_str().unwrap()]
                    .card_types()
                    .contains(&CardType::Creature))
        {
            expected.insert(id.parse().unwrap());
        }
    }
    if before["turn"]["number"] != after["turn"]["number"] && after["turn"]["number"].is_number() {
        expected.retain(|id| objects[&id.to_string()]["controller"] != after["active"]);
    }
    expected
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "old recording, new output");
    let old: Value = serde_json::from_slice(&std::fs::read(&args[1])?)?;
    assert_eq!(old["schema"], 37);
    assert_eq!(old["engine_source_hash"], ENGINE);
    let previous: Recording = serde_json::from_value(old.clone())?;
    let case = &previous.case;
    let defs = if case.flow == Flow::DamageBoundary {
        assert_eq!(old["content_hash"], DAMAGE);
        mtg_cards::damage_scenario_definitions()
    } else {
        assert_eq!(old["content_hash"], CONTENT);
        mtg_cards::turn_scenario_definitions()
    };
    let current = rules::execute(case, &defs)?;
    rules::verify(&current, &defs)?;
    let mut game = match (case.flow, &case.setup, &case.opening) {
        (Flow::DamageBoundary, Some(s), None) => Game::new(&defs, s),
        (Flow::Turns, Some(s), None) => {
            Game::with_turns_and_random(&defs, s, &case.random_outcomes)
        }
        (Flow::Opening, None, Some(s)) => Game::start(&defs, s),
        _ => panic!("invalid setup"),
    }?;
    assert_eq!(current.checkpoints.len(), previous.checkpoints.len());
    let mut last: Option<Value> = None;
    let mut seen: BTreeMap<String, Value> = BTreeMap::new();
    for i in 0..current.checkpoints.len() {
        if i > 0 {
            let d = &case.decisions[i - 1];
            game.act(d.actor, &d.action)?;
        }
        let raw = serde_json::to_string(game.snapshot())?;
        let snapshot: Value = serde_json::from_str(&raw)?;
        // Replacement choices reexecute from a saved transaction base, not from
        // the provisional state shown while another replacement is pending.
        let base = snapshot
            .get("replacement")
            .map(|p| &p["before"])
            .or_else(|| {
                last.as_ref()
                    .and_then(|v| v.get("replacement"))
                    .map(|p| &p["before"])
            })
            .or(last.as_ref());
        if let Some(before) = base {
            if snapshot.get("replacement").is_some()
                || last
                    .as_ref()
                    .is_some_and(|v| v.get("replacement").is_some())
            {
                let key = mtg_replay::hash(before)?;
                assert_eq!(
                    seen.get(&key),
                    Some(before),
                    "unverified transaction base at {i}"
                );
            }
            assert_eq!(
                readiness(&snapshot),
                derive(before, &snapshot, &defs),
                "independent readiness at {i}"
            );
        } else {
            assert!(readiness(&snapshot).is_empty());
        }
        assert!(
            snapshot.get("exile_play_permissions").is_none(),
            "legacy scenarios cannot gain exile permission"
        );
        assert_eq!(
            mtg_replay::hash(game.snapshot())?,
            current.checkpoints[i].state_hash
        );
        let bytes = legacy_bytes(&raw);
        let mut projection = snapshot.clone();
        strip_new_fields(&mut projection);
        assert_eq!(
            serde_json::from_str::<Value>(&bytes)?,
            projection,
            "byte projection removed something else"
        );
        let legacy_hash = format!("{:x}", Sha256::digest(bytes.as_bytes()));
        assert_eq!(
            legacy_hash, previous.checkpoints[i].state_hash,
            "legacy full state at {i}"
        );
        let mut checkpoint = serde_json::to_value(&current.checkpoints[i])?;
        checkpoint["state_hash"] = legacy_hash.into();
        assert_eq!(
            checkpoint, old["checkpoints"][i],
            "complete checkpoint at {i}"
        );
        seen.insert(mtg_replay::hash(&snapshot)?, snapshot.clone());
        last = Some(snapshot);
    }
    assert_eq!(serde_json::to_value(&current.case)?, old["case"]);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[2])?;
    file.write_all(&serde_json::to_vec_pretty(&current)?)?;
    println!(
        "Verified {} complete checkpoints and independently derived tap readiness",
        current.checkpoints.len()
    );
    Ok(())
}
