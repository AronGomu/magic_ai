//! Bounded audit against the counter checkpoint; not an old-recording loader.
use mtg_core::{
    Player,
    game::{Action, Game, ResolutionChoice},
};
use mtg_replay::rules::{self, Flow, Recording};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Write;

const OLD_ENGINE: &str = "3659aded8282da0ef92888070b89fa3fc4d953a232a4dded3c66e285048d729b";
const TURNS: &str = "21833a9a0274d026ce0f19ef3032ed43c1bc4e7ba4b15d2689263b7f409bf82b";
const DAMAGE: &str = "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78";
const HISTORY: &str = "draws_this_draw_step";

fn library_size(snapshot: &Value, player: usize) -> i64 {
    snapshot["turn"]["libraries"][player]
        .as_array()
        .unwrap()
        .len() as i64
}

/// Independently reconstruct draws in the unchanged, bounded card catalogue.
/// Library-size changes are corrected for its explicit non-draw instructions.
/// A new library-changing mechanic requires extending this audit, not ignoring it.
fn derive_draws(before: &Value, after: &Value, actor: Player, action: &Action) -> [u32; 2] {
    let mut delta = [
        library_size(before, 0) - library_size(after, 0),
        library_size(before, 1) - library_size(after, 1),
    ];
    if let Action::Resolve { choice } = action {
        match choice {
            ResolutionChoice::Keep { hand, .. } => delta[actor.index()] -= hand.len() as i64,
            ResolutionChoice::Surveil { graveyard, .. } => {
                delta[actor.index()] -= graveyard.len() as i64
            }
            ResolutionChoice::SearchLand { card: Some(_) } => delta[actor.index()] -= 1,
            ResolutionChoice::ExileNamed { cards } => {
                for id in cards {
                    let object = &before["state"]["objects"][id.0.to_string()];
                    if object["zone"] == "Library" {
                        delta[if object["owner"] == "One" { 0 } else { 1 }] -= 1;
                    }
                }
            }
            ResolutionChoice::Order { cards }
                if before["resolving"]["pending"].get("HandToTop").is_some() =>
            {
                delta[actor.index()] += cards.len() as i64;
            }
            _ => {}
        }
    }
    delta.map(|count| u32::try_from(count).expect("unaccounted library movement"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "old recording, new output");
    let old: Value = serde_json::from_slice(&std::fs::read(&args[1])?)?;
    assert_eq!(old["schema"], 30);
    assert_eq!(old["engine_source_hash"], OLD_ENGINE);
    let previous: Recording = serde_json::from_value(old.clone())?;
    let case = &previous.case;
    let defs = if case.flow == Flow::DamageBoundary {
        assert_eq!(old["content_hash"], DAMAGE);
        mtg_cards::damage_scenario_definitions()
    } else {
        assert_eq!(old["content_hash"], TURNS);
        mtg_cards::turn_scenario_definitions()
    };
    assert_eq!(mtg_replay::hash(&defs)?, old["content_hash"]);
    let current = rules::execute(case, &defs)?;
    rules::verify(&current, &defs)?;
    assert_eq!(current.schema, 31);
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
    let mut history = [0u32; 2];
    let mut checked_draw_checkpoints = 0;
    for i in 0..current.checkpoints.len() {
        if i > 0 {
            let d = &case.decisions[i - 1];
            game.act(d.actor, &d.action)?;
        }
        let serialized = serde_json::to_string(game.snapshot())?;
        let snapshot: Value = serde_json::from_str(&serialized)?;
        if snapshot["turn"]["step"] == "Draw" {
            let before = prior_snapshot
                .as_ref()
                .expect("no fixture begins mid-draw-step");
            if before["turn"]["step"] != "Draw"
                || before["turn"]["number"] != snapshot["turn"]["number"]
            {
                history = [0; 2];
            }
            let decision = &case.decisions[i - 1];
            let drawn = derive_draws(before, &snapshot, decision.actor, &decision.action);
            for p in 0..2 {
                history[p] = history[p].checked_add(drawn[p]).unwrap();
            }
            checked_draw_checkpoints += 1;
        } else {
            history = [0; 2];
        }
        let history_json = serde_json::to_value(history)?;
        if history != [0; 2] {
            assert_eq!(
                snapshot["turn"][HISTORY], history_json,
                "draw history at {i}"
            );
        } else {
            assert!(
                snapshot["turn"].get(HISTORY).is_none(),
                "zero history is omitted"
            );
        }
        for player in [Player::One, Player::Two] {
            if let Some(turn) = game.observe(player).turn {
                assert_eq!(turn.draws_this_draw_step, history);
            }
        }
        assert_eq!(
            mtg_replay::hash(game.snapshot())?,
            current.checkpoints[i].state_hash
        );
        let marker = format!("\"{HISTORY}\":{history_json},");
        assert_eq!(
            serialized.matches(&marker).count(),
            usize::from(history != [0; 2])
        );
        let legacy_bytes = serialized.replacen(&marker, "", 1);
        let legacy_hash = format!("{:x}", Sha256::digest(legacy_bytes.as_bytes()));
        assert_eq!(
            legacy_hash, previous.checkpoints[i].state_hash,
            "old full state at {i}"
        );
        let mut projected = serde_json::to_value(&current.checkpoints[i])?;
        projected["state_hash"] = legacy_hash.into();
        for view in projected["observations"].as_array_mut().unwrap() {
            if let Some(turn) = view["turn"].as_object_mut() {
                assert_eq!(
                    turn.remove(HISTORY),
                    (history != [0; 2]).then(|| history_json.clone())
                );
            }
        }
        assert_eq!(
            projected, old["checkpoints"][i],
            "complete checkpoint at {i}"
        );
        prior_snapshot = Some(snapshot);
    }
    assert_eq!(serde_json::to_value(&current.case)?, old["case"]);
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[2])?;
    output.write_all(&serde_json::to_vec_pretty(&current)?)?;
    println!(
        "Verified {} complete checkpoints; independently derived history at {} draw-step checkpoints",
        current.checkpoints.len(),
        checked_draw_checkpoints
    );
    Ok(())
}
