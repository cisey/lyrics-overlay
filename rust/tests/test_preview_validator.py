"""Synthetic malformed package tests, not evidence of actual Windows execution."""
import hashlib
import json
from pathlib import Path
import struct
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from verify_preview import CHECKS, verify


class PreviewValidatorTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name) / "rust"
        self.preview = self.root / "preview"
        self.preview.mkdir(parents=True)
        (self.root.parent / "LICENSE").write_text("MIT fixture", encoding="utf-8")
        (self.preview / "LICENSE").write_bytes((self.root.parent / "LICENSE").read_bytes())
        (self.root / "target/release").mkdir(parents=True)
        # Minimal header fixture exercises the parser, not the Windows loader.
        exe = bytearray(512)
        exe[:2] = b"MZ"
        struct.pack_into("<I", exe, 0x3C, 64)
        exe[64:68] = b"PE\0\0"
        struct.pack_into("<H", exe, 68, 0x8664)
        struct.pack_into("<H", exe, 84, 240)
        struct.pack_into("<H", exe, 88, 0x20B)
        struct.pack_into("<H", exe, 156, 2)
        self.write_exe(exe)
        self.write_report()
        for name in ("Cargo.lock", "dependency-tree.txt"):
            (self.root / name).write_text("fixture", encoding="utf-8")
            (self.preview / name).write_bytes((self.root / name).read_bytes())
        (self.preview / "README.txt").write_text("fixture", encoding="utf-8")

    def write_exe(self, data):
        (self.preview / "lyrics-overlay.exe").write_bytes(data)
        (self.root / "target/release/lyrics-overlay.exe").write_bytes(data)
        (self.preview / "SHA256SUMS.txt").write_text(
            hashlib.sha256(data).hexdigest() + "  lyrics-overlay.exe\n",
            encoding="ascii",
        )

    def write_report(self, **changes):
        report = dict(status="passed", mode="offline-core", checks=sorted(CHECKS),
                      windows_gui_tested=False, live_network_tested=False)
        report.update(changes)
        data = json.dumps(report)
        for directory in (self.root, self.preview):
            (directory / "release-self-test.json").write_text(data, encoding="utf-8")

    def test_valid_header_fixture(self):
        self.assertEqual(len(verify(self.root)), 64)

    def test_modified_exe(self):
        p = self.preview / "lyrics-overlay.exe"
        p.write_bytes(p.read_bytes() + b"corrupt")
        with self.assertRaisesRegex(ValueError, "digest mismatch"):
            verify(self.root)

    def test_wrong_architecture_with_matching_hash(self):
        exe = bytearray((self.preview / "lyrics-overlay.exe").read_bytes())
        struct.pack_into("<H", exe, 68, 0x14C)
        self.write_exe(exe)
        with self.assertRaisesRegex(ValueError, "not x64"):
            verify(self.root)

    def test_out_of_bounds_pe_pointer(self):
        exe = bytearray((self.preview / "lyrics-overlay.exe").read_bytes())
        struct.pack_into("<I", exe, 0x3C, 0xFFFFFF00)
        self.write_exe(exe)
        with self.assertRaisesRegex(ValueError, "invalid PE header offset"):
            verify(self.root)

    def test_swapped_exe_with_matching_hash(self):
        p = self.root / "target/release/lyrics-overlay.exe"
        p.write_bytes(p.read_bytes() + b"other build")
        with self.assertRaisesRegex(ValueError, "differs from built executable"):
            verify(self.root)

    def test_overstated_self_test_scope(self):
        self.write_report(windows_gui_tested=True)
        with self.assertRaisesRegex(ValueError, "scope overstated"):
            verify(self.root)

    def test_duplicate_check(self):
        self.write_report(checks=sorted(CHECKS) + ["lrc"])
        with self.assertRaisesRegex(ValueError, "incorrect self-test check set"):
            verify(self.root)

    def test_modified_self_test_evidence(self):
        (self.preview / "release-self-test.json").write_text("{}", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "differs from original evidence"):
            verify(self.root)

    def test_unexpected_file(self):
        (self.preview / "unexpected.dll").write_bytes(b"fixture")
        with self.assertRaisesRegex(ValueError, "unexpected package contents"):
            verify(self.root)

    def test_modified_license(self):
        (self.preview / "LICENSE").write_text("wrong", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "license differs"):
            verify(self.root)

    def test_clean_rebuild_hash_must_match_staged_exe(self):
        p = self.root / "rebuild.json"
        exe = (self.preview / "lyrics-overlay.exe").read_bytes()
        row = dict(sha256=hashlib.sha256(exe).hexdigest(), bytes=len(exe))
        p.write_text(json.dumps(dict(identical=True, results=[row, row])), encoding="utf-8")
        self.assertEqual(verify(self.root, rebuild_report=p), row["sha256"])
        wrong = dict(row, sha256="0" * 64)
        p.write_text(json.dumps(dict(identical=True, results=[wrong, wrong])), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "preview differs from clean rebuild"):
            verify(self.root, rebuild_report=p)


if __name__ == "__main__":
    unittest.main()
