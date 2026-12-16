# Lyrics Overlay — Rust migration

Status: incremental Rust core and provider implementation. Initial core CI verified; full desktop parity, real provider connectivity and benchmarks remain unverified.
Baseline: Python v1.6, main commit 5cf7e5d810c4881a4446b470895405194887f4a2.
Reference: https://github.com/google/skills/tree/main/skills/developers/migrate-to-rust (skill v1.0.1).

## 1. Scope and baseline
Preserve the existing Python release on main. Develop on rust-migration, with the Rust workspace under rust/ until parity is proven. Windows 10/11 x64 first; no paid API, accounts, analytics or required Python runtime in the finished application. MIT license retained.
Legacy preparation: `python -m pip install -r requirements.txt`; optional `python -m pip install syncedlyrics`.
Legacy test: `python -m unittest discover -s tests -v`.
Legacy app: `python lyrics_overlay.pyw`.
Working directory: isolated clone of cisey/lyrics-overlay at the baseline commit. Use Windows for application runs; isolate USERPROFILE/test files and do not run the GUI or install external dependencies before the skill's baseline execution gate.
Record startup, idle/playing CPU, working set/private memory, search latency, UI responsiveness and release executable size under comparable Windows hardware and workloads. Separate network time from core performance. No measurements claimed.

## 2. Architecture
- Rust library with forbid(unsafe_code): text normalization (including Turkish), query generation, LRC and Musixmatch JSON parsing, credit removal, estimated timing, candidate ranking, alternative deduplication, media clock and state transitions.
- Windows executable: evaluate windows crate GSMTC bindings, eframe/egui native overlay (transparent frameless always-on-top), tray-icon. Spike native capabilities and measure GPU/CPU costs before finalizing UI stack; dependencies can internally use unsafe, application code should not. Any unavoidable native bridge needs explicit justification and isolation.
- reqwest with bounded timeouts, serde/serde_json for HTTP and persistence; asynchronous workers with generation IDs/cancellation, no stale search result may overwrite a new song. Avoid holding locks across I/O.
- Provider trait: LRCLIB, NetEase, KuGou, QQ Music, Musixmatch, optional Megalobiz and Genius. Preserve matching and fallback order; no Python subprocess in final app. Use mock HTTP for tests, document unsupported providers explicitly, no rate-limit bypass.
- Isolated Rust data paths initially. Read legacy settings/cache without modifying original; preserve unknown fields where feasible, validate entries, atomic replacement on Windows and recover safely from corruption. Preserve 300-song cache and 500-song offset limits.

## 3. Feature parity checklist
- [ ] Existing unit tests ported and differential fixtures captured (synthetic lyrics only).
- [ ] Automatic Windows media detection, playback/pause/seek and session changes.
- [ ] All seven provider adapters, synced and estimated timing fallbacks.
- [ ] Manual search, Auto cache bypass and >600-second override, Next/deep search, 12 alternatives.
- [ ] LRC offsets, per-song offsets +/-0.5s and +/-5s, click-to-sync, scroll with 8-second return.
- [ ] Nine themes, eight active line colors, six fonts, five sizes.
- [ ] Transparent outlined text, opacity 30–100%, auto-hide controls, resize and drag, multi-monitor edge snapping and DPI.
- [ ] Tray Show/Hide/Exit, single instance, log viewer and rotation, persistent geometry and appearance.
- [ ] Windows 10/11 manual acceptance and no-Python executable.

## 4. Implementation and verification
Port pure domain code first, then storage, providers and Windows media, then GUI and packaging. Use small modules and tests. Compare Python vs Rust on deterministic fixtures (exact lines, ordering and discrete state; floating timestamp tolerance 1e-6 seconds). Add property tests for malformed LRC, Unicode, timestamps, cache bounds and stale worker responses. CI: Windows runner cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test --all-targets, cargo test --doc, cargo build --release. Target high branch coverage for domain modules (95% aspirational); report actual coverage, do not claim UI coverage from core tests. No merging until functional parity and user acceptance.
Review possible bugs during port: malformed/nonfinite timestamps, stale worker completion, corrupted cache/settings, provider timeouts, screen geometry on negative-coordinate monitors, high-DPI and sleep/resume. These are review targets, not confirmed bugs.

## 5. Optimization
Use Google skill's telemetry ledger for actual engineering runs. Its PRNG/SoA/SIMD stages are aimed at numerical workloads and do not fit this small I/O/UI-driven app unless profiling proves a need. Mark them not applicable, not completed. Use deterministic fixtures rather than random simulation seeds. Evaluate event-driven repaint, bounded polling, cancellation, binary size, release LTO and optionally PGO only after measuring. Record failed tests and fixes with maximum five iterations per phase. Publish actual before/after metrics and infographic only from measured data.

