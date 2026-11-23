//! Persistent process workers and durable, source-bound game and match campaigns.
use mtg_cards::Catalog;
use mtg_core::{
    Player,
    game::{Game, Progress},
};
use mtg_replay::rules::{self, Case, Recording};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeSet, VecDeque},
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, ErrorKind, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, String>;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub case: Case,
    pub seeds: Vec<u64>,
    pub max_decisions: usize,
    pub work_per_decision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchConfig {
    pub decks: [mtg_cards::Deck; 2],
    pub plans: [mtg_policy::match_play::Plan; 2],
    pub seeds: Vec<u64>,
    pub max_games: u32,
    pub max_decisions: usize,
    pub work_per_decision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "config", deny_unknown_fields)]
enum CampaignConfig {
    Game(Box<Config>),
    Match(Box<MatchConfig>),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GameInput {
    case: Case,
    seed: u64,
    max_decisions: usize,
    work_per_decision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "input", deny_unknown_fields)]
enum Input {
    Game(Box<GameInput>),
    Match(Box<crate::matches::Config>),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "outcome", deny_unknown_fields)]
enum Outcome {
    Game(Progress),
    Match(crate::matches::Summary),
}
struct RecordInfo {
    outcome: Outcome,
    decisions: usize,
    engine_source_hash: String,
    content_hash: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    input: Input,
    output: PathBuf,
    verify_only: bool,
    catalog: Option<Catalog>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Response {
    input_hash: String,
    result: Result<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Campaign {
    schema: u32,
    config: CampaignConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    catalog: Option<Catalog>,
    executable_sha256: String,
    engine_source_hash: String,
    content_hash: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    campaign_sha256: String,
    input_hash: String,
    recording_sha256: String,
    result: Outcome,
    decisions: usize,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    job: String,
    started_ms: u64,
    worker_pid: u32,
    status: String,
    detail: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub requested: usize,
    pub completed: usize,
    pub resumed: usize,
    pub remaining: usize,
    pub technical_failures: usize,
    pub cancelled: bool,
    pub cancelled_jobs: usize,
    pub unstarted: usize,
    pub outcomes: Outcomes,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Outcomes {
    pub match_wins: [usize; 2],
    pub game_wins: [usize; 2],
    pub game_draws: usize,
}

impl Outcomes {
    fn add(&mut self, outcome: &Outcome) {
        match outcome {
            Outcome::Game(Progress::Winner(player)) => self.game_wins[player.index()] += 1,
            Outcome::Game(Progress::Draw) => self.game_draws += 1,
            Outcome::Game(_) => unreachable!("recordings only contain terminal outcomes"),
            Outcome::Match(summary) => {
                let winner = summary.winner.expect("completed match has a winner");
                self.match_wins[winner.index()] += 1;
                for player in [Player::One, Player::Two] {
                    let i = player.index();
                    self.game_wins[i] += usize::from(summary.wins[i]);
                }
                self.game_draws += summary.draws as usize;
            }
        }
    }
}

fn bytes_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(value).map_err(|e| e.to_string())
}
fn read<T: for<'a> Deserialize<'a>>(path: &Path) -> Result<T> {
    serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{}: {e}", path.display()))
}
fn hash<T: Serialize>(value: &T) -> Result<String> {
    Ok(bytes_hash(&encode(value)?))
}
fn verify_executable(executable: &Path, campaign: &Campaign) -> Result<()> {
    if bytes_hash(&fs::read(executable).map_err(|e| e.to_string())?) != campaign.executable_sha256 {
        return Err("worker executable changed during campaign".into());
    }
    Ok(())
}
fn sync_dir(path: &Path) -> Result<()> {
    File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())
}
fn stage_json<T: Serialize>(path: &Path, value: &T) -> Result<PathBuf> {
    let temporary = path.with_extension("pending");
    // A crashed receipt publication can leave a second name for a committed
    // inode. Unlink the pending name before writing any new bytes.
    match fs::remove_file(&temporary) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let mut file = File::create_new(&temporary).map_err(|e| e.to_string())?;
    file.write_all(&encode(value)?)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(temporary)
}
fn atomic<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let temporary = stage_json(path, value)?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())?;
    sync_dir(path.parent().ok_or("missing parent directory")?)
}
fn publish_receipt(path: &Path, receipt: &Receipt) -> Result<()> {
    let temporary = stage_json(path, receipt)?;
    // A receipt is immutable once linked. Rename would replace an existing hit.
    fs::hard_link(&temporary, path).map_err(|e| format!("publish {}: {e}", path.display()))?;
    fs::remove_file(&temporary).map_err(|e| e.to_string())?;
    sync_dir(path.parent().ok_or("missing receipt directory")?)
}
fn outcome(record: &Recording) -> Result<Progress> {
    let result = record
        .checkpoints
        .last()
        .ok_or("missing final checkpoint")?
        .observations[0]
        .progress
        .clone();
    match result {
        Progress::Winner(_) | Progress::Draw => Ok(result),
        _ => Err("no rules-defined game result".into()),
    }
}
impl Input {
    fn verify(
        &self,
        bytes: &[u8],
        definitions: &mtg_core::game::Definitions,
        catalog: Option<&Catalog>,
    ) -> Result<()> {
        match self {
            Self::Game(input) => {
                let record: Recording = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
                crate::seeded::verify(
                    input.case.opening.as_ref().ok_or("missing opening")?,
                    input.seed,
                    input.max_decisions,
                    &record,
                    definitions,
                )
            }
            Self::Match(config) => {
                let record: crate::matches::MatchRecording =
                    serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
                if record.config != **config {
                    return Err("match recording differs from issued job".into());
                }
                crate::matches::verify_with_admission(&record, definitions, catalog)
            }
        }
    }
    fn execute(
        &self,
        definitions: &mtg_core::game::Definitions,
        catalog: Option<&Catalog>,
    ) -> Result<Vec<u8>> {
        match self {
            Self::Game(input) => encode(&crate::self_play_seeded(
                input.case.clone(),
                definitions,
                input.seed,
                input.max_decisions,
                input.work_per_decision,
            )?),
            Self::Match(config) => {
                let record = crate::matches::play(*config.clone(), definitions, catalog)?;
                crate::matches::verify_with_admission(&record, definitions, catalog)?;
                encode(&record)
            }
        }
    }
    /// Cheap publication checks only. Rules verification stays in watched workers.
    fn inspect(&self, bytes: &[u8]) -> Result<RecordInfo> {
        match self {
            Self::Game(_) => {
                let r: Recording = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
                Ok(RecordInfo {
                    outcome: Outcome::Game(outcome(&r)?),
                    decisions: r.case.decisions.len(),
                    engine_source_hash: r.engine_source_hash,
                    content_hash: r.content_hash,
                })
            }
            Self::Match(config) => {
                let r: crate::matches::MatchRecording =
                    serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
                if r.config != **config
                    || r.result.winner.is_none()
                    || r.match_source_hash != crate::matches::source_hash()?
                {
                    return Err("match recording differs from issued job or has no result".into());
                }
                let decisions = r.events.iter().try_fold(0usize, |n, e| {
                    n.checked_add(match e {
                        crate::matches::Event::Decision { .. } => 1,
                        crate::matches::Event::Game(game) => game.case.decisions.len(),
                    })
                    .ok_or("match decision count overflow")
                })?;
                Ok(RecordInfo {
                    outcome: Outcome::Match(r.result),
                    decisions,
                    engine_source_hash: r.engine_source_hash,
                    content_hash: r.content_hash,
                })
            }
        }
    }
}

