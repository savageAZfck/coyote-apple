#!/usr/bin/env bash
# Fail-closed proof harness for RevMachine (schema revmachine.v1).
# Every claim in README.md is produced by a command below and checked.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
BIN="$ROOT/build/revmachine"
C11="$ROOT/tools/verify_proof_c11"
ART="$ROOT/artifacts"
NEG="$ROOT/build/neg.log"
PROGS="fib checksum mulconst arx mixer fold permnet"
ALL_SRCS="core isa_core machine_fib machine_checksum machine_mulconst machine_arx machine_mixer machine_fold machine_permnet"
Z16="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0"
Z8="0 0 0 0 0 0 0 0"

rm -rf "$ART"
mkdir -p "$ART/logs" "$ART/nets" "$ART/proofs" "$ART/certs" "$ROOT/build"

fail() { echo "FAIL: $*" >&2; exit 1; }
need() { [ -s "$1" ] || fail "missing or empty file: $1"; }
has() {
  local f="$1" txt="$2"
  need "$f"
  grep -Fq -- "$txt" "$f" || fail "missing '$txt' in $f"
}
line() {
  local f="$1" txt="$2"
  need "$f"
  grep -Fxq -- "$txt" "$f" || fail "missing exact line '$txt' in $f"
}
field_json() {
  local f="$1" key="$2"
  need "$f"
  grep -m1 "\"$key\":" "$f" | sed -E 's/.*"'"$key"'": *"?([^",}]+)"?.*/\1/' | tr -d ' '
}
expect_fail() {
  local desc="$1"; shift
  if "$@" >"$NEG" 2>&1; then
    fail "$desc (command unexpectedly succeeded)"
  fi
  echo "PASS negative: $desc"
}
sha_of() { shasum -a 256 "$1" | awk '{print $1}'; }

[ -x "$COYOTE" ] || fail "coyote-apple binary not executable: $COYOTE"
[ -x "$BIN" ]    || fail "build/revmachine missing — run make build"
[ -x "$C11" ]    || fail "tools/verify_proof_c11 missing"

echo "== CLI surface and unit-test binary presence"
"$BIN" --help > "$ART/logs/help.log" 2>&1 || fail "revmachine --help failed"
has "$ART/logs/help.log" "revmachine — reversible machine assembler"
has "$ART/logs/help.log" "revmachine fuzz"
has "$ART/logs/help.log" "revmachine bench"
[ -x "$ROOT/build/revmachine_tests" ] || fail "build/revmachine_tests missing — run make test"

echo "== assembler / generator determinism and JSON receipts"
for p in $PROGS; do
  "$BIN" gen "programs/$p.asm" "build/regen_$p.cy" --json > "$ART/logs/gen_$p.json" \
    || fail "revmachine gen --json failed for $p"
  need "src/machine_$p.cy"
  cmp -s "src/machine_$p.cy" "build/regen_$p.cy" \
    || fail "generated src/machine_$p.cy does not match programs/$p.asm"
  has "$ART/logs/gen_$p.json" '"schema_version":"revmachine.v1"'
  has "$ART/logs/gen_$p.json" '"fields":80'
  has "$ART/logs/gen_$p.json" "\"program\":\"$p\""
  ins="$(field_json "$ART/logs/gen_$p.json" instructions)"
  [[ "$ins" =~ ^[0-9]+$ ]] && [ "$ins" -gt 0 ] || fail "bad instruction count for $p"
  "$BIN" check "programs/$p.asm" --json > "$ART/logs/checkasm_$p.json" \
    || fail "revmachine check --json failed for $p"
  has "$ART/logs/checkasm_$p.json" '"fields":80'
  has "$ART/logs/checkasm_$p.json" "\"program\":\"$p\""
  echo "PASS gen+check $p instructions=$ins"
done
"$BIN" disasm programs/permnet.asm > "$ART/logs/disasm_permnet.log" \
  || fail "disasm failed"
has "$ART/logs/disasm_permnet.log" "program permnet"
has "$ART/logs/disasm_permnet.log" "  seed:"
has "$ART/logs/disasm_permnet.log" "  network:"
has "$ART/logs/disasm_permnet.log" "  finish:"
echo "PASS disasm permnet (labels and macro expansion)"

