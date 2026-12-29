#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
ART="$ROOT/artifacts"
C11="$ROOT/tools/verify_proof_c11"
rm -rf "$ART/logs" "$ART/proofs" "$ART/netlists" "$ART/certs" "$ART/scenarios"
mkdir -p build "$ART/logs" "$ART/proofs" "$ART/netlists" "$ART/certs"
fail() { echo "FAIL: $*" >&2; exit 1; }
need() { [ -s "$1" ] || fail "missing or empty: $1"; }
has() { need "$1"; grep -Fq -- "$2" "$1" || fail "missing '$2' in $1"; }
count_has() { need "$1"; local n; n="$(grep -Fc -- "$2" "$1" || true)"; [ "$n" = "$3" ] || fail "$1: '$2' count $n, expected $3"; }

echo "== build tools + unit tests =="
rustc -O --edition 2021 tools/gen_hypervisor.rs -o build/gen_hypervisor 2> "$ART/logs/build_gen.err"
rustc -O --edition 2021 tools/hv_shell.rs -o build/hv_shell 2> "$ART/logs/build_shell.err"
rustc --test --edition 2021 tools/gen_hypervisor.rs -o build/gen_hypervisor_tests 2> "$ART/logs/build_gen_tests.err"
rustc --test --edition 2021 tools/hv_shell.rs -o build/hv_shell_tests 2> "$ART/logs/build_shell_tests.err"
./build/gen_hypervisor_tests > "$ART/logs/gen_tests.log" 2>&1 || fail "gen_hypervisor unit tests failed"
./build/hv_shell_tests > "$ART/logs/shell_tests.log" 2>&1 || fail "hv_shell unit tests failed"
has "$ART/logs/gen_tests.log" "test result: ok. 5 passed; 0 failed"
has "$ART/logs/shell_tests.log" "test result: ok. 5 passed; 0 failed"
chmod +x "$C11"
need "$C11"
need "$COYOTE"
echo "PASS build + unit tests · 5 gen + 5 shell tests"

echo "== generator (deterministic) =="
./build/gen_hypervisor "$ROOT" > "$ART/logs/gen1.log"
has "$ART/logs/gen1.log" "fields=52 tenants=4 ticks=512 kernels=5 scenarios=4 state_bytes=416 tape_bytes=20480 snapshot_bytes=212992"
GEN1_FILES=(src/hv_ticks.cy src/scenario_*.cy artifacts/tape.json artifacts/tape.tsv artifacts/scenarios/index.json artifacts/scenarios/index.tsv artifacts/scenarios/*/tape.json artifacts/scenarios/*/tape.tsv)
shasum -a 256 "${GEN1_FILES[@]}" > build/gen1.sha
./build/gen_hypervisor "$ROOT" > "$ART/logs/gen2.log"
GEN2_FILES=(src/hv_ticks.cy src/scenario_*.cy artifacts/tape.json artifacts/tape.tsv artifacts/scenarios/index.json artifacts/scenarios/index.tsv artifacts/scenarios/*/tape.json artifacts/scenarios/*/tape.tsv)
shasum -a 256 "${GEN2_FILES[@]}" > build/gen2.sha
cmp -s build/gen1.sha build/gen2.sha || fail "generator output is not deterministic"
TICKS_SHA="$(shasum -a 256 src/hv_ticks.cy | awk '{print $1}')"
[ "$TICKS_SHA" = "14876f8f665fd5baa57590faccdbba393d6bf0bed38cc6eae9251e77453d10c5" ] || fail "hv_ticks.cy sha256 $TICKS_SHA changed"
BASE_JSON_SHA="$(shasum -a 256 artifacts/tape.json | awk '{print $1}')"
[ "$BASE_JSON_SHA" = "f3e9b52931d40450e6e0ab49c2200b062c3d905ea4a7b1ae110ab873a7824ea2" ] || fail "base tape.json sha256 $BASE_JSON_SHA changed"
BASE_TSV_SHA="$(shasum -a 256 artifacts/tape.tsv | awk '{print $1}')"
[ "$BASE_TSV_SHA" = "888378f3b3c29786b68003419272716ca8771e45c7067004d1b3254afe8aee7e" ] || fail "base tape.tsv sha256 $BASE_TSV_SHA changed"
has artifacts/tape.json '"spec": "revhypervisor-tape/0.2"'
has artifacts/tape.json '"ticks": 512'
has artifacts/tape.json '"tenants": 4'
has artifacts/tape.json '"state_fields": 52'
has artifacts/tape.json '"state_bytes": 416'
has artifacts/tape.json '"context_words_per_tick": 5'
has artifacts/tape.json '"tape_bytes": 20480'
has artifacts/tape.json '"snapshot_bytes_for_all_ticks": 212992'
has artifacts/tape.json '"guard_value": 1515870810'
has artifacts/scenarios/index.json '"spec": "revhypervisor-scenarios/0.2"'
has artifacts/scenarios/index.json '"ticks": 512'
has artifacts/scenarios/index.json '"tenants": 4'
has artifacts/scenarios/index.json '"state_fields": 52'
has artifacts/scenarios/index.tsv 'mem_flip	137	137	fault_mem_flip_137'
has artifacts/scenarios/index.tsv 'reg_tamper	224	224	fault_reg_tamper_224'
has artifacts/scenarios/index.tsv 'guard_flip	331	331	fault_guard_flip_331'
has artifacts/scenarios/index.tsv 'double_fault	97	97,401	fault_double_fault_097,fault_double_fault_401'
for spec in mem_flip:137:375 reg_tamper:224:288 guard_flip:331:181 double_fault:97:415; do
  IFS=: read -r name bad _ <<< "$spec"
  need "artifacts/scenarios/$name/tape.json"
  need "artifacts/scenarios/$name/tape.tsv"
  has "artifacts/scenarios/$name/tape.json" '"ticks": 512'
  has "artifacts/scenarios/$name/tape.json" "\"bad_tick\": $bad"
  ROWS="$(( $(wc -l < "artifacts/scenarios/$name/tape.tsv" | tr -d ' ') - 1 ))"
  [ "$ROWS" = "512" ] || fail "$name tape.tsv has $ROWS rows, expected 512"
