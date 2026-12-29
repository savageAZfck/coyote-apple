#!/usr/bin/env bash
# prove_sealed.sh — fail-closed proof harness for sealed-inference (protocol v2).
#
# Runs the Coyote reversible kernel gates (24-bit, 8-hidden-unit threshold
# model), the all-input proof with the independent C11 checker, local
# garbling self-tests (wrong-key probes, inverse-in-ciphertext, tamper),
# two fresh-label two-process network sessions, the session-type monitor,
# a malformed-frame probe sequence against a live server, a 3-session batch,
# and negative controls (tampered tables, tampered OT, replayed cert,
# tampered cert, bad trace, wrong pubkey). Every check exits non-zero on
# failure. Timing-dependent files are only compared through canonical JSON
# with timing fields removed.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
B="$ROOT/build"
ART="$ROOT/artifacts"
MODEL_SHA="$(shasum -a 256 src/model.cy | awk '{print $1}')"
mkdir -p "$B" "$ART/logs" "$ART/certs" "$ART/runs/run1" "$ART/runs/run2" \
         "$ART/runs/tamper_table" "$ART/runs/tamper_ot" "$ART/runs/probes" "$ART/runs/batch"

fail() { echo "FAIL: $*" >&2; exit 1; }
assert_has() { local f="$1" txt="$2"; [ -s "$f" ] || fail "missing file $f"; grep -Fq -- "$txt" "$f" || fail "missing '$txt' in $f"; }
assert_not_has() { local f="$1" txt="$2"; [ -s "$f" ] || fail "missing file $f"; if grep -Fq -- "$txt" "$f"; then fail "unexpected '$txt' in $f"; fi; }
assert_eq() { [ "$1" = "$2" ] || fail "expected '$2', got '$1' ($3)"; }
expect_fail() {
  local desc="$1"; shift
  if "$@" > /dev/null 2>&1; then fail "expected failure: $desc"; fi
  echo "PASS negative: $desc"
}

echo "== coyote toolchain: $COYOTE"
[ -x "$COYOTE" ] || fail "coyote-apple binary not executable: $COYOTE"
[ -x "$B/sealed-server" ] && [ -x "$B/sealed-client" ] && [ -x "$B/sealed-selftest" ] || fail "protocol binaries missing (run make build)"
assert_eq "$("$B/gen_model" --check | sed -n 's/^gen_model: OK \([0-9]*\) bytes bits=24 hidden=8 threshold=32 bias=6$/\1/p')" "4404" "generated model.cy matches src/model_params.txt"

echo "== kernel gates: check / run / revcheck / rev_emit / therm / xlate / flow"
"$COYOTE" check src/model.cy > "$ART/logs/check_model.out" 2>&1 || fail "check src/model.cy"
assert_has "$ART/logs/check_model.out" "✓ src/model.cy — checked"
"$COYOTE" run src/model.cy --cpu > "$ART/logs/run_model.out" 2>&1 || fail "run src/model.cy"
assert_has "$ART/logs/run_model.out" "score = 7"
assert_has "$ART/logs/run_model.out" "roundtrip = 1"
"$COYOTE" revcheck src/model.cy > "$ART/logs/revcheck_model.out" 2>&1 || fail "revcheck src/model.cy"
assert_has "$ART/logs/revcheck_model.out" "✓ pass — inv∘f = id on every rev pair"
assert_has "$ART/logs/revcheck_model.out" "max|Δ| 0.000000"
"$COYOTE" rev_emit src/model.cy --json > "$ART/model.net.json" 2> "$ART/logs/rev_emit.err" || fail "rev_emit src/model.cy"
assert_eq "$(jq -r '.functions[0].gates' "$ART/model.net.json")" "132164" "gate count"
assert_eq "$(jq -r '.functions[0].wires' "$ART/model.net.json")" "33408" "wire count"
assert_eq "$(jq -r '.functions[0].erasure.garbage_bits_max' "$ART/model.net.json")" "0" "garbage bits"
assert_eq "$(jq -r '.functions[0].erasure.landauer_floor_joules' "$ART/model.net.json")" "0.0" "landauer floor"
assert_eq "$(jq -r '.functions[0].gate_counts.toffoli' "$ART/model.net.json")" "56604" "toffoli count"
assert_eq "$(jq -r '.functions[0].gate_counts.cnot' "$ART/model.net.json")" "73410" "cnot count"
assert_eq "$(jq -r '.functions[0].gate_counts.not' "$ART/model.net.json")" "2150" "not count"
assert_eq "$(jq -r '.functions[0].inputs | length' "$ART/model.net.json")" "41" "input fields"
"$COYOTE" therm src/model.cy > "$ART/logs/therm_model.out" 2>&1 || fail "therm"
assert_has "$ART/logs/therm_model.out" "✓ pass — every declared thermodynamic bound holds"
"$COYOTE" xlate src/model.cy --fn model_step > "$ART/logs/xlate_model.out" 2>&1 || fail "xlate"
assert_has "$ART/logs/xlate_model.out" "✓ pass — artifact refines source on every checked case"
assert_has "$ART/logs/xlate_model.out" "360 cases"
assert_has "$ART/logs/xlate_model.out" "14760 leaves"
assert_has "$ART/logs/xlate_model.out" "132164 gates"
"$COYOTE" flow src/policy.cy > "$ART/logs/flow_policy.out" 2>&1 || fail "flow src/policy.cy"
assert_has "$ART/logs/flow_policy.out" "✓ pass — internals are noninterfering with the observable boundary"
assert_has "$ART/logs/flow_policy.out" "no secret crosses the observable boundary"
assert_has "$ART/logs/flow_policy.out" "releases: release"
"$COYOTE" certify src/model.cy -o "$ART/certs/model.cert.json" > "$ART/logs/certify_model.out" 2>&1 || fail "certify model"
assert_has "$ART/logs/certify_model.out" "✓ certified"
assert_has "$ART/logs/certify_model.out" "encrypted_reversible: held"
assert_has "$ART/logs/certify_model.out" "translation_validation: held"
assert_has "$ART/logs/certify_model.out" "thermodynamic_budget: held"
"$COYOTE" certify src/policy.cy -o "$ART/certs/policy.cert.json" > "$ART/logs/certify_policy.out" 2>&1 || fail "certify policy"
assert_has "$ART/logs/certify_policy.out" "✓ certified"
assert_has "$ART/logs/certify_policy.out" "noninterference: held"

