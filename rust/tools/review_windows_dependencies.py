"""Record exact Windows target graph membership for known audit warnings.

The lockfile covers more targets than the shipped executable. Graph membership
is not a proof of exploitability or absence of vulnerabilities.
"""
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
graph = (ROOT / "windows-dependency-tree.txt").read_text(encoding="utf-8-sig")
packages = set(re.findall(r"^([\w-]+) v([\w.+-]+)", graph, re.MULTILINE))
assert any(name == "lyrics-overlay-core" for name, _ in packages)
assert any(name == "eframe" for name, _ in packages)
assert any(name == "windows" for name, _ in packages)
warnings = [
    ("RUSTSEC-2025-0057", "fxhash", "0.2.1", "unmaintained"),
    ("RUSTSEC-2024-0370", "proc-macro-error", "1.0.4", "unmaintained"),
    ("RUSTSEC-2026-0192", "ttf-parser", "0.25.1", "unmaintained"),
    ("RUSTSEC-2024-0429", "glib", "0.18.5", "unsound"),
]
report = {
    "target": "x86_64-pc-windows-msvc",
    "edges": "normal,build",
    "package_versions": len(packages),
    "warnings": [
        {"advisory": advisory, "package": name, "version": version,
         "classification": classification,
         "present_in_target_graph": (name, version) in packages}
        for advisory, name, version, classification in warnings
    ],
    "scope": "Resolved build graph, not binary reachability or exploitability",
}
output = json.dumps(report, indent=2)
(ROOT / "windows-dependency-review.json").write_text(output + "\n", encoding="utf-8")
print(output)