done
TICK_FNS="$(grep -c '^rev host fn tick_' src/hv_ticks.cy || true)"
FAULT_FNS="$(grep -c '^rev host fn fault_' src/hv_ticks.cy || true)"
[ "$TICK_FNS" = "512" ] || fail "hv_ticks.cy has $TICK_FNS tick kernels, expected 512"
[ "$FAULT_FNS" = "5" ] || fail "hv_ticks.cy has $FAULT_FNS fault kernels, expected 5"
echo "PASS generator deterministic · 512 ticks · 4 tenants · 52 fields · 4 scenarios · hv_ticks.cy sha256 $TICKS_SHA"

echo "== check + host runs =="
CHECK_FILES=(src/hv_core.cy src/hv_guard.cy src/hv_ticks.cy src/scenario_*.cy)
for f in "${CHECK_FILES[@]}"; do
  tag="$(basename "$f" .cy)"
  "$COYOTE" check "$f" > "$ART/logs/check_${tag}.log" 2>&1 || fail "check failed: $f"
  has "$ART/logs/check_${tag}.log" "checked"
done
"$COYOTE" run src/hv_core.cy --cpu > "$ART/logs/run_core.log" 2>&1 || fail "run hv_core failed"
has "$ART/logs/run_core.log" "op_core roundtrip ok = 1"
has "$ART/logs/run_core.log" "op_handoff roundtrip ok = 1"
has "$ART/logs/run_core.log" "enc_guest roundtrip ok = 1"
"$COYOTE" run src/hv_guard.cy --cpu > "$ART/logs/run_guard.log" 2>&1 || fail "run hv_guard failed"
has "$ART/logs/run_guard.log" "monitor tenant_ok = 1"
"$COYOTE" run src/scenario_mem_flip_prefix.cy --cpu > "$ART/logs/prefix_run.log" 2>&1 || fail "run mem_flip prefix failed"
has "$ART/logs/prefix_run.log" "prefix ticks = 137"
has "$ART/logs/prefix_run.log" "pre guards = 1515870810 1515870810 1515870810 1515870810"
"$COYOTE" run src/scenario_mem_flip_rewind.cy --cpu > "$ART/logs/rewind_run.log" 2>&1 || fail "run mem_flip rewind failed"
has "$ART/logs/rewind_run.log" "post guards = 1515870811 1515870810 1515870810 1515870810"
has "$ART/logs/rewind_run.log" "rewind guards = 1515870810 1515870810 1515870810 1515870810"
has "$ART/logs/rewind_run.log" "rewind ticks = 375"
echo "PASS check ${#CHECK_FILES[@]} sources + host runs · mem_flip prefix 137, fault tick 137, rewind 375 ticks"

echo "== revcheck =="
"$COYOTE" revcheck src/hv_core.cy > "$ART/logs/revcheck_core.log" 2>&1 || fail "revcheck hv_core failed"
has "$ART/logs/revcheck_core.log" "3 pairs"
has "$ART/logs/revcheck_core.log" "max|Δ| 0.000000"
has "$ART/logs/revcheck_core.log" "✓ pass — inv∘f = id on every rev pair"
"$COYOTE" revcheck src/hv_ticks.cy > "$ART/logs/revcheck_ticks.log" 2>&1 || fail "revcheck hv_ticks failed"
has "$ART/logs/revcheck_ticks.log" "517 pairs"
has "$ART/logs/revcheck_ticks.log" "max|Δ| 0.000000"
has "$ART/logs/revcheck_ticks.log" "✓ pass — inv∘f = id on every rev pair"
echo "PASS revcheck · hv_core 3 pairs · hv_ticks 517 pairs · max|Δ| 0.000000"

echo "== rev_emit + therm =="
"$COYOTE" rev_emit src/hv_core.cy --json > "$ART/netlists/hv_core.net.json" 2> "$ART/logs/hv_core_rev_emit.err" || fail "rev_emit hv_core failed"
CORE_NET_SHA="$(shasum -a 256 "$ART/netlists/hv_core.net.json" | awk '{print $1}')"
[ "$CORE_NET_SHA" = "aecf1cbf43338e29709f19aca7f7c3fed2a63c267d96ea64068b5343182e038c" ] || fail "hv_core netlist sha256 $CORE_NET_SHA changed"
count_has "$ART/netlists/hv_core.net.json" '"garbage_bits_max": 0' 3
count_has "$ART/netlists/hv_core.net.json" '"landauer_floor_joules": 0.0' 3
read -r C_FNS C_GATES C_MAX <<< "$(awk -F'[: ,]+' '/^      "gates": [0-9]+,$/ {v=$3; gsub(/,/,"",v); s+=v; n++; if(v>m)m=v} END{print n, s, m}' "$ART/netlists/hv_core.net.json")"
[ "$C_FNS" = "3" ] || fail "hv_core netlist functions $C_FNS, expected 3"
[ "$C_GATES" = "8771" ] || fail "hv_core netlist total gates $C_GATES, expected 8771"
[ "$C_MAX" = "3496" ] || fail "hv_core netlist max gates $C_MAX, expected 3496"

