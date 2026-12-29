// revformer_core.cy — the single-token coupling core of layer 0
// (alpha, beta baked from the trained model; reduced-size proof target).
// @budget garbage_bits 0
// @budget landauer_joules 0
// @xlate core

struct Core { a: i64, b: i64 }

rev host fn core(st: Core) -> Core {
    var a = st.a;
    var b = st.b;
    a += shr(b, 8);
    a += shr(bitand(b, 1023), 6);
    b += shr(bitand(a, 1023), 6);
    return Core { a: a, b: b };
}

host fn main() -> i64 {
    let s0 = Core { a: 49, b: 24 };
    let f = core(s0);
    let r = uncall core(f);
    var ok = 0;
    if r.a == s0.a && r.b == s0.b { ok = 1; }
    print("core forward", f.a, f.b);
    print("core roundtrip ok =", ok);
    return ok;
}