## 6. Release and rollback
Create a Windows x64 release artifact in GitHub Actions; no automatic publication or main replacement during migration. Verify exe on clean Windows without Python, archive legacy version, provide checksum and bilingual usage/privacy documentation. Keep Python version as fallback until approved. Record each milestone and unresolved gap in this document.

## Progress
- Source inventory: README, requirements, Python source structure and offline test source reviewed.
- Baseline branch identified and rust-migration branch created.
- Plan committed; implementation, execution, CI, Windows validation and benchmarking remain pending.

### Core port — d2ef9dfc
- Added `rust/Cargo.toml`, safe Rust library, lyrics/matching/playback modules and deterministic/property test source.
- No local Rust toolchain or GitHub network access in execution container; build/test not yet run. GitHub Actions verification is the next gate.
- Candidate ranking, cache, state and providers are not ported yet. No Windows UI or exe yet.

### Candidate selection and cache
- Added typed candidates, legacy confidence tiers, duration checks, alternative deduplication and 12-result cap, plus tests.
- Added bounded 300-song cache, 60-second mismatch rejection, read-only legacy import, versioned Rust JSON and atomic replacement with explicit corrupt-file error.
- First core CI run 49651815343: Linux tests, doc tests, Clippy and release build passed; Windows still running at time of writing. New modules not yet verified by CI.
- Application integration, settings, providers, and native overlay remain pending. No benchmark, differential or coverage claims.

### Settings and search state
- First core CI run 49651815343 completed successfully on Windows and Linux (tests, doc tests, Clippy, release library build).
- Added read-only legacy settings import, validated appearance/geometry, atomic persistence, unknown-field preservation and per-song offsets capped at 500 on update.
- Added generation-tagged single-owner search state, cache/Auto/manual/long-track behavior, bounded alternatives, deduplicated deep search, stale/duplicate worker response protection and 8-second browsing return.
- Added regression test source. New code not yet verified by CI; provider workers and native GUI are not connected. Click-to-sync UI, log, actual cancellation and Windows runtime acceptance remain pending. No benchmark or full parity claims.

### Provider infrastructure and first four sources
- Implemented reqwest HTTPS-only transport (4 MiB response limit, per-request timeout, bounded redirects, JSON/JSONP parsing without execution); async provider interface and two-stage search with 10-second deadline per stage, early success and cancellation by dropping/aborting tasks.
- Ported LRCLIB, NetEase, KuGou and QQ Music using existing endpoints and ranking rules. No insecure HTTP fallback for KuGou. Unofficial interfaces may fail or change. No live requests made, no real lyrics bundled.
- Added synthetic mocked transport tests for all four adapters, quick/deep search, deadline and failure handling. New code not yet compiled/tested in CI. Previous settings/state CI Linux passed; Windows pending at observation time.
- Musixmatch, Megalobiz, Genius, desktop integration and real service validation remain pending. Do not claim seven-provider parity. Search timing is intentionally bounded to two 10-second stages rather than the legacy potentially unbounded sequential primary search; late responses can be omitted.

### Optional provider adapters
- Added Musixmatch official API adapter requiring an authorized user-supplied key (not bundled, not mandatory, no paid subscription required by base app). Legacy musicxmatch-api depends on extracted web signatures and its inspected upstream source lacks get_subtitle; do not replicate this fragile mechanism. Reference: https://github.com/Strvm/musicxmatch-api/blob/main/src/musicxmatch_api/main.py and https://github.com/musixmatch/musixmatch-sdk.
- Added opt-in Megalobiz and Genius HTML adapters using public endpoints and bounded HTTPS transport, no copied tracking cookies, no challenge bypass. Reference behavior: https://github.com/moehmeni/syncedlyrics/tree/master/syncedlyrics/providers. Both remain unverified candidate sources. Site changes/access restrictions may prevent use; no live access tested.
- SearchEngine::with_optional_sources enables these adapters; default engine still uses four account-free sources. Optional adapters share the fallback deadline rather than a separate legacy final stage. UI preference integration remains pending.
- Added synthetic fixtures; CI not yet verified for this commit. Windows media/GUI/EXE and comparative benchmarking still pending.

### Windows media integration and controller
- Added Windows-only windows-rs 0.62.2 GSMTC adapter using RequestAsync, current session, media properties, timeline and playback status; 500ms polling, bounded API timeouts, retry and latest-value channel. No direct unsafe application code.
- Added pure timeline correction, monotonic extrapolation capped after three seconds, pause/seek and session change handling. Controller links media, state, cache and settings, invalidates stale searches on disconnect, supports manual/Auto and click-to-sync (legacy 0.3s lead). Fixed default opacity to legacy 93%.
- Added synthetic media/controller tests and Windows diagnostic example (cargo run --example media_probe). Real Windows playback not exercised here; CI compiles Windows code but cannot verify desktop media sessions. Native worker scheduling/cancellation and GUI remain pending. Same player/title/artist identifies a track; repeated title with different recording in same player is not independently detected yet.
- Prior state/settings CI run 49652597544 passed on both platforms. Provider CI still running at observation time. New media code not yet CI-verified. No actual playback or performance measurement claimed.

