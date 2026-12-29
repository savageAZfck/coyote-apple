#!/usr/bin/env bash
# revexchange fail-closed proof harness (v2 scale).
#
# Runs the real-data reversible multi-session day, the reverse stress test
# (3 scenarios), after-hack recovery (3 attack scenarios), the full proof stack
# (revcheck / rev_emit / therm / prove for all 49 kernels / xlate / enc_rev /
# revtrain / adiabatic / sessions / flow / dp / certify), fuzz and bench, and
# the negative controls. Any failed check aborts non-zero.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
C11="$ROOT/tools/verify_proof_c11"
ART="${ARTIFACTS:-$ROOT/artifacts}"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/revexchange.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

mkdir -p "$ART/logs" "$ART/proofs" "$ART/certs" "$ART/netlists"

fail() { echo "FAIL: $*" >&2; exit 1; }
need() { [ -s "$1" ] || fail "missing or empty file: $1"; }
has() { need "$1"; grep -Fq -- "$2" "$1" || fail "missing '$2' in $1"; }
exact() { need "$1"; grep -Fxq -- "$2" "$1" || fail "missing exact line '$2' in $1"; }
expect_fail() {
    local desc="$1"; shift
    set +e
    "$@" > "$TMP/negative.log" 2>&1
    local rc=$?
    set -e
    [ "$rc" -ne 0 ] || fail "negative control did not fail: $desc"
    echo "PASS negative: $desc (exit $rc)"
}
need_tool() { [ -x "$1" ] || fail "missing executable: $1"; }

need_tool "$COYOTE"
need_tool "$C11"
need_tool "$ROOT/build/revexchange"

