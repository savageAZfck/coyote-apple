// rev_widths — fixed-width integer host types in the reversible stratum.
// u32 = 32 bits, i64/u64 = 64 bits, i128/u128 = 128 bits. Each function
// flattens its state and context into contiguous wire blocks of that width.

rev host fn w32(st: u32, k: u32) -> u32 {
    var v = st;
    v += k;
    v ^= k;
    return v;
}

rev host fn w64u(st: u64, k: u64) -> u64 {
    var v = st;
    v += k;
    v ^= k;
    return v;
}

rev host fn w128(st: i128, k: i128) -> i128 {
    var v = st;
    v += k;
    v ^= k;
    return v;
}

rev host fn w128u(st: u128, k: u128) -> u128 {
    var v = st;
    v += k;
    v ^= k;
    return v;
}

host fn main() -> i64 {
    return 0;
}
