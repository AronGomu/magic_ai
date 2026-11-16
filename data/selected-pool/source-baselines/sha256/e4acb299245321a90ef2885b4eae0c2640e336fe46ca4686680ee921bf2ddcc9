//! Bounded schema-28 audit. Never converts or accepts old recordings for playback.
use mtg_core::{Player, game::Game};
use mtg_replay::rules::{self, Flow, Recording};
use serde_json::Value;
use sha2::{Digest, Sha256};

const OLD_ENGINE: &str = "81527ef10d84efa1af5e3665fc6e4bc843bbfbc9f3b66d66d0d06b186deffdf2";
const OLD_TURNS: &str = "e53fadb90f11b4fd0a294de2b421e2781978bf7f2952e56e0249733226628ba1";
const DAMAGE: &str = "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78";
const HISTORY: &str = "permanent_left_battlefield_this_turn";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "old recording, new output");
    let old: Value = serde_json::from_slice(&std::fs::read(&args[1])?)?;
    assert_eq!(old["schema"], 28);
    assert_eq!(old["engine_source_hash"], OLD_ENGINE);
    let previous: Recording = serde_json::from_value(old.clone())?;
    let case = &previous.case;
    let defs = if case.flow == Flow::DamageBoundary {
        assert_eq!(old["content_hash"], DAMAGE);
        mtg_cards::damage_scenario_definitions()
    } else {
        assert_eq!(old["content_hash"], OLD_TURNS);
        mtg_cards::turn_scenario_definitions()
    };
    let current = rules::execute(case, &defs)?;
    rules::verify(&current, &defs)?;
    assert_eq!(current.schema, rules::SCHEMA_VERSION);
    let mut game = match (case.flow, &case.setup, &case.opening) {
        (Flow::DamageBoundary, Some(s), None) => Game::new(&defs, s),
        (Flow::Turns, Some(s), None) => {
            Game::with_turns_and_random(&defs, s, &case.random_outcomes)
        }
        (Flow::Opening, None, Some(s)) => Game::start(&defs, s),
        _ => panic!("invalid setup"),
    }?;
    assert_eq!(current.checkpoints.len(), previous.checkpoints.len());
    let mut prior_snapshot: Option<Value> = None;
    let mut history = [false; 2];
    for i in 0..current.checkpoints.len() {
        if i > 0 {
            let d = &case.decisions[i - 1];
            game.act(d.actor, &d.action)?;
        }
        let serialized = serde_json::to_string(game.snapshot())?;
        let snapshot: Value = serde_json::from_str(&serialized)?;
        if let Some(before) = &prior_snapshot {
            if before["turn"]["number"] != snapshot["turn"]["number"] {
                history = [false; 2];
            } else {
                for (id, object) in before["state"]["objects"].as_object().unwrap() {
                    if object["zone"] == "Battlefield"
                        && snapshot["state"]["objects"][id]["zone"] != "Battlefield"
                    {
                        history[if object["controller"] == "One" { 0 } else { 1 }] = true;
                    }
                }
            }
        }
        assert_eq!(
            snapshot["state"][HISTORY],
            serde_json::to_value(history)?,
            "history at {i}"
        );
        for player in [Player::One, Player::Two] {
            assert_eq!(
                game.observe(player).permanent_left_battlefield_this_turn,
                history
            );
        }
        assert_eq!(
            mtg_replay::hash(game.snapshot())?,
            current.checkpoints[i].state_hash
        );
        // State is the first Snapshot field; history is the first State field.
        // Removing this exact prefix preserves every other serialized byte/order.
        let prefix = format!(
            "{{\"state\":{{\"{HISTORY}\":{},",
            serde_json::to_string(&history)?
        );
        let suffix = serialized
            .strip_prefix(&prefix)
            .expect("unexpected snapshot shape");
        let legacy_bytes = format!("{{\"state\":{{{suffix}");
        let legacy_hash = format!("{:x}", Sha256::digest(legacy_bytes.as_bytes()));
        assert_eq!(
            legacy_hash, previous.checkpoints[i].state_hash,
            "old full state at {i}"
        );
        let mut projected = serde_json::to_value(&current.checkpoints[i])?;
        projected["state_hash"] = legacy_hash.into();
        for view in projected["observations"].as_array_mut().unwrap() {
            assert_eq!(
                view.as_object_mut().unwrap().remove(HISTORY),
                Some(serde_json::to_value(history)?)
            );
        }
        assert_eq!(
            projected, old["checkpoints"][i],
            "complete checkpoint at {i}"
        );
        prior_snapshot = Some(snapshot);
    }
    assert_eq!(serde_json::to_value(&current.case)?, old["case"]);
    assert!(
        !std::path::Path::new(&args[2]).exists(),
        "do not overwrite evidence"
    );
    std::fs::write(&args[2], serde_json::to_vec_pretty(&current)?)?;
    println!(
        "Verified {} complete checkpoints and independently derived departure history",
        current.checkpoints.len()
    );
    Ok(())
}
