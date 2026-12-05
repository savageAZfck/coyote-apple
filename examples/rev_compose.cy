// rev_compose — reversible composition: `x = g(x, ctx)` / `x = uncall g(x, ctx)`.
//
// `uncall` inlines the compiler-derived inverse `g_inv` forward, so a
// `rev host fn` can build larger bijections out of smaller ones. The
// callee is scalar-state; the caller here is struct-state, composing
// each field independently. `rev_emit` inlines the callee's gate list
// with wire remapping and verifies the whole caller against the
// reference interpreter.

struct Pair { x: i64, y: i64 }

rev host fn round_fn(st: i64, k: i64) -> i64 {
    var v = st;
    let s = rotl(k, 13);
    v += s;
    v ^= k;
    if bitand(k, 1) == 1 {
        v ^= s;
        v += 3;
    } else {
        v -= 1;
        v ^= ror(s, 5);
    } fi (bitand(k, 1) == 1);
    return v;
}

rev host fn ladder(st: Pair, k: i64) -> Pair {
    var x = st.x;
    var y = st.y;
    x = round_fn(x, k);
    y = uncall round_fn(y, k);
    x ^= y;
    y = round_fn(y, x);
    return Pair { x: x, y: y };
}

host fn main() -> i64 {
    let msg = Pair { x: 123456789, y: -987654321 };
    let ct = ladder(msg, 424242);
    let pt = uncall ladder(ct, 424242);
    print("ct =", ct.x, ct.y);
    print("pt =", pt.x, pt.y);
    var ok = 0;
    if pt.x == msg.x && pt.y == msg.y { ok = 1; }
    print("rev_compose roundtrip ok =", ok);
    return ok;
}
