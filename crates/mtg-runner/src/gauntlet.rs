//! Persistent process workers and durable, source-bound game and match campaigns.
use mtg_cards::Catalog;
use mtg_core::{
    Player,
    game::{Game, Progress},
};
use mtg_replay::rules::{self, Case, Recording};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, String>;

const IPC_BUFFER_CAPACITY: usize = 64 * 1024;
const STREAM_BUFFER_CAPACITY: usize = 256 * 1024;
/// Bounded worker stdin line cap (64 MiB): comfortably accepts full Oracle
/// catalogs (>5 MiB) and large match plans while still bounding untrusted input.
const MAX_IPC_LINE_BYTES: usize = 64 * 1024 * 1024;
const CANCEL_POLL_INTERVAL: Duration = Duration::from_millis(10);
const INSPECT_ABORT_CHECK_BYTES: usize = 1024 * 1024;
const MAX_CAPTURE_VALUE_BYTES: usize = 32 * 1024 * 1024;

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
struct WorkerInit {
    catalog: Option<Catalog>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    input: Input,
    output: PathBuf,
    verify_only: bool,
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
#[derive(Clone, Serialize, Deserialize)]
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
fn file_hash_and_stat(path: &Path) -> Result<(String, ExecutableStat)> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let stat = ExecutableStat::from_metadata(&file.metadata().map_err(|e| e.to_string())?);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_BUFFER_CAPACITY];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok((format!("{:x}", hasher.finalize()), stat))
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExecutableStat {
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    len: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
}

impl ExecutableStat {
    fn from_metadata(meta: &fs::Metadata) -> Self {
        Self {
            #[cfg(unix)]
            dev: meta.dev(),
            #[cfg(unix)]
            ino: meta.ino(),
            len: meta.len(),
            modified: meta.modified().ok(),
            #[cfg(unix)]
            ctime: meta.ctime(),
            #[cfg(unix)]
            ctime_nsec: meta.ctime_nsec(),
        }
    }

    fn of(path: &Path) -> Result<Self> {
        let meta = fs::metadata(path).map_err(|e| e.to_string())?;
        Ok(Self::from_metadata(&meta))
    }
}

struct ExecutableGuard<'a> {
    path: &'a Path,
    expected_sha256: String,
    baseline_stat: ExecutableStat,
}

impl<'a> ExecutableGuard<'a> {
    fn new(path: &'a Path) -> Result<Self> {
        let (expected_sha256, baseline_stat) = file_hash_and_stat(path)?;
        Ok(Self {
            path,
            expected_sha256,
            baseline_stat,
        })
    }

    fn sha256(&self) -> &str {
        &self.expected_sha256
    }

    /// Fast per-job check: only re-hashes the executable if filesystem metadata changed.
    fn verify_if_changed(&mut self) -> Result<()> {
        let current = ExecutableStat::of(self.path)?;
        #[cfg(unix)]
        if current == self.baseline_stat {
            return Ok(());
        }
        #[cfg(not(unix))]
        let _ = &current;
        self.verify_full()
    }

    /// Unconditional full streaming SHA-256 verification (used at campaign end and on metadata change).
    fn verify_full(&mut self) -> Result<()> {
        let (digest, stat) = file_hash_and_stat(self.path)?;
        if digest != self.expected_sha256 {
            return Err("worker executable changed during campaign".into());
        }
        self.baseline_stat = stat;
        Ok(())
    }
}

struct HashingWriter<W> {
    inner: W,
    hasher: Sha256,
}

impl<W> HashingWriter<W> {
    fn new(inner: W) -> Self {
        Self {
            inner,
            hasher: Sha256::new(),
        }
    }

    fn into_parts(self) -> (W, String) {
        (self.inner, format!("{:x}", self.hasher.finalize()))
    }
}

impl<W: Write> Write for HashingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.hasher.update(&buf[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

struct AbortCheck<'a> {
    cancel: Option<&'a Path>,
    deadline: Option<Instant>,
    cancel_msg: &'static str,
    timeout_msg: &'static str,
    triggered: Option<String>,
}

impl<'a> AbortCheck<'a> {
    fn none() -> Self {
        Self {
            cancel: None,
            deadline: None,
            cancel_msg: "",
            timeout_msg: "",
            triggered: None,
        }
    }

    fn poll(&mut self) -> std::io::Result<()> {
        if let Some(cancel) = self.cancel
            && cancel.exists()
        {
            self.triggered = Some(self.cancel_msg.into());
            return Err(std::io::Error::other("aborted"));
        }
        if let Some(deadline) = self.deadline
            && Instant::now() >= deadline
        {
            self.triggered = Some(self.timeout_msg.into());
            return Err(std::io::Error::other("aborted"));
        }
        Ok(())
    }
}

struct HashingReader<'a, 'b, R> {
    inner: R,
    hasher: Sha256,
    since_check: usize,
    abort: &'a mut AbortCheck<'b>,
}

impl<'a, 'b, R: Read> HashingReader<'a, 'b, R> {
    fn new(inner: R, abort: &'a mut AbortCheck<'b>) -> Self {
        Self {
            inner,
            hasher: Sha256::new(),
            since_check: 0,
            abort,
        }
    }

    fn finish_hashing(mut self) -> std::io::Result<String> {
        let mut buf = [0u8; STREAM_BUFFER_CAPACITY];
        loop {
            let n = self.read(&mut buf)?;
            if n == 0 {
                break;
            }
        }
        Ok(format!("{:x}", self.hasher.finalize()))
    }
}

impl<R: Read> Read for HashingReader<'_, '_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.since_check >= INSPECT_ABORT_CHECK_BYTES {
            self.since_check = 0;
            self.abort.poll()?;
        }
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.hasher.update(&buf[..n]);
            self.since_check += n;
        }
        Ok(n)
    }
}

fn sync_dir(path: &Path) -> Result<()> {
    File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())
}
fn stage_bytes(path: &Path, bytes: &[u8], sync: bool) -> Result<PathBuf> {
    let temporary = path.with_extension("pending");
    // A crashed receipt publication can leave a second name for a committed
    // inode. Unlink the pending name before writing any new bytes.
    match fs::remove_file(&temporary) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let mut file = File::create_new(&temporary).map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    if sync {
        file.sync_all().map_err(|e| e.to_string())?;
    }
    Ok(temporary)
}
fn stage_json<T: Serialize>(path: &Path, value: &T) -> Result<PathBuf> {
    stage_bytes(path, &encode(value)?, true)
}
fn atomic_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = stage_bytes(path, bytes, true)?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())?;
    sync_dir(path.parent().ok_or("missing parent directory")?)
}
fn atomic_unsynced<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let temporary = stage_bytes(path, &encode(value)?, false)?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())
}
fn publish_receipt(path: &Path, receipt: &Receipt) -> Result<()> {
    let temporary = stage_json(path, receipt)?;
    // A receipt is immutable once linked. Rename would replace an existing hit.
    fs::hard_link(&temporary, path).map_err(|e| format!("publish {}: {e}", path.display()))?;
    fs::remove_file(&temporary).map_err(|e| e.to_string())?;
    sync_dir(path.parent().ok_or("missing receipt directory")?)
}

#[derive(Deserialize)]
struct LightView {
    progress: Progress,
}
#[derive(Deserialize)]
struct LightObservations(LightView, IgnoredAny);
#[derive(Deserialize)]
struct LightCheckpoint {
    observations: LightObservations,
}

/// Fast slice-based streaming JSON reader over `BufRead`.
/// Avoids `serde_json::from_reader`'s byte-at-a-time `Read::bytes()` overhead while
/// skipping massive `checkpoints` arrays in O(1) memory at memory/SHA-256 speed.
struct JsonStream<R> {
    reader: R,
}

impl<R: BufRead> JsonStream<R> {
    fn new(reader: R) -> Self {
        Self { reader }
    }

    fn into_inner(self) -> R {
        self.reader
    }

