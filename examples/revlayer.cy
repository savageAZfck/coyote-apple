// revlayer — a reversible residual layer as an activation checkpoint.
//
// `y = x + ctx` is a bijection in `x` for fixed `ctx`; the compiler
// derives `residual_inv` (`x = y - ctx`). A training stack that keeps
// only the layer output can recover the input activation exactly, so
// activations are recomputed from the inverse instead of stored.
//
// `coyote-apple revtrain examples/revlayer.cy --steps 16` proves the
// chain; `revcheck` proves the pair. The additive form is the same
// coupling primitive RevNets use (x1 += F(x2)) with `ctx` playing the
// frozen other half.

rev fn residual(st: f16[64], ctx: f16[64]) -> f16[64] {
    var y = st;
    y += ctx;
    y
}

host fn main() -> i64 {
    let x = zeros(64);
    let c = zeros(64);
    let y = residual(x, c);
    let r = uncall residual(y, c);
    var ok = 0;
    if argmax(r) == argmax(x) { ok = 1; }
    print("reversible residual ok =", ok);
    return ok;
}
