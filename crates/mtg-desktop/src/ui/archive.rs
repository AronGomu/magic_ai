//! Small, local references to successfully published matches. The index never
//! supplies replay content. Even a relocated file goes through the verifier.
use super::{ACCENT, MUTED, player};
use eframe::egui::{self, RichText, Ui};
use mtg_runner::matches::Summary;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, SystemTime},
};

const VERSION: u32 = 1;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    version: u32,
    pub path: PathBuf,
    pub sha256: [u8; 32],
    summary: Summary,
}

pub(crate) fn outcome(summary: &Summary) -> String {
    match summary.winner {
        Some(seat) => format!("{} wins", player(seat)),
        None => "No winner recorded".to_owned(),
    }
}

pub(crate) fn score(summary: &Summary) -> String {
    format!(
        "Wins {} – {}    Draws {}    Games {}",
        summary.wins[0], summary.wins[1], summary.draws, summary.games
    )
}

fn directory(root: Option<PathBuf>) -> io::Result<PathBuf> {
    let dir = match root {
        Some(dir) => dir,
        None => mtg_desktop::deck_document::data_root()?.join("replays"),
    };
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("Expected a replay history directory."));
    }
    Ok(dir)
}

impl Entry {
    pub fn new(path: PathBuf, sha256: [u8; 32], summary: &Summary) -> Self {
        Self {
            version: VERSION,
            path,
            sha256,
            summary: summary.clone(),
        }
    }

    fn key(&self, dir: &Path) -> PathBuf {
        use std::fmt::Write;
        let mut key = String::with_capacity(69);
        for b in self.sha256 {
            write!(key, "{b:02x}").unwrap();
        }
        dir.join(format!("{key}.json"))
    }

    fn read(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(path)?;
        if !file.metadata()?.is_file() {
            return Err(io::Error::other("Expected a regular history entry."));
        }
        let data = io::read_to_string(file.take(64 * 1024))?;
        let e: Self = serde_json::from_str(&data)?;
        if e.version != VERSION || !e.path.is_absolute() || e.key(path.parent().unwrap()) != path {
            return Err(io::Error::other(
                "Unexpected replay history version or identity.",
            ));
        }
        Ok(e)
    }

    fn store(&self, dir: &Path) -> io::Result<()> {
        let mut entry = self.clone();
        entry.path = std::path::absolute(&entry.path)?;
        let dest = entry.key(dir);
        if dest.try_exists()? {
            // Leave a newer schema or damaged entry untouched.
            Self::read(&dest)?;
        }
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer(&mut temp, &entry)?;
        temp.as_file().sync_all()?;
        temp.persist(dest)?;
        File::open(dir)?.sync_all()
    }

    pub fn remember(&self, root: Option<PathBuf>) -> Job<()> {
        let entry = self.clone();
        Job::start(move || entry.store(&directory(root)?))
    }

    fn remove(&self, dir: &Path) -> io::Result<()> {
        let key = self.key(dir);
        if Self::read(&key)? != *self {
            return Err(io::Error::other("Entry changed. Reload history."));
        }
        fs::remove_file(key)?;
        File::open(dir)?.sync_all()
    }
}

pub(crate) struct Job<T>(mpsc::Receiver<io::Result<T>>);
impl<T: Send + 'static> Job<T> {
    pub(crate) fn start(work: impl FnOnce() -> io::Result<T> + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(work());
        });
        Self(rx)
    }
    pub fn poll(&self, ctx: &egui::Context) -> Option<io::Result<T>> {
        match self.0.try_recv() {
            Ok(reply) => Some(reply),
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err(io::Error::other("Local file operation stopped.")))
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(32));
                None
            }
        }
    }
}

#[derive(Default)]
struct Listing {
    entries: Vec<Entry>,
    unreadable: usize,
}

#[derive(Default)]
pub(super) struct Archive {
    pub root: Option<PathBuf>,
    listing: Listing,
    pub selected: Option<Entry>,
    pending: Option<Job<Listing>>,
    error: Option<String>,
    location: String,
}

impl Archive {
    pub fn load(root: Option<PathBuf>) -> Self {
        let mut archive = Self {
            root,
            ..Default::default()
        };
        archive.refresh(None);
        archive
    }

