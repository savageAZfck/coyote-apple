// noninterference_bad.cy — three ways an organism leaks its internals.
//
// `flow` rejects all three. The interesting one is `implicit_leak`:
// the secret never appears in a printed value or a returned value, it
// only decides *which* public value is produced. A value-taint pass
// misses it; the program-counter label does not.
//
//   coyote-apple flow examples/noninterference_bad.cy   # exit 1

// @secret arg:implicit_leak.k
// @secret arg:direct_leak.k
// @secret arg:print_leak.k

host fn implicit_leak(k: i64) -> i64 {
    var o = 0;
    if k == 0 {
        o = 1;                  // branch taken depends on the secret
    }
    return o;
}

host fn direct_leak(k: i64) -> i64 {
    var o = 0;
    o = k;                      // secret copied into a public local
    return o;
}

host fn print_leak(k: i64) -> i64 {
    print("key", k);            // secret crosses stdout
    return 0;
}

host fn main() -> i64 {
    return implicit_leak(1) + direct_leak(2) + print_leak(3);
}