"$COYOTE" rev_emit src/hv_ticks.cy --json > build/hv_ticks.net.json 2> "$ART/logs/hv_ticks_rev_emit.err" || fail "rev_emit hv_ticks failed"
TICKS_NET_SHA="$(shasum -a 256 build/hv_ticks.net.json | awk '{print $1}')"
[ "$TICKS_NET_SHA" = "64079cfab8a6dfae34b5f419ea7ec62094bc2880f947a0ebeb9d6ce63a93a7c4" ] || fail "hv_ticks netlist sha256 $TICKS_NET_SHA changed"
count_has build/hv_ticks.net.json '"garbage_bits_max": 0' 517
count_has build/hv_ticks.net.json '"landauer_floor_joules": 0.0' 517
read -r T_FNS T_GATES T_MAX <<< "$(awk -F'[: ,]+' '/^      "gates": [0-9]+,$/ {v=$3; gsub(/,/,"",v); s+=v; n++; if(v>m)m=v} END{print n, s, m}' build/hv_ticks.net.json)"
[ "$T_FNS" = "517" ] || fail "hv_ticks netlist functions $T_FNS, expected 517"
[ "$T_GATES" = "2072501" ] || fail "hv_ticks netlist total gates $T_GATES, expected 2072501"
[ "$T_MAX" = "5431" ] || fail "hv_ticks netlist max gates $T_MAX, expected 5431"
TICKS_NET_BYTES="$(wc -c < build/hv_ticks.net.json | tr -d ' ')"
[ "$TICKS_NET_BYTES" = "400488684" ] || fail "hv_ticks netlist bytes $TICKS_NET_BYTES, expected 400488684"
if grep -Eq '"garbage_bits_max": [1-9]' "$ART/netlists/hv_core.net.json" build/hv_ticks.net.json; then
  fail "nonzero garbage_bits_max in an emitted netlist"
fi
cat > "$ART/netlists/hv_ticks.summary.json" <<EOF
{
  "spec": "revhypervisor-netlist-summary/0.1",
  "file": "src/hv_ticks.cy",
  "functions": $T_FNS,
  "total_gates": $T_GATES,
  "max_gates": $T_MAX,
  "garbage_bits_max": 0,
  "landauer_floor_joules": 0.0,
  "netlist_bytes": $TICKS_NET_BYTES,
  "netlist_sha256": "$TICKS_NET_SHA",
  "note": "full 400 MB per-tick netlist streamed to build/ and pinned by sha256; not kept in artifacts"
}
EOF
rm -f build/hv_ticks.net.json
"$COYOTE" therm src/hv_core.cy > "$ART/logs/therm_core.log" 2>&1 || fail "therm hv_core failed"
has "$ART/logs/therm_core.log" "gates 8771  garbage 0 bits  Landauer 0.000e0 J"
has "$ART/logs/therm_core.log" "✓ pass — every declared thermodynamic bound holds"
"$COYOTE" therm src/hv_ticks.cy > "$ART/logs/therm_ticks.log" 2>&1 || fail "therm hv_ticks failed"
has "$ART/logs/therm_ticks.log" "gates 2072501  garbage 0 bits  Landauer 0.000e0 J"
has "$ART/logs/therm_ticks.log" "✓ pass — every declared thermodynamic bound holds"
echo "PASS rev_emit + therm · core 3 netlists / 8,771 gates · ticks 517 netlists / 2,072,501 gates · garbage 0 · Landauer 0.0 J"

echo "== all-input proofs + C11 checker =="
"$COYOTE" prove src/hv_core.cy --fn op_core -o "$ART/proofs/op_core.proof.json" > "$ART/logs/prove_op_core.log" 2>&1 || fail "prove op_core failed"
has "$ART/logs/prove_op_core.log" "netlist 3496 gates · 1152 wires · 192 input bits"
has "$ART/logs/prove_op_core.log" "miter 5462 vars · 19143 clauses"
has "$ART/logs/prove_op_core.log" "rup kernel: proof checked (6568 lemmas, 414245 propagations)"
has "$ART/logs/prove_op_core.log" "✓ theorem equiv_forward"
has "$ART/logs/prove_op_core.log" "✓ theorem reversing_restores_every_wire"
has "$ART/logs/prove_op_core.log" "✓ pass — machine-checked for all inputs"
"$COYOTE" prove src/hv_core.cy --fn op_core --check "$ART/proofs/op_core.proof.json" > "$ART/logs/prove_op_core_check.log" 2>&1 || fail "prove --check op_core failed"
has "$ART/logs/prove_op_core_check.log" "✓ pass — machine-checked for all inputs"
"$C11" "$ART/proofs/op_core.proof.json" > "$ART/logs/c11_verify_core.log" 2>&1 || fail "C11 checker rejected op_core proof"
has "$ART/logs/c11_verify_core.log" "PASS verify_proof: op_core · src/hv_core.cy"
has "$ART/logs/c11_verify_core.log" "rup: proof checked (6568 lemmas, 7455 propagations)"
has "$ART/logs/c11_verify_core.log" "gates: 3496 valid involutions over 1152 wires"
has "$ART/logs/c11_verify_core.log" "theorems: equiv_forward, reversing_restores_every_wire"

