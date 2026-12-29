#!/usr/bin/env bash
# Fail-closed proof harness for RevFormer.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
ART="${ARTIFACTS:-$ROOT/artifacts}"
C11="$ROOT/tools/verify_proof_c11"
BIN="$ROOT/build/revformer"
mkdir -p "$ART/logs" "$ART/proofs" "$ART/certs"

fail() { echo "FAIL: $*" >&2; exit 1; }
need_file() { [ -s "$1" ] || fail "missing or empty file: $1"; }
assert_has() {
  local f="$1" txt="$2"
  need_file "$f"
  grep -Fq -- "$txt" "$f" || fail "missing '$txt' in $f"
}
assert_line() {
  local f="$1" line="$2"
  need_file "$f"
  grep -Fxq -- "$line" "$f" || fail "missing exact line '$line' in $f"
}
json_val() {
  # json_val <file> <key> — first numeric value for key
  local f="$1" key="$2"
  grep -m1 "\"$key\"" "$f" | sed -E 's/.*:[[:space:]]*"?([^",}]+)"?,?[[:space:]]*$/\1/'
}
fcmp_lt() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a < b) }'; }

[ -x "$COYOTE" ] || fail "missing coyote-apple at $COYOTE"
[ -x "$C11" ] || fail "missing C11 checker at $C11"
[ -x "$BIN" ] || fail "missing build/revformer (run make build)"

echo "== revformer: deterministic train + quantize + emit"
"$BIN" selftest > "$ART/logs/selftest.log" 2>&1 || fail "selftest failed"
assert_has "$ART/logs/selftest.log" "gradcheck max abs err = "
gc="$(awk -F'= ' '/gradcheck max abs err/{print $2}' "$ART/logs/selftest.log")"
awk -v g="$gc" 'BEGIN { exit !(g < 1e-4) }' || fail "gradcheck error too large: $gc"

"$BIN" train data/corpus.txt "$ART" > "$ART/logs/train.log" 2>&1 || fail "train failed"
assert_has "$ART/logs/train.log" "exact:"
assert_has "$ART/logs/train.log" "unigram heldout_ce"
need_file "$ART/metrics.json"
need_file "$ART/model_q.txt"
need_file "$ART/reversible.json"
need_file "$ART/ungenerate.json"
need_file src/revformer.cy
need_file src/revformer_core.cy

exact_te="$(json_val "$ART/metrics.json" exact_heldout_ce)"
float_te="$(json_val "$ART/metrics.json" float_heldout_ce)"
uni_te="$(json_val "$ART/metrics.json" unigram_heldout_ce)"
exact_tr="$(json_val "$ART/metrics.json" exact_train_ce)"
exact_acc="$(json_val "$ART/metrics.json" exact_heldout_acc)"
uni_acc="$(json_val "$ART/metrics.json" unigram_heldout_acc)"
fcmp_lt "$exact_te" "$uni_te" || fail "exact heldout CE ($exact_te) is not below unigram CE ($uni_te)"
fcmp_lt "$exact_tr" "$uni_te" || fail "exact train CE ($exact_tr) is not below unigram CE ($uni_te)"
awk -v a="$exact_te" -v b="$float_te" 'BEGIN { d=a-b; if (d<0) d=-d; exit !(d < 0.05) }' \
  || fail "quantization gap too large: float $float_te exact $exact_te"
fcmp_lt "$uni_acc" "$exact_acc" || fail "exact accuracy ($exact_acc) is not above unigram ($uni_acc)"
echo "PASS train exact_heldout_ce=$exact_te unigram_ce=$uni_te float_ce=$float_te acc=$exact_acc"

echo "== revformer: zero-stored-activation backward + un-generate"
assert_has "$ART/reversible.json" '"activation_mismatches": 0'
assert_has "$ART/reversible.json" '"init_mismatches": 0'
assert_has "$ART/reversible.json" '"reversible_activation_bytes_total": 0'
assert_has "$ART/reversible.json" '"baseline_activation_bytes_total": 17451072'
assert_has "$ART/reversible.json" '"tamper_detected": 1'
assert_has "$ART/reversible.json" '"tamper_equal": 0'
fwd_sha="$(json_val "$ART/reversible.json" forward_activation_sha256)"
rec_sha="$(json_val "$ART/reversible.json" recomputed_activation_sha256)"
[ "$fwd_sha" = "$rec_sha" ] || fail "activation sha mismatch: $fwd_sha vs $rec_sha"
init_sha="$(json_val "$ART/reversible.json" forward_init_sha256)"
rec_init_sha="$(json_val "$ART/reversible.json" recovered_init_sha256)"
[ "$init_sha" = "$rec_init_sha" ] || fail "init sha mismatch: $init_sha vs $rec_init_sha"
assert_has "$ART/ungenerate.json" '"recovered_initial_matches": 1'
assert_has "$ART/ungenerate.json" '"last_token_exact": 1'
recovered_tok="$(json_val "$ART/ungenerate.json" recovered_last_token)"
original_tok="$(json_val "$ART/ungenerate.json" original_last_token)"
[ "$recovered_tok" = "$original_tok" ] || fail "un-generate token mismatch $recovered_tok vs $original_tok"
echo "PASS reversible examples=$(json_val "$ART/reversible.json" examples) baseline_bytes=$(json_val "$ART/reversible.json" baseline_activation_bytes_total) rev_bytes=$(json_val "$ART/reversible.json" reversible_activation_bytes_total) token=$recovered_tok/$original_tok"

