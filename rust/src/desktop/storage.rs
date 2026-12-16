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
            Ok(())
        }
    }
    pub fn save_cache(&self, c: &Cache) -> io::Result<()> {
        if self.writable_cache {
            c.save(&self.cache)
        } else {
            Ok(())
        }
    }
}
