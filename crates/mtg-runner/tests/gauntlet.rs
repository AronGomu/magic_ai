use mtg_core::{Player, game::OpeningSetup};
use mtg_replay::rules::{Case, Flow, Source};
use mtg_runner::gauntlet::{self, Config};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "magic-ai-gauntlet-{}-{}",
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
fn executable() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_mtg-runner"))
}
fn config() -> Config {
    Config {
        case: Case {
            schema: 5,
            flow: Flow::Opening,
            name: "worker-regression".into(),
            source: Source {
                engine: "project".into(),
                revision: "test".into(),
                file: "crates/mtg-runner/tests/gauntlet.rs".into(),
                method: "small library game; not a constructed deck".into(),
                license: "project".into(),
            },
            setup: None,
            opening: Some(OpeningSetup {
                starting_player: Player::One,
                decks: [vec!["Forest".into(); 7], vec!["Mountain".into(); 7]],
                random_outcomes: vec![],
            }),
            random_outcomes: vec![],
            decisions: vec![],
            assertions: vec![],
        },
        seeds: vec![1, 2],
        max_decisions: 1000,
        work_per_decision: 10000,
    }
}
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut result: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    result.sort();
    result
}
fn json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !condition() {
        assert!(Instant::now() < deadline, "condition timed out");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn worker_counts_and_resume_reproduce_identical_games_without_duplicate_receipts() {
    let tmp = Temp::new();
    let a = tmp.0.join("one");
    let b = tmp.0.join("two");
    let first = gauntlet::run(config(), &a, executable(), 1, Duration::from_secs(20)).unwrap();
    let second = gauntlet::run(config(), &b, executable(), 2, Duration::from_secs(20)).unwrap();
    assert_eq!((first.completed, second.completed), (4, 4));
    assert_eq!(first.technical_failures + second.technical_failures, 0);
    for file in files(&a.join("recordings")) {
        assert_eq!(
            fs::read(&file).unwrap(),
            fs::read(b.join("recordings").join(file.file_name().unwrap())).unwrap()
        );
    }
    let pids: std::collections::BTreeSet<_> = files(&a.join("attempts"))
        .iter()
        .map(|p| json(p)["worker_pid"].as_u64().unwrap())
        .collect();
    assert_eq!(
        pids.len(),
        1,
        "one persistent process must handle all four jobs"
    );
    let receipt = fs::read(a.join("receipts/1-One.json")).unwrap();
    let resumed = gauntlet::run(config(), &a, executable(), 3, Duration::from_secs(20)).unwrap();
    assert_eq!((resumed.completed, resumed.resumed), (4, 4));
    assert_eq!(files(&a.join("attempts")).len(), 4);
    assert_eq!(fs::read(a.join("receipts/1-One.json")).unwrap(), receipt);
    assert!(
        gauntlet::run(config(), &a, executable(), 1, Duration::from_nanos(1))
            .unwrap_err()
            .contains("watchdog expired during receipt verification")
    );
    // Simulate interruption after record publication but before its receipt.
    fs::remove_file(a.join("receipts/2-Two.json")).unwrap();
    let path = a.join("attempts/2-Two-0.json");
    let mut attempt = json(&path);
    attempt["status"] = "running".into();
    fs::write(&path, serde_json::to_vec(&attempt).unwrap()).unwrap();
    let recovered = gauntlet::run(config(), &a, executable(), 2, Duration::from_secs(20)).unwrap();
    assert_eq!((recovered.completed, recovered.resumed), (4, 3));
    assert_eq!(json(&path)["status"], "interrupted");
    assert_eq!(files(&a.join("receipts")).len(), 4);
    assert_eq!(
        fs::read(a.join("recordings/2-Two.json")).unwrap(),
        fs::read(b.join("recordings/2-Two.json")).unwrap()
    );
}

#[test]
fn resume_rejects_corrupt_receipts_recordings_and_changed_inputs() {
    let tmp = Temp::new();
    let dir = tmp.0.join("campaign");
    gauntlet::run(config(), &dir, executable(), 2, Duration::from_secs(20)).unwrap();
    let mut changed = config();
    changed.work_per_decision += 1;
    assert!(
        gauntlet::run(changed, &dir, executable(), 1, Duration::from_secs(20))
            .unwrap_err()
            .contains("inputs or executable changed")
    );
    let path = dir.join("receipts/1-One.json");
    let original = fs::read(&path).unwrap();
    let mut receipt = json(&path);
    receipt["input_hash"] = "wrong".into();
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(
        gauntlet::run(config(), &dir, executable(), 1, Duration::from_secs(20))
            .unwrap_err()
            .contains("stale or corrupt")
    );
    fs::write(&path, original).unwrap();
    let extra = dir.join("receipts/99-One.json");
    fs::copy(&path, &extra).unwrap();
    assert!(
        gauntlet::run(config(), &dir, executable(), 1, Duration::from_secs(20))
            .unwrap_err()
            .contains("unexpected completion receipt")
    );
    fs::remove_file(extra).unwrap();
    // Even a self-consistent record/digest pair must belong to the issued seed.
    let record_path = dir.join("recordings/2-One.json");
    let record_original = fs::read(&record_path).unwrap();
    let wrong = fs::read(dir.join("recordings/1-One.json")).unwrap();
    fs::write(&record_path, &wrong).unwrap();
    let receipt_path = dir.join("receipts/2-One.json");
    let receipt_original = fs::read(&receipt_path).unwrap();
    let mut receipt = json(&receipt_path);
    receipt["recording_sha256"] = format!("{:x}", Sha256::digest(&wrong)).into();
    fs::write(&receipt_path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    let error =
        gauntlet::run(config(), &dir, executable(), 1, Duration::from_secs(20)).unwrap_err();
    assert!(error.contains("seeded"), "{error}");
    fs::write(record_path, record_original).unwrap();
    fs::write(receipt_path, receipt_original).unwrap();
    fs::write(dir.join("recordings/1-One.json"), b"corrupt").unwrap();
    assert!(
        gauntlet::run(config(), &dir, executable(), 1, Duration::from_secs(20))
            .unwrap_err()
            .contains("stale or corrupt")
    );
}

#[test]
fn budgets_and_watchdogs_are_retryable_incidents_never_magic_draws() {
    let tmp = Temp::new();
    let mut small = config();
    small.max_decisions = 1;
    let dir = tmp.0.join("budget");
    let r = gauntlet::run(small, &dir, executable(), 2, Duration::from_secs(20)).unwrap();
    assert_eq!((r.completed, r.technical_failures), (0, 4));
    assert!(files(&dir.join("receipts")).is_empty());
    for p in files(&dir.join("attempts")) {
        let a = json(&p);
        assert_eq!(a["status"], "technical_failure");
        assert!(a["detail"].as_str().unwrap().contains("decision limit"));
        assert!(a.get("result").is_none());
    }
    let dir = tmp.0.join("timeout");
    let r = gauntlet::run(config(), &dir, executable(), 1, Duration::from_nanos(1)).unwrap();
    assert_eq!((r.completed, r.technical_failures), (0, 4));
    assert!(files(&dir.join("receipts")).is_empty());
    let r = gauntlet::run(config(), &dir, executable(), 2, Duration::from_secs(20)).unwrap();
    assert_eq!((r.completed, r.resumed, r.technical_failures), (4, 0, 0));
}

#[test]
fn cancellation_and_os_lock_stop_concurrent_schedulers_and_allow_resume() {
    let tmp = Temp::new();
    let dir = tmp.0.join("cancel");
    let mut cfg = config();
    cfg.seeds = (1..=4).collect();
    let input = tmp.0.join("config.json");
    fs::write(&input, serde_json::to_vec(&cfg).unwrap()).unwrap();
    let mut process = Command::new(executable())
        .arg("gauntlet")
        .arg(&input)
        .arg(&dir)
        .args(["1", "20000"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    wait_for(|| dir.join("attempts/1-One-0.json").exists());
    assert!(
        gauntlet::run(cfg.clone(), &dir, executable(), 2, Duration::from_secs(20))
            .unwrap_err()
            .contains("already running")
    );
    gauntlet::cancel(&dir).unwrap();
    assert!(!process.wait().unwrap().success());
    let attempts: Vec<_> = files(&dir.join("attempts"))
        .iter()
        .map(|p| json(p))
        .collect();
    assert!(attempts.iter().any(|a| a["status"] == "cancelled"));
    assert!(!attempts.iter().any(|a| a["status"] == "running"));
    let result = gauntlet::run(cfg, &dir, executable(), 3, Duration::from_secs(20)).unwrap();
    assert_eq!(result.completed, 8);
    assert_eq!(result.technical_failures, 0);
}

#[test]
fn supervisor_death_closes_workers_and_abandoned_jobs_resume() {
    let tmp = Temp::new();
    let dir = tmp.0.join("killed");
    let mut cfg = config();
    cfg.seeds = (1..=6).collect();
    let input = tmp.0.join("config.json");
    fs::write(&input, serde_json::to_vec(&cfg).unwrap()).unwrap();
    let mut process = Command::new(executable())
        .arg("gauntlet")
        .arg(&input)
        .arg(&dir)
        .args(["2", "20000"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    wait_for(|| dir.join("attempts/1-One-0.json").exists());
    // Linux is the release platform. Inspect actual child processes, not stale files.
    let children_path = format!("/proc/{}/task/{}/children", process.id(), process.id());
    let children = fs::read_to_string(children_path).unwrap();
    assert!(!children.trim().is_empty());
    process.kill().unwrap();
    process.wait().unwrap();
    for pid in children.split_whitespace() {
        wait_for(|| {
            let stat = fs::read_to_string(format!("/proc/{pid}/stat"));
            stat.is_err() || stat.unwrap().split_whitespace().nth(2) == Some("Z")
        });
    }
    let result = gauntlet::run(cfg, &dir, executable(), 2, Duration::from_secs(20)).unwrap();
    assert_eq!(result.completed, 12);
    assert_eq!(result.technical_failures, 0);
    assert!(
        files(&dir.join("attempts"))
            .iter()
            .any(|p| json(p)["status"] == "interrupted")
    );
}

#[test]
fn parallel_resume_verifies_multiple_receipts_and_detects_tampering() {
    let tmp = Temp::new();
    let dir = tmp.0.join("parallel-resume");
    let mut cfg = config();
    cfg.seeds = (1..=6).collect();
    let fresh = gauntlet::run(cfg.clone(), &dir, executable(), 4, Duration::from_secs(30)).unwrap();
    assert_eq!(
        (fresh.requested, fresh.completed, fresh.resumed),
        (12, 12, 0)
    );
    assert_eq!(fresh.technical_failures, 0);

    // Full parallel resume across 4 workers verifies all 12 receipts cleanly.
    let resumed =
        gauntlet::run(cfg.clone(), &dir, executable(), 4, Duration::from_secs(30)).unwrap();
    assert_eq!((resumed.completed, resumed.resumed), (12, 12));
    assert_eq!(resumed.technical_failures, 0);
    assert_eq!(resumed.outcomes, fresh.outcomes);
    assert_eq!(files(&dir.join("attempts")).len(), 12);

    // Watchdog during parallel resume fails closed cleanly.
    assert!(
        gauntlet::run(cfg.clone(), &dir, executable(), 4, Duration::from_nanos(1))
            .unwrap_err()
            .contains("watchdog expired during receipt verification")
    );

    // Tampering one recording with another seed's valid recording + matching digest/summary
    // is still caught by seed-bound worker replay under parallel multi-worker verification.
    let rec_path = dir.join("recordings/5-One.json");
    let rec_orig = fs::read(&rec_path).unwrap();
    let rcp_path = dir.join("receipts/5-One.json");
    let rcp_orig = fs::read(&rcp_path).unwrap();
    let wrong = fs::read(dir.join("recordings/1-One.json")).unwrap();
    let donor_rcp = json(&dir.join("receipts/1-One.json"));
    fs::write(&rec_path, &wrong).unwrap();
    let mut rcp = json(&rcp_path);
    rcp["recording_sha256"] = format!("{:x}", Sha256::digest(&wrong)).into();
    rcp["result"] = donor_rcp["result"].clone();
    rcp["decisions"] = donor_rcp["decisions"].clone();
    fs::write(&rcp_path, serde_json::to_vec(&rcp).unwrap()).unwrap();
    let err =
        gauntlet::run(cfg.clone(), &dir, executable(), 4, Duration::from_secs(30)).unwrap_err();
    assert!(err.contains("seeded"), "{err}");
    fs::write(&rec_path, rec_orig).unwrap();
    fs::write(&rcp_path, rcp_orig).unwrap();

    // Corrupting a recording without updating receipt digest returns stale/corrupt under parallel resume.
    let corrupt_path = dir.join("recordings/3-One.json");
    let corrupt_orig = fs::read(&corrupt_path).unwrap();
    fs::write(&corrupt_path, b"corrupt").unwrap();
    let err =
        gauntlet::run(cfg.clone(), &dir, executable(), 4, Duration::from_secs(30)).unwrap_err();
    assert!(err.contains("stale or corrupt"), "{err}");
    fs::write(&corrupt_path, corrupt_orig).unwrap();

    // After restoring, parallel resume succeeds again.
    let restored = gauntlet::run(cfg, &dir, executable(), 4, Duration::from_secs(30)).unwrap();
    assert_eq!((restored.completed, restored.resumed), (12, 12));
}

#[test]
fn worker_sigkill_mid_campaign_accounts_failure_and_recovers_on_resume() {
    let tmp = Temp::new();
    let dir = tmp.0.join("sigkill-worker");
    let mut cfg = config();
    cfg.seeds = (1..=6).collect();
    let input = tmp.0.join("config.json");
    fs::write(&input, serde_json::to_vec(&cfg).unwrap()).unwrap();
    let process = Command::new(executable())
        .arg("gauntlet")
        .arg(&input)
        .arg(&dir)
        .args(["2", "30000"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let children_path = format!("/proc/{}/task/{}/children", process.id(), process.id());
    wait_for(|| {
        dir.join("attempts/1-One-0.json").exists()
            && fs::read_to_string(&children_path).is_ok_and(|s| !s.trim().is_empty())
    });
    let children = fs::read_to_string(&children_path).unwrap();
    let victim = children.split_whitespace().next().unwrap().to_owned();
    let status = Command::new("kill").args(["-9", &victim]).status().unwrap();
    assert!(status.success());

    let output = process.wait_with_output().unwrap();
    assert!(!output.status.success());
    let summary: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(summary["technical_failures"].as_u64().unwrap() >= 1);
    assert!(summary["completed"].as_u64().unwrap() >= 1);
    assert_eq!(
        summary["requested"].as_u64().unwrap(),
        summary["completed"].as_u64().unwrap() + summary["remaining"].as_u64().unwrap()
    );
    assert!(
        files(&dir.join("attempts"))
            .iter()
            .any(|p| json(p)["status"] == "technical_failure")
    );

    // Resume finishes all remaining jobs cleanly without duplicating completed receipts.
    let recovered = gauntlet::run(cfg, &dir, executable(), 2, Duration::from_secs(30)).unwrap();
    assert_eq!(recovered.completed, 12);
    assert_eq!(recovered.technical_failures, 0);
    assert!(recovered.resumed >= 1);
}

#[test]
fn executable_swap_mid_execution_prevents_new_receipts_and_fails_campaign() {
    let tmp = Temp::new();
    let dir = tmp.0.join("exec-swap");
    let frozen = tmp.0.join("runner");
    fs::copy(executable(), &frozen).unwrap();
    let mut cfg = config();
    cfg.seeds = (1..=6).collect();
    let input = tmp.0.join("config.json");
    fs::write(&input, serde_json::to_vec(&cfg).unwrap()).unwrap();
    let errors = tmp.0.join("errors.log");
    let mut process = Command::new(&frozen)
        .arg("gauntlet")
        .arg(&input)
        .arg(&dir)
        .args(["1", "30000"])
        .stdout(Stdio::null())
        .stderr(fs::File::create(&errors).unwrap())
        .spawn()
        .unwrap();
    wait_for(|| dir.join("receipts/1-One.json").exists());

    // Atomically replace the executable while the campaign is still running remaining jobs.
    let replacement = tmp.0.join("replacement");
    fs::copy(&frozen, &replacement).unwrap();
    let mut bytes = fs::read(&replacement).unwrap();
    bytes.push(0);
    fs::write(&replacement, bytes).unwrap();
    fs::rename(replacement, &frozen).unwrap();

    assert!(!process.wait().unwrap().success());
    let stderr = fs::read_to_string(&errors).unwrap();
    assert!(
        stderr.contains("executable changed during campaign"),
        "{stderr}"
    );
    assert!(
        files(&dir.join("receipts")).len() < 12,
        "swapped executable must block subsequent receipt publication"
    );
}