"$COYOTE" prove src/hv_core.cy --fn op_handoff -o "$ART/proofs/op_handoff.proof.json" > "$ART/logs/prove_op_handoff.log" 2>&1 || fail "prove op_handoff failed"
has "$ART/logs/prove_op_handoff.log" "netlist 3492 gates · 1152 wires · 192 input bits"
has "$ART/logs/prove_op_handoff.log" "miter 5422 vars · 18999 clauses"
has "$ART/logs/prove_op_handoff.log" "rup kernel: proof checked (6301 lemmas, 400478 propagations)"
has "$ART/logs/prove_op_handoff.log" "✓ theorem equiv_forward"
has "$ART/logs/prove_op_handoff.log" "✓ theorem reversing_restores_every_wire"
has "$ART/logs/prove_op_handoff.log" "✓ pass — machine-checked for all inputs"
"$COYOTE" prove src/hv_core.cy --fn op_handoff --check "$ART/proofs/op_handoff.proof.json" > "$ART/logs/prove_op_handoff_check.log" 2>&1 || fail "prove --check op_handoff failed"
has "$ART/logs/prove_op_handoff_check.log" "✓ pass — machine-checked for all inputs"
"$C11" "$ART/proofs/op_handoff.proof.json" > "$ART/logs/c11_verify_handoff.log" 2>&1 || fail "C11 checker rejected op_handoff proof"
has "$ART/logs/c11_verify_handoff.log" "PASS verify_proof: op_handoff · src/hv_core.cy"
has "$ART/logs/c11_verify_handoff.log" "rup: proof checked (6301 lemmas, 7188 propagations)"
has "$ART/logs/c11_verify_handoff.log" "gates: 3492 valid involutions over 1152 wires"
has "$ART/logs/c11_verify_handoff.log" "theorems: equiv_forward, reversing_restores_every_wire"

# negative: truncated proof must be rejected
head -c 580000 "$ART/proofs/op_core.proof.json" > build/trunc.proof.json
if "$C11" build/trunc.proof.json > "$ART/logs/c11_truncated.log" 2>&1; then
  fail "C11 checker accepted a truncated proof"
fi
has "$ART/logs/c11_truncated.log" "FAIL verify_proof"
echo "PASS prove · op_core (2^192) + op_handoff (2^192) · C11 PASS · truncated proof rejected"

echo "== translation validation =="
"$COYOTE" xlate src/hv_core.cy --json > "$ART/xlate.json" 2> "$ART/logs/xlate.err" || fail "xlate hv_core failed"
has "$ART/xlate.json" '"held": true'
has "$ART/xlate.json" '"digest_ok": true'
has "$ART/xlate.json" '"name": "op_core"'
has "$ART/xlate.json" '"name": "op_handoff"'
has "$ART/xlate.json" '"name": "enc_guest"'
count_has "$ART/xlate.json" '"cases": 56' 3
"$COYOTE" xlate src/hv_core.cy --netlist "$ART/netlists/hv_core.net.json" --json > "$ART/xlate_netlist.json" 2> "$ART/logs/xlate_netlist.err" || fail "xlate supply-chain mode failed"
has "$ART/xlate_netlist.json" '"held": true'
has "$ART/xlate_netlist.json" '"digest_ok": true'
count_has "$ART/xlate_netlist.json" '"artifact": true' 3
# negative: tampered netlist artifact must fail digest + refinement
cp "$ART/netlists/hv_core.net.json" build/bad.net.json
perl -0pi -e 's/"c",\n          0,\n          192/"n",\n          0/' build/bad.net.json
cmp -s "$ART/netlists/hv_core.net.json" build/bad.net.json && fail "netlist tamper did not change the artifact"
if "$COYOTE" xlate src/hv_core.cy --netlist build/bad.net.json --json > "$ART/logs/xlate_bad.json" 2> "$ART/logs/xlate_bad.err"; then
  fail "xlate accepted a tampered netlist"
fi
has "$ART/logs/xlate_bad.json" '"digest_ok": false'
has "$ART/logs/xlate_bad.json" '"held": false'
echo "PASS xlate · 3 functions × 56 cases · source and netlist · tampered netlist rejected"

echo "== encrypted reversible guest (enc_rev) =="
"$COYOTE" enc_rev src/hv_core.cy --fn enc_guest --json > "$ART/enc_guest.json" 2> "$ART/logs/enc.err" || fail "enc_rev failed"
has "$ART/enc_guest.json" '"faithful":true'
has "$ART/enc_guest.json" '"inverse_labels":true'
has "$ART/enc_guest.json" '"valid_label_collisions":0'
has "$ART/enc_guest.json" '"checked":18824'
has "$ART/enc_guest.json" '"label_bits":128'
has "$ART/enc_guest.json" '"table_entries":18824'
has "$ART/enc_guest.json" '"gates":1783'
has "$ART/enc_guest.json" '"wires":704'
has "$ART/enc_guest.json" '"mode":"enc_rev"'
echo "PASS enc_rev · enc_guest faithful=true inverse_labels=true wrong-key collisions=0"

