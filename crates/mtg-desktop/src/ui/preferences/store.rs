//! Only the native startup path reads preferences. Tests and embedded boards
//! can use the default style without touching a home directory.
use super::Preferences;
use eframe::egui;
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub(super) const LIMIT: usize = 16 * 1024;
const FILE: &str = "preferences.json";
const BACKUP: &str = "preferences.previous.json";

pub fn directory() -> Option<PathBuf> {
    let absolute = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute("XDG_CONFIG_HOME")
        .or_else(|| absolute("HOME").map(|p| p.join(".config")))
        .map(|p| p.join("magic-ai"))
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("Expected a regular settings file."));
    }
    let mut bytes = Vec::new();
    file.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT {
        return Err(io::Error::other("Settings file is too large."));
    }
    Ok(bytes)
}

fn load(dir: &Path) -> (Preferences, Option<String>) {
    let load = |file: &str| read(&dir.join(file)).and_then(|b| Preferences::decode(&b));
    match load(FILE) {
        Ok(p) => (p, None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (Preferences::default(), None),
        Err(e) => {
            let (prefs, which) = load(BACKUP)
                .map(|p| (p, "the previous layout"))
                .unwrap_or((Preferences::default(), "the default layout"));
            (
                prefs,
                Some(format!(
                    "Cannot read settings. {e} Using {which}. Apply keeps a recovery copy."
                )),
            )
        }
    }
}

pub fn init(ctx: &egui::Context, dir: Option<PathBuf>) {
    let (prefs, warning) = dir.as_deref().map(load).unwrap_or_else(|| {
        (
            Preferences::default(),
            Some("No local settings directory. Check HOME or XDG_CONFIG_HOME.".into()),
        )
    });
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("preferences-directory"), (dir, warning)));
    prefs.install(ctx);
}

pub fn location(ctx: &egui::Context) -> (Option<PathBuf>, Option<String>) {
    ctx.data(|d| d.get_temp(egui::Id::unique("preferences-directory")))
        .unwrap_or_default()
}

pub fn clear_warning(ctx: &egui::Context) {
    let (dir, _) = location(ctx);
    ctx.data_mut(|d| {
        d.insert_temp(
            egui::Id::unique("preferences-directory"),
            (dir, None::<String>),
        )
    });
}

fn staged(dir: &Path, bytes: &[u8]) -> io::Result<tempfile::NamedTempFile> {
    let mut tmp = tempfile::Builder::new()
        .prefix("settings-recovery-")
        .tempfile_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    Ok(tmp)
}

pub fn save(dir: &Path, next: Preferences) -> io::Result<()> {
    next.validate().map_err(io::Error::other)?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("Expected a settings directory."));
    }
    let dest = dir.join(FILE);
    let bytes = serde_json::to_vec_pretty(&next)?;
    let next = staged(dir, &bytes)?;
    match read(&dest) {
        Ok(previous) if Preferences::decode(&previous).is_ok() => {
            staged(dir, &previous)?.persist(dir.join(BACKUP))?;
        }
        Ok(damaged) => {
            // Preserve incompatible input unchanged, including a newer schema.
            staged(dir, &damaged)?.keep()?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            staged(dir, &bytes)?.persist(dir.join(BACKUP))?;
        }
        Err(e) => return Err(e),
    }
    next.persist(dest)?;
    File::open(dir)?.sync_all()
}

#[cfg(test)]
mod tests {
    use super::super::{Layout, Motion, Pane};
    use super::*;

    #[test]
    fn only_complete_non_recursive_layouts_and_distinct_letters_are_accepted() {
        let mut p = Preferences {
            live: Layout::large(),
            replay: Layout::compact(),
            motion: Motion::Reduced,
            ..Default::default()
        };
        p.live.swap(Pane::Hand, 0);
        let document = serde_json::to_value(p).unwrap();
        assert_eq!(
            Preferences::decode(&serde_json::to_vec(&document).unwrap()).unwrap(),
            p
        );
        for (path, bad) in [
            ("/version", "2"),
            ("/zones", r#""D""#),
            ("/log", r#""1""#),
            ("/live/columns/0", r#""Table""#),
            ("/replay/rail/2", r#""Log""#),
            ("/replay/rows", r#"["Battlefield"]"#),
            ("/live/rows/0", r#"{"parent":"Hand"}"#),
            ("/live/hand_height", "0"),
            ("/replay/log_height", "89"),
            ("/live/decision_text", "250"),
        ] {
            let mut value = document.clone();
            *value.pointer_mut(path).unwrap() = serde_json::from_str(bad).unwrap();
            assert!(
                Preferences::decode(&serde_json::to_vec(&value).unwrap()).is_err(),
                "accepted {path}"
            );
        }
        let mut extra = document;
        extra["live"]["private"] = serde_json::json!({"object":17,"recording":"unused.json"});
        assert!(Preferences::decode(&serde_json::to_vec(&extra).unwrap()).is_err());
    }

    #[test]
    fn broken_or_future_file_recovers_last_good_settings_and_apply_preserves_the_original() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let first = Preferences {
            live: Layout::large(),
            ..Default::default()
        };
        let second = Preferences {
            replay: Layout::compact(),
            ..first
        };
        save(dir, first).unwrap();
        save(dir, second).unwrap();
        assert_eq!(load(dir), (second, None));
        for broken in [b"{".as_slice(), br#"{"version":50}"#] {
            fs::write(dir.join(FILE), broken).unwrap();
            let (recovered, notice) = load(dir);
            assert!(notice.is_some());
            assert_eq!(recovered, first);
            assert_eq!(fs::read(dir.join(FILE)).unwrap(), broken);
            save(dir, recovered).unwrap();
            assert!(
                fs::read_dir(dir)
                    .unwrap()
                    .any(|entry| fs::read(entry.unwrap().path()).unwrap() == broken)
            );
            assert_eq!(load(dir), (first, None));
        }
    }
}