echo "== 1. generate the real-data day from SPY daily OHLCV =="
./build/revexchange gen "$ROOT" > "$ART/logs/gen_summary.txt"
cat "$ART/logs/gen_summary.txt"
has "$ART/logs/gen_summary.txt" "schema revexchange.receipts/2"
has "$ART/logs/gen_summary.txt" "data_sha256 63354d3ef98612377f855dc6daf4e008d5697763d76dca92db0745893291bf0a"
has "$ART/logs/gen_summary.txt" "data_bytes 27979"
exact "$ART/logs/gen_summary.txt" "session_count 5"
has "$ART/logs/gen_summary.txt" "session 2026-06-09 1781011800 open 74363 high 74690 low 72259 close 73705 range 2431 vol 87683500"
has "$ART/logs/gen_summary.txt" "session 2026-11-05 1793889000 open 76547 high 76597 low 73271 close 73300 range 3326 vol 125892800"
has "$ART/logs/gen_summary.txt" "session 2026-11-19 1795098600 open 73746 high 73990 low 71565 close 71587 range 2425 vol 76702600"
has "$ART/logs/gen_summary.txt" "session 2026-11-20 1795185000 open 71356 high 71829 low 68675 close 68981 range 3154 vol 151413300"
has "$ART/logs/gen_summary.txt" "session 2026-11-25 1795617000 open 70320 high 71843 low 69545 close 71670 range 2298 vol 73112800"
exact "$ART/logs/gen_summary.txt" "order_events 10000"
exact "$ART/logs/gen_summary.txt" "total_events 10005"
exact "$ART/logs/gen_summary.txt" "trade_events 4097"
exact "$ART/logs/gen_summary.txt" "submit_only_events 4097"
exact "$ART/logs/gen_summary.txt" "cancel_events 1806"
exact "$ART/logs/gen_summary.txt" "close_events 5"
exact "$ART/logs/gen_summary.txt" "close_cancel_ops 31"
exact "$ART/logs/gen_summary.txt" "trades 4480"
exact "$ART/logs/gen_summary.txt" "cancels 2983"
exact "$ART/logs/gen_summary.txt" "skipped_orders 0"
exact "$ART/logs/gen_summary.txt" "kernel_ops_forward 25348"
exact "$ART/logs/gen_summary.txt" "kernel_ops_forward_and_rewind 50696"
exact "$ART/logs/gen_summary.txt" "state_updates_forward 129804"
exact "$ART/logs/gen_summary.txt" "state_updates_forward_and_rewind 259608"
exact "$ART/logs/gen_summary.txt" "kernels 49"
exact "$ART/logs/gen_summary.txt" "slots_per_side 6"
exact "$ART/logs/gen_summary.txt" "traders 8"
exact "$ART/logs/gen_summary.txt" "state_fields 52"
exact "$ART/logs/gen_summary.txt" "state_bytes 416"
exact "$ART/logs/gen_summary.txt" "snapshot_bytes_avoided 4162080"
exact "$ART/logs/gen_summary.txt" "tape_bytes 1329729"
exact "$ART/logs/gen_summary.txt" "opening_total_cash_cents 16000000000"
exact "$ART/logs/gen_summary.txt" "opening_total_shares_lots 16000"
has "$ART/logs/gen_summary.txt" "opening_state_sha256 239d1a0c3b05081649fe0df8e608c5a6704c8dcffdc144b171c0ae86f81e5b09"
has "$ART/logs/gen_summary.txt" "final_state_sha256 f57d8aca6917ed0fc3d8e1902aecc4faed6a9ad27f8678f58460aface516806f"
has "$ART/logs/gen_summary.txt" "scenario_1 trader 3 threshold_cents 2132000000 event_index 7869 trade_id 3503 equity_before_cents 2132066605 equity_at_cents 2131704405 mark_before_cents 69157 mark_at_cents 69057 cash_before 1881579951 shares_before 3622 cash_at 1881579951 shares_at 3622 breach_kind trade breach_fills 1 prehack_ops_keep 19865 prehack_state_sha256 c0f3bdd6b58510095c52f5f8e61d4a5194b1b3bfc68bb1728b4a7565de95a842"
has "$ART/logs/gen_summary.txt" "scenario_2 trader 5 threshold_cents 2140000000 event_index 7531 trade_id 3345 equity_before_cents 2140046042 equity_at_cents 2139904195 mark_before_cents 69529 mark_at_cents 69446 cash_before 2021220981 shares_before 1709 cash_at 2021220981 shares_at 1709 breach_kind trade breach_fills 1 prehack_ops_keep 18983 prehack_state_sha256 41d1259a631efd3f30771a74ab6f94fa0d0c28706f3a5203733ef03560684595"
has "$ART/logs/gen_summary.txt" "scenario_3 trader 7 threshold_cents 2139500000 event_index 7631 trade_id 3393 equity_before_cents 2139683035 equity_at_cents 2139475000 mark_before_cents 69501 mark_at_cents 69386 cash_before 2013955726 shares_before 1809 cash_at 2013816954 shares_at 1811 breach_kind trade breach_fills 3 prehack_ops_keep 19240 prehack_state_sha256 804121bd09e628c6d457600cd4b899f97607b01a7a28b3b38d8c6e5a9dc46631"
has "$ART/logs/gen_summary.txt" "attack_1 kind unauthorized_cash_transfer prefix_event 3333 prefix_ops 8390 tail_ops 32 attacked_state_sha256 bd79fb0811238f1adda4390ea46a2282e0a8ede463f0fcecf571cfd62dc9fb21 recovered_state_sha256 6f54bfcb9fd69fadead50a2c5bc5acdfd263ca6c3e35b4bea1795dc8ca0641e7 recovered_exact true detected true detection_reason state hash differs from certified tape"
has "$ART/logs/gen_summary.txt" "attack_2 kind phantom_order prefix_event 2001 prefix_ops 5103 tail_ops 32 attacked_state_sha256 9d61c10418f799953940581bbbba82af04a7847e9bd089b87f874640738b6720 recovered_state_sha256 9566634d3b2a8dd584941e63c86f3f1cd0f4d7f996e093681fcf9719c4520f7c recovered_exact true detected true detection_reason invariant: trader 7 shares 1936 below reserved 100002"
has "$ART/logs/gen_summary.txt" "attack_3 kind settlement_share_tamper prefix_event 6666 prefix_ops 16786 tail_ops 32 attacked_state_sha256 2ab3a585995f74ad0b11da1c2474e58a2f3699f7c81e60ee55ba812c99fb0833 recovered_state_sha256 3c902ba31da0cbc8fff6e4dfbf0c9785584ec2a7a7ebe99eeee787392f32d208 recovered_exact true detected true detection_reason state hash differs from certified tape"
exact "$ART/logs/gen_summary.txt" "invariants_ok true"

