use mtg_cards::{Card, Catalog, Implementation};
use mtg_core::Player;
use mtg_runner::{
    gauntlet::{self, MatchConfig},
    matches,
};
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
// Test assertions about the admission path, not real card qualifications.
fn test_catalog(c: &MatchConfig) -> Catalog {
    Catalog {
        cards: c
            .decks
            .iter()
            .flat_map(|deck| deck.main.keys().chain(deck.sideboard.keys()))
            .map(|name| {
                (
                    name.clone(),
                    Card {
                        oracle_id: Some(format!("test:{name}")),
                        legacy_legal: Some(true),
                        copy_limit: (!matches!(name.as_str(), "Forest" | "Island" | "Mountain"))
                            .then_some(4),
                        implementation: Implementation::Validated,
                    },
                )
            })
            .collect(),
    }
}

fn assert_accounted(report: &gauntlet::Report) {
    assert_eq!(report.requested, report.completed + report.remaining);
    assert_eq!(
        report.remaining,
        report.technical_failures + report.cancelled_jobs + report.unstarted
    );
    assert_eq!(
        report.completed,
        report.outcomes.match_wins.iter().sum::<usize>()
    );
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
    assert_accounted(&recovered);
    assert_eq!((recovered.completed, recovered.resumed), (2, 1));
    assert_eq!(read(&attempt)["status"], "interrupted");
    assert_eq!(
        fs::read(a.join("recordings/2-Two.json")).unwrap(),
        fs::read(b.join("recordings/2-Two.json")).unwrap()
    );
}