echo "== machine programs: check / run / reference parity / un-boot (16 regs + 64 mem)"
for p in $PROGS; do
  src="src/machine_$p.cy"
  "$COYOTE" check "$src" > "$ART/logs/check_$p.log" 2>&1 || fail "check failed for $src"
  has "$ART/logs/check_$p.log" "checked"
  echo "PASS check $src"

  "$COYOTE" run "$src" --cpu > "build/run_$p.log" 2>&1 || fail "run failed for $src"
  "$BIN" eval "programs/$p.asm" > "$ART/logs/eval_$p.log" 2>&1 \
    || fail "reference interpreter failed for $p"
  grep -E '^(result |state |unboot diff)' "build/run_$p.log" > "build/run_$p.filtered"
  diff -u "$ART/logs/eval_$p.log" "build/run_$p.filtered" \
    || fail "VM output and reference interpreter disagree for $src"
  line "build/run_$p.filtered" "unboot diff = 0"
  line "build/run_$p.filtered" "state unboot regs = $Z16"
  for b in 0 1 2 3 4 5 6 7; do
    line "build/run_$p.filtered" "state unboot mem$b = $Z8"
  done
  echo "PASS run+unboot $src (VM == reference, all 80 words restored)"

  "$COYOTE" run "$src" --cpu > "build/run_${p}_b.log" 2>&1 || fail "rerun failed for $src"
  grep -E '^(result |state |unboot diff)' "build/run_${p}_b.log" > "build/run_${p}_b.filtered"
  cmp -s "build/run_$p.filtered" "build/run_${p}_b.filtered" \
    || fail "nondeterministic run output for $src"
done

echo "== reversibility gate on all kernels"
for tag in $ALL_SRCS; do
  src="src/$tag.cy"
  "$COYOTE" revcheck "$src" > "$ART/logs/revcheck_$tag.log" 2>&1 || fail "revcheck failed for $src"
  has "$ART/logs/revcheck_$tag.log" "✓ pass — inv∘f = id on every rev pair"
  has "$ART/logs/revcheck_$tag.log" "max|Δ| 0.000000"
  echo "PASS revcheck $src"
done

echo "== gate netlists (zero garbage) and thermodynamic budgets"
for p in $PROGS; do
  src="src/machine_$p.cy"
  "$COYOTE" rev_emit "$src" --json > "build/emit_$p.net.json" 2> "$ART/logs/emit_$p.err" \
    || fail "rev_emit failed for $src"
  need "build/emit_$p.net.json"
  has "build/emit_$p.net.json" '"garbage_bits_max": 0'
  if grep -Eq '"garbage_bits_max": [1-9]' "build/emit_$p.net.json"; then
    fail "nonzero garbage_bits_max for $p"
  fi
  has "build/emit_$p.net.json" '"landauer_floor_joules": 0.0'
  gates="$(field_json "build/emit_$p.net.json" gates)"
  [[ "$gates" =~ ^[0-9]+$ ]] && [ "$gates" -gt 0 ] || fail "cannot parse gates for $p"
  json_sha="$(sha_of "build/emit_$p.net.json")"
  gzip -n -c "build/emit_$p.net.json" > "$ART/nets/machine_$p.net.json.gz"
  gz_sha="$(sha_of "$ART/nets/machine_$p.net.json.gz")"
  gz_bytes="$(wc -c < "$ART/nets/machine_$p.net.json.gz" | tr -d ' ')"
  ins="$(field_json "$ART/logs/gen_$p.json" instructions)"
  printf '{"schema_version":"revmachine.v1","kind":"net","program":"%s","file":"%s","instructions":%s,"fields":80,"gates":%s,"garbage_bits_max":0,"landauer_floor_joules":0.0,"json_sha256":"%s","gz_sha256":"%s","gz_bytes":%s}\n' \
    "$p" "$src" "$ins" "$gates" "$json_sha" "$gz_sha" "$gz_bytes" \
    > "$ART/nets/machine_$p.summary.json"
  rm -f "build/emit_$p.net.json"
  echo "PASS rev_emit $src gates=$gates garbage=0 landauer=0.0 gz_bytes=$gz_bytes"

  "$COYOTE" therm "$src" > "$ART/logs/therm_$p.log" 2>&1 || fail "therm failed for $src"
  has "$ART/logs/therm_$p.log" "garbage 0 bits"
  has "$ART/logs/therm_$p.log" "Landauer 0.000e0 J"
  has "$ART/logs/therm_$p.log" "✓ pass — every declared thermodynamic bound holds"
  echo "PASS therm $src"