echo "== revtrain =="
"$COYOTE" revtrain src/hv_core.cy --fn op_core --steps 32 > "$ART/logs/revtrain_core.log" 2>&1 || fail "revtrain op_core failed"
has "$ART/logs/revtrain_core.log" "chain 32, tape 32 ctx, recovered bit-exact"
has "$ART/logs/revtrain_core.log" "gates 8771  garbage 0 bits  Landauer 0.000e0 J"
has "$ART/logs/revtrain_core.log" "✓ pass — the training run is a bijection"
"$COYOTE" revtrain src/hv_ticks.cy --fn tick_005 --steps 256 > "$ART/logs/revtrain_tick005.log" 2>&1 || fail "revtrain tick_005 failed"
has "$ART/logs/revtrain_tick005.log" "chain 256, tape 0 ctx, recovered bit-exact"
has "$ART/logs/revtrain_tick005.log" "gates 2072501  garbage 0 bits  Landauer 0.000e0 J"
has "$ART/logs/revtrain_tick005.log" "✓ pass — the training run is a bijection"
echo "PASS revtrain · 32-step core chain + 256-step tick_005 chain · bit-exact"

echo "== adiabatic energy model =="
"$COYOTE" adiabatic src/hv_core.cy --json > "$ART/adiabatic_core.json" 2> "$ART/logs/adi_core.err" || fail "adiabatic hv_core failed"
"$COYOTE" adiabatic src/hv_ticks.cy --json > "$ART/adiabatic_ticks.json" 2> "$ART/logs/adi_ticks.err" || fail "adiabatic hv_ticks failed"
has "$ART/adiabatic_core.json" '"file": "src/hv_core.cy"'
count_has "$ART/adiabatic_core.json" '"recovery": 4.963836284937768' 1
count_has "$ART/adiabatic_ticks.json" '"name": "tick_' 512
has "$ART/adiabatic_ticks.json" '"file": "src/hv_ticks.cy"'
has "$ART/adiabatic_ticks.json" '"recovery"'
echo "PASS adiabatic · recovery factors emitted for hv_core (3 fns) and hv_ticks (512 ticks + 5 fault kernels)"

echo "== live loopback four-guest RPC =="
./build/hv_shell rpc --root "$ROOT" --out "$ART" > "$ART/logs/rpc_cmd.log" 2>&1 || fail "hv_shell rpc failed"
has "$ART/logs/rpc_cmd.log" "PASS rpc · live loopback TCP · 4 guests · 12 session messages"
has "$ART/logs/rpc.log" "live loopback TCP RPC · addr=127.0.0.1 (ephemeral port)"
has "$ART/logs/rpc.log" "roles=GuestA,GuestB,GuestC,GuestD · messages=12"
has "$ART/logs/rpc.log" "host_sha256=963b81440b1a10d3718a4f149836cf507365c2239b5468eb3832d087576b69bd"
has "$ART/logs/rpc.log" "nonce=rh2-f8643d8f321f9d85 · guest_bytes=524"
need "$ART/guest_rpc_trace.jsonl"
TRACE_SHA="$(shasum -a 256 "$ART/guest_rpc_trace.jsonl" | awk '{print $1}')"
[ "$TRACE_SHA" = "399720bf8687e74534615b727adca44075fef2de2b47288842e1827ac92754cd" ] || fail "guest_rpc_trace.jsonl sha256 $TRACE_SHA changed"
cmp -s src/guest_rpc_trace.jsonl "$ART/guest_rpc_trace.jsonl" || fail "src and artifacts guest_rpc_trace.jsonl differ"
TRACE_LINES="$(wc -l < "$ART/guest_rpc_trace.jsonl" | tr -d ' ')"
[ "$TRACE_LINES" = "12" ] || fail "guest_rpc_trace.jsonl has $TRACE_LINES lines, expected 12"
has "$ART/guest_rpc.mps" "roles Host, GuestA, GuestB, GuestC, GuestD"
echo "PASS rpc · loopback 127.0.0.1 · 4 guests · 12 messages · trace sha256 $TRACE_SHA"

echo "== session types over the guest RPC =="
"$COYOTE" sessions src/guest_rpc.mps --trace src/guest_rpc_trace.jsonl > "$ART/logs/sessions.log" 2>&1 || fail "sessions check failed"
has "$ART/logs/sessions.log" "session GuestRpc · roles: GuestA, GuestB, GuestC, GuestD, Host"
has "$ART/logs/sessions.log" "trace 12 messages · must complete"
has "$ART/logs/sessions.log" "consumed 12/12"
count_has "$ART/logs/sessions.log" "consumed 3/3" 4
has "$ART/logs/sessions.log" "✓ pass — well-formed, projectable, and (if traced) conforming"
# negative: truncated trace must fail
head -n 11 src/guest_rpc_trace.jsonl > build/bad_trace.jsonl
if "$COYOTE" sessions src/guest_rpc.mps --trace build/bad_trace.jsonl > "$ART/logs/sessions_bad.log" 2>&1; then
  fail "sessions accepted a truncated trace"
fi
has "$ART/logs/sessions_bad.log" "session check failed"
echo "PASS sessions · GuestRpc well-formed, projectable, trace 12/12 · truncated trace rejected"

