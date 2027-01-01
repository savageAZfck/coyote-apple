#!/bin/bash
# Reproducible Linux (musl) cross-build from macOS for coyote-apple.
#
#   tools/linux_cross.sh check     cargo check both musl targets
#   tools/linux_cross.sh build     release binaries + standalone verify_proof
#   tools/linux_cross.sh package   stage tarballs under dist/linux + SHA256SUMS
#
# Inputs are pinned by SHA-256:
#   - rust-std 1.88.0 for x86_64-unknown-linux-musl and aarch64-unknown-linux-musl
#   - Alpine 3.20 musl 1.2.5-r4 and musl-dev 1.2.5-r4 packages (headers + libc)
# The host uses Apple clang in ELF mode and the rust-lld shipped with the
# toolchain for linking. No Python, no LLVM/Clang install is added to the
# shipped binaries; the runtime remains static Rust + C11 verify_proof.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(awk -F'"' '/^version = /{print $2; exit}' "$ROOT/Cargo.toml")"
TOOLS="$ROOT/build/linux-tools"
BIN="$TOOLS/bin"
DL="$TOOLS/dl"
SYS_DL="$TOOLS/sysroot-dl"
STAGE="$ROOT/build/linux/stage"
DIST="$ROOT/dist/linux"

RUST_VERSION="1.88.0"
HOST_TRIPLE="${HOST_TRIPLE:-aarch64-apple-darwin}"
TC="${COYOTE_RUST_TOOLCHAIN:-$HOME/.rustup/toolchains/${RUST_VERSION}-${HOST_TRIPLE}}"
RUSTC_REAL="$TC/bin/rustc"
RUSTDOC_REAL="$TC/bin/rustdoc"
LLD="$TC/lib/rustlib/${HOST_TRIPLE}/bin/rust-lld"

CLANG="${CLANG:-/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/clang}"
CLANGXX="${CLANGXX:-/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/clang++}"
if [ ! -x "$CLANG" ]; then
    CLANG="$(xcrun -f clang)"
    CLANGXX="$(xcrun -f clang++)"
fi

# Pinned artifact digests (bash 3.2 compatible: no associative arrays).
TRIPLES=(x86_64-unknown-linux-musl aarch64-unknown-linux-musl)
rust_std_sha() {
    case "$1" in
        x86_64-unknown-linux-musl) echo 0c42b63c18a6343851e0f27aeb5cff73146c86fc95bc4e2bf51b726c4311249e ;;
        aarch64-unknown-linux-musl) echo b1562ce0836d5071abbbeaf52e3db9ce0d37fa432f5202b8f661aa4881b4c3e4 ;;
    esac
}
musl_sha() {
    case "$1" in
        x86_64) echo b255cdcf4f64eb301f4dbd40d1fbdc0fcb021613b3f0d124a41eeff62e2bc7d8 ;;
        aarch64) echo 71d53cd568d014bf71fa3f76819ddcd68d4f2ec5d9e9203e8ad4dd44667b9e9f ;;
    esac
}
musl_dev_sha() {
    case "$1" in
        x86_64) echo 9595c5a46e37bbdc5c8b4cddab318ab6af3c40c3e59ed29269c010aca38982a1 ;;
        aarch64) echo 54c60103a486d0d54263289fd0bf89b490514e04b74d5228c346c78089d587e4 ;;
    esac
}

die() { echo "linux_cross: $*" >&2; exit 1; }

sha256_file() {
    shasum -a 256 "$1" | awk '{print $1}'
}

check_sha() {
    local file="$1" want="$2" got
    got="$(sha256_file "$file")"
    [ "$got" = "$want" ] || die "SHA-256 mismatch for $file: got $got want $want"
}

download() {
    local url="$1" out="$2"
    mkdir -p "$(dirname "$out")"
    echo "download: $url"
    curl -fL --retry 5 --retry-all-errors -C - -o "$out" "$url" \
        || die "download failed: $url"
}

ensure_rust_std() {
    local triple="$1"
    local libdir="$TC/lib/rustlib/$triple/lib"
    if ls "$libdir"/libstd-*.rlib >/dev/null 2>&1; then
        return 0
    fi
    local want
    want="$(rust_std_sha "$triple")"
    local file="$DL/rust-std-$RUST_VERSION-$triple.tar.xz"
    local cached="$HOME/.rustup/downloads/$want.partial"
    if [ ! -f "$file" ]; then
        if [ -f "$cached" ] && [ "$(sha256_file "$cached")" = "$want" ]; then
            cp "$cached" "$file"
        else
            local date="2025-06-26"
            download "https://static.rust-lang.org/dist/$date/rust-std-$RUST_VERSION-$triple.tar.xz" "$file"
        fi
    fi
    check_sha "$file" "$want"
    local tmp
    tmp="$(mktemp -d)"
    tar -xJf "$file" -C "$tmp"
    mkdir -p "$TC/lib/rustlib"
    cp -R "$tmp/rust-std-$RUST_VERSION-$triple/rust-std-$triple/lib/rustlib/$triple" "$TC/lib/rustlib/"
    rm -rf "$tmp"
}