echo "== all-input proof (prove + independent C11 checker)"
"$COYOTE" prove src/model.cy --fn model_step -o "$ART/model.proof.json" > "$ART/logs/prove_model.out" 2>&1 || fail "prove"
assert_has "$ART/logs/prove_model.out" "theorem equiv_forward"
assert_has "$ART/logs/prove_model.out" "theorem reversing_restores_every_wire"
assert_has "$ART/logs/prove_model.out" "all 2^2624 inputs"
assert_has "$ART/logs/prove_model.out" "✓ pass — machine-checked for all inputs"
tools/verify_proof_c11 "$ART/model.proof.json" > "$ART/logs/verify_proof_c11.out" 2>&1 || fail "C11 checker"
assert_has "$ART/logs/verify_proof_c11.out" "PASS verify_proof"
assert_has "$ART/logs/verify_proof_c11.out" "gates: 132164 valid involutions over 33408 wires"
"$COYOTE" prove src/model.cy --fn model_step --check "$ART/model.proof.json" > "$ART/logs/prove_recheck.out" 2>&1 || fail "prove --check"
assert_has "$ART/logs/prove_recheck.out" "solver: skipped"

echo "== adiabatic energy model and enc_rev cross-check"
"$COYOTE" adiabatic src/model.cy --json > "$ART/model.adiabatic.json" 2> "$ART/logs/adiabatic.err" || fail "adiabatic"
assert_eq "$(jq -r '.verdict' "$ART/model.adiabatic.json")" "pass" "adiabatic verdict"
assert_eq "$(jq -r '.functions[0].gates' "$ART/model.adiabatic.json")" "132164" "adiabatic gates"
assert_eq "$(jq -r '.functions[0].switching_nodes' "$ART/model.adiabatic.json")" "27331" "switching nodes"
assert_eq "$(jq -r '.functions[0].landauer_floor_j' "$ART/model.adiabatic.json")" "1.219304732492934E-17" "adiabatic landauer"
jq -e '.functions[0].by_period[0].period_s == 1e-6 and .functions[0].by_period[0].recovery > 8' "$ART/model.adiabatic.json" > /dev/null \
  || fail "adiabatic recovery at 1 us"
"$COYOTE" enc_rev src/model.cy --json > "$ART/model.enc_rev.json" 2> "$ART/logs/enc_rev.err" || fail "enc_rev"
assert_eq "$(jq -r '.claim.functions[0].faithful' "$ART/model.enc_rev.json")" "true" "enc_rev faithful"
assert_eq "$(jq -r '.claim.functions[0].inverse_labels' "$ART/model.enc_rev.json")" "true" "enc_rev inverse_labels"
assert_eq "$(jq -r '.claim.functions[0].table_entries' "$ART/model.enc_rev.json")" "1501544" "enc_rev table entries"
assert_eq "$(jq -r '.claim.functions[0].held' "$ART/model.enc_rev.json")" "true" "enc_rev held"
assert_eq "$(jq -r '.claim.functions[0].label_bits' "$ART/model.enc_rev.json")" "128" "enc_rev label bits"
assert_eq "$(jq -r '.claim.functions[0].wrong_key_probe.checked' "$ART/model.enc_rev.json")" "1501544" "enc_rev probes"
assert_eq "$(jq -r '.claim.functions[0].wrong_key_probe.valid_label_collisions' "$ART/model.enc_rev.json")" "0" "enc_rev collisions"