done
for tag in core isa_core; do
  src="src/$tag.cy"
  "$COYOTE" rev_emit "$src" --json > "$ART/nets/$tag.net.json" 2> "$ART/logs/emit_$tag.err" \
    || fail "rev_emit failed for $src"
  has "$ART/nets/$tag.net.json" '"garbage_bits_max": 0'
  has "$ART/nets/$tag.net.json" '"landauer_floor_joules": 0.0'
  "$COYOTE" therm "$src" > "$ART/logs/therm_$tag.log" 2>&1 || fail "therm failed for $src"
  has "$ART/logs/therm_$tag.log" "garbage 0 bits"
  has "$ART/logs/therm_$tag.log" "Landauer 0.000e0 J"
  has "$ART/logs/therm_$tag.log" "✓ pass — every declared thermodynamic bound holds"
  echo "PASS rev_emit+therm $src"
done

echo "== core.cy: run, all-input proof, C11 re-check, xlate, enc_rev, certify"
"$COYOTE" run src/core.cy --cpu > "$ART/logs/run_core.log" 2>&1 || fail "core run failed"
has "$ART/logs/run_core.log" "roundtrip ok = 1"
has "$ART/logs/run_core.log" "t = -522495 1355701"
has "$ART/logs/run_core.log" "u = 1234567 -98765"
echo "PASS run src/core.cy (op_mix round trip)"
"$COYOTE" prove src/core.cy --fn op_mix -o "$ART/proofs/core.proof.json" \
  > "$ART/logs/proof_core.log" 2>&1 || fail "prove failed for op_mix"
has "$ART/logs/proof_core.log" "✓ rup kernel: proof checked"
has "$ART/logs/proof_core.log" "✓ theorem equiv_forward"
has "$ART/logs/proof_core.log" "✓ theorem reversing_restores_every_wire"
has "$ART/logs/proof_core.log" "✓ pass — machine-checked for all inputs"
need "$ART/proofs/core.proof.json"
echo "PASS prove op_mix (all 2^192 inputs)"
"$C11" "$ART/proofs/core.proof.json" > "$ART/logs/c11_core.log" 2>&1 \
  || fail "C11 proof checker rejected core.proof.json"
has "$ART/logs/c11_core.log" "PASS verify_proof: op_mix"
has "$ART/logs/c11_core.log" "theorems: equiv_forward, reversing_restores_every_wire"
echo "PASS C11 independent proof checker (core)"
"$COYOTE" xlate src/core.cy --fn op_mix > "$ART/logs/xlate_core.log" 2>&1 \
  || fail "xlate failed"
has "$ART/logs/xlate_core.log" "✓ pass — artifact refines source on every checked case"
"$COYOTE" xlate src/core.cy --fn op_mix --netlist "$ART/nets/core.net.json" \
  > "$ART/logs/xlate_core_artifact.log" 2>&1 || fail "xlate --netlist failed"
has "$ART/logs/xlate_core_artifact.log" "✓ pass — artifact refines source on every checked case"
echo "PASS xlate core (fresh emission and stored netlist)"
cp "$ART/nets/core.net.json" build/tamper_net.json
perl -0pi -e 's/"netlist_sha256": "[0-9a-f]{64}"/"netlist_sha256": "'"$(printf '0%.0s' {1..64})"'"/' build/tamper_net.json
expect_fail "tampered netlist digest rejected" \
  "$COYOTE" xlate src/core.cy --fn op_mix --netlist build/tamper_net.json
