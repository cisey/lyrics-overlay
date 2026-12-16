//! Local, bounded diagnostic log. Callers must not include lyrics, keys or private metadata.
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
const MAX_BYTES: u64 = 300 * 1024;
const MAX_LINES: usize = 200;

pub struct Log {
    path: Option<PathBuf>,
    lines: VecDeque<String>,
}

impl Log {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path,
            lines: VecDeque::new(),
        }
    }

    pub fn record(&mut self, message: &str) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let clean: String = message
            .chars()
            .take(512)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let line = format!("{timestamp} {clean}");
        self.lines.push_back(line.clone());
        while self.lines.len() > MAX_LINES {
            self.lines.pop_front();
        }
        if let Some(path) = &self.path {
            let _ = append(path, &line);
        }
    }

    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(String::as_str)
    }
}

fn append(path: &Path, line: &str) -> io::Result<()> {
    if fs::metadata(path).is_ok_and(|m| m.len().saturating_add(line.len() as u64 + 1) > MAX_BYTES) {
        let backup = path.with_extension("log.1");
        match fs::remove_file(&backup) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        fs::rename(path, backup)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{line}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_rotation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("overlay.log");
        fs::write(&path, vec![b'x'; MAX_BYTES as usize]).unwrap();
        let mut log = Log::new(Some(path.clone()));
        log.record("hello\nworld");
        assert!(path.with_extension("log.1").exists());
        assert!(fs::read_to_string(&path).unwrap().contains("hello world"));
        for _ in 0..250 {
            log.record("test");
        }
        assert_eq!(log.lines().count(), MAX_LINES);
    }
}