echo "== local garbling self-test: params, OT, wrong-key probes, tamper"
PARAMS="$("$B/sealed-selftest" params)" || fail "selftest params"
assert_eq "$(echo "$PARAMS" | jq -r '.protocol')" "sealed-inference-v2" "protocol name"
assert_eq "$(echo "$PARAMS" | jq -r '.protocol_version')" "2" "protocol version"
assert_eq "$(echo "$PARAMS" | jq -r '.bits')" "24" "model bits"
assert_eq "$(echo "$PARAMS" | jq -r '.hidden')" "8" "hidden units"
assert_eq "$(echo "$PARAMS" | jq -r '.threshold')" "32" "threshold"
assert_eq "$(echo "$PARAMS" | jq -r '.bias')" "6" "bias"
assert_eq "$(echo "$PARAMS" | jq -r '.private_wires')" "24" "private wires"
OT_JSON="$("$B/sealed-selftest" ot --pairs 64)" || fail "OT selftest"
assert_eq "$(echo "$OT_JSON" | jq -r '.protocol_version')" "2" "ot protocol version"
assert_eq "$(echo "$OT_JSON" | jq -r '.ot_pairs')" "64" "ot pairs"
assert_eq "$(echo "$OT_JSON" | jq -r '.all_chosen_recovered')" "true" "ot chosen recovered"
assert_eq "$(echo "$OT_JSON" | jq -r '.wrong_choice_rejected')" "64" "ot wrong choice rejected"
echo "PASS OT: 64/64 chosen labels recovered, 64/64 wrong-choice extractions rejected"
"$B/sealed-selftest" garble --netlist "$ART/model.net.json" --input 173 --out "$ART/selftest.json" > "$ART/selftest.out" || fail "garble selftest"
assert_eq "$(jq -r '.protocol_version' "$ART/selftest.json")" "2" "selftest protocol version"
assert_eq "$(jq -r '.faithful' "$ART/selftest.json")" "true" "selftest faithful"
assert_eq "$(jq -r '.inverse_labels' "$ART/selftest.json")" "true" "selftest inverse_labels"
assert_eq "$(jq -r '.score' "$ART/selftest.json")" "17" "selftest score"
assert_eq "$(jq -r '.reference_score' "$ART/selftest.json")" "17" "selftest reference"
assert_eq "$(jq -r '.wrong_key_collisions' "$ART/selftest.json")" "0" "wrong-key collisions"
assert_eq "$(jq -r '.wrong_key_probes' "$ART/selftest.json")" "1501544" "wrong-key probes"
assert_eq "$(jq -r '.table_rows' "$ART/selftest.json")" "1501544" "table rows"
assert_eq "$(jq -r '.table_entries_forward' "$ART/selftest.json")" "750772" "forward rows"
assert_eq "$(jq -r '.table_entries_backward' "$ART/selftest.json")" "750772" "backward rows"
assert_eq "$(jq -r '.table_bytes' "$ART/selftest.json")" "24024704" "table bytes"
assert_eq "$(jq -r '.tamper_table_detected' "$ART/selftest.json")" "true" "table tamper"
assert_eq "$(jq -r '.tamper_decode_detected' "$ART/selftest.json")" "true" "decode tamper"
assert_eq "$(jq -r '.backward_checked_wires' "$ART/selftest.json")" "33408" "backward checked wires"
assert_eq "$(jq -r '.private_bits' "$ART/selftest.json")" "24" "selftest private bits"
assert_eq "$(jq -r '.gates' "$ART/selftest.json")" "132164" "selftest gates"
assert_eq "$(jq -r '.wires' "$ART/selftest.json")" "33408" "selftest wires"
echo "PASS garbling: 1501544 rows, 0 wrong-key collisions, faithful + inverse_labels + tamper detected"
# deterministic seeded garble: same seed -> same labels/tables (all timing fields excluded)
SEED=00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff
"$B/sealed-selftest" garble --netlist "$ART/model.net.json" --input 173 --seed "$SEED" --out "$ART/selftest_seed_a.json" > /dev/null
"$B/sealed-selftest" garble --netlist "$ART/model.net.json" --input 173 --seed "$SEED" --out "$ART/selftest_seed_b.json" > /dev/null
jq 'del(.garbling_ms,.evaluation_ms,.total_ms,.wrong_key_probe_ms)' "$ART/selftest_seed_a.json" > "$ART/selftest_seed_a.canon"
jq 'del(.garbling_ms,.evaluation_ms,.total_ms,.wrong_key_probe_ms)' "$ART/selftest_seed_b.json" > "$ART/selftest_seed_b.canon"
cmp -s "$ART/selftest_seed_a.canon" "$ART/selftest_seed_b.canon" || fail "seeded garble not deterministic"
echo "PASS deterministic seeded garble"