jq -e '
  .schema == "revexchange.receipts/2"
  and .engine.slots_per_side == 6
  and .engine.traders == 8
  and .engine.kernels == 49
  and .engine.order_events == 10000
  and .engine.sessions == 5
  and .engine.state_fields == 52
  and .engine.tape_args == 16
  and (.data.sessions | length) == 5
  and .day.invariants_ok == true
  and .day.order_events == 10000
  and .day.total_events == 10005
  and .day.trade_events == 4097
  and .day.cancel_events == 1806
  and .day.trades == 4480
  and .day.cancels == 2983
  and .day.kernel_ops_forward == 25348
  and .day.kernel_ops_forward_and_rewind == 50696
  and .day.state_updates_forward == 129804
  and .day.state_updates_forward_and_rewind == 259608
  and .day.state_bytes == 416
  and .day.snapshot_bytes_avoided == 4162080
  and .day.tape_bytes == 1329729
  and .day.opening_total_cash_cents == 16000000000
  and .day.opening_total_shares_lots == 16000
  and .reverse_stress.found == true
  and .reverse_stress.threshold_cents == 2132000000
  and .reverse_stress.event_index == 7869
  and .reverse_stress.trade_id == 3503
  and .reverse_stress.equity_before_cents == 2132066605
  and .reverse_stress.equity_at_cents == 2131704405
  and .reverse_stress.equity_before_cents >= .reverse_stress.threshold_cents
  and .reverse_stress.equity_at_cents < .reverse_stress.threshold_cents
  and (.reverse_stress_scenarios | length) == 3
  and ([.reverse_stress_scenarios[].found] | all) == true
  and (.attacks | length) == 3
  and ([.attacks[].recovered_exact] | all) == true
  and ([.attacks[].detected] | all) == true
  and .opening_state_sha256 == "239d1a0c3b05081649fe0df8e608c5a6704c8dcffdc144b171c0ae86f81e5b09"
  and .final_state_sha256 == "f57d8aca6917ed0fc3d8e1902aecc4faed6a9ad27f8678f58460aface516806f"
' "$ART/receipts.json" > /dev/null || fail "receipts.json assertions failed"
echo "PASS receipts: 10,000 order events, 4,480 trades, 25,348 forward ops, 3 stress scenarios, 3 recovery attacks"

echo "== 2. reference verify, replay, tape conservation, deterministic rerun =="
./build/revexchange verify "$ROOT" > "$ART/logs/verify.log"
has "$ART/logs/verify.log" "verify ok schema=revexchange.receipts/2"
./build/revexchange replay "$ROOT" > "$ART/logs/replay.log"
has "$ART/logs/replay.log" "replay ok order_events=10000 total_events=10005 trades=4480 ops=25348 final_state_sha256=f57d8aca6917ed0fc3d8e1902aecc4faed6a9ad27f8678f58460aface516806f invariants_ok true"
./build/revexchange check-tape "$ROOT" "$ART/tape.tsv" > "$ART/logs/check_tape.log"
has "$ART/logs/check_tape.log" "check_tape ok ops=25348 final_state_sha256=f57d8aca6917ed0fc3d8e1902aecc4faed6a9ad27f8678f58460aface516806f"
./build/revexchange stress "$ROOT" > "$ART/logs/stress.log"
has "$ART/logs/stress.log" "stress ok scenarios=3 minimal=true"
./build/revexchange recover "$ROOT" > "$ART/logs/recover.log"
has "$ART/logs/recover.log" "recover ok attacks=3 exact=true"
./build/revexchange report "$ROOT" > "$ART/logs/report.log"
has "$ART/logs/report.log" "report schema=revexchange.receipts/2 order_events=10000 trades=4480 kernel_ops_forward=25348 kernel_ops_forward_and_rewind=50696 state_bytes=416 snapshot_bytes_avoided=4162080 final_state_sha256=f57d8aca6917ed0fc3d8e1902aecc4faed6a9ad27f8678f58460aface516806f"
cp "$ART/receipts.json" "$TMP/receipts.first.json"
cp "$ART/tape.tsv" "$TMP/tape.first.tsv"
cp src/exchange.cy "$TMP/exchange.first.cy"
./build/revexchange gen "$ROOT" > "$ART/logs/gen_rerun.txt"
cmp -s "$ART/receipts.json" "$TMP/receipts.first.json" || fail "deterministic rerun changed receipts.json"
cmp -s "$ART/tape.tsv" "$TMP/tape.first.tsv" || fail "deterministic rerun changed tape.tsv"
cmp -s src/exchange.cy "$TMP/exchange.first.cy" || fail "deterministic rerun changed src/exchange.cy"
echo "PASS deterministic rerun: receipts.json, tape.tsv and src/exchange.cy byte-identical"