echo "== revformer: check + run (VM parity with exact Rust forward)"
"$COYOTE" check src/revformer.cy > "$ART/logs/check_main.log" 2>&1 || fail "check main"
assert_has "$ART/logs/check_main.log" "checked"
"$COYOTE" check src/revformer_core.cy > "$ART/logs/check_core.log" 2>&1 || fail "check core"
assert_has "$ART/logs/check_core.log" "checked"
"$COYOTE" run src/revformer.cy --cpu > "$ART/logs/run_main.log" 2>&1 || fail "run main"
assert_line "$ART/logs/run_main.log" "roundtrip ok = 1"
assert_line "$ART/logs/run_main.log" "xor_diff_fields = 0"
expected="$(grep '^forward ' "$ART/expected_forward.txt")"
grep -Fxq -- "$expected" "$ART/logs/run_main.log" || fail "VM forward state != exact Rust forward"
"$COYOTE" run src/revformer_core.cy --cpu > "$ART/logs/run_core.log" 2>&1 || fail "run core"
assert_line "$ART/logs/run_core.log" "core roundtrip ok = 1"
echo "PASS run parity"

echo "== revformer: revcheck"
"$COYOTE" revcheck src/revformer.cy > "$ART/logs/revcheck_main.log" 2>&1 || fail "revcheck main"
assert_line "$ART/logs/revcheck_main.log" "✓ pass — inv∘f = id on every rev pair"
assert_has "$ART/logs/revcheck_main.log" "max|Δ| 0.000000"
"$COYOTE" revcheck src/revformer_core.cy > "$ART/logs/revcheck_core.log" 2>&1 || fail "revcheck core"
assert_line "$ART/logs/revcheck_core.log" "✓ pass — inv∘f = id on every rev pair"
assert_has "$ART/logs/revcheck_core.log" "max|Δ| 0.000000"

echo "== revformer: rev_emit (zero garbage)"
"$COYOTE" rev_emit src/revformer.cy --json > "$ART/revformer.net.json" 2> "$ART/logs/rev_emit_main.err" || fail "rev_emit main"
"$COYOTE" rev_emit src/revformer_core.cy --json > "$ART/revformer_core.net.json" 2> "$ART/logs/rev_emit_core.err" || fail "rev_emit core"
for f in "$ART/revformer.net.json" "$ART/revformer_core.net.json"; do
  need_file "$f"
  assert_has "$f" '"garbage_bits_max": 0'
  assert_has "$f" '"landauer_floor_joules": 0.0'
  if grep -Eq '"garbage_bits_max": [1-9]' "$f"; then fail "nonzero garbage in $f"; fi
  if grep -Eq '"landauer_floor_joules": [1-9]' "$f"; then fail "nonzero landauer in $f"; fi
done
gates_main="$(grep -m1 '"gates"' "$ART/revformer.net.json" | tr -cd 0-9)"
gates_core="$(grep -m1 '"gates"' "$ART/revformer_core.net.json" | tr -cd 0-9)"
[ "$gates_main" = "278514" ] || fail "unexpected main gate count $gates_main"
[ "$gates_core" = "3981" ] || fail "unexpected core gate count $gates_core"
echo "PASS rev_emit main_gates=$gates_main core_gates=$gates_core garbage=0"

echo "== revformer: therm budgets"
"$COYOTE" therm src/revformer.cy > "$ART/logs/therm_main.log" 2>&1 || fail "therm main"
"$COYOTE" therm src/revformer_core.cy > "$ART/logs/therm_core.log" 2>&1 || fail "therm core"
assert_line "$ART/logs/therm_main.log" "✓ pass — every declared thermodynamic bound holds"
assert_line "$ART/logs/therm_core.log" "✓ pass — every declared thermodynamic bound holds"
assert_has "$ART/logs/therm_main.log" "gates $gates_main  garbage 0 bits  Landauer 0.000e0 J"
assert_has "$ART/logs/therm_core.log" "gates $gates_core  garbage 0 bits  Landauer 0.000e0 J"

