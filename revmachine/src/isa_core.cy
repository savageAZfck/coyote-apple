// ISA core — all-input proof for the extended instruction set:
// register XOR, swap, guarded controlled swap, add, rotate/shift XOR,
// Toffoli XOR (and), three-way XOR. State: two i64 words + key k (192 bits).
// @budget garbage_bits 0
// @budget landauer_joules 0
// @xlate op_new
// @enc rev op_new
struct Word2 { a: i64, b: i64 }

rev host fn op_new(st: Word2, k: i64) -> Word2 {
    var a = st.a;
    var b = st.b;
    a ^= rotl(b, 7);
    b ^= shr(a, 3);
    b ^= bitand(a, k);
    a ^= shl(b, 5);
    b ^= ror(a, 11);
    a ^= bitxor(b, k);
    a += 9;
    if bitand(k, 1) == 1 {
        a <=> b;
    } else {
        a ^= 0;
    } fi (bitand(k, 1) == 1);
    return Word2 { a: a, b: b };
}

host fn main() -> i64 {
    let s = Word2 { a: 1234567, b: -98765 };
    let t = op_new(s, 424242);
    let u = uncall op_new(t, 424242);
    print("t =", t.a, t.b);
    print("u =", u.a, u.b);
    var ok = 0;
    if u.a == s.a && u.b == s.b { ok = 1; }
    print("roundtrip ok =", ok);
    return ok;
}