has "$NEG" "artifact digest does not match its gate list"
cp "$ART/nets/core.net.json" build/tamper_gates.json
perl -0pi -e 's/("gates_ir": \[)/${1}["n",0],/' build/tamper_gates.json
expect_fail "tampered gate list rejected" \
  "$COYOTE" xlate src/core.cy --fn op_mix --netlist build/tamper_gates.json
has "$NEG" "artifact digest does not match its gate list"
"$COYOTE" enc_rev src/core.cy --json > "$ART/nets/core.enc.json" 2> "$ART/logs/enc_core.err" \
  || fail "enc_rev failed for core"
has "$ART/nets/core.enc.json" '"faithful":true'
has "$ART/nets/core.enc.json" '"inverse_labels":true'
has "$ART/nets/core.enc.json" '"valid_label_collisions":0'
tbl="$(grep -m1 -oE '"table_entries":[0-9]+' "$ART/nets/core.enc.json" | head -n 1 | cut -d: -f2)"
chn="$(grep -m1 -oE '"wrong_key_probe":\{"checked":[0-9]+' "$ART/nets/core.enc.json" | grep -oE '[0-9]+$')"
[ -n "$tbl" ] && [ "$tbl" = "$chn" ] || fail "wrong-key probes $chn != table entries $tbl"
echo "PASS enc_rev core (faithful, inverse labels, $chn wrong-key probes, 0 collisions)"
"$COYOTE" certify src/core.cy -o "$ART/certs/core.cert.json" \
  > "$ART/logs/certify_core.log" 2>&1 || fail "certify failed for core"
has "$ART/logs/certify_core.log" "✓ certified"
has "$ART/certs/core.cert.json" '"verdict": "CERTIFIED"'
"$COYOTE" certify src/core.cy --check "$ART/certs/core.cert.json" \
  > "$ART/logs/certify_core_check.log" 2>&1 || fail "certify --check failed for core"
has "$ART/logs/certify_core_check.log" '"verdict": "CERTIFIED"'
echo "PASS certify core (CERTIFIED, re-derived by --check)"

echo "== isa_core.cy: extended ISA all-input proof + C11 + xlate + enc_rev + certify"
"$COYOTE" run src/isa_core.cy --cpu > "$ART/logs/run_isa_core.log" 2>&1 \
  || fail "isa_core run failed"
has "$ART/logs/run_isa_core.log" "roundtrip ok = 1"
has "$ART/logs/run_isa_core.log" "u = 1234567 -98765"
"$COYOTE" prove src/isa_core.cy --fn op_new -o "$ART/proofs/isa_core.proof.json" \
  > "$ART/logs/proof_isa_core.log" 2>&1 || fail "prove failed for op_new"
has "$ART/logs/proof_isa_core.log" "✓ rup kernel: proof checked"
has "$ART/logs/proof_isa_core.log" "✓ theorem equiv_forward"
has "$ART/logs/proof_isa_core.log" "✓ theorem reversing_restores_every_wire"
has "$ART/logs/proof_isa_core.log" "✓ pass — machine-checked for all inputs"
"$C11" "$ART/proofs/isa_core.proof.json" > "$ART/logs/c11_isa_core.log" 2>&1 \
  || fail "C11 proof checker rejected isa_core.proof.json"
has "$ART/logs/c11_isa_core.log" "PASS verify_proof: op_new"
echo "PASS prove op_new (all 2^192 inputs) + C11"
"$COYOTE" xlate src/isa_core.cy --fn op_new > "$ART/logs/xlate_isa_core.log" 2>&1 \
  || fail "xlate failed for isa_core"
has "$ART/logs/xlate_isa_core.log" "✓ pass — artifact refines source on every checked case"
"$COYOTE" xlate src/isa_core.cy --fn op_new --netlist "$ART/nets/isa_core.net.json" \
  > "$ART/logs/xlate_isa_core_artifact.log" 2>&1 || fail "xlate --netlist failed for isa_core"
has "$ART/logs/xlate_isa_core_artifact.log" "✓ pass — artifact refines source on every checked case"
echo "PASS xlate isa_core (fresh emission and stored netlist)"
"$COYOTE" enc_rev src/isa_core.cy --json > "$ART/nets/isa_core.enc.json" \
  2> "$ART/logs/enc_isa_core.err" || fail "enc_rev failed for isa_core"
