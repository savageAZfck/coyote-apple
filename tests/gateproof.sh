#!/bin/bash
# gateproof.sh — machine-checked gate proof smoke test.
set -euo pipefail
cd "$(dirname "$0")/.."
BIN=target/release/coyote-apple
if [ ! -x "$BIN" ]; then
    cargo build --release --offline
fi
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

time_limited() {
    local limit="$1" out="$2"
    shift 2
    python3 - "$limit" "$out" "$@" <<'PY'
import subprocess, sys, time
limit = float(sys.argv[1])
out = sys.argv[2]
cmd = sys.argv[3:]
t0 = time.monotonic()
p = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
dt = time.monotonic() - t0
open(out, "wb").write(p.stdout)
if p.returncode != 0:
    sys.stderr.write(p.stdout.decode(errors="ignore"))
    sys.exit(p.returncode or 1)
if dt >= limit:
    sys.stderr.write(f"TIME FAIL: {dt:.3f}s >= {limit}s: {' '.join(cmd)}\n")
    sys.exit(1)
print(f"  proved in {dt:.3f}s (< {limit}s)")
PY
}

prove_target() {
    local label="$1" file="$2" fn="$3"
    local proof="$TMP/$label.proof.json"
    local gen="$TMP/$label.gen.out"
    local chk="$TMP/$label.check.out"
    echo "== $label: $file --fn $fn (ceiling < 15s) =="
    time_limited 15 "$gen" "$BIN" prove "$file" --fn "$fn" -o "$proof"
    grep -q "machine-checked for all inputs" "$gen"
    grep -q "theorem equiv_forward" "$gen"
    grep -q "theorem reversing_restores_every_wire" "$gen"
    time_limited 15 "$chk" "$BIN" prove "$file" --fn "$fn" --check "$proof"
    grep -q "solver: skipped" "$chk"
    grep -q "rup kernel: proof checked" "$chk"
    grep -q "machine-checked for all inputs" "$chk"
    echo "  PASS $label"
}

prove_target sgd      examples/revtrain.cy     sgd_step
prove_target arx_mv   examples/arx_mv.cy       arx
prove_target seal     examples/seal.cy         seal
prove_target arx8     examples/arx.cy          arx8
prove_target nest     examples/rev_if_nested.cy nest
echo "PASS gateproof: sgd_step, arx_mv, seal, arx8, nest proved for all inputs under 15s and re-checked from stored proofs"
