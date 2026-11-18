//! Untimed interaction and recording gate for a project-authored F01 candidate.
use mtg_core::game::{Action, Definitions, Game, Progress, Target};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Flow, Recording};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Budget {
    seed: u64,
    max_decisions: usize,
    work_per_decision: u64,
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [directory] = args.as_slice() else {
        return Err("usage: f01_preflight INPUT_DIR".into());
    };
    let directory = PathBuf::from(directory);
    let game_bytes = fs::read(directory.join("game.json"))?;
    let definition_bytes = fs::read(directory.join("definitions.json"))?;
    let budget_bytes = fs::read(directory.join("budget.json"))?;
    let case: Case = serde_json::from_slice(&game_bytes)?;
    let definitions: Definitions = serde_json::from_slice(&definition_bytes)?;
    let budget: Budget = serde_json::from_slice(&budget_bytes)?;
    let opening = case.opening.as_ref().ok_or("missing opening decks")?;
    if case.flow != Flow::Opening
        || !case.decisions.is_empty()
        || !case.assertions.is_empty()
        || !opening.random_outcomes.is_empty()
        || budget.max_decisions == 0
        || budget.work_per_decision == 0
    {
        return Err("preflight requires unscripted opening decks and positive budgets".into());
    }

    let recording = mtg_runner::self_play_seeded(
        case.clone(),
        &definitions,
        budget.seed,
        budget.max_decisions,
        budget.work_per_decision,
    )?;
    let bytes = serde_json::to_vec_pretty(&recording)?;
    rules::verify(&serde_json::from_slice::<Recording>(&bytes)?, &definitions)?;

    let mut game = Game::start_seeded(&definitions, opening, budget.seed)?;
    let mut policy = GeneralistPolicy::new(&definitions);
    let mut work = Vec::new();
    let mut creatures = [0, 0];
    let mut targeted = [0, 0];
    let mut blocks = [0, 0];
    let mut staged = [0, 0];
    for (index, expected) in recording.case.decisions.iter().enumerate() {
        let mut remaining = WorkBudget {
            remaining: budget.work_per_decision,
        };
        let chosen = mtg_runner::choose_decision(&game, &mut policy, &mut remaining)?;
        if chosen != *expected {
            return Err(format!("selection differs at decision {index}").into());
        }
        work.push(budget.work_per_decision - remaining.remaining);

        let seat = chosen.actor.index();
        let action = match &chosen.action {
            Action::PayWithManaAbilities { action, .. } => {
                staged[seat] += 1;
                action.as_ref()
            }
            action => action,
        };
        match action {
            Action::CastCreature { .. } => creatures[seat] += 1,
            Action::Cast {
                target: Target::Object(target),
                ..
            } if recording.checkpoints[index].observations[seat]
                .creatures
                .iter()
                .any(|creature| creature.object == *target) =>
            {
                targeted[seat] += 1;
            }
            Action::DeclareBlockers { blocks: declared } if !declared.is_empty() => {
                blocks[seat] += 1;
            }
            _ => {}
        }
        game.act(chosen.actor, &chosen.action)?;
    }
    let tape = &recording
        .case
        .opening
        .as_ref()
        .ok_or("missing recorded opening")?
        .random_outcomes;
    if game.decision_actor().is_some() || game.recorded_random_outcomes() != tape {
        return Err("seeded re-execution differs at the terminal boundary".into());
    }
    let final_view = &recording
        .checkpoints
        .last()
        .ok_or("missing checkpoints")?
        .observations[0];
    if !matches!(final_view.progress, Progress::Winner(_))
        || creatures.contains(&0)
        || targeted == [0, 0]
        || blocks == [0, 0]
    {
        return Err(format!(
            "interaction gate failed: {:?}, creature casts {creatures:?}, creature-targeted casts {targeted:?}, nonempty blocks {blocks:?}",
            final_view.progress
        ).into());
    }

    let sha = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": 1,
            "workload": case.name,
            "input_sha256": {
                "game.json": sha(&game_bytes),
                "definitions.json": sha(&definition_bytes),
                "budget.json": sha(&budget_bytes),
            },
            "seed": budget.seed,
            "result": final_view.progress,
            "final_life": final_view.state.life,
            "final_turn": final_view.turn.as_ref().ok_or("missing final turn")?.number,
            "decisions": recording.case.decisions.len(),
            "checkpoints": recording.checkpoints.len(),
            "random_outcomes": tape.len(),
            "creature_casts_by_seat": creatures,
            "creature_targeted_casts_by_seat": targeted,
            "nonempty_block_declarations_by_seat": blocks,
            "staged_payments_by_seat": staged,
            "policy_work_units": work.iter().sum::<u64>(),
            "policy_work_sha256": mtg_replay::hash(&work)?,
            "trace_sha256": mtg_replay::hash(&(
                recording.schema, &recording.content_hash, &recording.case, &recording.checkpoints,
            ))?,
            "recording_sha256": sha(&bytes),
            "engine_source_hash": recording.engine_source_hash,
            "replay_verified": true,
        }))?
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