has "$ART/nets/isa_core.enc.json" '"faithful":true'
has "$ART/nets/isa_core.enc.json" '"inverse_labels":true'
has "$ART/nets/isa_core.enc.json" '"valid_label_collisions":0'
tbl2="$(grep -m1 -oE '"table_entries":[0-9]+' "$ART/nets/isa_core.enc.json" | head -n 1 | cut -d: -f2)"
chn2="$(grep -m1 -oE '"wrong_key_probe":\{"checked":[0-9]+' "$ART/nets/isa_core.enc.json" | grep -oE '[0-9]+$')"
[ -n "$tbl2" ] && [ "$tbl2" = "$chn2" ] || fail "isa_core wrong-key probes $chn2 != table entries $tbl2"
echo "PASS enc_rev isa_core (faithful, inverse labels, $chn2 wrong-key probes, 0 collisions)"
"$COYOTE" certify src/isa_core.cy -o "$ART/certs/isa_core.cert.json" \
  > "$ART/logs/certify_isa_core.log" 2>&1 || fail "certify failed for isa_core"
has "$ART/logs/certify_isa_core.log" "✓ certified"
has "$ART/certs/isa_core.cert.json" '"verdict": "CERTIFIED"'
"$COYOTE" certify src/isa_core.cy --check "$ART/certs/isa_core.cert.json" \
  > "$ART/logs/certify_isa_core_check.log" 2>&1 || fail "certify --check failed for isa_core"
has "$ART/logs/certify_isa_core_check.log" '"verdict": "CERTIFIED"'
echo "PASS certify isa_core (CERTIFIED, re-derived by --check)"

echo "== adiabatic energy-recovery receipts"
for tag in core machine_fib machine_arx; do
  "$COYOTE" adiabatic "src/$tag.cy" --json > "$ART/nets/$tag.adi.json" \
    2> "$ART/logs/adi_$tag.err" || fail "adiabatic failed for $tag"
  need "$ART/nets/$tag.adi.json"
  has "$ART/nets/$tag.adi.json" '"recovery"'
  has "$ART/nets/$tag.adi.json" '"conventional_heat_j"'
done
rec_core="$(field_json "$ART/nets/core.adi.json" recovery)"
rec_fib="$(field_json "$ART/nets/machine_fib.adi.json" recovery)"
rec_arx="$(field_json "$ART/nets/machine_arx.adi.json" recovery)"
heat_fib="$(field_json "$ART/nets/machine_fib.adi.json" conventional_heat_j)"
for val in "$rec_core" "$rec_fib" "$rec_arx"; do
  [[ "$val" =~ ^[0-9]+(\.[0-9]+)?$ ]] || fail "cannot parse recovery '$val'"
  awk -v r="$val" 'BEGIN { exit !(r > 1.0) }' || fail "recovery <= 1.0: $val"
done
echo "PASS adiabatic core=$rec_core fib=$rec_fib arx=$rec_arx @1us ; fib_heat=$heat_fib"

echo "== deterministic fuzz (unit + CLI)"
"$BIN" fuzz --cases 200 --seed 1 --json "$ART/fuzz.json" > "$ART/logs/fuzz.log" 2>&1 \
  || fail "fuzz failed"
has "$ART/logs/fuzz.log" "PASS fuzz"
has "$ART/fuzz.json" '"schema_version":"revmachine.v1"'
[ "$(field_json "$ART/fuzz.json" cases)" = "200" ] || fail "fuzz cases mismatch"
[ "$(field_json "$ART/fuzz.json" failures)" = "0" ] || fail "fuzz failures nonzero"
fops="$(field_json "$ART/fuzz.json" total_ops)"
[ "$fops" -gt 0 ] || fail "fuzz total_ops zero"
"$BIN" fuzz --cases 200 --seed 1 --json build/fuzz_repeat.json > build/fuzz_repeat.log 2>&1 \
  || fail "fuzz repeat failed"
