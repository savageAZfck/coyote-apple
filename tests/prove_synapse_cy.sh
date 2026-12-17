#!/usr/bin/env bash
# prove_synapse_cy.sh — fail-closed proof harness for the .cy SYNAPSE swarm.
#
# Gates (any missing/malformed value or nonzero exit fails the run):
#   1. typecheck of examples/synapse_swarm.cy
#   2. revcheck --tol 0 on the reversible swarm physics/sanitization core:
#      every pair present, pass=true, max|Δ| == 0
#   3. live organism run over real loopback UDP (1024 ticks, attack schedule):
#        - hot_loop_allocs == 0            (zero hot-loop heap allocation)
#        - p50_ms < 1.0 and p99_ms < 1.0   (sub-ms tick actuation latency)
#        - tx_valid == ticks, tx_bad == 0  (every actuation frame valid)
#        - rx_rejected > 0, rx_sanitized > 0, rollbacks == rx_rejected
#        - core rev_roundtrip / quarantine_ok / rollback_ok / mirror_parity == 1
#        - ANE vs Metal policy maxdiff bounded
#   4. oracle parity: organism return + witness count match across ANE and CPU
#   5. prints live p50/p99, revcheck receipt, and UDP throughput

set -u -o pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${CYO_APPLE_BIN:-$ROOT/target/release/coyote-apple}"
SRC="$ROOT/examples/synapse_swarm.cy"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/prove-synapse.XXXXXX")"
cleanup() { rm -rf "$WORK"; }
trap cleanup EXIT

fail() {
    printf '✗ PROVE FAIL: %s\n' "$*" >&2
    exit 1
}

need() {
    command -v "$1" >/dev/null 2>&1 || fail "missing required tool: $1"
}

for t in awk sed grep timeout; do need "$t"; done

[ -x "$BIN" ] || fail "missing binary: $BIN (build: cargo build --release --manifest-path $ROOT/Cargo.toml)"
[ -f "$SRC" ] || fail "missing example: $SRC"

# key=value / key value token extractor for the organism's report lines
get_kv() {
    printf '%s\n' "$1" | awk -v k="$2" '{
        for (i = 1; i <= NF; i++) if ($i == k) { print $(i + 1); exit }
    }'
}

# key=value token extractor (SYNAPSE_REPORT fields)
get_eq() {
    printf "%s\n" "$1" | awk -v k="$2" '{
        for (i = 1; i <= NF; i++) {
            if (index($i, k "=") == 1) { print substr($i, length(k) + 2); exit }
        }
    }'
}

# ── 1. typecheck ───────────────────────────────────────────────────────
echo "== 1/5 typecheck =="
timeout 120 "$BIN" check "$SRC" >"$WORK/check.log" 2>&1 || {
    cat "$WORK/check.log" >&2
    fail "typecheck exited nonzero"
}
grep -q '✓ .* — checked' "$WORK/check.log" || {
    cat "$WORK/check.log" >&2
    fail "typecheck produced no pass line"
}
echo "  ✓ examples/synapse_swarm.cy checked"

# ── 2. bit-exact reversible core (revcheck) ────────────────────────────
echo "== 2/5 revcheck (bit-exact, tol=0) =="
if ! timeout 300 "$BIN" revcheck "$SRC" --tol 0 --json >"$WORK/revcheck.json" 2>"$WORK/revcheck.err"; then
    cat "$WORK/revcheck.json" "$WORK/revcheck.err" >&2
    fail "revcheck exited nonzero"
fi
[ -s "$WORK/revcheck.json" ] || fail "revcheck produced no JSON"
grep -q '"verdict":"pass"' "$WORK/revcheck.json" || {
    cat "$WORK/revcheck.json" >&2
    fail "revcheck verdict is not pass"
}
grep -q '"tol":0' "$WORK/revcheck.json" || fail "revcheck did not run at tol=0"
grep -q '"pair":"swarm_step' "$WORK/revcheck.json" || fail "revcheck missing swarm_step pair"
grep -q '"pass":true' "$WORK/revcheck.json" || fail "revcheck pair not marked pass"
total_diffs="$(grep -o '"max_diff":[^,}]*' "$WORK/revcheck.json" | wc -l | tr -d ' ')"
zero_diffs="$(grep -o '"max_diff":0\.000000' "$WORK/revcheck.json" | wc -l | tr -d ' ')"
[ "$total_diffs" -ge 1 ] || fail "revcheck has no max_diff fields"
[ "$total_diffs" -eq "$zero_diffs" ] || fail "revcheck not bit-exact: $zero_diffs/$total_diffs pairs at max_diff 0"
receipt="$(grep '"mode":"revcheck"' "$WORK/revcheck.json" | tail -1)"
[ -n "$receipt" ] || fail "revcheck receipt missing"
echo "  receipt: $receipt"

