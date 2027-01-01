#!/bin/bash
# Execute the staged Linux binaries and compare their receipts byte-for-byte
# with the macOS host. Requires a Linux user-mode emulator (qemu-*-static)
# because the binaries are static musl ELF. Fails closed when none exists.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
STAGE="$ROOT/build/linux/stage"
HOST_BIN="${HOST_BIN:-$ROOT/target/release/coyote-apple}"
EXAMPLES=(seal arx rev_if_nested)
fn_for() {
    case "$1" in
        seal) echo seal ;;
        arx) echo arx8 ;;
        rev_if_nested) echo nest ;;
    esac
}
ARCHES="${LINUX_ARCHES:-x86_64 aarch64}"

die() { echo "linux_verify: $*" >&2; exit 1; }

find_runner() {
    local arch="$1"
    local c
    for c in "qemu-$arch-static" "qemu-$arch"; do
        if command -v "$c" >/dev/null 2>&1; then
            command -v "$c"
            return 0
        fi
    done
    if [ -n "${LINUX_RUNNER:-}" ]; then
        echo "$LINUX_RUNNER"
        return 0
    fi
    return 1
}

for arch in $ARCHES; do
    if ! find_runner "$arch" >/dev/null; then
        echo "linux_verify: FAIL CLOSED — no Linux runner found for $arch." >&2
        echo "linux_verify: no qemu-$arch[-static] or headless Linux VM is present." >&2
        echo "linux_verify: static Linux binaries were built but NOT executed; macOS-vs-Linux parity is unverified." >&2
        exit 2
    fi
done

[ -x "$HOST_BIN" ] || die "macOS host binary not found: $HOST_BIN (run cargo build --release)"
for arch in $ARCHES; do
    [ -x "$STAGE/$arch/coyote-apple" ] || die "missing $STAGE/$arch/coyote-apple"
    [ -x "$STAGE/$arch/verify_proof" ] || die "missing $STAGE/$arch/verify_proof"
done

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/host"

sha256() { shasum -a 256 "$1" | awk '{print $1}'; }

# macOS reference receipts.
for ex in "${EXAMPLES[@]}"; do
    fn="$(fn_for "$ex")"
    "$HOST_BIN" revcheck "examples/$ex.cy" --tol 0 --json > "$TMP/host/$ex.revcheck.json"
    "$HOST_BIN" rev_emit "examples/$ex.cy" -o "$TMP/host/$ex.net.json" >/dev/null
    "$HOST_BIN" prove "examples/$ex.cy" --fn "$fn" -o "$TMP/host/$ex.proof.json" >/dev/null
done

for arch in $ARCHES; do
    r="$(find_runner "$arch")"
    lrb="$STAGE/$arch/coyote-apple"
    lvp="$STAGE/$arch/verify_proof"
    echo "== Linux $arch via $r =="
    for ex in "${EXAMPLES[@]}"; do
        fn="$(fn_for "$ex")"
        d="$TMP/$arch/$ex"
        mkdir -p "$d"
        "$r" "$lrb" revcheck "examples/$ex.cy" --tol 0 --json > "$d/revcheck.json"
        grep -q '"max_diff":0\.000000' "$d/revcheck.json" \
            || die "$arch $ex: revcheck max_diff is not 0.000000"
        "$r" "$lrb" rev_emit "examples/$ex.cy" -o "$d/net.json" >/dev/null
        [ "$(sha256 "$d/net.json")" = "$(sha256 "$TMP/host/$ex.net.json")" ] \
            || die "$arch $ex: netlist SHA-256 differs from macOS"
        "$r" "$lrb" prove "examples/$ex.cy" --fn "$fn" -o "$d/proof.json" >/dev/null
        [ "$(sha256 "$d/proof.json")" = "$(sha256 "$TMP/host/$ex.proof.json")" ] \
            || die "$arch $ex: proof JSON SHA-256 differs from macOS"
        "$r" "$lvp" "$d/proof.json" > "$d/verify.txt" \
            || die "$arch $ex: verify_proof rejected a valid proof"
        grep -q "PASS verify_proof" "$d/verify.txt" \
            || die "$arch $ex: verify_proof missing PASS line"
        cp "$d/proof.json" "$d/tampered.json"
        mid=$(( $(wc -c < "$d/tampered.json") / 2 ))
        printf 'X' | dd of="$d/tampered.json" bs=1 seek="$mid" count=1 conv=notrunc 2>/dev/null
        if "$r" "$lvp" "$d/tampered.json" > "$d/tampered.txt" 2>&1; then
            die "$arch $ex: verify_proof accepted a one-byte tampered proof"
        fi
        echo "  PASS $arch $ex (revcheck max_diff=0.000000, netlist+proof sha match, tamper rejected)"
    done
done
echo "PASS linux_verify: all targets and examples match macOS byte-for-byte"
