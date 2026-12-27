use super::{DeckDocument, Folder, Id, VERSION};
use mtg_cards::Deck;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;

const INDEX_FILE: &str = ".library-index.json";
const INDEX_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct FileStamp(i64, i64, i64, i64, u64, u64);

impl FileStamp {
    fn from_metadata(meta: &fs::Metadata) -> Self {
        Self(
            meta.mtime(),
            meta.mtime_nsec(),
            meta.ctime(),
            meta.ctime_nsec(),
            meta.len(),
            meta.ino(),
        )
    }
}

struct CachedDoc {
    file: String,
    stamp: FileStamp,
    document: DeckDocument,
}

#[derive(Serialize, Deserialize)]
struct CompactEntry(
    String,
    FileStamp,
    Id,
    u64,
    String,
    Option<Folder>,
    String,
    Vec<(u32, u32)>,
    Vec<(u32, u32)>,
    Option<String>,
    BTreeMap<String, BTreeMap<String, u32>>,
    Vec<u32>,
    u64,
    bool,
);

#[derive(Serialize, Deserialize)]
struct LibraryIndex {
    version: u32,
    cards: Vec<String>,
    entries: Vec<CompactEntry>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("Invalid document JSON. {0}")]
    Json(#[from] serde_json::Error),
    #[error("Unsupported deck schema {0}. The file has been left unchanged.")]
    Version(u32),
    #[error("The saved deck changed. Reload it or save a copy.")]
    Conflict,
    #[error("{0}")]
    Invalid(&'static str),
    #[error("The file was written but its directory could not be synced. {0}")]
    Sync(io::Error),
}

#[derive(Clone, Debug)]
pub struct DeckStore {
    root: PathBuf,
}

#[derive(Default, Debug)]
pub struct Library {
    pub documents: Vec<DeckDocument>,
    pub errors: Vec<String>,
}

pub fn data_root() -> io::Result<PathBuf> {
    let path = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    path("XDG_DATA_HOME")
        .or_else(|| path("HOME").map(|p| p.join(".local/share")))
        .map(|p| p.join("magic-ai"))
        .ok_or_else(|| io::Error::other("No absolute data directory. Set XDG_DATA_HOME or HOME."))
}

impl DeckStore {
    pub fn local() -> Result<Self, Error> {
        Self::open(data_root()?.join("decks"))
    }

    pub fn open(root: PathBuf) -> Result<Self, Error> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&root)?;
        if !root.symlink_metadata()?.is_dir() {
            return Err(Error::Invalid("Expected a deck directory."));
        }
        Ok(Self { root })
    }

    fn path(&self, id: &Id) -> PathBuf {
        self.root.join(format!("{id}.json"))
    }

    pub fn load(&self, id: &Id) -> Result<DeckDocument, Error> {
        self.load_with_stamp(id).map(|(doc, _)| doc)
    }

    fn load_with_stamp(&self, id: &Id) -> Result<(DeckDocument, FileStamp), Error> {
        let path = self.path(id);
        let mut file = stored_file(&path)?;
        let stamp = FileStamp::from_metadata(&file.metadata()?);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let document = match serde_json::from_slice::<DeckDocument>(&bytes) {
            Ok(document) => document,
            Err(parse_err) => {
                // Distinguish future schemas (which may add unknown fields) from malformed JSON.
                #[derive(serde::Deserialize)]
                struct Header {
                    version: u32,
                }
                if let Ok(header) = serde_json::from_slice::<Header>(&bytes)
                    && header.version != VERSION
                {
                    return Err(Error::Version(header.version));
                }
                return Err(parse_err.into());
            }
        };
        if document.version != VERSION {
            return Err(Error::Version(document.version));
        }
        if document.id != *id || document.revision == 0 {
            return Err(Error::Invalid("Mismatched ID or revision."));
        }
        document.validate()?;
        Ok((document, stamp))
    }

    fn read_index(&self) -> Option<Vec<CachedDoc>> {
        let mut file = stored_file(&self.root.join(INDEX_FILE)).ok()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).ok()?;
        let index: LibraryIndex = serde_json::from_slice(&bytes).ok()?;
        if index.version != INDEX_VERSION {
            return None;
        }
        let cards = &index.cards;
        if cards
            .iter()
            .any(|name| name.trim().is_empty() || name.trim() != name || name.contains(['\n', '\r']))
        {
            return None;
        }
        let mut docs = Vec::with_capacity(index.entries.len());
        for entry in index.entries {
            let CompactEntry(
                file,
                stamp,
                id,
                revision,
                title,
                folder,
                format_hint,
                main_pairs,
                side_pairs,
                unresolved,
                printings,
                order_ids,
                modified_ms,
                trashed,
            ) = entry;
            if revision == 0 {
                return None;
            }
            let mut main = BTreeMap::new();
            for (idx, count) in main_pairs {
                if count == 0 {
                    return None;
                }
                let name = cards.get(idx as usize)?.clone();
                main.insert(name, count);
            }
            let mut sideboard = BTreeMap::new();
            for (idx, count) in side_pairs {
                if count == 0 {
                    return None;
                }
                let name = cards.get(idx as usize)?.clone();
                sideboard.insert(name, count);
            }
            let mut order = Vec::with_capacity(order_ids.len());
            for idx in order_ids {
                order.push(cards.get(idx as usize)?.clone());
            }
            let document = DeckDocument {
                version: VERSION,
                id,
                revision,
                title,
                folder,
                format_hint,
                deck: Deck { main, sideboard },
                unresolved,
                printings,
                order,
                modified_ms,
                trashed,
            };
            if !document.printings.is_empty() && document.validate().is_err() {
                return None;
            }
            docs.push(CachedDoc {
                file,
                stamp,
                document,
            });
        }
        Some(docs)
    }

    fn write_index(&self, entries: &[CachedDoc]) {
        fn intern<'a>(
            card_ids: &mut HashMap<&'a str, u32>,
            cards: &mut Vec<&'a str>,
            name: &'a str,
        ) -> u32 {
            if let Some(&id) = card_ids.get(name) {
                id
            } else {
                let id = cards.len() as u32;
                cards.push(name);
                card_ids.insert(name, id);
                id
            }
        }
        let mut card_ids: HashMap<&str, u32> = HashMap::new();
        let mut cards: Vec<&str> = Vec::new();
        #[derive(Serialize)]
        struct CompactEntryRef<'a>(
            &'a str,
            FileStamp,
            &'a Id,
            u64,
            &'a str,
            &'a Option<Folder>,
            &'a str,
            Vec<(u32, u32)>,
            Vec<(u32, u32)>,
            &'a Option<String>,
            &'a BTreeMap<String, BTreeMap<String, u32>>,
            Vec<u32>,
            u64,
            bool,
        );
        #[derive(Serialize)]
        struct LibraryIndexRef<'a> {
            version: u32,
            cards: &'a [&'a str],
            entries: &'a [CompactEntryRef<'a>],
        }
        let mut compact = Vec::with_capacity(entries.len());
        for entry in entries {
            let d = &entry.document;
            let main_pairs = d
                .deck
                .main
                .iter()
                .map(|(k, &v)| (intern(&mut card_ids, &mut cards, k.as_str()), v))
                .collect();
            let side_pairs = d
                .deck
                .sideboard
                .iter()
                .map(|(k, &v)| (intern(&mut card_ids, &mut cards, k.as_str()), v))
                .collect();
            let order_ids = d
                .order
                .iter()
                .map(|k| intern(&mut card_ids, &mut cards, k.as_str()))
                .collect();
            compact.push(CompactEntryRef(
                &entry.file,
                entry.stamp,
                &d.id,
                d.revision,
                &d.title,
                &d.folder,
                &d.format_hint,
                main_pairs,
                side_pairs,
                &d.unresolved,
                &d.printings,
                order_ids,
                d.modified_ms,
                d.trashed,
            ));
        }
        let payload = LibraryIndexRef {
            version: INDEX_VERSION,
            cards: &cards,
            entries: &compact,
        };
        let path = self.root.join(INDEX_FILE);
        if let Ok(mut tmp) = NamedTempFile::new_in(&self.root) {
            let ok = {
                let mut writer = io::BufWriter::new(tmp.as_file_mut());
                serde_json::to_writer(&mut writer, &payload).is_ok() && writer.flush().is_ok()
            };
            if ok {
                let _ = tmp.persist(path);
            }
        }
    }

    pub fn scan(&self) -> Result<Library, Error> {
        let (cached_list, mut dirty) = match self.read_index() {
            Some(entries) => (entries, false),
            None => (Vec::new(), true),
        };
        let cached_count = cached_list.len();
        let mut cached_by_file: HashMap<String, usize> = HashMap::with_capacity(cached_count);
        let mut cached_slots: Vec<Option<CachedDoc>> = Vec::with_capacity(cached_count);
        for entry in cached_list {
            let idx = cached_slots.len();
            cached_by_file.insert(entry.file.clone(), idx);
            cached_slots.push(Some(entry));
        }

        let mut next_cache: Vec<CachedDoc> = Vec::with_capacity(cached_count);
        let mut library = Library::default();
        for entry in fs::read_dir(&self.root)? {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    library.errors.push(error.to_string());
                    continue;
                }
            };
            let file_name = entry.file_name();
            if file_name == INDEX_FILE {
                continue;
            }
            let file_str = file_name.to_string_lossy();
            let Some(key) = file_str.strip_suffix(".json") else {
                continue;
            };
            if let Ok(meta) = entry.metadata()
                && meta.is_file()
            {
                let stamp = FileStamp::from_metadata(&meta);
                if let Some(&slot_idx) = cached_by_file.get(file_str.as_ref())
                    && let Some(cached) = cached_slots[slot_idx].as_ref()
                    && cached.stamp == stamp
                    && cached.document.version == VERSION
                    && cached.document.id.0 == key
                    && cached.document.revision != 0
                {
                    let taken = cached_slots[slot_idx].take().unwrap();
                    next_cache.push(taken);
                    continue;
                }
            }
            let id = match Id::try_from(key.to_string()) {
                Ok(id) => id,
                Err(error) => {
                    library
                        .errors
                        .push(format!("{key}.json — {}", Error::Invalid(error)));
                    continue;
                }
            };
            match self.load_with_stamp(&id) {
                Ok((document, stamp)) => {
                    dirty = true;
                    next_cache.push(CachedDoc {
                        file: file_str.into_owned(),
                        stamp,
                        document,
                    });
                }
                Err(error) => library.errors.push(format!("{key}.json — {error}")),
            }
        }
        if next_cache.len() != cached_count {
            dirty = true;
        }
        if dirty
            && (!next_cache.is_empty() || cached_count > 0 || self.root.join(INDEX_FILE).exists())
        {
            self.write_index(&next_cache);
        }
        library
            .documents
            .extend(next_cache.into_iter().map(|entry| entry.document));
        library.documents.sort_by(|a, b| a.id.cmp(&b.id));
        library.errors.sort();
        Ok(library)
    }

    /// Display order is a preference. It must not change deck revisions.
    pub fn order(&self) -> Result<Vec<Id>, Error> {
        match stored_file(&self.root.join(".manual-order")) {
            Ok(file) => Ok(serde_json::from_reader(io::BufReader::new(file))?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn set_order(&self, order: &[Id]) -> Result<(), Error> {
        publish(&self.root.join(".manual-order"), true, |file| {
            serde_json::to_writer(file, order).map_err(io::Error::other)
        })?;
        Ok(())
    }

    /// The directory inode survives atomic replacement. Lock that inode across
    /// the re-read and rename so two independent app instances cannot both win.
    pub fn save(&self, document: &mut DeckDocument) -> Result<(), Error> {
        document.validate()?;
        let directory = File::open(&self.root)?;
        directory.lock()?;
        let path = self.path(&document.id);
        if document.revision != 0 {
            match self.load(&document.id) {
                Ok(current) if current.revision == document.revision => (),
                Ok(_) => return Err(Error::Conflict),
                Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
                    return Err(Error::Conflict);
                }
                Err(e) => return Err(e),
            }
        }
        let mut next = document.clone();
        next.revision = next
            .revision
            .checked_add(1)
            .ok_or(Error::Invalid("Revision limit reached."))?;
        next.modified_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        publish(&path, document.revision != 0, |file| {
            serde_json::to_writer_pretty(file, &next).map_err(io::Error::other)
        })?;
        *document = next;
        directory.sync_all().map_err(Error::Sync)
    }
}

fn stored_file(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("Expected a regular file."));
    }
    Ok(file)
}

fn publish(
    path: &Path,
    replace: bool,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = NamedTempFile::new_in(parent)?;
    write(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    if replace {
        tmp.persist(path)
    } else {
        tmp.persist_noclobber(path)
    }
    .map_err(|e| e.error)?;
    Ok(())
}

pub(super) fn export(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    publish(path, false, |f| f.write_all(bytes))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_write_leaves_prior_revision_and_no_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let store = DeckStore::open(dir.path().into()).unwrap();
        let mut doc = DeckDocument::new("Previous").unwrap();
        store.save(&mut doc).unwrap();
        let path = store.path(&doc.id);
        let before = fs::read(&path).unwrap();
        let result = publish(&path, true, |out| {
            out.write_all(b"partial")?;
            Err(io::Error::from(io::ErrorKind::StorageFull))
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
