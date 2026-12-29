// hv_core.cy — the proved instruction cores and the encrypted guest cell.
//
// `op_core` and `op_handoff` are the hypervisor's two machine-word coupling
// steps: two i64 registers under a context immediate. Both are proved for ALL
// inputs (`prove`), translated against the host VM (`xlate`), and lowered with
// zero garbage bits (`therm`).
//
// `enc_guest` is a small reversible guest operation checked in ciphertext
// space by `enc_rev`: forward tables decode the output, backward tables
// recover the exact input labels.

// @budget garbage_bits 0
// @budget landauer_joules 0
// @xlate op_core, op_handoff, enc_guest
// @enc rev enc_guest

struct Core { x: i64, y: i64 }

rev host fn op_core(st: Core, imm: i64) -> Core {
    var x = st.x;
    var y = st.y;
    let s = rotl(imm, 7);
    let t = shr(imm, 3);
    x += y;
    x ^= s;
    y ^= x;
    y += t;
    x ^= ror(y, 5);
    return Core { x: x, y: y };
}

rev host fn op_handoff(st: Core, k: i64) -> Core {
    var x = st.x;
    var y = st.y;
    let s = rotl(k, 9);
    let t = shr(k, 5);
    y += x;
    y ^= s;
    x ^= ror(y, 7);
    x += t;
    y ^= x;
    return Core { x: x, y: y };
}

rev host fn enc_guest(st: Core, k: i64) -> Core {
    var x = st.x;
    var y = st.y;
    x ^= y;
    x += k;
    y ^= rotl(x, 9);
    return Core { x: x, y: y };
}

host fn main() -> i64 {
    let a = Core { x: 1234567890123, y: -987654321 };
    let ca = op_core(a, 424242);
    let pa = uncall op_core(ca, 424242);
    var ok1 = 0;
    if pa.x == a.x && pa.y == a.y { ok1 = 1; }
    print("op_core roundtrip ok =", ok1);

    let b = Core { x: -7777777777, y: 888888888 };
    let cb = op_handoff(b, 99117);
    let pb = uncall op_handoff(cb, 99117);
    var ok2 = 0;
    if pb.x == b.x && pb.y == b.y { ok2 = 1; }
    print("op_handoff roundtrip ok =", ok2);

    let m = Core { x: 77, y: -1234 };
    let c = enc_guest(m, 99);
    let p = uncall enc_guest(c, 99);
    var ok3 = 0;
    if p.x == m.x && p.y == m.y { ok3 = 1; }
    print("enc_guest roundtrip ok =", ok3);
    return ok1 * ok2 * ok3;
}
