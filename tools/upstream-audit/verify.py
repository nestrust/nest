#!/usr/bin/env python3
"""Validate the upstream snapshot and current mapped file paths; no dependencies."""
import csv, hashlib, json, pathlib, sys
project = pathlib.Path(__file__).resolve().parents[2]
upstream_root = pathlib.Path(sys.argv[1]).resolve()
manifest = json.loads((project / "upstream/manifest.json").read_text(encoding="utf-8"))
errors = []
for entry in manifest:
    p = upstream_root / entry["path"]
    if not p.is_file():
        errors.append(f"Missing upstream: {entry['path']}")
        continue
    content = p.read_bytes()
    # A Windows Git checkout may materialize the upstream LF files as CRLF.
    if (hashlib.sha256(content).hexdigest() != entry["sha256"]
            and hashlib.sha256(content.replace(b"\r\n", b"\n")).hexdigest() != entry["sha256"]):
        errors.append(f"Upstream changed: {entry['path']}")
actual = {p.relative_to(upstream_root).as_posix()
          for p in (upstream_root / "packages/core").rglob("*.ts")}
expected = {entry["path"] for entry in manifest}
for extra in sorted(actual - expected):
    errors.append(f"Unexpected upstream source: {extra}")
with (project / "reports/file-mapping.csv").open(encoding="utf-8-sig") as f:
    for row in csv.DictReader(f):
        if row["category"] == "source":
            p = project / row["rust_path"]
            if not p.is_file():
                errors.append(f"Mapped source absent: {row['rust_path']}")
            if row["rust_path"] != row["upstream_path"].removesuffix(".ts")+".rs":
                errors.append(f"Source path not 1:1: {row['rust_path']}")
        else:
            candidate = row["rust_path"]
            if candidate and not (project/candidate).is_file():
                errors.append(f"Test candidate absent: {candidate}")
            if bool(candidate) != (row["status"] == "native_test_candidate"):
                errors.append(f"Test candidate status invalid: {row['upstream_path']}")
for p in (project / "packages/core").rglob("*.rs"):
    text = p.read_text(encoding="utf-8")
    if "todo!()" in text or "unimplemented!()" in text:
        errors.append(f"Placeholder found: {p.relative_to(project)}")
if errors:
    print("\n".join(errors))
    raise SystemExit(1)
print(f"OK: {len(manifest)} upstream TS paths and mapped Rust source paths/test candidate links.")
