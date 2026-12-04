// rev_ops — the full gate-lowerable host ARX surface.
//
// `rev_emit` lowers this to NOT/CNOT/Toffoli and proves the netlist
// against the reference interpreter, then reverses the gate list and
// requires every wire (ancillas included) to return. The inverse is
// never written: it is the reverse gate list.
//
// Covers: struct-of-i64 state, pure `let` schedules, `+=`, `-=`, `^=`,
// `<=>`, and every pure native — bitand, bitor, bitxor, shl, shr,
// rotl, ror.
struct Pair { x: i64, y: i64 }

rev host fn blend(st: Pair, key: i64) -> Pair {
    var x = st.x;
    var y = st.y;

    // pure key schedule — lowered lazily at each use
    let a = bitor(bitand(key, 255), 17);
    let b = bitxor(a, shr(key, 7));

    x += a;
    x -= b;
    x ^= ror(y, 9);
    x <=> y;
    y ^= shl(key, 3);
    y += rotl(b, 5);
    y ^= 1515870810;

    return Pair { x: x, y: y };
}

host fn main() -> i64 {
    let msg = Pair { x: 1234567890123456789, y: -9876543210987 };
    let key = 424242;
    let ct = blend(msg, key);
    let pt = uncall blend(ct, key);
    print("cipher =", ct.x, ct.y);
    print("plain  =", pt.x, pt.y);
    var ok = 0;
    if pt.x == msg.x && pt.y == msg.y { ok = 1; }
    print("rev_ops roundtrip ok =", ok);
    return ok;
}