echo "== noninterference =="
"$COYOTE" flow src/hv_guard.cy > "$ART/logs/flow.log" 2>&1 || fail "flow check failed"
has "$ART/logs/flow.log" "✓ no secret crosses the observable boundary"
has "$ART/logs/flow.log" "releases: tenant_ok"
has "$ART/logs/flow.log" "✓ pass — internals are noninterfering with the observable boundary"
echo "PASS flow · secret tenant key stays internal; audited release tenant_ok"

echo "== proof-carrying certificates =="
"$COYOTE" certify src/hv_core.cy -o "$ART/certs/hv_core.cert.json" > "$ART/logs/cert_core.log" 2>&1 || fail "certify hv_core failed"
has "$ART/logs/cert_core.log" "✓ certified"
CLAIMS="$(grep -cE '^  [a-z_]+: ' "$ART/logs/cert_core.log" || true)"
HELD="$(grep -cE '^  [a-z_]+: held$' "$ART/logs/cert_core.log" || true)"
[ "$CLAIMS" = "17" ] || fail "hv_core certify printed $CLAIMS claims, expected 17"
[ "$HELD" = "17" ] || fail "hv_core certify held $HELD/17 claims"
if grep -Eq ': (failed|violated|unproven|unheld)' "$ART/logs/cert_core.log"; then fail "hv_core certify has a non-held claim"; fi
has "$ART/certs/hv_core.cert.json" '"verdict": "CERTIFIED"'
"$COYOTE" certify src/hv_core.cy --check "$ART/certs/hv_core.cert.json" > "$ART/logs/cert_core_check.log" 2>&1 || fail "certify --check hv_core failed"
has "$ART/logs/cert_core_check.log" '"verdict": "CERTIFIED"'
"$COYOTE" certify src/hv_guard.cy -o "$ART/certs/hv_guard.cert.json" > "$ART/logs/cert_guard.log" 2>&1 || fail "certify hv_guard failed"
has "$ART/logs/cert_guard.log" "✓ certified"
HELD_G="$(grep -cE '^  [a-z_]+: held$' "$ART/logs/cert_guard.log" || true)"
[ "$HELD_G" = "17" ] || fail "hv_guard certify held $HELD_G/17 claims"
has "$ART/certs/hv_guard.cert.json" '"verdict": "CERTIFIED"'
echo "PASS certify · hv_core 17/17 held + re-checked CERTIFIED · hv_guard 17/17 held"

