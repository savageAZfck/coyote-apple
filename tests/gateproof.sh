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
CHECKER="$TMP/verify-proof"
cc -O2 -std=c11 -Wall -Wextra tools/verify_proof.c -o "$CHECKER"

time_limited() {
    local limit="$1" out="$2"
    shift 2
    local tf="$TMP/time.txt"
    local rc=0
    /usr/bin/time -p -o "$tf" "$@" >"$out" 2>&1 || rc=$?
    if [ "$rc" -ne 0 ]; then
        cat "$out" >&2
        return "$rc"
    fi
    local dt
    dt=$(awk '$1 == "real" { print $2; exit }' "$tf")
    if [ -z "$dt" ]; then
        echo "TIME FAIL: no time output for: $*" >&2
        return 1
    fi
    if awk -v t="$dt" -v l="$limit" 'BEGIN { exit !(t + 0 >= l + 0) }'; then
        echo "TIME FAIL: ${dt}s >= ${limit}s: $*" >&2
        return 1
    fi
    printf '  proved in %ss (< %ss)\n' "$dt" "$limit"
}

prove_target() {
    local label="$1" file="$2" fn="$3"
    local proof="$TMP/$label.proof.json"
    local gen="$TMP/$label.gen.out"
    local chk="$TMP/$label.check.out"
    local vchk="$TMP/$label.verify.out"
    echo "== $label: $file --fn $fn (ceiling < 15s) =="
    time_limited 15 "$gen" "$BIN" prove "$file" --fn "$fn" -o "$proof"
    grep -q "machine-checked for all inputs" "$gen"
    grep -q "theorem equiv_forward" "$gen"
    grep -q "theorem reversing_restores_every_wire" "$gen"
    grep -q "theorem compiler_inverse_exact" "$gen"
    time_limited 15 "$chk" "$BIN" prove "$file" --fn "$fn" --check "$proof"
    grep -q "solver: skipped" "$chk"
    grep -q "rup kernel: proof checked" "$chk"
    grep -q "theorem compiler_inverse_exact" "$chk"
    grep -q "machine-checked for all inputs" "$chk"
    "$CHECKER" "$proof" > "$vchk"
    grep -q "PASS verify_proof" "$vchk"
    echo "  PASS $label"
}

prove_target sgd      examples/revtrain.cy     sgd_step
prove_target arx_mv   examples/arx_mv.cy       arx
prove_target seal     examples/seal.cy         seal
prove_target arx8     examples/arx.cy          arx8
prove_target nest     examples/rev_if_nested.cy nest
prove_target loopmix  examples/rev_bounded.cy   loopmix
prove_target swmix    examples/rev_bounded.cy   swmix
prove_target ladder   examples/rev_compose.cy   ladder
prove_target w32      examples/rev_widths.cy    w32
prove_target w128u    examples/rev_widths.cy    w128u
echo "== tensor_args: examples/rev_tensor_args.cy (fixed-shape tensor lowering) =="
"$BIN" rev_emit examples/rev_tensor_args.cy --tensor --json > "$TMP/tensor.out"
grep -q '"verdict": "pass"' "$TMP/tensor.out"
grep -q '"lanes": 4' "$TMP/tensor.out"
echo "  PASS tensor_args"
echo "PASS gateproof: bounded rev, switch, nested composition, and core kernels proved for all inputs under 15s, re-checked from stored proofs, and checked by the independent C verifier"
