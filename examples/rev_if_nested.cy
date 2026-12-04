struct S { a: i64, b: i64, c: i64 }

rev host fn nest(st: S, k: i64) -> S {
    var a = st.a;
    var b = st.b;
    var c = st.c;

    if a < b {
        c ^= 42;
        if bitand(k, 2) != 0 {
            c += a;
        } else {
            c -= b;
        } fi (bitand(k, 2) != 0);
    } else {
        c += 7;
        if bitand(k, 4) != 0 {
            c ^= 3;
        } else {
            c ^= 5;
        } fi (bitand(k, 4) != 0);
    } fi (a < b);

    a ^= b;
    b += c;
    return S { a: a, b: b, c: c };
}

host fn main() -> i64 {
    let msg = S { a: 9, b: -4, c: 77 };
    let ct = nest(msg, 6);
    let pt = uncall nest(ct, 6);
    var ok = 0;
    if pt.a == msg.a && pt.b == msg.b && pt.c == msg.c { ok = 1; }
    return ok;
}