echo "== hypervisor shell: four scenarios, fault, rewind, receipts =="
COYOTE="$COYOTE" ./build/hv_shell run --coyote "$COYOTE" --root "$ROOT" --out "$ART" > "$ART/logs/hv_shell.log" 2>&1 || fail "hv_shell run failed"
has "$ART/logs/hv_shell.log" "PASS mem_flip · bad_tick 137 · first_violation 137 · rewind 375 ticks"
has "$ART/logs/hv_shell.log" "PASS reg_tamper · bad_tick 224 · first_violation 224 · rewind 288 ticks"
has "$ART/logs/hv_shell.log" "PASS guard_flip · bad_tick 331 · first_violation 331 · rewind 181 ticks"
has "$ART/logs/hv_shell.log" "PASS double_fault · bad_tick 97 · first_violation 97 · rewind 415 ticks"
has "$ART/logs/hv_shell.log" "4 scenarios · 64/64 checks"
has "$ART/logs/hv_shell.log" "✓ hv_shell pass — 4 scenarios · 512 ticks · 52 fields · rewind restores the pre-fault state bit-exact"
has "$ART/receipts.json" '"spec": "revhypervisor-receipts/0.2"'
has "$ART/receipts.json" '"tenants": 4'
has "$ART/receipts.json" '"ticks": 512'
has "$ART/receipts.json" '"state_fields": 52'
has "$ART/receipts.json" '"state_bytes": 416'
has "$ART/receipts.json" '"state_bits": 3328'
has "$ART/receipts.json" '"context_words_per_tick": 5'
has "$ART/receipts.json" '"tape_bytes": 20480'
has "$ART/receipts.json" '"snapshot_bytes_for_all_ticks": 212992'
has "$ART/receipts.json" '"scenarios_total": 4'
has "$ART/receipts.json" '"scenarios_passed": 4'
has "$ART/receipts.json" '"checks_total": 64'
has "$ART/receipts.json" '"checks_passed": 64'
has "$ART/receipts.json" '"all_ok": true'
has "$ART/receipts.json" '"name": "mem_flip"'
has "$ART/receipts.json" '"name": "reg_tamper"'
has "$ART/receipts.json" '"name": "guard_flip"'
has "$ART/receipts.json" '"name": "double_fault"'
has "$ART/receipts.json" '"first_violation_tick": 137'
has "$ART/receipts.json" '"first_violation_tick": 224'
has "$ART/receipts.json" '"first_violation_tick": 331'
has "$ART/receipts.json" '"first_violation_tick": 97'
has "$ART/receipts.json" '"rewind_uncall_ticks": 375'
has "$ART/receipts.json" '"rewind_uncall_ticks": 288'
has "$ART/receipts.json" '"rewind_uncall_ticks": 181'
has "$ART/receipts.json" '"rewind_uncall_ticks": 415'
has "$ART/receipts.json" '"pre_fault": "4e6efe23f951fffa769dfbcbf2ef32b83364b7c214c36288e3c541593234a22b"'
has "$ART/receipts.json" '"pre_fault": "9f4d49f8dea532e6e6207a357667096179d841f94a1e8c7110a6abeebed64d13"'
has "$ART/receipts.json" '"pre_fault": "47c14d43fa7d6821d425b2adbc778ec4331b3795bec57e7ee79399f5fed8d801"'
has "$ART/receipts.json" '"pre_fault": "afa46bf9f7d6992e3e50b126823a405852d631c252367689df616c3b905ef150"'
count_has "$ART/receipts.json" '"initial": "963b81440b1a10d3718a4f149836cf507365c2239b5468eb3832d087576b69bd"' 4
if grep -Eq '"all_ok": false' "$ART/receipts.json"; then fail "receipts.json has a false all_ok"; fi
read -r HASH_BLOCKS HASH_BAD <<< "$(awk '
BEGIN { blocks=0; bad=0 }
function val(line){ sub(/^[^:]*: "/,"",line); sub(/".*$/,"",line); return line }
/"hashes": \{/ { inh=1; delete h; next }
inh && /"after_all":/ { h["after_all"]=val($0); next }
inh && /"after_roundtrip":/ { h["after_roundtrip"]=val($0); next }
inh && /"initial":/ { h["initial"]=val($0); next }
inh && /"pre_fault":/ { h["pre_fault"]=val($0); next }
inh && /"rewind_all":/ { h["rewind_all"]=val($0); next }
inh && /"rewind_pre_fault":/ { h["rewind_pre_fault"]=val($0); next }
inh && /^      \},/ {
  if (h["initial"] != h["after_roundtrip"]) bad++;
  if (h["pre_fault"] != h["rewind_pre_fault"]) bad++;
  if (h["after_all"] != h["rewind_all"]) bad++;
  blocks++; inh=0;
}
END { print blocks, bad }
' "$ART/receipts.json")"
[ "$HASH_BLOCKS" = "4" ] && [ "$HASH_BAD" = "0" ] || fail "receipts hash invariants: blocks=$HASH_BLOCKS bad=$HASH_BAD"
# determinism: a second run produces a byte-identical receipts.json
cp "$ART/receipts.json" build/receipts.run1.json
COYOTE="$COYOTE" ./build/hv_shell run --coyote "$COYOTE" --root "$ROOT" --out "$ART" > "$ART/logs/hv_shell2.log" 2>&1 || fail "hv_shell second run failed"
cmp -s build/receipts.run1.json "$ART/receipts.json" || fail "receipts.json is not deterministic"
./build/hv_shell status --out "$ART" > "$ART/logs/hv_status.log" 2>&1 || fail "hv_shell status failed"
has "$ART/logs/hv_status.log" "PASS status · 4 scenarios · all_ok true"
./build/hv_shell verify --out "$ART" > "$ART/logs/hv_verify.log" 2>&1 || fail "hv_shell verify failed"
count_has "$ART/logs/hv_verify.log" "PASS verify " 4
has "$ART/logs/hv_verify.log" "✓ hv_shell verify pass — 4 scenarios recomputed from tapes match receipts.json"

# negative: tampered tape must fail verify
rm -rf build/negart
mkdir -p build/negart
cp -R "$ART/scenarios" build/negart/scenarios
cp "$ART/receipts.json" build/negart/receipts.json
awk -F'\t' 'BEGIN{OFS="\t"} $1=="1" {$3="sub_reg"} {print}' build/negart/scenarios/mem_flip/tape.tsv > build/negart/tmp.tsv
mv build/negart/tmp.tsv build/negart/scenarios/mem_flip/tape.tsv
cmp -s "$ART/scenarios/mem_flip/tape.tsv" build/negart/scenarios/mem_flip/tape.tsv && fail "tape tamper did not change the tape"
if ./build/hv_shell verify --out build/negart > "$ART/logs/verify_bad.log" 2>&1; then
  fail "hv_shell verify accepted a tampered tape"
fi
has "$ART/logs/verify_bad.log" "hv_shell FAIL: mem_flip: receipts missing"
echo "PASS hv_shell · 4 scenarios × 16 checks = 64/64 · rewind hashes match pre-fault · deterministic receipts · tampered tape rejected"

