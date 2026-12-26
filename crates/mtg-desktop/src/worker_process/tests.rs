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
        definitions: DefinitionsPayload::Custom(Box::new(definitions())),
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
    let definitions = definitions.resolve();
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

#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn exit_before_connect_child() {
    std::process::exit(2);
}

#[test]
fn slow_throttled_peer_completes_large_transfer_cleanly() {
    let (sender_sock, mut reader_sock) = UnixStream::pair().unwrap();
    let mut sender = Endpoint::new(sender_sock, 7).unwrap();
    // 2 MiB exceeds Linux's ~212 KiB AF_UNIX socket buffer by ~10x.
    let payload = "x".repeat(2 * 1024 * 1024);
    let expected = payload.clone();
    let reader = thread::spawn(move || {
        let mut received = Vec::new();
        let mut buf = [0u8; 16 * 1024];
        loop {
            match reader_sock.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    received.extend_from_slice(&buf[..n]);
                    thread::sleep(Duration::from_millis(2));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => panic!("throttled reader failed: {e}"),
            }
        }
        received
    });
    sender.send(Event::Error(payload)).unwrap();
    drop(sender);
    let raw = reader.join().unwrap();
    assert!(raw.len() > 4);
    let len = u32::from_be_bytes(raw[..4].try_into().unwrap()) as usize;
    assert_eq!(raw.len(), len + 4);
    let packet: Packet<Event> = serde_json::from_slice(&raw[4..]).unwrap();
    assert_eq!(packet.generation, 7);
    match packet.body {
        Event::Error(text) => assert_eq!(text, expected),
        _ => panic!("expected Event::Error"),
    }
}

#[test]
fn cancel_wakes_idle_poll_supervisor_promptly() {
    let process = launch("human_child", live_task(), Duration::from_secs(60));
    let child = pid(&process);
    until(|| process.snapshot().update.is_some());
    // Allow supervisor to settle into idle poll(-1) waiting on human input.
    thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    process.cancel();
    until(|| process.is_stopped());
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(500),
        "idle cancel took {elapsed:?}; expected immediate eventfd wakeup"
    );
    assert_reaped(child);
    process.join().unwrap();
}

#[test]
fn abrupt_disconnect_and_early_exit_wake_supervisor_promptly() {
    // 1. Early exit before connecting must wake accept() immediately via pidfd.
    let start = Instant::now();
    let process = launch(
        "exit_before_connect_child",
        live_task(),
        Duration::from_secs(30),
    );
    let child = pid(&process);
    until(|| process.is_stopped());
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "early exit took {:?}",
        start.elapsed()
    );
    assert!(
        process
            .snapshot()
            .failure
            .unwrap()
            .contains("exited before connecting")
    );
    assert_reaped(child);

    // 2. Abrupt disconnect after connecting must wake poll() immediately via POLLHUP/POLLIN.
    let start = Instant::now();
    let process = launch("disconnected_child", live_task(), Duration::from_secs(30));
    let child = pid(&process);
    until(|| process.is_stopped());
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "abrupt disconnect took {:?}",
        start.elapsed()
    );
    assert!(
        process
            .snapshot()
            .failure
            .unwrap()
            .contains("disconnected unexpectedly")
    );
    assert_reaped(child);
}

#[test]
fn definitions_payload_standard_and_custom_round_trip() {
    let turn = DefinitionsPayload::turn_scenarios();
    let turn_wire = serde_json::to_vec(&turn).unwrap();
    if standard_definitions_binding() {
        assert!(
            turn_wire.len() < 64,
            "standard turn definitions payload should be slim, got {} bytes",
            turn_wire.len()
        );
    }
    let decoded_turn: DefinitionsPayload = serde_json::from_slice(&turn_wire).unwrap();
    assert_eq!(
        decoded_turn.resolve().as_ref(),
        cached_turn_scenario_definitions()
    );

    let damage = DefinitionsPayload::damage_boundary();
    let damage_wire = serde_json::to_vec(&damage).unwrap();
    if standard_definitions_binding() {
        assert!(
            damage_wire.len() < 64,
            "standard damage definitions payload should be slim, got {} bytes",
            damage_wire.len()
        );
    }
    let decoded_damage: DefinitionsPayload = serde_json::from_slice(&damage_wire).unwrap();
    assert_eq!(
        decoded_damage.resolve().as_ref(),
        cached_damage_scenario_definitions()
    );

    let custom = DefinitionsPayload::Custom(Box::new(definitions()));
    let custom_wire = serde_json::to_vec(&custom).unwrap();
    let decoded_custom: DefinitionsPayload = serde_json::from_slice(&custom_wire).unwrap();
    assert!(decoded_custom.standard().is_none());
    assert_eq!(decoded_custom.resolve().as_ref(), &definitions());
}