echo "== server keygen + two fresh-label network sessions"
"$B/sealed-server" keygen --key "$ART/server.key" --pubkey "$ART/server.pub" > "$ART/logs/keygen.out" 2>&1 || fail "keygen"
chmod 600 "$ART/server.key"
PUBSZ="$(wc -c < "$ART/server.pub")"; PUBSZ="${PUBSZ// /}"; assert_eq "$PUBSZ" "65" "pubkey file bytes (64 hex + newline)"
PORT_BASE=$(( 23000 + ($$ % 4000) ))

run_session() {
  local port="$1" input="$2" out="$3"
  mkdir -p "$out"
  rm -f "$out/report.json" "$out/client.err" "$out/client.out" "$out/server.json" "$out/cert.json" "$out/trace.jsonl"
  "$B/sealed-server" serve --listen "127.0.0.1:$port" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
      --key "$ART/server.key" --outdir "$out" > "$out/server.out" 2> "$out/server.err" &
  local spid=$!
  local rc=0
  "$B/sealed-client" run --host 127.0.0.1 --port "$port" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
      --pubkey "$ART/server.pub" --input "$input" --outdir "$out" > "$out/client.out" 2> "$out/client.err" || rc=$?
  wait "$spid" || true
  return "$rc"
}
run_session "$PORT_BASE" 173 "$ART/runs/run1" || fail "network run1 failed: $(cat "$ART/runs/run1/client.err" 2>/dev/null)"
run_session "$((PORT_BASE + 1))" 16777215 "$ART/runs/run2" || fail "network run2 failed: $(cat "$ART/runs/run2/client.err" 2>/dev/null)"
assert_has "$ART/runs/run1/client.out" "sealed-client score=17 reference=17 decision=0 backward_labels_identical=true ot_rounds=24 table_rows=1501544 table_bytes=24561400 cert_verified=true"
assert_has "$ART/runs/run2/client.out" "sealed-client score=51 reference=51 decision=1 backward_labels_identical=true ot_rounds=24 table_rows=1501544 table_bytes=24561400 cert_verified=true"
NETLIST_SHA="$(jq -r '.functions[0].netlist_sha256' "$ART/model.net.json")"
for r in run1 run2; do
  assert_eq "$(jq -r '.protocol' "$ART/runs/$r/report.json")" "sealed-inference-v2" "$r protocol"
  assert_eq "$(jq -r '.protocol_version' "$ART/runs/$r/report.json")" "2" "$r protocol version"
  assert_eq "$(jq -r '.matches_reference' "$ART/runs/$r/report.json")" "true" "$r matches_reference"
  assert_eq "$(jq -r '.backward_labels_identical' "$ART/runs/$r/report.json")" "true" "$r backward labels"
  assert_eq "$(jq -r '.cert_verified' "$ART/runs/$r/report.json")" "true" "$r cert"
  assert_eq "$(jq -r '.table_sha256' "$ART/runs/$r/report.json")" "$(jq -r '.table_blob_sha256' "$ART/runs/$r/report.json")" "$r table hash self-consistency"
  assert_eq "$(jq -r '.initial_label_digest' "$ART/runs/$r/report.json")" "$(jq -r '.recovered_label_digest' "$ART/runs/$r/report.json")" "$r initial label digest recovered"
  assert_eq "$(jq -r '.table_rows' "$ART/runs/$r/report.json")" "1501544" "$r table rows"
  assert_eq "$(jq -r '.gates' "$ART/runs/$r/report.json")" "132164" "$r gates"
  assert_eq "$(jq -r '.wires' "$ART/runs/$r/report.json")" "33408" "$r wires"
  assert_eq "$(jq -r '.private_wires' "$ART/runs/$r/report.json")" "24" "$r private wires"
  assert_eq "$(jq -r '.ot_rounds' "$ART/runs/$r/report.json")" "24" "$r ot rounds"
  assert_eq "$(jq -r '.threshold' "$ART/runs/$r/report.json")" "32" "$r threshold"
  assert_eq "$(jq -r '.backward_checked_wires' "$ART/runs/$r/report.json")" "33408" "$r backward checked wires"
  assert_eq "$(jq -r '.model_sha256' "$ART/runs/$r/report.json")" "$MODEL_SHA" "$r model commitment"
  assert_eq "$(jq -r '.netlist_sha256' "$ART/runs/$r/report.json")" "$NETLIST_SHA" "$r netlist commitment"
  # server must never log the input or the score
  assert_not_has "$ART/runs/$r/server.err" "score="
  assert_not_has "$ART/runs/$r/server.err" "input"
  assert_not_has "$ART/runs/$r/server.json" "\"input\""
  assert_not_has "$ART/runs/$r/server.json" "\"decoded_score\""
