"""Collect license declarations and shipped notice files for the locked Windows graph.

This is an inventory of resolved normal/build dependencies, not a legal
clearance, binary reachability analysis, or formal SBOM.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil

TARGET = "x86_64-pc-windows-msvc"
PACKAGE = re.compile(r"^([A-Za-z0-9_-]+) v([A-Za-z0-9.+-]+)(?:\s.*)?$")
NOTICE = re.compile(r"^(licen[cs]e|copying|notice|copyright|authors|patents)(?:$|[._-])", re.I)


def collect(metadata, tree, output):
    by_version = {}
    for package in metadata["packages"]:
        by_version.setdefault((package["name"], package["version"]), []).append(package)
    selected = set()
    for line in tree.splitlines():
        line = line.strip()
        if not line or line in ("[dependencies]", "[build-dependencies]"):
            continue
        match = PACKAGE.fullmatch(line)
        if not match:
            raise ValueError("Unexpected dependency tree line: " + line)
        selected.add(match.groups())
    if not any(name == "lyrics-overlay-core" for name, _ in selected):
        raise ValueError("Missing application in Windows graph")
    output.mkdir(parents=True, exist_ok=False)
    records = []
    for name, version in sorted(selected):
        packages = by_version.get((name, version), [])
        if len(packages) != 1:
            raise ValueError(f"Missing or ambiguous metadata: {name} {version}")
        p = packages[0]
        root = Path(p["manifest_path"]).resolve().parent
        candidates = set()
        for path in root.iterdir():
            if path.is_file() and NOTICE.match(path.name):
                candidates.add(path)
        license_dir = root / "LICENSES"
        if license_dir.is_dir():
            candidates.update(x for x in license_dir.rglob("*") if x.is_file())
        declared = p.get("license_file")
        declared_missing = False
        if declared:
            path = root / declared
            if path.is_file():
                candidates.add(path)
            else:
                declared_missing = True
        # The application license is at repository root, not inside rust/.
        if name == "lyrics-overlay-core" and (root.parent / "LICENSE").is_file():
            candidates.add(root.parent / "LICENSE")
        notices = []
        outside = []
        for path in sorted(candidates):
            resolved = path.resolve()
            try:
                relative = resolved.relative_to(root)
            except ValueError:
                if name == "lyrics-overlay-core" and resolved == (root.parent / "LICENSE").resolve():
                    relative = Path("project-LICENSE")
                else:
                    outside.append(path.name)
                    continue
            dst = output / "notices" / f"{name}-{version}" / relative
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(resolved, dst)
            notices.append({
                "path": dst.relative_to(output).as_posix(),
                "sha256": hashlib.sha256(dst.read_bytes()).hexdigest(),
                "bytes": dst.stat().st_size,
            })
        records.append({
            "name": name, "version": version, "source": p.get("source"),
            "repository": p.get("repository"), "license": p.get("license"),
            "declared_license_file": declared,
            "declared_license_file_missing": declared_missing,
            "outside_root_not_copied": outside, "notice_files": notices,
        })
    report = {
        "target": TARGET, "edges": "normal,build",
        "scope": "Resolved dependency inventory; includes build dependencies, not binary reachability or complete legal notices",
        "packages": records,
        "summary": {
            "packages": len(records),
            "without_license_declaration": sum(not (r["license"] or r["declared_license_file"]) for r in records),
            "without_collected_notice": sum(not r["notice_files"] for r in records),
            "missing_declared_license_file": sum(r["declared_license_file_missing"] for r in records),
            "outside_root_files_not_copied": sum(len(r["outside_root_not_copied"]) for r in records),
        },
    }
    (output / "inventory.json").write_text(json.dumps(report, indent=2)+"\n", encoding="utf-8")
    lines = [
        "# Locked Windows dependency license inventory",
        "",
        "Scope: normal/build graph, including build-time components. This is not a formal SBOM or legal clearance.",
        "",
        "| Package | Version | Declared license | Files collected |",
        "|---|---|---|---:|",
    ]
    for r in records:
        license = (r["license"] or ("See declared file" if r["declared_license_file"] else "NOT DECLARED")).replace("|", r"\|")
        lines.append(f"| {r['name']} | {r['version']} | {license} | {len(r['notice_files'])} |")
    lines += ["", "Review any missing declarations or files; an absent file is not proof of a violation.", ""]
    (output / "INVENTORY.md").write_text("\n".join(lines), encoding="utf-8")
    print(json.dumps(report["summary"], indent=2))
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("metadata", type=Path)
    parser.add_argument("tree", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    collect(json.loads(args.metadata.read_text(encoding="utf-8-sig")),
            args.tree.read_text(encoding="utf-8-sig"), args.output)
