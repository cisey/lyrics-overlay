//! Bounded song cache with legacy JSON import and atomic Rust-side storage.
use crate::{candidates::Candidate, lyrics::Line};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufReader, BufWriter, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub const CACHE_MAX: usize = 300;
const FORMAT_VERSION: u32 = 1;

/// Python-compatible song key.
pub fn song_key(title: &str, artist: &str) -> String {
    format!("{title} | {artist}")
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Cache {
    entries: VecDeque<(String, Candidate)>,
}

#[derive(Serialize, Deserialize)]
struct DiskCache {
    version: u32,
    cache: Cache,
}

#[derive(Deserialize)]
struct LegacyCandidate {
    source: String,
    name: String,
    artist: String,
    duration: f64,
    sim: f64,
    times: Vec<f64>,
    lines: Vec<String>,
    plain_lines: Vec<String>,
    verified: bool,
}

impl LegacyCandidate {
    fn into_candidate(self) -> Option<Candidate> {
        if self.times.len() != self.lines.len() {
            return None;
        }
        let c = Candidate {
            source: self.source,
            name: self.name,
            artist: self.artist,
            duration: self.duration,
            sim: self.sim,
            synced: self
                .times
                .into_iter()
                .zip(self.lines)
                .map(|(time, text)| Line { time, text })
                .collect(),
            plain_lines: self.plain_lines,
            verified: self.verified,
        };
        c.valid().then_some(c)
    }
}

fn invalid(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

impl Cache {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Ignore a cached recording if its duration differs by more than 60 seconds.
    pub fn get(&self, title: &str, artist: &str, duration: f64) -> Option<&Candidate> {
        let key = song_key(title, artist);
        let (_, c) = self.entries.iter().find(|(k, _)| k == &key)?;
        if duration > 0.0 && c.duration > 0.0 && (duration - c.duration).abs() > 60.0 {
            return None;
        }
        Some(c)
    }

    /// Update insertion order, retaining at most the 300 most recently saved songs.
    pub fn put(&mut self, title: &str, artist: &str, mut candidate: Candidate) {
        if title.is_empty() || !candidate.valid() {
            return;
        }
        for line in &mut candidate.synced {
            // Python cache stores two decimal places.
            line.time = format!("{:.2}", line.time).parse().unwrap_or(line.time);
        }
        self.put_key(song_key(title, artist), candidate);
    }

    fn put_key(&mut self, key: String, candidate: Candidate) {
        self.entries.retain(|(k, _)| k != &key);
        self.entries.push_back((key, candidate));
        while self.entries.len() > CACHE_MAX {
            self.entries.pop_front();
        }
    }

    /// Clear the in-memory cache. Save afterwards to persist the change.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Import the old Python cache without modifying its file. Invalid entries are skipped.
    pub fn import_legacy(path: &Path) -> io::Result<Self> {
        let entries: serde_json::Map<String, serde_json::Value> =
            serde_json::from_reader(BufReader::new(File::open(path)?)).map_err(invalid)?;
        let mut cache = Self::default();
        for (key, value) in entries {
            if let Ok(raw) = serde_json::from_value::<LegacyCandidate>(value) {
                if let Some(c) = raw.into_candidate() {
                    cache.put_key(key, c);
                }
            }
        }
        Ok(cache)
    }

    /// Load the Rust-side cache. Missing file is empty; corrupt data is an explicit error.
    pub fn load(path: &Path) -> io::Result<Self> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let disk: DiskCache = serde_json::from_reader(BufReader::new(file)).map_err(invalid)?;
        if disk.version != FORMAT_VERSION {
            return Err(invalid("unsupported cache version"));
        }
        let mut cache = Self::default();
        for (key, c) in disk.cache.entries {
            if c.valid() {
                cache.put_key(key, c);
            }
        }
        Ok(cache)
    }

    /// Atomically replace the Rust cache using a temporary file in the same directory.
    /// Caller must supply a dedicated Rust path, not the Python cache path.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = NamedTempFile::new_in(parent)?;
        {
            let mut writer = BufWriter::new(temp.as_file_mut());
            serde_json::to_writer(
                &mut writer,
                &DiskCache {
                    version: FORMAT_VERSION,
                    cache: self.clone(),
                },
            )
            .map_err(invalid)?;
            writer.flush()?;
        }
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| e.error)?;
        Ok(())
    }
}
