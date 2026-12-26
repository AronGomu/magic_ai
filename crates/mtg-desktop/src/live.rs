//! Live Session runs only in a killable headless child. UI handles own snapshots;
//! transport generations never replace canonical Session revisions.
use crate::worker_process::{
    DefinitionsPayload, Endpoint, Event, LiveSnapshot, Process, Request, SessionStart, Task,
    filter_catalog_for_decks,
};
use mtg_core::{
    Player,
    game::{Action, Definitions, ManaUse},
};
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
/// Echo only an accepted funding query, so an invalid edit leaves the
/// previous draft and its matching projection available to the form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentDraft {
    pub action: Box<Action>,
    pub abilities: Vec<ManaUse>,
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
    pub payment_draft: Option<PaymentDraft>,
    pub error: Option<String>,
    pub saved: Option<PathBuf>,
    /// Exact bytes of the last successfully published export.
    pub saved_sha256: Option<[u8; 32]>,
}
/// A submitted partition belongs only to its actor until both submissions
/// have committed. For a bot decision the human sees no prompt, so fail
/// closed between games until we see a starter prompt or the next game.
pub(crate) fn sealed(frame: &Frame) -> bool {
    frame.game.is_none()
        && !matches!(frame.status, Status::Finished(_))
        && (matches!(
            frame.prompt,
            Some(Prompt::Match(
                mtg_policy::match_play::Prompt::Sideboard { .. }
            ))
        ) || (frame.match_view.completed_games > 0 && frame.prompt.is_none()))
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Command {
    Back,
    EditPayment { revision: u64 },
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
        let catalog = catalog.map(|catalog| filter_catalog_for_decks(catalog, &config.setup.decks));
        let process = Process::start(
            Task::Live(Box::new(SessionStart {
                config,
                catalog,
                human,
                definitions: DefinitionsPayload::turn_scenarios(),
            })),
            wake,
        );
        Self {
            process,
            serial: AtomicU64::new(1),
            cancelled_at: Mutex::new(None),
        }
    }
    fn materialize(snapshot: LiveSnapshot) -> Update {
        let mut update = snapshot.update.unwrap_or(Update {
            sequence: 0,
            acknowledged: 0,
            state: State::Starting,
            frame: None,
            inspection: None,
            query: None,
            payment_draft: None,
            error: None,
            saved: None,
            saved_sha256: None,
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
            update.payment_draft = None;
            update.error = snapshot.failure;
        }
        update
    }
    pub fn snapshot(&self) -> Update {
        Self::materialize(self.process.snapshot())
    }
    pub fn snapshot_if_newer(&self, last_sequence: u64) -> Option<Update> {
        self.process
            .snapshot_if_newer(last_sequence)
            .map(Self::materialize)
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
    definitions: &Definitions,
    endpoint: &mut Endpoint,
) -> Result<(), String> {
    let mut controls = [Control::Bot; 2];
    controls[human.index()] = Control::Human;
    let mut session = match catalog {
        Some(catalog) => Session::new(config, &catalog, definitions, controls)?,
        None => Session::development(config, definitions, controls)?,
    };
    let (mut inspect, mut query, mut error, mut saved) = (false, None, None, None);
    let mut saved_sha256 = None;
    let mut payment_draft = None;
    let mut payment_origin: Option<(u64, Option<Prompt>)> = None;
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
        let frame = session.observe_for_payment(human, true)?;
        // Do not put an opponent's proposal into the parent mailbox.
        let inspection = if inspect && !sealed(&frame) {
            Some(session.observe(human.opponent())?)
        } else {
            None
        };
        endpoint.send(Event::Live {
            waiting,
            update: Box::new(Update {
                sequence,
                acknowledged,
                state,
                frame: Some(frame),
                inspection,
                query: query.clone(),
                payment_draft: payment_draft.clone(),
                error: error.clone(),
                saved: saved.clone(),
                saved_sha256,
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
                            payment_draft = None;
                            payment_origin = None;
                            Ok(())
                        }
                        Command::EditPayment { revision } => match &payment_origin {
                            Some((origin_revision, _)) if *origin_revision == revision => {
                                query = payment_origin.take().and_then(|(_, prompt)| prompt);
                                payment_draft = None;
                                Ok(())
                            }
                            Some(_) => Err("stale session revision; refresh the decision".into()),
                            None => Err("no payment draft to edit".into()),
                        },
                        Command::Submit { revision, response } => {
                            session.submit(revision, human, response).map(|()| {
                                query = None;
                                payment_draft = None;
                                payment_origin = None;
                            })
                        }
                        Command::Query {
                            revision,
                            query: request,
                        } => {
                            let draft = match &request {
                                Query::ManaPayment { action, abilities } => Some(PaymentDraft {
                                    action: action.clone(),
                                    abilities: abilities.clone(),
                                }),
                                _ => None,
                            };
                            session
                                .query_for_payment(revision, human, request, true)
                                .map(|prompt| {
                                    if draft.is_none() {
                                        payment_origin = None;
                                    } else if payment_draft.is_none() {
                                        payment_origin = Some((revision, query.take()));
                                    }
                                    query = Some(prompt);
                                    payment_draft = draft;
                                })
                        }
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
                        Some(recording) => matches::verify(recording, definitions)
                            .and_then(|()| publish(&temporary, &destination, recording))
                            .map(|digest| {
                                saved = Some(destination);
                                saved_sha256 = Some(digest);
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
            payment_draft = None;
            payment_origin = None;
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
) -> Result<[u8; 32], String> {
    use sha2::{Digest, Sha256};
    use std::io::{Seek, Write};
    let file = std::fs::OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(temporary)
        .map_err(|e| format!("Cannot create staged recording: {e}"))?;
    let mut writer = std::io::BufWriter::new(file);
    serde_json::to_writer(&mut writer, recording).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())?;
    writer.get_ref().sync_all().map_err(|e| e.to_string())?;
    // Hash this same open file before publication. A later path replacement
    // must not quietly substitute a different valid replay in local history.
    let reader = writer.get_mut();
    reader.rewind().map_err(|e| e.to_string())?;
    let mut digest = Sha256::new();
    std::io::copy(reader, &mut digest).map_err(|e| e.to_string())?;
    // Only a fully serialized, verified recording is linked. Never overwrite;
    // supervisor cleanup removes the staging link, never this destination.
    std::fs::hard_link(temporary, destination)
        .map_err(|e| format!("Cannot publish recording: {e}"))?;
    Ok(digest.finalize().into())
}
