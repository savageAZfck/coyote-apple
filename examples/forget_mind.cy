// forget_mind — perfect forgetting: a mind that unlearns bit-for-bit.
//
// Exact unlearning is an open problem in machine learning: once a model
// trains on data, removing that data's influence is approximate at best.
// Here it is exact by construction. The optimizer step is a `rev host fn`
// on the full weight state, so the compiler derives its inverse and
// `uncall` walks the entire training run backward — no checkpoint, no
// snapshot tape, just the gradient tape (one Grad per step).
//
//   coyote-apple run examples/forget_mind.cy      (the demo)
//   coyote-apple revcheck examples/forget_mind.cy (inv o f = id, max|d| = 0)
//
// The mind is a fixed-point (Q8) quadratic regressor
// y ~ w1*x + w2*x^2/256 + b over 8 samples of y = x^2/256 - x/2 + 1
// (true weights w1=-128, w2=256, b=256). Gradients use error feedback
// (host-side remainders) so integer truncation cannot stall learning.
// The rev step is SGD per weight plus a cross-coupled shear
// (`b += fl*(w2/64)`, fl alternating +1/-1): the derived inverse must
// mirror the shear at the exact point where w2 holds its post-update
// value — hand-deriving that for 10,000 steps across the whole run is
// exactly the error-prone work the compiler removes.
//
// Beats: train 10,000 steps (loss -> ~0) -> unlearn all 10,000 (loss
// retraces the forward curve exactly, same values in reverse) ->
// xor_diff = 0 at birth -> retrain lands on identical weights ->
// tamper test: poke one weight mid-unlearn and the landing diff goes
// nonzero, proving genuine inversion, not snapshot replay.

struct Mind { w1: i64, w2: i64, b: i64 }
struct Grad { g1: i64, g2: i64, gb: i64, fl: i64 }

rev host fn learn_step(st: Mind, g: Grad) -> Mind {
    var w1 = st.w1;
    var w2 = st.w2;
    var b = st.b;
    w1 -= g.g1;
    w2 -= g.g2;
    b -= g.gb;
    if g.fl == 1 {
        b += shr(w2, 6) - shl(shr(w2, 63), 58);
    } else {
        b -= shr(w2, 6) - shl(shr(w2, 63), 58);
    } fi (g.fl == 1);
    return Mind { w1: w1, w2: w2, b: b };
}

host fn main() -> i64 {
    // dataset (Q8): y = x*x/256 - x/2 + 256
    var xs: [i64] = [];
    var ys: [i64] = [];
    push(xs, -512); push(ys, 1536);
    push(xs, -384); push(ys, 1024);
    push(xs, -256); push(ys, 640);
    push(xs, -128); push(ys, 384);
    push(xs, 0);    push(ys, 256);
    push(xs, 128);  push(ys, 256);
    push(xs, 256);  push(ys, 384);
    push(xs, 384);  push(ys, 640);

    var st = Mind { w1: 0, w2: 0, b: 0 };
    var g1s: [i64] = [];
    var g2s: [i64] = [];
    var gbs: [i64] = [];
    var a1 = 0;
    var a2 = 0;
    var ab = 0;

    // ---- train 10,000 steps ----
    var k = 0;
    while k < 10000 {
        let xi = xs[k % 8];
        let f1 = xi;
        let f2 = (xi * xi) / 256;
        let pred = (st.w1 * f1 + st.w2 * f2) / 256 + st.b;
        let e = pred - ys[k % 8];
        a1 += e * f1;
        let g1 = a1 / 4096;
        a1 -= g1 * 4096;
        a2 += e * f2;
        let g2 = a2 / 4096;
        a2 -= g2 * 4096;
        ab += e;
        let gb = ab / 64;
        ab -= gb * 64;
        var fl = -1;
        if k % 2 == 0 { fl = 1; }
        push(g1s, g1);
        push(g2s, g2);
        push(gbs, gb);
        st = learn_step(st, Grad { g1: g1, g2: g2, gb: gb, fl: fl });
        k += 1;
        if k % 250 == 0 {
            var loss = 0;
            var j = 0;
            while j < 8 {
                let xj = xs[j];
                let pj = (st.w1 * xj + st.w2 * (xj * xj) / 256) / 256 + st.b;
                let ej = pj - ys[j];
                loss += ej * ej;
                j += 1;
            }
            print("F", k, loss / 8, st.w1, st.w2, st.b);
        }
    }
    print("TRAINED", st.w1, st.w2, st.b);

    // ---- unlearn: invert all 10,000 steps, newest first ----
    var u = st;
    var ku = 10000;
    while ku > 0 {
        ku -= 1;
        var fl = -1;
        if ku % 2 == 0 { fl = 1; }
        u = uncall learn_step(u, Grad {
            g1: g1s[ku], g2: g2s[ku], gb: gbs[ku], fl: fl,
        });
        if (ku + 1) % 250 == 0 {
            var loss = 0;
            var j = 0;
            while j < 8 {
                let xj = xs[j];
                let pj = (u.w1 * xj + u.w2 * (xj * xj) / 256) / 256 + u.b;
                let ej = pj - ys[j];
                loss += ej * ej;
                j += 1;
            }
            print("U", ku, loss / 8, u.w1, u.w2, u.b);
        }
    }
    var diff = 0;
    diff = bitxor(diff, u.w1);
    diff = bitxor(diff, u.w2);
    diff = bitxor(diff, u.b);
    print("xor_diff =", diff);
    var ok = 0;
    if diff == 0 { ok = 1; }
    print("exact_factory_reset =", ok);

    // ---- retrain deterministically, then tamper mid-unlearn ----
    var t = Mind { w1: 0, w2: 0, b: 0 };
    k = 0;
    while k < 10000 {
        var fl = -1;
        if k % 2 == 0 { fl = 1; }
        t = learn_step(t, Grad {
            g1: g1s[k], g2: g2s[k], gb: gbs[k], fl: fl,
        });
        k += 1;
    }
    var rm = 0;
    if t.w1 == st.w1 && t.w2 == st.w2 && t.b == st.b { rm = 1; }
    print("retrain_matches =", rm);
    ku = 10000;
    while ku > 0 {
        ku -= 1;
        if ku == 4999 { t.w1 = t.w1 + 1; }
        var fl = -1;
        if ku % 2 == 0 { fl = 1; }
        t = uncall learn_step(t, Grad {
            g1: g1s[ku], g2: g2s[ku], gb: gbs[ku], fl: fl,
        });
    }
    var tdiff = 0;
    tdiff = bitxor(tdiff, t.w1);
    tdiff = bitxor(tdiff, t.w2);
    tdiff = bitxor(tdiff, t.b);
    print("tamper_diff =", tdiff);
    var tok = 0;
    if tdiff != 0 { tok = 1; }
    print("tamper_detected =", tok);
    if ok == 1 && tok == 1 { return 1; }
    return 0;
}
