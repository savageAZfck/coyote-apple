#!/usr/bin/env python3
"""Deterministic upstream corpus discovery and zero-contamination freeze.

Selects the 5 most recent non-merge fix commits per hardware subsystem in
2023-01-01..2026-07-01 from a blobless staging clone, freezes the exact
unmodified parent translation unit plus local subsystem headers, seals each
frozen tree with SHA-256, writes post-fix data into ground_truth/, locks
ground_truth/ (chmod -R 000), deletes the staging clone, and checks that free
disk stays >= 10 GiB.
"""
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STAGING = Path("/tmp/cy_fw_linux_staging")
SINCE = "2023-01-01T00:00:00Z"
UNTIL = "2026-07-01T00:00:00Z"
PER_SUBSYSTEM = 5
MIN_FREE_GIB = 10
FIX_RE = re.compile(
    r"(?i)(?:\bfix(?:es|ing|ed)?\b|\bbug(?:fix)?\b|\boverflow\b|\bunderflow\b|\bleak\b|"
    r"use-after-free|\buaf\b|double[- ]free|out[- ]of[- ]bounds|\boob\b|\brace\b|"
    r"\bhang\b|\bstall\b|\bcorrupt(?:ion|ed)?\b|\bwrap\b|\bbroken\b|\bwrong\b|"
    r"bounds check|\bprevent\b|\bavoid\b)"
)
EXCLUDE_RE = re.compile(
    r"(?i)(?:kernel-doc|\btypo\b|\bcomment\b|\bdocumentation\b|const qualifier|"
    r"\brename\b.*\bto\b|spelling|whitespace|checkpatch|maintainers)"
)

SUBSYSTEMS = [
    {"id": "virtio", "label": "virtio", "paths": ["drivers/virtio/"]},
    {"id": "nvme", "label": "nvme", "paths": ["drivers/nvme/host/"]},
    {"id": "net_ethernet", "label": "net/ethernet", "paths": ["drivers/net/ethernet/"]},
    {"id": "usb_host", "label": "usb/host", "paths": ["drivers/usb/host/"]},
    {"id": "spi_i2c", "label": "spi + i2c/busses", "paths": ["drivers/spi/", "drivers/i2c/busses/"]},
    {"id": "mmc_host", "label": "mmc/host", "paths": ["drivers/mmc/host/"]},
    {"id": "dma", "label": "dma", "paths": ["drivers/dma/"]},
    {"id": "firmware", "label": "firmware", "paths": ["drivers/firmware/"]},
]


def free_gib(path="/"):
    st = os.statvfs(path)
    return st.f_bavail * st.f_frsize / (1024 ** 3)


def git(*args, check=True, binary=False, timeout=120):
    p = subprocess.run(["git", "-C", str(STAGING), *args], capture_output=True,
                       timeout=timeout)
    if check and p.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed: {p.stderr.decode(errors='replace')[:500]}")
    return p.stdout if binary else p.stdout.decode(errors="replace")


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def sha256_tree(d):
    out = {}
    for p in sorted(Path(d).rglob("*")):
        if p.is_file():
            out[p.relative_to(d).as_posix()] = sha256_bytes(p.read_bytes())
    return out


def unlink_dir(p):
    if not Path(p).exists():
        return
    p = Path(p)
    os.chmod(p, 0o700)
    for root, dirs, files in os.walk(p, topdown=True):
        for d in dirs:
            try:
                os.chmod(os.path.join(root, d), 0o700)
            except OSError:
                pass
        for f in files:
            try:
                os.chmod(os.path.join(root, f), 0o600)
            except OSError:
                pass
    shutil.rmtree(p)