echo "== negative: tampered tick kernel must mis-rewind =="
awk '
/^rev host fn tick_012\(/ {intick=1}
/^rev host fn / && $0 !~ /^rev host fn tick_012\(/ {intick=0}
{ if (intick && $0 == "    a2 += 4;") { print "    a2 += 5;"; next } print }
' src/hv_ticks.cy > build/hv_ticks.cy
cmp -s src/hv_ticks.cy build/hv_ticks.cy && fail "tick tamper did not change hv_ticks.cy"
cp src/scenario_mem_flip_rewind.cy build/scenario_mem_flip_rewind.cy
"$COYOTE" run build/scenario_mem_flip_rewind.cy --cpu > "$ART/logs/tampered_rewind.log" 2>&1 || fail "tampered rewind program failed to run"
TAM_NUM="$(awk '/^S /{n++; if(n==2){sub(/^S /,""); print; exit}}' "$ART/logs/tampered_rewind.log")"
ORIG_NUM="$(awk '/^S /{sub(/^S /,""); print; exit}' "$ART/logs/prefix_run.log")"
[ -n "$TAM_NUM" ] || fail "no tampered rewind state"
[ -n "$ORIG_NUM" ] || fail "no original pre-fault state"
TAM_H="$(printf '%s' "$TAM_NUM" | shasum -a 256 | awk '{print $1}')"
ORIG_H="$(printf '%s' "$ORIG_NUM" | shasum -a 256 | awk '{print $1}')"
[ "$TAM_H" != "$ORIG_H" ] || fail "tampered tick still produced the correct pre-fault state"
echo "PASS negative tamper · tampered tick_012 rewind hash $TAM_H != expected $ORIG_H"

echo "== fuzz: deterministic model fuzzer (24 cases) =="
./build/hv_shell fuzz --out "$ART" --cases 24 > "$ART/logs/fuzz.log" 2>&1 || fail "hv_shell fuzz failed"
has "$ART/logs/fuzz.log" "PASS fuzz · 24 cases · seed 1592594996 · monitor/roundtrip/rewind/tamper 24/24 · digest f264f79597000ffd8dc6f0244fd9422d6e72b138b2414b8b387efd6d39fd3441"
has "$ART/fuzz.json" '"spec": "revhypervisor-fuzz/0.2"'
has "$ART/fuzz.json" '"seed": 1592594996'
has "$ART/fuzz.json" '"cases": 24'
has "$ART/fuzz.json" '"tape_ticks_per_case": 64'
has "$ART/fuzz.json" '"monitor": 24'
has "$ART/fuzz.json" '"roundtrip": 24'
has "$ART/fuzz.json" '"rewind": 24'
has "$ART/fuzz.json" '"tamper": 24'
has "$ART/fuzz.json" '"failures": 0'
has "$ART/fuzz.json" '"digest_sha256": "f264f79597000ffd8dc6f0244fd9422d6e72b138b2414b8b387efd6d39fd3441"'
has "$ART/fuzz.json" '"all_ok": true'
cp "$ART/fuzz.json" build/fuzz1.json
./build/hv_shell fuzz --out "$ART" --cases 24 > "$ART/logs/fuzz2.log" 2>&1 || fail "hv_shell fuzz second run failed"
cmp -s build/fuzz1.json "$ART/fuzz.json" || fail "fuzz.json is not deterministic"
echo "PASS fuzz · 24 cases × monitor/roundtrip/rewind/tamper = 96/96 · failures 0 · deterministic digest f264f795…"

echo "== bench: oracle forward+rewind throughput =="
./build/hv_shell bench --out "$ART" --iters 200 > "$ART/logs/bench.log" 2>&1 || fail "hv_shell bench failed"
has "$ART/logs/bench.log" "PASS bench · 200 passes · 204800 tick calls"
has "$ART/bench.json" '"spec": "revhypervisor-bench/0.2"'
has "$ART/bench.json" '"ticks_per_direction": 512'
has "$ART/bench.json" '"ticks_per_pass": 1024'
has "$ART/bench.json" '"passes": 200'
has "$ART/bench.json" '"tick_calls": 204800'
has "$ART/bench.json" '"state_fields": 52'
has "$ART/bench.json" '"state_bits": 3328'
has "$ART/bench.json" '"state_bytes": 416'
has "$ART/bench.json" '"tape_bytes": 20480'
has "$ART/bench.json" '"snapshot_bytes_for_all_ticks": 212992'
has "$ART/bench.json" '"tape_to_snapshot_ratio": "10.40"'
has "$ART/bench.json" '"sink": 0'
TICKS_PER_SEC="$(grep -o '"ticks_per_second": [0-9.]*' "$ART/bench.json" | awk '{print $2}')"
NS_PER_TICK="$(grep -o '"ns_per_tick": [0-9.]*' "$ART/bench.json" | awk '{print $2}')"
[ -n "$TICKS_PER_SEC" ] || fail "bench.json missing ticks_per_second"
[ -n "$NS_PER_TICK" ] || fail "bench.json missing ns_per_tick"
awk -v r="$TICKS_PER_SEC" 'BEGIN { exit !(r+0 > 0) }' || fail "bench throughput not positive: $TICKS_PER_SEC"
awk -v n="$NS_PER_TICK" 'BEGIN { exit !(n+0 > 0) }' || fail "bench ns_per_tick not positive: $NS_PER_TICK"
echo "PASS bench · 200 passes · 204800 tick calls · measured $TICKS_PER_SEC ticks/s · $NS_PER_TICK ns/tick (timing file excluded from SHA pins)"

echo "== checksums =="
rm -rf build/trunc.proof.json build/bad.net.json build/hv_ticks.cy build/scenario_mem_flip_rewind.cy build/receipts.run1.json build/fuzz1.json build/gen1.sha build/gen2.sha build/negart build/bad_trace.jsonl
(
  cd "$ART"
  find . -type f ! -name SHA256SUMS ! -name timings.json ! -name bench.json \
    ! -path './logs/bench.log' ! -path './logs/sha256_check.log' -print | sort | while IFS= read -r f; do
    shasum -a 256 "$f"
  done > SHA256SUMS
  shasum -a 256 -c SHA256SUMS > logs/sha256_check.log 2>&1
) || fail "SHA256SUMS check failed"
echo "PASS SHA256SUMS · $(wc -l < "$ART/SHA256SUMS" | tr -d ' ') artifact files pinned"
echo "ALL REV-HYPERVISOR PROOFS PASSED"