echo "== revformer: xlate (core) + digest-tamper negative"
"$COYOTE" xlate src/revformer_core.cy > "$ART/logs/xlate_core.log" 2>&1 || fail "xlate core"
assert_has "$ART/logs/xlate_core.log" "✓ pass — artifact refines source on every checked case"
"$COYOTE" xlate src/revformer_core.cy --netlist "$ART/revformer_core.net.json" > "$ART/logs/xlate_core_netlist.log" 2>&1 || fail "xlate netlist"
assert_has "$ART/logs/xlate_core_netlist.log" "✓ pass — artifact refines source on every checked case"
cp "$ART/revformer_core.net.json" "$ART/logs/core_bad.net.json"
sed -i '' 's/"netlist_sha256": "\([0-9a-f]\)/"netlist_sha256": "f/' "$ART/logs/core_bad.net.json"
cmp -s "$ART/revformer_core.net.json" "$ART/logs/core_bad.net.json" && fail "netlist tamper was a no-op"
set +e
"$COYOTE" xlate src/revformer_core.cy --netlist "$ART/logs/core_bad.net.json" > "$ART/logs/neg_xlate.log" 2>&1
rc=$?
set -e
[ "$rc" -ne 0 ] || fail "tampered netlist passed xlate"
assert_has "$ART/logs/neg_xlate.log" "artifact digest does not match"
echo "PASS xlate + tampered netlist rejected (rc=$rc)"

echo "== revformer: all-input proof on core (under 15 s) + C11 re-check"
start=$SECONDS
"$COYOTE" prove src/revformer_core.cy --fn core -o "$ART/proofs/core.proof.json" > "$ART/logs/prove_core.log" 2>&1 || fail "prove core"
elapsed=$((SECONDS - start))
[ "$elapsed" -le 15 ] || fail "prove core took ${elapsed}s (> 15s)"
assert_has "$ART/logs/prove_core.log" "✓ pass — machine-checked for all inputs"
assert_has "$ART/logs/prove_core.log" "theorem equiv_forward"
assert_has "$ART/logs/prove_core.log" "theorem reversing_restores_every_wire"
need_file "$ART/proofs/core.proof.json"
"$C11" "$ART/proofs/core.proof.json" > "$ART/logs/verify_proof_c11.log" 2>&1 || fail "C11 verify failed"
assert_has "$ART/logs/verify_proof_c11.log" "PASS verify_proof"
"$COYOTE" prove src/revformer_core.cy --fn core --check "$ART/proofs/core.proof.json" > "$ART/logs/prove_core_check.log" 2>&1 || fail "prove --check failed"
assert_has "$ART/logs/prove_core_check.log" "✓ pass — machine-checked for all inputs"
# tampered proof: out-of-range literal must be rejected (valid JSON, invalid proof)
cp "$ART/proofs/core.proof.json" "$ART/logs/core_bad.proof.json"
sed -i '' 's/"proof":\[\[3587,/"proof":[[999999,/' "$ART/logs/core_bad.proof.json"
cmp -s "$ART/proofs/core.proof.json" "$ART/logs/core_bad.proof.json" && fail "proof tamper was a no-op"
set +e
"$C11" "$ART/logs/core_bad.proof.json" > "$ART/logs/neg_proof.log" 2>&1
rc=$?
set -e
[ "$rc" -ne 0 ] || fail "tampered proof passed C11 checker"
assert_has "$ART/logs/neg_proof.log" "FAIL verify_proof"
echo "PASS prove ${elapsed}s + C11 PASS + tampered proof rejected (rc=$rc)"

echo "== revformer: certify main + core + claim-tamper negative"
"$COYOTE" certify src/revformer.cy -o "$ART/certs/revformer.cert.json" > "$ART/logs/cert_main.log" 2>&1 || fail "certify main"
assert_has "$ART/logs/cert_main.log" "✓ certified"
assert_has "$ART/logs/cert_main.log" "reversible: held"
assert_has "$ART/logs/cert_main.log" "gate_reversible: held"
assert_has "$ART/logs/cert_main.log" "thermodynamic_budget: held"
"$COYOTE" certify --check "$ART/certs/revformer.cert.json" > "$ART/logs/cert_main_check.log" 2>&1 || fail "certify --check main failed"
assert_has "$ART/logs/cert_main_check.log" "✓ certificate verified — all claims hold"
"$COYOTE" certify src/revformer_core.cy -o "$ART/certs/revformer_core.cert.json" > "$ART/logs/cert_core.log" 2>&1 || fail "certify core"
assert_has "$ART/logs/cert_core.log" "✓ certified"
assert_has "$ART/logs/cert_core.log" "gate_proof: held"
assert_has "$ART/logs/cert_core.log" "translation_validation: held"
"$COYOTE" certify --check "$ART/certs/revformer_core.cert.json" > "$ART/logs/cert_core_check.log" 2>&1 || fail "certify --check core failed"
assert_has "$ART/logs/cert_core_check.log" "✓ certificate verified — all claims hold"
cp "$ART/certs/revformer.cert.json" "$ART/logs/bad.cert.json"
sed -i '' 's/"held": true/"held": false/' "$ART/logs/bad.cert.json"
cmp -s "$ART/certs/revformer.cert.json" "$ART/logs/bad.cert.json" && fail "cert tamper was a no-op"
set +e
"$COYOTE" certify --check "$ART/logs/bad.cert.json" > "$ART/logs/neg_cert.log" 2>&1
rc=$?
set -e
[ "$rc" -ne 0 ] || fail "tampered certificate passed certify --check"
assert_has "$ART/logs/neg_cert.log" "certificate claims broken"
echo "PASS certify main+core + tampered certificate rejected (rc=$rc)"

