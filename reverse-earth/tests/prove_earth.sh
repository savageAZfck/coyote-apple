#!/usr/bin/env bash
# Reverse-Time Earth 2 — fail-closed proof harness (production run).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
ART="${ARTIFACTS:-$ROOT/artifacts}"
C11="$ROOT/tools/verify_proof_c11"

rm -rf "$ART"
mkdir -p "$ART/logs" "$ART/certs" "$ART/proofs" build
chmod +x tests/*.sh tools/verify_proof_c11 2>/dev/null || true

fail() { echo "FAIL: $*" >&2; exit 1; }
need_file() { [ -s "$1" ] || fail "missing or empty file: $1"; }
assert_line() {
  local f="$1" line="$2"
  need_file "$f"
  grep -Fxq -- "$line" "$f" || fail "missing exact line '$line' in $f"
}
assert_has() {
  local f="$1" txt="$2"
  need_file "$f"
  grep -Fq -- "$txt" "$f" || fail "missing '$txt' in $f"
}
keyval() { awk -v k="$2" '$1==k {print $2; exit}' "$1"; }
json_num() { grep -m1 "\"$2\":" "$1" | tr -d ' ,' | cut -d: -f2; }

echo "== build, unit tests, and deterministic emit =="
rustc -O --edition 2021 tools/reverse_earth.rs -o build/reverse_earth
rustc --test -O --edition 2021 tools/reverse_earth.rs -o build/reverse_earth_tests 2> "$ART/logs/test_build.log"
./build/reverse_earth_tests > "$ART/logs/unit_tests.log" 2>&1 || fail "unit tests failed"
assert_has "$ART/logs/unit_tests.log" "test result: ok. 9 passed; 0 failed"
./build/reverse_earth emit > "$ART/logs/emit.log"
need_file "$ART/logs/emit.log"
shasum -a 256 src/shallow_water.cy src/sw_core.cy > "$ART/logs/src.sha"
./build/reverse_earth emit > "$ART/logs/emit2.log"
shasum -a 256 src/shallow_water.cy src/sw_core.cy > "$ART/logs/src2.sha"
cmp -s "$ART/logs/src.sha" "$ART/logs/src2.sha" || fail "emit is not deterministic"
assert_line "$ART/logs/emit.log" "emitted src/shallow_water.cy (600 fields)"
assert_line "$ART/logs/emit.log" "emitted src/sw_core.cy"
echo "PASS build + 9 unit tests + deterministic emit"

echo "== CLI contract (help, bad args, config validation) =="
./build/reverse_earth --help > "$ART/logs/help.log" 2>&1 || fail "--help failed"
assert_has "$ART/logs/help.log" "usage: reverse_earth <command>"
assert_has "$ART/logs/help.log" "verify-data"
rc=0
./build/reverse_earth nonsense > "$ART/logs/bad_cmd.log" 2>&1 || rc=$?
[ "$rc" = 2 ] || fail "unknown command exit code $rc != 2"
if ./build/reverse_earth run --steps 0 > "$ART/logs/bad_steps.log" 2>&1; then
  fail "run --steps 0 was accepted"
fi
assert_has "$ART/logs/bad_steps.log" "reverse_earth:"
if ./build/reverse_earth run --steps nope > "$ART/logs/bad_steps2.log" 2>&1; then
  fail "run --steps nope was accepted"
fi
echo "PASS CLI help/exit-code/config validation"

echo "== real data pin + verifier + malformed-data negatives =="
need_file data/era5_10x10_2024-01-01.json
DATA_SHA="$(shasum -a 256 data/era5_10x10_2024-01-01.json | awk '{print $1}')"
[ "$DATA_SHA" = "a8881e25e87bec9e59f37af2c4157e3f2f5af3e882f55a71d2cb1476a887ea98" ] \
  || fail "real data SHA-256 mismatch: $DATA_SHA"
DATA_BYTES="$(wc -c < data/era5_10x10_2024-01-01.json | tr -d ' ')"
[ "$DATA_BYTES" = "120175" ] || fail "real data byte size mismatch: $DATA_BYTES"
./build/reverse_earth verify-data > "$ART/logs/verify_data.log"
assert_line "$ART/logs/verify_data.log" "schema reverse-earth/2"
assert_line "$ART/logs/verify_data.log" "data_ok 1"
assert_line "$ART/logs/verify_data.log" "source data/era5_10x10_2024-01-01.json"
assert_line "$ART/logs/verify_data.log" "locations 100"
assert_line "$ART/logs/verify_data.log" "pressure_min_centihpa 98220"
assert_line "$ART/logs/verify_data.log" "pressure_max_centihpa 102220"
assert_line "$ART/logs/verify_data.log" "wind_speed_max_centi_kmh 7440"
assert_line "$ART/logs/verify_data.log" "wind_dir_min_deg 16"
assert_line "$ART/logs/verify_data.log" "wind_dir_max_deg 357"
assert_line "$ART/logs/verify_data.log" "h_anomaly_min_centihpa -3131"
assert_line "$ART/logs/verify_data.log" "h_anomaly_max_centihpa 869"
assert_line "$ART/logs/verify_data.log" "u_anomaly_min -4821"
assert_line "$ART/logs/verify_data.log" "u_anomaly_max 5082"
assert_line "$ART/logs/verify_data.log" "v_anomaly_min -2318"
assert_line "$ART/logs/verify_data.log" "v_anomaly_max 3346"
cp data/era5_10x10_2024-01-01.json build/data_truncated.json
truncate -s 60000 build/data_truncated.json
if ./build/reverse_earth verify-data build/data_truncated.json > "$ART/logs/verify_trunc.log" 2>&1; then
  fail "truncated data was accepted"
fi
assert_has "$ART/logs/verify_trunc.log" "reverse_earth:"
printf '{"hourly":{"pressure_msl":[12.3.4]}}' > build/data_bad_token.json
if ./build/reverse_earth verify-data build/data_bad_token.json > "$ART/logs/verify_bad_token.log" 2>&1; then
  fail "bad numeric token data was accepted"
fi
if ./build/reverse_earth verify-data data/missing.json > "$ART/logs/verify_missing.log" 2>&1; then
  fail "missing data file was accepted"
fi
if ./build/reverse_earth run --data build/data_truncated.json > "$ART/logs/run_bad_data.log" 2>&1; then
  fail "run accepted truncated data"
fi
echo "PASS data verifier + negative data/config checks"

echo "== 10x10 rotating shallow-water kernel (VM, rewind, gates, budgets) =="
$COYOTE check src/shallow_water.cy > "$ART/logs/cy_check.log" 2>&1 || fail "check failed"
assert_has "$ART/logs/cy_check.log" "✓ src/shallow_water.cy — checked"
assert_line "$ART/logs/cy_check.log" "  host:     6 fns (0 reflex), 0 globals, 3 structs, 2 enums"

$COYOTE run src/shallow_water.cy --cpu > "$ART/logs/cy_run.log" 2>&1 || fail "run failed"
assert_line "$ART/logs/cy_run.log" "grid 10x10"
assert_line "$ART/logs/cy_run.log" "cells 100"
assert_line "$ART/logs/cy_run.log" "fields 600"
assert_line "$ART/logs/cy_run.log" "steps 10000"
assert_line "$ART/logs/cy_run.log" "bias 1125899906842624"
assert_line "$ART/logs/cy_run.log" "digest_initial -7469945262035820451"
assert_line "$ART/logs/cy_run.log" "digest_forward -5987369560349206378"
assert_line "$ART/logs/cy_run.log" "digest_rewound -7469945262035820451"
assert_line "$ART/logs/cy_run.log" "energy_initial 720786013"
assert_line "$ART/logs/cy_run.log" "energy_forward 1013594502"
assert_line "$ART/logs/cy_run.log" "sum_h_initial 112589990684262420"
assert_line "$ART/logs/cy_run.log" "sum_h_forward 112589990684262420"
assert_line "$ART/logs/cy_run.log" "area_mean_conserved 1"
assert_line "$ART/logs/cy_run.log" "xor_diff 0"
assert_line "$ART/logs/cy_run.log" "recovered 1"
assert_line "$ART/logs/cy_run.log" "result ok"
$COYOTE run src/shallow_water.cy --cpu > "$ART/logs/cy_run2.log" 2>&1 || fail "second run failed"
cmp -s "$ART/logs/cy_run.log" "$ART/logs/cy_run2.log" || fail "VM run is not deterministic"

$COYOTE revcheck src/shallow_water.cy > "$ART/logs/revcheck_main.log" 2>&1 || fail "revcheck failed"
assert_line "$ART/logs/revcheck_main.log" "✓ pass — inv∘f = id on every rev pair"
assert_has "$ART/logs/revcheck_main.log" "sw_step ↔ sw_step_inv                max|Δ| 0.000000"

# Gate netlist: full JSON is temporary in build/; the pinned artifact is gzip -n.
$COYOTE rev_emit src/shallow_water.cy --json > build/shallow_water.net.json 2> "$ART/logs/rev_emit_main.err" || fail "rev_emit failed"
need_file build/shallow_water.net.json
assert_has build/shallow_water.net.json '"gates": 2093600'
assert_has build/shallow_water.net.json '"wires": 537600'
assert_has build/shallow_water.net.json '"garbage_bits_max": 0'
assert_has build/shallow_water.net.json '"landauer_floor_joules": 0.0'
assert_has build/shallow_water.net.json '"supported": true'
NET_RAW_SHA="$(shasum -a 256 build/shallow_water.net.json | awk '{print $1}')"
NET_RAW_BYTES="$(wc -c < build/shallow_water.net.json | tr -d ' ')"
RE_SHA="$($COYOTE rev_emit src/shallow_water.cy --json 2> /dev/null | shasum -a 256 | awk '{print $1}')"
[ "$RE_SHA" = "$NET_RAW_SHA" ] || fail "rev_emit main is not deterministic ($NET_RAW_SHA vs $RE_SHA)"
gzip -n -9 -c build/shallow_water.net.json > "$ART/shallow_water.net.json.gz" || fail "gzip netlist failed"
rm -f build/shallow_water.net.json
gzip -t "$ART/shallow_water.net.json.gz" || fail "gzip -t failed"
NET_GZ_SHA="$(shasum -a 256 "$ART/shallow_water.net.json.gz" | awk '{print $1}')"
NET_GZ_BYTES="$(wc -c < "$ART/shallow_water.net.json.gz" | tr -d ' ')"
UNZ_SHA="$(gzip -dc "$ART/shallow_water.net.json.gz" | shasum -a 256 | awk '{print $1}')"
[ "$UNZ_SHA" = "$NET_RAW_SHA" ] || fail "gzip roundtrip digest mismatch"
echo "PASS rev_emit 10x10: 2093600 gates 537600 wires garbage 0; raw $NET_RAW_BYTES B -> gz $NET_GZ_BYTES B"

$COYOTE therm src/shallow_water.cy > "$ART/logs/therm_main.log" 2>&1 || fail "therm main failed"
assert_has "$ART/logs/therm_main.log" "gates 2093600  garbage 0 bits  Landauer 0.000e0 J"
assert_line "$ART/logs/therm_main.log" "✓ pass — every declared thermodynamic bound holds"

$COYOTE revtrain src/shallow_water.cy --steps 8 > "$ART/logs/revtrain_main.log" 2>&1 || fail "revtrain main failed"
assert_has "$ART/logs/revtrain_main.log" "chain 8, tape 0 ctx, recovered bit-exact"
assert_has "$ART/logs/revtrain_main.log" "✓ pass — the training run is a bijection; the inverse recovers the initial model"

$COYOTE adiabatic src/shallow_water.cy --json > "$ART/shallow_water.adi.json" 2> "$ART/logs/adi_main.err" || fail "adiabatic main failed"
assert_has "$ART/shallow_water.adi.json" '"gates": 2093600'
assert_has "$ART/shallow_water.adi.json" '"recovery": 7.380155720659819'
REC1="$(grep -m1 '"recovery":' "$ART/shallow_water.adi.json" | tr -d ' ,' | cut -d: -f2)"
awk -v r="$REC1" 'BEGIN { exit !(r > 1.0) }' || fail "adiabatic recovery is not > 1 ($REC1)"
echo "PASS adiabatic 10x10: recovery ${REC1}x @ 1us (circuit-level model)"

echo "== 4-cell wave core (all-input proof + certificate + encryption) =="
$COYOTE check src/sw_core.cy > "$ART/logs/core_check.log" 2>&1 || fail "core check failed"
assert_has "$ART/logs/core_check.log" "✓ src/sw_core.cy — checked"

$COYOTE run src/sw_core.cy --cpu > "$ART/logs/core_run.log" 2>&1 || fail "core run failed"
assert_line "$ART/logs/core_run.log" "core_cells 4"
assert_line "$ART/logs/core_run.log" "core_roundtrip_ok 1"
assert_line "$ART/logs/core_run.log" "result ok"

$COYOTE revcheck src/sw_core.cy > "$ART/logs/core_revcheck.log" 2>&1 || fail "core revcheck failed"
assert_line "$ART/logs/core_revcheck.log" "✓ pass — inv∘f = id on every rev pair"
assert_has "$ART/logs/core_revcheck.log" "wave_core_step ↔ wave_core_step_inv"

$COYOTE rev_emit src/sw_core.cy --json > "$ART/sw_core.net.json" 2> "$ART/logs/rev_emit_core.err" || fail "core rev_emit failed"
assert_has "$ART/sw_core.net.json" '"gates": 28240'
assert_has "$ART/sw_core.net.json" '"wires": 7168'
assert_has "$ART/sw_core.net.json" '"garbage_bits_max": 0'
assert_has "$ART/sw_core.net.json" '"landauer_floor_joules": 0.0'

$COYOTE therm src/sw_core.cy > "$ART/logs/therm_core.log" 2>&1 || fail "core therm failed"
assert_has "$ART/logs/therm_core.log" "gates 28240  garbage 0 bits  Landauer 0.000e0 J"
assert_line "$ART/logs/therm_core.log" "✓ pass — every declared thermodynamic bound holds"

$COYOTE certify src/sw_core.cy -o "$ART/certs/sw_core.cert.json" > "$ART/logs/certify_core.log" 2>&1 || fail "core certify failed"
assert_has "$ART/logs/certify_core.log" "✓ certified"
assert_has "$ART/certs/sw_core.cert.json" '"verdict": "CERTIFIED"'
$COYOTE certify --check "$ART/certs/sw_core.cert.json" > "$ART/logs/certify_core_check.log" 2>&1 || fail "core certify --check failed"
assert_has "$ART/logs/certify_core_check.log" "✓ certificate verified — all claims hold"

$COYOTE xlate src/sw_core.cy > "$ART/logs/xlate_core.log" 2>&1 || fail "core xlate failed"
assert_has "$ART/logs/xlate_core.log" "✓ wave_core_step"
assert_has "$ART/logs/xlate_core.log" "✓ pass — artifact refines source on every checked case"
$COYOTE xlate src/sw_core.cy --netlist "$ART/sw_core.net.json" > "$ART/logs/xlate_core_netlist.log" 2>&1 || fail "core xlate --netlist failed"
assert_has "$ART/logs/xlate_core_netlist.log" "✓ pass — artifact refines source on every checked case"

$COYOTE enc_rev src/sw_core.cy --json > "$ART/sw_core.enc.json" 2> "$ART/logs/enc_core.err" || fail "core enc_rev failed"
assert_has "$ART/sw_core.enc.json" '"verdict":"pass"'
assert_has "$ART/sw_core.enc.json" '"faithful":true'
assert_has "$ART/sw_core.enc.json" '"inverse_labels":true'
assert_has "$ART/sw_core.enc.json" '"valid_label_collisions":0'
assert_has "$ART/sw_core.enc.json" '"table_entries":306784'
assert_has "$ART/sw_core.enc.json" '"gates":28240'
echo "PASS enc_rev core: 28240 gates, 306784 table entries, 0 wrong-key collisions"

PROVE_START="$(date +%s)"
$COYOTE prove src/sw_core.cy --fn wave_core_step -o "$ART/proofs/wave_core_step.proof.json" > "$ART/logs/prove_core.log" 2>&1 || fail "core prove failed"
PROVE_END="$(date +%s)"
PROVE_ELAPSED="$((PROVE_END - PROVE_START))"
[ "$PROVE_ELAPSED" -le 15 ] || fail "core prove exceeded 15 s (${PROVE_ELAPSED}s)"
assert_has "$ART/logs/prove_core.log" "netlist 28240 gates · 7168 wires · 512 input bits"
assert_has "$ART/logs/prove_core.log" "✓ theorem equiv_forward: netlist equals source semantics for all 2^512 inputs"
assert_has "$ART/logs/prove_core.log" "✓ theorem reversing_restores_every_wire: kernel rule checked — all 28240 gates are involutions, reverse restores all 7168 wires"
assert_has "$ART/logs/prove_core.log" "✓ pass — machine-checked for all inputs"

[ -x "$C11" ] || fail "missing C11 checker at $C11"
"$C11" "$ART/proofs/wave_core_step.proof.json" > "$ART/logs/c11_core.log" 2>&1 || fail "C11 checker rejected proof"
assert_has "$ART/logs/c11_core.log" "PASS verify_proof: wave_core_step · src/sw_core.cy"
assert_has "$ART/logs/c11_core.log" "theorems: equiv_forward, reversing_restores_every_wire"

$COYOTE adiabatic src/sw_core.cy --json > "$ART/sw_core.adi.json" 2> "$ART/logs/adi_core.err" || fail "adiabatic core failed"
assert_has "$ART/sw_core.adi.json" '"gates": 28240'
assert_has "$ART/sw_core.adi.json" '"recovery": 7.216575628151359'
echo "PASS prove core: ${PROVE_ELAPSED}s, machine-checked for all 2^512 inputs, C11 re-check PASS"

echo "== exact integer reference model (Rust) and VM parity (10000 fwd + 10000 inv) =="
./build/reverse_earth run > "$ART/logs/rust_run.log"
assert_line "$ART/logs/rust_run.log" "grid 10x10"
assert_line "$ART/logs/rust_run.log" "cells 100"
assert_line "$ART/logs/rust_run.log" "fields 600"
assert_line "$ART/logs/rust_run.log" "steps 10000"
assert_line "$ART/logs/rust_run.log" "source data/era5_10x10_2024-01-01.json"
assert_line "$ART/logs/rust_run.log" "pressure_min_centihpa 98220"
assert_line "$ART/logs/rust_run.log" "pressure_max_centihpa 102220"
assert_line "$ART/logs/rust_run.log" "wind_speed_max_centi_kmh 7440"
assert_line "$ART/logs/rust_run.log" "h_anomaly_min_centihpa -3131"
assert_line "$ART/logs/rust_run.log" "h_anomaly_max_centihpa 869"
assert_line "$ART/logs/rust_run.log" "u_anomaly_min -4821"
assert_line "$ART/logs/rust_run.log" "u_anomaly_max 5082"
assert_line "$ART/logs/rust_run.log" "v_anomaly_min -2318"
assert_line "$ART/logs/rust_run.log" "v_anomaly_max 3346"
assert_line "$ART/logs/rust_run.log" "digest_initial -7469945262035820451"
assert_line "$ART/logs/rust_run.log" "digest_forward -5987369560349206378"
assert_line "$ART/logs/rust_run.log" "digest_rewound -7469945262035820451"
assert_line "$ART/logs/rust_run.log" "energy_initial 720786013"
assert_line "$ART/logs/rust_run.log" "energy_forward 1013594502"
assert_line "$ART/logs/rust_run.log" "energy_min 593802545"
assert_line "$ART/logs/rust_run.log" "energy_max 1523938801"
assert_line "$ART/logs/rust_run.log" "traj_abs_anomaly_max 9853"
assert_line "$ART/logs/rust_run.log" "final_anomaly_min -6168"
assert_line "$ART/logs/rust_run.log" "final_anomaly_max 5368"
assert_line "$ART/logs/rust_run.log" "sum_h_initial 112589990684262420"
assert_line "$ART/logs/rust_run.log" "sum_h_forward 112589990684262420"
assert_line "$ART/logs/rust_run.log" "area_mean_conserved 1"
assert_line "$ART/logs/rust_run.log" "persistence_l2_sq 944132645"
assert_line "$ART/logs/rust_run.log" "stored_min 1125899906832771"
assert_line "$ART/logs/rust_run.log" "stored_max 1125899906852465"
assert_line "$ART/logs/rust_run.log" "all_stored_positive 1"
assert_line "$ART/logs/rust_run.log" "rewind_xor_diff 0"
assert_line "$ART/logs/rust_run.log" "rewind_max_delta 0"
assert_line "$ART/logs/rust_run.log" "checkpoint_bytes_avoided 48000000"
assert_line "$ART/logs/rust_run.log" "result ok"
for key in grid cells fields steps bias digest_initial digest_forward digest_rewound energy_initial energy_forward sum_h_initial sum_h_forward area_mean_conserved; do
  A="$(keyval "$ART/logs/cy_run.log" "$key")"
  B="$(keyval "$ART/logs/rust_run.log" "$key")"
  [ -n "$A" ] || fail "VM log lacks $key"
  [ "$A" = "$B" ] || fail "parity mismatch for $key: vm=$A rust=$B"
done
./build/reverse_earth run > "$ART/logs/rust_run2.log"
cmp -s "$ART/logs/rust_run.log" "$ART/logs/rust_run2.log" || fail "Rust reference is not deterministic"
echo "PASS reference parity: 10000 fwd + 10000 inv steps on 600 i64 fields; 48,000,000 checkpoint bytes avoided"

echo "== exact integer adjoint at 10x10 scale =="
./build/reverse_earth adjoint > "$ART/logs/rust_adjoint.log"
assert_line "$ART/logs/rust_adjoint.log" "adjoint_dims 600"
assert_line "$ART/logs/rust_adjoint.log" "adjoint_steps 16"
assert_line "$ART/logs/rust_adjoint.log" "adjoint_identity_lhs 1212223"
assert_line "$ART/logs/rust_adjoint.log" "adjoint_identity_rhs 1212223"
assert_line "$ART/logs/rust_adjoint.log" "adjoint_identity_residual 0"
assert_line "$ART/logs/rust_adjoint.log" "finite_diff_steps 6"
assert_line "$ART/logs/rust_adjoint.log" "finite_diff_scale 64"
assert_line "$ART/logs/rust_adjoint.log" "finite_diff_residual 0"
assert_line "$ART/logs/rust_adjoint.log" "gradient_lhs 155648"
assert_line "$ART/logs/rust_adjoint.log" "gradient_rhs 155648"
assert_line "$ART/logs/rust_adjoint.log" "gradient_check_residual 0"
assert_line "$ART/logs/rust_adjoint.log" "adjoint_ok 1"
assert_line "$ART/logs/rust_adjoint.log" "result ok"
ADJ_LHS="$(keyval "$ART/logs/rust_adjoint.log" adjoint_identity_lhs)"
ADJ_RHS="$(keyval "$ART/logs/rust_adjoint.log" adjoint_identity_rhs)"
ADJ_NONTRIVIAL="$(keyval "$ART/logs/rust_adjoint.log" finite_diff_residual)"
[ "$ADJ_LHS" = "$ADJ_RHS" ] || fail "adjoint identity sides disagree"
[ "$ADJ_LHS" != "0" ] || fail "adjoint identity check is trivial (zero)"
[ "$ADJ_NONTRIVIAL" = "0" ] || fail "finite-difference residual nonzero"
echo "PASS adjoint: <A^16 v,w> = <v,(A^T)^16 w> = $ADJ_LHS; finite-diff 6 steps residual 0; gradient residual 0"

echo "== benchmark receipt =="
./build/reverse_earth bench --steps 100000 > "$ART/bench.json"
assert_has "$ART/bench.json" '"schema": "reverse-earth/bench/2"'
assert_has "$ART/bench.json" '"grid": "10x10"'
assert_has "$ART/bench.json" '"cells": 100'
assert_has "$ART/bench.json" '"fields": 600'
assert_has "$ART/bench.json" '"steps_forward": 100000'
assert_has "$ART/bench.json" '"steps_inverse": 100000'
assert_has "$ART/bench.json" '"checkpoint_bytes_avoided": 480000000'
assert_has "$ART/bench.json" '"rewind_xor_diff": 0'
assert_has "$ART/bench.json" '"bench_ok": 1'
BENCH_RATE="$(json_num "$ART/bench.json" cell_steps_per_sec)"
[ "${BENCH_RATE:-0}" -gt 0 ] || fail "bench cell_steps_per_sec not positive"
echo "PASS bench: ${BENCH_RATE} cell-steps/s (reference), 100000 fwd + 100000 inv"

echo "== fail-closed negative controls =="
# 1. Tamper one gate in the emitted core netlist -> xlate must reject it.
./build/reverse_earth tamper "$ART/sw_core.net.json" "$ART/sw_core.tampered.net.json" > "$ART/logs/tamper_net.log"
if $COYOTE xlate src/sw_core.cy --netlist "$ART/sw_core.tampered.net.json" > "$ART/logs/xlate_tamper.log" 2>&1; then
  fail "tampered netlist was accepted by xlate"
fi
assert_has "$ART/logs/xlate_tamper.log" "✗ fail — artifact and source semantics disagree"

# 2. Truncate the stored all-input proof -> C11 checker must reject it.
cp "$ART/proofs/wave_core_step.proof.json" "$ART/proofs/tampered.proof.json"
truncate -s -1 "$ART/proofs/tampered.proof.json"
if "$C11" "$ART/proofs/tampered.proof.json" > "$ART/logs/c11_tamper.log" 2>&1; then
  fail "tampered proof was accepted by the C11 checker"
fi
assert_has "$ART/logs/c11_tamper.log" "FAIL verify_proof"

# 3. Tamper a claim value in the certificate -> certify --check must reject it.
sed 's/"gates": 28240/"gates": 28241/g' "$ART/certs/sw_core.cert.json" > "$ART/certs/tampered.cert.json"
assert_has "$ART/certs/tampered.cert.json" '"gates": 28241'
if $COYOTE certify --check "$ART/certs/tampered.cert.json" > "$ART/logs/cert_tamper.log" 2>&1; then
  fail "tampered certificate was accepted"
fi
assert_has "$ART/logs/cert_tamper.log" "✗ certificate claims broken"

# 4. Tamper the source after certification -> certify --check must void it.
rm -rf build/cert_repo
mkdir -p build/cert_repo/src build/cert_repo/certs
cp src/sw_core.cy build/cert_repo/src/sw_core.cy
cp "$ART/certs/sw_core.cert.json" build/cert_repo/certs/sw_core.cert.json
printf '\n// tampered\n' >> build/cert_repo/src/sw_core.cy
if ( cd build/cert_repo && $COYOTE certify --check certs/sw_core.cert.json > "$ART/logs/cert_source_tamper.log" 2>&1 ); then
  fail "certificate over tampered source was accepted"
fi
assert_has "$ART/logs/cert_source_tamper.log" "✗ source changed since certification — certificate void"
rm -rf build/cert_repo
rm -f "$ART/sw_core.tampered.net.json" "$ART/proofs/tampered.proof.json" "$ART/certs/tampered.cert.json"

# 5. Tamper a pinned data byte -> SHA pin mismatch must be detectable.
cp data/era5_10x10_2024-01-01.json build/data_tampered.json
sed -i '' 's/"pressure_msl":\[1019.2/"pressure_msl":[1019.3/' build/data_tampered.json
BAD_DATA_SHA="$(shasum -a 256 build/data_tampered.json | awk '{print $1}')"
[ "$BAD_DATA_SHA" != "$DATA_SHA" ] || fail "tampered data pin did not change"
if ./build/reverse_earth verify-data build/data_tampered.json > "$ART/logs/verify_tampered_data.log" 2>&1; then
  # structurally valid JSON still passes schema checks; the SHA pin is the tamper gate
  assert_has "$ART/logs/verify_tampered_data.log" "data_ok 1"
  echo "NOTE tampered data remains schema-valid; SHA-256 pin catches it (as required)"
fi
rm -f build/data_tampered.json
echo "PASS negative controls: tampered netlist, proof, certificate, source, and data pin"

echo "== receipts and SHA-256 pins =="
RAW_NET_SHA="$NET_RAW_SHA"
GZ_NET_SHA="$NET_GZ_SHA"
{
  echo "project reverse-earth"
  echo "schema reverse-earth/2"
  echo "data_sha256 $DATA_SHA"
  echo "data_bytes $DATA_BYTES"
  echo "data_source https://archive-api.open-meteo.com/v1/archive (ERA5 reanalysis, 2024-01-01T00:00 UTC, 10x10 30..48N x -45..0E, pressure_msl + wind_speed_10m + wind_direction_10m)"
  echo "grid 10x10"
  echo "cells 100"
  echo "fields 600"
  echo "steps 10000"
  echo "levels 2"
  echo "gates_main 2093600"
  echo "wires_main 537600"
  echo "netlist_raw_bytes $NET_RAW_BYTES"
  echo "netlist_raw_sha256 $RAW_NET_SHA"
  echo "netlist_gz_bytes $NET_GZ_BYTES"
  echo "netlist_gz_sha256 $GZ_NET_SHA"
  echo "gates_core 28240"
  echo "wires_core 7168"
  echo "digest_initial $(keyval "$ART/logs/cy_run.log" digest_initial)"
  echo "digest_forward $(keyval "$ART/logs/cy_run.log" digest_forward)"
  echo "digest_rewound $(keyval "$ART/logs/cy_run.log" digest_rewound)"
  echo "energy_initial $(keyval "$ART/logs/cy_run.log" energy_initial)"
  echo "energy_forward $(keyval "$ART/logs/cy_run.log" energy_forward)"
  echo "energy_min $(keyval "$ART/logs/rust_run.log" energy_min)"
  echo "energy_max $(keyval "$ART/logs/rust_run.log" energy_max)"
  echo "traj_abs_anomaly_max $(keyval "$ART/logs/rust_run.log" traj_abs_anomaly_max)"
  echo "sum_h_initial $(keyval "$ART/logs/cy_run.log" sum_h_initial)"
  echo "sum_h_forward $(keyval "$ART/logs/cy_run.log" sum_h_forward)"
  echo "area_mean_conserved 1"
  echo "rewind_xor_diff 0"
  echo "rewind_max_delta 0"
  echo "checkpoint_bytes_avoided 48000000"
  echo "adiabatic_recovery_1us_main ${REC1}"
  echo "adiabatic_recovery_1us_core 7.216575628151359"
  echo "prove_core_seconds ${PROVE_ELAPSED}"
  echo "adjoint_dims 600"
  echo "adjoint_steps 16"
  echo "adjoint_identity_lhs ${ADJ_LHS}"
  echo "adjoint_identity_rhs ${ADJ_RHS}"
  echo "adjoint_identity_residual 0"
  echo "finite_diff_steps 6"
  echo "finite_diff_scale 64"
  echo "finite_diff_residual 0"
  echo "gradient_lhs 155648"
  echo "gradient_rhs 155648"
  echo "gradient_check_residual 0"
  echo "enc_rev_table_entries 306784"
  echo "enc_rev_wrong_key_collisions 0"
  echo "bench_cell_steps_per_sec ${BENCH_RATE}"
  echo "proof_sha256 $(shasum -a 256 "$ART/proofs/wave_core_step.proof.json" | awk '{print $1}')"
  echo "cert_sha256 $(shasum -a 256 "$ART/certs/sw_core.cert.json" | awk '{print $1}')"
} > "$ART/SUMMARY.txt.tmp"
mv "$ART/SUMMARY.txt.tmp" "$ART/SUMMARY.txt"
need_file "$ART/SUMMARY.txt"

cat > "$ART/report.json.tmp" <<EOF
{
  "schema": "reverse-earth/2",
  "grid": "10x10",
  "cells": 100,
  "fields": 600,
  "steps_forward": 10000,
  "steps_inverse": 10000,
  "data_sha256": "$DATA_SHA",
  "data_bytes": $DATA_BYTES,
  "gates_main": 2093600,
  "wires_main": 537600,
  "netlist_raw_bytes": $NET_RAW_BYTES,
  "netlist_gz_bytes": $NET_GZ_BYTES,
  "netlist_raw_sha256": "$RAW_NET_SHA",
  "netlist_gz_sha256": "$GZ_NET_SHA",
  "gates_core": 28240,
  "wires_core": 7168,
  "digest_initial": "$(keyval "$ART/logs/cy_run.log" digest_initial)",
  "digest_forward": "$(keyval "$ART/logs/cy_run.log" digest_forward)",
  "digest_rewound": "$(keyval "$ART/logs/cy_run.log" digest_rewound)",
  "rewind_xor_diff": 0,
  "rewind_max_delta": 0,
  "checkpoint_bytes_avoided": 48000000,
  "area_mean_conserved": true,
  "adiabatic_recovery_1us_main": 7.380155720659819,
  "adiabatic_recovery_1us_core": 7.216575628151359,
  "adjoint_dims": 600,
  "adjoint_steps": 16,
  "adjoint_identity_lhs": 1212223,
  "adjoint_identity_residual": 0,
  "finite_diff_steps": 6,
  "finite_diff_residual": 0,
  "gradient_check_residual": 0,
  "enc_rev_table_entries": 306784,
  "enc_rev_wrong_key_collisions": 0,
  "proof_sha256": "$(shasum -a 256 "$ART/proofs/wave_core_step.proof.json" | awk '{print $1}')",
  "cert_sha256": "$(shasum -a 256 "$ART/certs/sw_core.cert.json" | awk '{print $1}')"
}
EOF
mv "$ART/report.json.tmp" "$ART/report.json"

shasum -a 256 \
  LICENSE \
  Makefile \
  README.md \
  docs/MODEL.md \
  docs/LIMITS.md \
  src/shallow_water.cy \
  src/sw_core.cy \
  data/era5_10x10_2024-01-01.json \
  data/SOURCES.md \
  tools/reverse_earth.rs \
  tools/wind_table.rs \
  tools/verify_proof_c11 \
  tests/prove_earth.sh \
  tests/verify_earth.sh \
  artifacts/shallow_water.net.json.gz \
  artifacts/shallow_water.adi.json \
  artifacts/sw_core.net.json \
  artifacts/sw_core.enc.json \
  artifacts/sw_core.adi.json \
  artifacts/certs/sw_core.cert.json \
  artifacts/proofs/wave_core_step.proof.json \
  artifacts/logs/rust_run.log \
  artifacts/logs/rust_adjoint.log \
  artifacts/logs/cy_run.log \
  artifacts/logs/verify_data.log \
  artifacts/bench.json \
  artifacts/SUMMARY.txt \
  artifacts/report.json > SHA256SUMS
shasum -a 256 -c SHA256SUMS > "$ART/logs/sha_check.log" || fail "SHA256SUMS check failed"
sed '1s/^[0-9a-f]\{64\}/0000000000000000000000000000000000000000000000000000000000000000/' SHA256SUMS > build/SHA256SUMS.tampered
if shasum -a 256 -c build/SHA256SUMS.tampered > "$ART/logs/sha_tamper.log" 2>&1; then
  fail "tampered SHA256SUMS passed"
fi
assert_has "$ART/logs/sha_tamper.log" "FAILED"
rm -f build/SHA256SUMS.tampered
echo "PASS SHA-256SUMS: $(wc -l < SHA256SUMS | tr -d ' ') pins verified, tamper rejected"

echo "== prove_earth PASS =="