/// JSON-lines worker protocol. The supervisor keeps stdin open for its lifetime.
/// EOF terminates immediately, including during a game, so a killed supervisor
/// cannot leave an orphan simulation writing into the campaign directory.
pub fn worker() -> Result<()> {
    let (sender, receiver) = mpsc::sync_channel(1);
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else {
                std::process::exit(2)
            };
            if line.len() > 4 * 1024 * 1024 {
                std::process::exit(2)
            }
            if sender.send(line).is_err() {
                return;
            }
        }
        std::process::exit(0);
    });
    let definitions = mtg_cards::turn_scenario_definitions();
    for line in receiver {
        let request: Request = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        let input_hash = hash(&request.input)?;
        let result = (|| {
            if request.verify_only {
                let bytes = fs::read(&request.output).map_err(|e| e.to_string())?;
                request
                    .input
                    .verify(&bytes, &definitions, request.catalog.as_ref())?;
                return Ok(bytes_hash(&bytes));
            }
            let bytes = request
                .input
                .execute(&definitions, request.catalog.as_ref())?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&request.output)
                .map_err(|e| e.to_string())?;
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
            Ok(bytes_hash(&bytes))
        })();
        let mut output = std::io::stdout().lock();
        serde_json::to_writer(&mut output, &Response { input_hash, result })
            .map_err(|e| e.to_string())?;
        output
            .write_all(b"\n")
            .and_then(|_| output.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
struct Job {
    id: String,
    input: Input,
}
struct Running {
    job: Job,
    start: Instant,
    attempt: PathBuf,
    partial: PathBuf,
}
struct Worker {
    child: Child,
    requests: Option<mpsc::Sender<Request>>,
    delivery: Receiver<Result<()>>,
    delivering: bool,
    writer: Option<thread::JoinHandle<()>>,
    responses: Receiver<Result<Response>>,
    reader: Option<thread::JoinHandle<()>>,
    running: Option<Running>,
}
impl Worker {
    fn start(executable: &Path) -> Result<Self> {
        let mut child = Command::new(executable)
            .arg("gauntlet-worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut stdin = child.stdin.take().ok_or("worker stdin missing")?;
        let stdout = child.stdout.take().ok_or("worker stdout missing")?;
        let (sender, responses) = mpsc::channel();
        let reader = thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let response = line
                    .map_err(|e| e.to_string())
                    .and_then(|line| serde_json::from_str(&line).map_err(|e| e.to_string()));
                if sender.send(response).is_err() {
                    break;
                }
            }
        });
        let (requests, queued) = mpsc::channel::<Request>();
        let (delivered, delivery) = mpsc::channel();
        // Keep pipe backpressure off the scheduler so cancellation and deadlines
        // still apply while the worker is receiving a request.
        let writer = thread::spawn(move || {
            for request in queued {
                let result = serde_json::to_writer(&mut stdin, &request)
                    .map_err(|error| error.to_string())
                    .and_then(|()| {
                        stdin
                            .write_all(b"\n")
                            .and_then(|()| stdin.flush())
                            .map_err(|error| error.to_string())
                    });
                let failed = result.is_err();
                if delivered.send(result).is_err() || failed {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            requests: Some(requests),
            delivery,
            delivering: false,
            writer: Some(writer),
            responses,
            reader: Some(reader),
            running: None,
        })
    }
    fn submit(&mut self, job: Job, dir: &Path, catalog: Option<&Catalog>) -> Result<()> {
        let partial = dir.join("staging").join(format!("{}.json", job.id));
        match fs::remove_file(&partial) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("prepare staging for {}: {error}", job.id)),
        }
        let mut index = 0;
        let attempt = loop {
            let path = dir
                .join("attempts")
                .join(format!("{}-{index}.json", job.id));
            if !path.exists() {
                break path;
            }
            index += 1;
        };
        atomic(
            &attempt,
            &Attempt {
                job: job.id.clone(),
                worker_pid: self.child.id(),
                started_ms: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| e.to_string())?
                    .as_millis()
                    .try_into()
                    .map_err(|_| "clock overflow")?,
                status: "running".into(),
                detail: None,
            },
        )?;
        let request = Request {
            input: job.input.clone(),
            output: partial.clone(),
            verify_only: false,
            catalog: catalog.cloned(),
        };
        self.running = Some(Running {
            job,
            start: Instant::now(),
            attempt,
            partial,
        });
        self.send(request)
    }

    fn send(&mut self, request: Request) -> Result<()> {
        self.requests
            .as_ref()
            .unwrap()
            .send(request)
            .map_err(|_| "worker request writer exited".to_string())?;
        self.delivering = true;
        Ok(())
    }

    fn try_response(&mut self) -> Option<Result<Response>> {
        if self.delivering {
            match self.delivery.try_recv() {
                Ok(Ok(())) => self.delivering = false,
                Ok(Err(error)) => return Some(Err(error)),
                Err(mpsc::TryRecvError::Empty) => return None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Some(Err("worker request writer exited".into()));
                }
            }
        }
        match self.responses.try_recv() {
            Ok(response) => Some(response),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err("worker exited without a result".into()))
            }
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.requests.take();
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}
fn finish_attempt(path: &Path, status: &str, detail: Option<String>) -> Result<()> {
    let mut attempt: Attempt = read(path)?;
    attempt.status = status.into();
    attempt.detail = detail;
    atomic(path, &attempt)
}
fn game_jobs(config: &Config) -> Result<VecDeque<Job>> {
    if config.seeds.is_empty()
        || config.seeds.iter().collect::<BTreeSet<_>>().len() != config.seeds.len()
        || config.max_decisions == 0
        || config.work_per_decision == 0
    {
        return Err("unique seeds and positive deterministic budgets required".into());
    }
    if config.case.flow != rules::Flow::Opening
        || config.case.setup.is_some()
        || !config.case.random_outcomes.is_empty()
        || !config.case.decisions.is_empty()
    {
        return Err("campaign requires an unscripted seeded Opening fixture".into());
    }
    let opening = config
        .case
        .opening
        .as_ref()
        .ok_or("missing opening decks")?;
    if !opening.random_outcomes.is_empty() {
        return Err("campaign cannot supply explicit random outcomes".into());
    }
    let defs = mtg_cards::turn_scenario_definitions();
    Game::start_seeded(&defs, opening, config.seeds[0]).map_err(|e| e.to_string())?;
    let mut jobs = VecDeque::new();
    for seed in &config.seeds {
        for seat in [Player::One, Player::Two] {
            let mut case = config.case.clone();
            case.opening.as_mut().unwrap().starting_player = seat;
            jobs.push_back(Job {
                id: format!("{seed}-{seat:?}"),
                input: Input::Game(Box::new(GameInput {
                    case,
                    seed: *seed,
                    max_decisions: config.max_decisions,
                    work_per_decision: config.work_per_decision,
                })),
            });
        }
    }
    Ok(jobs)
}
fn jobs(config: &CampaignConfig, catalog: Option<&Catalog>) -> Result<VecDeque<Job>> {
    let CampaignConfig::Match(config) = config else {
        let CampaignConfig::Game(config) = config else {
            unreachable!()
        };
        return game_jobs(config);
    };
    if config.seeds.is_empty()
        || config.seeds.iter().collect::<BTreeSet<_>>().len() != config.seeds.len()
        || config.max_games == 0
        || config.max_decisions == 0
        || config.work_per_decision == 0
    {
        return Err("unique seeds and positive deterministic match budgets required".into());
    }
    let definitions = mtg_cards::turn_scenario_definitions();
    let setup = crate::matches::Setup {
        decks: config.decks.clone(),
        first_chooser: Player::One,
        seed: config.seeds[0],
    };
    match catalog {
        Some(catalog) => crate::matches::Match::new(setup, catalog, &definitions)?,
        None => crate::matches::Match::development(setup, &definitions)?,
    };
    for (seat, (deck, plan)) in config.decks.iter().zip(&config.plans).enumerate() {
        crate::session::validate_sideboard_plan(deck, plan)
            .map_err(|error| format!("seat {} sideboard plan: {error}", seat + 1))?;
    }
    let mut jobs = VecDeque::new();
    for seed in &config.seeds {
        for chooser in [Player::One, Player::Two] {
            let input = crate::matches::Config {
                setup: crate::matches::Setup {
                    decks: config.decks.clone(),
                    first_chooser: chooser,
                    seed: *seed,
                },
                plans: config.plans.clone(),
                max_games: config.max_games,
                max_decisions: config.max_decisions,
                work_per_decision: config.work_per_decision,
            };
            jobs.push_back(Job {
                id: format!("{seed}-{chooser:?}"),
                input: Input::Match(Box::new(input)),
            });
        }
    }
    Ok(jobs)
}
fn verify_receipt(
    dir: &Path,
    job: &Job,
    campaign: &Campaign,
    campaign_hash: &str,
    worker: &mut Worker,
    watchdog: Duration,
) -> Result<Outcome> {
    let receipt: Receipt = read(&dir.join("receipts").join(format!("{}.json", job.id)))?;
    let bytes = fs::read(dir.join("recordings").join(format!("{}.json", job.id)))
        .map_err(|e| e.to_string())?;
    if receipt.campaign_sha256 != campaign_hash
        || receipt.input_hash != hash(&job.input)?
        || receipt.recording_sha256 != bytes_hash(&bytes)
    {
        return Err(format!("stale or corrupt receipt for {}", job.id));
    }
    let record = job.input.inspect(&bytes)?;
    if record.engine_source_hash != campaign.engine_source_hash
        || record.content_hash != campaign.content_hash
    {
        return Err("receipt engine or content mismatch".into());
    }
    let request = Request {
        input: job.input.clone(),
        output: dir.join("recordings").join(format!("{}.json", job.id)),
        verify_only: true,
        catalog: campaign.catalog.clone(),
    };
    let started = Instant::now();
    worker.send(request)?;
    let response = loop {
        if dir.join("CANCEL").exists() {
            return Err("cancelled while verifying receipt; no new game result".into());
        }
        if started.elapsed() >= watchdog {
            return Err("external watchdog expired during receipt verification".into());
        }
        if let Some(result) = worker.try_response() {
            break result?;
        }
        thread::sleep(Duration::from_millis(10));
    };
    if response.input_hash != receipt.input_hash || response.result? != receipt.recording_sha256 {
        return Err("verification response mismatch".into());
    }
    if receipt.result != record.outcome || receipt.decisions != record.decisions {
        return Err("receipt summary mismatch".into());
    }
    Ok(record.outcome)
}
/// Run or resume all paired seed/seat jobs. A per-directory OS lock prevents two
/// schedulers writing concurrently. Only verified completion receipts skip work.
/// Watchdog/cancellation incidents have no Magic result and remain retryable.
pub fn run(
    config: Config,
    dir: &Path,
    executable: &Path,
    workers: usize,
    watchdog: Duration,
) -> Result<Report> {
    run_campaign(
        CampaignConfig::Game(Box::new(config)),
        None,
        dir,
        executable,
        workers,
        watchdog,
    )
}
/// Development whole-match jobs, paired by root seed and initial play/draw chooser.
pub fn run_matches(
    config: MatchConfig,
    dir: &Path,
    executable: &Path,
    workers: usize,
    watchdog: Duration,
) -> Result<Report> {
    run_campaign(
        CampaignConfig::Match(Box::new(config)),
        None,
        dir,
        executable,
        workers,
        watchdog,
    )
}
/// Admit both registered pools against the supplied play catalog before running.
pub fn run_qualified_matches(
    config: MatchConfig,
    catalog: Catalog,
    dir: &Path,
    executable: &Path,
    workers: usize,
    watchdog: Duration,
) -> Result<Report> {
    run_campaign(
        CampaignConfig::Match(Box::new(config)),
        Some(catalog),
        dir,
        executable,
        workers,
        watchdog,
    )
}
fn run_campaign(
    config: CampaignConfig,
    catalog: Option<Catalog>,
    dir: &Path,
    executable: &Path,
    workers: usize,
    watchdog: Duration,
) -> Result<Report> {
    if workers == 0 || workers > 64 || watchdog.is_zero() {
        return Err("workers must be 1..64 and watchdog positive".into());
    }
    let mut pending = jobs(&config, catalog.as_ref())?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let dir = fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("LOCK"))
        .map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|e| format!("campaign already running or unavailable: {e}"))?;
    let campaign = Campaign {
        schema: if catalog.is_some() { 3 } else { 2 },
        config,
        catalog,
        executable_sha256: bytes_hash(&fs::read(executable).map_err(|e| e.to_string())?),
        engine_source_hash: rules::engine_source_hash(),
        content_hash: mtg_replay::hash(&mtg_cards::turn_scenario_definitions())
            .map_err(|e| e.to_string())?,
    };
    let manifest = dir.join("campaign.json");
    if manifest.exists() {
        if read::<Campaign>(&manifest)? != campaign {
            return Err("campaign inputs or executable changed; use a new directory".into());
        }
    } else {
        for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_name() != "LOCK"
                && !(entry.file_name() == "campaign.pending"
                    && entry.file_type().map_err(|e| e.to_string())?.is_file())
            {
                return Err("new campaign directory must be empty".into());
            }
        }
        atomic(&manifest, &campaign)?;
    }
    for sub in ["attempts", "staging", "receipts", "recordings"] {
        fs::create_dir_all(dir.join(sub)).map_err(|e| e.to_string())?;
    }
    sync_dir(&dir)?;
    let campaign_hash = bytes_hash(&fs::read(&manifest).map_err(|e| e.to_string())?);
    let expected: BTreeSet<_> = pending.iter().map(|j| format!("{}.json", j.id)).collect();
    for path in fs::read_dir(dir.join("receipts")).map_err(|e| e.to_string())? {
        let entry = path.map_err(|e| e.to_string())?;
        let p = entry.path();
        if p.extension().is_some_and(|e| e == "pending") {
            continue;
        }
        if !entry.file_type().map_err(|e| e.to_string())?.is_file()
            || !expected.contains(entry.file_name().to_string_lossy().as_ref())
        {
            return Err("unexpected completion receipt".into());
        }
    }
    let mut report = Report {
        requested: expected.len(),
        completed: 0,
        resumed: 0,
        remaining: expected.len(),
        technical_failures: 0,
        cancelled: false,
        cancelled_jobs: 0,
        unstarted: 0,
        outcomes: Outcomes::default(),
    };
    let cancel = dir.join("CANCEL");
    if cancel.exists() {
        fs::remove_file(&cancel).map_err(|e| e.to_string())?;
    }
    let mut verifier: Option<Worker> = None;
    let mut uncompleted = VecDeque::new();
    for job in pending {
        if dir
            .join("receipts")
            .join(format!("{}.json", job.id))
            .exists()
        {
            if verifier.is_none() {
                verifier = Some(Worker::start(executable)?);
            }
            let outcome = verify_receipt(
                &dir,
                &job,
                &campaign,
                &campaign_hash,
                verifier.as_mut().unwrap(),
                watchdog,
            )?;
            report.completed += 1;
            report.resumed += 1;
            report.outcomes.add(&outcome);
        } else {
            uncompleted.push_back(job);
        }
    }
    drop(verifier);
    pending = uncompleted;
    for entry in fs::read_dir(dir.join("attempts")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let attempt: Attempt = read(&path)?;
        if attempt.status == "running" {
            let committed = dir
                .join("receipts")
                .join(format!("{}.json", attempt.job))
                .exists();
            finish_attempt(
                &path,
                if committed {
                    "completed"
                } else {
                    "interrupted"
                },
                Some("recovered after supervisor interruption".into()),
            )?;
        }
    }
    let mut pool: Vec<Option<Worker>> = (0..workers.min(pending.len())).map(|_| None).collect();
    loop {
        if cancel.exists() {
            report.cancelled = true;
            for worker in pool.iter_mut().flatten() {
                if let Some(r) = worker.running.take() {
                    finish_attempt(
                        &r.attempt,
                        "cancelled",
                        Some("explicit cancellation; no game result".into()),
                    )?;
                    report.cancelled_jobs += 1;
                }
            }
            break;
        }
        let mut live = false;
        for slot in &mut pool {
            if slot.is_none() && !pending.is_empty() {
                *slot = Some(Worker::start(executable)?);
            }
            let Some(worker) = slot else { continue };
            if worker.running.is_none() {
                if let Some(job) = pending.pop_front() {
                    if let Err(error) = worker.submit(job, &dir, campaign.catalog.as_ref()) {
                        let Some(running) = worker.running.take() else {
                            return Err(error);
                        };
                        finish_attempt(&running.attempt, "technical_failure", Some(error))?;
                        report.technical_failures += 1;
                        *slot = None;
                        live = true;
                        continue;
                    }
                } else {
                    continue;
                }
            }
            live = true;
            let result = worker.try_response().or_else(|| {
                (worker.running.as_ref().unwrap().start.elapsed() >= watchdog)
                    .then(|| Err("external watchdog expired; no game result".into()))
            });
            let Some(result) = result else { continue };
            let running = worker.running.take().unwrap();
            let completed = (|| {
                let response = result?;
                if response.input_hash != hash(&running.job.input)? {
                    return Err("worker response input mismatch".into());
                }
                let digest = response.result?;
                let bytes = fs::read(&running.partial).map_err(|e| e.to_string())?;
                if bytes_hash(&bytes) != digest {
                    return Err("worker output digest mismatch".into());
                }
                let record = running.job.input.inspect(&bytes)?;
                if record.engine_source_hash != campaign.engine_source_hash
                    || record.content_hash != campaign.content_hash
                {
                    return Err("worker engine or content mismatch".into());
                }
                verify_executable(executable, &campaign)?;
                let receipt_path = dir
                    .join("receipts")
                    .join(format!("{}.json", running.job.id));
                match receipt_path.symlink_metadata() {
                    Err(e) if e.kind() == ErrorKind::NotFound => {}
                    Err(e) => return Err(e.to_string()),
                    Ok(_) => return Err("completion receipt already exists".into()),
                }
                fs::rename(
                    &running.partial,
                    dir.join("recordings")
                        .join(format!("{}.json", running.job.id)),
                )
                .map_err(|e| e.to_string())?;
                sync_dir(&dir.join("recordings"))?;
                Ok((
                    receipt_path,
                    Receipt {
                        campaign_sha256: campaign_hash.clone(),
                        input_hash: response.input_hash,
                        recording_sha256: digest,
                        result: record.outcome,
                        decisions: record.decisions,
                    },
                ))
            })();
            match completed {
                Ok((path, receipt)) => {
                    publish_receipt(&path, &receipt)?;
                    report.completed += 1;
                    report.outcomes.add(&receipt.result);
                    finish_attempt(&running.attempt, "completed", None)?;
                }
                Err(error) => {
                    report.technical_failures += 1;
                    finish_attempt(&running.attempt, "technical_failure", Some(error))?;
                    *slot = None;
                }
            }
        }
        if pending.is_empty() && !live {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    drop(pool);
    report.remaining = report.requested - report.completed;
    report.unstarted = pending.len();
    // A resume-only run publishes nothing, so also guard its verification window.
    verify_executable(executable, &campaign)?;
    Ok(report)
}
pub fn cancel(dir: &Path) -> Result<()> {
    if !dir.join("campaign.json").is_file() {
        return Err("campaign does not exist".into());
    }
    let file = File::create(dir.join("CANCEL")).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    sync_dir(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staging_failure_does_not_create_a_running_attempt() {
        let dir = std::env::temp_dir().join(format!("magic-b02-staging-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("attempts")).unwrap();
        fs::create_dir_all(dir.join("staging/1-One.json")).unwrap();
        let config = serde_json::from_str(include_str!(
            "../../../fixtures/gauntlet/forest-creature-matches.json"
        ))
        .unwrap();
        let job = jobs(&CampaignConfig::Match(Box::new(config)), None)
            .unwrap()
            .pop_front()
            .unwrap();
        let mut worker = Worker::start(Path::new("/bin/true")).unwrap();
        let error = worker.submit(job, &dir, None).unwrap_err();
        let attempts = fs::read_dir(dir.join("attempts")).unwrap().count();
        fs::remove_dir_all(dir).unwrap();
        assert!(error.contains("prepare staging for 1-One"), "{error}");
        assert!(worker.running.is_none());
        assert_eq!(attempts, 0);
    }

    #[test]
    fn receipt_publication_cannot_overwrite_a_committed_receipt() {
        let dir = std::env::temp_dir().join(format!("magic-b02-receipt-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("job.json");
        let mut receipt = Receipt {
            campaign_sha256: "campaign".into(),
            input_hash: "job".into(),
            recording_sha256: "recording".into(),
            result: Outcome::Game(Progress::Draw),
            decisions: 1,
        };
        publish_receipt(&path, &receipt).unwrap();
        let original = fs::read(&path).unwrap();
        // Crash after linking, before unlinking the staged name.
        fs::hard_link(&path, path.with_extension("pending")).unwrap();
        receipt.decisions = 2;
        let duplicate = publish_receipt(&path, &receipt);
        let after = fs::read(&path).unwrap();
        fs::remove_dir_all(dir).unwrap();
        assert!(duplicate.unwrap_err().starts_with("publish "));
        assert_eq!(after, original);
    }
}
