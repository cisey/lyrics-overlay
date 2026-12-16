"""Validate the actual staged Windows preview before upload; no GUI claims."""
import argparse
import hashlib
import json
from pathlib import Path
import struct

EXPECTED = {
    "lyrics-overlay.exe", "SHA256SUMS.txt", "README.txt",
    "Cargo.lock", "dependency-tree.txt", "release-self-test.json", "LICENSE",
}
CHECKS = {
    "lrc", "duration-generation", "stale-response", "playback-index",
    "manual-cache-isolation", "cache-roundtrip",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify(root, built_exe=None, rebuild_report=None):
    preview = root / "preview"
    require({p.name for p in preview.iterdir()} == EXPECTED, "unexpected package contents")
    require(all(p.is_file() and not p.is_symlink() for p in preview.iterdir()),
            "package entries must be regular files")
    exe = (preview / "lyrics-overlay.exe").read_bytes()
    require(len(exe) >= 64 and exe[:2] == b"MZ", "missing DOS header")
    pe = struct.unpack_from("<I", exe, 0x3C)[0]
    require(64 <= pe <= len(exe) - 94, "invalid PE header offset")
    require(exe[pe:pe + 4] == b"PE\0\0", "missing PE signature")
    require(struct.unpack_from("<H", exe, pe + 4)[0] == 0x8664, "not x64")
    require(struct.unpack_from("<H", exe, pe + 20)[0] >= 70, "truncated optional header")
    require(struct.unpack_from("<H", exe, pe + 24)[0] == 0x20B, "not PE32+")
    require(struct.unpack_from("<H", exe, pe + 24 + 68)[0] == 2, "not GUI subsystem")
    digest = hashlib.sha256(exe).hexdigest()
    require((preview / "SHA256SUMS.txt").read_text().strip() ==
            f"{digest}  lyrics-overlay.exe", "EXE digest mismatch")
    built_exe = built_exe or root / "target/release/lyrics-overlay.exe"
    require(exe == built_exe.read_bytes(),
            "staged EXE differs from built executable")
    for name in ("Cargo.lock", "dependency-tree.txt", "release-self-test.json"):
        require((preview / name).read_bytes() == (root / name).read_bytes(),
                f"{name} differs from original evidence")
    require((preview / "LICENSE").read_bytes() == (root.parent / "LICENSE").read_bytes(),
            "project license differs from source")
    if rebuild_report is not None:
        evidence = json.loads(rebuild_report.read_text(encoding="utf-8-sig"))
        require(evidence["identical"] is True and len(evidence["results"]) == 2,
                "clean rebuild did not pass")
        require(all(row["sha256"] == digest and row["bytes"] == len(exe)
                    for row in evidence["results"]), "preview differs from clean rebuild")
    report = json.loads((preview / "release-self-test.json").read_text())
    require(report["status"] == "passed", "self-test failed")
    require(report["mode"] == "offline-core", "incorrect self-test mode")
    require(isinstance(report["checks"], list) and len(report["checks"]) == len(CHECKS)
            and set(report["checks"]) == CHECKS, "incorrect self-test check set")
    require(report["windows_gui_tested"] is False and report["live_network_tested"] is False,
            "self-test scope overstated")
    print(f"Verified Windows x64 GUI PE, {len(exe)} bytes, SHA256 {digest}")
    return digest


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--built-exe", type=Path)
    parser.add_argument("--rebuild-report", type=Path)
    args = parser.parse_args()
    verify(Path(__file__).resolve().parents[1], args.built_exe, args.rebuild_report)