ensure_sysroot() {
    local arch="$1"
    local sroot="$TOOLS/sysroot/$arch"
    if [ -f "$sroot/usr/include/stdio.h" ] && [ -f "$sroot/usr/lib/libc.a" ] && [ -f "$sroot/usr/lib/crt1.o" ]; then
        return 0
    fi
    local musl="$SYS_DL/$arch-musl-1.2.5-r4.apk"
    local musldev="$SYS_DL/$arch-musl-dev-1.2.5-r4.apk"
    [ -f "$musl" ] || download "https://dl-cdn.alpinelinux.org/alpine/v3.20/main/$arch/musl-1.2.5-r4.apk" "$musl"
    [ -f "$musldev" ] || download "https://dl-cdn.alpinelinux.org/alpine/v3.20/main/$arch/musl-dev-1.2.5-r4.apk" "$musldev"
    check_sha "$musl" "$(musl_sha "$arch")"
    check_sha "$musldev" "$(musl_dev_sha "$arch")"
    rm -rf "$sroot"
    mkdir -p "$sroot"
    tar -xzf "$musl" -C "$sroot" 2>/dev/null || true
    tar -xzf "$musldev" -C "$sroot" 2>/dev/null || true
    [ -f "$sroot/usr/include/stdio.h" ] || die "sysroot $arch missing headers"
    [ -f "$sroot/usr/lib/libc.a" ] || die "sysroot $arch missing libc.a"
}

ensure_elf_ar() {
    mkdir -p "$BIN"
    if [ ! -x "$BIN/elf-ar" ] || [ "$ROOT/tools/elf_ar.rs" -nt "$BIN/elf-ar" ]; then
        "$RUSTC_REAL" -O "$ROOT/tools/elf_ar.rs" -o "$BIN/elf-ar"
    fi
}

ensure_wrappers() {
    mkdir -p "$BIN"
    local arch
    for arch in x86_64 aarch64; do
        local sroot="$TOOLS/sysroot/$arch"
        cat > "$BIN/$arch-linux-musl-cc" <<EOF
#!/bin/sh
exec "$CLANG" -target $arch-unknown-linux-musl --sysroot="$sroot" -isystem "$sroot/usr/include" "\$@"
EOF
        cat > "$BIN/$arch-linux-musl-c++" <<EOF
#!/bin/sh
exec "$CLANGXX" -target $arch-unknown-linux-musl --sysroot="$sroot" -isystem "$sroot/usr/include" "\$@"
EOF
        cat > "$BIN/$arch-linux-musl-ar" <<EOF
#!/bin/sh
exec "$BIN/elf-ar" "\$@"
EOF
        cat > "$BIN/$arch-linux-musl-ranlib" <<'EOF'
#!/bin/sh
# rust-lld resolves archive members without an index; no-op.
exit 0
EOF
        chmod +x "$BIN/$arch-linux-musl-cc" "$BIN/$arch-linux-musl-c++" \
            "$BIN/$arch-linux-musl-ar" "$BIN/$arch-linux-musl-ranlib"
    done
}

ensure_all() {
    [ -x "$RUSTC_REAL" ] || die "rust toolchain not found at $TC (need $RUST_VERSION-$HOST_TRIPLE)"
    [ -x "$LLD" ] || die "rust-lld not found at $LLD"
    local triple
    for triple in "${TRIPLES[@]}"; do
        ensure_rust_std "$triple"
        local arch="${triple%%-*}"
        ensure_sysroot "$arch"
    done
    ensure_elf_ar
    ensure_wrappers
}