    fn refresh(&mut self, remove: Option<Entry>) {
        self.error = None;
        let root = self.root.clone();
        self.pending = Some(Job::start(move || {
            let dir = directory(root)?;
            if let Some(entry) = remove {
                entry.remove(&dir)?;
            }
            let mut rows = Vec::new();
            let mut unreadable = 0;
            for item in fs::read_dir(&dir)? {
                let item = item?;
                let path = item.path();
                if path.extension().is_none_or(|x| x != "json") {
                    continue;
                }
                match Entry::read(&path) {
                    Ok(entry) => rows.push((
                        item.metadata()?
                            .modified()
                            .unwrap_or(SystemTime::UNIX_EPOCH),
                        entry,
                    )),
                    Err(_) => unreadable += 1,
                }
            }
            rows.sort_by_key(|(stamp, e)| (std::cmp::Reverse(*stamp), e.sha256));
            Ok(Listing {
                entries: rows.into_iter().map(|(_, e)| e).collect(),
                unreadable,
            })
        }));
    }

    pub fn show(&mut self, ui: &mut Ui, checking: bool) -> Option<Entry> {
        if let Some(job) = &self.pending {
            if let Some(result) = job.poll(ui.ctx()) {
                self.pending = None;
                match result {
                    Ok(entries) => self.listing = entries,
                    Err(error) => self.error = Some(error.to_string()),
                }
            } else {
                ui.label("Reading replay history…");
                return None;
            }
        }
        ui.add_space(12.);
        ui.heading("Saved matches");
        ui.label("Every open checks the original file and verifies the match again.");
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, error);
        }
        if self.listing.unreadable > 0 {
            ui.label(format!(
                "{} history entries could not be read. Their files were left untouched.",
                self.listing.unreadable
            ));
        }
        if let Some(entry) = self.selected.clone() {
            ui.strong(outcome(&entry.summary));
            ui.label(score(&entry.summary));
            ui.label(entry.path.display().to_string());
            let label = ui.label("New location");
            ui.add(
                egui::TextEdit::singleline(&mut self.location)
                    .desired_width(ui.available_width())
                    .hint_text("Path to the original recording"),
            )
            .labelled_by(label.id);
            let mut candidate = None;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !checking && !self.location.trim().is_empty(),
                        egui::Button::new("Locate"),
                    )
                    .clicked()
                {
                    candidate = Some(Entry {
                        path: PathBuf::from(&self.location),
                        ..entry.clone()
                    });
                }
                if ui
                    .add_enabled(!checking, egui::Button::new("Remove index entry"))
                    .clicked()
                {
                    self.selected = None;
                    self.refresh(Some(entry));
                }
                if ui
                    .add_enabled(!checking, egui::Button::new("Back to saved matches"))
                    .clicked()
                {
                    self.selected = None;
                }
            });
            ui.weak("Removing an entry leaves the recording on disk.");
            return candidate;
        }
        if self.listing.entries.is_empty() {
            ui.add_space(12.);
            ui.colored_label(
                MUTED,
                "No saved matches yet. Save a verified replay after a match to list it here.",
            );
        }
        if ui.button("Refresh history").clicked() {
            self.refresh(None);
        }
        for entry in &self.listing.entries {
            let open = ui
                .push_id(entry.sha256, |ui| {
                    ui.separator();
                    let name = entry.path.file_name().unwrap_or_default().to_string_lossy();
                    ui.label(RichText::new(name.as_ref()).strong().color(ACCENT));
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(outcome(&entry.summary));
                        ui.label(score(&entry.summary));
                    });
                    ui.small(entry.path.display().to_string());
                    ui.add_enabled(!checking, egui::Button::new(format!("Open {name}")))
                        .clicked()
                })
                .inner;
            if open {
                self.location.clear();
                self.selected = Some(entry.clone());
                return self.selected.clone();
            }
        }
        None
    }
}

#[test]
fn refreshed_future_or_damaged_entries_cannot_be_removed_by_a_stale_row() {
    let dir = tempfile::tempdir().unwrap();
    let summary = Summary {
        winner: None,
        wins: [0; 2],
        games: 1,
        draws: 1,
    };
    let original = Entry::new(dir.path().join("first"), [7; 32], &summary);
    original.store(dir.path()).unwrap();
    let key = original.key(dir.path());
    let mut newer = original.clone();
    newer.path = dir.path().join("second");
    newer.store(dir.path()).unwrap();
    assert!(original.remove(dir.path()).is_err());
    assert_eq!(Entry::read(&key).unwrap(), newer);
    newer.version += 1;
    for bytes in [serde_json::to_vec(&newer).unwrap(), b"{".to_vec()] {
        fs::write(&key, &bytes).unwrap();
        assert!(original.store(dir.path()).is_err());
        assert!(original.remove(dir.path()).is_err());
        assert_eq!(fs::read(&key).unwrap(), bytes);
    }
}