### First desktop overlay preview
- Added Windows-only eframe 0.31.1 executable, frameless/topmost transparent-capable window, lyric display with five rows, manual/Auto/Next, offset controls, click-to-sync, wheel browsing, theme and color choices, five sizes, six locally installed fonts with fallback, settings panel, minimize/exit and resize grip.
- Connected controller to media watch receiver and Tokio provider worker, cancels superseded searches and persists cache/offsets. Optional web sources are opt-in; Musixmatch key is supplied by environment only. Rust files in LOCALAPPDATA/LyricsOverlayRust; first-run legacy import is read-only and corrupt files disable writes instead of being overwritten.
- Default look based on legacy colors, not an exact pixel recreation. Opacity applies to lyric text and panel (not whole native window); outline/auto-hide/drag/resize/geometry need actual Windows testing. Edge snapping, system tray, single instance, logging, artifact packaging, UI polish, legacy differential tests and measured performance pending. No claim of complete or tested desktop application. CI will compile Windows binary; Linux binary is a platform message stub.
- Previous four-provider CI 49653005428 passed Windows/Linux; optional providers CI Linux passed, Windows pending at time of writing. Media and UI CI results not yet verified.

### Tray, instance guard, diagnostics and preview artifact
- Added Windows tray Show/Hide/Exit with GUI wake-up, minimize fallback when tray creation fails, per-user OS file lock held before legacy data import, bounded local diagnostics (300 KiB + one backup, 200 current-session lines), in-app viewer and geometry writes only when changed.
- Single-instance scope is Rust edition per data directory; Python remains independent. No song names, lyric contents, URLs or API keys in diagnostics. Existing log files are not loaded in viewer; current session only. File write errors are best-effort. Hidden-window event processing and tray restoration require interactive Windows validation.
- CI uploads experimental Windows EXE and SHA-256 after successful Windows test/lint/release build; no public release, unsigned preview, 14-day retention. No artifact verified yet. Multi-monitor snap, visual parity, runtime checks, lock error user notification and performance measurement remain pending.

### Multi-monitor placement
- Added pure physical-pixel geometry helper: largest-overlap monitor selection, nearest-monitor recovery, optional 16-logical-point snap, negative coordinates, invalid/oversized bounds handling; added unit tests.
- Windows display enumeration via display-info 0.5.10; eframe points converted using current pixels_per_point, snap after movement settles, periodic off-screen recovery, checkbox persisted in existing settings. Full display bounds rather than taskbar-excluded work area; mixed-DPI monitor movement and hidden window recovery need manual acceptance. No new direct unsafe code.
- Media/controller CI 49653654045 passed Windows and Linux. Seven-provider CI 49653392607 passed both platforms. Desktop/tray/artifact CI still pending at time of observation. No EXE artifact or actual screen behavior verified yet.

### Validation and corrective pass
- First desktop CI 49654062319: Windows unit/integration and doc tests passed; Clippy rejected suspicious assignment formatting in desktop/mod.rs, preventing release build. Corrected spacing without suppressing lint. Linux passed. Tray and monitor CI remain pending.
- Fixed Next skipping the first alternative when auto-selection found no usable result; added regression test. Explicitly skip non-object entries in synced JSON.
- Added offline cross-language differential probe and Python fixture driver (normalization, title parsing, matching, LRC, JSON, estimated timing, playback index and candidate ranking). CI now runs existing Python unittest suite in isolated temporary home and compares synthetic fixtures at 1e-6 numeric tolerance. No network or GUI requested by the fixture driver. New verification not yet run; no parity percentage claimed. Existing Python source unchanged. No benchmark or artifact confirmed yet.

### Performance measurement infrastructure
- Added release-mode Rust and warmed Python synthetic workload benchmark with seven samples of 100 identical fixture batches; median wall time, environment, commit and raw samples saved as JSON. Output equivalence is checked before measurement. Includes fixture dispatch and result construction, excludes compile, startup, network and GUI. CI uploads separate Windows/Linux reports after tests and release build. No measured speedup claimed yet.
- Added opt-in PowerShell desktop sampler for an existing PID (idle, playing, paused), measuring sampled working set/private bytes and total-machine-normalized CPU. It does not start/stop the app or access media. Compare on the same hardware, player, song, window size/theme and state; warm up before sampling, repeat at least three times. Actual Windows desktop metrics still need an interactive user session. No profiling/PGO until measurements justify it.
- Previous corrected build 49655117220 had Windows/Linux unit and doc tests successful; differential and release results pending at observation. Main remains unchanged.

