use super::{DeckDocument, Id, VERSION};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;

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
        let path = self.path(id);
        let file = stored_file(&path)?;
        let bytes = io::read_to_string(file)?;
        // Read version first so future schemas with new fields get a useful error.
        #[derive(serde::Deserialize)]
        struct Header {
            version: u32,
        }
        let version = serde_json::from_str::<Header>(&bytes)?.version;
        if version != VERSION {
            return Err(Error::Version(version));
        }
        let document = serde_json::from_str::<DeckDocument>(&bytes)?;
        if document.id != *id || document.revision == 0 {
            return Err(Error::Invalid("Mismatched ID or revision."));
        }
        document.validate()?;
        Ok(document)
    }

    pub fn scan(&self) -> Result<Library, Error> {
        let mut library = Library::default();
        for entry in fs::read_dir(&self.root)? {
            let path = match entry {
                Ok(entry) => entry.path(),
                Err(error) => {
                    library.errors.push(error.to_string());
                    continue;
                }
            };
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let key = path.file_stem().unwrap_or_default().to_string_lossy();
            match Id::try_from(key.to_string())
                .map_err(Error::Invalid)
                .and_then(|id| self.load(&id))
            {
                Ok(document) => library.documents.push(document),
                Err(error) => library.errors.push(format!("{key}.json — {error}")),
            }
        }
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