# ── 3. live organism run (real loopback UDP swarm) ─────────────────────
echo "== 3/5 organism run (1024 ticks, real UDP in/out) =="
if ! timeout 300 "$BIN" run "$SRC" -o "$WORK/out" >"$WORK/run.log" 2>&1; then
    tail -40 "$WORK/run.log" >&2
    fail "organism run exited nonzero"
fi
grep -q '✓ organism returned 0' "$WORK/run.log" || {
    tail -40 "$WORK/run.log" >&2
    fail "organism did not return 0"
}
if grep -q 'SYNAPSE_ERROR' "$WORK/run.log"; then
    grep 'SYNAPSE_ERROR' "$WORK/run.log" >&2
    fail "organism reported SYNAPSE_ERROR"
fi

core="$(grep -m1 '^SYNAPSE_CORE ' "$WORK/run.log" || true)"
[ -n "$core" ] || fail "missing SYNAPSE_CORE line"
for k in rev_roundtrip quarantine_ok rollback_ok mirror_parity; do
    v="$(get_kv "$core" "$k")"
    [ "$v" = "1" ] || fail "core $k='$v' (want 1)"
done
echo "  ✓ reversible core: rev_roundtrip=1 quarantine_ok=1 rollback_ok=1 mirror_parity=1"

policy="$(grep -m1 '^SYNAPSE_POLICY ' "$WORK/run.log" || true)"
[ -n "$policy" ] || fail "missing SYNAPSE_POLICY line"
maxd="$(get_kv "$policy" ane_vs_gpu_maxdiff)"
case "$maxd" in '' | *[!0-9.eE+-]*) fail "policy maxdiff missing/non-numeric: '$maxd'" ;; esac
awk -v d="$maxd" 'BEGIN { exit (d + 0 >= 0 && d + 0 <= 0.01) ? 0 : 1 }' ||
    fail "ANE vs Metal policy parity maxdiff=$maxd (want <= 0.01)"
echo "  ✓ policy strata: ANE vs Metal maxdiff=$maxd"

report="$(grep -m1 '^SYNAPSE_REPORT ' "$WORK/run.log" || true)"
[ -n "$report" ] || fail "missing SYNAPSE_REPORT line"
status="$(get_eq "$report" status)"
[ "$status" = "ok" ] || fail "report status='$status' (want ok)"

for k in ticks rx_valid rx_sanitized rx_rejected rollbacks policy_calls \
    tx_sent tx_valid tx_bad hot_loop_allocs p50_ms p99_ms max_ms elapsed_ms \
    udp_rx_pps udp_tx_pps; do
    v="$(get_eq "$report" "$k")"
    case "$v" in '' | *[!0-9.]*) fail "report field $k missing/non-numeric: '$v'" ;; esac
done

ticks="$(get_eq "$report" ticks)"
rx_valid="$(get_eq "$report" rx_valid)"
rx_sanitized="$(get_eq "$report" rx_sanitized)"
rx_rejected="$(get_eq "$report" rx_rejected)"
rollbacks="$(get_eq "$report" rollbacks)"
policy_calls="$(get_eq "$report" policy_calls)"
tx_sent="$(get_eq "$report" tx_sent)"
tx_valid="$(get_eq "$report" tx_valid)"
tx_bad="$(get_eq "$report" tx_bad)"
allocs="$(get_eq "$report" hot_loop_allocs)"
p50="$(get_eq "$report" p50_ms)"
p99="$(get_eq "$report" p99_ms)"
maxms="$(get_eq "$report" max_ms)"
rx_pps="$(get_eq "$report" udp_rx_pps)"
tx_pps="$(get_eq "$report" udp_tx_pps)"

awk -v v="$allocs" 'BEGIN { exit (v + 0 == 0) ? 0 : 1 }' ||
    fail "hot-loop heap allocation gate failed: hot_loop_allocs=$allocs (want 0)"
echo "  ✓ zero hot-loop heap allocations: hot_loop_allocs=$allocs"

