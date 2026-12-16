# Rust dependency advisory review

Evidence: https://github.com/cisey/lyrics-overlay/actions/runs/49778033014/job/153353672878
Locked baseline d0ea5eb, cargo-audit 0.23.0, 451 packages, 1651 advisory records. Exit 0; four allowed warnings, not zero findings.

| Advisory | Package | Classification | Lockfile direct reverse dependencies | Decision |
|---|---|---|---|---|
| RUSTSEC-2025-0057 | fxhash 0.2.1 | unmaintained | selectors | Track scraper/selectors upgrade, no fixed version reported. |
| RUSTSEC-2024-0370 | proc-macro-error 1.0.4 | unmaintained | glib-macros, gtk3-macros | Likely Linux-only GTK graph, confirm Windows target-specific tree. |
| RUSTSEC-2026-0192 | ttf-parser 0.25.1 | unmaintained | owned_ttf_parser | Font parsing path, inspect compatible GUI upgrades; not a vulnerability clearance. |
| RUSTSEC-2024-0429 | glib 0.18.5 | unsound | atk, cairo-rs, gdk, gdk-pixbuf, gio, gtk, libappindicator, pango | Patched >=0.20; confirm target graph before upgrading GTK stack. |

Do not ignore any advisory. Full lock includes other target platforms; target-specific Windows evidence required before concluding a package is absent from shipped binary. Installation of cargo-audit also reported yanked packages in its own tool lock; distinguish from application lock. Audit tool now pinned 0.23.0, record advisory DB revision. No SBOM or full reproducibility claim yet. No paid services.

Target-specific evidence added to the core workflow: Windows x64 normal/build dependency tree without dev dependencies. Classify each advisory using that exact resolved graph; no claim of absence before evidence. Full-lock audit remains separate and unchanged.

Core CI now emits `windows-dependency-review.json`, with exact package/version membership in the locked Windows normal/build graph. The report deliberately distinguishes target graph from exploitability, includes all four warnings, and checks that the graph actually contains the Windows GUI project. Full lock advisory audit still applies.

Separate `rust-clean-rebuild.yml` compares two fully clean, locked Windows x64 release builds on the same runner and identical target path, records SHA256/size/toolchain/image/lock digest, fails if unequal. This is a narrow reproducibility check; it is not proof of cross-machine reproducibility, and no result is claimed yet. The full dependency metadata and target tree remain evidence, not a formal SBOM.

### Observed Windows target graph
Run 49783973620, job 153374131299: fxhash 0.2.1 and ttf-parser 0.25.1 present, proc-macro-error 1.0.4 and glib 0.18.5 absent. Independently repeated in 49783667929 job 153373089432. The two remaining warnings are unmaintained classifications, not known exploitable vulnerability claims. Do not suppress them or claim security clearance; reassess maintained compatible scraper/font alternatives before production. No dependency replacements made without testing. Clean rebuild 49784458599 pending.

Clean rebuild 49784458599 failed on raw SHA256 inequality at equal byte length. Added Windows-only /Brepro and /PDBALTPATH linker flags and raw PE diagnostic comparison; no postprocessing and no security or reproducibility clearance. See AUDIT_REMEDIATION.md for exact evidence. New build pending.

347e5fa clean rebuild 49787717074 succeeded: identical raw hashes, 0 differing bytes on same runner and target path. Packaged EXE differs in digest and size from explicit-target rebuild output, so packaged EXE reproducibility and cross-machine reproducibility remain unproven. See SECOND_AUDIT_HANDOFF.md. Two Windows maintenance advisories remain open.

### Target-specific license inventory
Added separate `rust-license-inventory.yml` to derive the exact Windows normal/build graph from Cargo.lock, join name/version to Cargo metadata, collect declared license identifiers and available license/notice files with hashes, preserve the lock and source commit, and report missing declarations/files. Unknown/ambiguous graph members fail rather than disappear. Includes build-only dependencies; not a formal SBOM or complete distribution clearance. The inventory is separate from the package so incomplete third-party notice evidence is not represented as final compliance. First result pending. Existing core/mutation/rebuild jobs not retriggered by this tools-only change.