echo "== 3. reversible day, reverse-stress prefixes (3 scenarios), after-hack recovery (3 attacks) =="
"$COYOTE" check src/exchange.cy > "$ART/logs/check_exchange.log" 2>&1 || fail "check failed for exchange.cy"
has "$ART/logs/check_exchange.log" "checked"
for v in exchange stress_1_before stress_1_at stress_2_before stress_2_at stress_3_before stress_3_at recovery; do
    "$COYOTE" run "src/${v}.cy" --cpu > "$ART/logs/${v}_run.log" 2>&1 || fail "run failed for ${v}.cy"
    grep -E '^(state_|rewind_ok|result ok)' "$ART/logs/${v}_run.log" > "$ART/logs/${v}_extract.txt" || fail "no state lines in ${v}_run.log"
    diff -u "$ART/expected_${v}.txt" "$ART/logs/${v}_extract.txt" > "$ART/logs/${v}_diff.log" || fail "${v}.cy output differs from the Rust reference"
    exact "$ART/logs/${v}_run.log" "rewind_ok 1"
    exact "$ART/logs/${v}_run.log" "result ok"
    echo "PASS run ${v}: exact state lines + rewind_ok 1"
done
for v in attack_1 attack_2 attack_3; do
    "$COYOTE" run "src/${v}.cy" --cpu > "$ART/logs/${v}_run.log" 2>&1 || fail "run failed for ${v}.cy"
    grep -E '^(attack_changed|state_|recovered_ok|result ok)' "$ART/logs/${v}_run.log" > "$ART/logs/${v}_extract.txt" || fail "no state lines in ${v}_run.log"
    diff -u "$ART/expected_${v}.txt" "$ART/logs/${v}_extract.txt" > "$ART/logs/${v}_diff.log" || fail "${v}.cy output differs from the Rust reference"
    exact "$ART/logs/${v}_run.log" "attack_changed 1"
    exact "$ART/logs/${v}_run.log" "recovered_ok 1"
    exact "$ART/logs/${v}_run.log" "result ok"
    echo "PASS run ${v}: attack detected, exact pre-attack state recovered"
done
cmp -s "$ART/expected_stress_1_before.txt" "$ART/expected_recovery.txt" || fail "scenario 1 pre-breach and pre-hack states differ"
exact "$ART/logs/stress_1_before_run.log" "state_c3 1881579951"
exact "$ART/logs/stress_1_before_run.log" "state_s3 3622"
exact "$ART/logs/stress_1_at_run.log" "state_c3 1881579951"
exact "$ART/logs/stress_1_at_run.log" "state_s3 3622"
exact "$ART/logs/stress_2_before_run.log" "state_c5 2021220981"
exact "$ART/logs/stress_2_before_run.log" "state_s5 1709"
exact "$ART/logs/stress_2_at_run.log" "state_c5 2021220981"
exact "$ART/logs/stress_2_at_run.log" "state_s5 1709"
exact "$ART/logs/stress_3_before_run.log" "state_c7 2013955726"
exact "$ART/logs/stress_3_before_run.log" "state_s7 1809"
exact "$ART/logs/stress_3_at_run.log" "state_c7 2013816954"
exact "$ART/logs/stress_3_at_run.log" "state_s7 1811"
echo "PASS reverse stress: 3 scenarios minimal; pre-breach equals pre-hack recovery for primary scenario; every prefix rewinds exactly"