echo "== revformer: revtrain chain"
"$COYOTE" revtrain src/revformer.cy --steps 8 > "$ART/logs/revtrain_main.log" 2>&1 || fail "revtrain main"
assert_has "$ART/logs/revtrain_main.log" "✓ [host] block ↔ block_inv"
assert_has "$ART/logs/revtrain_main.log" "recovered bit-exact"
assert_has "$ART/logs/revtrain_main.log" "✓ pass — the training run is a bijection; the inverse recovers the initial model"
assert_has "$ART/logs/revtrain_main.log" "gates $gates_main  garbage 0 bits"

echo "== revformer: adiabatic energy-recovery model"
"$COYOTE" adiabatic src/revformer.cy --json > "$ART/adiabatic.json" 2> "$ART/logs/adi_main.err" || fail "adiabatic main"
"$COYOTE" adiabatic src/revformer_core.cy --json > "$ART/adiabatic_core.json" 2> "$ART/logs/adi_core.err" || fail "adiabatic core"
assert_has "$ART/adiabatic.json" "\"recovery\":"
assert_has "$ART/adiabatic_core.json" "\"recovery\":"
rec1="$(grep -m1 '"recovery"' "$ART/adiabatic.json" | tr -cd '0-9.')"
[ -n "$rec1" ] || fail "missing recovery factor"
awk -v r="$rec1" 'BEGIN { exit !(r > 1.0) }' || fail "adiabatic recovery not above 1: $rec1"
echo "PASS adiabatic main_recovery_1us=$rec1"

echo "== revformer: encrypted reversible evaluation (core)"
"$COYOTE" enc_rev src/revformer_core.cy > "$ART/logs/enc_rev_core.log" 2>&1 || fail "enc_rev core"
assert_has "$ART/logs/enc_rev_core.log" "✓ pass — encrypted forward and backward evaluation hold"
assert_has "$ART/logs/enc_rev_core.log" "faithful=true inverse_labels=true"
assert_has "$ART/logs/enc_rev_core.log" "collisions=0"

echo "== revformer: deterministic rerun"
files=(artifacts/model_q.txt artifacts/vocab.txt artifacts/reversible.json artifacts/ungenerate.json artifacts/expected_forward.txt src/revformer.cy src/revformer_core.cy)
shasum -a 256 "${files[@]}" > "$ART/logs/determinism_before.sha"
"$BIN" train data/corpus.txt "$ART" > "$ART/logs/train_rerun.log" 2>&1 || fail "rerun train failed"
shasum -a 256 "${files[@]}" > "$ART/logs/determinism_after.sha"
diff -u "$ART/logs/determinism_before.sha" "$ART/logs/determinism_after.sha" || fail "nondeterministic train/emit"
echo "PASS deterministic rerun (7 files byte-identical)"

echo "== revformer: SHA256SUMS"
( cd "$ROOT" && { find artifacts -type f ! -name SHA256SUMS ! -path 'artifacts/logs/sha256_check.log'; echo src/revformer.cy; echo src/revformer_core.cy; echo tools/revformer.rs; echo data/corpus.txt; } | LC_ALL=C sort | xargs shasum -a 256 > artifacts/SHA256SUMS )
( cd "$ROOT" && shasum -a 256 -c artifacts/SHA256SUMS > "$ART/logs/sha256_check.log" 2>&1 ) || fail "SHA256SUMS check failed"
assert_has "$ART/logs/sha256_check.log" "artifacts/metrics.json: OK"
assert_has "$ART/logs/sha256_check.log" "src/revformer.cy: OK"
echo "PASS SHA256SUMS ($(wc -l < artifacts/SHA256SUMS | tr -d ' ') entries)"
echo "ALL REVFORMER PROOFS PASSED"
