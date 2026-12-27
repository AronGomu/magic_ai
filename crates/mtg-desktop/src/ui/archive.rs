//! Small, local references to successfully published matches. The index never
//! supplies replay content. Even a relocated file goes through the verifier.
use super::{ACCENT, MUTED, player};
use eframe::egui::{self, RichText, Ui};
use mtg_runner::matches::Summary;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, SystemTime},
};

const VERSION: u32 = 1;
const PAGE: usize = 24;
const INDEX_FILE: &str = ".archive-index.json";
const INDEX_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct FileStamp {
    mtime_sec: i64,
    mtime_nsec: i64,
    ctime_sec: i64,
    ctime_nsec: i64,
    size: u64,
    ino: u64,
}

impl FileStamp {
    fn from_metadata(meta: &fs::Metadata) -> Self {
        Self {
            mtime_sec: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
            ctime_sec: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
            size: meta.len(),
            ino: meta.ino(),
        }
    }

    fn modified(&self) -> SystemTime {
        if self.mtime_sec >= 0 {
            SystemTime::UNIX_EPOCH
                + Duration::new(
                    self.mtime_sec as u64,
                    self.mtime_nsec.clamp(0, 999_999_999) as u32,
                )
        } else {
            SystemTime::UNIX_EPOCH
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ArchiveIndexEntry {
    file: String,
    stamp: FileStamp,
    entry: Entry,
}

#[derive(Serialize, Deserialize)]
struct ArchiveIndex {
    version: u32,
    entries: Vec<ArchiveIndexEntry>,
}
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
        Self::read_with_stamp(path).map(|(entry, _)| entry)
    }

    fn read_with_stamp(path: &Path) -> io::Result<(Self, FileStamp)> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::other("Expected a regular history entry."));
        }
        let stamp = FileStamp::from_metadata(&meta);
        let mut data = Vec::new();
        file.take(64 * 1024).read_to_end(&mut data)?;
        let e: Self = serde_json::from_slice(&data)?;
        if e.version != VERSION || !e.path.is_absolute() || e.key(path.parent().unwrap()) != path {
            return Err(io::Error::other(
                "Unexpected replay history version or identity.",
            ));
        }
        Ok((e, stamp))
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
        self.remember_waking(root, None)
    }

    pub fn remember_waking(&self, root: Option<PathBuf>, ctx: Option<egui::Context>) -> Job<()> {
        let entry = self.clone();
        Job::start_with_wake(ctx, move || entry.store(&directory(root)?))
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

pub(crate) struct Job<T> {
    rx: mpsc::Receiver<io::Result<T>>,
    wake: Arc<Mutex<Option<egui::Context>>>,
}
impl<T: Send + 'static> Job<T> {
    pub(crate) fn start_with_wake(
        ctx: Option<egui::Context>,
        work: impl FnOnce() -> io::Result<T> + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let wake = Arc::new(Mutex::new(ctx));
        let wake_thread = Arc::clone(&wake);
        std::thread::spawn(move || {
            let _ = tx.send(work());
            if let Some(ctx) = wake_thread
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone()
            {
                ctx.request_repaint();
            }
        });
        Self { rx, wake }
    }

    pub fn poll(&self, ctx: &egui::Context) -> Option<io::Result<T>> {
        {
            let mut guard = self.wake.lock().unwrap_or_else(|p| p.into_inner());
            if guard.is_none() {
                *guard = Some(ctx.clone());
            }
        }
        match self.rx.try_recv() {
            Ok(reply) => Some(reply),
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err(io::Error::other("Local file operation stopped.")))
            }
            Err(mpsc::TryRecvError::Empty) => None,
        }
    }
}

fn read_archive_index(dir: &Path) -> Option<Vec<ArchiveIndexEntry>> {
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(dir.join(INDEX_FILE))
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let index: ArchiveIndex = serde_json::from_slice(&bytes).ok()?;
    if index.version != INDEX_VERSION {
        return None;
    }
    Some(index.entries)
}