# Run cargo for one musl target with the cross environment.
# The package build script scan hits an unreadable sealed tree
# (cy_fw/ground_truth, mode 000) on this host. When that directory is
# present but unreadable, run cargo without the optional build script and
# supply the default plugin.rs through OUT_DIR (identical content to the
# no-plugin build.rs path). The directory is never modified.
cargo_for() {
    local triple="$1"
    shift
    local arch="${triple%%-*}"
    local sys="$TOOLS/sysroot/$arch"
    local u="${triple//-/_}"
    local env_args=(
        "RUSTC=$RUSTC_REAL"
        "RUSTDOC=$RUSTDOC_REAL"
        "RUSTFLAGS=-C linker=$LLD -C link-arg=-no-pie"
        "CC_$u=$BIN/$arch-linux-musl-cc"
        "CXX_$u=$BIN/$arch-linux-musl-c++"
        "AR_$u=$BIN/$arch-linux-musl-ar"
        "RANLIB_$u=$BIN/$arch-linux-musl-ranlib"
        "BINDGEN_EXTRA_CLANG_ARGS=--target=$triple --sysroot=$sys -isystem $sys/usr/include"
    )
    local offline=()
    if [ "${CARGO_OFFLINE:-1}" = "1" ]; then
        offline=(--offline)
    fi
    if [ -e "$ROOT/cy_fw/ground_truth" ] && [ ! -r "$ROOT/cy_fw/ground_truth" ]; then
        local out
        out="$(mktemp -d)"
        cat > "$out/plugin.rs" <<'EOF'
pub fn bind_all(_vm: &mut coyote::vm::Vm, _source: Option<&std::path::Path>) {}
pub fn cli(_cmd: &str, _args: &[String]) -> Option<Result<(), String>> { None }
EOF
        (
            cd "$ROOT"
            mv build.rs build.rs.off
            trap 'mv -f "$ROOT/build.rs.off" "$ROOT/build.rs"' EXIT
            env "${env_args[@]}" OUT_DIR="$out" cargo "$@" "${offline[@]}" --target "$triple"
        )
        rm -rf "$out"
    else
        (
            cd "$ROOT"
            env "${env_args[@]}" cargo "$@" "${offline[@]}" --target "$triple"
        )
    fi
}

build_verify_proof() {
    local triple="$1"
    local arch="${triple%%-*}"
    local out="$STAGE/$arch"
    mkdir -p "$out"
    local obj="$out/verify_proof-$arch.o"
    "$BIN/$arch-linux-musl-cc" -O2 -std=c11 -Wall -Wextra -Werror \
        -c "$ROOT/tools/verify_proof.c" -o "$obj"
    local self="$TC/lib/rustlib/$triple/lib/self-contained"
    if [ "$arch" = "aarch64" ]; then
        # musl's long-double printf path needs soft-float builtins; the
        # toolchain's compiler_builtins archive provides them. A tiny stub
        # satisfies the Rust personality reference in that archive.
        local cb
        cb="$(ls "$TC/lib/rustlib/$triple/lib"/libcompiler_builtins-*.rlib | head -1)"
        printf 'void rust_eh_personality(void) {}\n' > "$out/ehstub.c"
        "$BIN/$arch-linux-musl-cc" -O2 -std=c11 -Wall -Wextra -Werror \
            -c "$out/ehstub.c" -o "$out/ehstub.o"
        rm -f "$out/ehstub.c"
        "$LLD" -flavor gnu -static -o "$out/verify_proof" \
            "$self/crt1.o" "$self/crti.o" "$obj" "$out/ehstub.o" \
            "$self/libc.a" "$cb" "$self/crtn.o"
        rm -f "$out/ehstub.o"
    else
        "$LLD" -flavor gnu -static -o "$out/verify_proof" \
            "$self/crt1.o" "$self/crti.o" "$obj" \
            "$self/libc.a" "$self/crtn.o"
    fi
    rm -f "$obj"
    chmod +x "$out/verify_proof"
}

cmd_check() {
    ensure_all
    local triple
    for triple in "${TRIPLES[@]}"; do
        echo "== cargo check --target $triple =="
        cargo_for "$triple" check
    done
}

cmd_build() {
    ensure_all
    local triple
    for triple in "${TRIPLES[@]}"; do
        local arch="${triple%%-*}"
        echo "== cargo build --release --target $triple =="
        cargo_for "$triple" build --release
        mkdir -p "$STAGE/$arch"
        cp "$ROOT/target/$triple/release/coyote-apple" "$STAGE/$arch/coyote-apple"
        chmod +x "$STAGE/$arch/coyote-apple"
        cp "$ROOT/LICENSE" "$STAGE/$arch/LICENSE"
        echo "== verify_proof ($arch) =="
        build_verify_proof "$triple"
        file "$STAGE/$arch/coyote-apple" "$STAGE/$arch/verify_proof"
    done
}

cmd_package() {
    [ -x "$STAGE/x86_64/coyote-apple" ] && [ -x "$STAGE/aarch64/coyote-apple" ] \
        || die "run 'tools/linux_cross.sh build' first"
    mkdir -p "$DIST"
    local arch tarball
    for arch in x86_64 aarch64; do
        tarball="$DIST/coyote-apple-${VERSION}-$arch-linux-musl.tar.gz"
        tar -czf "$tarball" -C "$STAGE/$arch" coyote-apple verify_proof LICENSE
        echo "$tarball"
    done
    (
        cd "$DIST"
        shasum -a 256 coyote-apple-${VERSION}-*-linux-musl.tar.gz > SHA256SUMS
    )
    echo "SHA256SUMS: $DIST/SHA256SUMS"
    cat "$DIST/SHA256SUMS"
}

case "${1:-}" in
    check) cmd_check ;;
    build) cmd_build ;;
    package) cmd_package ;;
    *) echo "usage: $0 {check|build|package}" >&2; exit 2 ;;
esac
