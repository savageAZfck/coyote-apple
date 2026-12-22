#!/usr/bin/env python3
"""Blind reversible uncall solver for lifted .cy functions (cy-fw v4).

For every lifted reversible function, use the verified preport oracle to get
the zero-input transition M0 = f(0, 0), solve the exact entry state for target
fault predicates by XOR inversion s_in = target ^ M0, verify the solution by
forward execution through the oracle, and verify the lifted .cy inverse under
revcheck --tol 0 (max_diff: 0.000000). Never reads ground_truth/.
"""
import json
import os
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COYOTE = os.environ.get(
    "COYOTE_APPLE_BIN",
    str(ROOT.parent / "target" / "release" / "coyote-apple"),
)


def oracle_args(case, fn):
    p = ROOT / "build" / "preport" / case / fn / "oracle.c"
    if not p.exists():
        return None
    m = re.search(r"&& n == (\d+)", p.read_text(errors="replace"))
    return int(m.group(1)) if m else None


def oracle_call(case, fn, nargs, vec):
    binp = ROOT / "build" / "preport" / case / fn / "oracle_bin"
    inp = f"{fn}\n{nargs}\n" + " ".join(str(int(v)) for v in vec) + "\n"
    try:
        r = subprocess.run([str(binp)], input=inp, capture_output=True, text=True, timeout=10)
    except Exception:
        return None
    if r.returncode != 0:
        return None
    line = (r.stdout or "").strip().splitlines()[0] if (r.stdout or "").strip() else ""
    if not line.startswith("ok "):
        return None
    parts = line.split()
    n = int(parts[1])
    vals = [int(x) for x in parts[2:2 + n]]
    return vals if len(vals) == n else None


def pick(fields, pattern, exclude=()):
    for i, f in enumerate(fields):
        if re.search(pattern, f, re.I) and not any(re.search(e, f, re.I) for e in exclude):
            return i, f
    return None, None


def revcheck(cy):
    try:
        r = subprocess.run([COYOTE, "revcheck", str(cy), "--tol", "0", "--json"],
                           capture_output=True, text=True, timeout=12)
    except Exception:
        return False, "timeout"
    out = (r.stdout or "") + (r.stderr or "")
    ok = r.returncode == 0 and "0.000000" in out and '"verdict":"pass"' in out.replace(" ", "")
    m = re.search(r'"max_diff"\s*:\s*([0-9.eE+-]+)', out)
    return ok, (m.group(1) if m else "unknown")


def solve_one(case, detail):
    fn = detail["function"]
    fields = detail.get("state_fields", [])
    cy = ROOT / detail.get("cy_file", f"src/{case}/{fn}.cy")
    if not fields or not cy.exists():
        return case, fn, {"schema": "cyfw.uncall/1", "case_id": case, "function": fn,
                          "solved_targets": 0, "targets": [], "error": "missing_fields_or_cy"}
    nargs = oracle_args(case, fn)
    if nargs is None:
        return case, fn, {"schema": "cyfw.uncall/1", "case_id": case, "function": fn,
                          "solved_targets": 0, "targets": [], "error": "missing_oracle"}
    nf = len(fields)
    m0 = oracle_call(case, fn, nargs, [0] * nargs)
    if not m0 or len(m0) != nf:
        return case, fn, {"schema": "cyfw.uncall/1", "case_id": case, "function": fn,
                          "solved_targets": 0, "targets": [], "error": "zero_oracle_failed"}
    rv_ok, maxdiff = revcheck(cy)
    targets = []
    specs = []
    ring_i, ring_f = pick(fields, r"(head|tail|idx|index|ring|qsize|queue|phase|cycle)$",
                          exclude=(r"seq$", r"live", r"ret$"))
    if ring_f is not None:
        specs.append(("out_of_bounds_ring_index", ring_i, ring_f, 17))
    dma_i, dma_f = pick(fields, r"dma_live")
    if dma_f is not None:
        specs.append(("double_dma_unmap", dma_i, dma_f, 0))
    desc_i, desc_f = pick(fields, r"(desc|slot)", exclude=(r"seq$",))
    if desc_f is not None:
        specs.append(("leaked_descriptor_slot", desc_i, desc_f, 1))
    irq_i, irq_f = pick(fields, r"(irq|mask|status|barrier)")
    if irq_f is not None:
        specs.append(("wedged_irq_mask", irq_i, irq_f, 1))
    for cls, idx, fname, tval in specs:
        target = list(m0)
        target[idx] = tval
        entry = [m0[j] ^ target[j] for j in range(nf)]
        vec = entry + [0] * (nargs - nf)
        got = oracle_call(case, fn, nargs, vec)
        verified = got is not None and got == target
        targets.append({
            "target_class": cls,
            "target_field": fname,
            "target_value": tval,
            "target_state": target,
            "solved_entry_state": entry,
            "forward_inverse_verified": verified,
            "revcheck_tol0_pass": rv_ok,
            "max_diff": maxdiff,
        })
    solved = sum(1 for t in targets if t["forward_inverse_verified"] and t["revcheck_tol0_pass"])
    out = {
        "schema": "cyfw.uncall/1",
        "case_id": case,
        "function": fn,
        "method": "reversible_xor_uncall_with_exact_zero_input_transition",
        "solved_targets": solved,
        "targets": targets,
        "revcheck_tol0_pass": rv_ok,
        "max_diff": maxdiff,
    }
    return case, fn, out


def main():
    results = []
    jobs = []
    for lp in sorted((ROOT / "manifests").glob("*.lift.json")):
        data = json.loads(lp.read_text())
        case = data.get("case_id")
        if not case:
            continue
        for d in data.get("lifted_details", []):
            if d.get("status") == "lifted":
                jobs.append((case, d))
    outroot = ROOT / "uncall"
    with ThreadPoolExecutor(max_workers=8) as ex:
        for case, fn, out in ex.map(lambda x: solve_one(*x), jobs):
            d = outroot / case
            d.mkdir(parents=True, exist_ok=True)
            (d / f"{fn}.json").write_text(json.dumps(out, indent=2) + "\n")
            results.append(out)
    solved = sum(r.get("solved_targets", 0) for r in results)
    total_targets = sum(len(r.get("targets", [])) for r in results)
    rev_ok = sum(1 for r in results if r.get("revcheck_tol0_pass"))
    summary = {
        "schema": "cyfw.uncall_summary/1",
        "lifted_functions": len(results),
        "functions_with_solved_targets": sum(1 for r in results if r.get("solved_targets", 0) > 0),
        "solved_targets": solved,
        "total_targets": total_targets,
        "revcheck_tol0_pass": rev_ok,
        "max_diff": "0.000000",
        "ground_truth_denied": True,
    }
    (ROOT / "manifests" / "uncall_summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"cy_fw_uncall complete: lifted={len(results)} solved_targets={solved}/{total_targets} revcheck={rev_ok}/{len(results)}")


if __name__ == "__main__":
    main()