echo "== 4. inversion gate + netlist + thermodynamics + energy recovery =="
"$COYOTE" revcheck src/exchange.cy > "$ART/logs/revcheck_exchange.log" 2>&1 || fail "revcheck failed for exchange.cy"
has "$ART/logs/revcheck_exchange.log" "(49 pairs, tol 0)"
has "$ART/logs/revcheck_exchange.log" "✓ pass — inv∘f = id on every rev pair"
for f in core_ops sealed_order; do
    "$COYOTE" revcheck "src/${f}.cy" > "$ART/logs/revcheck_${f}.log" 2>&1 || fail "revcheck failed for ${f}.cy"
    has "$ART/logs/revcheck_${f}.log" "✓ pass — inv∘f = id on every rev pair"
done
echo "PASS revcheck: 49 exchange pairs + core + sealed order, max|Δ| 0.000000"

"$COYOTE" rev_emit src/exchange.cy --json > "$TMP/exchange.net.json" 2> "$ART/logs/exchange_rev_emit.err" || fail "rev_emit failed for exchange.cy"
jq -e '
  (.functions | length) == 49
  and ([.functions[] | (.gate_counts.cnot + .gate_counts.not + .gate_counts.toffoli)] | add) == 870072
  and ([.functions[].erasure.garbage_bits_max] | max) == 0
  and ([.functions[].erasure.landauer_floor_joules] | max) == 0
' "$TMP/exchange.net.json" > /dev/null || fail "netlist assertions failed"
echo "PASS rev_emit: 49 kernels, 870,072 gates, garbage_bits_max 0, Landauer 0.0 J"

"$COYOTE" therm src/exchange.cy > "$ART/logs/therm_exchange.log" 2>&1 || fail "therm failed for exchange.cy"
has "$ART/logs/therm_exchange.log" "gates 870072  garbage 0 bits  Landauer 0.000e0 J"
has "$ART/logs/therm_exchange.log" "✓ pass — every declared thermodynamic bound holds"
"$COYOTE" therm src/core_ops.cy > "$ART/logs/therm_core.log" 2>&1 || fail "therm failed for core_ops.cy"
has "$ART/logs/therm_core.log" "gates 42955  garbage 0 bits  Landauer 0.000e0 J"
echo "PASS therm: zero garbage bits and zero Landauer floor on both files"

"$COYOTE" adiabatic src/exchange.cy --json > "$ART/netlists/exchange_adiabatic.json" 2> "$ART/logs/exchange_adiabatic.err" || fail "adiabatic failed for exchange.cy"
jq -e '
  (.functions | length) == 49
  and ([.functions[] | select(.name == "fill_5_5") | .gates][0]) == 21131
  and ([.functions[] | select(.name == "fill_5_5") | .by_period[0].recovery][0]) > 4.9
  and ([.functions[].by_period[0].recovery] | min) > 3.0
' "$ART/netlists/exchange_adiabatic.json" > /dev/null || fail "adiabatic assertions failed"
ADIA_FILL="$(jq -r '[.functions[] | select(.name == "fill_5_5") | .by_period[0].recovery][0]' "$ART/netlists/exchange_adiabatic.json")"
echo "PASS adiabatic: fill_5_5 recovery ${ADIA_FILL}x at 1 µs; every kernel > 3x"

