#!/usr/bin/env python3
"""SHA-256 seal of all post-freeze lift/proof/fuzz/repro artifacts."""
import hashlib
import json
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def sha(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def main():
    files = {}
    roots = [
        "src", "slices", "shims/slices", "shims/generated", "manifests",
        "results", "proofs", "repros", "antiframes", "witnesses", "uncall",
        "build/preport",
    ]
    sidecar_roots = ["src", "slices", "antiframes", "witnesses", "proofs",
                     "repros", "results", "uncall", "manifests"]
    for r in sidecar_roots:
        base = ROOT / r
        if not base.exists():
            continue
        for p in sorted(base.rglob("*")):
            if not p.is_file() or p.name.endswith(".sha256"):
                continue
            rel = p.relative_to(ROOT).as_posix()
            side = p.with_name(p.name + ".sha256")
            side.write_text(f"{sha(p)}  {rel}\n")
    for r in roots:
        base = ROOT / r
        if not base.exists():
            continue
        for p in sorted(base.rglob("*")):
            if not p.is_file():
                continue
            rel = p.relative_to(ROOT).as_posix()
            if rel == "manifests/bundles.sha256.json":
                continue
            files[rel] = sha(p)
    for extra in ["corpus_selection.json", "funnel_attribution_v2.json", "funnel_attribution_v3.json"]:
        p = ROOT / extra
        if p.exists():
            files[extra] = sha(p)
    sealed = {
        "schema": "cyfw.bundle_seal/5",
        "sealed_at_unix": int(time.time()),
        "file_count": len(files),
        "files": files,
        "root_sha256": hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest(),
    }
    (ROOT / "manifests" / "bundles.sha256.json").write_text(
        json.dumps(sealed, indent=2, sort_keys=True) + "\n")
    print(f"sealed {len(files)} bundle files; root={sealed['root_sha256'][:16]}")


if __name__ == "__main__":
    main()