fn write_archive_index(dir: &Path, entries: &[ArchiveIndexEntry]) {
    #[derive(Serialize)]
    struct ArchiveIndexRef<'a> {
        version: u32,
        entries: &'a [ArchiveIndexEntry],
    }
    let payload = ArchiveIndexRef {
        version: INDEX_VERSION,
        entries,
    };
    let dest = dir.join(INDEX_FILE);
    if let Ok(mut tmp) = tempfile::NamedTempFile::new_in(dir) {
        let ok = {
            let mut writer = io::BufWriter::new(tmp.as_file_mut());
            serde_json::to_writer(&mut writer, &payload).is_ok() && writer.flush().is_ok()
        };
        if ok {
            let _ = tmp.persist(dest);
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
    page: usize,
}

impl Archive {
    pub fn load(root: Option<PathBuf>) -> Self {
        let mut archive = Self {
            root,
            ..Default::default()
        };
        archive.refresh_with_ctx(None, None);
        archive
    }

    pub(crate) fn clear_error(&mut self) {
        self.error = None;
    }

    pub(crate) fn refresh_with_ctx(&mut self, remove: Option<Entry>, ctx: Option<egui::Context>) {
        self.error = None;
        let root = self.root.clone();
        self.pending = Some(Job::start_with_wake(ctx, move || {
            let dir = directory(root)?;
            if let Some(entry) = remove {
                entry.remove(&dir)?;
            }
            let (cached_list, mut dirty) = match read_archive_index(&dir) {
                Some(entries) => (entries, false),
                None => (Vec::new(), true),
            };
            let cached_count = cached_list.len();
            let mut cached_by_file: HashMap<String, usize> = HashMap::with_capacity(cached_count);
            let mut cached_slots: Vec<Option<ArchiveIndexEntry>> = Vec::with_capacity(cached_count);
            for item in cached_list {
                let idx = cached_slots.len();
                cached_by_file.insert(item.file.clone(), idx);
                cached_slots.push(Some(item));
            }
            let mut next_cache: Vec<ArchiveIndexEntry> = Vec::with_capacity(cached_count);
            let mut unreadable = 0;
            for item in fs::read_dir(&dir)? {
                let item = item?;
                let path = item.path();
                if path.extension().is_none_or(|x| x != "json") {
                    continue;
                }
                let file_name = item.file_name();
                if file_name == INDEX_FILE {
                    continue;
                }
                let file_str = file_name.to_string_lossy();
                if let Ok(meta) = item.metadata()
                    && meta.is_file()
                {
                    let stamp = FileStamp::from_metadata(&meta);
                    if let Some(&slot_idx) = cached_by_file.get(file_str.as_ref())
                        && let Some(cached) = cached_slots[slot_idx].as_ref()
                        && cached.stamp == stamp
                        && cached.entry.version == VERSION
                        && cached.entry.path.is_absolute()
                        && cached.entry.key(&dir) == path
                    {
                        next_cache.push(cached_slots[slot_idx].take().unwrap());
                        continue;
                    }
                }
                match Entry::read_with_stamp(&path) {
                    Ok((entry, stamp)) => {
                        dirty = true;
                        next_cache.push(ArchiveIndexEntry {
                            file: file_str.into_owned(),
                            stamp,
                            entry,
                        });
                    }
                    Err(_) => unreadable += 1,
                }
            }
            if next_cache.len() != cached_count {
                dirty = true;
            }
            if dirty && (!next_cache.is_empty() || cached_count > 0 || dir.join(INDEX_FILE).exists())
            {
                write_archive_index(&dir, &next_cache);
            }
            let mut rows: Vec<_> = next_cache
                .into_iter()
                .map(|item| (item.stamp.modified(), item.entry))
                .collect();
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
                    self.refresh_with_ctx(Some(entry), Some(ui.ctx().clone()));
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
            self.refresh_with_ctx(None, Some(ui.ctx().clone()));
        }
        let total = self.listing.entries.len();
        let pages = total.div_ceil(PAGE).max(1);
        self.page = self.page.min(pages - 1);
        if pages > 1 {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(self.page > 0, egui::Button::new("Previous page"))
                    .clicked()
                {
                    self.page -= 1;
                }
                ui.label(format!(
                    "{total} saved matches · Page {} / {pages}",
                    self.page + 1
                ));
                if ui
                    .add_enabled(self.page + 1 < pages, egui::Button::new("Next page"))
                    .clicked()
                {
                    self.page += 1;
                }
            });
        }
        let start = self.page * PAGE;
        for entry in self.listing.entries.iter().skip(start).take(PAGE) {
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

#[test]
fn archive_index_cache_hits_invalidates_recovers_and_paginates() {
    let dir = tempfile::tempdir().unwrap();
    let summary = Summary {
        winner: Some(mtg_core::Player::One),
        wins: [2, 1],
        games: 3,
        draws: 0,
    };
    let mut entries = Vec::new();
    for i in 0..30u8 {
        let mut sha = [0u8; 32];
        sha[0] = i;
        let entry = Entry::new(dir.path().join(format!("match-{i:02}.json")), sha, &summary);
        entry.store(dir.path()).unwrap();
        entries.push(entry);
    }

    let ctx = egui::Context::default();
    let wait_archive = |archive: &mut Archive| {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while archive.pending.is_some() {
            assert!(std::time::Instant::now() < deadline, "archive scan timed out");
            let out = ctx.run_ui(Default::default(), |ui| {
                let _ = archive.show(ui, false);
            });
            out.drop_without_applying_deltas();
            std::thread::sleep(Duration::from_millis(1));
        }
    };

    let mut archive = Archive::load(Some(dir.path().to_owned()));
    wait_archive(&mut archive);
    assert_eq!(archive.listing.entries.len(), 30);
    let index_path = dir.path().join(INDEX_FILE);
    assert!(index_path.is_file());

    // Warm refresh hits cache and preserves exact count.
    archive.refresh_with_ctx(None, Some(ctx.clone()));
    wait_archive(&mut archive);
    assert_eq!(archive.listing.entries.len(), 30);

    // Corrupt index recovers cleanly.
    fs::write(&index_path, b"{corrupt").unwrap();
    archive.refresh_with_ctx(None, Some(ctx.clone()));
    wait_archive(&mut archive);
    assert_eq!(archive.listing.entries.len(), 30);

    // Deleting an entry invalidates and prunes it.
    let removed = entries[0].clone();
    archive.refresh_with_ctx(Some(removed.clone()), Some(ctx.clone()));
    wait_archive(&mut archive);
    assert_eq!(archive.listing.entries.len(), 29);
    assert!(archive.listing.entries.iter().all(|e| e.sha256 != removed.sha256));

    // Pagination renders page indicator for 29 entries (24 + 5).
    let out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200., 800.),
            )),
            ..Default::default()
        },
        |ui| {
            let _ = archive.show(ui, false);
        },
    );
    let has_pager = out.shapes.iter().any(|cs| {
        matches!(&cs.shape, egui::Shape::Text(t) if t.galley.text() == "29 saved matches · Page 1 / 2")
    });
    out.drop_without_applying_deltas();
    assert!(has_pager);
}
