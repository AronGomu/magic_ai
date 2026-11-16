//! Diagnostic timings; not a release throughput gate or a cross-engine speedup.
use mtg_core::{
    Player,
    game::{Definitions, Game},
};
use mtg_policy::{WorkBudget, controlled::ControlledPolicy};
use mtg_replay::rules::{self, Case, Flow, Recording};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    hint::black_box,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Default, Serialize)]
struct Sample {
    setup_ns: u128,
    decision_selection_ns: u128,
    engine_actions_ns: u128,
    online_observation_hash_ns: u128,
    replay_build_ns: u128,
    json_encode_ns: u128,
    json_decode_ns: u128,
    replay_verify_ns: u128,
    measured_pass_wall_ns: u128,
    production_pipeline_ns: u128,
    action_latencies_ns: Vec<u128>,
    selection_latencies_ns: Vec<u128>,
}

fn timed<T>(run: impl FnOnce() -> Result<T, String>) -> Result<(T, u128), String> {
    let start = Instant::now();
    let value = run()?;
    Ok((value, start.elapsed().as_nanos()))
}

fn game<'a>(defs: &'a Definitions, case: &Case, seed: Option<u64>) -> Result<Game<'a>, String> {
    match (case.flow, &case.setup, &case.opening, seed) {
        (Flow::DamageBoundary, Some(setup), None, None) => Game::new(defs, setup),
        (Flow::Turns, Some(setup), None, None) => {
            Game::with_turns_and_random(defs, setup, &case.random_outcomes)
        }
        (Flow::Opening, None, Some(opening), Some(seed)) => Game::start_seeded(defs, opening, seed),
        (Flow::Opening, None, Some(opening), None) => Game::start(defs, opening),
        _ => return Err("profile input/setup/seed mismatch".into()),
    }
    .map_err(|e| e.to_string())
}

fn observation_hash(game: &Game<'_>) -> Result<String, String> {
    mtg_replay::hash(&[game.observe(Player::One), game.observe(Player::Two)])
        .map_err(|e| e.to_string())
}

fn production(case: &Case, defs: &Definitions, seed: Option<u64>) -> Result<Recording, String> {
    match seed {
        Some(seed) => mtg_runner::self_play_seeded(case.clone(), defs, seed, 10000, 10000),
        None => rules::execute(case, defs),
    }
}

fn sample(
    case: &Case,
    defs: &Definitions,
    seed: Option<u64>,
    expected: &Recording,
    expected_bytes: &[u8],
    expected_observations: &[String],
) -> Result<Sample, String> {
    let wall = Instant::now();
    let ((mut state, mut policy), setup_ns) = timed(|| {
        Ok((
            game(defs, case, seed)?,
            seed.map(|_| ControlledPolicy::new(defs)),
        ))
    })?;
    let mut result = Sample {
        setup_ns,
        ..Default::default()
    };
    let (initial, elapsed) = timed(|| observation_hash(&state))?;
    let mut observed = vec![initial];
    if seed.is_some() {
        result.online_observation_hash_ns += elapsed;
    }
    for (index, expected_decision) in expected.case.decisions.iter().enumerate() {
        let selected = if seed.is_some() {
            let (decision, elapsed) = timed(|| {
                mtg_runner::choose_decision(
                    &state,
                    policy.as_mut().unwrap(),
                    &mut WorkBudget { remaining: 10000 },
                )
            })?;
            result.decision_selection_ns += elapsed;
            result.selection_latencies_ns.push(elapsed);
            if &decision != expected_decision {
                return Err(format!("policy trajectory changed at decision {index}"));
            }
            decision
        } else {
            expected_decision.clone()
        };
        let (_, elapsed) = timed(|| {
            state
                .act(selected.actor, &selected.action)
                .map_err(|e| e.to_string())
        })?;
        result.engine_actions_ns += elapsed;
        result.action_latencies_ns.push(elapsed);
        if seed.is_some() {
            let (hash, elapsed) = timed(|| observation_hash(&state))?;
            result.online_observation_hash_ns += elapsed;
            observed.push(hash);
        } else if mtg_replay::hash(state.snapshot()).map_err(|e| e.to_string())?
            != expected.checkpoints[index + 1].state_hash
        {
            return Err(format!(
                "scripted state changed at checkpoint {}",
                index + 1
            ));
        }
    }
    if seed.is_some()
        && (observed != expected_observations
            || state.decision_actor().is_some()
            || state.recorded_random_outcomes()
                != expected.case.opening.as_ref().unwrap().random_outcomes)
    {
        return Err("seeded observations, terminal state or random outcomes changed".into());
    }
    // Re-execute to build the exact production checkpoint format. This is a
    // separate pass, not passive serialization of the preceding game.
    let (record, elapsed) = timed(|| rules::execute(&expected.case, defs))?;
    result.replay_build_ns = elapsed;
    if &record != expected {
        return Err("canonical recording changed".into());
    }
    let (bytes, elapsed) = timed(|| serde_json::to_vec_pretty(&record).map_err(|e| e.to_string()))?;
    result.json_encode_ns = elapsed;
    if bytes != expected_bytes {
        return Err("canonical JSON changed".into());
    }
    let (decoded, elapsed) =
        timed(|| serde_json::from_slice::<Recording>(&bytes).map_err(|e| e.to_string()))?;
    result.json_decode_ns = elapsed;
    let (_, elapsed) = timed(|| rules::verify(&decoded, defs))?;
    result.replay_verify_ns = elapsed;
    black_box(decoded);
    result.measured_pass_wall_ns = wall.elapsed().as_nanos();
    // A separate, uninstrumented production invocation includes its normal
    // validation/observation bookkeeping plus JSON encoding, but no file I/O.
    let (production_bytes, elapsed) = timed(|| {
        serde_json::to_vec_pretty(&production(case, defs, seed)?).map_err(|e| e.to_string())
    })?;
    result.production_pipeline_ns = elapsed;
    if production_bytes != expected_bytes {
        return Err("production trajectory changed".into());
    }
    black_box(production_bytes);
    Ok(result)
}