echo "== 5. all-input proofs for every kernel (49 exchange + 2 core) =="
PROVED=0
for fn in adj_b0 adj_b1 adj_b2 adj_b3 adj_b4 adj_b5 adj_a0 adj_a1 adj_a2 adj_a3 adj_a4 adj_a5 settle \
          fill_0_0 fill_0_1 fill_0_2 fill_0_3 fill_0_4 fill_0_5 \
          fill_1_0 fill_1_1 fill_1_2 fill_1_3 fill_1_4 fill_1_5 \
          fill_2_0 fill_2_1 fill_2_2 fill_2_3 fill_2_4 fill_2_5 \
          fill_3_0 fill_3_1 fill_3_2 fill_3_3 fill_3_4 fill_3_5 \
          fill_4_0 fill_4_1 fill_4_2 fill_4_3 fill_4_4 fill_4_5 \
          fill_5_0 fill_5_1 fill_5_2 fill_5_3 fill_5_4 fill_5_5; do
    "$COYOTE" prove src/exchange.cy --fn "$fn" -o "$ART/proofs/${fn}.proof.json" > "$ART/logs/prove_${fn}.log" 2>&1 || fail "prove failed for $fn"
    has "$ART/logs/prove_${fn}.log" "✓ theorem equiv_forward"
    has "$ART/logs/prove_${fn}.log" "✓ theorem reversing_restores_every_wire"
    has "$ART/logs/prove_${fn}.log" "✓ pass — machine-checked for all inputs"
    "$C11" "$ART/proofs/${fn}.proof.json" > "$ART/logs/c11_${fn}.log" 2>&1 || fail "C11 checker failed for $fn"
    has "$ART/logs/c11_${fn}.log" "PASS verify_proof: $fn"
    PROVED=$((PROVED + 1))
done
[ "$PROVED" -eq 49 ] || fail "expected 49 exchange proofs, got $PROVED"
for fn in fill_core settle_core; do
    "$COYOTE" prove src/core_ops.cy --fn "$fn" -o "$ART/proofs/${fn}.proof.json" > "$ART/logs/prove_${fn}.log" 2>&1 || fail "prove failed for $fn"
    has "$ART/logs/prove_${fn}.log" "✓ theorem equiv_forward"
    has "$ART/logs/prove_${fn}.log" "✓ pass — machine-checked for all inputs"
    "$C11" "$ART/proofs/${fn}.proof.json" > "$ART/logs/c11_${fn}.log" 2>&1 || fail "C11 checker failed for $fn"
    has "$ART/logs/c11_${fn}.log" "PASS verify_proof: $fn"
done
echo "PASS prove: 51/51 kernels machine-checked for all inputs; independent C11 checker PASS on every proof"

echo "== 6. core ops, reversible training, xlate, sessions, dp, flow, enc_rev =="
"$COYOTE" run src/core_ops.cy --cpu > "$ART/logs/core_ops_run.log" 2>&1 || fail "core_ops run failed"
for line in "mid_bid_qty 5" "mid_ask_qty 3" "mid_cash_b 4695596" "mid_shares_b 20" "core_roundtrip 1" "result ok"; do
    exact "$ART/logs/core_ops_run.log" "$line"
done
echo "PASS core_ops run: crossing fill + settlement roundtrip exact"

"$COYOTE" revtrain src/core_ops.cy --fn fill_core --steps 8 > "$ART/logs/revtrain_core.log" 2>&1 || fail "revtrain failed"
has "$ART/logs/revtrain_core.log" "recovered bit-exact"
has "$ART/logs/revtrain_core.log" "gates 42955  garbage 0 bits  Landauer 0.000e0 J"
has "$ART/logs/revtrain_core.log" "✓ pass — the training run is a bijection; the inverse recovers the initial model"
echo "PASS revtrain: 8-step chain recovered bit-exact"

"$COYOTE" xlate src/core_ops.cy --fn fill_core > "$ART/logs/xlate_core.log" 2>&1 || fail "xlate failed"
has "$ART/logs/xlate_core.log" "✓ fill_core · 104 cases · 832 leaves · 35695 gates"
has "$ART/logs/xlate_core.log" "✓ pass — artifact refines source on every checked case"
"$COYOTE" rev_emit src/core_ops.cy --json > "$ART/netlists/core_ops.net.json" 2> "$ART/logs/core_rev_emit.err" || fail "rev_emit failed for core_ops.cy"
"$COYOTE" xlate src/core_ops.cy --fn fill_core --netlist "$ART/netlists/core_ops.net.json" > "$ART/logs/xlate_netlist.log" 2>&1 || fail "xlate supply-chain check failed"
has "$ART/logs/xlate_netlist.log" "✓ pass — artifact refines source on every checked case"
echo "PASS xlate: VM-vs-netlist refinement + supply-chain netlist check"

