//! Complete-game extension of the warm profiler, using project-authored inputs.
use mtg_core::{
    Player,
    game::{Action, Definitions, Game, Progress, Target},
};
use mtg_policy::{WorkBudget, generalist::GeneralistPolicy};
use mtg_replay::rules::{self, Case, Flow, Recording};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
    time::Instant,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Budget {
    seed: u64,
    max_decisions: usize,
    work_per_decision: u64,
}

struct Workload {
    case: Case,
    definitions: Definitions,
    budget: Budget,
}

#[derive(Serialize)]
struct Identity {
    trace_sha256: String,
    recording_sha256: String,
    recording_bytes: usize,
    schema: u32,
    engine_source_hash: String,
    content_hash: String,
    result: Progress,
    final_life: [i32; 2],
    final_turn: u32,
    decisions: usize,
    checkpoints: usize,
    random_outcomes: usize,
    creature_casts: [usize; 2],
    targeted_creature_casts: usize,
    nonempty_blocks: usize,
    policy_work_units: u64,
    policy_work_sha256: String,
}

#[derive(Default, Serialize)]
struct Components {
    setup_ns: u128,
    selection_ns: Vec<u128>,
    action_ns: Vec<u128>,
    observation_ns: u128,
    replay_build_ns: u128,
    replay_verify_ns: u128,
}

#[derive(Serialize)]
struct Memory {
    resident_kib: u64,
    peak_resident_kib: u64,
}

#[derive(Serialize)]
struct Sample {
    components: Components,
    production_game_and_replay_ns: u128,
    encode_ns: u128,
    durable_write_ns: u128,
    production_wall_ns: u128,
    production_memory: Memory,
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn production(workload: &Workload) -> Result<Recording> {
    let Budget {
        seed,
        max_decisions,
        work_per_decision,
    } = workload.budget;
    Ok(mtg_runner::self_play_seeded(
        workload.case.clone(),
        &workload.definitions,
        seed,
        max_decisions,
        work_per_decision,
    )?)
}

// As in the original profiler, this diagnostic pass attributes work separately
// from the production path. Audit work is outside the selection/action timers.
fn diagnose(workload: &Workload, expected: &Recording) -> Result<(Components, Vec<u64>)> {
    let start = Instant::now();
    let mut game = Game::start_seeded(
        &workload.definitions,
        workload.case.opening.as_ref().ok_or("missing opening")?,
        workload.budget.seed,
    )?;
    let mut policy = GeneralistPolicy::new(&workload.definitions);
    let mut times = Components {
        setup_ns: start.elapsed().as_nanos(),
        ..Default::default()
    };
    let mut work = Vec::new();
    let mut observe = |game: &Game<'_>, index: usize| -> Result<()> {
        let start = Instant::now();
        let observations = [game.observe(Player::One), game.observe(Player::Two)];
        let hash = mtg_replay::hash(&observations)?;
        times.observation_ns += start.elapsed().as_nanos();
        if hash != mtg_replay::hash(&expected.checkpoints[index].observations)? {
            return Err(format!("observation differs at checkpoint {index}").into());
        }
        Ok(())
    };
    observe(&game, 0)?;
    for (index, decision) in expected.case.decisions.iter().enumerate() {
        let mut budget = WorkBudget {
            remaining: workload.budget.work_per_decision,
        };
        let start = Instant::now();
        let selected = mtg_runner::choose_decision(&game, &mut policy, &mut budget)?;
        times.selection_ns.push(start.elapsed().as_nanos());
        if selected != *decision {
            return Err(format!("selection differs at decision {index}").into());
        }
        work.push(workload.budget.work_per_decision - budget.remaining);
        let start = Instant::now();
        game.act(selected.actor, &selected.action)?;
        times.action_ns.push(start.elapsed().as_nanos());
        observe(&game, index + 1)?;
    }
    if game.decision_actor().is_some()
        || game.recorded_random_outcomes()
            != expected
                .case
                .opening
                .as_ref()
                .ok_or("missing tape")?
                .random_outcomes
    {
        return Err("terminal boundary or random tape differs".into());
    }
    let start = Instant::now();
    let replay = rules::execute(&expected.case, &workload.definitions)?;
    times.replay_build_ns = start.elapsed().as_nanos();
    if replay != *expected {
        return Err("diagnostic replay differs".into());
    }
    let start = Instant::now();
    rules::verify(&replay, &workload.definitions)?;
    times.replay_verify_ns = start.elapsed().as_nanos();
    Ok((times, work))
}

