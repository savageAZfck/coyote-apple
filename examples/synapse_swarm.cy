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
extern det fn syn_mirror(words: [i64], field: i64, tick: i64, valid: i64) -> [i64] cap synapse;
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
    a0: i64, a1: i64, a2: i64, a3: i64,
    a4: i64, a5: i64, a6: i64, a7: i64,
    a8: i64, a9: i64, a10: i64, a11: i64,
    a12: i64, a13: i64, a14: i64, a15: i64,
}

// Reversible swarm physics/sanitization core. `valid == 1` applies one
// packed Q8.8 potential-field neighbor step (add + xor in ARX form);
// `valid == 0` is the quarantine branch — a sanitized/bad frame moves
// no drone. The `fi` assertion lets the compiler route the inverse.
rev host fn swarm_step(st: Swarm, field: i64, tick: i64, valid: i64) -> Swarm {
    var a0 = st.a0;
    var a1 = st.a1;
    var a2 = st.a2;
    var a3 = st.a3;
    var a4 = st.a4;
    var a5 = st.a5;
    var a6 = st.a6;
    var a7 = st.a7;
    var a8 = st.a8;
    var a9 = st.a9;
    var a10 = st.a10;
    var a11 = st.a11;
    var a12 = st.a12;
    var a13 = st.a13;
    var a14 = st.a14;
    var a15 = st.a15;

    let k = bitxor(field, rotl(tick, 17));

    if valid == 1 {
        a0 += bitxor(rotl(a1, 5), k);
        a0 ^= rotl(a15, 11);
        a1 += bitxor(rotl(a2, 5), k);
        a1 ^= rotl(a0, 11);
        a2 += bitxor(rotl(a3, 5), k);
        a2 ^= rotl(a1, 11);
        a3 += bitxor(rotl(a4, 5), k);
        a3 ^= rotl(a2, 11);
        a4 += bitxor(rotl(a5, 5), k);
        a4 ^= rotl(a3, 11);
        a5 += bitxor(rotl(a6, 5), k);
        a5 ^= rotl(a4, 11);
        a6 += bitxor(rotl(a7, 5), k);
        a6 ^= rotl(a5, 11);
        a7 += bitxor(rotl(a8, 5), k);
        a7 ^= rotl(a6, 11);
        a8 += bitxor(rotl(a9, 5), k);
        a8 ^= rotl(a7, 11);
        a9 += bitxor(rotl(a10, 5), k);
        a9 ^= rotl(a8, 11);
        a10 += bitxor(rotl(a11, 5), k);
        a10 ^= rotl(a9, 11);
        a11 += bitxor(rotl(a12, 5), k);
        a11 ^= rotl(a10, 11);
        a12 += bitxor(rotl(a13, 5), k);
        a12 ^= rotl(a11, 11);
        a13 += bitxor(rotl(a14, 5), k);
        a13 ^= rotl(a12, 11);
        a14 += bitxor(rotl(a15, 5), k);
        a14 ^= rotl(a13, 11);
        a15 += bitxor(rotl(a0, 5), k);
        a15 ^= rotl(a14, 11);
    } else {
        a0 ^= 0;
    } fi (valid == 1);

    return Swarm {
        a0: a0, a1: a1, a2: a2, a3: a3,
        a4: a4, a5: a5, a6: a6, a7: a7,
        a8: a8, a9: a9, a10: a10, a11: a11,
        a12: a12, a13: a13, a14: a14, a15: a15,
    };
}

host fn swarm_equal(a: Swarm, b: Swarm) -> i64 {
    if a.a0 != b.a0 { return 0; }
    if a.a1 != b.a1 { return 0; }
    if a.a2 != b.a2 { return 0; }
    if a.a3 != b.a3 { return 0; }
    if a.a4 != b.a4 { return 0; }
    if a.a5 != b.a5 { return 0; }
    if a.a6 != b.a6 { return 0; }
    if a.a7 != b.a7 { return 0; }
    if a.a8 != b.a8 { return 0; }
    if a.a9 != b.a9 { return 0; }
    if a.a10 != b.a10 { return 0; }
    if a.a11 != b.a11 { return 0; }
    if a.a12 != b.a12 { return 0; }
    if a.a13 != b.a13 { return 0; }
    if a.a14 != b.a14 { return 0; }
    if a.a15 != b.a15 { return 0; }
    return 1;
}

host fn vec_swarm_equal(v: [i64], s: Swarm) -> i64 {
    if v[0] != s.a0 { return 0; }
    if v[1] != s.a1 { return 0; }
    if v[2] != s.a2 { return 0; }
    if v[3] != s.a3 { return 0; }
    if v[4] != s.a4 { return 0; }
    if v[5] != s.a5 { return 0; }
    if v[6] != s.a6 { return 0; }
    if v[7] != s.a7 { return 0; }
    if v[8] != s.a8 { return 0; }
    if v[9] != s.a9 { return 0; }
    if v[10] != s.a10 { return 0; }
    if v[11] != s.a11 { return 0; }
    if v[12] != s.a12 { return 0; }
    if v[13] != s.a13 { return 0; }
    if v[14] != s.a14 { return 0; }
    if v[15] != s.a15 { return 0; }
    return 1;
}

host fn main() -> i64 {
    let me = self_token();
    witness("born", me);

    // 1. reversible core: forward -> uncall -> initial (bit-exact)
    let init = Swarm {
        a0: 1234567890123, a1: -987654321098, a2: 456789012345, a3: -135792468013,
        a4: 246813579111, a5: -112233445566, a6: 778899001122, a7: -334455667788,
        a8: 990011223344, a9: -556677889900, a10: 121314151617, a11: -181920212223,
        a12: 242526272829, a13: -303132333435, a14: 363738394041, a15: -424344454647,
    };
    let field = 22220011;
    let tick = 4242;
    let fwd = swarm_step(init, field, tick, 1);
    let back = uncall swarm_step(fwd, field, tick, 1);
    let rev_ok = swarm_equal(init, back);

    // quarantine gate: valid == 0 leaves the swarm untouched
    let quar = swarm_step(init, field, tick, 0);
    let quarantine_ok = swarm_equal(init, quar);

    // a corrupt frame's tentative update rolled back with uncall
    let bad_field = bitxor(field, 305419896);
    let tent = swarm_step(init, bad_field, tick + 1, 1);
    let rolled = uncall swarm_step(tent, bad_field, tick + 1, 1);
    let rollback_ok = swarm_equal(init, rolled);

    // parity with the native Rust hot-path mirror in src/synapse.rs
    let words: [i64] = [
        init.a0, init.a1, init.a2, init.a3,
        init.a4, init.a5, init.a6, init.a7,
        init.a8, init.a9, init.a10, init.a11,
        init.a12, init.a13, init.a14, init.a15
    ];
    let rw = syn_mirror(words, field, tick, 1);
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
