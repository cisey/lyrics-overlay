import json
from pathlib import Path
import tempfile
import unittest
from rust_license_inventory import collect


class InventoryTests(unittest.TestCase):
    def test_target_membership_and_notice_copy(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            app = root / "rust"
            dep = root / "dep"
            other = root / "other"
            for folder in (app, dep, other):
                folder.mkdir()
            (root / "LICENSE").write_text("application MIT")
            (dep / "LICENSE-MIT").write_text("dependency MIT")
            (dep / "NOTICE").write_text("dependency notice")
            def package(name, version, folder, license):
                return dict(name=name, version=version, manifest_path=str(folder / "Cargo.toml"), license=license)
            metadata = {"packages": [
                package("lyrics-overlay-core", "0.1.0", app, "MIT"),
                package("example", "1.0.0", dep, "MIT OR Apache-2.0"),
                package("not-windows", "1.0.0", other, "MIT"),
            ]}
            output = root / "output"
            report = collect(metadata, "lyrics-overlay-core v0.1.0\nexample v1.0.0 (*)\n", output)
            self.assertEqual(report["summary"]["packages"], 2)
            self.assertEqual(report["summary"]["without_collected_notice"], 0)
            self.assertEqual((output / "notices/example-1.0.0/NOTICE").read_text(), "dependency notice")
            self.assertEqual((output / "notices/lyrics-overlay-core-0.1.0/project-LICENSE").read_text(), "application MIT")
            self.assertEqual(json.loads((output / "inventory.json").read_text()), report)

    def test_unknown_graph_member_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaisesRegex(ValueError, "Missing or ambiguous"):
                collect({"packages": []}, "lyrics-overlay-core v0.1.0", Path(tmp) / "output")


if __name__ == "__main__":
    unittest.main()