fn sha(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (paths, seed, warmup, count, output) = match args.as_slice() {
        [mode, directory, warmup, count, output] if mode == "scripted" => {
            let mut paths = fs::read_dir(directory).map_err(|e| e.to_string())?.map(|p| p.map(|p| p.path())).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
            paths.retain(|p| p.extension().is_some_and(|e| e == "json")); paths.sort();
            (paths, None, warmup, count, output)
        }
        [mode, input, seed, warmup, count, output] if mode == "self-play" =>
            (vec![PathBuf::from(input)], Some(seed.parse::<u64>().map_err(|e| e.to_string())?), warmup, count, output),
        _ => return Err("usage: profile scripted DIRECTORY WARMUP SAMPLES OUTPUT | self-play CASE SEED WARMUP SAMPLES OUTPUT".into()),
    };
    let warmup: usize = warmup.parse::<usize>().map_err(|e| e.to_string())?;
    let count: usize = count.parse::<usize>().map_err(|e| e.to_string())?;
    if paths.is_empty() || warmup == 0 || count == 0 || warmup > 10000 || count > 10000 {
        return Err("nonempty fixtures and 1..10000 warmup/sample counts required".into());
    }
    if Path::new(output).exists() {
        return Err("refusing to overwrite profile evidence".into());
    }
    let mut rows = vec![];
    for path in paths {
        let raw = fs::read(&path).map_err(|e| e.to_string())?;
        let case: Case = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        let defs = match case.flow {
            Flow::DamageBoundary => mtg_cards::damage_scenario_definitions(),
            _ => mtg_cards::turn_scenario_definitions(),
        };
        let expected = production(&case, &defs, seed)?;
        rules::verify(&expected, &defs)?;
        let encoded = serde_json::to_vec_pretty(&expected).map_err(|e| e.to_string())?;
        let observations = expected
            .checkpoints
            .iter()
            .map(|c| mtg_replay::hash(&c.observations).map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        for _ in 0..warmup {
            black_box(sample(
                &case,
                &defs,
                seed,
                &expected,
                &encoded,
                &observations,
            )?);
        }
        let samples = (0..count)
            .map(|_| sample(&case, &defs, seed, &expected, &encoded, &observations))
            .collect::<Result<Vec<_>, _>>()?;
        rows.push(serde_json::json!({"input":path,"input_sha256":sha(&raw),"seed":seed,
            "decisions":expected.case.decisions.len(),"recording_bytes":encoded.len(),"recording_sha256":sha(&encoded),
            "engine_source_hash":expected.engine_source_hash,"content_hash":expected.content_hash,"samples":samples}));
    }
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let report = serde_json::json!({"schema":1,"scope":"Diagnostic warm in-process timings, not a release gate or cross-engine speedup.",
        "warmup":warmup,"samples_per_case":count,"debug_assertions":cfg!(debug_assertions),
        "timing_boundaries": {
            "input_parse_and_definitions": "outside timed samples",
            "setup": "fresh game and, for self-play only, policy state",
            "decision_selection": "actor lookup, observation, incremental prompts and bounded policy; excludes action application",
            "engine_actions": "Game::act including validation and atomic state transition",
            "online_observation_hash": "both actor observations and their canonical hash, as in production self-play",
            "replay_build": "separate rules re-execution, assertions, checkpoints and hashes",
            "production_pipeline": "separate uninstrumented execute or self_play_seeded call plus pretty JSON encoding",
            "measured_pass_wall": "instrumented stages plus correctness comparisons and bookkeeping; excludes separate production call",
            "filesystem_io": "outside timed samples"
        },
        "executable_sha256":sha(&fs::read(executable).map_err(|e| e.to_string())?),"rows":rows});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    println!(
        "Profiled {} cases; every sample preserved canonical state/decision/recording evidence",
        rows.len()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
