// revmind — the reversible mind: a coupling-block mind that can run
// its own training episode backward, bit-for-bit. (Phase 8 capstone
// of REVERSIBLE.md: "a mind you can run backwards.")
//
// The mind is one coupling transition over 8 Q8 lanes:
//   even lanes += a_i * odd lanes / 256        (a = gains 0..3)
//   odd  lanes += b_i * even lanes / 256       (b = gains 4..7)
// a bijective map for any gains (triangular coupling, the RevNet
// primitive `revlayer` uses). The mind EXTENDS the transition by
// applying it to its state; here it is trained to distill a teacher
// mind's transition (true gains a*=(160,-96,64,224), b*=(-128,80,192,-64))
// on 4 seed states, by SGD whose optimizer step is a `rev host fn`:
//
//   rev host fn train_step(st: Mind, g: Grad) -> Mind
//     per-gain -= gradient, plus a cross-coupled shear on b0.
//
// Training 10,000 steps forward, then `uncall train_step` down the
// gradient tape walks the whole episode backward: the mind passes
// exactly through its best-ever weights at the best step
// (rewind_to_best = 1, no snapshot was stored) and lands on its birth
// weights (all zero) with xor_diff = 0. Retraining reproduces the
// trained weights exactly; poking one gain mid-unlearn breaks the
// landing (tamper_diff != 0) — genuine inversion, not replay.
//
//   coyote-apple run examples/revmind.cy
//   coyote-apple revcheck examples/revmind.cy

struct Mind { a0: i64, a1: i64, a2: i64, a3: i64, b0: i64, b1: i64, b2: i64, b3: i64 }
struct Grad { g0: i64, g1: i64, g2: i64, g3: i64, h0: i64, h1: i64, h2: i64, h3: i64, fl: i64 }

rev host fn train_step(st: Mind, g: Grad) -> Mind {
    var a0 = st.a0;
    var a1 = st.a1;
    var a2 = st.a2;
    var a3 = st.a3;
    var b0 = st.b0;
    var b1 = st.b1;
    var b2 = st.b2;
    var b3 = st.b3;
    a0 -= g.g0;
    a1 -= g.g1;
    a2 -= g.g2;
    a3 -= g.g3;
    b0 -= g.h0;
    b1 -= g.h1;
    b2 -= g.h2;
    b3 -= g.h3;
    if g.fl == 1 {
        b0 += shr(a0, 6) - shl(shr(a0, 63), 58);
    } else {
        b0 -= shr(a0, 6) - shl(shr(a0, 63), 58);
    } fi (g.fl == 1);
    return Mind { a0: a0, a1: a1, a2: a2, a3: a3, b0: b0, b1: b1, b2: b2, b3: b3 };
}