fn baseline(workload: &Workload) -> Result<(Recording, Vec<u64>, Identity)> {
    let recording = production(workload)?;
    let bytes = serde_json::to_vec_pretty(&recording)?;
    rules::verify(&serde_json::from_slice(&bytes)?, &workload.definitions)?;
    let (_, work) = diagnose(workload, &recording)?;
    let result = &recording
        .checkpoints
        .last()
        .ok_or("missing checkpoints")?
        .observations[0];
    let mut creature_casts = [0, 0];
    let mut targeted_creature_casts = 0;
    let mut nonempty_blocks = 0;
    for decision in &recording.case.decisions {
        match &decision.action {
            Action::CastCreature { .. } => {
                creature_casts[usize::from(decision.actor == Player::Two)] += 1;
            }
            Action::Cast {
                target: Target::Object(_),
                ..
            } => targeted_creature_casts += 1,
            Action::DeclareBlockers { blocks } if !blocks.is_empty() => nonempty_blocks += 1,
            _ => {}
        }
    }
    if !matches!(result.progress, Progress::Winner(_))
        || creature_casts.contains(&0)
        || targeted_creature_casts == 0
        || nonempty_blocks == 0
    {
        return Err(format!(
            "workload lacks a winner or interactive play: {:?}, casts {creature_casts:?}, targeted {targeted_creature_casts}, blocks {nonempty_blocks}",
            result.progress,
        ).into());
    }
    let identity = Identity {
        // Whole semantic trace, excluding only the source/build envelope.
        trace_sha256: mtg_replay::hash(&(
            recording.schema,
            &recording.content_hash,
            &recording.case,
            &recording.checkpoints,
        ))?,
        recording_sha256: sha(&bytes),
        recording_bytes: bytes.len(),
        schema: recording.schema,
        engine_source_hash: recording.engine_source_hash.clone(),
        content_hash: recording.content_hash.clone(),
        result: result.progress.clone(),
        final_life: result.state.life,
        final_turn: result.turn.as_ref().ok_or("missing final turn")?.number,
        decisions: recording.case.decisions.len(),
        checkpoints: recording.checkpoints.len(),
        random_outcomes: recording
            .case
            .opening
            .as_ref()
            .ok_or("missing tape")?
            .random_outcomes
            .len(),
        creature_casts,
        targeted_creature_casts,
        nonempty_blocks,
        policy_work_units: work.iter().sum(),
        policy_work_sha256: mtg_replay::hash(&work)?,
    };
    Ok((recording, work, identity))
}

fn durable_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    File::open(path.parent().ok_or("missing output directory")?)?.sync_all()?;
    Ok(())
}

fn memory() -> Result<Memory> {
    let status = fs::read_to_string("/proc/self/status")?;
    let kib = |name: &str| -> Result<u64> {
        let mut values = status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .ok_or("missing RSS field")?
            .split_whitespace();
        let value = values.next().ok_or("missing RSS value")?.parse()?;
        if values.next() != Some("kB") || value == 0 {
            return Err("invalid RSS value or unit".into());
        }
        Ok(value)
    };
    Ok(Memory {
        resident_kib: kib("VmRSS:")?,
        peak_resident_kib: kib("VmHWM:")?,
    })
}

