"""Run targeted production-code mutations in isolated copies.

A mutant is killed only if its exact named test fails with the expected assertion,
not if compilation, dependency installation, or an unrelated check fails.
"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MUTATIONS = [
    (
        "stale-generation", "src/state.rs",
        "if self.request(request.kind).as_ref() != Some(request) {",
        "if self.request(request.kind).is_none() {",
        "state_settings", "stale_and_duplicate_workers_are_ignored",
        'assertion \x60left == right\x60 failed',
    ),
    (
        "late-duration", "src/controller.rs",
        "if revise {", "if revise && song.duration < 600.0 {",
        "media", "duration_arrival_invalidates_old_request_and_obeys_limit",
        'assertion failed: c.search.message.contains("too long")',
    ),
    (
        "wrong-imported-cache", "src/state.rs",
        ".filter(|c| cache_matches(&song, c))",
        "",
        "media", "imported_wrong_recording_is_never_reused_automatically",
        "assertion failed: matches!",
    ),
    (
        "malformed-provider", "src/providers/lrclib.rs",
        'last = Some("invalid LRCLIB search response".into());',
        'last = None;',
        "providers", "malformed_success_is_not_an_empty_search",
        'assertion \x60left == right\x60 failed',
    ),
]

def execute(root, target, suite, name):
    return subprocess.run(
        ["cargo", "+1.100.1", "test", "--locked", "--target-dir", str(target),
         "--test", suite, name, "--", "--exact", "--nocapture"],
        cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        encoding="utf-8", errors="replace", timeout=600, check=False,
    )

def main():
    results = []
    with tempfile.TemporaryDirectory(prefix="lyrics-mutation-") as tmp:
        root = Path(tmp) / "rust"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns("target", "preview", "__pycache__"))
        target = Path(tmp) / "target"
        for tag, path, old, new, suite, name, marker in MUTATIONS:
            baseline = execute(root, target, suite, name)
            if baseline.returncode or "1 passed; 0 failed" not in baseline.stdout:
                raise RuntimeError(f"{tag}: baseline did not pass:\n{baseline.stdout}")
            source = root / path
            original = source.read_text(encoding="utf-8")
            if original.count(old) != 1:
                raise RuntimeError(f"{tag}: mutation target not unique")
            try:
                source.write_text(original.replace(old, new, 1), encoding="utf-8")
                mutant = execute(root, target, suite, name)
            finally:
                source.write_text(original, encoding="utf-8")
            if (mutant.returncode != 101 or f"test {name} ... FAILED" not in mutant.stdout
                    or marker not in mutant.stdout or "0 passed; 1 failed" not in mutant.stdout):
                raise RuntimeError(f"{tag}: mutant not killed by intended assertion:\n{mutant.stdout}")
            print(f"KILLED {tag} with {suite}::{name}")
            results.append({"mutation": tag, "test": f"{suite}::{name}",
                            "exit_code": mutant.returncode, "assertion": marker})
    (ROOT / "mutation-results.json").write_text(json.dumps(results, indent=2)+"\n", encoding="utf-8")

if __name__ == "__main__":
    main()