host fn main() -> i64 {
    // seeds: 4 states x 8 lanes (Q8), flat
    var seeds: [i64] = [];
    push(seeds, 256); push(seeds, -128); push(seeds, 384); push(seeds, 0);
    push(seeds, 128); push(seeds, -256); push(seeds, 64); push(seeds, 512);
    push(seeds, -384); push(seeds, 256); push(seeds, 0); push(seeds, 512);
    push(seeds, -64); push(seeds, 192); push(seeds, -128); push(seeds, 96);
    push(seeds, 0); push(seeds, 0); push(seeds, 512); push(seeds, -256);
    push(seeds, 256); push(seeds, 256); push(seeds, -384); push(seeds, 128);
    push(seeds, 512); push(seeds, 64); push(seeds, -256); push(seeds, 128);
    push(seeds, -192); push(seeds, 0); push(seeds, 320); push(seeds, -320);

    // teacher targets (teacher gains a*=(160,-96,64,224), b*=(-128,80,192,-64))
    var tgts: [i64] = [];
    var si = 0;
    while si < 4 {
        let bx = si * 8;
        let x0 = seeds[bx]; let x1 = seeds[bx + 1]; let x2 = seeds[bx + 2]; let x3 = seeds[bx + 3];
        let x4 = seeds[bx + 4]; let x5 = seeds[bx + 5]; let x6 = seeds[bx + 6]; let x7 = seeds[bx + 7];
        let y0 = x0 + (160 * x4) / 256;
        let y1 = x1 + (-96 * x5) / 256;
        let y2 = x2 + (64 * x6) / 256;
        let y3 = x3 + (224 * x7) / 256;
        push(tgts, y0); push(tgts, y1); push(tgts, y2); push(tgts, y3);
        push(tgts, x4 + (-128 * y0) / 256);
        push(tgts, x5 + (80 * y1) / 256);
        push(tgts, x6 + (192 * y2) / 256);
        push(tgts, x7 + (-64 * y3) / 256);
        si += 1;
    }

    var st = Mind { a0: 0, a1: 0, a2: 0, a3: 0, b0: 0, b1: 0, b2: 0, b3: 0 };
    var g0s: [i64] = [];
    var g1s: [i64] = [];
    var g2s: [i64] = [];
    var g3s: [i64] = [];
    var h0s: [i64] = [];
    var h1s: [i64] = [];
    var h2s: [i64] = [];
    var h3s: [i64] = [];
    var ac0 = 0;
    var ac1 = 0;
    var ac2 = 0;
    var ac3 = 0;
    var ah0 = 0;
    var ah1 = 0;
    var ah2 = 0;
    var ah3 = 0;
    let GDIV = 16384;
    var best_loss = 9223372036854775807;
    var best_step = 0;
    var best_mind = st;

    var k = 0;
    while k < 10000 {
        let bx = (k % 4) * 8;
        let x0 = seeds[bx]; let x1 = seeds[bx + 1]; let x2 = seeds[bx + 2]; let x3 = seeds[bx + 3];
        let x4 = seeds[bx + 4]; let x5 = seeds[bx + 5]; let x6 = seeds[bx + 6]; let x7 = seeds[bx + 7];
        let y0 = x0 + (st.a0 * x4) / 256;
        let y1 = x1 + (st.a1 * x5) / 256;
        let y2 = x2 + (st.a2 * x6) / 256;
        let y3 = x3 + (st.a3 * x7) / 256;
        let z0 = y0;
        let z1 = y1;
        let z2 = y2;
        let z3 = y3;
        let z4 = x4 + (st.b0 * y0) / 256;
        let z5 = x5 + (st.b1 * y1) / 256;
        let z6 = x6 + (st.b2 * y2) / 256;
        let z7 = x7 + (st.b3 * y3) / 256;
        let e0 = z0 - tgts[bx];
        let e1 = z1 - tgts[bx + 1];
        let e2 = z2 - tgts[bx + 2];
        let e3 = z3 - tgts[bx + 3];
        let e4 = z4 - tgts[bx + 4];
        let e5 = z5 - tgts[bx + 5];
        let e6 = z6 - tgts[bx + 6];
        let e7 = z7 - tgts[bx + 7];
        let dv0 = e0 + (st.b0 * e4) / 256;
        let dv1 = e1 + (st.b1 * e5) / 256;
        let dv2 = e2 + (st.b2 * e6) / 256;
        let dv3 = e3 + (st.b3 * e7) / 256;
        ac0 += dv0 * x4;
        let g0 = ac0 / GDIV;
        ac0 -= g0 * GDIV;
        ac1 += dv1 * x5;
        let g1 = ac1 / GDIV;
        ac1 -= g1 * GDIV;
        ac2 += dv2 * x6;
        let g2 = ac2 / GDIV;
        ac2 -= g2 * GDIV;
        ac3 += dv3 * x7;
        let g3 = ac3 / GDIV;
        ac3 -= g3 * GDIV;
        ah0 += e4 * y0;
        let h0 = ah0 / GDIV;
        ah0 -= h0 * GDIV;
        ah1 += e5 * y1;
        let h1 = ah1 / GDIV;
        ah1 -= h1 * GDIV;
        ah2 += e6 * y2;
        let h2 = ah2 / GDIV;
        ah2 -= h2 * GDIV;
        ah3 += e7 * y3;
        let h3 = ah3 / GDIV;
        ah3 -= h3 * GDIV;
        var fl = -1;
        if k % 2 == 0 { fl = 1; }
        push(g0s, g0); push(g1s, g1); push(g2s, g2); push(g3s, g3);
        push(h0s, h0); push(h1s, h1); push(h2s, h2); push(h3s, h3);
        st = train_step(st, Grad {
            g0: g0, g1: g1, g2: g2, g3: g3,
            h0: h0, h1: h1, h2: h2, h3: h3, fl: fl,
        });
        k += 1;
        if k % 250 == 0 {
            var loss = 0;
            var s2 = 0;
            while s2 < 4 {
                let qx = s2 * 8;
                let sx0 = seeds[qx]; let sx1 = seeds[qx + 1]; let sx2 = seeds[qx + 2]; let sx3 = seeds[qx + 3];
                let sx4 = seeds[qx + 4]; let sx5 = seeds[qx + 5]; let sx6 = seeds[qx + 6]; let sx7 = seeds[qx + 7];
                let sy0 = sx0 + (st.a0 * sx4) / 256;
                let sy1 = sx1 + (st.a1 * sx5) / 256;
                let sy2 = sx2 + (st.a2 * sx6) / 256;
                let sy3 = sx3 + (st.a3 * sx7) / 256;
                let sz4 = sx4 + (st.b0 * sy0) / 256 - tgts[qx + 4];
                let sz5 = sx5 + (st.b1 * sy1) / 256 - tgts[qx + 5];
                let sz6 = sx6 + (st.b2 * sy2) / 256 - tgts[qx + 6];
                let sz7 = sx7 + (st.b3 * sy3) / 256 - tgts[qx + 7];
                let se0 = sy0 - tgts[qx];
                let se1 = sy1 - tgts[qx + 1];
                let se2 = sy2 - tgts[qx + 2];
                let se3 = sy3 - tgts[qx + 3];
                loss += se0 * se0 + se1 * se1 + se2 * se2 + se3 * se3
                    + sz4 * sz4 + sz5 * sz5 + sz6 * sz6 + sz7 * sz7;
                s2 += 1;
            }
            loss = loss / 32;
            if loss < best_loss {
                best_loss = loss;
                best_step = k;
                best_mind = st;
            }
            print("F", k, loss, st.a0, st.b0);
        }
    }
    print("TRAINED", st.a0, st.a1, st.a2, st.a3, st.b0, st.b1, st.b2, st.b3);
    print("BEST", best_step, best_loss);

    // ---- unlearn the episode: uncall down the gradient tape ----
    var u = st;
    var hit_best = 0;
    var ku = 10000;
    while ku > 0 {
        ku -= 1;
        var fl = -1;
        if ku % 2 == 0 { fl = 1; }
        u = uncall train_step(u, Grad {
            g0: g0s[ku], g1: g1s[ku], g2: g2s[ku], g3: g3s[ku],
            h0: h0s[ku], h1: h1s[ku], h2: h2s[ku], h3: h3s[ku], fl: fl,
        });
        if ku == best_step {
            if u.a0 == best_mind.a0 && u.a1 == best_mind.a1 && u.a2 == best_mind.a2 && u.a3 == best_mind.a3
                && u.b0 == best_mind.b0 && u.b1 == best_mind.b1 && u.b2 == best_mind.b2 && u.b3 == best_mind.b3 {
                hit_best = 1;
            }
        }
        if ku % 250 == 0 {
            var loss = 0;
            var s2 = 0;
            while s2 < 4 {
                let qx = s2 * 8;
                let sx0 = seeds[qx]; let sx1 = seeds[qx + 1]; let sx2 = seeds[qx + 2]; let sx3 = seeds[qx + 3];
                let sx4 = seeds[qx + 4]; let sx5 = seeds[qx + 5]; let sx6 = seeds[qx + 6]; let sx7 = seeds[qx + 7];
                let sy0 = sx0 + (u.a0 * sx4) / 256;
                let sy1 = sx1 + (u.a1 * sx5) / 256;
                let sy2 = sx2 + (u.a2 * sx6) / 256;
                let sy3 = sx3 + (u.a3 * sx7) / 256;
                let sz4 = sx4 + (u.b0 * sy0) / 256 - tgts[qx + 4];
                let sz5 = sx5 + (u.b1 * sy1) / 256 - tgts[qx + 5];
                let sz6 = sx6 + (u.b2 * sy2) / 256 - tgts[qx + 6];
                let sz7 = sx7 + (u.b3 * sy3) / 256 - tgts[qx + 7];
                let se0 = sy0 - tgts[qx];
                let se1 = sy1 - tgts[qx + 1];
                let se2 = sy2 - tgts[qx + 2];
                let se3 = sy3 - tgts[qx + 3];
                loss += se0 * se0 + se1 * se1 + se2 * se2 + se3 * se3
                    + sz4 * sz4 + sz5 * sz5 + sz6 * sz6 + sz7 * sz7;
                s2 += 1;
            }
            print("U", ku, loss / 32, u.a0, u.b0);
        }
    }
    var diff = 0;
    diff = bitxor(diff, u.a0);
    diff = bitxor(diff, u.a1);
    diff = bitxor(diff, u.a2);
    diff = bitxor(diff, u.a3);
    diff = bitxor(diff, u.b0);
    diff = bitxor(diff, u.b1);
    diff = bitxor(diff, u.b2);
    diff = bitxor(diff, u.b3);
    print("xor_diff =", diff);
    print("rewind_to_best =", hit_best);
    var ok = 0;
    if diff == 0 { ok = 1; }
    if hit_best == 0 { ok = 0; }
    print("exact_factory_reset =", ok);

    // ---- retrain deterministically, tamper mid-unlearn ----
    var t = Mind { a0: 0, a1: 0, a2: 0, a3: 0, b0: 0, b1: 0, b2: 0, b3: 0 };
    k = 0;
    while k < 10000 {
        var fl = -1;
        if k % 2 == 0 { fl = 1; }
        t = train_step(t, Grad {
            g0: g0s[k], g1: g1s[k], g2: g2s[k], g3: g3s[k],
            h0: h0s[k], h1: h1s[k], h2: h2s[k], h3: h3s[k], fl: fl,
        });
        k += 1;
    }
    var rm = 0;
    if t.a0 == st.a0 && t.a1 == st.a1 && t.a2 == st.a2 && t.a3 == st.a3
        && t.b0 == st.b0 && t.b1 == st.b1 && t.b2 == st.b2 && t.b3 == st.b3 { rm = 1; }
    print("retrain_matches =", rm);
    ku = 10000;
    while ku > 0 {
        ku -= 1;
        if ku == 4999 { t.a0 = t.a0 + 1; }
        var fl = -1;
        if ku % 2 == 0 { fl = 1; }
        t = uncall train_step(t, Grad {
            g0: g0s[ku], g1: g1s[ku], g2: g2s[ku], g3: g3s[ku],
            h0: h0s[ku], h1: h1s[ku], h2: h2s[ku], h3: h3s[ku],
            fl: fl,
        });
    }
    var tdiff = 0;
    tdiff = bitxor(tdiff, t.a0);
    tdiff = bitxor(tdiff, t.a1);
    tdiff = bitxor(tdiff, t.a2);
    tdiff = bitxor(tdiff, t.a3);
    tdiff = bitxor(tdiff, t.b0);
    tdiff = bitxor(tdiff, t.b1);
    tdiff = bitxor(tdiff, t.b2);
    tdiff = bitxor(tdiff, t.b3);
    print("tamper_diff =", tdiff);
    var tok = 0;
    if t.a0 != 0 { tok = 1; }
    if t.a1 != 0 { tok = 1; }
    if t.a2 != 0 { tok = 1; }
    if t.a3 != 0 { tok = 1; }
    if t.b0 != 0 { tok = 1; }
    if t.b1 != 0 { tok = 1; }
    if t.b2 != 0 { tok = 1; }
    if t.b3 != 0 { tok = 1; }
    print("tamper_detected =", tok);
    if ok == 1 && tok == 1 { return 1; }
    return 0;
}
