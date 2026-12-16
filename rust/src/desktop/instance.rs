//! Per-user Rust instance guard. The OS releases the file lock on process exit.
use std::{
    env,
    fs::{self, File, OpenOptions},
    io,
};

pub fn acquire() -> io::Result<File> {
    let root = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("USERPROFILE"))
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "User data directory unavailable")
        })?;
    let dir = std::path::PathBuf::from(root).join("LyricsOverlayRust");
    fs::create_dir_all(&dir)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("instance.lock"))?;
    fs2::FileExt::try_lock_exclusive(&file)?;
    Ok(file)
}