### Preview acceptance gate
- Added [Windows preview acceptance checklist and download instructions](WINDOWS_RUST_PREVIEW_TEST.md). Includes SHA-256 integrity check, unsigned preview warning, Python isolation, smoke tests, detailed GUI/provider/storage matrix and performance sampling conditions. All manual tests explicitly pending.
- Prior Windows desktop runs 49654062319, 49654407136 and 49654704433 failed at the same Clippy suspicious-assignment formatting lint, before release packaging. Fix is in 90863be; its Linux differential tests and Clippy are verified, Windows unit/doc tests passed, later Windows gates still pending at observation. Benchmark commit c894e8e CI running; no artifact present at initial check. No new source changes in this documentation commit.

### First measured benchmark and explicit no-merge gate
- CI run 49655419398, Ubuntu job 152939319096: all checks passed, legacy Python 12/12 tests, differential fixtures 78/78. Seven warmed samples of 100 batches of 78 fixtures: Python median 0.03920955099999901 s, Rust release median 0.006334691 s, ratio 6.189654870300542 (83.84% elapsed-time reduction). Source: https://github.com/cisey/lyrics-overlay/actions/runs/49655419398/job/152939319096. Raw JSON artifact 16932484155 (14-day retention). This is a synthetic core workload only, not GUI/CPU/RAM/startup/network performance; Windows benchmark and interactive acceptance pending.
- User explicitly prohibited merging into main before personally testing on their PC and subsequently giving explicit approval. All changes stay on rust-migration. No automatic merge, main modification or production release even if CI succeeds. main confirmed at 5cf7e5d810c4881a4446b470895405194887f4a2.

### First successful Windows preview
- CI 49655419398 (source c894e8e39538b7b6ad507a3a6821b9b7aa1acd23): Windows and Ubuntu both successful, including unit/doc tests, legacy Python 12/12, differential 78/78, Clippy, release build and offline benchmark. Windows job 152939318153.
- Verified non-expired artifact 16934163053, lyrics-overlay-rust-windows-preview, ZIP size 4,992,637 bytes, expiration 2026-12-29 21:55:49 UTC. Download: https://github.com/cisey/lyrics-overlay/actions/runs/49655419398/artifacts/16934163053. Includes EXE and generated SHA256SUMS.txt; unsigned experimental preview, no clean Windows runtime validation. ZIP digest from CI: 8fb3bb11297e264c7f891bca396491608393417fce7f577d3b85adc606f7c766 (not the EXE digest).
- Windows synthetic benchmark: Python median 0.05083609999996952 s, Rust 0.0135869 s, ratio 3.7415525248562598; raw artifact 16934873746. Linux results above. Same 78 fixtures x100 per sample, seven samples; does not establish desktop CPU/RAM or live network speedup.
- Acceptance gate: user must test the EXE on their PC and explicitly approve before merging. Main verified unchanged at 5cf7e5d810c4881a4446b470895405194887f4a2. No further source changes until feedback unless separately requested.

### Independent audit remediation
See [AUDIT_REMEDIATION.md](AUDIT_REMEDIATION.md). LO-01/02 code fixes and regression tests, LO-04 origin restrictions and LO-10 write retry implemented; unverified until CI. Remaining findings explicitly open. No main merge.

LO-03: provider response shape checks and partial progress channel, bounded cancellation, partial failure UI, KuGou/Musixmatch retry. New regression tests; CI and live checks pending. See audit remediation ledger.

Third corrective pass: deterministic bounded fallback, deep variant traversal, lyric fitting/full hover and formatting/lock preparation workflow. See AUDIT_REMEDIATION.md. Linux previous regression tests passed, Clippy issue corrected. Current CI pending.

Locked/format baseline: imported CI-generated Cargo.lock and rustfmt sources from preparation run 49777169439, pinned Rust 1.100.1 and required formatting and locked checks. Added dependency evidence and RustSec workflow. New results pending.

Release acceptance pass: locked baseline succeeded on Linux and Windows test/lint; RustSec warnings recorded in DEPENDENCY_REVIEW.md. Added automatic cache metadata revalidation, offline executable self-test and package validation; results pending. Main untouched.

Added real disk retry regression for LO-10 and independent targeted mutation workflow for LO-09. CI results pending. No main merge.

347e5fa Windows/Linux core acceptance and same-runner clean rebuild passed. Full evidence, explicit limitations and second independent audit instructions: [SECOND_AUDIT_HANDOFF.md](SECOND_AUDIT_HANDOFF.md). No production approval or main merge.
