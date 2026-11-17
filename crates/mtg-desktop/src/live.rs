//! A cancellable worker owns the borrowed engine/session. UI snapshots are owned,
//! coalesced to the latest frame and contain no opponent data without inspection.
use mtg_core::Player;
use mtg_runner::{
    matches::{self, Config},
    session::{Control, Frame, Prompt, Query, Response, Session, Status},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Starting,
    Running,
    Finished,
    Cancelled,
    Failed,
}
#[derive(Debug, Clone)]
pub struct Update {
    /// Transport sequence, separate from the canonical session revision.
    pub sequence: u64,
    pub acknowledged: u64,
    pub state: State,
    pub frame: Option<Frame>,
    pub inspection: Option<Frame>,
    pub query: Option<Prompt>,
    pub error: Option<String>,
    pub saved: Option<PathBuf>,
}
#[derive(Debug)]
pub enum Command {
    Back,
    Submit { revision: u64, response: Response },
    Query { revision: u64, query: Query },
    Inspect(bool),
    Save(PathBuf),
}
// Retain only weak job identities: a cancelled, unresponsive worker blocks new
// live work until it exits. Dropping a UI must not permit unbounded orphan threads.
static JOBS: Mutex<Vec<Weak<Job>>> = Mutex::new(Vec::new());
struct Job {
    cancelled: AtomicBool,
    done: AtomicBool,
    quarantined: AtomicBool,
}
struct Completion(Arc<Job>);
impl Drop for Completion {
    fn drop(&mut self) {
        self.0.done.store(true, Ordering::Release);
    }
}
pub struct Worker {
    commands: SyncSender<(u64, Command)>,
    serial: AtomicU64,
    latest: Arc<Mutex<Update>>,
    job: Arc<Job>,
    cancelled_at: Mutex<Option<Instant>>,
    handle: Option<JoinHandle<()>>,
}
impl Worker {
    /// Explicit fixture mode. Production deck admission must use a catalog before
    /// constructing a real-play worker; this entry point does not certify decks.
    pub fn development(
        config: Config,
        human: Player,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self::start(config, None, human, wake)
    }
    pub fn prepared(
        prepared: crate::selection::Prepared,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let (config, catalog, human) = prepared.into_parts();
        Self::start(config, catalog, human, wake)
    }
    fn start(
        config: Config,
        catalog: Option<mtg_cards::Catalog>,
        human: Player,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self::spawn(wake, move |rx, shared, stop, wake| {
            run(config, catalog, human, rx, shared, stop, wake)
        })
    }
    fn spawn(
        wake: impl Fn() + Send + Sync + 'static,
        task: impl FnOnce(
            Receiver<(u64, Command)>,
            &Mutex<Update>,
            &AtomicBool,
            &dyn Fn(),
        ) -> Result<(), String>
        + Send
        + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::sync_channel(8);
        let latest = Arc::new(Mutex::new(Update {
            sequence: 0,
            acknowledged: 0,
            state: State::Starting,
            frame: None,
            inspection: None,
            query: None,
            error: None,
            saved: None,
        }));
        let job = Arc::new(Job {
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(false),
            quarantined: AtomicBool::new(false),
        });
        let mut jobs = JOBS.lock().unwrap_or_else(|p| p.into_inner());
        jobs.retain(|job| {
            job.upgrade()
                .is_some_and(|j| !j.done.load(Ordering::Acquire))
        });
        let blocked = jobs
            .iter()
            .filter_map(Weak::upgrade)
            .any(|j| j.quarantined.load(Ordering::Acquire));
        if blocked {
            let mut update = latest.lock().unwrap_or_else(|p| p.into_inner());
            update.sequence += 1;
            update.state = State::Failed;
            update.error = Some(
                "Previous session is still stopping. Retry after it exits, or restart the client."
                    .into(),
            );
            job.done.store(true, Ordering::Release);
        } else {
            jobs.push(Arc::downgrade(&job));
        }
        drop(jobs);
        let shared = latest.clone();
        let stop = job.clone();
        let handle = (!blocked).then(|| {
            thread::spawn(move || {
                let _completion = Completion(stop.clone());
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    task(rx, &shared, &stop.cancelled, &wake)
                }));
                let error = match result {
                    Ok(Ok(())) => None,
                    Ok(Err(e)) => Some(e),
                    Err(_) => Some("Live session worker stopped unexpectedly".into()),
                };
                if let Some(error) = error {
                    let mut update = shared.lock().unwrap_or_else(|p| p.into_inner());
                    if stop.cancelled.load(Ordering::Acquire) {
                        return;
                    }
                    update.sequence += 1;
                    update.state = State::Failed;
                    update.error = Some(error);
                    update.query = None;
                    update.inspection = None;
                    drop(update);
                    wake();
                }
            })
        });
        Self {
            commands: tx,
            serial: AtomicU64::new(1),
            latest,
            job,
            cancelled_at: Mutex::new(None),
            handle,
        }
    }
    pub fn snapshot(&self) -> Update {
        self.latest
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
    /// Never blocks the UI. Callers allow only one outstanding decision/query.
    pub fn send(&self, command: Command) -> Result<u64, String> {
        if self.job.cancelled.load(Ordering::Acquire) {
            return Err("Session is cancelled".into());
        }
        let serial = self.serial.fetch_add(1, Ordering::Relaxed);
        self.commands
            .try_send((serial, command))
            .map_err(|e| format!("Cannot send session command: {e}"))?;
        Ok(serial)
    }
    /// Cooperative stop between engine steps; never invents a concession/draw.
    pub fn cancel(&self) {
        let mut at = self.cancelled_at.lock().unwrap_or_else(|p| p.into_inner());
        at.get_or_insert_with(Instant::now);
        let mut update = self.latest.lock().unwrap_or_else(|p| p.into_inner());
        self.job.cancelled.store(true, Ordering::Release);
        update.sequence += 1;
        update.state = State::Cancelled;
        update.frame = None;
        update.query = None;
        update.inspection = None;
        update.error = None;
    }
    /// UI navigation is bounded even if an engine step never returns. The job
    /// stays quarantined and prevents replacement work until it actually exits.
    pub fn can_leave(&self) -> bool {
        if self.is_stopped() {
            return true;
        }
        let expired = self
            .cancelled_at
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_some_and(|at| at.elapsed() >= Duration::from_millis(250));
        if expired {
            self.job.quarantined.store(true, Ordering::Release);
        }
        expired
    }
    pub fn is_stopped(&self) -> bool {
        self.handle.as_ref().is_none_or(JoinHandle::is_finished)
    }
    /// For tests/shutdown outside the UI thread. Drop itself never joins.
    pub fn join(mut self) -> Result<(), String> {
        self.cancel();
        match self.handle.take() {
            Some(handle) => handle.join().map_err(|_| "Live worker panicked".into()),
            None => Ok(()),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
        if !self.is_stopped() {
            self.job.quarantined.store(true, Ordering::Release);
        }
    }
}

fn run(
    config: Config,
    catalog: Option<mtg_cards::Catalog>,
    human: Player,
    commands: Receiver<(u64, Command)>,
    latest: &Mutex<Update>,
    cancelled: &AtomicBool,
    wake: &dyn Fn(),
) -> Result<(), String> {
    let definitions = mtg_cards::turn_scenario_definitions();
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session = match catalog {
        Some(catalog) => Session::new(config, &catalog, &definitions, controls)?,
        None => Session::development(config, &definitions, controls)?,
    };
    let mut inspect = false;
    let mut query = None;
    let mut error = None;
    let mut saved = None;
    let mut acknowledged = 0;
    loop {
        if cancelled.load(Ordering::Acquire) {
            return Ok(());
        }
        let status = session.status();
        let stopped = cancelled.load(Ordering::Acquire);
        let state = if stopped {
            State::Cancelled
        } else {
            match status {
                Status::Finished(_) => State::Finished,
                Status::Failed(_) => State::Failed,
                _ => State::Running,
            }
        };
        // Build actor views outside the mailbox lock so UI polling never waits
        // for engine prompt generation or private inspection work.
        let frame = Some(session.observe(human)?);
        let inspection = if inspect && !stopped {
            Some(session.observe(human.opponent())?)
        } else {
            None
        };
        {
            let mut update = latest.lock().unwrap_or_else(|p| p.into_inner());
            // Cancellation wins over late observations, choices and export acks.
            if cancelled.load(Ordering::Acquire) {
                return Ok(());
            }
            *update = Update {
                sequence: update.sequence + 1,
                acknowledged,
                state,
                frame,
                inspection,
                query: if stopped { None } else { query.clone() },
                error: error.clone(),
                saved: saved.clone(),
            };
        }
        wake();
        if stopped {
            return Ok(());
        }
        let waiting = matches!(
            status,
            Status::Finished(_)
                | Status::Failed(_)
                | Status::Decision {
                    control: Control::Human,
                    ..
                }
        );
        let command = if waiting {
            loop {
                if cancelled.load(Ordering::Acquire) {
                    break None;
                }
                match commands.recv_timeout(Duration::from_millis(20)) {
                    Ok(command) => break Some(command),
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
                }
            }
        } else {
            match commands.try_recv() {
                Ok(command) => Some(command),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        };
        if cancelled.load(Ordering::Acquire) {
            continue;
        }
        if let Some((serial, command)) = command {
            acknowledged = serial;
            error = None;
            let result = match command {
                Command::Back => {
                    query = None;
                    Ok(())
                }
                Command::Submit { revision, response } => {
                    session.submit(revision, human, response).map(|()| {
                        query = None;
                    })
                }
                Command::Query {
                    revision,
                    query: request,
                } => session.query(revision, human, request).map(|p| {
                    query = Some(p);
                }),
                Command::Inspect(enabled) => {
                    inspect = enabled;
                    Ok(())
                }
                Command::Save(path) => match session.recording() {
                    Some(recording) => matches::verify(recording, &definitions)
                        .and_then(|()| save_new(&path, recording, cancelled))
                        .map(|()| {
                            saved = Some(path);
                        }),
                    None => Err("Only a completed, verified match can be saved".into()),
                },
            };
            if let Err(e) = result {
                error = Some(e);
            }
        } else {
            query = None;
            if let Err(e) = session.advance() {
                error = Some(e);
            }
        }
    }
}

fn save_new(
    path: &Path,
    recording: &matches::MatchRecording,
    cancelled: &AtomicBool,
) -> Result<(), String> {
    write_new(path, cancelled, |writer| {
        serde_json::to_writer(writer, recording).map_err(|e| e.to_string())
    })
}

struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

struct CancellableWriter<'a, W> {
    inner: W,
    cancelled: &'a AtomicBool,
}
impl<W: std::io::Write> std::io::Write for CancellableWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.cancelled.load(Ordering::Acquire) {
            return Err(std::io::Error::other("Save cancelled"));
        }
        self.inner.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn write_new(
    path: &Path,
    cancelled: &AtomicBool,
    write: impl FnOnce(&mut dyn std::io::Write) -> Result<(), String>,
) -> Result<(), String> {
    use std::io::Write;
    if cancelled.load(Ordering::Acquire) {
        return Err("Save cancelled".into());
    }
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or("Choose a recording filename")?
        .to_string_lossy();
    let (temp, file) = loop {
        let temp = parent.join(format!(
            ".{name}.{}-{}.tmp",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => break (temp, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Cannot create recording: {e}")),
        }
    };
    let _temp = Temporary(temp.clone());
    (|| {
        let mut writer = CancellableWriter {
            inner: std::io::BufWriter::new(file),
            cancelled,
        };
        write(&mut writer)?;
        writer.flush().map_err(|e| e.to_string())?;
        writer
            .inner
            .get_ref()
            .sync_all()
            .map_err(|e| e.to_string())?;
        if cancelled.load(Ordering::Acquire) {
            return Err("Save cancelled".into());
        }
        // Atomic publication without replacing any existing user file.
        std::fs::hard_link(&temp, path).map_err(|e| format!("Cannot publish recording: {e}"))?;
        Ok(())
    })()
}

#[cfg(test)]
mod interruption_tests {
    use super::*;

    #[test]
    fn stuck_computation_is_quarantined_and_late_failure_cannot_restore_input() {
        let (entered, ready) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let worker = Worker::spawn(
            || {},
            move |_, _, _, _| {
                entered.send(()).unwrap();
                blocked.recv().unwrap(); // Model a non-cooperative engine/verification step.
                Err("late engine failure".into())
            },
        );
        ready.recv_timeout(Duration::from_secs(5)).unwrap();
        let start = Instant::now();
        worker.cancel();
        assert!(start.elapsed() < Duration::from_millis(100));
        assert_eq!(worker.snapshot().state, State::Cancelled);
        assert!(worker.snapshot().frame.is_none());
        assert!(worker.send(Command::Inspect(true)).is_err());
        thread::sleep(Duration::from_millis(260));
        assert!(worker.can_leave());
        assert!(!worker.is_stopped());
        let refused = Worker::spawn(|| {}, |_, _, _, _| panic!("must not start"));
        assert_eq!(refused.snapshot().state, State::Failed);
        assert!(refused.is_stopped());
        drop(refused);
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !worker.is_stopped() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
        let update = worker.snapshot();
        assert_eq!(update.state, State::Cancelled);
        assert!(update.error.is_none());
        assert!(update.query.is_none());
        assert!(update.inspection.is_none());
        worker.join().unwrap();
        let recovered = Worker::spawn(|| {}, |_, _, _, _| Ok(()));
        assert_ne!(recovered.snapshot().state, State::Failed);
        recovered.join().unwrap();

        let dir =
            std::env::temp_dir().join(format!("magic-u02-blocked-export-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("cancelled.json");
        let output = path.clone();
        let (entered, ready) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let worker = Worker::spawn(
            || {},
            move |_, _, stop, _| {
                write_new(&output, stop, |writer| {
                    writer.write_all(b"partial").map_err(|e| e.to_string())?;
                    entered.send(()).unwrap();
                    blocked.recv().unwrap();
                    writer.write_all(b"late output").map_err(|e| e.to_string())
                })
            },
        );
        ready.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.cancel();
        assert_eq!(worker.snapshot().state, State::Cancelled);
        assert!(!path.exists());
        release.send(()).unwrap();
        worker.join().unwrap();
        assert!(!path.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir_all(dir).unwrap();

        let (entered, ready) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let closing = Worker::spawn(
            || {},
            move |_, _, _, _| {
                entered.send(()).unwrap();
                blocked.recv().unwrap();
                Ok(())
            },
        );
        ready.recv_timeout(Duration::from_secs(5)).unwrap();
        let job = closing.job.clone();
        let start = Instant::now();
        drop(closing); // Window closure must not join stuck work.
        assert!(start.elapsed() < Duration::from_millis(100));
        assert!(job.cancelled.load(Ordering::Acquire));
        assert!(job.quarantined.load(Ordering::Acquire));
        let refused = Worker::spawn(|| {}, |_, _, _, _| panic!("must not start"));
        assert_eq!(refused.snapshot().state, State::Failed);
        drop(refused);
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !job.done.load(Ordering::Acquire) {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn interrupted_export_cleans_temporary_file_and_normal_export_still_works() {
        let dir = std::env::temp_dir().join(format!("magic-u02-export-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("match.json");
        let cancelled = AtomicBool::new(false);
        let result = write_new(&path, &cancelled, |writer| {
            writer.write_all(b"partial").unwrap();
            cancelled.store(true, Ordering::Release);
            writer
                .write_all(b"must not publish")
                .map_err(|e| e.to_string())
        });
        assert!(result.is_err());
        assert!(!path.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        cancelled.store(false, Ordering::Release);
        write_new(&path, &cancelled, |w| {
            w.write_all(b"complete").map_err(|e| e.to_string())
        })
        .unwrap();
        assert!(write_new(&path, &cancelled, |_| Ok(())).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"complete");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let panic_path = dir.join("unpublished-panic.json");
        assert!(
            std::panic::catch_unwind(|| {
                let _ = write_new(&panic_path, &cancelled, |w| {
                    w.write_all(b"partial before unwind").unwrap();
                    panic!("injected export failure");
                });
            })
            .is_err()
        );
        assert!(!panic_path.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
