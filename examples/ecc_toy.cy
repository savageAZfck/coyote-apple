// ecc_toy — toy elliptic-curve discrete log in Coyote.
//
// This does not break real ECC. It solves the discrete log on a 19-point
// toy curve by brute force. A real P-256 key needs about 2^128 steps, or
// a large fault-tolerant quantum computer running Shor's algorithm.
//
// Curve: y^2 = x^3 + 2x + 2 (mod 17)
// Generator: G = (5, 1), order 19. (0, 0) is the point at infinity.

struct Point { x: i64, y: i64 }

host fn modp(a: i64) -> i64 {
    var r = a % 17;
    if r < 0 { r += 17; }
    return r;
}

host fn invp(a: i64) -> i64 {
    var i = 1;
    while i < 17 {
        if modp(a * i) == 1 { return i; }
        i += 1;
    }
    return 0;
}

host fn padd(p: Point, q: Point) -> Point {
    if p.x == 0 && p.y == 0 { return q; }
    if q.x == 0 && q.y == 0 { return p; }
    var lam = 0;
    if p.x == q.x {
        if p.y == q.y {
            lam = modp((3 * p.x * p.x + 2) * invp(2 * p.y));
        } else {
            return Point { x: 0, y: 0 };
        }
    } else {
        lam = modp((q.y - p.y) * invp(q.x - p.x));
    }
    let x3 = modp(lam * lam - p.x - q.x);
    let y3 = modp(lam * (p.x - x3) - p.y);
    return Point { x: x3, y: y3 };
}

host fn pmul(p: Point, k: i64) -> Point {
    var acc = Point { x: 0, y: 0 };
    var base = p;
    var e = k;
    while e > 0 {
        if e % 2 == 1 { acc = padd(acc, base); }
        base = padd(base, base);
        e = e / 2;
    }
    return acc;
}

host fn recover(q: Point, g: Point) -> i64 {
    var cur = Point { x: 0, y: 0 };
    var d = 1;
    while d < 20 {
        cur = padd(cur, g);
        if cur.x == q.x && cur.y == q.y { return d; }
        d += 1;
    }
    return 0;
}

host fn main() -> i64 {
    let g = Point { x: 5, y: 1 };
    let secret = 7;
    let q = pmul(g, secret);
    let found = recover(q, g);
    print("curve: y^2 = x^3 + 2x + 2 mod 17");
    print("G =", g.x, g.y);
    print("Q =", q.x, q.y);
    print("recovered d =", found);
    var ok = 0;
    if found == secret { ok = 1; }
    print("toy ECC break ok =", ok);
    return ok;
}
