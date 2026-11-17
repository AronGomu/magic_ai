//! Separate executable: global application shutdown cannot affect other tests.
use mtg_core::Player;
use mtg_desktop::{
    live::{State, Worker},
    worker_process::ShutdownGuard,
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
#[test]
fn closing_application_reaps_live_child_after_view_drop() {
    let guard = ShutdownGuard;
    let config = serde_json::from_str(include_str!(
        "../../../fixtures/matches/forest-creatures.json"
    ))
    .unwrap();
    let worker = Worker::development(config, Player::One, || {});
    let deadline = Instant::now() + Duration::from_secs(10);
    while worker.snapshot().state == State::Starting {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(worker.snapshot().state, State::Running);
    let child = worker.child_process_id().unwrap();
    assert!(PathBuf::from(format!("/proc/{child}")).exists());
    drop(worker); // Nonblocking view destructor.
    drop(guard); // Application event loop has exited: terminate/reap/clean here.
    assert!(
        !PathBuf::from(format!("/proc/{child}")).exists(),
        "live child survived app shutdown"
    );
}
