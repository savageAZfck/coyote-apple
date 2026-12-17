// synapse_swarm.cy — the S.Y.N.A.P.S.E. swarm actuation organism.
//
// A 16-drone swarm driven by real loopback UDP telemetry: fixed-size
// preallocated rings, CRC/token/replay/bounds sanitization, a compiler-
// verified reversible fixed-point swarm core (revcheck max|Δ| = 0) with
// instant uncall rollback, and the neural actuation policy lowered to
// bare Apple silicon — `fn policy_ane` on the ANE, `gpu fn policy_gpu`
// on Metal. No Python, no CUDA, no TensorRT.
//
// The real-time tick loop lives in src/synapse.rs (native Rust, zero
// hot-loop heap allocation); this organism owns the reversible core and
// orchestrates the run through the `syn_*` externs.

cap print, witness, synapse

extern det fn syn_open(ticks: i64, attack_mod: i64) -> i64 cap synapse;
extern det fn syn_mirror(words: [i64], valid: i64) -> [i64] cap synapse;
extern det fn syn_hot_loop() -> i64 cap synapse;
extern det fn syn_report() -> str cap synapse;

param w1: frozen f16[64, 64]
param b1: frozen f16[64]
param w2: frozen f16[64, 64]
param b2: frozen f16[64]

// ANE stratum: 64→64 GELU MLP
fn policy_ane(x: f16[64]) -> f16[64] {
    gelu(x @ w1 + b1) @ w2 + b2
}

// Metal GPU stratum: same network, lowered to MSL / simdgroup GEMM
gpu fn policy_gpu(x: f16[64]) -> f16[64] {
    gelu(x @ w1 + b1) @ w2 + b2
}

struct Swarm {
    x0: i64, x1: i64, x2: i64, x3: i64,
    x4: i64, x5: i64, x6: i64, x7: i64,
    x8: i64, x9: i64, x10: i64, x11: i64,
    x12: i64, x13: i64, x14: i64, x15: i64,
    y0: i64, y1: i64, y2: i64, y3: i64,
    y4: i64, y5: i64, y6: i64, y7: i64,
    y8: i64, y9: i64, y10: i64, y11: i64,
    y12: i64, y13: i64, y14: i64, y15: i64,
    vx0: i64, vx1: i64, vx2: i64, vx3: i64,
    vx4: i64, vx5: i64, vx6: i64, vx7: i64,
    vx8: i64, vx9: i64, vx10: i64, vx11: i64,
    vx12: i64, vx13: i64, vx14: i64, vx15: i64,
    vy0: i64, vy1: i64, vy2: i64, vy3: i64,
    vy4: i64, vy5: i64, vy6: i64, vy7: i64,
    vy8: i64, vy9: i64, vy10: i64, vy11: i64,
    vy12: i64, vy13: i64, vy14: i64, vy15: i64,
}

// Signed fixed-point shift of the potential-field spread by 8 bits
// (Q8.8 gain). `shr` is logical, so the sign bit fills the top byte.
rev host fn kick8(st: i64, spread: i64) -> i64 {
    var v = st;
    let f = bitor(shr(spread, 8), 0 - shl(shr(spread, 63), 8));
    v += f;
    return v;
}