fn sample(
    workload: &Workload,
    expected: &Recording,
    expected_work: &[u64],
    identity: &Identity,
    path: &Path,
) -> Result<Sample> {
    let start = Instant::now();
    let recording = production(workload)?;
    let production_game_and_replay_ns = start.elapsed().as_nanos();
    let encode = Instant::now();
    let bytes = serde_json::to_vec_pretty(&recording)?;
    let encode_ns = encode.elapsed().as_nanos();
    let write = Instant::now();
    durable_write(path, &bytes)?;
    let durable_write_ns = write.elapsed().as_nanos();
    let production_wall_ns = start.elapsed().as_nanos();
    let production_memory = memory()?;
    drop((bytes, recording));

    let persisted = fs::read(path)?;
    if persisted.len() != identity.recording_bytes || sha(&persisted) != identity.recording_sha256 {
        return Err("durable recording differs from preflight".into());
    }
    rules::verify(&serde_json::from_slice(&persisted)?, &workload.definitions)?;
    drop(persisted);
    let (components, work) = diagnose(workload, expected)?;
    if work != expected_work {
        return Err("per-decision policy work differs from preflight".into());
    }
    Ok(Sample {
        components,
        production_game_and_replay_ns,
        encode_ns,
        durable_write_ns,
        production_wall_ns,
        production_memory,
    })
}

fn run() -> Result<()> {
    if cfg!(debug_assertions) {
        return Err("complete profiler requires a release build".into());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (directory, measure) = match args.as_slice() {
        [mode, directory] if mode == "preflight" => (Path::new(directory), None),
        [mode, directory, preflight, warmup, samples, output] if mode == "measure" => (
            Path::new(directory), Some((Path::new(preflight), warmup.parse::<usize>()?, samples.parse::<usize>()?, Path::new(output))),
        ),
        _ => return Err("usage: profile_complete preflight INPUT_DIR | measure INPUT_DIR PREFLIGHT_JSON WARMUP SAMPLES OUTPUT_DIR".into()),
    };
    let workload = Workload {
        case: read(&directory.join("game.json"))?,
        definitions: read(&directory.join("definitions.json"))?,
        budget: read(&directory.join("budget.json"))?,
    };
    if workload.case.flow != Flow::Opening
        || !workload.case.decisions.is_empty()
        || !workload.case.assertions.is_empty()
        || workload.budget.max_decisions == 0
        || workload.budget.work_per_decision == 0
    {
        return Err("expected a seeded unscripted game and positive budgets".into());
    }
    let (recording, work, identity) = baseline(&workload)?;
    let evidence = serde_json::to_value(&identity)?;
    let Some((preflight, warmup, samples, output)) = measure else {
        println!("{}", serde_json::to_string_pretty(&evidence)?);
        return Ok(());
    };
    if evidence != read::<serde_json::Value>(preflight)? {
        return Err("process preflight differs from audited preflight".into());
    }
    if !(1..=100).contains(&warmup) || !(1..=100).contains(&samples) {
        return Err("warmup and samples must be in 1..=100".into());
    }
    fs::create_dir(output)?;
    for index in 0..warmup {
        let path = output.join(format!("warmup-{index}.json"));
        sample(&workload, &recording, &work, &identity, &path)?;
        fs::remove_file(path)?;
    }
    let warmed_memory = memory()?;
    let mut measurements = Vec::with_capacity(samples);
    for index in 0..samples {
        measurements.push(sample(
            &workload,
            &recording,
            &work,
            &identity,
            &output.join(format!("game-{index}.json")),
        )?);
    }
    let report = serde_json::json!({
        "schema": 1, "identity": evidence, "warmup": warmup, "samples": measurements,
        "warmed_memory": warmed_memory, "final_memory": memory()?,
        "executable_sha256": sha(&fs::read(std::env::current_exe()?)?),
    });
    durable_write(
        &output.join("measurements.json"),
        &serde_json::to_vec_pretty(&report)?,
    )
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
