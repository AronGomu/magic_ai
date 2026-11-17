//! Live Session runs only in a killable headless child. UI handles own snapshots;
//! transport generations never replace canonical Session revisions.
use crate::worker_process::{Endpoint, Event, Process, Request, SessionStart, Task};
use mtg_core::{Player, game::Definitions};
use mtg_runner::{
    matches::{self, Config},
    session::{Control, Frame, Prompt, Query, Response, Session, Status},
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Starting,
    Running,
    Finished,
    Cancelled,
    Failed,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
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
#[derive(Debug, Serialize, Deserialize)]
pub enum Command {
    Back,
    Submit { revision: u64, response: Response },
    Query { revision: u64, query: Query },
    Inspect(bool),
    Save(PathBuf),
}
pub struct Worker {
    process: Process,
    serial: AtomicU64,
    cancelled_at: Mutex<Option<Instant>>,
}
impl Worker {
    /// Explicit fixture mode; never promotes catalogue/card qualification.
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
        let process = Process::start(
            Task::Live(Box::new(SessionStart {
                config,
                catalog,
                human,
                definitions: mtg_cards::turn_scenario_definitions(),
            })),
            wake,
        );
        Self {
            process,
            serial: AtomicU64::new(1),
            cancelled_at: Mutex::new(None),
        }
    }
    pub fn snapshot(&self) -> Update {
        let snapshot = self.process.snapshot();
        let mut update = snapshot.update.unwrap_or(Update {
            sequence: 0,
            acknowledged: 0,
            state: State::Starting,
            frame: None,
            inspection: None,
            query: None,
            error: None,
            saved: None,
        });
        update.sequence = snapshot.sequence;
        if snapshot.cancelled || snapshot.failure.is_some() {
            update.state = if snapshot.cancelled {
                State::Cancelled
            } else {
                State::Failed
            };
            update.frame = None;
            update.inspection = None;
            update.query = None;
            update.error = snapshot.failure;
        }
        update
    }
    /// Bounded in-memory command queue: never socket I/O on the UI thread.
    pub fn send(&self, command: Command) -> Result<u64, String> {
        let serial = self.serial.fetch_add(1, Ordering::Relaxed);
        self.process.send(Request::Live { serial, command })?;
        Ok(serial)
    }
    /// Invalidate UI input immediately; supervisor kills/reaps even stuck work.
    /// Cancellation is lifecycle state, never a Magic concession or draw.
    pub fn cancel(&self) {
        self.cancelled_at
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get_or_insert_with(Instant::now);
        self.process.cancel();
    }
    pub fn can_leave(&self) -> bool {
        self.is_stopped()
            || self
                .cancelled_at
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .is_some_and(|at| at.elapsed() >= Duration::from_millis(250))
    }
    /// Host diagnostics only; never a Session revision or game observation.
    pub fn child_process_id(&self) -> Option<u32> {
        self.process.child_id()
    }
    pub fn is_stopped(&self) -> bool {
        self.process.is_stopped()
    }
    /// Non-UI helper: waits only for the supervisor's termination/reaping/cleanup.
    pub fn join(self) -> Result<(), String> {
        self.process.join()
    }
}

pub(crate) fn child_session(
    config: Config,
    catalog: Option<mtg_cards::Catalog>,
    human: Player,
    definitions: Definitions,
    endpoint: &mut Endpoint,
) -> Result<(), String> {
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session = match catalog {
        Some(catalog) => Session::new(config, &catalog, &definitions, controls)?,
        None => Session::development(config, &definitions, controls)?,
    };
    let (mut inspect, mut query, mut error, mut saved) = (false, None, None, None);
    let (mut acknowledged, mut sequence) = (0, 0);
    loop {
        let status = session.status();
        let state = match status {
            Status::Finished(_) => State::Finished,
            Status::Failed(_) => State::Failed,
            _ => State::Running,
        };
        let waiting = matches!(
            status,
            Status::Finished(_)
                | Status::Failed(_)
                | Status::Decision {
                    control: Control::Human,
                    ..
                }
        );
        sequence += 1;
        endpoint.send(Event::Live {
            waiting,
            update: Box::new(Update {
                sequence,
                acknowledged,
                state,
                frame: Some(session.observe(human)?),
                inspection: if inspect {
                    Some(session.observe(human.opponent())?)
                } else {
                    None
                },
                query: query.clone(),
                error: error.clone(),
                saved: saved.clone(),
            }),
        })?;
        if let Some(request) = endpoint.receive(waiting)? {
            error = None;
            let result = match request {
                Request::Live { serial, command } => {
                    acknowledged = serial;
                    match command {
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
                        } => session.query(revision, human, request).map(|prompt| {
                            query = Some(prompt);
                        }),
                        Command::Inspect(enabled) => {
                            inspect = enabled;
                            Ok(())
                        }
                        Command::Save(_) => Err("Export requires supervisor-owned staging".into()),
                    }
                }
                Request::Export {
                    serial,
                    destination,
                    temporary,
                } => {
                    acknowledged = serial;
                    match session.recording() {
                        Some(recording) => matches::verify(recording, &definitions)
                            .and_then(|()| publish(&temporary, &destination, recording))
                            .map(|()| {
                                saved = Some(destination);
                            }),
                        None => Err("Only a completed, verified match can be saved".into()),
                    }
                }
                Request::Rejected {
                    serial,
                    error: reason,
                } => {
                    acknowledged = serial;
                    Err(reason)
                }
                Request::Start(_) => return Err("Duplicate session start".into()),
            };
            if let Err(reason) = result {
                error = Some(reason);
            }
        } else {
            query = None;
            if let Err(reason) = session.advance() {
                error = Some(reason);
            }
        }
    }
}
fn publish(
    temporary: &Path,
    destination: &Path,
    recording: &matches::MatchRecording,
) -> Result<(), String> {
    use std::io::Write;
    let file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(temporary)
        .map_err(|e| format!("Cannot create staged recording: {e}"))?;
    let mut writer = std::io::BufWriter::new(file);
    serde_json::to_writer(&mut writer, recording).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())?;
    writer.get_ref().sync_all().map_err(|e| e.to_string())?;
    // Only a fully serialized, verified recording is linked. Never overwrite;
    // supervisor cleanup removes the staging link, never this destination.
    std::fs::hard_link(temporary, destination).map_err(|e| format!("Cannot publish recording: {e}"))
}