done
assert_eq "$(jq -r '.decoded_score' "$ART/runs/run1/report.json")" "17" "run1 score"
assert_eq "$(jq -r '.decision' "$ART/runs/run1/report.json")" "0" "run1 decision"
assert_eq "$(jq -r '.decoded_score' "$ART/runs/run2/report.json")" "51" "run2 score"
assert_eq "$(jq -r '.decision' "$ART/runs/run2/report.json")" "1" "run2 decision"
# fresh randomness: both sessions use different tables, nonces, transcripts, labels
T1="$(jq -r '.table_sha256' "$ART/runs/run1/report.json")"
T2="$(jq -r '.table_sha256' "$ART/runs/run2/report.json")"
[ "$T1" != "$T2" ] || fail "run1 and run2 used the same tables"
N1="$(jq -r '.client_nonce' "$ART/runs/run1/report.json")"
N2="$(jq -r '.client_nonce' "$ART/runs/run2/report.json")"
[ "$N1" != "$N2" ] || fail "run1 and run2 used the same client nonce"
S1="$(jq -r '.server_nonce' "$ART/runs/run1/report.json")"
S2="$(jq -r '.server_nonce' "$ART/runs/run2/report.json")"
[ "$S1" != "$S2" ] || fail "run1 and run2 used the same server nonce"
X1="$(jq -r '.transcript_sha256' "$ART/runs/run1/report.json")"
X2="$(jq -r '.transcript_sha256' "$ART/runs/run2/report.json")"
[ "$X1" != "$X2" ] || fail "run1 and run2 transcripts identical"
echo "PASS fresh labels: run1 table_sha256=$T1 run2 table_sha256=$T2"

echo "== offline certificate verification + replay/tamper negatives"
assert_eq "$(jq -r '.body' "$ART/runs/run1/cert.json" | cut -d'|' -f1)" "sealed-inference-v2" "cert body protocol"
"$B/sealed-client" verify-cert --cert "$ART/runs/run1/cert.json" --pubkey "$ART/server.pub" --expect-nonce "$N1" > "$ART/logs/verify_cert.out" 2>&1 || fail "verify-cert run1"
assert_has "$ART/logs/verify_cert.out" "cert_ok"
expect_fail "replayed run1 cert against run2 nonce" "$B/sealed-client" verify-cert --cert "$ART/runs/run1/cert.json" --pubkey "$ART/server.pub" --expect-nonce "$N2"
expect_fail "run2 cert against run1 nonce" "$B/sealed-client" verify-cert --cert "$ART/runs/run2/cert.json" --pubkey "$ART/server.pub" --expect-nonce "$N1"
# one-byte certificate signature forgery: flip the first hex digit of the signature
perl -0pe 's/("signature":")([0-9a-f])/$1 . ($2 eq "0" ? "1" : "0")/e' "$ART/runs/run1/cert.json" > "$ART/runs/bad_cert.json"
cmp -s "$ART/runs/bad_cert.json" "$ART/runs/run1/cert.json" && fail "failed to build tampered cert"
expect_fail "tampered certificate signature" "$B/sealed-client" verify-cert --cert "$ART/runs/bad_cert.json" --pubkey "$ART/server.pub" --expect-nonce "$N1"
# protocol-version body tamper: v2 -> v1
perl -0pe 's/sealed-inference-v2/sealed-inference-v1/' "$ART/runs/run1/cert.json" > "$ART/runs/bad_cert_body.json"
cmp -s "$ART/runs/bad_cert_body.json" "$ART/runs/run1/cert.json" && fail "failed to build tampered cert body"
expect_fail "tampered certificate body" "$B/sealed-client" verify-cert --cert "$ART/runs/bad_cert_body.json" --pubkey "$ART/server.pub" --expect-nonce "$N1"
expect_fail "cert verified with wrong nonce" "$B/sealed-client" verify-cert --cert "$ART/runs/run1/cert.json" --pubkey "$ART/server.pub" --expect-nonce "deadbeefdeadbeefdeadbeefdeadbeef"
# wrong trust anchor: flip the first hex digit of the public key
perl -0pe 's/\A([0-9a-f])/$1 eq "0" ? "1" : "0"/e' "$ART/server.pub" > "$ART/runs/bad_pub.pub"
cmp -s "$ART/runs/bad_pub.pub" "$ART/server.pub" && fail "failed to build tampered pubkey"
expect_fail "cert verified with wrong public key" "$B/sealed-client" verify-cert --cert "$ART/runs/run1/cert.json" --pubkey "$ART/runs/bad_pub.pub" --expect-nonce "$N1"

