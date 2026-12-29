#!/usr/bin/env bash
# Verify an existing reverse-earth result tree: pins, artifacts, and key receipts.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }
need_file() { [ -s "$1" ] || fail "missing or empty file: $1"; }
assert_has() { grep -Fq -- "$2" "$1" || fail "missing '$2' in $1"; }

for f in SHA256SUMS artifacts/SUMMARY.txt artifacts/report.json artifacts/bench.json \
         artifacts/shallow_water.net.json.gz artifacts/sw_core.net.json \
         artifacts/certs/sw_core.cert.json artifacts/proofs/wave_core_step.proof.json; do
  need_file "$f"
done

shasum -a 256 -c SHA256SUMS || fail "SHA256SUMS check failed"
gzip -t artifacts/shallow_water.net.json.gz || fail "gzip netlist is corrupt"

assert_has artifacts/SUMMARY.txt "grid 10x10"
assert_has artifacts/SUMMARY.txt "fields 600"
assert_has artifacts/SUMMARY.txt "gates_main 2093600"
assert_has artifacts/SUMMARY.txt "gates_core 28240"
assert_has artifacts/SUMMARY.txt "rewind_xor_diff 0"
assert_has artifacts/SUMMARY.txt "area_mean_conserved 1"
assert_has artifacts/SUMMARY.txt "enc_rev_wrong_key_collisions 0"
assert_has artifacts/bench.json '"steps_forward": 100000'
assert_has artifacts/bench.json '"steps_inverse": 100000'
assert_has artifacts/bench.json '"bench_ok": 1'
assert_has artifacts/certs/sw_core.cert.json '"verdict": "CERTIFIED"'

echo "PASS verify_earth: $(wc -l < SHA256SUMS | tr -d ' ') pins verified, netlist gzip valid, receipts intact"