cmp -s "$ART/fuzz.json" build/fuzz_repeat.json || fail "fuzz report is nondeterministic"
echo "PASS fuzz 200 cases, $fops ops, 0 failures, deterministic"

echo "== benchmark receipt (reference interpreter + gate summaries)"
"$BIN" bench --nets "$ART/nets" --iters 20 --json "$ART/bench.json" \
  > "$ART/logs/bench.log" 2>&1 || fail "bench failed"
has "$ART/logs/bench.log" "roundtrip=ok"
has "$ART/bench.json" '"schema_version":"revmachine.v1"'
has "$ART/bench.json" '"kind":"bench"'
[ "$(field_json "$ART/bench.json" program_count)" = "7" ] || fail "bench program_count != 7"
has "$ART/bench.json" '"roundtrip_ok":true'
has "$ART/bench.json" '"gates":'
echo "PASS bench (7 programs, $(field_json "$ART/bench.json" total_instructions) instructions, $(field_json "$ART/bench.json" total_gates) gates)"

echo "== assembler / CLI negative tests"
cat > build/bad_add.asm <<'ASM_EOF'
name bad
add r1, r1
ASM_EOF
expect_fail "non-bijective add r1, r1 rejected" "$BIN" gen build/bad_add.asm build/bad_add.cy
has "$NEG" "not bijective"
cat > build/bad_xor.asm <<'ASM_EOF'
name bad
xor r3, r3
ASM_EOF
expect_fail "non-bijective xor r3, r3 rejected" "$BIN" gen build/bad_xor.asm build/bad_xor.cy
has "$NEG" "not bijective"
cat > build/bad_cswap.asm <<'ASM_EOF'
name bad
cswap r1, r2, r1
ASM_EOF
expect_fail "cswap with shared control rejected" "$BIN" gen build/bad_cswap.asm build/bad_cswap.cy
has "$NEG" "cswap control"
cat > build/bad_reserved.asm <<'ASM_EOF'
name bad
add r0, r15
ASM_EOF
expect_fail "reserved r15 rejected" "$BIN" gen build/bad_reserved.asm build/bad_reserved.cy
has "$NEG" "reserved"
cat > build/bad_shift.asm <<'ASM_EOF'
name bad
xrotl r1, r2, 64
ASM_EOF
expect_fail "shift count 64 rejected" "$BIN" gen build/bad_shift.asm build/bad_shift.cy
has "$NEG" "0..=63"
cat > build/bad_label.asm <<'ASM_EOF'
name bad
label a
label a
xori r0, 1
ASM_EOF
expect_fail "duplicate label rejected" "$BIN" gen build/bad_label.asm build/bad_label.cy
has "$NEG" "duplicate label"
cat > build/bad_macro.asm <<'ASM_EOF'
name bad
macro m x
  addi $1, 1
endmacro
m r0, r1
ASM_EOF
expect_fail "wrong macro arity rejected" "$BIN" gen build/bad_macro.asm build/bad_macro.cy
has "$NEG" "takes 1 argument"
cat > build/bad_repeat.asm <<'ASM_EOF'
name bad
repeat 2
add r0, r1
ASM_EOF
expect_fail "unterminated repeat rejected" "$BIN" gen build/bad_repeat.asm build/bad_repeat.cy
has "$NEG" "unterminated repeat"
cat > build/bad_unknown.asm <<'ASM_EOF'
name bad
wibble r0
ASM_EOF
expect_fail "unknown op rejected" "$BIN" gen build/bad_unknown.asm build/bad_unknown.cy
has "$NEG" "unknown op"
expect_fail "unknown CLI command" "$BIN" bogus
has "$NEG" "unknown command"
expect_fail "gen with no args" "$BIN" gen
has "$NEG" "gen needs"

echo "== proof artifact tamper negative"
head -c 2000 "$ART/proofs/core.proof.json" > build/core.trunc.proof.json
expect_fail "truncated proof rejected" "$C11" build/core.trunc.proof.json
has "$NEG" "FAIL verify_proof"