echo "== session-type monitor"
assert_eq "$(wc -l < "$ART/runs/run1/trace.jsonl" | tr -d ' ')" "6" "run1 trace lines"
assert_eq "$(wc -l < "$ART/runs/run2/trace.jsonl" | tr -d ' ')" "6" "run2 trace lines"
"$COYOTE" sessions src/inference.mps --trace "$ART/runs/run1/trace.jsonl" > "$ART/logs/sessions_run1.out" 2>&1 || fail "sessions run1"
assert_has "$ART/logs/sessions_run1.out" "trace 6 messages · must complete"
assert_has "$ART/logs/sessions_run1.out" "✓ pass — well-formed, projectable, and (if traced) conforming"
"$COYOTE" sessions src/inference.mps --trace "$ART/runs/run2/trace.jsonl" > "$ART/logs/sessions_run2.out" 2>&1 || fail "sessions run2"
assert_has "$ART/logs/sessions_run2.out" "trace 6 messages · must complete"
head -1 "$ART/runs/run1/trace.jsonl" > "$ART/bad_trace.jsonl"
sed -n 2p "$ART/runs/run1/trace.jsonl" >> "$ART/bad_trace.jsonl"
expect_fail "bad trace order" "$COYOTE" sessions src/inference.mps --trace "$ART/bad_trace.jsonl"
head -5 "$ART/runs/run1/trace.jsonl" > "$ART/runs/missing_cert_trace.jsonl"
expect_fail "trace missing cert message" "$COYOTE" sessions src/inference.mps --trace "$ART/runs/missing_cert_trace.jsonl"

echo "== malformed-frame probes against a live server, then a valid session"
probe_dir="$ART/runs/probes"
rm -f "$ART/logs/probes.out" "$probe_dir/report.json" "$probe_dir/client.err" "$probe_dir/client.out" "$probe_dir/server.json" "$probe_dir/cert.json" "$probe_dir/trace.jsonl" "$probe_dir/server.err" "$probe_dir/server.out"
"$B/sealed-server" serve --listen "127.0.0.1:$((PORT_BASE + 2))" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
    --key "$ART/server.key" --outdir "$probe_dir" --max-sessions 1 --idle-ms 20000 > "$probe_dir/server.out" 2> "$probe_dir/server.err" &
PROBE_PID=$!
for m in magic version tag len trunc; do
  "$B/sealed-client" probe --host 127.0.0.1 --port "$((PORT_BASE + 2))" --mode "$m" >> "$ART/logs/probes.out" 2>&1 || fail "probe $m client error"
done
"$B/sealed-client" run --host 127.0.0.1 --port "$((PORT_BASE + 2))" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
    --pubkey "$ART/server.pub" --input 173 --outdir "$probe_dir" > "$probe_dir/client.out" 2> "$probe_dir/client.err" || fail "valid session after probes failed"
wait "$PROBE_PID" || fail "probe server did not exit cleanly"
for m in magic version tag len trunc; do assert_has "$ART/logs/probes.out" "sealed-client probe sent mode=$m"; done
assert_eq "$(jq -r '.matches_reference' "$probe_dir/report.json")" "true" "post-probe session matches reference"
assert_eq "$(jq -r '.cert_verified' "$probe_dir/report.json")" "true" "post-probe session cert"
assert_eq "$(grep -c "session error:" "$probe_dir/server.err")" "5" "five rejected malformed sessions"
assert_has "$probe_dir/server.err" "bad frame magic"
assert_has "$probe_dir/server.err" "protocol version mismatch"
assert_has "$probe_dir/server.err" "bad message tag"
assert_has "$probe_dir/server.err" "message too large"
assert_has "$probe_dir/server.err" "failed to fill whole buffer"
assert_has "$probe_dir/server.err" "sessions_ok=1 sessions_error=5"
echo "PASS malformed frames: 5 rejected, server stayed up and served session 1"

echo "== 3-session batch with fresh tables per session"
batch_dir="$ART/runs/batch"
rm -f "$batch_dir/report.json" "$batch_dir/client.err" "$batch_dir/client.out" "$batch_dir/server.json" "$batch_dir/cert.json" "$batch_dir/server.err" "$batch_dir/server.out" "$batch_dir/batch_report.json" "$batch_dir/server_summary.json"
"$B/sealed-server" serve --listen "127.0.0.1:$((PORT_BASE + 3))" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
    --key "$ART/server.key" --outdir "$batch_dir" --max-sessions 3 > "$batch_dir/server.out" 2> "$batch_dir/server.err" &
