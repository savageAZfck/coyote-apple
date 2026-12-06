// xlate.cy — semantic translation validation between strata.
//
// `xlate_mix` exists twice in the toolchain: the host VM executes it as
// word-level i64, and `rev_emit` lowers it to a NOT/CNOT/Toffoli
// netlist. Those are independent implementations of the same source.
// `xlate` uses the VM as the source oracle and the gate list as the
// artifact, then checks that the artifact refines the source.
//
//   coyote-apple xlate examples/xlate.cy
//   coyote-apple rev_emit examples/xlate.cy --json > xlate.net.json
//   coyote-apple xlate examples/xlate.cy --netlist xlate.net.json
//   coyote-apple xlate examples/xlate.cy --bits 8     (bounded exhaustive)
//
// The netlist path is the supply-chain one: it validates an artifact you
// did not just emit, re-deriving the digest over the artifact's own gate
// list and running those gates against the VM oracle.

// @xlate xlate_mix

struct Pair { x: i64, y: i64 }

rev host fn xlate_mix(st: Pair, key: i64) -> Pair {
    var x = st.x;
    var y = st.y;
    x += y;   y ^= rotl(x, 7);   x ^= key;
    y += x;   x ^= ror(y, 11);   y ^= rotl(key, 3);
    x += y;   y ^= rotl(x, 13);  x ^= ror(y, 5);
    x += y;   y ^= rotl(x, 17);
    return Pair { x: x, y: y };
}

host fn main() -> i64 {
    let msg = Pair { x: 81985529216486895, y: -81985529216486895 };
    let key = 271828;
    let ct = xlate_mix(msg, key);
    let pt = uncall xlate_mix(ct, key);
    print("mixed =", ct.x, ct.y);
    print("back  =", pt.x, pt.y);
    var ok = 0;
    if pt.x == msg.x && pt.y == msg.y { ok = 1; }
    return ok;
}
