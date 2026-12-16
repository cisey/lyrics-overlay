#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod desktop;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    if let Some(flag) = args.next() {
        if flag != "--self-test" {
            return Err("unknown argument".into());
        }
        let output = args.next().ok_or("self-test requires an output path")?;
        if args.next().is_some() {
            return Err("unexpected self-test argument".into());
        }
        return Ok(lyrics_overlay_core::self_test::run(
            std::path::Path::new(&output),
        )?);
    }
    #[cfg(windows)]
    {
        desktop::run()
    }
    #[cfg(not(windows))]
    {
        eprintln!("Lyrics Overlay desktop requires Windows 10/11.");
        Ok(())
    }
}
