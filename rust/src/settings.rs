//! Validated, forward-compatible settings and per-song synchronization offsets.
use crate::cache::song_key;
use serde_json::{Map, Value};
use std::{
    fs::File,
    io::{self, BufReader, BufWriter, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub const MAX_OFFSETS: usize = 500;
pub const THEMES: &[&str] = &[
    "dark", "amoled", "midnight", "blue", "forest", "sunset", "neon", "light", "paper",
];
pub const COLORS: &[&str] = &[
    "auto", "yellow", "orange", "green", "blue", "pink", "white", "red",
];
pub const FONTS: &[&str] = &[
    "Segoe UI",
    "Calibri",
    "Georgia",
    "Verdana",
    "Trebuchet MS",
    "Consolas",
];

/// Store unknown fields as well, so importing settings does not discard them.
#[derive(Debug, Clone, Default)]
pub struct Settings {
    values: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Appearance {
    pub theme: String,
    pub active_color: String,
    pub font: String,
    pub font_size: u32,
    pub opacity: f64,
    pub transparent: bool,
    pub autohide: bool,
    pub snap: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Geometry {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
}

fn invalid(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|v| v.is_finite())
}

impl Settings {
    /// Missing file yields defaults. Invalid JSON is reported, never silently overwritten.
    pub fn load(path: &Path) -> io::Result<Self> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let values = serde_json::from_reader(BufReader::new(file)).map_err(invalid)?;
        Ok(Self { values })
    }

    /// The Python settings format is compatible; this operation is read-only.
    pub fn import_legacy(path: &Path) -> io::Result<Self> {
        Self::load(path)
    }

    /// Persist to a dedicated Rust settings path, preserving the original Python file.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = NamedTempFile::new_in(parent)?;
        {
            let mut writer = BufWriter::new(temp.as_file_mut());
            serde_json::to_writer_pretty(&mut writer, &self.values).map_err(invalid)?;
            writer.flush()?;
        }
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| e.error)?;
        Ok(())
    }

    fn choice(&self, key: &str, allowed: &[&str], fallback: &str) -> String {
        self.values
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| allowed.contains(s))
            .unwrap_or(fallback)
            .to_owned()
    }

    fn bool_value(&self, key: &str, fallback: bool) -> bool {
        self.values
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(fallback)
    }

    fn num(&self, key: &str, fallback: f64) -> f64 {
        self.values.get(key).and_then(number).unwrap_or(fallback)
    }

    pub fn optional_web_sources(&self) -> bool {
        self.bool_value("optional_web_sources", false)
    }

    pub fn set_optional_web_sources(&mut self, enabled: bool) {
        self.values
            .insert("optional_web_sources".into(), Value::from(enabled));
    }

    pub fn appearance(&self) -> Appearance {
        Appearance {
            theme: self.choice("theme", THEMES, "dark"),
            active_color: self.choice("active_color", COLORS, "yellow"),
            font: self.choice("font", FONTS, "Segoe UI"),
            font_size: self.num("font_size", 17.0).clamp(12.0, 34.0) as u32,
            opacity: self.num("opacity", 93.0).clamp(30.0, 100.0),
            transparent: self.bool_value("transparent", false),
            autohide: self.bool_value("autohide", true),
            snap: self.bool_value("snap", true),
        }
    }

    pub fn geometry(&self) -> Geometry {
        let pos = |key: &str| {
            self.values
                .get(key)
                .and_then(number)
                .filter(|v| *v >= f64::from(i32::MIN) && *v <= f64::from(i32::MAX))
                .map(|v| v as i32)
        };
        Geometry {
            x: pos("x"),
            y: pos("y"),
            width: self.num("width", 480.0).clamp(300.0, 32768.0) as u32,
            height: self.num("height", 340.0).clamp(220.0, 32768.0) as u32,
        }
    }

    pub fn set_appearance(&mut self, value: &Appearance) {
        for (key, v) in [
            ("theme", Value::from(value.theme.as_str())),
            ("active_color", Value::from(value.active_color.as_str())),
            ("font", Value::from(value.font.as_str())),
            ("font_size", Value::from(value.font_size)),
            ("opacity", Value::from(value.opacity)),
            ("transparent", Value::from(value.transparent)),
            ("autohide", Value::from(value.autohide)),
            ("snap", Value::from(value.snap)),
        ] {
            self.values.insert(key.into(), v);
        }
    }

    pub fn set_geometry(&mut self, value: &Geometry) {
        self.values
            .insert("x".into(), value.x.map(Value::from).unwrap_or(Value::Null));
        self.values
            .insert("y".into(), value.y.map(Value::from).unwrap_or(Value::Null));
        self.values.insert("width".into(), Value::from(value.width));
        self.values
            .insert("height".into(), Value::from(value.height));
    }

    pub fn saved_offset(&self, title: &str, artist: &str) -> f64 {
        self.values
            .get("offsets")
            .and_then(Value::as_object)
            .and_then(|m| m.get(&song_key(title, artist)))
            .and_then(number)
            .unwrap_or(0.0)
    }

    /// Remember a nonzero offset, maintaining insertion order and a 500-song limit.
    pub fn remember_offset(&mut self, title: &str, artist: &str, value: f64) {
        if title.is_empty() || !value.is_finite() {
            return;
        }
        let offsets = self
            .values
            .entry("offsets")
            .or_insert_with(|| Value::Object(Map::new()));
        if !offsets.is_object() {
            *offsets = Value::Object(Map::new());
        }
        let map = offsets
            .as_object_mut()
            .expect("offsets normalized to object");
        let key = song_key(title, artist);
        map.shift_remove(&key);
        if value.abs() >= 0.05 {
            let rounded = format!("{value:.1}").parse::<f64>().unwrap_or(value);
            map.insert(key, Value::from(rounded));
        }
        while map.len() > MAX_OFFSETS {
            if let Some(key) = map.keys().next().cloned() {
                map.shift_remove(&key);
            }
        }
    }
}

/// Retain pending state on a transient write failure; clear only after success.
pub fn persist_with_retry_flag(
    dirty: &mut bool,
    write: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let result = write();
    *dirty = result.is_err();
    result
}

#[cfg(test)]
mod retry_tests {
    use super::*;

    #[test]
    fn failed_write_preserves_dirty_state_and_retries_without_touching_legacy() {
        let dir = tempfile::tempdir().unwrap();
        let legacy = dir.path().join("legacy.json");
        std::fs::write(&legacy, r#"{"theme":"neon"}"#).unwrap();
        let settings = Settings::import_legacy(&legacy).unwrap();
        let path = dir.path().join("missing").join("settings.json");
        let mut dirty = true;
        assert!(persist_with_retry_flag(&mut dirty, || settings.save(&path)).is_err());
        assert!(dirty);
        assert!(!path.exists());
        std::fs::create_dir(path.parent().unwrap()).unwrap();
        persist_with_retry_flag(&mut dirty, || settings.save(&path)).unwrap();
        assert!(!dirty);
        assert_eq!(
            Settings::load(&path).unwrap().appearance(),
            settings.appearance()
        );
        assert_eq!(
            std::fs::read_to_string(legacy).unwrap(),
            r#"{"theme":"neon"}"#
        );
    }
}