echo "== deterministic re-emission"
"$COYOTE" rev_emit src/core.cy --json > build/core.reemit.json 2> /dev/null || fail "re-emit failed"
cmp -s "$ART/nets/core.net.json" build/core.reemit.json || fail "rev_emit is not deterministic"
echo "PASS rev_emit core deterministic"
"$COYOTE" prove src/core.cy --fn op_mix -o build/core.reproof.json > /dev/null 2>&1 \
  || fail "re-prove failed"
"$C11" build/core.reproof.json > build/c11_reproof.log 2>&1 || fail "C11 rejected re-proved proof"
for key in file function input_bits netlist_gates netlist_sha256 lemmas nvars spec; do
  a="$(field_json "$ART/proofs/core.proof.json" "$key")"
  b="$(field_json "build/core.reproof.json" "$key")"
  [ -n "$a" ] && [ -n "$b" ] || fail "missing proof metadata field $key"
  [ "$a" = "$b" ] || fail "prove metadata differs for $key: $a vs $b"
done
echo "PASS proof JSON metadata + C11 re-check stable (solver numbering may vary)"
"$COYOTE" enc_rev src/core.cy --json > build/core.reenc.json 2> /dev/null || fail "re-enc_rev failed"
cmp -s "$ART/nets/core.enc.json" build/core.reenc.json || fail "enc_rev JSON is not deterministic"
echo "PASS enc_rev JSON deterministic"
"$COYOTE" adiabatic src/machine_fib.cy --json > build/fib.readi.json 2> /dev/null || fail "re-adiabatic failed"
cmp -s "$ART/nets/machine_fib.adi.json" build/fib.readi.json || fail "adiabatic JSON is not deterministic"
echo "PASS adiabatic JSON deterministic"
"$COYOTE" rev_emit src/machine_arx.cy --json > build/arx.reemit.json 2> /dev/null || fail "arx re-emit failed"
arx_sha="$(sha_of build/arx.reemit.json)"
[ "$arx_sha" = "$(field_json "$ART/nets/machine_arx.summary.json" json_sha256)" ] \
  || fail "arx netlist re-emission digest differs"
rm -f build/arx.reemit.json
echo "PASS large netlist re-emission deterministic (arx)"

echo "== receipts and SHA-256 manifest"
gates_core="$(field_json "$ART/nets/core.net.json" gates)"
gates_isa="$(field_json "$ART/nets/isa_core.net.json" gates)"
{
  echo "revmachine measured receipts (schema revmachine.v1)"
  echo "isa registers=16 memory=64 fields=80 state_bits=5120"
  echo "core gates=$gates_core proved_all_inputs=2^192 c11=PASS garbage_bits=0 recovery_1us=$rec_core"
  echo "isa_core gates=$gates_isa proved_all_inputs=2^192 c11=PASS garbage_bits=0"
  total_i=0
  total_g=0
  for p in $PROGS; do
    g="$(field_json "$ART/nets/machine_$p.summary.json" gates)"
    i="$(field_json "$ART/nets/machine_$p.summary.json" instructions)"
    rl="$(grep -m1 '^result ' "$ART/logs/eval_$p.log" || true)"
    total_i=$((total_i + i))
    total_g=$((total_g + g))
    echo "machine_$p instructions=$i gates=$g garbage_bits=0 unboot_diff=0 \"$rl\""
  done
  echo "totals programs=7 instructions=$total_i gates=$total_g"
  echo "enc_rev core table_entries=$tbl collisions=0 ; isa_core table_entries=$tbl2 collisions=0"
  echo "adiabatic recovery_1us core=$rec_core fib=$rec_fib arx=$rec_arx"
  echo "fuzz cases=200 total_ops=$fops failures=0"
} > "$ART/receipts.txt"

(
  cd "$ART"
  {
    find logs nets proofs certs -type f ! -name SHA256SUMS
    echo receipts.txt
    echo bench.json
    echo fuzz.json
  } | LC_ALL=C sort | xargs shasum -a 256 > SHA256SUMS
  shasum -a 256 -c SHA256SUMS > /dev/null
) || fail "SHA256SUMS verification failed"
echo "PASS SHA-256 manifest ($(wc -l < "$ART/SHA256SUMS" | tr -d ' ') files)"
echo "ALL REVMACHINE PROOFS PASSED"
