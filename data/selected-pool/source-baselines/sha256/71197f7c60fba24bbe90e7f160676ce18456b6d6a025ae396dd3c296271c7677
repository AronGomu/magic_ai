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
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::Duration,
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
pub struct Worker {
    commands: SyncSender<(u64, Command)>,
    serial: AtomicU64,
    latest: Arc<Mutex<Update>>,
    cancelled: Arc<AtomicBool>,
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
        let cancelled = Arc::new(AtomicBool::new(false));
        let shared = latest.clone();
        let stop = cancelled.clone();
        let handle = thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run(config, catalog, human, rx, &shared, &stop, &wake)
            }));
            let error = match result {
                Ok(Ok(())) => None,
                Ok(Err(e)) => Some(e),
                Err(_) => Some("Live session worker stopped unexpectedly".into()),
            };
            if let Some(error) = error {
                let mut update = shared.lock().unwrap_or_else(|p| p.into_inner());
                update.sequence += 1;
                update.state = State::Failed;
                update.error = Some(error);
                update.query = None;
                update.inspection = None;
                drop(update);
                wake();
            }
        });
        Self {
            commands: tx,
            serial: AtomicU64::new(1),
            latest,
            cancelled,
            handle: Some(handle),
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
        if self.cancelled.load(Ordering::Acquire) {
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
        self.cancelled.store(true, Ordering::Release);
    }
    pub fn is_stopped(&self) -> bool {
        self.handle.as_ref().is_none_or(JoinHandle::is_finished)
    }
    /// For tests/shutdown outside the UI thread. Drop itself never joins.
    pub fn join(mut self) -> Result<(), String> {
        self.cancel();
        self.handle
            .take()
            .unwrap()
            .join()
            .map_err(|_| "Live worker panicked".into())
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn run(
    config: Config,
    catalog: Option<mtg_cards::Catalog>,
    human: Player,
    commands: Receiver<(u64, Command)>,
    latest: &Mutex<Update>,
    cancelled: &AtomicBool,
    wake: &impl Fn(),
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
    use std::io::Write;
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
    let result = (|| {
        let mut writer = std::io::BufWriter::new(file);
        serde_json::to_writer(&mut writer, recording).map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())?;
        writer.get_ref().sync_all().map_err(|e| e.to_string())?;
        if cancelled.load(Ordering::Acquire) {
            return Err("Save cancelled".into());
        }
        // Atomic publication without replacing any existing user file.
        std::fs::hard_link(&temp, path).map_err(|e| format!("Cannot publish recording: {e}"))?;
        Ok(())
    })();
    let _ = std::fs::remove_file(&temp);
    result
}