    fn peek_byte(&mut self) -> Result<Option<u8>> {
        let buf = self.reader.fill_buf().map_err(|e| e.to_string())?;
        Ok(buf.first().copied())
    }

    fn skip_ws(&mut self) -> Result<()> {
        loop {
            let buf = self.reader.fill_buf().map_err(|e| e.to_string())?;
            if buf.is_empty() {
                return Ok(());
            }
            let mut i = 0;
            while i < buf.len() && matches!(buf[i], b' ' | b'\t' | b'\r' | b'\n') {
                i += 1;
            }
            let done = i < buf.len();
            self.reader.consume(i);
            if done {
                return Ok(());
            }
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<()> {
        self.skip_ws()?;
        match self.peek_byte()? {
            Some(b) if b == expected => {
                self.reader.consume(1);
                Ok(())
            }
            Some(b) => Err(format!(
                "expected '{}' in JSON, found '{}'",
                expected as char, b as char
            )),
            None => Err(format!(
                "expected '{}' in JSON, found EOF",
                expected as char
            )),
        }
    }

    fn scan_string(&mut self, mut capture: Option<(&mut Vec<u8>, usize)>) -> Result<()> {
        self.expect_byte(b'"')?;
        if let Some((out, max_bytes)) = capture.as_mut() {
            if out.len() >= *max_bytes {
                return Err("captured JSON string exceeds limit".into());
            }
            out.push(b'"');
        }
        let mut escaped = false;
        loop {
            let buf = self.reader.fill_buf().map_err(|e| e.to_string())?;
            if buf.is_empty() {
                return Err("unterminated JSON string".into());
            }
            let mut i = 0;
            let mut finished = false;
            while i < buf.len() {
                let b = buf[i];
                i += 1;
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    finished = true;
                    break;
                }
            }
            if let Some((out, max_bytes)) = capture.as_mut() {
                if out.len() + i > *max_bytes {
                    return Err("captured JSON string exceeds limit".into());
                }
                out.extend_from_slice(&buf[..i]);
            }
            self.reader.consume(i);
            if finished {
                return Ok(());
            }
        }
    }

    fn read_string(&mut self, scratch: &mut Vec<u8>) -> Result<String> {
        scratch.clear();
        self.scan_string(Some((scratch, 1024 * 1024)))?;
        serde_json::from_slice(scratch).map_err(|e| e.to_string())
    }

    fn scan_value(&mut self, mut capture: Option<(&mut Vec<u8>, usize)>) -> Result<()> {
        self.skip_ws()?;
        let Some(first) = self.peek_byte()? else {
            return Err("unexpected EOF expecting JSON value".into());
        };
        match first {
            b'"' => self.scan_string(capture),
            b'{' | b'[' => {
                let expected_close = if first == b'{' { b'}' } else { b']' };
                self.reader.consume(1);
                if let Some((out, max_bytes)) = capture.as_mut() {
                    if out.len() >= *max_bytes {
                        return Err("captured JSON value exceeds limit".into());
                    }
                    out.push(first);
                }
                let mut depth = 1usize;
                let mut in_string = false;
                let mut escaped = false;
                let mut last_close = 0u8;
                while depth > 0 {
                    let buf = self.reader.fill_buf().map_err(|e| e.to_string())?;
                    if buf.is_empty() {
                        return Err("unexpected EOF while scanning JSON container".into());
                    }
                    let mut i = 0;
                    while i < buf.len() {
                        let byte = buf[i];
                        i += 1;
                        if in_string {
                            if escaped {
                                escaped = false;
                            } else if byte == b'\\' {
                                escaped = true;
                            } else if byte == b'"' {
                                in_string = false;
                            }
                        } else {
                            match byte {
                                b'"' => in_string = true,
                                b'{' | b'[' => depth += 1,
                                b'}' | b']' => {
                                    depth -= 1;
                                    if depth == 0 {
                                        last_close = byte;
                                        break;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    if let Some((out, max_bytes)) = capture.as_mut() {
                        if out.len() + i > *max_bytes {
                            return Err("captured JSON value exceeds limit".into());
                        }
                        out.extend_from_slice(&buf[..i]);
                    }
                    self.reader.consume(i);
                }
                if last_close != expected_close {
                    return Err("mismatched JSON container delimiter".into());
                }
                Ok(())
            }
            b'-' | b'0'..=b'9' | b't' | b'f' | b'n' => {
                let mut consumed_any = false;
                loop {
                    let buf = self.reader.fill_buf().map_err(|e| e.to_string())?;
                    if buf.is_empty() {
                        break;
                    }
                    let mut i = 0;
                    while i < buf.len()
                        && !matches!(buf[i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n')
                    {
                        i += 1;
                    }
                    let done = i < buf.len();
                    if i > 0 {
                        consumed_any = true;
                        if let Some((out, max_bytes)) = capture.as_mut() {
                            if out.len() + i > *max_bytes {
                                return Err("captured JSON primitive exceeds limit".into());
                            }
                            out.extend_from_slice(&buf[..i]);
                        }
                        self.reader.consume(i);
                    }
                    if done {
                        break;
                    }
                }
                if !consumed_any {
                    return Err("empty JSON primitive".into());
                }
                Ok(())
            }
            other => Err(format!("unexpected JSON token '{}'", other as char)),
        }
    }

    fn skip_value(&mut self) -> Result<()> {
        self.scan_value(None)
    }

    fn capture_value(&mut self, out: &mut Vec<u8>) -> Result<()> {
        out.clear();
        self.scan_value(Some((out, MAX_CAPTURE_VALUE_BYTES)))
    }

    fn count_array_elements(&mut self) -> Result<usize> {
        self.expect_byte(b'[')?;
        self.skip_ws()?;
        if self.peek_byte()? == Some(b']') {
            self.reader.consume(1);
            return Ok(0);
        }
        let mut count = 0usize;
        loop {
            self.skip_value()?;
            count = count.checked_add(1).ok_or("decision count overflow")?;
            self.skip_ws()?;
            match self.peek_byte()? {
                Some(b',') => self.reader.consume(1),
                Some(b']') => {
                    self.reader.consume(1);
                    return Ok(count);
                }
                _ => return Err("expected ',' or ']' in JSON array".into()),
            }
        }
    }

    fn read_case_decisions(&mut self, scratch: &mut Vec<u8>) -> Result<usize> {
        self.expect_byte(b'{')?;
        self.skip_ws()?;
        let mut decisions: Option<usize> = None;
        if self.peek_byte()? == Some(b'}') {
            self.reader.consume(1);
            return Err("missing `decisions` in case".into());
        }
        loop {
            let key = self.read_string(scratch)?;
            self.expect_byte(b':')?;
            if key == "decisions" {
                if decisions.is_some() {
                    return Err("duplicate `decisions` field".into());
                }
                decisions = Some(self.count_array_elements()?);
            } else {
                self.skip_value()?;
            }
            self.skip_ws()?;
            match self.peek_byte()? {
                Some(b',') => self.reader.consume(1),
                Some(b'}') => {
                    self.reader.consume(1);
                    return decisions.ok_or_else(|| "missing `decisions` in case".into());
                }
                _ => return Err("expected ',' or '}' in case object".into()),
            }
        }
    }

    fn read_last_checkpoint_progress(&mut self, scratch: &mut Vec<u8>) -> Result<Option<Progress>> {
        self.expect_byte(b'[')?;
        self.skip_ws()?;
        if self.peek_byte()? == Some(b']') {
            self.reader.consume(1);
            return Ok(None);
        }
        loop {
            self.capture_value(scratch)?;
            self.skip_ws()?;
            match self.peek_byte()? {
                Some(b',') => self.reader.consume(1),
                Some(b']') => {
                    self.reader.consume(1);
                    break;
                }
                _ => return Err("expected ',' or ']' in checkpoints array".into()),
            }
        }
        let cp: LightCheckpoint = serde_json::from_slice(scratch).map_err(|e| e.to_string())?;
        Ok(Some(cp.observations.0.progress))
    }

    fn read_match_game_decisions(&mut self, scratch: &mut Vec<u8>) -> Result<usize> {
        self.expect_byte(b'{')?;
        self.skip_ws()?;
        let mut decisions: Option<usize> = None;
        if self.peek_byte()? == Some(b'}') {
            self.reader.consume(1);
            return Err("missing `case` in match game".into());
        }
        loop {
            let key = self.read_string(scratch)?;
            self.expect_byte(b':')?;
            if key == "case" {
                if decisions.is_some() {
                    return Err("duplicate `case` field in match game".into());
                }
                decisions = Some(self.read_case_decisions(scratch)?);
            } else {
                self.skip_value()?;
            }
            self.skip_ws()?;
            match self.peek_byte()? {
                Some(b',') => self.reader.consume(1),
                Some(b'}') => {
                    self.reader.consume(1);
                    return decisions.ok_or_else(|| "missing `case` in match game".into());
                }
                _ => return Err("expected ',' or '}' in match game object".into()),
            }
        }
    }

    fn read_match_events_decisions(&mut self, scratch: &mut Vec<u8>) -> Result<usize> {
        self.expect_byte(b'[')?;
        self.skip_ws()?;
        if self.peek_byte()? == Some(b']') {
            self.reader.consume(1);
            return Ok(0);
        }
        let mut total = 0usize;
        loop {
            self.expect_byte(b'{')?;
            let variant = self.read_string(scratch)?;
            self.expect_byte(b':')?;
            let delta = match variant.as_str() {
                "Decision" => {
                    self.skip_value()?;
                    1
                }
                "Game" => self.read_match_game_decisions(scratch)?,
                other => return Err(format!("unknown match event variant `{other}`")),
            };
            self.expect_byte(b'}')?;
            total = total
                .checked_add(delta)
                .ok_or("match decision count overflow")?;
            self.skip_ws()?;
            match self.peek_byte()? {
                Some(b',') => self.reader.consume(1),
                Some(b']') => {
                    self.reader.consume(1);
                    return Ok(total);
                }
                _ => return Err("expected ',' or ']' in match events array".into()),
            }
        }
    }

    fn expect_eof(&mut self) -> Result<()> {
        self.skip_ws()?;
        if self.peek_byte()?.is_some() {
            return Err("trailing characters after JSON document".into());
        }
        Ok(())
    }
}

fn inspect_game_stream<R: BufRead>(stream: &mut JsonStream<R>) -> Result<RecordInfo> {
    let mut scratch = Vec::with_capacity(4096);
    stream.expect_byte(b'{')?;
    stream.skip_ws()?;
    if stream.peek_byte()? == Some(b'}') {
        stream.reader.consume(1);
        return Err("empty game recording object".into());
    }
    let mut schema: Option<u32> = None;
    let mut engine_source_hash: Option<String> = None;
    let mut content_hash: Option<String> = None;
    let mut decisions: Option<usize> = None;
    let mut checkpoints: Option<Option<Progress>> = None;
    loop {
        let key = stream.read_string(&mut scratch)?;
        stream.expect_byte(b':')?;
        match key.as_str() {
            "schema" => {
                if schema.is_some() {
                    return Err("duplicate `schema` field".into());
                }
                stream.capture_value(&mut scratch)?;
                schema = Some(serde_json::from_slice(&scratch).map_err(|e| e.to_string())?);
            }
            "engine_source_hash" => {
                if engine_source_hash.is_some() {
                    return Err("duplicate `engine_source_hash` field".into());
                }
                engine_source_hash = Some(stream.read_string(&mut scratch)?);
            }
            "content_hash" => {
                if content_hash.is_some() {
                    return Err("duplicate `content_hash` field".into());
                }
                content_hash = Some(stream.read_string(&mut scratch)?);
            }
            "case" => {
                if decisions.is_some() {
                    return Err("duplicate `case` field".into());
                }
                decisions = Some(stream.read_case_decisions(&mut scratch)?);
            }
            "checkpoints" => {
                if checkpoints.is_some() {
                    return Err("duplicate `checkpoints` field".into());
                }
                checkpoints = Some(stream.read_last_checkpoint_progress(&mut scratch)?);
            }
            other => return Err(format!("unknown field `{other}` in game recording")),
        }
        stream.skip_ws()?;
        match stream.peek_byte()? {
            Some(b',') => stream.reader.consume(1),
            Some(b'}') => {
                stream.reader.consume(1);
                break;
            }
            _ => return Err("expected ',' or '}' in game recording".into()),
        }
    }
    stream.expect_eof()?;
    let _schema = schema.ok_or("missing `schema` field")?;
    let engine_source_hash = engine_source_hash.ok_or("missing `engine_source_hash` field")?;
    let content_hash = content_hash.ok_or("missing `content_hash` field")?;
    let decisions = decisions.ok_or("missing `case` field")?;
    let result = checkpoints
        .ok_or("missing `checkpoints` field")?
        .ok_or("missing final checkpoint")?;
    let progress = match result {
        Progress::Winner(_) | Progress::Draw => result,
        _ => return Err("no rules-defined game result".into()),
    };
    Ok(RecordInfo {
        outcome: Outcome::Game(progress),
        decisions,
        engine_source_hash,
        content_hash,
    })
}

fn inspect_match_stream<R: BufRead>(
    stream: &mut JsonStream<R>,
    expected_config: &crate::matches::Config,
    expected_match_source_hash: Option<&str>,
) -> Result<RecordInfo> {
    let mut scratch = Vec::with_capacity(4096);
    stream.expect_byte(b'{')?;
    stream.skip_ws()?;
    if stream.peek_byte()? == Some(b'}') {
        stream.reader.consume(1);
        return Err("empty match recording object".into());
    }
    let mut schema: Option<u32> = None;
    let mut match_source_hash: Option<String> = None;
    let mut engine_source_hash: Option<String> = None;
    let mut content_hash: Option<String> = None;
    let mut config: Option<crate::matches::Config> = None;
    let mut decisions: Option<usize> = None;
    let mut result: Option<crate::matches::Summary> = None;
    loop {
        let key = stream.read_string(&mut scratch)?;
        stream.expect_byte(b':')?;
        match key.as_str() {
            "schema" => {
                if schema.is_some() {
                    return Err("duplicate `schema` field".into());
                }
                stream.capture_value(&mut scratch)?;
                schema = Some(serde_json::from_slice(&scratch).map_err(|e| e.to_string())?);
            }
            "match_source_hash" => {
                if match_source_hash.is_some() {
                    return Err("duplicate `match_source_hash` field".into());
                }
                match_source_hash = Some(stream.read_string(&mut scratch)?);
            }
            "engine_source_hash" => {
                if engine_source_hash.is_some() {
                    return Err("duplicate `engine_source_hash` field".into());
                }
                engine_source_hash = Some(stream.read_string(&mut scratch)?);
            }
            "content_hash" => {
                if content_hash.is_some() {
                    return Err("duplicate `content_hash` field".into());
                }
                content_hash = Some(stream.read_string(&mut scratch)?);
            }
            "config" => {
                if config.is_some() {
                    return Err("duplicate `config` field".into());
                }
                stream.capture_value(&mut scratch)?;
                config = Some(serde_json::from_slice(&scratch).map_err(|e| e.to_string())?);
            }
            "events" => {
                if decisions.is_some() {
                    return Err("duplicate `events` field".into());
                }
                decisions = Some(stream.read_match_events_decisions(&mut scratch)?);
            }
            "result" => {
                if result.is_some() {
                    return Err("duplicate `result` field".into());
                }
                stream.capture_value(&mut scratch)?;
                result = Some(serde_json::from_slice(&scratch).map_err(|e| e.to_string())?);
            }
            other => return Err(format!("unknown field `{other}` in match recording")),
        }
        stream.skip_ws()?;
        match stream.peek_byte()? {
            Some(b',') => stream.reader.consume(1),
            Some(b'}') => {
                stream.reader.consume(1);
                break;
            }
            _ => return Err("expected ',' or '}' in match recording".into()),
        }
    }
    stream.expect_eof()?;
    let _schema = schema.ok_or("missing `schema` field")?;
    let match_source_hash = match_source_hash.ok_or("missing `match_source_hash` field")?;
    let engine_source_hash = engine_source_hash.ok_or("missing `engine_source_hash` field")?;
    let content_hash = content_hash.ok_or("missing `content_hash` field")?;
    let config = config.ok_or("missing `config` field")?;
    let decisions = decisions.ok_or("missing `events` field")?;
    let result = result.ok_or("missing `result` field")?;
    let expected_source = match expected_match_source_hash {
        Some(h) => h.to_owned(),
        None => crate::matches::source_hash()?,
    };
    if config != *expected_config || result.winner.is_none() || match_source_hash != expected_source
    {
        return Err("match recording differs from issued job or has no result".into());
    }
    Ok(RecordInfo {
        outcome: Outcome::Match(result),
        decisions,
        engine_source_hash,
        content_hash,
    })
}

fn write_pretty_hashed<T: Serialize>(path: &Path, value: &T) -> Result<String> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    let mut writer = BufWriter::with_capacity(STREAM_BUFFER_CAPACITY, HashingWriter::new(file));
    serde_json::to_writer_pretty(&mut writer, value).map_err(|e| e.to_string())?;
    let hw = writer
        .into_inner()
        .map_err(|e| e.into_error().to_string())?;
    let (file, digest) = hw.into_parts();
    file.sync_all().map_err(|e| e.to_string())?;
    Ok(digest)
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

    fn execute_to_file(
        &self,
        output: &Path,
        definitions: &mtg_core::game::Definitions,
        catalog: Option<&Catalog>,
    ) -> Result<String> {
        match self {
            Self::Game(input) => {
                let record = crate::self_play_seeded(
                    input.case.clone(),
                    definitions,
                    input.seed,
                    input.max_decisions,
                    input.work_per_decision,
                )?;
                write_pretty_hashed(output, &record)
            }
            Self::Match(config) => {
                let record = crate::matches::play(*config.clone(), definitions, catalog)?;
                crate::matches::verify_with_admission(&record, definitions, catalog)?;
                write_pretty_hashed(output, &record)
            }
        }
    }

    /// Single-pass streaming SHA-256 + lightweight metadata extraction.
    /// Skips large checkpoint payloads so the supervisor keeps O(1) memory even on
    /// 100+ MiB match recordings. Rules verification stays in watched workers.
    fn inspect_file(
        &self,
        path: &Path,
        expected_match_source_hash: Option<&str>,
        abort: &mut AbortCheck<'_>,
    ) -> Result<(String, Result<RecordInfo>)> {
        if let Err(e) = abort.poll() {
            return Err(abort.triggered.take().unwrap_or_else(|| e.to_string()));
        }
        let file = File::open(path).map_err(|e| e.to_string())?;
        let reader =
            BufReader::with_capacity(STREAM_BUFFER_CAPACITY, HashingReader::new(file, abort));
        let mut stream = JsonStream::new(reader);
        let parsed: Result<RecordInfo> = match self {
            Self::Game(_) => inspect_game_stream(&mut stream),
            Self::Match(config) => {
                inspect_match_stream(&mut stream, config, expected_match_source_hash)
            }
        };
        let hr = stream.into_inner().into_inner();
        if let Some(reason) = hr.abort.triggered.take() {
            return Err(reason);
        }
        let digest = match hr.finish_hashing() {
            Ok(digest) => digest,
            Err(e) => {
                return Err(abort.triggered.take().unwrap_or_else(|| e.to_string()));
            }
        };
        Ok((digest, parsed))
    }
}

/// Extract only the catalog entries referenced by the campaign's registered decks.
/// `Deck::validate_for_play` only consults entries for cards present in the deck pools,
/// while `campaign.json` still pins and verifies the full caller-supplied catalog.
fn worker_catalog(config: &CampaignConfig, catalog: Option<&Catalog>) -> Option<Catalog> {
    let catalog = catalog?;
    let CampaignConfig::Match(match_config) = config else {
        return Some(catalog.clone());
    };
    let mut cards = BTreeMap::new();
    for deck in &match_config.decks {
        for name in deck.main.keys().chain(deck.sideboard.keys()) {
            if let Some(card) = catalog.cards.get(name) {
                cards.insert(name.clone(), card.clone());
            }
        }
    }
    Some(Catalog { cards })
}

fn encode_worker_init(config: &CampaignConfig, catalog: Option<&Catalog>) -> Result<Arc<Vec<u8>>> {
    let init = WorkerInit {
        catalog: worker_catalog(config, catalog),
    };
    let mut buf = Vec::with_capacity(1024);
    serde_json::to_writer(&mut buf, &init).map_err(|e| e.to_string())?;
    buf.push(b'\n');
    Ok(Arc::new(buf))
}

/// JSON-lines worker protocol. The supervisor sends one `WorkerInit` line followed
/// by job `Request` lines, keeping stdin open for the worker's lifetime. EOF
/// terminates immediately, including during a game, so a killed supervisor cannot
/// leave an orphan simulation writing into the campaign directory.
pub fn worker() -> Result<()> {
    let (sender, receiver) = mpsc::sync_channel::<String>(2);
    thread::spawn(move || {
        let mut stdin = BufReader::with_capacity(IPC_BUFFER_CAPACITY, std::io::stdin().lock());
        loop {
            let mut line = String::new();
            let read = stdin
                .by_ref()
                .take((MAX_IPC_LINE_BYTES + 1) as u64)
                .read_line(&mut line);
            match read {
                Ok(0) => std::process::exit(0),
                Ok(n) if n > MAX_IPC_LINE_BYTES => std::process::exit(2),
                Ok(_) => {
                    if sender.send(line).is_err() {
                        return;
                    }
                }
                Err(_) => std::process::exit(2),
            }
        }
    });
    let definitions = mtg_cards::turn_scenario_definitions();
    let Ok(init_line) = receiver.recv() else {
        return Ok(());
    };
    let init: WorkerInit = serde_json::from_str(&init_line).map_err(|e| e.to_string())?;
    let mut out_buf = Vec::with_capacity(256);
    for line in receiver {
        let request: Request = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        let input_hash = hash(&request.input)?;
        let result = (|| {
            if request.verify_only {
                let bytes = fs::read(&request.output).map_err(|e| e.to_string())?;
                request
                    .input
                    .verify(&bytes, &definitions, init.catalog.as_ref())?;
                return Ok(bytes_hash(&bytes));
            }
            request
                .input
                .execute_to_file(&request.output, &definitions, init.catalog.as_ref())
        })();
        out_buf.clear();
        serde_json::to_writer(&mut out_buf, &Response { input_hash, result })
            .map_err(|e| e.to_string())?;
        out_buf.push(b'\n');
        let mut output = std::io::stdout().lock();
        output
            .write_all(&out_buf)
            .and_then(|_| output.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

struct Job {
    id: String,
    input: Input,
    input_hash: String,
}
struct Running {
    job: Job,
    start: Instant,
    attempt_path: PathBuf,
    attempt: Attempt,
    partial: PathBuf,
}
struct Verifying {
    job: Job,
    receipt: Receipt,
    recording_path: PathBuf,
    start: Instant,
    inspected: Option<Outcome>,
}
enum WorkerEvent {
    Delivery {
        worker_id: usize,
        seq: u64,
        result: Result<()>,
    },
    Response {
        worker_id: usize,
        result: Result<Response>,
    },
    StdoutClosed {
        worker_id: usize,
    },
}
struct Worker {
    id: usize,
    child: Child,
    requests: Option<Sender<(u64, Request)>>,
    writer: Option<thread::JoinHandle<()>>,
    reader: Option<thread::JoinHandle<()>>,
    seq: u64,
    delivering_seq: Option<u64>,
    stdout_closed: bool,
    running: Option<Running>,
    verifying: Option<Verifying>,
}
impl Worker {
    fn start(
        id: usize,
        executable: &Path,
        init_bytes: Arc<Vec<u8>>,
        events: Sender<WorkerEvent>,
    ) -> Result<Self> {
        let mut child = Command::new(executable)
            .arg("gauntlet-worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| e.to_string())?;
        let stdin = child.stdin.take().ok_or("worker stdin missing")?;
        let stdout = child.stdout.take().ok_or("worker stdout missing")?;

        let read_events = events.clone();
        let reader = thread::spawn(move || {
            for line in BufReader::with_capacity(IPC_BUFFER_CAPACITY, stdout).lines() {
                let response = line
                    .map_err(|e| e.to_string())
                    .and_then(|line| serde_json::from_str(&line).map_err(|e| e.to_string()));
                if read_events
                    .send(WorkerEvent::Response {
                        worker_id: id,
                        result: response,
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = read_events.send(WorkerEvent::StdoutClosed { worker_id: id });
        });

        let (requests, queued) = mpsc::channel::<(u64, Request)>();
        // Keep pipe backpressure off the scheduler so cancellation and deadlines
        // still apply while the worker is receiving a request, and buffer writes
        // into a single contiguous Vec + BufWriter so each request uses minimal syscalls.
        let writer = thread::spawn(move || {
            let mut stdin = BufWriter::with_capacity(IPC_BUFFER_CAPACITY, stdin);
            let mut buf = Vec::with_capacity(IPC_BUFFER_CAPACITY);
            let mut init_sent = false;
            for (seq, request) in queued {
                buf.clear();
                if !init_sent {
                    buf.extend_from_slice(&init_bytes);
                }
                let result = serde_json::to_writer(&mut buf, &request)
                    .map_err(|error| error.to_string())
                    .and_then(|()| {
                        buf.push(b'\n');
                        stdin
                            .write_all(&buf)
                            .and_then(|()| stdin.flush())
                            .map_err(|error| error.to_string())
                    });
                if result.is_ok() {
                    init_sent = true;
                }
                let failed = result.is_err();
                if events
                    .send(WorkerEvent::Delivery {
                        worker_id: id,
                        seq,
                        result,
                    })
                    .is_err()
                    || failed
                {
                    break;
                }
            }
        });

        Ok(Self {
            id,
            child,
            requests: Some(requests),
            writer: Some(writer),
            reader: Some(reader),
            seq: 0,
            delivering_seq: None,
            stdout_closed: false,
            running: None,
            verifying: None,
        })
    }

    fn submit(&mut self, job: Job, dir: &Path) -> Result<()> {
        let partial = dir.join("staging").join(format!("{}.json", job.id));
        match fs::remove_file(&partial) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("prepare staging for {}: {error}", job.id)),
        }
        let mut index = 0;
        let attempt_path = loop {
            let path = dir
                .join("attempts")
                .join(format!("{}-{index}.json", job.id));
            if !path.exists() {
                break path;
            }
            index += 1;
        };
        let attempt = Attempt {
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
        };
        atomic_unsynced(&attempt_path, &attempt)?;
        let request = Request {
            input: job.input.clone(),
            output: partial.clone(),
            verify_only: false,
        };
        self.running = Some(Running {
            job,
            start: Instant::now(),
            attempt_path,
            attempt,
            partial,
        });
        self.send(request)
    }

    fn send(&mut self, request: Request) -> Result<()> {
        self.seq += 1;
        let seq = self.seq;
        self.requests
            .as_ref()
            .unwrap()
            .send((seq, request))
            .map_err(|_| "worker request writer exited".to_string())?;
        self.delivering_seq = Some(seq);
        Ok(())
    }

    /// Process a worker event, returning `Some(result)` when the active task finishes.
    fn apply_event(&mut self, event: WorkerEvent) -> Option<Result<Response>> {
        match event {
            WorkerEvent::Delivery { seq, result, .. } => {
                if self.delivering_seq != Some(seq) {
                    return None;
                }
                self.delivering_seq = None;
                match result {
                    Ok(()) => {
                        if self.stdout_closed {
                            Some(Err("worker exited without a result".into()))
                        } else {
                            None
                        }
                    }
                    Err(error) => Some(Err(error)),
                }
            }
            WorkerEvent::Response { result, .. } => {
                // Worker processed the request and answered, so delivery succeeded.
                self.delivering_seq = None;
                Some(result)
            }
            WorkerEvent::StdoutClosed { .. } => {
                self.stdout_closed = true;
                if self.delivering_seq.is_none() {
                    Some(Err("worker exited without a result".into()))
                } else {
                    None
                }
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

fn finish_attempt_in_memory(
    path: &Path,
    attempt: &mut Attempt,
    status: &str,
    detail: Option<String>,
) -> Result<()> {
    attempt.status = status.into();
    attempt.detail = detail;
    atomic_unsynced(path, attempt)
}

fn game_jobs(config: &Config, defs: &mtg_core::game::Definitions) -> Result<VecDeque<Job>> {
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
    Game::start_seeded(defs, opening, config.seeds[0]).map_err(|e| e.to_string())?;
    let mut jobs = VecDeque::new();
    for seed in &config.seeds {
        for seat in [Player::One, Player::Two] {
            let mut case = config.case.clone();
            case.opening.as_mut().unwrap().starting_player = seat;
            let input = Input::Game(Box::new(GameInput {
                case,
                seed: *seed,
                max_decisions: config.max_decisions,
                work_per_decision: config.work_per_decision,
            }));
            let input_hash = hash(&input)?;
            jobs.push_back(Job {
                id: format!("{seed}-{seat:?}"),
                input,
                input_hash,
            });
        }
    }
    Ok(jobs)
}

fn jobs(
    config: &CampaignConfig,
    catalog: Option<&Catalog>,
    definitions: &mtg_core::game::Definitions,
) -> Result<VecDeque<Job>> {
    let CampaignConfig::Match(config) = config else {
        let CampaignConfig::Game(config) = config else {
            unreachable!()
        };
        return game_jobs(config, definitions);
    };
    if config.seeds.is_empty()
        || config.seeds.iter().collect::<BTreeSet<_>>().len() != config.seeds.len()
        || config.max_games == 0
        || config.max_decisions == 0
        || config.work_per_decision == 0
    {
        return Err("unique seeds and positive deterministic match budgets required".into());
    }
    let setup = crate::matches::Setup {
        decks: config.decks.clone(),
        first_chooser: Player::One,
        seed: config.seeds[0],
    };
    match catalog {
        Some(catalog) => crate::matches::Match::new(setup, catalog, definitions)?,
        None => crate::matches::Match::development(setup, definitions)?,
    };
    for (seat, (deck, plan)) in config.decks.iter().zip(&config.plans).enumerate() {
        crate::session::validate_sideboard_plan(deck, plan)
            .map_err(|error| format!("seat {} sideboard plan: {error}", seat + 1))?;
    }
    let mut jobs = VecDeque::new();
    for seed in &config.seeds {
        for chooser in [Player::One, Player::Two] {
            let input = Input::Match(Box::new(crate::matches::Config {
                setup: crate::matches::Setup {
                    decks: config.decks.clone(),
                    first_chooser: chooser,
                    seed: *seed,
                },
                plans: config.plans.clone(),
                max_games: config.max_games,
                max_decisions: config.max_decisions,
                work_per_decision: config.work_per_decision,
            }));
            let input_hash = hash(&input)?;
            jobs.push_back(Job {
                id: format!("{seed}-{chooser:?}"),
                input,
                input_hash,
            });
        }
    }
    Ok(jobs)
}

fn inspect_and_check_receipt(
    job: &Job,
    recording_path: &Path,
    receipt: &Receipt,
    campaign: &Campaign,
    match_source_hash: Option<&str>,
    cancel: Option<&Path>,
    deadline: Option<Instant>,
) -> Result<Outcome> {
    let mut abort = AbortCheck {
        cancel,
        deadline,
        cancel_msg: "cancelled while verifying receipt; no new game result",
        timeout_msg: "external watchdog expired during receipt verification",
        triggered: None,
    };
    let (digest, parsed) = job
        .input
        .inspect_file(recording_path, match_source_hash, &mut abort)?;
    if receipt.recording_sha256 != digest {
        return Err(format!("stale or corrupt receipt for {}", job.id));
    }
    let record = parsed?;
    if record.engine_source_hash != campaign.engine_source_hash
        || record.content_hash != campaign.content_hash
    {
        return Err("receipt engine or content mismatch".into());
    }
    if receipt.result != record.outcome || receipt.decisions != record.decisions {
        return Err("receipt summary mismatch".into());
    }
    Ok(record.outcome)
}

#[allow(clippy::too_many_arguments)]
fn verify_receipts_parallel(
    dir: &Path,
    cancel: &Path,
    executable: &Path,
    worker_init: &Arc<Vec<u8>>,
    campaign: &Campaign,
    campaign_hash: &str,
    match_source_hash: Option<&str>,
    mut to_verify: VecDeque<Job>,
    workers: usize,
    watchdog: Duration,
    pool: &mut Vec<Option<Worker>>,
    next_worker_id: &mut usize,
    event_tx: &Sender<WorkerEvent>,
    event_rx: &Receiver<WorkerEvent>,
    report: &mut Report,
) -> Result<()> {
    let verify_limit = workers.min(to_verify.len());
    if pool.len() < verify_limit {
        pool.resize_with(verify_limit, || None);
    }

    let handle_event = |event: WorkerEvent,
                        pool: &mut [Option<Worker>],
                        earliest_deadline: Option<Instant>,
                        report: &mut Report|
     -> Result<bool> {
        let worker_id = match &event {
            WorkerEvent::Delivery { worker_id, .. }
            | WorkerEvent::Response { worker_id, .. }
            | WorkerEvent::StdoutClosed { worker_id } => *worker_id,
        };
        let Some(slot) = pool
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|w| w.id == worker_id))
        else {
            return Ok(false);
        };
        let worker = slot.as_mut().unwrap();
        let Some(result) = worker.apply_event(event) else {
            return Ok(false);
        };
        let Some(verifying) = worker.verifying.take() else {
            // Idle worker closed stdout; mark slot for clean respawn if reused.
            *slot = None;
            return Ok(false);
        };
        let response = match result {
            Ok(response) => response,
            Err(error) => {
                *slot = None;
                return Err(error);
            }
        };
        let outcome = match verifying.inspected {
            Some(outcome) => outcome,
            None => inspect_and_check_receipt(
                &verifying.job,
                &verifying.recording_path,
                &verifying.receipt,
                campaign,
                match_source_hash,
                Some(cancel),
                earliest_deadline,
            )?,
        };
        if response.input_hash != verifying.receipt.input_hash
            || response.result? != verifying.receipt.recording_sha256
        {
            return Err("verification response mismatch".into());
        }
        report.completed += 1;
        report.resumed += 1;
        report.outcomes.add(&outcome);
        Ok(true)
    };

    loop {
        if cancel.exists() {
            return Err("cancelled while verifying receipt; no new game result".into());
        }

        // Dispatch available verification jobs across the full worker pool.
        for slot in pool.iter_mut().take(verify_limit) {
            if to_verify.is_empty() {
                break;
            }
            if cancel.exists() {
                return Err("cancelled while verifying receipt; no new game result".into());
            }
            if slot.as_ref().is_some_and(|w| w.stdout_closed) {
                *slot = None;
            }
            if slot.is_none() {
                *slot = Some(Worker::start(
                    *next_worker_id,
                    executable,
                    Arc::clone(worker_init),
                    event_tx.clone(),
                )?);
                *next_worker_id += 1;
            }
            let worker = slot.as_mut().unwrap();
            if worker.verifying.is_some() {
                continue;
            }
            let job = to_verify.pop_front().unwrap();
            let receipt: Receipt = read(&dir.join("receipts").join(format!("{}.json", job.id)))?;
            if receipt.campaign_sha256 != campaign_hash || receipt.input_hash != job.input_hash {
                return Err(format!("stale or corrupt receipt for {}", job.id));
            }
            let recording_path = dir.join("recordings").join(format!("{}.json", job.id));
            let request = Request {
                input: job.input.clone(),
                output: recording_path.clone(),
                verify_only: true,
            };
            let start = Instant::now();
            worker.send(request)?;
            worker.verifying = Some(Verifying {
                job,
                receipt,
                recording_path,
                start,
                inspected: None,
            });
            if start.elapsed() >= watchdog {
                return Err("external watchdog expired during receipt verification".into());
            }
        }

        let now = Instant::now();
        let mut earliest_deadline: Option<Instant> = None;
        let mut active = 0usize;
        for worker in pool.iter().flatten() {
            if let Some(v) = &worker.verifying {
                active += 1;
                let deadline = v.start + watchdog;
                if now >= deadline {
                    return Err("external watchdog expired during receipt verification".into());
                }
                earliest_deadline = Some(match earliest_deadline {
                    Some(e) => e.min(deadline),
                    None => deadline,
                });
            }
        }
        if active == 0 && to_verify.is_empty() {
            return Ok(());
        }

        // Drain all ready worker events without blocking so completions immediately dispatch.
        let mut progressed = false;
        while let Ok(event) = event_rx.try_recv() {
            if handle_event(event, pool, earliest_deadline, report)? {
                progressed = true;
            }
        }
        if progressed {
            continue;
        }

        // Overlap lightweight streaming SHA-256 + metadata inspection on the supervisor
        // while worker processes are replaying recordings in parallel.
        let mut did_inspect = false;
        for worker in pool.iter_mut().flatten() {
            if let Some(v) = worker.verifying.as_mut()
                && v.inspected.is_none()
            {
                let outcome = inspect_and_check_receipt(
                    &v.job,
                    &v.recording_path,
                    &v.receipt,
                    campaign,
                    match_source_hash,
                    Some(cancel),
                    earliest_deadline,
                )?;
                v.inspected = Some(outcome);
                did_inspect = true;
                break;
            }
        }
        if did_inspect {
            continue;
        }

        let wait = earliest_deadline
            .map(|d| d.saturating_duration_since(Instant::now()))
            .unwrap_or(CANCEL_POLL_INTERVAL)
            .min(CANCEL_POLL_INTERVAL);
        match event_rx.recv_timeout(wait) {
            Ok(event) => {
                handle_event(event, pool, earliest_deadline, report)?;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("worker event channel disconnected".into());
            }
        }
    }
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
    let definitions = mtg_cards::turn_scenario_definitions();
    let pending = jobs(&config, catalog.as_ref(), &definitions)?;
    let content_hash = mtg_replay::hash(&definitions).map_err(|e| e.to_string())?;
    drop(definitions);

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

    let mut exec_guard = ExecutableGuard::new(executable)?;
    let match_source_hash = matches!(config, CampaignConfig::Match(_))
        .then(crate::matches::source_hash)
        .transpose()?;
    let campaign = Campaign {
        schema: if catalog.is_some() { 3 } else { 2 },
        config,
        catalog,
        executable_sha256: exec_guard.sha256().to_owned(),
        engine_source_hash: rules::engine_source_hash(),
        content_hash,
    };
    let manifest = dir.join("campaign.json");
    let campaign_hash = if manifest.exists() {
        let bytes = fs::read(&manifest).map_err(|e| e.to_string())?;
        let stored: Campaign =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", manifest.display()))?;
        if stored != campaign {
            return Err("campaign inputs or executable changed; use a new directory".into());
        }
        bytes_hash(&bytes)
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
        let bytes = encode(&campaign)?;
        atomic_bytes(&manifest, &bytes)?;
        bytes_hash(&bytes)
    };
    for sub in ["attempts", "staging", "receipts", "recordings"] {
        fs::create_dir_all(dir.join(sub)).map_err(|e| e.to_string())?;
    }
    sync_dir(&dir)?;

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

    let worker_init = encode_worker_init(&campaign.config, campaign.catalog.as_ref())?;
    let (event_tx, event_rx) = mpsc::channel::<WorkerEvent>();
    let mut next_worker_id = 0usize;
    let mut pool: Vec<Option<Worker>> = Vec::new();

    let mut to_verify = VecDeque::new();
    let mut uncompleted = VecDeque::new();
    for job in pending {
        if dir
            .join("receipts")
            .join(format!("{}.json", job.id))
            .exists()
        {
            to_verify.push_back(job);
        } else {
            uncompleted.push_back(job);
        }
    }

    if !to_verify.is_empty() {
        verify_receipts_parallel(
            &dir,
            &cancel,
            executable,
            &worker_init,
            &campaign,
            &campaign_hash,
            match_source_hash.as_deref(),
            to_verify,
            workers,
            watchdog,
            &mut pool,
            &mut next_worker_id,
            &event_tx,
            &event_rx,
            &mut report,
        )?;
    }

    let mut pending = uncompleted;
    let mut recovered_attempts = false;
    for entry in fs::read_dir(dir.join("attempts")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let mut attempt: Attempt = read(&path)?;
        if attempt.status == "running" {
            let committed = dir
                .join("receipts")
                .join(format!("{}.json", attempt.job))
                .exists();
            finish_attempt_in_memory(
                &path,
                &mut attempt,
                if committed {
                    "completed"
                } else {
                    "interrupted"
                },
                Some("recovered after supervisor interruption".into()),
            )?;
            recovered_attempts = true;
        }
    }
    if recovered_attempts {
        sync_dir(&dir.join("attempts"))?;
    }

    let exec_workers = workers.min(pending.len());
    pool.truncate(exec_workers);
    if pool.len() < exec_workers {
        pool.resize_with(exec_workers, || None);
    }

    let mut touched_attempts = false;
    let handle_exec_event = |event: WorkerEvent,
                             pool: &mut [Option<Worker>],
                             exec_guard: &mut ExecutableGuard<'_>,
                             report: &mut Report,
                             touched_attempts: &mut bool|
     -> Result<bool> {
        let worker_id = match &event {
            WorkerEvent::Delivery { worker_id, .. }
            | WorkerEvent::Response { worker_id, .. }
            | WorkerEvent::StdoutClosed { worker_id } => *worker_id,
        };
        let Some(slot) = pool
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|w| w.id == worker_id))
        else {
            return Ok(false);
        };
        let worker = slot.as_mut().unwrap();
        let Some(result) = worker.apply_event(event) else {
            return Ok(false);
        };
        let Some(mut running) = worker.running.take() else {
            *slot = None;
            return Ok(false);
        };
        let completed = (|| {
            let response = result?;
            if response.input_hash != running.job.input_hash {
                return Err("worker response input mismatch".into());
            }
            let digest = response.result?;
            let mut no_abort = AbortCheck::none();
            let (file_digest, parsed) = running.job.input.inspect_file(
                &running.partial,
                match_source_hash.as_deref(),
                &mut no_abort,
            )?;
            if file_digest != digest {
                return Err("worker output digest mismatch".into());
            }
            let record = parsed?;
            if record.engine_source_hash != campaign.engine_source_hash
                || record.content_hash != campaign.content_hash
            {
                return Err("worker engine or content mismatch".into());
            }
            exec_guard.verify_if_changed()?;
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
                finish_attempt_in_memory(
                    &running.attempt_path,
                    &mut running.attempt,
                    "completed",
                    None,
                )?;
                *touched_attempts = true;
            }
            Err(error) => {
                report.technical_failures += 1;
                finish_attempt_in_memory(
                    &running.attempt_path,
                    &mut running.attempt,
                    "technical_failure",
                    Some(error),
                )?;
                *touched_attempts = true;
                *slot = None;
            }
        }
        Ok(true)
    };

    if !pending.is_empty() {
        loop {
            if cancel.exists() {
                report.cancelled = true;
                for worker in pool.iter_mut().flatten() {
                    if let Some(mut r) = worker.running.take() {
                        finish_attempt_in_memory(
                            &r.attempt_path,
                            &mut r.attempt,
                            "cancelled",
                            Some("explicit cancellation; no game result".into()),
                        )?;
                        touched_attempts = true;
                        report.cancelled_jobs += 1;
                    }
                }
                break;
            }

            // Enforce watchdogs before dispatching or waiting.
            let now = Instant::now();
            for slot in &mut pool {
                let expired = slot
                    .as_ref()
                    .and_then(|w| w.running.as_ref())
                    .is_some_and(|r| now >= r.start + watchdog);
                if expired {
                    let mut r = slot.as_mut().unwrap().running.take().unwrap();
                    report.technical_failures += 1;
                    finish_attempt_in_memory(
                        &r.attempt_path,
                        &mut r.attempt,
                        "technical_failure",
                        Some("external watchdog expired; no game result".into()),
                    )?;
                    touched_attempts = true;
                    *slot = None;
                }
            }

            // Dispatch pending jobs to every idle worker immediately.
            let mut submit_failed = false;
            for slot in &mut pool {
                if pending.is_empty() {
                    break;
                }
                if slot
                    .as_ref()
                    .is_some_and(|w| w.stdout_closed && w.running.is_none())
                {
                    *slot = None;
                }
                if slot.is_none() {
                    *slot = Some(Worker::start(
                        next_worker_id,
                        executable,
                        Arc::clone(&worker_init),
                        event_tx.clone(),
                    )?);
                    next_worker_id += 1;
                }
                let worker = slot.as_mut().unwrap();
                if worker.running.is_some() {
                    continue;
                }
                let job = pending.pop_front().unwrap();
                if let Err(error) = worker.submit(job, &dir) {
                    let Some(mut running) = worker.running.take() else {
                        return Err(error);
                    };
                    finish_attempt_in_memory(
                        &running.attempt_path,
                        &mut running.attempt,
                        "technical_failure",
                        Some(error),
                    )?;
                    touched_attempts = true;
                    report.technical_failures += 1;
                    *slot = None;
                    submit_failed = true;
                } else {
                    touched_attempts = true;
                }
            }
            if submit_failed {
                continue;
            }

            // Drain all currently queued events without blocking so completed workers
            // immediately receive their next pending job with <0.1ms latency.
            let mut progressed = false;
            while let Ok(event) = event_rx.try_recv() {
                if handle_exec_event(
                    event,
                    &mut pool,
                    &mut exec_guard,
                    &mut report,
                    &mut touched_attempts,
                )? {
                    progressed = true;
                }
            }
            if progressed {
                continue;
            }

            let mut earliest_deadline: Option<Instant> = None;
            let mut active = 0usize;
            for worker in pool.iter().flatten() {
                if let Some(r) = &worker.running {
                    active += 1;
                    let deadline = r.start + watchdog;
                    earliest_deadline = Some(match earliest_deadline {
                        Some(e) => e.min(deadline),
                        None => deadline,
                    });
                }
            }
            if pending.is_empty() && active == 0 {
                break;
            }

            let wait = earliest_deadline
                .map(|d| d.saturating_duration_since(Instant::now()))
                .unwrap_or(CANCEL_POLL_INTERVAL)
                .min(CANCEL_POLL_INTERVAL);
            match event_rx.recv_timeout(wait) {
                Ok(event) => {
                    handle_exec_event(
                        event,
                        &mut pool,
                        &mut exec_guard,
                        &mut report,
                        &mut touched_attempts,
                    )?;
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("worker event channel disconnected".into());
                }
            }
        }
    }

    drop(pool);
    if touched_attempts {
        sync_dir(&dir.join("attempts"))?;
    }
    report.remaining = report.requested - report.completed;
    report.unstarted = pending.len();
    // A resume-only run publishes nothing, so also guard its verification window.
    exec_guard.verify_full()?;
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
        let definitions = mtg_cards::turn_scenario_definitions();
        let job = jobs(&CampaignConfig::Match(Box::new(config)), None, &definitions)
            .unwrap()
            .pop_front()
            .unwrap();
        let (tx, _rx) = mpsc::channel();
        let init = Arc::new(b"{\"catalog\":null}\n".to_vec());
        let mut worker = Worker::start(0, Path::new("/bin/true"), init, tx).unwrap();
        let error = worker.submit(job, &dir).unwrap_err();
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

    #[test]
    fn worker_catalog_filters_35k_catalog_to_registered_deck_cards() {
        let config: MatchConfig = serde_json::from_str(include_str!(
            "../../../fixtures/gauntlet/forest-creature-matches.json"
        ))
        .unwrap();
        let mut cards = BTreeMap::new();
        for name in ["Forest", "Grizzly Bears", "Craw Wurm"] {
            cards.insert(
                name.to_owned(),
                mtg_cards::Card {
                    oracle_id: Some(format!("oracle:{name}")),
                    legacy_legal: Some(true),
                    copy_limit: (name != "Forest").then_some(4),
                    implementation: mtg_cards::Implementation::Validated,
                },
            );
        }
        for i in 0..35_429 {
            cards.insert(
                format!("Synthetic Card {i:05}"),
                mtg_cards::Card {
                    oracle_id: Some(format!("00000000-0000-0000-0000-{i:012}")),
                    legacy_legal: Some(true),
                    copy_limit: Some(4),
                    implementation: mtg_cards::Implementation::Unsupported,
                },
            );
        }
        let full = Catalog { cards };
        assert_eq!(full.cards.len(), 35_432);
        let full_json = serde_json::to_vec(&full).unwrap();
        assert!(
            full_json.len() > 4 * 1024 * 1024,
            "full catalog must exceed old 4 MiB line cap (got {} bytes)",
            full_json.len()
        );
        let filtered = worker_catalog(&CampaignConfig::Match(Box::new(config)), Some(&full))
            .expect("filtered catalog");
        assert_eq!(filtered.cards.len(), 3);
        for name in ["Forest", "Grizzly Bears", "Craw Wurm"] {
            assert_eq!(filtered.cards.get(name), full.cards.get(name));
        }
    }

    #[test]
    fn executable_guard_detects_rename_swap_and_in_place_modification() {
        let dir =
            std::env::temp_dir().join(format!("magic-gauntlet-exec-guard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let target = dir.join("runner-bin");
        fs::write(&target, b"original-binary-contents").unwrap();

        let mut guard = ExecutableGuard::new(&target).unwrap();
        guard.verify_if_changed().unwrap();
        guard.verify_full().unwrap();

        // Atomic rename replacement changes inode and contents.
        let replacement = dir.join("replacement-bin");
        fs::write(&replacement, b"replaced-binary-contents-v2").unwrap();
        fs::rename(&replacement, &target).unwrap();
        assert!(
            guard
                .verify_if_changed()
                .unwrap_err()
                .contains("executable changed during campaign")
        );

        // Reset guard to current file, then overwrite in place with different length.
        let mut guard = ExecutableGuard::new(&target).unwrap();
        guard.verify_if_changed().unwrap();
        fs::write(&target, b"in-place-modified").unwrap();
        assert!(
            guard
                .verify_if_changed()
                .unwrap_err()
                .contains("executable changed during campaign")
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn json_stream_inspect_handles_escapes_and_rejects_malformed_recordings() {
        let dir =
            std::env::temp_dir().join(format!("magic-gauntlet-stream-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();

        let valid_game = serde_json::json!({
            "schema": 60,
            "engine_source_hash": "eng-hash",
            "content_hash": "cnt-hash",
            "case": {
                "name": "escaped \"quote\" and \\\\ backslash",
                "decisions": [{ "a": "x\"y}z]" }, { "b": [1, 2, 3] }]
            },
            "checkpoints": [
                { "observations": [{ "progress": "Active", "noise": "}\"]\\\"" }, {}] },
                { "observations": [{ "progress": { "Winner": "Two" }, "extra": [1, 2] }, { "ignored": true }] }
            ]
        });
        let valid_path = dir.join("valid-game.json");
        let valid_bytes = serde_json::to_vec_pretty(&valid_game).unwrap();
        fs::write(&valid_path, &valid_bytes).unwrap();

        let dummy_game_input = Input::Game(Box::new(GameInput {
            case: Case {
                schema: 5,
                flow: rules::Flow::Opening,
                name: "dummy".into(),
                source: rules::Source {
                    engine: "p".into(),
                    revision: "r".into(),
                    file: "f".into(),
                    method: "m".into(),
                    license: "l".into(),
                },
                setup: None,
                opening: None,
                random_outcomes: vec![],
                decisions: vec![],
                assertions: vec![],
            },
            seed: 1,
            max_decisions: 10,
            work_per_decision: 10,
        }));
        let mut no_abort = AbortCheck::none();
        let (digest, info) = dummy_game_input
            .inspect_file(&valid_path, None, &mut no_abort)
            .unwrap();
        assert_eq!(digest, bytes_hash(&valid_bytes));
        let info = info.unwrap();
        assert_eq!(info.decisions, 2);
        assert_eq!(info.outcome, Outcome::Game(Progress::Winner(Player::Two)));
        assert_eq!(info.engine_source_hash, "eng-hash");
        assert_eq!(info.content_hash, "cnt-hash");

        // Corrupt bytes still compute the true full-file SHA-256 while returning parse Err.
        let corrupt_path = dir.join("corrupt.json");
        fs::write(&corrupt_path, b"corrupt-payload").unwrap();
        let (digest, info) = dummy_game_input
            .inspect_file(&corrupt_path, None, &mut no_abort)
            .unwrap();
        assert_eq!(digest, bytes_hash(b"corrupt-payload"));
        assert!(info.is_err());

        // Empty checkpoints rejected.
        let mut empty_cp = valid_game.clone();
        empty_cp["checkpoints"] = serde_json::json!([]);
        let empty_path = dir.join("empty-cp.json");
        fs::write(&empty_path, serde_json::to_vec(&empty_cp).unwrap()).unwrap();
        let (_, info) = dummy_game_input
            .inspect_file(&empty_path, None, &mut no_abort)
            .unwrap();
        assert!(info.err().unwrap().contains("missing final checkpoint"));

        // Unknown top-level field rejected.
        let mut unknown = valid_game;
        unknown["unexpected"] = serde_json::json!(123);
        let unknown_path = dir.join("unknown.json");
        fs::write(&unknown_path, serde_json::to_vec(&unknown).unwrap()).unwrap();
        let (_, info) = dummy_game_input
            .inspect_file(&unknown_path, None, &mut no_abort)
            .unwrap();
        assert!(info.err().unwrap().contains("unknown field"));

        // AbortCheck triggers immediately on existing CANCEL file or expired deadline.
        let cancel_path = dir.join("CANCEL");
        fs::write(&cancel_path, b"").unwrap();
        let mut cancel_abort = AbortCheck {
            cancel: Some(&cancel_path),
            deadline: None,
            cancel_msg: "cancelled while verifying receipt; no new game result",
            timeout_msg: "external watchdog expired during receipt verification",
            triggered: None,
        };
        let err = dummy_game_input
            .inspect_file(&valid_path, None, &mut cancel_abort)
            .err()
            .unwrap();
        assert!(err.contains("cancelled while verifying receipt"), "{err}");

        let mut timeout_abort = AbortCheck {
            cancel: None,
            deadline: Some(Instant::now()),
            cancel_msg: "cancelled while verifying receipt; no new game result",
            timeout_msg: "external watchdog expired during receipt verification",
            triggered: None,
        };
        let err = dummy_game_input
            .inspect_file(&valid_path, None, &mut timeout_abort)
            .err()
            .unwrap();
        assert!(
            err.contains("watchdog expired during receipt verification"),
            "{err}"
        );

        fs::remove_dir_all(&dir).unwrap();
    }
}
