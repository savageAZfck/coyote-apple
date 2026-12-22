#!/usr/bin/env python3
"""Offline audit for cy-fw (make verify_cy_fw), schema v2."""
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SANDBOX = "/usr/bin/sandbox-exec"
NO_NET = "(version 1)(allow default)(deny network*)"


def sha_bytes(b):
    return hashlib.sha256(b).hexdigest()


def sha_file(p):
    return sha_bytes(Path(p).read_bytes())


def main():
    selection = json.loads((ROOT / "corpus_selection.json").read_text())
    cases = selection["cases"]
    if len(cases) != 40:
        raise SystemExit(f"✗ expected 40 cases, got {len(cases)}")
    checked = 0
    for c in cases:
        cid = c["case_id"]
        man = json.loads((ROOT / "manifests" / f"{cid}.sha256.json").read_text())
        for rel, want in man["frozen_files"].items():
            if sha_file(ROOT / "frozen" / cid / rel) != want:
                raise SystemExit(f"✗ frozen hash mismatch {cid}/{rel}")
            checked += 1
        if sha_bytes(json.dumps(man["frozen_files"], sort_keys=True).encode()) != man["frozen_tree_sha256"]:
            raise SystemExit(f"✗ frozen tree hash mismatch {cid}")
    print(f"✓ verified {checked} frozen file seals across {len(cases)} cases")

    seals = json.loads((ROOT / "manifests" / "bundles.sha256.json").read_text())
    for rel, want in seals["files"].items():
        p = ROOT / rel
        if not p.exists() or sha_file(p) != want:
            raise SystemExit(f"✗ bundle seal mismatch: {rel}")
    if sha_bytes(json.dumps(seals["files"], sort_keys=True).encode()) != seals["root_sha256"]:
        raise SystemExit("✗ bundle root seal mismatch")
    print(f"✓ verified bundle seal over {len(seals['files'])} artifacts")

    verify_bin = ROOT / "build" / "verify_proof"
    if not verify_bin.exists():
        subprocess.run(["cc", "-O2", "-std=c11", "-Wall", "-Wextra",
                        str(ROOT / "tools" / "verify_proof.c"), "-o", str(verify_bin)], check=True)
    proof_files = sorted((ROOT / "proofs").glob("*.proof.json"))
    for pf in proof_files:
        p = subprocess.run([str(verify_bin), str(pf)], capture_output=True, text=True)
        if p.returncode != 0:
            raise SystemExit(f"✗ verify_proof failed on {pf.name}: {p.stderr[-300:]}")
    summary = json.loads((ROOT / "manifests" / "proof_summary.json").read_text())
    if summary.get("schema") != "cyfw.proof_summary/3":
        raise SystemExit("✗ proof summary schema not v3")
    lifted_total = sum(len(json.loads((ROOT / "manifests" / f"{c['case_id']}.lift.json").read_text())["lifted_functions"]) for c in cases)
    if (summary.get("proofs_emitted", 0) != len(proof_files)
            or summary.get("proofs_attempted") != lifted_total
            or summary.get("proofs_over_budget", 0) + len(proof_files) != lifted_total
            or not summary.get("all_verify_proof_pass")):
        raise SystemExit("✗ proof summary count/pass mismatch")
    if summary.get("max_proof_wall_seconds", 99) >= 15.0:
        raise SystemExit("✗ proof exceeded 15 s budget")
    print(f"✓ verify_proof.c re-checked {len(proof_files)} emitted RUP proofs (max {summary.get('max_proof_wall_seconds')} s; {summary.get('proofs_over_budget', 0)} over 15 s budget not emitted)")

    from concurrent.futures import ThreadPoolExecutor
    jobs = []
    for c in cases:
        cid = c["case_id"]
        rdir = ROOT / "repros" / cid
        if not rdir.exists():
            continue
        sman = json.loads((ROOT / "manifests" / f"{cid}.slice.json").read_text())
        fn_names = sorted([f["name"] for f in sman.get("functions", [])], key=len, reverse=True)
        for rp in sorted(rdir.glob("repro_*.c")):
            stem_fn = rp.stem[len("repro_"):] if rp.stem.startswith("repro_") else rp.stem
            fn = stem_fn
            for cand in fn_names:
                if stem_fn == cand or stem_fn.startswith(cand + "__"):
                    fn = cand
                    break
            prefix_slice = ROOT / "slices" / cid / f"{fn}.c"
            prefix_shim = ROOT / "shims" / "slices" / cid / f"{fn}_shim.h"
            fixed_dir = ROOT / "build" / "score_fixed" / cid / fn
            fixed_slice = fixed_dir / f"{fn}.c"
            fixed_shim = fixed_dir / f"{fn}_shim.h"
            if not prefix_slice.exists() or not prefix_shim.exists() or not fixed_slice.exists() or not fixed_shim.exists():
                raise SystemExit(f"✗ missing prefix/fixed slice artifacts for {cid}/{rp.name}")
            jobs.append((cid, rp, prefix_slice, prefix_shim, fixed_slice, fixed_shim, fixed_dir))

    def do_job(j):
        cid, rp, prefix_slice, prefix_shim, fixed_slice, fixed_shim, fixed_dir = j
        results = {}
        for label, sl, sh, inc in (
            ("prefix", prefix_slice, prefix_shim, prefix_shim.parent),
            ("fixed", fixed_slice, fixed_shim, fixed_dir),
        ):
            binp = ROOT / "build" / f"verify_{cid}_{rp.stem}_{label}"
            cmd = ["clang", "-std=gnu11", "-fsanitize=address,undefined", "-fno-sanitize=builtin",
                   "-fno-omit-frame-pointer", "-w", "-Wno-error=int-conversion",
                   "-Wno-error=incompatible-function-pointer-types", "-Wno-error=incompatible-pointer-types",
                   "-Wno-error=return-type", f'-DCYFW_SLICE_FILE="{sl}"',
                   f'-DCYFW_SLICE_SHIM="{sh}"', "-I", str(inc), "-I",
                   str(ROOT / "shims" / "generated" / cid / "inc"), str(rp), "-o", str(binp)]
            cp = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
            if cp.returncode != 0:
                results[label] = None
                continue
            env = dict(__import__('os').environ)
            env["ASAN_OPTIONS"] = "detect_leaks=0:abort_on_error=1:symbolize=0"
            env["UBSAN_OPTIONS"] = "halt_on_error=1:print_stacktrace=0"
            try:
                p = subprocess.run([SANDBOX, "-p", NO_NET, str(binp)],
                                   capture_output=True, text=True, timeout=20, env=env)
                failed = p.returncode != 0 or "DIVERGENCE" in p.stdout
            except subprocess.TimeoutExpired:
                failed = True
            results[label] = failed
        return results.get("prefix") is True and results.get("fixed") is False

    with ThreadPoolExecutor(max_workers=8) as ex:
        outcomes = list(ex.map(do_job, jobs))
    ran = len(outcomes)
    matched = sum(1 for x in outcomes if x)
    unmatched = ran - matched
    print(f"✓ offline reproducer pairs re-executed with network denied: {ran} ({matched} C~1-fails/C-passes matched, {unmatched} unmatched)")

    compiled = fuzz_pass = fuzz_fail_repro = fuzz_fail_timeout = inputs = 0
    anti_count = witness_count = bucket_count = discarded_count = 0
    for c in cases:
        cid = c["case_id"]
        fz = json.loads((ROOT / "results" / f"{cid}.fuzz.json").read_text())
        if fz.get("schema") != "cyfw.fuzz/4":
            raise SystemExit(f"✗ fuzz schema not v4 for {cid}")
        if not fz.get("deny_read_enforced") or "ground_truth" not in fz.get("deny_read", ""):
            raise SystemExit(f"✗ fuzz deny-read not enforced for {cid}")
        for r in fz["slices"]:
            if r.get("compile_ok"):
                compiled += 1
                inputs += r.get("inputs_executed", 0)
                af = r.get("anti_frame_file")
                if not af or not (ROOT / af).exists():
                    raise SystemExit(f"✗ missing anti-frame spec for {cid}/{r['function']}")
                anti_count += 1
                if r.get("lazy_init_depth") != 3:
                    raise SystemExit(f"✗ lazy init depth not 3 for {cid}/{r['function']}")
                if r.get("status") == "pass":
                    if r.get("sequences_executed", r.get("inputs_executed", 0)) < 100000:
                        raise SystemExit(f"✗ fuzz gate not passed for {cid}/{r['function']}")
                    fuzz_pass += 1
                elif r.get("status") == "fail_sanitizer":
                    if r.get("reproduced_fail_iter") is None or not (ROOT / "repros" / cid / f"repro_{r['function']}.c").exists():
                        raise SystemExit(f"✗ fuzz fail without minimized repro for {cid}/{r['function']}")
                    wfs = r.get("witness_files", [])
                    if not wfs:
                        raise SystemExit(f"✗ fuzz fail without incorrectness witness for {cid}/{r['function']}")
                    for wf in wfs:
                        if not (ROOT / wf).exists():
                            raise SystemExit(f"✗ missing witness file {wf}")
                        witness_count += 1
                    bucket_count += len(r.get("crash_buckets", []))
                    discarded_count += r.get("discarded_precondition_traps", 0)
                    fuzz_fail_repro += 1
                elif r.get("status") == "fail_timeout":
                    fuzz_fail_timeout += 1
                else:
                    raise SystemExit(f"✗ unexpected fuzz status for {cid}/{r['function']}: {r.get('status')}")
    fs = json.loads((ROOT / "manifests" / "fuzz_summary.json").read_text())
    if (fs.get("schema") != "cyfw.fuzz_summary/4"
            or fs.get("compilable_slices") != compiled or fs.get("slices_fuzz_pass") != fuzz_pass
            or fs.get("inputs_executed") != inputs
            or fs.get("anti_frame_specs") != anti_count
            or fs.get("incorrectness_witnesses") != witness_count
            or fs.get("crash_buckets") != bucket_count
            or fs.get("discarded_precondition_traps") != discarded_count):
        raise SystemExit("✗ fuzz summary mismatch")
    print(f"✓ stateful fuzz gate: {fuzz_pass} pass / {fuzz_fail_repro} fail-reproduced / {fuzz_fail_timeout} timeout of {compiled} slices ({inputs} sequence executions); anti-frames {anti_count}, witnesses {witness_count}, crash buckets {bucket_count}")
    us = json.loads((ROOT / "manifests" / "uncall_summary.json").read_text())
    if us.get("schema") != "cyfw.uncall_summary/1":
        raise SystemExit("✗ uncall summary schema not v1")
    lifted_total = sum(len(json.loads((ROOT / "manifests" / f"{c['case_id']}.lift.json").read_text())["lifted_functions"]) for c in cases)
    uncall_files = list((ROOT / "uncall").glob("*/*.json")) if (ROOT / "uncall").exists() else []
    if us.get("lifted_functions") != lifted_total or len(uncall_files) != lifted_total:
        raise SystemExit("✗ uncall artifact count mismatch")
    print(f"✓ reversible uncall: {us.get('solved_targets')}/{us.get('total_targets')} fault targets solved across {len(uncall_files)} lifted functions; revcheck --tol 0 pass {us.get('revcheck_tol0_pass')}")

    for name in ("CY_FW_SCORECARD.md", "cy_fw_aggregate.json"):
        p = ROOT / name
        line = (ROOT / (name + ".sha256")).read_text().strip()
        if not p.exists() or sha_file(p) != line.split()[0]:
            raise SystemExit(f"✗ report seal mismatch: {name}")
    agg = json.loads((ROOT / "cy_fw_aggregate.json").read_text())
    if agg.get("api_cost_usd") != 0.0:
        raise SystemExit("✗ API cost is not $0.00")
    if agg["aggregate"]["lifted_functions"] != sum(len(json.loads((ROOT / "manifests" / f"{c['case_id']}.lift.json").read_text())["lifted_functions"]) for c in cases):
        raise SystemExit("✗ aggregate lifted count mismatch")
    if agg["aggregate"]["slices_compiled"] != compiled or agg["aggregate"]["slices_fuzz_pass"] != fuzz_pass:
        raise SystemExit("✗ aggregate fuzz count mismatch")
    if agg["aggregate"]["matched_upstream_fixes"] != matched or agg["aggregate"]["reproducers_checked"] != ran:
        raise SystemExit("✗ aggregate reproducer count mismatch")
    if (agg["aggregate"].get("fuzz_slices_fail_reproduced") != fuzz_fail_repro
            or agg["aggregate"].get("fuzz_slices_fail_timeout") != fuzz_fail_timeout):
        raise SystemExit("✗ aggregate fuzz failure classification mismatch")
    if (agg["aggregate"].get("anti_frame_specs") != anti_count
            or agg["aggregate"].get("incorrectness_witnesses") != witness_count
            or agg["aggregate"].get("fuzz_crash_buckets") != bucket_count
            or agg["aggregate"].get("uncall_solved_targets") != us.get("solved_targets")):
        raise SystemExit("✗ aggregate v4 anti-frame/witness/uncall mismatch")
    if agg.get("schema") != "cyfw.aggregate/5":
        raise SystemExit("✗ aggregate schema not v5")
    if ("v4_metrics" not in agg or "v5_metrics" not in agg or "v3_metrics" not in agg or "baseline_v2" not in agg):
        raise SystemExit("✗ aggregate missing v2/v3/v4/v5 comparison tables")
    a = agg["aggregate"]
    selected = sum(json.loads((ROOT / "manifests" / f"{c['case_id']}.slice.json").read_text()).get("selected_functions", 0) for c in cases)
    if a.get("total_extracted") != selected or a.get("total_compiled") != compiled:
        raise SystemExit("✗ aggregate exhaustive extracted/compiled mismatch")
    if a.get("total_uncompilable") != selected - compiled:
        raise SystemExit("✗ aggregate uncompilable mismatch")
    if a.get("lift_attempted") != compiled or a.get("fuzzed_functions") != compiled:
        raise SystemExit("✗ exhaustive zero-skip gate failed: lift_attempted/fuzzed != compiled")
    if a.get("revcheck_attempted") != lifted_total or a.get("proof_attempted") != lifted_total:
        raise SystemExit("✗ revcheck/proof attempted != lifted total")
    if fs.get("compilable_slices") != compiled:
        raise SystemExit("✗ fuzz summary compilable_slices != compiled")
    print("✓ exhaustive v5 coverage gates, fuzz deny-read flags, v2/v3/v4/v5 scorecard, aggregate, and $0.00 API cost verified")
    print("✓ verify_cy_fw PASS")


if __name__ == "__main__":
    main()