#[test]
fn snapshot_if_newer_skips_unchanged_sequence() {
    let process = launch("human_child", live_task(), Duration::from_secs(5));
    until(|| process.snapshot().update.is_some());
    let first = process.snapshot();
    assert!(process.snapshot_if_newer(first.sequence).is_none());
    assert!(process.snapshot_if_newer(first.sequence - 1).is_some());
    process.cancel();
    let cancelled = process
        .snapshot_if_newer(first.sequence)
        .expect("cancel must advance mailbox sequence");
    assert!(cancelled.cancelled);
    assert!(process.snapshot_if_newer(cancelled.sequence).is_none());
    process.join().unwrap();
}

#[test]
fn filter_catalog_for_decks_matches_full_catalog_validation_parity() {
    use mtg_cards::{Card, Catalog, Deck, Implementation};
    use std::collections::BTreeMap;

    let valid_card = |id: &str, limit: Option<u32>| Card {
        oracle_id: Some(id.into()),
        legacy_legal: Some(true),
        copy_limit: limit,
        implementation: Implementation::Validated,
    };
    let mut full = Catalog {
        cards: BTreeMap::from([
            ("Forest".into(), valid_card("id-forest", None)),
            ("Grizzly Bears".into(), valid_card("id-bears", Some(4))),
            ("Bears Alias".into(), valid_card("id-bears", Some(4))),
            (
                "Illegal Card".into(),
                Card {
                    legacy_legal: Some(false),
                    ..valid_card("id-illegal", Some(4))
                },
            ),
            (
                "Unverified Card".into(),
                Card {
                    legacy_legal: None,
                    ..valid_card("id-unverified", Some(4))
                },
            ),
            (
                "Unsupported Card".into(),
                Card {
                    implementation: Implementation::Unsupported,
                    ..valid_card("id-unsupported", Some(4))
                },
            ),
            (
                "Bad Oracle Id".into(),
                Card {
                    oracle_id: Some(" ".into()),
                    ..valid_card("id-bad", Some(4))
                },
            ),
        ]),
    };
    for i in 0..500 {
        full.cards.insert(
            format!("Unrelated Card {i}"),
            Card {
                oracle_id: Some(format!("id-extra-{i}")),
                legacy_legal: Some(false),
                copy_limit: Some(4),
                implementation: Implementation::Unsupported,
            },
        );
    }

    let deck_cases = [
        Deck::parse("56 Forest\n4 Grizzly Bears\n").unwrap(),
        Deck::parse("56 Forest\n3 Grizzly Bears\nSB: 2 Bears Alias\n").unwrap(),
        Deck::parse("56 Forest\n4 Unknown Card\n").unwrap(),
        Deck::parse("56 Forest\n4 Illegal Card\n").unwrap(),
        Deck::parse("56 Forest\n4 Unverified Card\n").unwrap(),
        Deck::parse("56 Forest\n4 Unsupported Card\n").unwrap(),
        Deck::parse("56 Forest\n4 Bad Oracle Id\n").unwrap(),
    ];
    let baseline = Deck::parse("60 Forest\n").unwrap();
    for deck in deck_cases {
        let pair = [deck.clone(), baseline.clone()];
        let filtered = filter_catalog_for_decks(full.clone(), &pair);
        assert!(filtered.cards.len() <= 3);
        assert_eq!(
            deck.validate_for_play(&filtered),
            deck.validate_for_play(&full),
            "validation parity mismatch for deck {deck:?}"
        );
    }
}

#[test]
fn oversized_packet_header_is_rejected_without_allocation() {
    let (mut peer, socket) = UnixStream::pair().unwrap();
    let mut endpoint = Endpoint::new(socket, 1).unwrap();
    let oversized = (MAX_PACKET as u32) + 1;
    peer.write_all(&oversized.to_be_bytes()).unwrap();
    endpoint.pump().unwrap();
    match endpoint.take::<Event>() {
        Err(err) => assert!(err.contains("exceeds limit"), "{err}"),
        Ok(_) => panic!("expected oversized packet header rejection"),
    }
}

#[test]
#[ignore = "child-only fixture; reexecuted by supervisor tests"]
fn throttled_blast_child() {
    let mut endpoint = connect();
    endpoint.receive(true).unwrap();
    // Send a 4 MiB error event while supervisor might cancel mid-stream.
    let _ = endpoint.send(Event::Error("z".repeat(4 * 1024 * 1024)));
    forever();
}

#[test]
fn cancel_interrupts_large_stream_without_hanging_or_leaking_child() {
    let process = launch(
        "throttled_blast_child",
        live_task(),
        Duration::from_secs(30),
    );
    let child = pid(&process);
    // Cancel immediately while child is streaming a large multi-MiB packet.
    process.cancel();
    let start = Instant::now();
    until(|| process.is_stopped());
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "cancel mid-stream took {:?}",
        start.elapsed()
    );
    assert_reaped(child);
    process.join().unwrap();
}