awk -v p50="$p50" -v p99="$p99" 'BEGIN {
    if (p50 + 0 < 0 || p99 + 0 < 0) exit 1;
    if (p50 + 0 >= 1.0) exit 2;
    if (p99 + 0 >= 1.0) exit 3;
    if (p99 + 0 < p50 + 0) exit 4;
    exit 0
}' || fail "sub-millisecond latency gate failed: p50_ms=$p50 p99_ms=$p99"
echo "  ✓ sub-millisecond tick latency: p50_ms=$p50 p99_ms=$p99 max_ms=$maxms"

awk -v valid="$rx_valid" -v san="$rx_sanitized" -v rej="$rx_rejected" \
    -v ticks="$ticks" -v roll="$rollbacks" -v pol="$policy_calls" \
    -v txs="$tx_sent" -v txv="$tx_valid" -v txb="$tx_bad" 'BEGIN {
    if (ticks + 0 < 1) exit 1;
    if (valid + san + rej != ticks + 0) exit 2;
    if (rej + 0 < 1 || san + 0 < 1) exit 3;
    if (roll + 0 != rej + 0) exit 4;
    if (pol + 0 != valid + san) exit 5;
    if (txs + 0 != ticks + 0 || txv + 0 != ticks + 0 || txb + 0 != 0) exit 6;
    exit 0
}' || fail "traffic/accounting invariant failed: ticks=$ticks valid=$rx_valid sanitized=$rx_sanitized rejected=$rx_rejected rollbacks=$rollbacks policy_calls=$policy_calls tx_sent=$tx_sent tx_valid=$tx_valid tx_bad=$tx_bad"
echo "  ✓ adversarial rejection + clean rollback: rejected=$rx_rejected rollbacks=$rollbacks sanitized=$rx_sanitized valid=$rx_valid"
echo "  ✓ UDP outflow audited: tx_sent=$tx_sent tx_valid=$tx_valid tx_bad=$tx_bad"

awk -v rx="$rx_pps" -v tx="$tx_pps" 'BEGIN { exit (rx + 0 > 0 && tx + 0 > 0) ? 0 : 1 }' ||
    fail "UDP throughput gate failed: rx_pps=$rx_pps tx_pps=$tx_pps"

# ── 4. oracle parity: ANE vs CPU ───────────────────────────────────────
echo "== 4/5 oracle parity (ANE vs CPU) =="
if ! timeout 300 "$BIN" oracle "$SRC" --json >"$WORK/oracle.log" 2>&1; then
    tail -30 "$WORK/oracle.log" >&2
    fail "oracle exited nonzero"
fi
oline="$(grep '"mode":"organism"' "$WORK/oracle.log" | tail -1 || true)"
[ -n "$oline" ] || fail "oracle produced no organism verdict"
printf '%s\n' "$oline" | grep -q '"verdict":"pass"' || fail "oracle verdict is not pass: $oline"
printf '%s\n' "$oline" | grep -q '"ane_return":"0"' || fail "oracle ane_return != 0: $oline"
printf '%s\n' "$oline" | grep -q '"cpu_return":"0"' || fail "oracle cpu_return != 0: $oline"
ane_w="$(printf '%s\n' "$oline" | sed -n 's/.*"ane_witness":\([0-9][0-9]*\).*/\1/p')"
cpu_w="$(printf '%s\n' "$oline" | sed -n 's/.*"cpu_witness":\([0-9][0-9]*\).*/\1/p')"
[ -n "$ane_w" ] && [ -n "$cpu_w" ] || fail "oracle witness counts missing: $oline"
[ "$ane_w" = "$cpu_w" ] || fail "oracle witness mismatch: ane=$ane_w cpu=$cpu_w"
echo "  ✓ oracle pass: ane_return=0 cpu_return=0 witness=$ane_w"

# ── 5. receipts ────────────────────────────────────────────────────────
echo "== 5/5 proof receipts =="
echo "PROVE OK"
echo "revcheck_receipt: $receipt"
echo "core: rev_roundtrip=1 quarantine_ok=1 rollback_ok=1 mirror_parity=1"
echo "policy: ane_vs_gpu_maxdiff=$maxd"
echo "hot_loop_allocs: $allocs"
echo "tick_latency_ms: p50=$p50 p99=$p99 max=$maxms"
echo "udp_throughput: rx_pps=$rx_pps tx_pps=$tx_pps ticks=$ticks tx_valid=$tx_valid tx_bad=$tx_bad"
echo "adversarial: rejected=$rx_rejected rollbacks=$rollbacks sanitized=$rx_sanitized clean=$rx_valid"
echo "oracle: pass ane_return=0 cpu_return=0 witness=$ane_w"
