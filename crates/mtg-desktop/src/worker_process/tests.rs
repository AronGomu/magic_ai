use super::*;
fn definitions() -> Definitions {
    use mtg_core::game::{Definition, Mana};
    Definitions::from([
        ("Island".into(), Definition::BasicLand { mana: Mana::Blue }),
        ("Mountain".into(), Definition::BasicLand { mana: Mana::Red }),
        ("Forest".into(), Definition::BasicLand { mana: Mana::Green }),
    ])
}
fn live_task() -> Task {
    let config = serde_json::from_value(serde_json::json!({
        "setup": { "decks": [{"main":{"Island":60},"sideboard":{}}, {"main":{"Island":60},"sideboard":{}}], "first_chooser":"One", "seed":1 },
        "plans":[{"play_first":true,"rules":[]},{"play_first":true,"rules":[]}],
        "max_games":4,"max_decisions":10000,"work_per_decision":10000
    })).unwrap();
    Task::Live(Box::new(SessionStart {
        config,
        catalog: None,
        human: Player::One,
        definitions: definitions(),
    }))
}
fn launch(name: &str, task: Task, timeout: Duration) -> Process {
    Process::launch(
        task,
        Ok((
            std::env::current_exe().unwrap(),
            vec![
                "--ignored".into(),
                "--exact".into(),
                format!("worker_process::tests::{name}"),
            ],
        )),
        timeout,
        || {},
    )
}
fn until(predicate: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !predicate() {
        assert!(Instant::now() < deadline, "process test deadline");
        thread::sleep(Duration::from_millis(5));
    }
}
fn pid(process: &Process) -> u32 {
    until(|| process.shared.mailbox.lock().unwrap().pid.is_some());
    process.shared.mailbox.lock().unwrap().pid.unwrap()
}
fn assert_reaped(pid: u32) {
    assert!(
        !PathBuf::from(format!("/proc/{pid}")).exists(),
        "child still running or zombie"
    );
}
fn directory() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "magic-u02-process-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    path
}
fn connect() -> Endpoint {
    let socket = std::env::var_os("MAGIC_WORKER_SOCKET").unwrap();
    let generation = std::env::var("MAGIC_WORKER_GENERATION")
        .unwrap()
        .parse()
        .unwrap();
    Endpoint::new(UnixStream::connect(socket).unwrap(), generation).unwrap()
}
fn forever() -> ! {
    loop {
        std::hint::spin_loop();
    }
}
// Ignored fixtures re-execute this actual test executable. They NEVER return
// eventually or wait for a release gate. Only supervisor kill ends them.
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn cpu_child() {
    let mut endpoint = connect();
    let Some(Request::Start(Task::Live(start))) = endpoint.receive(true).unwrap() else {
        panic!("start");
    };
    let SessionStart {
        config,
        human,
        definitions,
        ..
    } = *start;
    let session = mtg_runner::session::Session::development(
        config,
        &definitions,
        [mtg_runner::session::Control::Human; 2],
    )
    .unwrap();
    endpoint
        .send(Event::Live {
            waiting: false,
            update: Box::new(Update {
                sequence: 1,
                acknowledged: 0,
                state: crate::live::State::Running,
                frame: Some(session.observe(human).unwrap()),
                query: None,
                payment_draft: None,
                inspection: None,
                error: None,
                saved: None,
                saved_sha256: None,
            }),
        })
        .unwrap();
    forever();
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn human_child() {
    child_main().unwrap();
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn blocked_replay_child() {
    let mut endpoint = connect();
    let Some(Request::Start(Task::Replay(path))) = endpoint.receive(true).unwrap() else {
        panic!("start");
    };
    std::fs::write(
        path.with_extension("entered"),
        b"about to block on FIFO open/read",
    )
    .unwrap();
    // With no writer this real filesystem call never returns on its own.
    let _ = std::fs::read(path).unwrap();
    panic!("blocked read unexpectedly returned");
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn partial_export_child() {
    let mut endpoint = connect();
    assert!(matches!(
        endpoint.receive(true).unwrap(),
        Some(Request::Start(_))
    ));
    let Some(Request::Export { temporary, .. }) = endpoint.receive(true).unwrap() else {
        panic!("export");
    };
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .unwrap();
    file.write_all(b"unpublished partial bytes").unwrap();
    file.sync_all().unwrap();
    forever();
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn published_export_child() {
    let mut endpoint = connect();
    let Some(Request::Start(Task::Replay(input))) = endpoint.receive(true).unwrap() else {
        panic!("start");
    };
    let Some(Request::Export {
        temporary,
        destination,
        ..
    }) = endpoint.receive(true).unwrap()
    else {
        panic!("export");
    };
    let input = std::fs::read_to_string(input).unwrap();
    crate::replay::Replay::from_json(&input, &definitions()).unwrap(); // Actual verification, not fabricated output.
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .unwrap();
    file.write_all(input.as_bytes()).unwrap();
    file.sync_all().unwrap();
    std::fs::hard_link(temporary, destination).unwrap();
    // Simulate a hang immediately after publication, before acknowledgement.
    forever();
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn stale_child() {
    let mut endpoint = connect();
    endpoint.receive(true).unwrap();
    endpoint.generation += 1;
    endpoint
        .send(Event::Error("must never become a current result".into()))
        .unwrap();
    forever();
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn mismatched_build_child() {
    let mut endpoint = connect();
    endpoint.receive(true).unwrap();
    let bytes = serde_json::to_vec(&Packet {
        version: VERSION,
        generation: endpoint.generation,
        build: "different-worker-build".into(),
        body: Event::Error("must not be accepted".into()),
    })
    .unwrap();
    endpoint.output.extend((bytes.len() as u32).to_be_bytes());
    endpoint.output.extend(bytes);
    while !endpoint.output.is_empty() {
        endpoint.pump().unwrap();
    }
    forever();
}
#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn disconnected_child() {
    let mut endpoint = connect();
    endpoint.receive(true).unwrap();
    drop(endpoint);
    forever();
}

#[test]
fn partial_read_budget_leaves_the_rest_for_the_next_pump() {
    let (mut peer, socket) = UnixStream::pair().unwrap();
    let mut endpoint = Endpoint::new(socket, 1).unwrap();
    peer.write_all(b"abcde").unwrap();
    endpoint.read_input(3).unwrap();
    assert_eq!(endpoint.input, b"abc");
    endpoint.pump().unwrap();
    assert_eq!(endpoint.input, b"abcde");
}

#[test]
fn watchdog_kills_reaps_nonreturning_cpu_and_allows_fresh_human_session() {
    let process = launch("cpu_child", live_task(), Duration::from_secs(2));
    let child = pid(&process);
    until(|| process.snapshot().update.is_some());
    until(|| process.is_stopped());
    assert!(process.snapshot().failure.unwrap().contains("progress"));
    assert_reaped(child);
    let replacement = launch("human_child", live_task(), Duration::from_secs(5));
    until(|| replacement.snapshot().update.is_some());
    assert!(replacement.snapshot().failure.is_none());
    assert_eq!(replacement.snapshot().update.unwrap().acknowledged, 0);
    replacement.join().unwrap();
}
#[test]
fn cancel_and_drop_kill_without_a_returning_thread_or_stale_snapshot() {
    let process = launch("cpu_child", live_task(), Duration::from_secs(5));
    let child = pid(&process);
    until(|| process.snapshot().update.is_some());
    process.cancel();
    assert!(process.snapshot().cancelled);
    assert!(
        process
            .send(Request::Live {
                serial: 1,
                command: Command::Inspect(true)
            })
            .is_err()
    );
    process.join().unwrap();
    assert_reaped(child);
    let process = launch("cpu_child", live_task(), Duration::from_secs(5));
    let child = pid(&process);
    until(|| process.snapshot().update.is_some());
    let shared = process.shared.clone();
    let start = Instant::now();
    drop(process);
    assert!(start.elapsed() < Duration::from_millis(100));
    until(|| shared.mailbox.lock().unwrap().done);
    assert_reaped(child);
}
#[test]
fn blocked_fifo_replay_is_killed_and_reaped_without_waiting_for_writer() {
    let dir = directory();
    let fifo = dir.join("blocked.fifo");
    assert!(Exec::new("mkfifo").arg(&fifo).status().unwrap().success());
    let process = launch(
        "blocked_replay_child",
        Task::Replay(fifo.clone()),
        Duration::from_secs(5),
    );
    let child = pid(&process);
    until(|| fifo.with_extension("entered").exists());
    // libtest has a sleeping main thread: inspect all child task wait
    // channels to establish that the test thread actually entered FIFO I/O.
    until(|| {
        std::fs::read_dir(format!("/proc/{child}/task"))
            .ok()
            .is_some_and(|tasks| {
                tasks.filter_map(Result::ok).any(|task| {
                    std::fs::read_to_string(task.path().join("wchan"))
                        .ok()
                        .is_some_and(|wait| {
                            wait.contains("wait_for_partner") || wait.contains("pipe_read")
                        })
                })
            })
    });
    process.join().unwrap();
    assert_reaped(child);
    let replacement = launch("human_child", live_task(), Duration::from_secs(5));
    until(|| replacement.snapshot().update.is_some());
    replacement.join().unwrap();
    // Recover an actual verified replay as well, through child_main and the
    // same transfer decoder used by ReplayApp. Use the active test binding's
    // definitions so this also runs inside M01/M02 exact-source harnesses.
    let mut case: mtg_replay::rules::Case = serde_json::from_str(include_str!(
        "../../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    case.decisions.clear();
    case.assertions.truncate(1);
    for deck in &mut case.opening.as_mut().unwrap().decks {
        for name in deck {
            *name = "Island".into();
        }
    }
    let recording =
        mtg_replay::rules::execute(&case, &mtg_cards::turn_scenario_definitions()).unwrap();
    let path = dir.join("fresh-replay.json");
    std::fs::write(&path, serde_json::to_vec(&recording).unwrap()).unwrap();
    let replacement = launch("human_child", Task::Replay(path), Duration::from_secs(5));
    let child = pid(&replacement);
    until(|| replacement.is_stopped());
    let replay = replacement.take_replay().unwrap().unwrap().into_replay();
    assert!(replay.frame_count() > 0);
    assert_eq!(replay.cursor(), 0);
    assert_reaped(child);
    replacement.join().unwrap();

    // Also verify transparent gzip decompression inside the desktop worker process.
    let gz_path = dir.join("fresh-replay.json.gz");
    {
        use flate2::{Compression, write::GzEncoder};
        let mut enc = GzEncoder::new(std::fs::File::create(&gz_path).unwrap(), Compression::fast());
        serde_json::to_writer(&mut enc, &recording).unwrap();
        enc.finish().unwrap();
    }
    let gz_worker = launch("human_child", Task::Replay(gz_path), Duration::from_secs(5));
    let child = pid(&gz_worker);
    until(|| gz_worker.is_stopped());
    let gz_replay = gz_worker.take_replay().unwrap().unwrap().into_replay();
    assert_eq!(gz_replay.frame_count(), replay.frame_count());
    assert_reaped(child);
    gz_worker.join().unwrap();

    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn killed_export_cleans_owned_partial_output_preserves_unrelated_files_and_can_retry() {
    let dir = directory();
    let destination = dir.join("match.json");
    std::fs::write(dir.join("unrelated.tmp"), b"preserve").unwrap();
    let process = launch(
        "partial_export_child",
        Task::Replay("unused".into()),
        Duration::from_secs(5),
    );
    let child = pid(&process);
    process
        .send(Request::Live {
            serial: 1,
            command: Command::Save(destination.clone()),
        })
        .unwrap();
    until(|| {
        std::fs::read_dir(&dir)
            .unwrap()
            .any(|e| e.unwrap().path().join("recording.json").exists())
    });
    process.join().unwrap();
    assert_reaped(child);
    assert!(!destination.exists());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(
        std::fs::read(dir.join("unrelated.tmp")).unwrap(),
        b"preserve"
    );
    let retry = launch("human_child", live_task(), Duration::from_secs(5));
    until(|| retry.snapshot().update.is_some());
    retry.join().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn kill_after_publication_retains_complete_verified_recording() {
    let dir = directory();
    let input = dir.join("input.json");
    let destination = dir.join("published.json");
    let case: mtg_replay::rules::Case = serde_json::from_str(include_str!(
        "../../../../fixtures/opening/londonMulliganIntoFirstTurn.json"
    ))
    .unwrap();
    let recording = mtg_replay::rules::execute(&case, &definitions()).unwrap();
    let bytes = serde_json::to_vec(&recording).unwrap();
    std::fs::write(&input, &bytes).unwrap();
    let process = launch(
        "published_export_child",
        Task::Replay(input),
        Duration::from_secs(5),
    );
    let child = pid(&process);
    process
        .send(Request::Live {
            serial: 1,
            command: Command::Save(destination.clone()),
        })
        .unwrap();
    until(|| destination.exists());
    process.join().unwrap();
    assert_reaped(child);
    assert_eq!(std::fs::read(&destination).unwrap(), bytes);
    crate::replay::Replay::from_json(
        &std::fs::read_to_string(&destination).unwrap(),
        &definitions(),
    )
    .unwrap();
    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        2,
        "staging leaked"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn stale_generation_and_closed_ipc_cannot_leave_a_running_child() {
    for name in [
        "stale_child",
        "mismatched_build_child",
        "disconnected_child",
    ] {
        let process = launch(name, live_task(), Duration::from_secs(5));
        let child = pid(&process);
        until(|| process.is_stopped());
        assert_reaped(child);
        assert!(process.snapshot().failure.is_some());
        assert!(process.snapshot().update.is_none());
    }
}
#[test]
fn export_reservation_never_removes_preexisting_or_replaced_paths() {
    let dir = directory();
    let target = dir.join("keep.json");
    std::fs::write(&target, b"keep").unwrap();
    let mut export = Export::reserve(&target, 1).unwrap();
    let stolen = dir.join("moved-staging");
    std::fs::rename(&export.directory, &stolen).unwrap();
    std::fs::create_dir(&export.directory).unwrap();
    std::fs::write(export.directory.join("recording.json"), b"not ours").unwrap();
    assert!(export.cleanup().unwrap_err().contains("replaced"));
    assert_eq!(std::fs::read(&target).unwrap(), b"keep");
    assert_eq!(
        std::fs::read(export.directory.join("recording.json")).unwrap(),
        b"not ours"
    );
    drop(export);
    std::fs::remove_dir_all(dir).unwrap();
}
