# Lyrics Overlay Rust core (work in progress)

This is an experimental Rust desktop port; not yet validated on an interactive Windows desktop.
The Python application remains available unchanged at repository root.

Implemented: title normalization and query generation, LRC/JSON parsing, plain-text timing, media clock and live line index. Also implemented: candidate selection, bounded cache, validated settings and generation-tagged search state. First four provider adapters and bounded async search implemented (LRCLIB, NetEase, KuGou, QQ Music); mock tests only, live service compatibility unverified. Optional adapters: Musixmatch with authorized API key, Megalobiz and Genius public web lookup (opt-in via SearchEngine::with_optional_sources). Live access not verified. Added Windows GSMTC polling and platform-independent controller; real Windows media session behavior remains unverified. Remaining: GUI, worker integration, tray, release packaging and differential verification.

Run from the repository root:

```sh
cargo test --manifest-path rust/Cargo.toml --all-targets
cargo test --manifest-path rust/Cargo.toml --doc
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```

Requires Rust 1.80+ (LazyLock); current stable recommended. No actual lyrics are bundled; tests use synthetic fixtures. Deliberate differences: malformed/nonfinite time values are discarded, and scroll offsets saturate rather than overflow. Full parity is not yet verified.

Windows interactive diagnostic (not a GUI): `cargo run --manifest-path rust/Cargo.toml --example media_probe`. Play/pause/seek in Spotify or a browser during the probe. The probe prints local media metadata; it does not upload it.

## Windows desktop preview

```sh
cargo run --manifest-path rust/Cargo.toml --bin lyrics-overlay --release
```

A first overlay preview connects media detection, search workers, lyrics, offset controls and appearance settings. Uses separate %LOCALAPPDATA%/LyricsOverlayRust storage; legacy files are never overwritten. Not yet release-ready: tray, snapping, single instance, logs and actual Windows validation pending. No paid service required. Optional web sources can be enabled in settings; optional authorized Musixmatch API key via MUSIXMATCH_API_KEY.

### Experimental Windows preview artifact
After a successful Windows CI job, download `lyrics-overlay-rust-windows-preview` from the relevant GitHub Actions run (GitHub sign-in may be required). Extract and verify SHA256SUMS.txt. This is unsigned experimental software, not a production release. Tray Show/Hide/Exit, per-user Rust instance locking and current-session diagnostic viewer are included but await interactive validation. Diagnostics are local and rotate at 300 KiB. Python runs independently; no Python files are overwritten.

Multi-monitor placement now uses real display bounds, supports negative positions, and includes optional edge snapping and off-screen recovery. It uses full screen bounds, not the taskbar work area; mixed DPI and physical-monitor behavior still need testing.

### Performance measurements
Run `python rust/tests/benchmark_core.py` from the repository root with Python and stable Rust installed. The synthetic fixture comparison must pass before benchmarking; the output records seven warmed samples in rust/benchmark-results.json. It is not a GUI or live-network benchmark. CI publishes the same report by OS.

For interactive Windows desktop measurements, open each edition separately, warm it up, find its PID in Task Manager and run from the repository root:

```powershell
.\rust\tools\measure-desktop.ps1 -ProcessId 1234 -Edition Rust -Scenario Playing -Seconds 60 -OutputPath desktop-measurement-rust.json
```

Repeat with Python and the same player, song, display and window settings. Measure Idle, Playing and Paused separately; repeat each at least three times. This measures sampled process CPU and memory, not GPU memory or startup time. No performance improvement is assumed before measurement.
