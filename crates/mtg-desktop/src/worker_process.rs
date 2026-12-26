//! Linux process boundary for desktop work. Only the child executes rules,
//! verifies replay, or writes exports. The supervisor polls nonblocking IPC.
use crate::{
    live::{Command, Update},
    replay::ReplayTransfer,
};
use mtg_core::{Player, game::Definitions};
use mtg_runner::matches::Config;
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    collections::VecDeque,
    io::{Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd, RawFd},
        unix::{
            fs::{DirBuilderExt, MetadataExt},
            net::{UnixListener, UnixStream},
        },
    },
    path::{Path, PathBuf},
    process::{Child, Command as Exec, Stdio},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub(crate) const PACKAGE_SOURCE: &str = match option_env!("MAGIC_DESKTOP_PACKAGE_SOURCE") {
    Some(source) => source,
    None => "local",
};

pub(crate) fn protocol_identity() -> &'static str {
    use sha2::{Digest, Sha256};
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        let mut hash = Sha256::new();
        for source in [
            include_str!("worker_process.rs"),
            include_str!("live.rs"),
            include_str!("replay.rs"),
            include_str!("../../mtg-runner/src/session.rs"),
            include_str!("../../mtg-runner/src/lib.rs"),
            include_str!("../../mtg-runner/src/funding.rs"),
            include_str!("../../mtg-runner/src/matches.rs"),
            include_str!("../../mtg-runner/src/seeded.rs"),
            include_str!("../../mtg-runner/src/recording.rs"),
            include_str!("../../mtg-cards/src/lib.rs"),
            include_str!("../../mtg-policy/src/lib.rs"),
            include_str!("../../mtg-policy/src/match_play.rs"),
            include_str!("../../mtg-policy/src/controlled.rs"),
            include_str!("../../mtg-policy/src/generalist.rs"),
            include_str!("../../mtg-policy/src/decisions.rs"),
            include_str!("../../mtg-policy/src/opening.rs"),
            include_str!("../../mtg-policy/src/rules.rs"),
        ] {
            hash.update((source.len() as u64).to_be_bytes());
            hash.update(source.as_bytes());
        }
        hash.update(mtg_replay::rules::engine_source_hash().as_bytes());
        hash.update(PACKAGE_SOURCE.as_bytes());
        format!("{:x}", hash.finalize())
    })
}

const VERSION: u32 = 1;
const MAX_PACKET: usize = 128 * 1024 * 1024;
const PUMP_BUDGET: usize = 1024 * 1024;
static NEXT: AtomicU64 = AtomicU64::new(1);

/// True when compiled as the production `mtg_desktop` crate rather than an
/// exact-source integration harness that shadows `mtg_cards::turn_scenario_definitions`.
fn standard_definitions_binding() -> bool {
    option_env!("CARGO_CRATE_NAME") == Some("mtg_desktop")
}

pub(crate) fn cached_turn_scenario_definitions() -> &'static Definitions {
    static DEFS: std::sync::OnceLock<Definitions> = std::sync::OnceLock::new();
    DEFS.get_or_init(mtg_cards::turn_scenario_definitions)
}

pub(crate) fn cached_damage_scenario_definitions() -> &'static Definitions {
    static DEFS: std::sync::OnceLock<Definitions> = std::sync::OnceLock::new();
    DEFS.get_or_init(mtg_cards::damage_scenario_definitions)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum StandardDefinitions {
    TurnScenarios,
    DamageBoundary,
}

#[derive(Serialize, Deserialize)]
pub(crate) enum DefinitionsPayload {
    TurnScenarios,
    DamageBoundary,
    Custom(Box<Definitions>),
}
impl DefinitionsPayload {
    pub(crate) fn turn_scenarios() -> Self {
        if standard_definitions_binding() {
            Self::TurnScenarios
        } else {
            Self::Custom(Box::new(cached_turn_scenario_definitions().clone()))
        }
    }
    pub(crate) fn damage_boundary() -> Self {
        if standard_definitions_binding() {
            Self::DamageBoundary
        } else {
            Self::Custom(Box::new(cached_damage_scenario_definitions().clone()))
        }
    }
    #[cfg(any(feature = "gui", test))]
    pub(crate) fn standard(&self) -> Option<StandardDefinitions> {
        match self {
            Self::TurnScenarios => Some(StandardDefinitions::TurnScenarios),
            Self::DamageBoundary => Some(StandardDefinitions::DamageBoundary),
            Self::Custom(_) => None,
        }
    }
    pub(crate) fn resolve(self) -> Cow<'static, Definitions> {
        match self {
            Self::TurnScenarios => Cow::Borrowed(cached_turn_scenario_definitions()),
            Self::DamageBoundary => Cow::Borrowed(cached_damage_scenario_definitions()),
            Self::Custom(definitions) => Cow::Owned(*definitions),
        }
    }
}