BATCH_PID=$!
"$B/sealed-client" run-batch --host 127.0.0.1 --port "$((PORT_BASE + 3))" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
    --pubkey "$ART/server.pub" --outdir "$batch_dir" --count 3 --input-seed 00112233445566778899aabbccddeeff > "$batch_dir/client.out" 2> "$batch_dir/client.err" || fail "batch run failed"
wait "$BATCH_PID" || fail "batch server did not exit cleanly"
assert_has "$batch_dir/client.out" "sealed-client batch count=3 all_match=true all_cert_verified=true unique_tables=3"
assert_eq "$(jq -r '.count' "$batch_dir/batch_report.json")" "3" "batch count"
assert_eq "$(jq -r '.all_matches_reference' "$batch_dir/batch_report.json")" "true" "batch all match"
assert_eq "$(jq -r '.all_cert_verified' "$batch_dir/batch_report.json")" "true" "batch all certs"
assert_eq "$(jq -r '.all_backward_labels_identical' "$batch_dir/batch_report.json")" "true" "batch backward labels"
assert_eq "$(jq -r '.unique_tables' "$batch_dir/batch_report.json")" "3" "batch unique tables"
assert_eq "$(jq -r '.unique_client_nonces' "$batch_dir/batch_report.json")" "3" "batch unique client nonces"
assert_eq "$(jq -r '.unique_transcripts' "$batch_dir/batch_report.json")" "3" "batch unique transcripts"
assert_eq "$(jq -r '.results | length' "$batch_dir/batch_report.json")" "3" "batch result rows"
assert_eq "$(jq -r '[.results[] | select(.score == .reference_score and .table_bytes == 24561400)] | length' "$batch_dir/batch_report.json")" "3" "batch result consistency"
assert_eq "$(jq -r '.gates' "$batch_dir/batch_report.json")" "132164" "batch gates"
assert_eq "$(jq -r '.wires' "$batch_dir/batch_report.json")" "33408" "batch wires"
assert_eq "$(jq -r '.table_rows' "$batch_dir/batch_report.json")" "1501544" "batch table rows"
assert_eq "$(jq -r '.ot_rounds_per_session' "$batch_dir/batch_report.json")" "24" "batch ot rounds"
assert_eq "$(jq -r '.private_bits' "$batch_dir/batch_report.json")" "24" "batch private bits"
assert_eq "$(jq -r '.total_table_bytes' "$batch_dir/batch_report.json")" "73684200" "batch table bytes"
assert_eq "$(jq -r '.sessions_ok' "$batch_dir/server_summary.json")" "3" "batch server sessions ok"
assert_eq "$(jq -r '.sessions_error' "$batch_dir/server_summary.json")" "0" "batch server sessions error"
echo "PASS batch: 3 sessions, 3 unique tables/nonces/transcripts, all certs verified"

echo "== network negative controls: tampered tables and tampered OT"
run_negative() {
  local port="$1" input="$2" out="$3" flag="$4"
  mkdir -p "$out"
  rm -f "$out/report.json" "$out/client.err" "$out/client.out" "$out/server.json" "$out/cert.json" "$out/trace.jsonl"
  "$B/sealed-server" serve --listen "127.0.0.1:$port" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
      --key "$ART/server.key" --outdir "$out" "$flag" > "$out/server.out" 2> "$out/server.err" &
  local spid=$!
  local rc=0
  "$B/sealed-client" run --host 127.0.0.1 --port "$port" --netlist "$ART/model.net.json" --model "$ROOT/src/model.cy" \
      --pubkey "$ART/server.pub" --input "$input" --outdir "$out" > "$out/client.out" 2> "$out/client.err" || rc=$?
  wait "$spid" || true
  return "$rc"
}
if run_negative "$((PORT_BASE + 4))" 173 "$ART/runs/tamper_table" "--tamper-table"; then
  fail "tampered table was accepted"
fi
assert_has "$ART/runs/tamper_table/client.err" "sealed-client: FAIL"
[ ! -e "$ART/runs/tamper_table/report.json" ] || fail "tampered table produced a report"
echo "PASS negative: tampered table rejected ($(head -1 "$ART/runs/tamper_table/client.err"))"
if run_negative "$((PORT_BASE + 5))" 173 "$ART/runs/tamper_ot" "--tamper-ot"; then
  fail "tampered OT ciphertext was accepted"
fi
assert_has "$ART/runs/tamper_ot/client.err" "sealed-client: FAIL"
[ ! -e "$ART/runs/tamper_ot/report.json" ] || fail "tampered OT produced a report"
echo "PASS negative: tampered OT ciphertext rejected ($(head -1 "$ART/runs/tamper_ot/client.err"))"

