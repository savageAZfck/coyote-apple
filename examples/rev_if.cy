// rev_if — `fi`, the dual-branch reversible conditional, lowered to gates.
//
// `if test { A } else { B } fi assertion;` runs the branch `test` selects
// and requires the exit assertion to equal that choice, so the inverse can
// route back. `rev_emit` lowers both branches on private state copies and
// selects with the test bit; the inverse is still just the reversed gate
// list.
struct Pair { x: i64, y: i64 }

rev host fn branchmix(st: Pair, key: i64) -> Pair {
    var x = st.x;
    var y = st.y;

    if bitand(key, 1) == 1 {
        x += y;
        x ^= rotl(y, 7);
        y ^= 1515870810;
    } else {
        y -= x;
        y ^= ror(x, 11);
        x ^= 252645135;
    } fi (bitand(key, 1) == 1);

    x += y;
    y <=> x;
    return Pair { x: x, y: y };
}

host fn main() -> i64 {
    let msg = Pair { x: 123456789, y: 987654321 };
    let key = 424242;
    let ct = branchmix(msg, key);
    let pt = uncall branchmix(ct, key);
    print("cipher =", ct.x, ct.y);
    print("plain  =", pt.x, pt.y);
    var ok = 0;
    if pt.x == msg.x && pt.y == msg.y { ok = 1; }
    print("rev_if roundtrip ok =", ok);
    return ok;
}