pub(crate) fn filter_catalog_for_decks(
    catalog: mtg_cards::Catalog,
    decks: &[mtg_cards::Deck; 2],
) -> mtg_cards::Catalog {
    let mtg_cards::Catalog { cards: source } = catalog;
    let mut cards = std::collections::BTreeMap::new();
    for deck in decks {
        for name in deck.main.keys().chain(deck.sideboard.keys()) {
            if !cards.contains_key(name)
                && let Some(card) = source.get(name)
            {
                cards.insert(name.clone(), card.clone());
            }
        }
    }
    mtg_cards::Catalog { cards }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct SessionStart {
    pub config: Config,
    pub catalog: Option<mtg_cards::Catalog>,
    pub human: Player,
    pub definitions: DefinitionsPayload,
}
#[derive(Serialize, Deserialize)]
pub(crate) enum Task {
    Live(Box<SessionStart>),
    Replay(PathBuf),
    IndexedReplay(PathBuf, [u8; 32]),
}
#[derive(Serialize, Deserialize)]
pub(crate) enum Request {
    Start(Task),
    Live {
        serial: u64,
        command: Command,
    },
    Export {
        serial: u64,
        destination: PathBuf,
        temporary: PathBuf,
    },
    Rejected {
        serial: u64,
        error: String,
    },
}
#[derive(Serialize, Deserialize)]
pub(crate) enum Event {
    Live { update: Box<Update>, waiting: bool },
    Replay(Box<ReplayTransfer>),
    Error(String),
}
#[derive(Serialize, Deserialize)]
struct Packet<T> {
    version: u32,
    generation: u64,
    build: String,
    body: T,
}

#[derive(Default, Clone, Copy)]
struct PumpStatus {
    write_budget_exhausted: bool,
    read_budget_exhausted: bool,
}
impl PumpStatus {
    fn has_more_now(self) -> bool {
        self.write_budget_exhausted || self.read_budget_exhausted
    }
}

fn poll_fds(fds: &mut [libc::pollfd], timeout_ms: libc::c_int) -> Result<usize, String> {
    // SAFETY: `fds` points to valid memory for `fds.len()` entries.
    let rc = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout_ms) };
    if rc >= 0 {
        return Ok(rc as usize);
    }
    let err = std::io::Error::last_os_error();
    if err.kind() == std::io::ErrorKind::Interrupted {
        return Ok(0);
    }
    Err(format!("Worker poll failed: {err}"))
}

fn poll_timeout_ms(deadline: Option<Instant>, cap: Option<Duration>) -> libc::c_int {
    let remaining = deadline.map(|d| d.saturating_duration_since(Instant::now()));
    let effective = match (remaining, cap) {
        (Some(r), Some(c)) => Some(r.min(c)),
        (Some(r), None) => Some(r),
        (None, Some(c)) => Some(c),
        (None, None) => None,
    };
    match effective {
        None => -1,
        Some(d) if d.is_zero() => 0,
        Some(d) => d
            .as_nanos()
            .div_ceil(1_000_000)
            .min(libc::c_int::MAX as u128) as libc::c_int,
    }
}

struct WakeFd {
    fd: OwnedFd,
}
impl WakeFd {
    #[cfg(target_os = "linux")]
    fn new() -> Option<Self> {
        // SAFETY: `eventfd` creates a new nonblocking cloexec fd or returns -1.
        let fd = unsafe { libc::eventfd(0, libc::EFD_NONBLOCK | libc::EFD_CLOEXEC) };
        if fd < 0 {
            None
        } else {
            // SAFETY: `fd` is a valid, freshly owned file descriptor returned by eventfd.
            Some(Self {
                fd: unsafe { OwnedFd::from_raw_fd(fd) },
            })
        }
    }
    #[cfg(not(target_os = "linux"))]
    fn new() -> Option<Self> {
        None
    }
    fn as_raw_fd(&self) -> RawFd {
        self.fd.as_raw_fd()
    }
    fn notify(&self) {
        let increment: u64 = 1;
        loop {
            // SAFETY: writing an 8-byte u64 to a valid eventfd.
            let rc = unsafe {
                libc::write(
                    self.fd.as_raw_fd(),
                    (&increment as *const u64).cast(),
                    std::mem::size_of::<u64>(),
                )
            };
            if rc >= 0 {
                return;
            }
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            // EAGAIN means the counter is already saturated and readable.
            return;
        }
    }
    fn drain(&self) {
        let mut value: u64 = 0;
        loop {
            // SAFETY: reading an 8-byte u64 from a valid nonblocking eventfd.
            let rc = unsafe {
                libc::read(
                    self.fd.as_raw_fd(),
                    (&mut value as *mut u64).cast(),
                    std::mem::size_of::<u64>(),
                )
            };
            if rc >= 0 {
                return;
            }
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return;
        }
    }
}