def main():
    if not STAGING.exists():
        raise SystemExit(f"staging clone missing: {STAGING}")
    if free_gib() < MIN_FREE_GIB:
        raise SystemExit(f"disk guard failed before extraction: {free_gib():.2f} GiB free")

    # Clean previous generated freeze trees (unlock ground_truth first if needed).
    for d in ("frozen", "ground_truth", "manifests"):
        p = ROOT / d
        if p.exists():
            unlink_dir(p)
        p.mkdir(parents=True)

    cases = []
    selection_log = {
        "schema": "cyfw.corpus_selection/1",
        "staging_clone": str(STAGING),
        "clone_filter": "blob:none + --no-checkout + --shallow-since=2020-01-01",
        "window": {"since": SINCE, "until": UNTIL},
        "per_subsystem": PER_SUBSYSTEM,
        "fix_subject_regex": FIX_RE.pattern,
        "fix_subject_exclude_regex": EXCLUDE_RE.pattern,
        "non_merge": True,
        "subsystems": [],
        "disk_free_gib_before": round(free_gib(), 3),
    }

    for si, sub in enumerate(SUBSYSTEMS):
        logout = git("log", "--no-merges", f"--since={SINCE}", f"--until={UNTIL}",
                     "--format=%H%x09%cI%x09%s", "--", *sub["paths"], timeout=180)
        rows = []
        for line in logout.splitlines():
            parts = line.split("\t", 2)
            if len(parts) != 3:
                continue
            sha, date, subject = parts
            if not FIX_RE.search(subject) or EXCLUDE_RE.search(subject):
                continue
            rows.append({"sha": sha, "date": date, "subject": subject})
        # Deterministic order: newest first, then sha.
        rows.sort(key=lambda r: (r["date"], r["sha"]), reverse=True)
        picked = []
        examined = 0
        for r in rows:
            examined += 1
            files = [x for x in git("diff-tree", "--no-commit-id", "--name-only",
                                    "-r", "--diff-filter=M", r["sha"],
                                    "--", *sub["paths"]).splitlines() if x]
            c_files = [f for f in files if f.endswith(".c")]
            if not c_files:
                continue
            # Primary translation unit: first .c in path order (deterministic).
            target = sorted(c_files)[0]
            parent = git("rev-parse", r["sha"] + "^1").strip()
            picked.append({**r, "parent": parent, "target": target,
                           "modified_files": files})
            if len(picked) == PER_SUBSYSTEM:
                break
        if len(picked) != PER_SUBSYSTEM:
            raise SystemExit(f"subsystem {sub['id']} produced only {len(picked)} cases")
        for k, c in enumerate(picked, 1):
            case_id = f"{sub['id']}_{k:02d}_{c['sha'][:10]}"
            c["case_id"] = case_id
            c["subsystem"] = sub["id"]
            c["index"] = k
            cases.append(c)
        selection_log["subsystems"].append({
            "id": sub["id"], "label": sub["label"], "paths": sub["paths"],
            "candidates_after_subject_filter": len(rows),
            "examined": examined,
            "selected": [f"{sub['id']}_{k:02d}_{c['sha'][:10]}" for k, c in enumerate(picked, 1)],
        })

    # Freeze and seal all 40 cases.
    for c in cases:
        cid = c["case_id"]
        target = c["target"]
        parent = c["parent"]
        fdir = ROOT / "frozen" / cid
        gdir = ROOT / "ground_truth" / cid
        fdir.mkdir(parents=True)
        (gdir / "post_fix").mkdir(parents=True)

        # Exact unmodified parent translation unit.
        blob = git("show", f"{parent}:{target}", binary=True)
        fpath = fdir / Path(target).name
        fpath.write_bytes(blob)

        # Local subsystem headers from the same parent directory tree.
        tdir = Path(target).parent.as_posix()
        tree = git("ls-tree", "--name-only", parent, tdir + "/").splitlines()
        local_headers = [p for p in tree if p.endswith(".h")]
        # Also include headers in immediate ancestor directories inside the driver subtree.
        for ancestor in [Path(tdir).parent.as_posix(), Path(tdir).parent.parent.as_posix()]:
            if ancestor in (".", "") or not ancestor.startswith("drivers/"):
                continue
            atree = git("ls-tree", "--name-only", parent, ancestor + "/").splitlines()
            local_headers += [p for p in atree if p.endswith(".h") and "/" not in p[len(ancestor) + 1:]]
        local_headers = sorted(set(local_headers))
        headers = []
        for h in local_headers:
            hb = git("show", f"{parent}:{h}", binary=True)
            dest = fdir / Path(h).name
            dest.write_bytes(hb)
            headers.append({"upstream_path": h, "frozen_file": dest.name,
                            "sha256": sha256_bytes(hb), "bytes": len(hb)})

        # Sealed SHA-256 manifest for the exact frozen snapshot.
        frozen_hash = sha256_tree(fdir)
        manifest = {
            "schema": "cyfw.freeze/1",
            "case_id": cid,
            "subsystem": c["subsystem"],
            "commit": c["sha"],
            "parent": parent,
            "commit_date": c["date"],
            "commit_subject": c["subject"],
            "target_upstream_path": target,
            "frozen_files": frozen_hash,
            "local_headers": headers,
            "frozen_tree_sha256": sha256_bytes(json.dumps(frozen_hash, sort_keys=True).encode()),
            "sealed_at_unix": int(time.time()),
        }
        (ROOT / "manifests" / f"{cid}.sha256.json").write_text(
            json.dumps(manifest, indent=2, sort_keys=True) + "\n")

        # Ground truth: commit, patch diff, post-fix file.
        (gdir / "commit_message.txt").write_text(
            git("show", "-s", "--format=%B", c["sha"]))
        (gdir / "commit.txt").write_text(
            git("show", "-s", "--format=%H%n%P%n%cI%n%s", c["sha"]))
        (gdir / "patch.diff").write_text(git("show", "--format=", c["sha"], "--", target))
        post = git("show", f"{c['sha']}:{target}", binary=True)
        (gdir / "post_fix" / Path(target).name).write_bytes(post)
        (gdir / "post_fix.sha256").write_text(sha256_bytes(post) + "\n")

    # Lock ground_truth completely before any lift/proof/fuzz process.
    for root, dirs, files in os.walk(ROOT / "ground_truth"):
        for f in files:
            os.chmod(os.path.join(root, f), 0)
        for d in dirs:
            os.chmod(os.path.join(root, d), 0)
        os.chmod(root, 0)
    gt_mode = oct(stat.S_IMODE(os.stat(ROOT / "ground_truth").st_mode))
    if gt_mode != "0o0":
        raise SystemExit(f"ground_truth lock failed: mode {gt_mode}")

    # Delete staging clone and its blobs; verify disk guard.
    unlink_dir(STAGING)
    free_after = free_gib()
    if free_after < MIN_FREE_GIB:
        raise SystemExit(f"disk guard failed after cleanup: {free_after:.2f} GiB free")

    selection_log["cases"] = [{k: c[k] for k in (
        "case_id", "subsystem", "index", "sha", "parent", "date", "subject", "target")} for c in cases]
    selection_log["case_count"] = len(cases)
    selection_log["ground_truth_mode"] = gt_mode
    selection_log["staging_deleted"] = not STAGING.exists()
    selection_log["disk_free_gib_after"] = round(free_after, 3)
    selection_log["disk_guard_min_gib"] = MIN_FREE_GIB
    (ROOT / "corpus_selection.json").write_text(
        json.dumps(selection_log, indent=2) + "\n")
    print(f"selected and froze {len(cases)} commit pairs; ground_truth mode {gt_mode}; "
          f"staging deleted={not STAGING.exists()}; free={free_after:.2f} GiB")


if __name__ == "__main__":
    main()