#[test]
fn qualified_campaign_rejects_every_invalid_registered_pool_before_starting() {
    let tmp = Temp::new();
    let dir = tmp.0.join("rejected");
    let mut c = config();
    // A card on the second player's sideboard only, with no plan to bring it in.
    c.plans.iter_mut().for_each(|plan| plan.rules.clear());
    c.decks[1].sideboard.insert("Island".into(), 1);
    use mtg_runner::session::{Control, Session};

    let definitions = mtg_cards::turn_scenario_definitions();
    let session_config = matches::Config {
        setup: matches::Setup {
            decks: c.decks.clone(),
            first_chooser: Player::One,
            seed: c.seeds[0],
        },
        plans: c.plans.clone(),
        max_games: c.max_games,
        max_decisions: c.max_decisions,
        work_per_decision: c.work_per_decision,
    };
    assert!(
        !session_config.setup.decks[0]
            .sideboard
            .contains_key("Island")
    );
    assert!(
        Session::new(
            session_config.clone(),
            &test_catalog(&c),
            &definitions,
            [Control::Human, Control::Bot],
        )
        .is_ok()
    );
    for (label, change) in [
        (
            "Legacy legality",
            Card {
                legacy_legal: Some(false),
                ..test_catalog(&c).cards["Island"].clone()
            },
        ),
        (
            "implementation is not validated",
            Card {
                implementation: Implementation::Implemented,
                ..test_catalog(&c).cards["Island"].clone()
            },
        ),
        (
            "Oracle identity missing",
            Card {
                oracle_id: None,
                ..test_catalog(&c).cards["Island"].clone()
            },
        ),
    ] {
        let mut catalog = test_catalog(&c);
        catalog.cards.insert("Island".into(), change);
        for controls in [
            [Control::Human, Control::Bot],
            [Control::Bot, Control::Human],
        ] {
            let error = Session::new(session_config.clone(), &catalog, &definitions, controls)
                .err()
                .expect("invalid reserved sideboard card must reject Session admission");
            assert!(error.contains("Island") && error.contains(label), "{error}");
        }
        let error =
            gauntlet::run_qualified_matches(c.clone(), catalog, &dir, executable(), 1, WATCHDOG)
                .unwrap_err();
        assert!(error.contains("Island") && error.contains(label), "{error}");
    }
    let mut unknown = test_catalog(&c);
    unknown.cards.remove("Island");
    assert!(
        gauntlet::run_qualified_matches(c.clone(), unknown, &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("Island: unknown card")
    );
    let catalog = test_catalog(&c);
    for id in ["", " test:Island", "test:Island "] {
        let mut malformed = catalog.clone();
        malformed.cards.get_mut("Island").unwrap().oracle_id = Some(id.into());
        let error =
            gauntlet::run_qualified_matches(c.clone(), malformed, &dir, executable(), 1, WATCHDOG)
                .unwrap_err();
        assert!(
            error.contains("Island: Oracle identity missing or malformed"),
            "{error}"
        );
        assert!(!dir.exists());
    }
    let mut duplicate = c.clone();
    duplicate.seeds.push(duplicate.seeds[0]);
    assert!(
        gauntlet::run_qualified_matches(
            duplicate,
            catalog.clone(),
            &dir,
            executable(),
            1,
            WATCHDOG
        )
        .unwrap_err()
        .contains("unique seeds")
    );
    c.decks[1].sideboard.insert("Grizzly Bears".into(), 3);
    assert!(
        gauntlet::run_qualified_matches(
            c.clone(),
            catalog.clone(),
            &dir,
            executable(),
            1,
            WATCHDOG
        )
        .unwrap_err()
        .contains("across main and sideboard")
    );
    c.decks[1].sideboard.insert("Grizzly Bears".into(), 2);
    c.decks[1].sideboard.insert("Island".into(), 16);
    assert!(
        gauntlet::run_qualified_matches(c.clone(), catalog, &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("sideboard exceeds 15")
    );
    c.decks[1].sideboard.remove("Island");
    c.decks[1]
        .sideboard
        .insert("B02 Unsupported Fixture".into(), 1);
    assert!(
        gauntlet::run_qualified_matches(
            c.clone(),
            test_catalog(&c),
            &dir,
            executable(),
            1,
            WATCHDOG
        )
        .unwrap_err()
        .contains("B02 Unsupported Fixture: no supported game definition")
    );
    assert!(!dir.exists());
}

#[test]
fn campaign_can_timeout_and_cancel_a_worker_that_does_not_read_its_request() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = Temp::new();
    let executable = tmp.0.join("stalling-worker");
    fs::write(&executable, "#!/bin/sh\nexec sleep 30\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let dir = tmp.0.join("stalled-delivery");
    let mut c = config();
    c.plans[0].rules[0]
        .when_seen_any
        .insert("x".repeat(2 * 1024 * 1024));
    let report =
        gauntlet::run_matches(c.clone(), &dir, &executable, 1, Duration::from_millis(100)).unwrap();
    assert_accounted(&report);
    assert_eq!(report.technical_failures, 2);
    assert!(files(&dir.join("receipts")).is_empty());
    let attempts = files(&dir.join("attempts"));
    assert_eq!(attempts.len(), 2);
    for path in attempts {
        let attempt = read(&path);
        assert_eq!(attempt["status"], "technical_failure");
        assert_eq!(
            attempt["detail"],
            "external watchdog expired; no game result"
        );
    }

    let dir = tmp.0.join("cancelled-delivery");
    thread::scope(|scope| {
        let run = scope.spawn(|| gauntlet::run_matches(c, &dir, &executable, 1, WATCHDOG));
        let attempt = dir.join("attempts/2-One-0.json");
        wait_for(|| attempt.is_file());
        gauntlet::cancel(&dir).unwrap();
        let report = run.join().unwrap().unwrap();
        assert_accounted(&report);
        assert!(report.cancelled);
        assert_eq!(report.cancelled_jobs, 1);
        assert_eq!(report.unstarted, 1);
        assert_eq!(report.technical_failures, 0);
        assert_eq!(read(&attempt)["status"], "cancelled");
        assert!(files(&dir.join("receipts")).is_empty());
        assert!(files(&dir.join("recordings")).is_empty());
    });
}

#[test]
fn campaign_accounts_for_worker_pipe_closure_during_request_delivery() {
    let tmp = Temp::new();
    let dir = tmp.0.join("closed-pipe");
    let mut c = config();
    // A child that never reads cannot accept this request into its pipe.
    c.plans[0].rules[0]
        .when_seen_any
        .insert("x".repeat(2 * 1024 * 1024));
    let report = gauntlet::run_matches(c, &dir, Path::new("/bin/true"), 1, WATCHDOG).unwrap();
    assert_accounted(&report);
    assert_eq!(
        (
            report.requested,
            report.completed,
            report.technical_failures
        ),
        (2, 0, 2)
    );
    assert!(files(&dir.join("receipts")).is_empty());
    assert!(files(&dir.join("recordings")).is_empty());
    let attempts = files(&dir.join("attempts"));
    assert_eq!(attempts.len(), 2);
    for path in attempts {
        let attempt = read(&path);
        assert_eq!(attempt["status"], "technical_failure");
        assert!(attempt["detail"].as_str().unwrap().contains("Broken pipe"));
    }
}

#[test]
fn campaign_rejects_invalid_conditional_sideboard_plan_before_issuing_jobs() {
    let tmp = Temp::new();
    let mut c = config();
    let rule = &mut c.plans[1].rules[0];
    assert!(!rule.when_seen_any.is_empty());
    rule.bring_in.clear();
    let catalog = test_catalog(&c);

    for qualified in [false, true] {
        let dir = tmp.0.join(if qualified {
            "qualified"
        } else {
            "development"
        });
        let result = if qualified {
            gauntlet::run_qualified_matches(
                c.clone(),
                catalog.clone(),
                &dir,
                executable(),
                1,
                WATCHDOG,
            )
        } else {
            gauntlet::run_matches(c.clone(), &dir, executable(), 1, WATCHDOG)
        };
        assert!(result.unwrap_err().contains(
            "seat 2 sideboard plan: deck rejected: sideboarded main deck needs at least 60 cards"
        ));
        assert!(!dir.exists());
    }
}

#[test]
fn featured_campaign_rejects_each_unqualified_card_in_either_registered_pool() {
    use mtg_runner::session::{Control, Session};

    let definitions = mtg_cards::turn_scenario_definitions();
    let temp = Temp::new();
    for (index, source) in [
        include_str!("../../../fixtures/matches/featured-izzet-mirror.json"),
        include_str!("../../../fixtures/matches/featured-izzet-alternate-sideboard.json"),
    ]
    .into_iter()
    .enumerate()
    {
        let fixture: matches::Config = serde_json::from_str(source).unwrap();
        let config = MatchConfig {
            decks: fixture.setup.decks.clone(),
            plans: fixture.plans.clone(),
            seeds: vec![fixture.setup.seed],
            max_games: fixture.max_games,
            max_decisions: fixture.max_decisions,
            work_per_decision: fixture.work_per_decision,
        };
        for deck in &config.decks {
            assert_eq!(deck.main.values().sum::<u32>(), 60);
            assert_eq!(deck.sideboard.values().sum::<u32>(), 15);
        }

        // The synthetic catalog isolates one failed admission at a time.
        let catalog = test_catalog(&config);
        assert_eq!(catalog.cards.len(), 32);
        let output = temp.0.join(format!("featured-rejected-{index}"));
        for name in catalog.cards.keys() {
            let mut candidate = catalog.clone();
            candidate.cards.get_mut(name).unwrap().implementation = Implementation::Implemented;
            let expected = format!("{name}: implementation is not validated");
            let session_error = Session::new(
                fixture.clone(),
                &candidate,
                &definitions,
                [Control::Human, Control::Bot],
            )
            .err()
            .expect("an unqualified card must reject Session admission");
            assert!(session_error.contains(&expected), "{session_error}");
            let campaign_error = gauntlet::run_qualified_matches(
                config.clone(),
                candidate,
                &output,
                executable(),
                1,
                WATCHDOG,
            )
            .unwrap_err();
            assert!(campaign_error.contains(&expected), "{campaign_error}");
            assert!(!output.exists());
        }
    }
}

#[test]
fn qualified_campaign_matches_standalone_repeats_workers_and_partial_cancellation() {
    let tmp = Temp::new();
    let evidence = std::env::var_os("MAGIC_B02_ARTIFACTS")
        .map_or_else(|| tmp.0.join("evidence"), PathBuf::from);
    fs::create_dir(&evidence).unwrap();
    let c = config();
    let catalog = test_catalog(&c);
    let input_path = evidence.join("config.json");
    let catalog_path = evidence.join("test-catalog.json");
    write(&input_path, &json!(c));
    write(&catalog_path, &json!(catalog));
    let interrupted = evidence.join("interrupted");
    let mut process = Running(
        Command::new(executable())
            .arg("qualified-match-gauntlet")
            .args([&input_path, &catalog_path, &interrupted])
            .args(["1", "60000"])
            .stdout(fs::File::create(evidence.join("cancelled.json")).unwrap())
            .stderr(fs::File::create(evidence.join("cancelled.stderr")).unwrap())
            .spawn()
            .unwrap(),
    );
    let committed = interrupted.join("receipts/2-One.json");
    wait_for(|| committed.exists() && interrupted.join("attempts/2-Two-0.json").exists());
    gauntlet::cancel(&interrupted).unwrap();
    assert_eq!(process.0.wait().unwrap().code(), Some(1));
    let cancelled = read(&evidence.join("cancelled.json"));
    assert_eq!(cancelled["requested"], 2);
    assert_eq!(cancelled["completed"], 1);
    assert_eq!(cancelled["remaining"], 1);
    assert_eq!(cancelled["cancelled_jobs"], 1);
    assert_eq!(cancelled["unstarted"], 0);
    assert_eq!(cancelled["technical_failures"], 0);
    let preserved = fs::read(&committed).unwrap();

    // A crash before the initial manifest rename leaves no issued campaign.
    fs::create_dir(evidence.join("one")).unwrap();
    fs::write(evidence.join("one/campaign.pending"), b"incomplete").unwrap();
    for (name, workers, hits) in [
        ("one", 1, 0),
        ("two", 2, 0),
        ("repeat", 1, 0),
        ("interrupted", 3, 1),
        ("one", 3, 2),
    ] {
        let dir = evidence.join(name);
        let report = gauntlet::run_qualified_matches(
            c.clone(),
            catalog.clone(),
            &dir,
            executable(),
            workers,
            WATCHDOG,
        )
        .unwrap();
        assert_accounted(&report);
        assert_eq!(
            (report.completed, report.resumed, report.remaining),
            (2, hits, 0)
        );
        assert!(!report.cancelled);
        write(
            &evidence.join(format!("{name}-{workers}-summary.json")),
            &json!(report),
        );
        if hits == 0 {
            let pids: std::collections::BTreeSet<_> = files(&dir.join("attempts"))
                .iter()
                .map(|p| read(p)["worker_pid"].as_u64().unwrap())
                .collect();
            assert_eq!(pids.len(), workers);
        }
    }
    assert_eq!(fs::read(&committed).unwrap(), preserved);
    assert_eq!(
        read(&interrupted.join("attempts/2-Two-0.json"))["status"],
        "cancelled"
    );
    assert_eq!(files(&interrupted.join("receipts")).len(), 2);
    fs::write(evidence.join("preserved-receipt.json"), &preserved).unwrap();
    let mut expected = gauntlet::Outcomes::default();
    for chooser in [Player::One, Player::Two] {
        let issued = matches::Config {
            setup: matches::Setup {
                decks: c.decks.clone(),
                first_chooser: chooser,
                seed: 2,
            },
            plans: c.plans.clone(),
            max_games: c.max_games,
            max_decisions: c.max_decisions,
            work_per_decision: c.work_per_decision,
        };
        let definitions = mtg_cards::turn_scenario_definitions();
        let record = matches::play_development(issued, &definitions).unwrap();
        matches::verify(&record, &definitions).unwrap();
        expected.match_wins[record.result.winner.unwrap().index()] += 1;
        for (total, count) in expected.game_wins.iter_mut().zip(record.result.wins) {
            *total += usize::from(count);
        }
        expected.game_draws += record.result.draws as usize;
        let canonical = serde_json::to_vec_pretty(&record).unwrap();
        let name = format!("2-{chooser:?}.json");
        fs::write(evidence.join(format!("standalone-{name}")), &canonical).unwrap();
        assert!(
            Command::new(executable())
                .arg("match-verify")
                .arg(evidence.join("one/recordings").join(&name))
                .arg(&catalog_path)
                .stdout(Stdio::null())
                .status()
                .unwrap()
                .success()
        );
        for path in ["one", "two", "repeat", "interrupted"] {
            assert_eq!(
                fs::read(evidence.join(path).join("recordings").join(&name)).unwrap(),
                canonical
            );
        }
    }
    for path in ["one-1", "two-2", "repeat-1", "interrupted-3", "one-3"] {
        assert_eq!(
            read(&evidence.join(format!("{path}-summary.json")))["outcomes"],
            json!(expected)
        );
    }

    let dir = evidence.join("one");
    let mut changed = catalog.clone();
    changed.cards.get_mut("Forest").unwrap().oracle_id = Some("changed but admissible".into());
    assert!(
        gauntlet::run_qualified_matches(c.clone(), changed, &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("inputs or executable changed")
    );
    assert!(
        gauntlet::run_matches(c, &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("inputs or executable changed")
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
    let duplicate = dir.join("receipts/duplicate.json");
    fs::copy(&path, &duplicate).unwrap();
    assert!(
        gauntlet::run_matches(config(), &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("unexpected completion receipt")
    );
    fs::remove_file(duplicate).unwrap();
    fs::copy(dir.join("receipts/2-Two.json"), &path).unwrap();
    assert!(
        gauntlet::run_matches(config(), &dir, executable(), 1, WATCHDOG)
            .unwrap_err()
            .contains("stale or corrupt receipt")
    );
    fs::write(&path, &original).unwrap();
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
    assert_accounted(&r);
    assert_eq!(r.outcomes, gauntlet::Outcomes::default());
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

#[test]
fn large_35k_card_catalog_qualified_gauntlet_succeeds_fresh_and_parallel_resume() {
    let tmp = Temp::new();
    let c = config();
    let mut catalog = test_catalog(&c);
    for i in 0..35_429 {
        catalog.cards.insert(
            format!("Oracle Bulk Fixture Card {i:05}"),
            Card {
                oracle_id: Some(format!("00000000-0000-0000-0000-{i:012}")),
                legacy_legal: Some(true),
                copy_limit: Some(4),
                implementation: Implementation::Unsupported,
            },
        );
    }
    assert_eq!(catalog.cards.len(), 35_432);
    let compact_bytes = serde_json::to_vec(&catalog).unwrap();
    assert!(
        compact_bytes.len() > 5 * 1024 * 1024,
        "35k catalog must exceed 5 MiB compact JSON (got {} bytes)",
        compact_bytes.len()
    );

    // 1. Verify worker stdin directly accepts an unfiltered >5 MiB WorkerInit line
    //    without hitting the old 4 MiB line-length crash.
    {
        use std::io::{BufRead, BufReader, Write};
        let mut child = Running(
            Command::new(executable())
                .arg("gauntlet-worker")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap(),
        );
        let mut stdin = child.0.stdin.take().unwrap();
        let stdout = child.0.stdout.take().unwrap();
        let init_line = serde_json::to_vec(&json!({ "catalog": catalog })).unwrap();
        assert!(init_line.len() > 5 * 1024 * 1024);
        let bad_req = serde_json::to_vec(&json!({
            "input": {
                "kind": "Match",
                "input": {
                    "setup": {
                        "decks": c.decks,
                        "first_chooser": "One",
                        "seed": 2
                    },
                    "plans": c.plans,
                    "max_games": c.max_games,
                    "max_decisions": c.max_decisions,
                    "work_per_decision": c.work_per_decision
                }
            },
            "output": tmp.0.join("nonexistent-recording.json"),
            "verify_only": true
        }))
        .unwrap();
        let writer = thread::spawn(move || {
            stdin.write_all(&init_line).unwrap();
            stdin.write_all(b"\n").unwrap();
            stdin.write_all(&bad_req).unwrap();
            stdin.write_all(b"\n").unwrap();
            stdin.flush().unwrap();
            stdin
        });
        let mut line = String::new();
        let read_bytes = BufReader::new(stdout).read_line(&mut line).unwrap();
        assert!(read_bytes > 0, "worker must reply after >5 MiB init line");
        let resp: Value = serde_json::from_str(&line).unwrap();
        assert!(resp["result"]["Err"].is_string());
        drop(writer.join().unwrap());
    }

    // 2. Fresh qualified match campaign with full 35,432-card catalog succeeds cleanly.
    let dir = tmp.0.join("qualified-35k");
    let fresh = gauntlet::run_qualified_matches(
        c.clone(),
        catalog.clone(),
        &dir,
        executable(),
        2,
        WATCHDOG,
    )
    .unwrap();
    assert_accounted(&fresh);
    assert_eq!(
        (fresh.completed, fresh.resumed, fresh.technical_failures),
        (2, 0, 0)
    );

    // 3. Parallel resume with 2 workers verifies all receipts cleanly.
    let resumed = gauntlet::run_qualified_matches(
        c.clone(),
        catalog.clone(),
        &dir,
        executable(),
        2,
        WATCHDOG,
    )
    .unwrap();
    assert_accounted(&resumed);
    assert_eq!(
        (
            resumed.completed,
            resumed.resumed,
            resumed.technical_failures
        ),
        (2, 2, 0)
    );
    assert_eq!(resumed.outcomes, fresh.outcomes);

    // 4. Changing even an unrelated card in the 35k catalog is still rejected by campaign.json.
    let mut mutated = catalog;
    mutated
        .cards
        .get_mut("Oracle Bulk Fixture Card 30000")
        .unwrap()
        .legacy_legal = Some(false);
    assert!(
        gauntlet::run_qualified_matches(c, mutated, &dir, executable(), 2, WATCHDOG)
            .unwrap_err()
            .contains("inputs or executable changed")
    );
}