#[cfg(target_os = "linux")]
fn open_pidfd(pid: u32) -> Option<OwnedFd> {
    let pid = libc::pid_t::try_from(pid).ok()?;
    // SAFETY: `pidfd_open(pid, 0)` takes a pid and flags and returns an O_CLOEXEC fd or -1.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0 as libc::c_uint) as RawFd };
    if fd < 0 {
        None
    } else {
        // SAFETY: `fd` is a valid, freshly owned file descriptor returned by pidfd_open.
        Some(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

#[cfg(not(target_os = "linux"))]
fn open_pidfd(_pid: u32) -> Option<OwnedFd> {
    None
}

/// Framing is bounded; revision/actor legality remains exclusively in Session.
/// This generation rejects bytes from any other process incarnation.
pub(crate) struct Endpoint {
    socket: UnixStream,
    generation: u64,
    input: Vec<u8>,
    output: VecDeque<u8>,
    eof: bool,
}
impl Endpoint {
    fn new(socket: UnixStream, generation: u64) -> Result<Self, String> {
        socket.set_nonblocking(true).map_err(|e| e.to_string())?;
        Ok(Self {
            socket,
            generation,
            input: vec![],
            output: VecDeque::new(),
            eof: false,
        })
    }
    fn queue<T: Serialize>(&mut self, body: T) -> Result<(), String> {
        let bytes = serde_json::to_vec(&Packet {
            version: VERSION,
            generation: self.generation,
            build: protocol_identity().to_owned(),
            body,
        })
        .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_PACKET || self.output.len() + bytes.len() + 4 > MAX_PACKET + 4 {
            return Err("Desktop worker packet/queue exceeds limit".into());
        }
        if self.output.is_empty() {
            self.output.clear();
        }
        self.output.reserve(bytes.len() + 4);
        self.output.extend((bytes.len() as u32).to_be_bytes());
        self.output.extend(bytes);
        Ok(())
    }
    fn write_output(&mut self, mut budget: usize) -> Result<bool, String> {
        while !self.output.is_empty() && budget > 0 {
            let (bytes, _) = self.output.as_slices();
            match self.socket.write(&bytes[..bytes.len().min(budget)]) {
                Ok(0) => return Err("Worker socket closed during write".into()),
                Ok(n) => {
                    self.output.drain(..n);
                    budget -= n;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(!self.output.is_empty() && budget == 0)
    }
    fn pump(&mut self) -> Result<PumpStatus, String> {
        // A finite byte budget keeps cancellation/watchdog checks responsive.
        let write_budget_exhausted = self.write_output(PUMP_BUDGET)?;
        let read_budget_exhausted = self.read_input(PUMP_BUDGET)?;
        Ok(PumpStatus {
            write_budget_exhausted,
            read_budget_exhausted,
        })
    }
    fn read_input(&mut self, mut budget: usize) -> Result<bool, String> {
        let mut chunk = [0; 65536];
        while !self.eof && budget > 0 {
            let limit = chunk.len().min(budget);
            match self.socket.read(&mut chunk[..limit]) {
                Ok(0) => {
                    self.eof = true;
                    break;
                }
                Ok(n) => {
                    self.input.extend_from_slice(&chunk[..n]);
                    budget -= n;
                    if self.input.len() > MAX_PACKET + 4 {
                        return Err("Worker input exceeds limit".into());
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(!self.eof && budget == 0)
    }
    fn take<T: serde::de::DeserializeOwned>(&mut self) -> Result<Option<T>, String> {
        if self.input.len() < 4 {
            if self.eof && !self.input.is_empty() {
                return Err("Truncated worker header".into());
            }
            return Ok(None);
        }
        let len = u32::from_be_bytes(self.input[..4].try_into().unwrap()) as usize;
        if len > MAX_PACKET {
            return Err("Worker packet exceeds limit".into());
        }
        if self.input.len() < len + 4 {
            if self.eof {
                return Err("Truncated worker packet".into());
            }
            return Ok(None);
        }
        let packet: Packet<T> = serde_json::from_slice(&self.input[4..len + 4])
            .map_err(|e| format!("Invalid worker packet: {e}"))?;
        self.input.drain(..len + 4);
        if packet.version != VERSION
            || packet.generation != self.generation
            || packet.build != protocol_identity()
        {
            return Err("Stale/incompatible desktop worker packet".into());
        }
        Ok(Some(packet.body))
    }
    pub(crate) fn receive(&mut self, waiting: bool) -> Result<Option<Request>, String> {
        loop {
            let status = self.pump()?;
            if let Some(message) = self.take()? {
                return Ok(Some(message));
            }
            if self.eof {
                return Err("Desktop supervisor disconnected".into());
            }
            if !waiting {
                return Ok(None);
            }
            if !status.has_more_now() {
                let mut events = libc::POLLIN;
                if !self.output.is_empty() {
                    events |= libc::POLLOUT;
                }
                poll_fds(
                    &mut [libc::pollfd {
                        fd: self.socket.as_raw_fd(),
                        events,
                        revents: 0,
                    }],
                    -1,
                )?;
            }
        }
    }
    pub(crate) fn send(&mut self, event: Event) -> Result<(), String> {
        self.queue(event)?;
        while !self.output.is_empty() {
            if self.write_output(PUMP_BUDGET)? {
                continue;
            }
            if self.output.is_empty() {
                break;
            }
            let mut events = libc::POLLOUT;
            if !self.eof {
                events |= libc::POLLIN;
            }
            let mut pollfd = [libc::pollfd {
                fd: self.socket.as_raw_fd(),
                events,
                revents: 0,
            }];
            poll_fds(&mut pollfd, -1)?;
            if pollfd[0].revents & libc::POLLIN != 0 {
                self.read_input(PUMP_BUDGET)?;
            }
        }
        Ok(())
    }
}

struct Mailbox {
    live: Option<Update>,
    replay: Option<ReplayTransfer>,
    failure: Option<String>,
    sequence: u64,
    pid: Option<u32>,
    reaped: bool,
    done: bool,
}

// Process Drop never joins the UI thread. The application guard drains these
// supervisors AFTER the event loop has closed, so normal app exit reaps children
// rather than killing the supervisor threads before they can finish cleanup.
type SupervisorHandle = (Weak<Shared>, JoinHandle<()>);
static SUPERVISORS: Mutex<Vec<SupervisorHandle>> = Mutex::new(Vec::new());
pub struct ShutdownGuard;
impl Drop for ShutdownGuard {
    fn drop(&mut self) {
        let supervisors =
            std::mem::take(&mut *SUPERVISORS.lock().unwrap_or_else(|p| p.into_inner()));
        for (owner, _) in &supervisors {
            if let Some(owner) = owner.upgrade() {
                owner.stop.store(true, Ordering::Release);
                owner.notify();
            }
        }
        for (_, handle) in supervisors {
            let _ = handle.join();
        }
    }
}

struct Shared {
    mailbox: Mutex<Mailbox>,
    stop: AtomicBool,
    wake_fd: Option<WakeFd>,
}
impl Shared {
    fn notify(&self) {
        if let Some(fd) = &self.wake_fd {
            fd.notify();
        }
    }
    fn drain_wake(&self) {
        if let Some(fd) = &self.wake_fd {
            fd.drain();
        }
    }
    fn wake_raw_fd(&self) -> Option<RawFd> {
        self.wake_fd.as_ref().map(WakeFd::as_raw_fd)
    }
}
pub(crate) struct Process {
    shared: Arc<Shared>,
    commands: SyncSender<Request>,
}
pub(crate) struct LiveSnapshot {
    pub update: Option<Update>,
    pub failure: Option<String>,
    pub cancelled: bool,
    pub sequence: u64,
}
impl Process {
    pub(crate) fn start(task: Task, wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self::launch(
            task,
            executable().map(|path| (path, vec![])),
            Duration::from_secs(120),
            wake,
        )
    }
    fn launch(
        task: Task,
        executable: Result<(PathBuf, Vec<String>), String>,
        timeout: Duration,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let shared = Arc::new(Shared {
            mailbox: Mutex::new(Mailbox {
                live: None,
                replay: None,
                failure: None,
                sequence: 0,
                pid: None,
                reaped: true,
                done: false,
            }),
            stop: AtomicBool::new(false),
            wake_fd: WakeFd::new(),
        });
        let (tx, rx) = mpsc::sync_channel(8);
        let owner = shared.clone();
        let handle = thread::spawn(move || {
            let mut exports = Vec::new();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                supervise(task, executable?, timeout, &owner, rx, &wake, &mut exports)
            }));
            // supervise's Child guard terminates AND reaps before cleanup.
            let mut errors = if owner.stop.load(Ordering::Acquire) {
                vec![]
            } else {
                match result {
                    Ok(Ok(())) => vec![],
                    Ok(Err(e)) => vec![e],
                    Err(_) => vec!["Desktop supervisor panicked".into()],
                }
            };
            for export in &mut exports {
                if let Err(e) = export.cleanup() {
                    errors.push(e);
                }
            }
            let mut box_ = owner.mailbox.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(error) = box_.failure.take() {
                errors.push(error);
            }
            if !errors.is_empty() {
                box_.failure = Some(errors.join("; "));
            }
            box_.done = true;
            box_.sequence += 1;
            let failure = box_.failure.clone();
            drop(box_);
            wake();
            if let Some(error) = failure {
                eprintln!("Desktop worker: {error}");
            }
        });
        let mut registry = SUPERVISORS.lock().unwrap_or_else(|p| p.into_inner());
        let mut index = 0;
        while index < registry.len() {
            if registry[index].1.is_finished() {
                let (_, finished) = registry.swap_remove(index);
                let _ = finished.join();
            } else {
                index += 1;
            }
        }
        registry.push((Arc::downgrade(&shared), handle));
        drop(registry);
        Self {
            shared,
            commands: tx,
        }
    }
    pub(crate) fn send(&self, command: Request) -> Result<(), String> {
        let box_ = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if self.shared.stop.load(Ordering::Acquire) || box_.done || box_.failure.is_some() {
            return Err("Desktop worker is stopped".into());
        }
        self.commands
            .try_send(command)
            .map_err(|e| format!("Cannot send worker command: {e}"))?;
        self.shared.notify();
        Ok(())
    }
    pub(crate) fn cancel(&self) {
        let mut box_ = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if !self.shared.stop.swap(true, Ordering::AcqRel) {
            box_.sequence += 1;
            box_.replay = None;
        }
        drop(box_);
        self.shared.notify();
    }
    pub(crate) fn snapshot(&self) -> LiveSnapshot {
        let b = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        LiveSnapshot {
            update: b.live.clone(),
            failure: b.failure.clone(),
            cancelled: self.shared.stop.load(Ordering::Acquire),
            sequence: b.sequence,
        }
    }
    pub(crate) fn snapshot_if_newer(&self, last_sequence: u64) -> Option<LiveSnapshot> {
        let b = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if b.sequence <= last_sequence {
            return None;
        }
        Some(LiveSnapshot {
            update: b.live.clone(),
            failure: b.failure.clone(),
            cancelled: self.shared.stop.load(Ordering::Acquire),
            sequence: b.sequence,
        })
    }
    #[cfg(any(feature = "gui", test))]
    pub(crate) fn take_replay(&self) -> Option<Result<ReplayTransfer, String>> {
        let mut b = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if !b.done {
            return None;
        }
        if let Some(e) = b.failure.take() {
            return Some(Err(e));
        }
        if !b.reaped {
            return Some(Err("Desktop worker could not be reaped".into()));
        }
        b.replay.take().map(Ok)
    }
    pub(crate) fn child_id(&self) -> Option<u32> {
        self.shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .pid
    }
    pub(crate) fn is_stopped(&self) -> bool {
        let b = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        b.done && b.reaped
    }
    pub(crate) fn join(self) -> Result<(), String> {
        self.cancel();
        let handle = {
            let mut registry = SUPERVISORS.lock().unwrap_or_else(|p| p.into_inner());
            registry
                .iter()
                .position(|(owner, _)| owner.ptr_eq(&Arc::downgrade(&self.shared)))
                .map(|index| registry.swap_remove(index).1)
        };
        if let Some(handle) = handle {
            handle
                .join()
                .map_err(|_| "Desktop supervisor panicked".to_string())?;
        }
        let failure = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .failure
            .clone();
        failure.map_or(Ok(()), Err)
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn executable() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("MAGIC_DESKTOP_WORKER") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err("MAGIC_DESKTOP_WORKER must be absolute".into());
        }
        return Ok(path);
    }
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let directory = current.parent().ok_or("Missing executable directory")?;
    let directory = if directory.file_name().is_some_and(|n| n == "deps") {
        directory.parent().unwrap()
    } else {
        directory
    };
    Ok(directory.join("mtg-desktop-worker"))
}
struct Reaped<'a> {
    child: Child,
    shared: &'a Shared,
}
impl Drop for Reaped<'_> {
    fn drop(&mut self) {
        // kill may race a natural exit. A successful wait is authoritative.
        let _ = self.child.kill();
        let result = self.child.wait();
        let mut b = self
            .shared
            .mailbox
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        match result {
            Ok(_) => b.reaped = true,
            Err(error) => {
                b.failure = Some(format!(
                    "Cannot reap desktop child {}: {error}",
                    self.child.id()
                ))
            }
        }
    }
}

/// Own only an exclusively-created private directory and one exact file inside.
/// Never unlink the destination: publication before a kill remains valid.
pub(crate) struct Export {
    directory: PathBuf,
    pub(crate) temporary: PathBuf,
    serial: u64,
    identity: (u64, u64),
    cleaned: bool,
}
impl Export {
    fn reserve(destination: &Path, serial: u64) -> Result<Self, String> {
        let parent = destination
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let directory = parent.join(format!(
            ".magic-export-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&directory)
            .map_err(|e| format!("Cannot reserve export staging: {e}"))?;
        let metadata = std::fs::symlink_metadata(&directory).map_err(|e| e.to_string())?;
        Ok(Self {
            temporary: directory.join("recording.json"),
            directory,
            serial,
            identity: (metadata.dev(), metadata.ino()),
            cleaned: false,
        })
    }
    fn cleanup(&mut self) -> Result<(), String> {
        if self.cleaned {
            return Ok(());
        }
        let metadata = std::fs::symlink_metadata(&self.directory).map_err(|e| {
            format!(
                "Cannot inspect owned staging {}: {e}",
                self.directory.display()
            )
        })?;
        if !metadata.is_dir() || (metadata.dev(), metadata.ino()) != self.identity {
            return Err(format!(
                "Refusing cleanup of replaced staging {}",
                self.directory.display()
            ));
        }
        match std::fs::remove_file(&self.temporary) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => {
                return Err(format!(
                    "Cannot clean owned export {}: {e}",
                    self.temporary.display()
                ));
            }
        }
        std::fs::remove_dir(&self.directory).map_err(|e| {
            format!(
                "Cannot clean owned staging {}: {e}",
                self.directory.display()
            )
        })?;
        self.cleaned = true;
        Ok(())
    }
}
impl Drop for Export {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}
struct SocketDirectory(PathBuf);
impl Drop for SocketDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.join("ipc"));
        let _ = std::fs::remove_dir(&self.0);
    }
}
fn supervise(
    task: Task,
    (executable, arguments): (PathBuf, Vec<String>),
    timeout: Duration,
    shared: &Shared,
    commands: mpsc::Receiver<Request>,
    wake: &impl Fn(),
    exports: &mut Vec<Export>,
) -> Result<(), String> {
    let (generation, directory) = loop {
        let generation = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("magic-desktop-{}-{generation}", std::process::id()));
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => break (generation, SocketDirectory(dir)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    };
    let socket_path = directory.0.join("ipc");
    let listener = UnixListener::bind(&socket_path).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    if shared.stop.load(Ordering::Acquire) {
        return Ok(());
    }
    let mut cmd = Exec::new(&executable);
    let reinstall = || {
        format!(
            "Desktop worker {}: reinstall the matching Linux package or check MAGIC_DESKTOP_WORKER",
            executable.display()
        )
    };
    cmd.args(arguments);
    // This executable has no GUI entry point or access to host display/input.
    for key in [
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "SWAYSOCK",
        "YDOTOOL_SOCKET",
        "DBUS_SESSION_BUS_ADDRESS",
        "HYPRLAND_INSTANCE_SIGNATURE",
        "XAUTHORITY",
    ] {
        cmd.env_remove(key);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let parent = std::process::id() as libc::pid_t;
        // SAFETY: only async-signal-safe kernel calls occur between fork/exec;
        // no allocator, locks, or Rust process state is touched in this callback.
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::getppid() != parent {
                    return Err(std::io::Error::from_raw_os_error(libc::ECHILD));
                }
                Ok(())
            });
        }
    }
    let mut child = Reaped {
        child: cmd
            .env("XDG_RUNTIME_DIR", &directory.0)
            .env("MAGIC_WORKER_SOCKET", &socket_path)
            .env("MAGIC_WORKER_GENERATION", generation.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Cannot start worker ({e}). {}", reinstall()))?,
        shared,
    };
    let pidfd = open_pidfd(child.child.id());
    {
        let mut b = shared.mailbox.lock().unwrap_or_else(|p| p.into_inner());
        b.pid = Some(child.child.id());
        b.reaped = false;
    }
    let mut deadline = Some(Instant::now() + timeout);
    let stream = loop {
        shared.drain_wake();
        if shared.stop.load(Ordering::Acquire) {
            return Ok(());
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Err("Desktop worker startup timed out".into());
        }
        if let Some(status) = child.child.try_wait().map_err(|e| e.to_string())? {
            return Err(format!(
                "Desktop worker exited before connecting ({status}). {}",
                reinstall()
            ));
        }
        match listener.accept() {
            Ok((socket, _)) => break socket,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                let mut fds = [libc::pollfd {
                    fd: -1,
                    events: 0,
                    revents: 0,
                }; 3];
                fds[0] = libc::pollfd {
                    fd: listener.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                let mut nfds = 1;
                if let Some(wake_fd) = shared.wake_raw_fd() {
                    fds[nfds] = libc::pollfd {
                        fd: wake_fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    nfds += 1;
                }
                if let Some(pfd) = pidfd.as_ref() {
                    fds[nfds] = libc::pollfd {
                        fd: pfd.as_raw_fd(),
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    nfds += 1;
                }
                let cap = (shared.wake_raw_fd().is_none() || pidfd.is_none())
                    .then_some(Duration::from_millis(5));
                poll_fds(&mut fds[..nfds], poll_timeout_ms(deadline, cap))?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }
    };
    let replay_task = matches!(task, Task::Replay(_) | Task::IndexedReplay(..));
    let mut endpoint = Endpoint::new(stream, generation)?;
    endpoint.queue(Request::Start(task))?;
    let mut sent = 0;
    let mut acknowledged = 0;
    let mut child_sequence = 0;
    let mut completed_replay = false;
    let mut exit = None;
    loop {
        shared.drain_wake();
        if shared.stop.load(Ordering::Acquire) {
            return Ok(());
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Err("Desktop worker stopped making progress; child terminated".into());
        }
        let mut queued_command = false;
        if endpoint.output.is_empty()
            && let Ok(request) = commands.try_recv()
        {
            queued_command = true;
            let request = match request {
                Request::Live {
                    serial,
                    command: Command::Save(destination),
                } => {
                    sent = serial;
                    match Export::reserve(&destination, serial) {
                        Ok(export) => {
                            let temporary = export.temporary.clone();
                            exports.push(export);
                            Request::Export {
                                serial,
                                destination,
                                temporary,
                            }
                        }
                        Err(error) => Request::Rejected { serial, error },
                    }
                }
                Request::Live { serial, command } => {
                    sent = serial;
                    Request::Live { serial, command }
                }
                _ => return Err("Unexpected parent worker command".into()),
            };
            endpoint.queue(request)?;
            deadline = Some(Instant::now() + timeout);
        }
        let had_output = !endpoint.output.is_empty();
        let status = endpoint.pump()?;
        let mut delivered = false;
        while let Some(event) = endpoint.take::<Event>()? {
            delivered = true;
            if shared.stop.load(Ordering::Acquire) {
                return Ok(());
            }
            match &event {
                Event::Live { update, waiting } => {
                    if replay_task
                        || update.sequence <= child_sequence
                        || update.acknowledged < acknowledged
                        || update.acknowledged > sent
                    {
                        return Err("Stale/out-of-order desktop worker update".into());
                    }
                    child_sequence = update.sequence;
                    acknowledged = update.acknowledged;
                    deadline = if *waiting && acknowledged == sent {
                        None
                    } else {
                        Some(Instant::now() + timeout)
                    };
                    // Child has finished writing/publishing before this acknowledgement.
                    for export in exports
                        .iter_mut()
                        .filter(|export| export.serial <= acknowledged)
                    {
                        export.cleanup()?;
                    }
                }
                Event::Replay(_) if replay_task => {
                    completed_replay = true;
                    deadline = Some(Instant::now() + timeout);
                }
                Event::Error(error) => return Err(error.clone()),
                _ => return Err("Unexpected desktop worker result".into()),
            }
            let mut b = shared.mailbox.lock().unwrap_or_else(|p| p.into_inner());
            if !shared.stop.load(Ordering::Acquire) {
                match event {
                    Event::Live { update, .. } => b.live = Some(*update),
                    Event::Replay(replay) => b.replay = Some(*replay),
                    Event::Error(_) => unreachable!(),
                }
                b.sequence += 1;
            }
            drop(b);
            wake();
        }
        if exit.is_none() {
            exit = child.child.try_wait().map_err(|e| e.to_string())?;
            if exit.is_some() && !completed_replay && deadline.is_none() {
                deadline = Some(Instant::now() + timeout);
            }
        }
        if endpoint.eof {
            if !endpoint.input.is_empty() {
                return Err("Incomplete desktop worker result".into());
            }
            if completed_replay {
                if let Some(status) = exit {
                    if status.success() {
                        return Ok(());
                    }
                    return Err(format!("Desktop worker failed: {status}"));
                }
                // EOF alone is not process exit. Keep the watchdog active rather
                // than waiting on a child that closed IPC and then got stuck.
            } else {
                return Err(format!(
                    "Desktop worker disconnected unexpectedly. {}",
                    reinstall()
                ));
            }
        }
        if status.has_more_now()
            || queued_command
            || delivered
            || (had_output && endpoint.output.is_empty())
        {
            continue;
        }
        let mut fds = [libc::pollfd {
            fd: -1,
            events: 0,
            revents: 0,
        }; 3];
        let mut nfds = 0;
        if !endpoint.eof {
            let mut events = libc::POLLIN;
            if !endpoint.output.is_empty() {
                events |= libc::POLLOUT;
            }
            fds[nfds] = libc::pollfd {
                fd: endpoint.socket.as_raw_fd(),
                events,
                revents: 0,
            };
            nfds += 1;
        }
        if let Some(wake_fd) = shared.wake_raw_fd() {
            fds[nfds] = libc::pollfd {
                fd: wake_fd,
                events: libc::POLLIN,
                revents: 0,
            };
            nfds += 1;
        }
        if exit.is_none()
            && let Some(pfd) = pidfd.as_ref()
        {
            fds[nfds] = libc::pollfd {
                fd: pfd.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            nfds += 1;
        }
        let cap = (shared.wake_raw_fd().is_none()
            || (endpoint.eof && completed_replay && pidfd.is_none()))
        .then_some(Duration::from_millis(5));
        poll_fds(&mut fds[..nfds], poll_timeout_ms(deadline, cap))?;
    }
}

fn read_replay(path: &Path) -> Result<String, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Cannot open recording: {e}"))?;
    let mut input = String::new();
    file.take((MAX_PACKET + 1) as u64)
        .read_to_string(&mut input)
        .map_err(|e| format!("Cannot read recording: {e}"))?;
    if input.len() > MAX_PACKET {
        return Err("Replay input exceeds 128 MiB limit".into());
    }
    Ok(input)
}

fn open_replay(
    endpoint: &mut Endpoint,
    path: &Path,
    expected: Option<[u8; 32]>,
) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let input = read_replay(path)?;
    if let Some(expected) = expected
        && <[u8; 32]>::from(Sha256::digest(input.as_bytes())) != expected
    {
        return Err(
            "This file differs from the saved export. Locate the original recording.".into(),
        );
    }
    let replay = crate::replay::load_development(&input).map_err(|e| e.to_string())?;
    endpoint.send(Event::Replay(Box::new(replay.into_transfer())))
}

/// Only the headless helper binary calls this; there is no GUI fallback.
pub fn child_main() -> Result<(), String> {
    let socket = std::env::var_os("MAGIC_WORKER_SOCKET").ok_or("Worker socket is required")?;
    let generation = std::env::var("MAGIC_WORKER_GENERATION")
        .map_err(|e| e.to_string())?
        .parse::<u64>()
        .map_err(|e| e.to_string())?;
    let mut endpoint = Endpoint::new(
        UnixStream::connect(socket).map_err(|e| e.to_string())?,
        generation,
    )?;
    let result = match endpoint.receive(true)? {
        Some(Request::Start(Task::Live(start))) => {
            let definitions = start.definitions.resolve();
            crate::live::child_session(
                start.config,
                start.catalog,
                start.human,
                &definitions,
                &mut endpoint,
            )
        }
        Some(Request::Start(Task::Replay(path))) => open_replay(&mut endpoint, &path, None),
        Some(Request::Start(Task::IndexedReplay(path, digest))) => {
            open_replay(&mut endpoint, &path, Some(digest))
        }
        _ => Err("Desktop worker expects a start request".into()),
    };
    if let Err(error) = &result {
        let _ = endpoint.send(Event::Error(error.clone()));
    }
    result
}

#[cfg(test)]
#[path = "worker_process/tests.rs"]
mod tests;
