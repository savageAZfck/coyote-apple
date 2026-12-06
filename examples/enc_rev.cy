// enc_rev.cy — encrypted reversible computation.
//
// `enc_mix` is a reversible ARX mixer. `enc_rev` lowers it to a
// NOT/CNOT/Toffoli netlist and garbles it: every wire version gets two
// 128-bit labels, every gate becomes a table of one-time-pad encrypted
// output labels, and the evaluator runs by table lookup. Reversibility
// gives a backward table per gate, so the same program uncomputes in
// ciphertext space — the backward pass recovers the initial labels bit
// for bit, never a plaintext.
//
//   coyote-apple enc_rev examples/enc_rev.cy
//   coyote-apple certify examples/enc_rev.cy -o enc_rev.cert.json

// @enc rev enc_mix

struct Pair { x: i64, y: i64 }

rev host fn enc_mix(st: Pair, key: i64) -> Pair {
    var x = st.x;
    var y = st.y;
    x += y; x ^= rotl(y, 7); x ^= key;
    y += x; y ^= ror(x, 11); y ^= rotl(key, 5);
    x += y; x ^= rotl(y, 13);
    y += x; y ^= ror(x, 17);
    return Pair { x: x, y: y };
}

host fn main() -> i64 {
    let msg = Pair { x: 1234567890123456789, y: -9876543210987 };
    let key = 424242;
    let ct = enc_mix(msg, key);
    let pt = uncall enc_mix(ct, key);
    print("plain =", msg.x, msg.y);
    print("mixed =", ct.x, ct.y);
    print("back  =", pt.x, pt.y);
    var ok = 0;
    if pt.x == msg.x && pt.y == msg.y { ok = 1; }
    print("roundtrip =", ok);
    return ok;
}
