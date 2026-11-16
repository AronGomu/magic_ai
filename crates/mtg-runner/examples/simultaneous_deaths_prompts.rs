//! Query the authoritative incremental prompt absent from legacy replay checkpoints.
use mtg_core::game::{Action, Game};
use mtg_replay::rules::Case;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args().nth(1).expect("fixture directory");
    let defs = mtg_cards::turn_scenario_definitions();
    let mut paths = std::fs::read_dir(directory)?
        .map(|p| p.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let mut queries = vec![];
    for path in paths {
        let case: Case = serde_json::from_slice(&std::fs::read(path)?)?;
        let mut game = Game::with_turns(&defs, case.setup.as_ref().expect("setup"))?;
        for (index, decision) in case.decisions.iter().enumerate() {
            if let Action::CastDividedDamage { spell, .. } = decision.action {
                let prompt = game.divided_damage_prompt(decision.actor, spell)?;
                queries.push(serde_json::json!({"scenario": case.name, "decision_index": index, "prompt": prompt}));
            }
            game.act(decision.actor, &decision.action)?;
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "queries": queries, "content_hash": mtg_replay::hash(&defs)?,
            "engine_source_hash": mtg_replay::rules::engine_source_hash()
        }))?
    );
    Ok(())
}