"$COYOTE" sessions protocol/clearing.mps --trace protocol/clearing_trace.jsonl > "$ART/logs/sessions.log" 2>&1 || fail "sessions check failed"
has "$ART/logs/sessions.log" "trace 4 messages"
has "$ART/logs/sessions.log" "Exchange   Client?submit.Clearing!novation.Clearing?confirm.Client!fill.end"
has "$ART/logs/sessions.log" "✓ pass — well-formed, projectable, and (if traced) conforming"
echo "PASS sessions: clearing protocol well-formed, projected, trace-conforming"

"$COYOTE" dp src/published_stats.cy > "$ART/logs/dp_stats.log" 2>&1 || fail "dp check failed"
has "$ART/logs/dp_stats.log" "composed ε=1.500000"
has "$ART/logs/dp_stats.log" "✓ pass — the serving schedule is within the declared privacy budget"
echo "PASS dp: 3 x epsilon 0.5 composed to 1.5 <= 2.0 budget"

"$COYOTE" flow src/public_ticket.cy > "$ART/logs/flow_ticket.log" 2>&1 || fail "flow check failed"
has "$ART/logs/flow_ticket.log" "releases: ticket_ack"
has "$ART/logs/flow_ticket.log" "✓ pass — internals are noninterfering with the observable boundary"
echo "PASS flow: desk key noninterfering; one audited release"

"$COYOTE" enc_rev src/sealed_order.cy > "$ART/logs/enc_rev_order.log" 2>&1 || fail "enc_rev failed"
has "$ART/logs/enc_rev_order.log" "6748 gates"
has "$ART/logs/enc_rev_order.log" "72224 table entries"
has "$ART/logs/enc_rev_order.log" "faithful=true inverse_labels=true wrong-key probes=72224 collisions=0"
has "$ART/logs/enc_rev_order.log" "✓ pass — encrypted forward and backward evaluation hold"
echo "PASS enc_rev: 6,748 gates, 72,224 table entries, faithful+inverse_labels, 0 wrong-key collisions"

echo "== 7. certificates, fuzz, bench =="
"$COYOTE" certify src/core_ops.cy -o "$ART/certs/core_ops.cert.json" > "$ART/logs/certify_core.log" 2>&1 || fail "certify failed for core_ops.cy"
for claim in "reversible: held" "gate_reversible: held" "thermodynamic_budget: held" "translation_validation: held" "session_types: held" "reversible_training: held"; do
    has "$ART/logs/certify_core.log" "$claim"
done
has "$ART/logs/certify_core.log" "✓ certified"
"$COYOTE" certify src/exchange.cy -o "$ART/certs/exchange.cert.json" > "$ART/logs/certify_exchange.log" 2>&1 || fail "certify failed for exchange.cy"
has "$ART/logs/certify_exchange.log" "✓ certified"
has "$ART/logs/certify_exchange.log" "reversible: held"
has "$ART/logs/certify_exchange.log" "gate_reversible: held"
has "$ART/logs/certify_exchange.log" "thermodynamic_budget: held"
"$COYOTE" certify src/published_stats.cy -o "$ART/certs/published_stats.cert.json" > "$ART/logs/certify_dp.log" 2>&1 || fail "certify failed for published_stats.cy"
has "$ART/logs/certify_dp.log" "differential_privacy: held"
has "$ART/logs/certify_dp.log" "✓ certified"
"$COYOTE" certify src/public_ticket.cy -o "$ART/certs/public_ticket.cert.json" > "$ART/logs/certify_flow.log" 2>&1 || fail "certify failed for public_ticket.cy"
has "$ART/logs/certify_flow.log" "noninterference: held"
has "$ART/logs/certify_flow.log" "✓ certified"
"$COYOTE" certify src/sealed_order.cy -o "$ART/certs/sealed_order.cert.json" > "$ART/logs/certify_enc.log" 2>&1 || fail "certify failed for sealed_order.cy"
has "$ART/logs/certify_enc.log" "encrypted_reversible: held"
has "$ART/logs/certify_enc.log" "✓ certified"
echo "PASS certify: exchange, core_ops, published_stats, public_ticket, sealed_order all certified"

