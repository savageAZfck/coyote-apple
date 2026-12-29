// @budget garbage_bits 0
// @budget landauer_joules 0
// @xlate op_mix
// @enc rev op_mix
struct Alu { a: i64, b: i64 }

rev host fn op_mix(st: Alu, k: i64) -> Alu {
    var a = st.a;
    var b = st.b;
    if bitand(k, 1) == 1 {
        a += b;
    } else {
        b ^= k;
    } fi (bitand(k, 1) == 1);
    a ^= k;
    b <=> a;
    return Alu { a: a, b: b };
}

host fn main() -> i64 {
    let s = Alu { a: 1234567, b: -98765 };
    let t = op_mix(s, 424242);
    let u = uncall op_mix(t, 424242);
    print("t =", t.a, t.b);
    print("u =", u.a, u.b);
    var ok = 0;
    if u.a == s.a && u.b == s.b { ok = 1; }
    print("roundtrip ok =", ok);
    return ok;
}
