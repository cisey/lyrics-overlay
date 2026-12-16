//! Separate Rust user data, with read-only first-run legacy import.
use lyrics_overlay_core::{cache::Cache, settings::Settings};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub struct Storage {
    pub settings: PathBuf,
    pub cache: PathBuf,
    pub writable_settings: bool,
    pub ready: bool,
    pub writable_cache: bool,
}

fn load_or_import<T>(
    new: &Path,
    old: &Path,
    load: impl Fn(&Path) -> io::Result<T>,
    import: impl Fn(&Path) -> io::Result<T>,
) -> io::Result<T> {
    match fs::metadata(new) {
        Ok(_) => load(new),
        Err(e) if e.kind() == io::ErrorKind::NotFound => match fs::metadata(old) {
            Ok(_) => import(old),
            Err(e) if e.kind() == io::ErrorKind::NotFound => load(new),
            Err(e) => Err(e),
        },
        Err(e) => Err(e),
    }
}

impl Storage {
    pub fn open() -> (Self, Settings, Cache, String) {
        let home = env::var_os("USERPROFILE").map(PathBuf::from);
        let root = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| home.clone())
            .map(|p| p.join("LyricsOverlayRust"));
        let legacy = home.unwrap_or_default();
        let mut warning = String::new();
        let (root, ready) = match root {
            Some(p) => {
                let ready = fs::create_dir_all(&p).is_ok();
                (p, ready)
            }
            None => (PathBuf::new(), false),
        };
        let mut storage = Self {
            settings: root.join("settings.json"),
            cache: root.join("cache.json"),
            writable_settings: ready,
            writable_cache: ready,
            ready,
        };
        if !ready {
            return (
                storage,
                Settings::default(),
                Cache::default(),
                "User data directory unavailable; persistence disabled.".into(),
            );
        }
        let settings = match load_or_import(
            &storage.settings,
            &legacy.join(".lyrics_overlay_settings.json"),
            Settings::load,
            Settings::import_legacy,
        ) {
            Ok(s) => s,
            Err(e) => {
                storage.writable_settings = false;
                warning.push_str(&format!("Settings not loaded: {e}. Original preserved. "));
                Settings::default()
            }
        };
        let cache = match load_or_import(
            &storage.cache,
            &legacy.join(".lyrics_overlay_cache.json"),
            Cache::load,
            Cache::import_legacy,
        ) {
            Ok(c) => c,
            Err(e) => {
                storage.writable_cache = false;
                warning.push_str(&format!("Cache not loaded: {e}. Original preserved."));
                Cache::default()
            }
        };
        (storage, settings, cache, warning)
    }

    pub fn log_path(&self) -> Option<PathBuf> {
        self.ready
            .then(|| self.settings.with_file_name("overlay.log"))
    }

    pub fn save_settings(&self, s: &Settings) -> io::Result<()> {
        if self.writable_settings {
            s.save(&self.settings)
        } else {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "Settings not saved: protected storage; back up the original and restart after resolving the problem"))
        }
    }
    pub fn save_cache(&self, c: &Cache) -> io::Result<()> {
        if self.writable_cache {
            c.save(&self.cache)
        } else {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "Cache not saved: protected storage; back up the original and restart after resolving the problem"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_storage_reports_not_saved_and_preserves_original() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.json");
        let cache = dir.path().join("cache.json");
        fs::write(&settings, b"{broken settings").unwrap();
        fs::write(&cache, b"{broken cache").unwrap();
        let storage = Storage {
            settings: settings.clone(),
            cache: cache.clone(),
            writable_settings: false,
            writable_cache: false,
            ready: true,
        };
        assert_eq!(
            storage
                .save_settings(&Settings::default())
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(
            storage.save_cache(&Cache::default()).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(fs::read(settings).unwrap(), b"{broken settings");
        assert_eq!(fs::read(cache).unwrap(), b"{broken cache");
    }
}