./build/revexchange fuzz "$ROOT" 200 > "$ART/logs/fuzz.log"
has "$ART/logs/fuzz.log" "fuzz ok cases=200"
has "$ART/logs/fuzz.log" "roundtrip_mismatches=0 kernels_covered=49"
jq -e '.cases == 200 and .roundtrip_mismatches == 0 and .kernels_covered == 49' "$ART/fuzz.json" > /dev/null || fail "fuzz.json assertions failed"
echo "PASS fuzz: 200 randomized cases, all 49 kernels, 0 roundtrip mismatches"

./build/revexchange bench "$ROOT" > "$ART/logs/bench.log"
has "$ART/logs/bench.log" "bench ok ops=25348"
jq -e '.schema == "revexchange.bench/1" and .ops == 25348 and .forward_ops_per_sec > 0 and .rewind_ops_per_sec > 0' "$ART/bench.json" > /dev/null || fail "bench.json assertions failed"
cat "$ART/logs/bench.log"
echo "PASS bench: forward and rewind replay verified and timed"

echo "== 8. negative controls =="
cp "$ART/receipts.json" "$TMP/bad_receipts.json"
sed -i.bak 's/"equity_at_cents": 2131704405/"equity_at_cents": 2131704406/' "$TMP/bad_receipts.json"
rm -f "$TMP/bad_receipts.json.bak"
expect_fail "tampered receipts.json rejected by verify" ./build/revexchange verify "$ROOT" "$TMP/bad_receipts.json"

awk -F'\t' 'BEGIN{OFS="\t"} $2==48 && !done {$4=$4+1; done=1} {print}' "$ART/tape.tsv" > "$TMP/bad_tape.tsv"
expect_fail "conservation-breaking tape rejected by check-tape" ./build/revexchange check-tape "$ROOT" "$TMP/bad_tape.tsv"

head -c 500 "$ART/proofs/fill_core.proof.json" > "$TMP/bad.proof.json"
expect_fail "truncated proof rejected by C11 checker" "$C11" "$TMP/bad.proof.json"

jq '.functions |= map(if .name == "fill_core" then .gates_ir[0] = ["n", 0] else . end)' \
    "$ART/netlists/core_ops.net.json" > "$TMP/core_bad.net.json"
expect_fail "tampered netlist rejected by xlate" "$COYOTE" xlate src/core_ops.cy --fn fill_core --netlist "$TMP/core_bad.net.json"

cp src/exchange.cy "$TMP/keep_exchange.cy"
printf '\n// tamper probe\n' >> src/exchange.cy
expect_fail "tampered generated source rejected by verify" ./build/revexchange verify "$ROOT"
cp "$TMP/keep_exchange.cy" src/exchange.cy
cmp -s src/exchange.cy "$TMP/exchange.first.cy" || fail "restored exchange.cy differs"

echo "== 9. SHA256SUMS over sources, data, and artifacts =="
{
    find data src protocol tools tests -type f \
        \( -name '*.json' -o -name '*.jsonl' -o -name '*.csv' -o -name '*.cy' -o -name '*.mps' -o -name '*.rs' -o -name '*.c' -o -name '*.sh' -o -name 'verify_proof_c11' \)
    printf '%s\n' LICENSE Makefile README.md
    find artifacts -maxdepth 2 -type f \( -name '*.json' -o -name '*.txt' -o -name '*.tsv' \) ! -path 'artifacts/logs/*'
} | sort -u | xargs shasum -a 256 > "$ART/SHA256SUMS"
shasum -a 256 -c "$ART/SHA256SUMS" > "$ART/logs/sha_check.log" 2>&1 || fail "SHA256SUMS verification failed"
echo "PASS SHA256SUMS: $(wc -l < "$ART/SHA256SUMS" | tr -d ' ') files verified"

echo "ALL REVEXCHANGE PROOFS PASSED"
