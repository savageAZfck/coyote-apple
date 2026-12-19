// rev_bounded — bounded control flow on the reversible host stratum.
// Constant-trip `for` loops are unrolled at each iteration boundary into
// guarded cut points; `switch` is a multi-arm guarded dispatch (arm_i_cond)
// lowered as mutually exclusive guard paths.

rev host fn loopmix(st: i64, k: i64) -> i64 {
    var v = st;
    for i in 0..4 {
        v += rotl(k, i);
        v ^= bitxor(k, i);
    }
    return v;
}

rev host fn swmix(st: i64, k: i64) -> i64 {
    var v = st;
    switch bitand(k, 1) {
        0 => { v += k; }
        _ => { v ^= 12345; }
    }
    return v;
}
