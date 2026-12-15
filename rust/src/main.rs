#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod desktop;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    desktop::run()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Lyrics Overlay desktop requires Windows 10/11.");
}