echo "== receipts + artifact checksums"
jq -n \
  --slurpfile r1 "$ART/runs/run1/report.json" \
  --slurpfile r2 "$ART/runs/run2/report.json" \
  --slurpfile srv1 "$ART/runs/run1/server.json" \
  --slurpfile srv2 "$ART/runs/run2/server.json" \
  --slurpfile st "$ART/selftest.json" \
  --slurpfile enc "$ART/model.enc_rev.json" \
  --slurpfile net "$ART/model.net.json" \
  --slurpfile batch "$ART/runs/batch/batch_report.json" \
  --slurpfile bsum "$ART/runs/batch/server_summary.json" \
  '{
    protocol: "sealed-inference-v2",
    protocol_version: 2,
    kernel: {name: "model_step", gates: $net[0].functions[0].gates, wires: $net[0].functions[0].wires,
             toffoli: $net[0].functions[0].gate_counts.toffoli, cnot: $net[0].functions[0].gate_counts.cnot,
             not: $net[0].functions[0].gate_counts.not, garbage_bits_max: $net[0].functions[0].erasure.garbage_bits_max,
             landauer_floor_joules: $net[0].functions[0].erasure.landauer_floor_joules,
             netlist_sha256: $net[0].functions[0].netlist_sha256},
    garbling_selftest: {table_rows: $st[0].table_rows, table_entries_forward: $st[0].table_entries_forward,
             table_entries_backward: $st[0].table_entries_backward, table_bytes: $st[0].table_bytes,
             wrong_key_probes: $st[0].wrong_key_probes, wrong_key_collisions: $st[0].wrong_key_collisions,
             faithful: $st[0].faithful, inverse_labels: $st[0].inverse_labels,
             backward_checked_wires: $st[0].backward_checked_wires, private_bits: $st[0].private_bits,
             tamper_table_detected: $st[0].tamper_table_detected, tamper_decode_detected: $st[0].tamper_decode_detected},
    enc_rev_cross_check: {held: $enc[0].claim.functions[0].held, faithful: $enc[0].claim.functions[0].faithful,
             inverse_labels: $enc[0].claim.functions[0].inverse_labels, label_bits: $enc[0].claim.functions[0].label_bits,
             table_entries: $enc[0].claim.functions[0].table_entries,
             wrong_key_checked: $enc[0].claim.functions[0].wrong_key_probe.checked,
             wrong_key_collisions: $enc[0].claim.functions[0].wrong_key_probe.valid_label_collisions},
    runs: [
      {name: "run1", input: $r1[0].input, input_bits: $r1[0].input_bits, score: $r1[0].decoded_score,
       decision: $r1[0].decision, ot_rounds: $r1[0].ot_rounds, cert_verified: $r1[0].cert_verified,
       backward_labels_identical: $r1[0].backward_labels_identical,
       table_rows: $r1[0].table_rows, table_bytes_sent: $r1[0].table_bytes_sent,
       table_sha256: $r1[0].table_sha256, transcript_sha256: $r1[0].transcript_sha256,
       client_nonce: $r1[0].client_nonce, server_nonce: $r1[0].server_nonce,
       network_ms: $r1[0].network_ms, total_ms: $r1[0].total_ms},
      {name: "run2", input: $r2[0].input, input_bits: $r2[0].input_bits, score: $r2[0].decoded_score,
       decision: $r2[0].decision, ot_rounds: $r2[0].ot_rounds, cert_verified: $r2[0].cert_verified,
       backward_labels_identical: $r2[0].backward_labels_identical,
       table_rows: $r2[0].table_rows, table_bytes_sent: $r2[0].table_bytes_sent,
       table_sha256: $r2[0].table_sha256, transcript_sha256: $r2[0].transcript_sha256,
       client_nonce: $r2[0].client_nonce, server_nonce: $r2[0].server_nonce,
       network_ms: $r2[0].network_ms, total_ms: $r2[0].total_ms}
    ],
    batch: {count: $batch[0].count, unique_tables: $batch[0].unique_tables,
            all_matches_reference: $batch[0].all_matches_reference,
            all_cert_verified: $batch[0].all_cert_verified,
            total_table_bytes: $batch[0].total_table_bytes,
            server_sessions_ok: $bsum[0].sessions_ok, server_sessions_error: $bsum[0].sessions_error},
    server_timing_ms: {run1_garbling: $srv1[0].garbling_ms, run1_session: $srv1[0].session_ms,
                       run2_garbling: $srv2[0].garbling_ms, run2_session: $srv2[0].session_ms}
  }' > "$ART/receipts.json"
( cd "$ART" && find . -type f ! -name 'SHA256SUMS' ! -name 'SHA256SUMS.check' -print0 | sort -z | xargs -0 shasum -a 256 > SHA256SUMS )
( cd "$ART" && shasum -a 256 -c SHA256SUMS > SHA256SUMS.check ) || fail "artifact checksum verification"
echo "PASS artifact SHA256SUMS verify"
echo "ALL SEALED-INFERENCE PROOFS PASSED"
