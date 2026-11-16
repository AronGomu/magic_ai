use mtg_runner::gauntlet::{self, MatchConfig};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
const WATCHDOG: Duration = Duration::from_secs(60);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "magic-match-gauntlet-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn executable() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_mtg-runner"))
}
fn config() -> MatchConfig {
    let mut c: MatchConfig = serde_json::from_str(include_str!(
        "../../../fixtures/gauntlet/forest-creature-matches.json"
    ))
    .unwrap();
    c.seeds = vec![2];
    c
}
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
}
fn read(p: &Path) -> Value {
    serde_json::from_slice(&fs::read(p).unwrap()).unwrap()
}
fn write(p: &Path, v: &Value) {
    fs::write(p, serde_json::to_vec_pretty(v).unwrap()).unwrap();
}
fn wait_for(mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !ready() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for live match worker"
        );
        thread::sleep(Duration::from_millis(10));
    }
}
fn spawn(c: &MatchConfig, dir: &Path, config_path: &Path) -> Running {
    fs::write(config_path, serde_json::to_vec(c).unwrap()).unwrap();
    Running(
        Command::new(executable())
            .arg("match-gauntlet")
            .arg(config_path)
            .arg(dir)
            .args(["1", "60000"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    )
}

#[test]
fn match_workers_reuse_processes_and_resume_without_duplicate_completion() {
    let tmp = Temp::new();
    let a = tmp.0.join("one");
    let b = tmp.0.join("two");
    let first = gauntlet::run_matches(config(), &a, executable(), 1, WATCHDOG).unwrap();
    let second = gauntlet::run_matches(config(), &b, executable(), 2, WATCHDOG).unwrap();
    assert_eq!((first.completed, second.completed), (2, 2));
    assert_eq!(first.technical_failures + second.technical_failures, 0);
    let pids: std::collections::BTreeSet<_> = files(&a.join("attempts"))
        .iter()
        .map(|p| read(p)["worker_pid"].as_u64().unwrap())
        .collect();
    assert_eq!(pids.len(), 1);
    for p in files(&a.join("recordings")) {
        assert_eq!(
            fs::read(&p).unwrap(),
            fs::read(b.join("recordings").join(p.file_name().unwrap())).unwrap()
        );
    }
    let receipt = fs::read(a.join("receipts/2-One.json")).unwrap();
    assert_eq!(
        read(&a.join("receipts/2-One.json"))["result"]["kind"],
        "Match"
    );
    let resumed = gauntlet::run_matches(config(), &a, executable(), 3, WATCHDOG).unwrap();
    assert_eq!((resumed.completed, resumed.resumed), (2, 2));
    assert_eq!(files(&a.join("attempts")).len(), 2);
    assert_eq!(receipt, fs::read(a.join("receipts/2-One.json")).unwrap());
    assert!(
        gauntlet::run_matches(config(), &a, executable(), 1, Duration::from_nanos(1))
            .unwrap_err()
            .contains("watchdog expired during receipt verification")
    );
    // Publication without a receipt is unfinished, even for a complete match.
    fs::remove_file(a.join("receipts/2-Two.json")).unwrap();
    let attempt = a.join("attempts/2-Two-0.json");
    let mut value = read(&attempt);
    value["status"] = "running".into();
    write(&attempt, &value);
    let recovered = gauntlet::run_matches(config(), &a, executable(), 2, WATCHDOG).unwrap();
    assert_eq!((recovered.completed, recovered.resumed), (2, 1));
    assert_eq!(read(&attempt)["status"], "interrupted");
    assert_eq!(
        fs::read(a.join("recordings/2-Two.json")).unwrap(),
        fs::read(b.join("recordings/2-Two.json")).unwrap()
    );
}

#[test]
fn resume_binds_the_whole_match_config_and_verifies_the_game_history() {
    let tmp = Temp::new();
    let dir = tmp.0.join("campaign");
    gauntlet::run_matches(config(), &dir, executable(), 2, WATCHDOG).unwrap();
    let mut changed = config();
    changed.plans[0].play_first = false;
    assert!(
        gauntlet::run_matches(changed, &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("inputs or executable changed")
    );
    let path = dir.join("receipts/2-One.json");
    let original = fs::read(&path).unwrap();
    let mut receipt = read(&path);
    receipt["result"] = json!({"kind":"Game","outcome":{"Winner":"One"}});
    write(&path, &receipt);
    assert!(
        gauntlet::run_matches(config(), &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("summary mismatch")
    );
    fs::write(&path, &original).unwrap();
    let record_path = dir.join("recordings/2-One.json");
    let record_original = fs::read(&record_path).unwrap();
    // A genuine match with a different chooser is still the wrong issued job.
    let wrong = fs::read(dir.join("recordings/2-Two.json")).unwrap();
    fs::write(&record_path, &wrong).unwrap();
    let mut receipt = read(&path);
    receipt["recording_sha256"] = format!("{:x}", Sha256::digest(&wrong)).into();
    write(&path, &receipt);
    assert!(
        gauntlet::run_matches(config(), &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("differs from issued job")
    );
    fs::write(&record_path, &record_original).unwrap();
    fs::write(&path, &original).unwrap();
    // Updating the digest cannot conceal corruption inside a constituent game.
    let mut record = read(&record_path);
    let game = record["events"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e.get("Game").is_some())
        .unwrap();
    game["Game"]["checkpoints"][0]["observations"][0]["state"]["life"][0] = 123.into();
    write(&record_path, &record);
    let mut receipt = read(&path);
    receipt["recording_sha256"] =
        format!("{:x}", Sha256::digest(fs::read(&record_path).unwrap())).into();
    write(&path, &receipt);
    assert!(gauntlet::run_matches(config(), &dir, executable(), 1, WATCHDOG).is_err());
    fs::write(&record_path, &record_original).unwrap();
    fs::write(&path, &original).unwrap();
    let mut receipt = read(&path);
    receipt["decisions"] = 0.into();
    write(&path, &receipt);
    assert!(
        gauntlet::run_matches(config(), &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("summary mismatch")
    );
}

#[test]
fn match_limits_and_watchdogs_never_publish_match_or_game_outcomes() {
    let tmp = Temp::new();
    let mut c = config();
    c.max_games = 1;
    let dir = tmp.0.join("limit");
    let r = gauntlet::run_matches(c, &dir, executable(), 2, WATCHDOG).unwrap();
    assert_eq!((r.completed, r.technical_failures, r.remaining), (0, 2, 2));
    assert!(files(&dir.join("receipts")).is_empty());
    for p in files(&dir.join("attempts")) {
        let a = read(&p);
        assert_eq!(a["status"], "technical_failure");
        assert!(a["detail"].as_str().unwrap().contains("no match result"));
        assert!(a.get("result").is_none());
    }
    let dir = tmp.0.join("watchdog");
    let r =
        gauntlet::run_matches(config(), &dir, executable(), 1, Duration::from_nanos(1)).unwrap();
    assert_eq!((r.completed, r.technical_failures), (0, 2));
    assert!(files(&dir.join("receipts")).is_empty());
    let r = gauntlet::run_matches(config(), &dir, executable(), 2, WATCHDOG).unwrap();
    assert_eq!((r.completed, r.resumed, r.technical_failures), (2, 0, 0));
}

#[test]
fn cancellation_stops_active_matches_and_the_shared_lock_excludes_other_schedulers() {
    let tmp = Temp::new();
    let dir = tmp.0.join("cancel");
    let c = config();
    let mut process = spawn(&c, &dir, &tmp.0.join("config.json"));
    wait_for(|| dir.join("attempts/2-One-0.json").exists());
    assert!(
        gauntlet::run_matches(c.clone(), &dir, executable(), 2, WATCHDOG)
            .unwrap_err()
            .contains("already running")
    );
    gauntlet::cancel(&dir).unwrap();
    assert!(!process.0.wait().unwrap().success());
    let attempts: Vec<_> = files(&dir.join("attempts"))
        .iter()
        .map(|p| read(p))
        .collect();
    assert!(attempts.iter().any(|a| a["status"] == "cancelled"));
    assert!(attempts.iter().all(|a| a["status"] != "running"));
    let r = gauntlet::run_matches(c, &dir, executable(), 2, WATCHDOG).unwrap();
    assert_eq!((r.completed, r.technical_failures), (2, 0));
}

#[test]
fn supervisor_death_preserves_finished_matches_and_restarts_the_unfinished_match() {
    let tmp = Temp::new();
    let dir = tmp.0.join("killed");
    let c = config();
    let mut process = spawn(&c, &dir, &tmp.0.join("config.json"));
    wait_for(|| {
        dir.join("receipts/2-One.json").exists() && dir.join("attempts/2-Two-0.json").exists()
    });
    let receipt = fs::read(dir.join("receipts/2-One.json")).unwrap();
    let children = fs::read_to_string(format!(
        "/proc/{}/task/{}/children",
        process.0.id(),
        process.0.id()
    ))
    .unwrap();
    assert!(!children.trim().is_empty());
    process.0.kill().unwrap();
    process.0.wait().unwrap();
    for pid in children.split_whitespace() {
        wait_for(|| {
            let stat = fs::read_to_string(format!("/proc/{pid}/stat"));
            stat.is_err() || stat.unwrap().split_whitespace().nth(2) == Some("Z")
        });
    }
    let r = gauntlet::run_matches(c, &dir, executable(), 2, WATCHDOG).unwrap();
    assert_eq!((r.completed, r.resumed, r.technical_failures), (2, 1, 0));
    assert_eq!(fs::read(dir.join("receipts/2-One.json")).unwrap(), receipt);
    assert_eq!(
        read(&dir.join("attempts/2-Two-0.json"))["status"],
        "interrupted"
    );
    assert_eq!(files(&dir.join("receipts")).len(), 2);
}

#[test]
fn replacing_the_executable_during_resume_is_rejected_without_new_receipts() {
    let tmp = Temp::new();
    let dir = tmp.0.join("campaign");
    let frozen = tmp.0.join("runner");
    fs::copy(executable(), &frozen).unwrap();
    gauntlet::run_matches(config(), &dir, &frozen, 2, WATCHDOG).unwrap();
    let receipts: Vec<_> = files(&dir.join("receipts"))
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect();
    let input = tmp.0.join("config.json");
    fs::write(&input, serde_json::to_vec(&config()).unwrap()).unwrap();
    let errors = tmp.0.join("errors.log");
    let mut process = Running(
        Command::new(&frozen)
            .arg("match-gauntlet")
            .arg(&input)
            .arg(&dir)
            .args(["1", "60000"])
            .stdout(Stdio::null())
            .stderr(fs::File::create(&errors).unwrap())
            .spawn()
            .unwrap(),
    );
    let children = format!("/proc/{}/task/{}/children", process.0.id(), process.0.id());
    wait_for(|| fs::read_to_string(&children).is_ok_and(|s| !s.trim().is_empty()));
    // Atomic replacement is allowed even though the old inode is executing.
    let replacement = tmp.0.join("replacement");
    fs::copy(&frozen, &replacement).unwrap();
    let mut bytes = fs::read(&replacement).unwrap();
    bytes.push(0);
    fs::write(&replacement, bytes).unwrap();
    fs::rename(replacement, &frozen).unwrap();
    assert!(!process.0.wait().unwrap().success());
    assert!(
        fs::read_to_string(errors)
            .unwrap()
            .contains("executable changed during campaign")
    );
    assert_eq!(
        files(&dir.join("receipts"))
            .iter()
            .map(|p| fs::read(p).unwrap())
            .collect::<Vec<_>>(),
        receipts
    );
    assert_eq!(files(&dir.join("attempts")).len(), 2);
}