// Reversible integer collision-avoidance potential-field core.
//
// Each drone keeps Q8.8 fixed-point x, y, vx, vy. The harmonic
// repulsive potential U = sum_{i<j} ||p_i - p_j||^2 gives drone i the
// integer force F_i = sum_{j != i} (p_i - p_j) = 16*p_i - sum_j p_j,
// scaled by 2^-8. Symplectic Euler: v += F>>8, then x += v.
// `valid == 1` advances the swarm; `valid == 0` is the quarantine
// branch (sanitized/bad frame) and moves no drone. Every update is a
// shear whose RHS reads other time-slices only, so the derived inverse
// (uncall) restores the state bit-exactly.
rev host fn swarm_step(st: Swarm, valid: i64) -> Swarm {
    var x0 = st.x0;
    var x1 = st.x1;
    var x2 = st.x2;
    var x3 = st.x3;
    var x4 = st.x4;
    var x5 = st.x5;
    var x6 = st.x6;
    var x7 = st.x7;
    var x8 = st.x8;
    var x9 = st.x9;
    var x10 = st.x10;
    var x11 = st.x11;
    var x12 = st.x12;
    var x13 = st.x13;
    var x14 = st.x14;
    var x15 = st.x15;
    var y0 = st.y0;
    var y1 = st.y1;
    var y2 = st.y2;
    var y3 = st.y3;
    var y4 = st.y4;
    var y5 = st.y5;
    var y6 = st.y6;
    var y7 = st.y7;
    var y8 = st.y8;
    var y9 = st.y9;
    var y10 = st.y10;
    var y11 = st.y11;
    var y12 = st.y12;
    var y13 = st.y13;
    var y14 = st.y14;
    var y15 = st.y15;
    var vx0 = st.vx0;
    var vx1 = st.vx1;
    var vx2 = st.vx2;
    var vx3 = st.vx3;
    var vx4 = st.vx4;
    var vx5 = st.vx5;
    var vx6 = st.vx6;
    var vx7 = st.vx7;
    var vx8 = st.vx8;
    var vx9 = st.vx9;
    var vx10 = st.vx10;
    var vx11 = st.vx11;
    var vx12 = st.vx12;
    var vx13 = st.vx13;
    var vx14 = st.vx14;
    var vx15 = st.vx15;
    var vy0 = st.vy0;
    var vy1 = st.vy1;
    var vy2 = st.vy2;
    var vy3 = st.vy3;
    var vy4 = st.vy4;
    var vy5 = st.vy5;
    var vy6 = st.vy6;
    var vy7 = st.vy7;
    var vy8 = st.vy8;
    var vy9 = st.vy9;
    var vy10 = st.vy10;
    var vy11 = st.vy11;
    var vy12 = st.vy12;
    var vy13 = st.vy13;
    var vy14 = st.vy14;
    var vy15 = st.vy15;

    if valid == 1 {
        // phase 1: velocity += repulsive potential-field impulse
        vx0 = kick8(vx0, shl(x0, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy0 = kick8(vy0, shl(y0, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx1 = kick8(vx1, shl(x1, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy1 = kick8(vy1, shl(y1, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx2 = kick8(vx2, shl(x2, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy2 = kick8(vy2, shl(y2, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx3 = kick8(vx3, shl(x3, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy3 = kick8(vy3, shl(y3, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx4 = kick8(vx4, shl(x4, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy4 = kick8(vy4, shl(y4, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx5 = kick8(vx5, shl(x5, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy5 = kick8(vy5, shl(y5, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx6 = kick8(vx6, shl(x6, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy6 = kick8(vy6, shl(y6, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx7 = kick8(vx7, shl(x7, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy7 = kick8(vy7, shl(y7, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx8 = kick8(vx8, shl(x8, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy8 = kick8(vy8, shl(y8, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx9 = kick8(vx9, shl(x9, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy9 = kick8(vy9, shl(y9, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx10 = kick8(vx10, shl(x10, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy10 = kick8(vy10, shl(y10, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx11 = kick8(vx11, shl(x11, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy11 = kick8(vy11, shl(y11, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx12 = kick8(vx12, shl(x12, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy12 = kick8(vy12, shl(y12, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx13 = kick8(vx13, shl(x13, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy13 = kick8(vy13, shl(y13, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx14 = kick8(vx14, shl(x14, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy14 = kick8(vy14, shl(y14, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));
        vx15 = kick8(vx15, shl(x15, 4) - (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15));
        vy15 = kick8(vy15, shl(y15, 4) - (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9 + y10 + y11 + y12 + y13 + y14 + y15));

        // phase 2: position += velocity (symplectic Euler integration)
        x0 += vx0;
        y0 += vy0;
        x1 += vx1;
        y1 += vy1;
        x2 += vx2;
        y2 += vy2;
        x3 += vx3;
        y3 += vy3;
        x4 += vx4;
        y4 += vy4;
        x5 += vx5;
        y5 += vy5;
        x6 += vx6;
        y6 += vy6;
        x7 += vx7;
        y7 += vy7;
        x8 += vx8;
        y8 += vy8;
        x9 += vx9;
        y9 += vy9;
        x10 += vx10;
        y10 += vy10;
        x11 += vx11;
        y11 += vy11;
        x12 += vx12;
        y12 += vy12;
        x13 += vx13;
        y13 += vy13;
        x14 += vx14;
        y14 += vy14;
        x15 += vx15;
        y15 += vy15;
    } else {
        x0 ^= 0;
    } fi (valid == 1);

    return Swarm {
        x0: x0, x1: x1, x2: x2, x3: x3,
        x4: x4, x5: x5, x6: x6, x7: x7,
        x8: x8, x9: x9, x10: x10, x11: x11,
        x12: x12, x13: x13, x14: x14, x15: x15,
        y0: y0, y1: y1, y2: y2, y3: y3,
        y4: y4, y5: y5, y6: y6, y7: y7,
        y8: y8, y9: y9, y10: y10, y11: y11,
        y12: y12, y13: y13, y14: y14, y15: y15,
        vx0: vx0, vx1: vx1, vx2: vx2, vx3: vx3,
        vx4: vx4, vx5: vx5, vx6: vx6, vx7: vx7,
        vx8: vx8, vx9: vx9, vx10: vx10, vx11: vx11,
        vx12: vx12, vx13: vx13, vx14: vx14, vx15: vx15,
        vy0: vy0, vy1: vy1, vy2: vy2, vy3: vy3,
        vy4: vy4, vy5: vy5, vy6: vy6, vy7: vy7,
        vy8: vy8, vy9: vy9, vy10: vy10, vy11: vy11,
        vy12: vy12, vy13: vy13, vy14: vy14, vy15: vy15,
    };
}

host fn swarm_equal(a: Swarm, b: Swarm) -> i64 {
    if a.x0 != b.x0 { return 0; }
    if a.x1 != b.x1 { return 0; }
    if a.x2 != b.x2 { return 0; }
    if a.x3 != b.x3 { return 0; }
    if a.x4 != b.x4 { return 0; }
    if a.x5 != b.x5 { return 0; }
    if a.x6 != b.x6 { return 0; }
    if a.x7 != b.x7 { return 0; }
    if a.x8 != b.x8 { return 0; }
    if a.x9 != b.x9 { return 0; }
    if a.x10 != b.x10 { return 0; }
    if a.x11 != b.x11 { return 0; }
    if a.x12 != b.x12 { return 0; }
    if a.x13 != b.x13 { return 0; }
    if a.x14 != b.x14 { return 0; }
    if a.x15 != b.x15 { return 0; }
    if a.y0 != b.y0 { return 0; }
    if a.y1 != b.y1 { return 0; }
    if a.y2 != b.y2 { return 0; }
    if a.y3 != b.y3 { return 0; }
    if a.y4 != b.y4 { return 0; }
    if a.y5 != b.y5 { return 0; }
    if a.y6 != b.y6 { return 0; }
    if a.y7 != b.y7 { return 0; }
    if a.y8 != b.y8 { return 0; }
    if a.y9 != b.y9 { return 0; }
    if a.y10 != b.y10 { return 0; }
    if a.y11 != b.y11 { return 0; }
    if a.y12 != b.y12 { return 0; }
    if a.y13 != b.y13 { return 0; }
    if a.y14 != b.y14 { return 0; }
    if a.y15 != b.y15 { return 0; }
    if a.vx0 != b.vx0 { return 0; }
    if a.vx1 != b.vx1 { return 0; }
    if a.vx2 != b.vx2 { return 0; }
    if a.vx3 != b.vx3 { return 0; }
    if a.vx4 != b.vx4 { return 0; }
    if a.vx5 != b.vx5 { return 0; }
    if a.vx6 != b.vx6 { return 0; }
    if a.vx7 != b.vx7 { return 0; }
    if a.vx8 != b.vx8 { return 0; }
    if a.vx9 != b.vx9 { return 0; }
    if a.vx10 != b.vx10 { return 0; }
    if a.vx11 != b.vx11 { return 0; }
    if a.vx12 != b.vx12 { return 0; }
    if a.vx13 != b.vx13 { return 0; }
    if a.vx14 != b.vx14 { return 0; }
    if a.vx15 != b.vx15 { return 0; }
    if a.vy0 != b.vy0 { return 0; }
    if a.vy1 != b.vy1 { return 0; }
    if a.vy2 != b.vy2 { return 0; }
    if a.vy3 != b.vy3 { return 0; }
    if a.vy4 != b.vy4 { return 0; }
    if a.vy5 != b.vy5 { return 0; }
    if a.vy6 != b.vy6 { return 0; }
    if a.vy7 != b.vy7 { return 0; }
    if a.vy8 != b.vy8 { return 0; }
    if a.vy9 != b.vy9 { return 0; }
    if a.vy10 != b.vy10 { return 0; }
    if a.vy11 != b.vy11 { return 0; }
    if a.vy12 != b.vy12 { return 0; }
    if a.vy13 != b.vy13 { return 0; }
    if a.vy14 != b.vy14 { return 0; }
    if a.vy15 != b.vy15 { return 0; }
    return 1;
}

host fn vec_swarm_equal(v: [i64], s: Swarm) -> i64 {
    if v[0] != s.x0 { return 0; }
    if v[1] != s.x1 { return 0; }
    if v[2] != s.x2 { return 0; }
    if v[3] != s.x3 { return 0; }
    if v[4] != s.x4 { return 0; }
    if v[5] != s.x5 { return 0; }
    if v[6] != s.x6 { return 0; }
    if v[7] != s.x7 { return 0; }
    if v[8] != s.x8 { return 0; }
    if v[9] != s.x9 { return 0; }
    if v[10] != s.x10 { return 0; }
    if v[11] != s.x11 { return 0; }
    if v[12] != s.x12 { return 0; }
    if v[13] != s.x13 { return 0; }
    if v[14] != s.x14 { return 0; }
    if v[15] != s.x15 { return 0; }
    if v[16] != s.y0 { return 0; }
    if v[17] != s.y1 { return 0; }
    if v[18] != s.y2 { return 0; }
    if v[19] != s.y3 { return 0; }
    if v[20] != s.y4 { return 0; }
    if v[21] != s.y5 { return 0; }
    if v[22] != s.y6 { return 0; }
    if v[23] != s.y7 { return 0; }
    if v[24] != s.y8 { return 0; }
    if v[25] != s.y9 { return 0; }
    if v[26] != s.y10 { return 0; }
    if v[27] != s.y11 { return 0; }
    if v[28] != s.y12 { return 0; }
    if v[29] != s.y13 { return 0; }
    if v[30] != s.y14 { return 0; }
    if v[31] != s.y15 { return 0; }
    if v[32] != s.vx0 { return 0; }
    if v[33] != s.vx1 { return 0; }
    if v[34] != s.vx2 { return 0; }
    if v[35] != s.vx3 { return 0; }
    if v[36] != s.vx4 { return 0; }
    if v[37] != s.vx5 { return 0; }
    if v[38] != s.vx6 { return 0; }
    if v[39] != s.vx7 { return 0; }
    if v[40] != s.vx8 { return 0; }
    if v[41] != s.vx9 { return 0; }
    if v[42] != s.vx10 { return 0; }
    if v[43] != s.vx11 { return 0; }
    if v[44] != s.vx12 { return 0; }
    if v[45] != s.vx13 { return 0; }
    if v[46] != s.vx14 { return 0; }
    if v[47] != s.vx15 { return 0; }
    if v[48] != s.vy0 { return 0; }
    if v[49] != s.vy1 { return 0; }
    if v[50] != s.vy2 { return 0; }
    if v[51] != s.vy3 { return 0; }
    if v[52] != s.vy4 { return 0; }
    if v[53] != s.vy5 { return 0; }
    if v[54] != s.vy6 { return 0; }
    if v[55] != s.vy7 { return 0; }
    if v[56] != s.vy8 { return 0; }
    if v[57] != s.vy9 { return 0; }
    if v[58] != s.vy10 { return 0; }
    if v[59] != s.vy11 { return 0; }
    if v[60] != s.vy12 { return 0; }
    if v[61] != s.vy13 { return 0; }
    if v[62] != s.vy14 { return 0; }
    if v[63] != s.vy15 { return 0; }
    return 1;
}

host fn main() -> i64 {
    let me = self_token();
    witness("born", me);

    // 1. reversible core: potential-field forward -> uncall -> initial
    let init = Swarm {
        x0: -3000, x1: -2600, x2: -2200, x3: -1800,
        x4: -1400, x5: -1000, x6: -600, x7: -200,
        x8: 200, x9: 600, x10: 1000, x11: 1400,
        x12: 1800, x13: 2200, x14: 2600, x15: 3000,
        y0: -1500, y1: -983, y2: -466, y3: 51,
        y4: 568, y5: 1085, y6: -1398, y7: -881,
        y8: -364, y9: 153, y10: 670, y11: 1187,
        y12: -1296, y13: -779, y14: -262, y15: 255,
        vx0: -300, vx1: -263, vx2: -226, vx3: -189,
        vx4: -152, vx5: -115, vx6: -78, vx7: -41,
        vx8: -4, vx9: 33, vx10: 70, vx11: 107,
        vx12: 144, vx13: 181, vx14: 218, vx15: 255,
        vy0: 250, vy1: 221, vy2: 192, vy3: 163,
        vy4: 134, vy5: 105, vy6: 76, vy7: 47,
        vy8: 18, vy9: -11, vy10: -40, vy11: -69,
        vy12: -98, vy13: -127, vy14: -156, vy15: -185,
    };
    let fwd = swarm_step(init, 1);
    let back = uncall swarm_step(fwd, 1);
    let rev_ok = swarm_equal(init, back);

    // quarantine gate: valid == 0 leaves the swarm untouched
    let quar = swarm_step(init, 0);
    let quarantine_ok = swarm_equal(init, quar);

    // a corrupt frame's tentative update rolled back with uncall
    let tent = swarm_step(init, 1);
    let rolled = uncall swarm_step(tent, 1);
    let rollback_ok = swarm_equal(init, rolled);

    // parity with the native Rust hot-path mirror in src/synapse.rs
    let words: [i64] = [
        init.x0, init.x1, init.x2, init.x3, init.x4, init.x5, init.x6, init.x7,
        init.x8, init.x9, init.x10, init.x11, init.x12, init.x13, init.x14, init.x15,
        init.y0, init.y1, init.y2, init.y3, init.y4, init.y5, init.y6, init.y7,
        init.y8, init.y9, init.y10, init.y11, init.y12, init.y13, init.y14, init.y15,
        init.vx0, init.vx1, init.vx2, init.vx3, init.vx4, init.vx5, init.vx6, init.vx7,
        init.vx8, init.vx9, init.vx10, init.vx11, init.vx12, init.vx13, init.vx14, init.vx15,
        init.vy0, init.vy1, init.vy2, init.vy3, init.vy4, init.vy5, init.vy6, init.vy7,
        init.vy8, init.vy9, init.vy10, init.vy11, init.vy12, init.vy13, init.vy14, init.vy15
    ];
    let rw = syn_mirror(words, 1);
    let mirror_ok = vec_swarm_equal(rw, fwd);

    print("SYNAPSE_CORE rev_roundtrip", rev_ok, "quarantine_ok", quarantine_ok, "rollback_ok", rollback_ok, "mirror_parity", mirror_ok);

    // 2. neural actuation policy on both silicon strata: ANE vs Metal
    let x = zeros(64);
    var i = 0;
    while i < 64 {
        x[i] = f64((i % 17) - 8);
        i += 1;
    }
    let y_ane = policy_ane(x);
    let y_gpu = policy_gpu(x);
    var maxd = 0.0;
    i = 0;
    while i < 64 {
        var d = y_ane[i] - y_gpu[i];
        if d < 0.0 {
            d = 0.0 - d;
        }
        if d > maxd {
            maxd = d;
        }
        i += 1;
    }
    print("SYNAPSE_POLICY ane_vs_gpu_maxdiff", maxd);

    // 3. wired swarm: real loopback UDP telemetry -> sanitize -> rev core
    //    -> Metal policy -> UDP actuation outflow (1024 ticks, attack
    //    schedule every 11 frames: bounds, CRC, token, truncated, replay)
    let opened = syn_open(1024, 11);
    if opened != 0 {
        print("SYNAPSE_ERROR open_failed", opened);
        return 1;
    }
    let ran = syn_hot_loop();
    if ran < 0 {
        print("SYNAPSE_ERROR hot_loop_failed", ran);
        return 2;
    }
    print("SYNAPSE_REPORT", syn_report());
    witness("synapse_ticks", ran);
    witness("done", ran);
    return 0;
}
