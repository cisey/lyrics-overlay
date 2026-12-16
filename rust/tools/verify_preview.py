"""Validate actual staged Windows preview bytes before upload; no GUI claims."""
import hashlib
import json
from pathlib import Path
import struct

root = Path(__file__).resolve().parents[1]
preview = root / "preview"
expected = {
    "lyrics-overlay.exe", "SHA256SUMS.txt", "README.txt",
    "Cargo.lock", "dependency-tree.txt", "release-self-test.json",
}
assert {p.name for p in preview.iterdir()} == expected
exe = (preview / "lyrics-overlay.exe").read_bytes()
assert exe[:2] == b"MZ"
pe = struct.unpack_from("<I", exe, 0x3C)[0]
assert exe[pe:pe + 4] == b"PE\0\0"
assert struct.unpack_from("<H", exe, pe + 4)[0] == 0x8664
assert struct.unpack_from("<H", exe, pe + 24)[0] == 0x20B
assert struct.unpack_from("<H", exe, pe + 24 + 68)[0] == 2
digest = hashlib.sha256(exe).hexdigest()
assert (preview / "SHA256SUMS.txt").read_text().strip() == f"{digest}  lyrics-overlay.exe"
assert (preview / "Cargo.lock").read_bytes() == (root / "Cargo.lock").read_bytes()
assert (preview / "dependency-tree.txt").read_bytes() == (root / "dependency-tree.txt").read_bytes()
report = json.loads((preview / "release-self-test.json").read_text())
assert report["status"] == "passed"
assert report["mode"] == "offline-core"
assert set(report["checks"]) == {
    "lrc", "duration-generation", "stale-response", "playback-index",
    "manual-cache-isolation", "cache-roundtrip",
}
assert report["windows_gui_tested"] is False
assert report["live_network_tested"] is False
print(f"Verified Windows x64 GUI PE, {len(exe)} bytes, SHA256 {digest}")
