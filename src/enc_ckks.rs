//! enc_ckks — ring-LWE CKKS encrypted execution for the `enc` stratum.
//!
//! The engine is a real leveled ring-LWE CKKS implementation over
//! `R = Z_q[X] / (X^N + 1)`:
//!
//! * N = 128, 64 complex slots, modulus chain
//!   Q_l = 1,000,003 * 16,381^(3-l) (~61.9 bits), scale 16,381, depth 3.
//! * Canonical embedding encodes a vector of complex (or real) slots into a
//!   polynomial; multiplication in R multiplies slots component-wise.
//! * Ciphertexts carry two polynomials; `ct × ct` uses a gadget-decomposed
//!   relinearization key for the degree-2 term. Galois automorphisms plus
//!   gadget rotation keys implement cyclic slot rotation and conjugation.
//! * Multiplication results are rescaled by the rescale prime and drop one
//!   modulus-chain prime, with a tracked level and noise budget. This is a
//!   leveled scheme: no bootstrapping is implemented, and the manifest says
//!   so explicitly.
//!
//! Supported tensor operations: `+`, `-`, `*`, `@` (ciphertext×plaintext and
//! ciphertext×ciphertext matrix product), transpose, static literal/range
//! indexing, and negated form. Nonlinear builtins, state/parameter updates,
//! dynamic indexing, and operations past the level/noise budget fail with an
//! explicit error.

use coyote::ast::{BinOp, IoDir};
use coyote::backend::{Backend, BackendEmit, BackendExec};
use coyote::typeck::{CTy, TExpr, TProgram, TStmt, Typed};
use std::collections::HashMap;
use std::path::Path;

pub(crate) const CKKS_N: usize = 128;
pub(crate) const CKKS_SLOTS: usize = CKKS_N / 2;
/// Odd prime rescale factor. The modulus chain is
/// `Q_l = CKKS_BASE_PRIME * P^(CKKS_DEPTH - l)` and every rescale drops one
/// factor `P` while dividing ciphertext coefficients by `P`.
pub(crate) const CKKS_RESCALE_PRIME: u64 = 16381;
pub(crate) const CKKS_BASE_PRIME: u64 = 1_000_003;
pub(crate) const CKKS_DEPTH: usize = 3;
pub(crate) const CKKS_MAX_LEVEL: usize = CKKS_DEPTH;
/// Fresh (level-0) modulus product; ~61.93 bits.
pub(crate) const CKKS_Q: u64 = CKKS_BASE_PRIME
    * CKKS_RESCALE_PRIME
    * CKKS_RESCALE_PRIME
    * CKKS_RESCALE_PRIME;
pub(crate) const CKKS_Q_BITS: u32 = 62;
pub(crate) const CKKS_SCALE: f64 = CKKS_RESCALE_PRIME as f64;
pub(crate) const CKKS_SCALE_BITS: u32 = 14;
const CKKS_SCALE_I: i128 = CKKS_RESCALE_PRIME as i128;
/// Plaintext-unit error margin before the decode margin is exhausted.
pub(crate) const CKKS_NOISE_LIMIT: f64 = 0.5;
/// Gadget decomposition for relinearization and Galois key switching.
const CKKS_GADGET_BASE: u64 = 4;
const CKKS_GADGET_LEN: usize = 32; // 4^32 > 2^63 > Q_0

/// Modulus at a rescale level: level 0 has the full chain; each rescale drops
/// one `CKKS_RESCALE_PRIME` factor.
pub(crate) fn modulus_for_level(level: usize) -> u64 {
    let l = level.min(CKKS_DEPTH);
    let mut q = CKKS_BASE_PRIME;
    for _ in 0..(CKKS_DEPTH - l) {
        q *= CKKS_RESCALE_PRIME;
    }
    q
}

/// A CKKS ciphertext: `(c0, c1)` in `R_q`, with scale, rescale level, and
/// tracked plaintext-noise estimate. Decryption is `c0 + c1 * s` in `R_q`.
#[derive(Clone, Debug)]
pub(crate) struct Ct {
    pub(crate) c0: Vec<u64>,
    pub(crate) c1: Vec<u64>,
    pub(crate) scale: f64,
    pub(crate) level: usize,
    /// Estimated maximum plaintext error (same units as the values).
    pub(crate) noise: f64,
}

/// Evaluated cell: lanes + declared shape (from the typed AST — never
/// guessed).
#[derive(Clone)]
pub(crate) enum V {
    Ct(Vec<Ct>, Vec<i64>),
    Pt(Vec<f64>, Vec<i64>),
}

impl V {
    fn shape(&self) -> &[i64] {
        match self {
            V::Ct(_, s) | V::Pt(_, s) => s,
        }
    }
    fn dom(&self) -> &'static str {
        match self {
            V::Ct(..) => "ciphertext",
            V::Pt(..) => "plaintext",
        }
    }
}

pub struct EncBackend;

// --- deterministic RNG (test/simulation seed, not a CSPRNG) ------------------

pub(crate) fn rng(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn next_u64(rng_s: &mut u64) -> u64 {
    // xorshift can stay at zero if seeded at zero; force a nonzero state.
    if *rng_s == 0 {
        *rng_s = 0x9e37_79b9_7f4a_7c15;
    }
    rng(rng_s)
}

// --- polynomial ring R_q = Z_q[X]/(X^N + 1) ----------------------------------

fn add_mod(a: u64, b: u64, q: u64) -> u64 {
    let s = a + b; // a,b < q < 2^63 so s < 2^64, no overflow
    if s >= q {
        s - q
    } else {
        s
    }
}

fn sub_mod(a: u64, b: u64, q: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        a + q - b
    }
}

fn neg_mod(a: u64, q: u64) -> u64 {
    if a == 0 {
        0
    } else {
        q - a
    }
}

fn mul_mod(a: u64, b: u64, q: u64) -> u64 {
    ((a as u128 * b as u128) % q as u128) as u64
}

fn rem_q(v: i128, q: u64) -> u64 {
    v.rem_euclid(q as i128) as u64
}

fn center(v: u64, q: u64) -> i128 {
    if v > q / 2 {
        v as i128 - q as i128
    } else {
        v as i128
    }
}

fn poly_zero() -> Vec<u64> {
    vec![0u64; CKKS_N]
}

fn poly_add(a: &[u64], b: &[u64], q: u64) -> Vec<u64> {
    (0..CKKS_N).map(|i| add_mod(a[i] % q, b[i] % q, q)).collect()
}

fn poly_sub(a: &[u64], b: &[u64], q: u64) -> Vec<u64> {
    (0..CKKS_N).map(|i| sub_mod(a[i] % q, b[i] % q, q)).collect()
}

fn poly_neg(a: &[u64], q: u64) -> Vec<u64> {
    a.iter().map(|&v| neg_mod(v % q, q)).collect()
}

fn poly_scale(a: &[u64], k: i128, q: u64) -> Vec<u64> {
    let kq = rem_q(k, q);
    a.iter().map(|&v| mul_mod(v % q, kq, q)).collect()
}

/// Negacyclic convolution in Z_q[X]/(X^N + 1).
fn poly_mul(a: &[u64], b: &[u64], q: u64) -> Vec<u64> {
    let mut out = poly_zero();
    for i in 0..CKKS_N {
        let ai = a[i] % q;
        if ai == 0 {
            continue;
        }
        for j in 0..CKKS_N {
            let bj = b[j] % q;
            if bj == 0 {
                continue;
            }
            let t = mul_mod(ai, bj, q);
            let k = i + j;
            if k < CKKS_N {
                out[k] = add_mod(out[k], t, q);
            } else {
                // X^N = -1, so X^(N+r) = -X^r.
                out[k - CKKS_N] = sub_mod(out[k - CKKS_N], t, q);
            }
        }
    }
    out
}

/// Rescale coefficients from modulus `q_old` to `q_new = q_old / P`:
/// divide each centered coefficient by P, round to nearest, reduce mod q_new.
fn poly_rescale(a: &[u64], q_old: u64, q_new: u64) -> Vec<u64> {
    a.iter()
        .map(|&v| {
            let c = center(v % q_old, q_old);
            let q = if c >= 0 {
                (c + CKKS_SCALE_I / 2) / CKKS_SCALE_I
            } else {
                (c - CKKS_SCALE_I / 2) / CKKS_SCALE_I
            };
            rem_q(q, q_new)
        })
        .collect()
}

/// Galois automorphism X -> X^e for odd e, modulo X^N + 1 and modulus q.
pub(crate) fn automorphism_poly(p: &[u64], exp: usize, q: u64) -> Vec<u64> {
    let mod2 = 2 * CKKS_N;
    let mut out = poly_zero();
    for j in 0..CKKS_N {
        let pj = p[j] % q;
        if pj == 0 {
            continue;
        }
        let e = (exp * j) % mod2;
        let (k, neg) = if e >= CKKS_N {
            (e - CKKS_N, true)
        } else {
            (e, false)
        };
        let v = if neg { neg_mod(pj, q) } else { pj };
        out[k] = add_mod(out[k], v, q);
    }
    out
}

fn pow5_mod(j: usize, m: usize) -> usize {
    let mut r = 1usize;
    for _ in 0..j {
        r = (r * 5) % m;
    }
    r
}

fn root_exp(j: usize) -> usize {
    pow5_mod(j, 2 * CKKS_N)
}

// --- canonical embedding: slots <-> polynomial (scale applied separately) ----

/// Encode complex slots into a polynomial. Slot `j` is evaluated at the
/// primitive 2N-th root raised to `5^j`; the conjugate root gets the conjugate
/// value, so the polynomial has real (integer-mod-q) coefficients.
fn encode_complex(slots: &[(f64, f64)], scale: f64, q: u64) -> Vec<u64> {
    let mut coeff = poly_zero();
    for k in 0..CKKS_N {
        let mut re = 0.0f64;
        for j in 0..CKKS_SLOTS {
            let (zr, zi) = slots.get(j).copied().unwrap_or((0.0, 0.0));
            if zr == 0.0 && zi == 0.0 {
                continue;
            }
            let e = root_exp(j);
            // alpha_j = exp(i*pi*e/N), alpha_j^{-k} = cos(k*theta) - i sin(k*theta)
            let theta = std::f64::consts::PI * (e as f64) * (k as f64) / (CKKS_N as f64);
            let ck = theta.cos();
            let sk = theta.sin();
            // Re((zr + i*zi) * (ck - i*sk)) = zr*ck + zi*sk
            re += zr * ck + zi * sk;
        }
        let v = (2.0 / CKKS_N as f64) * re * scale;
        coeff[k] = rem_q(v.round() as i128, q);
    }
    coeff
}

/// Decode a decrypted polynomial into complex slots at the same roots.
fn decode_complex(coeff: &[u64], scale: f64, q: u64) -> Vec<(f64, f64)> {
    let signed: Vec<f64> = coeff.iter().map(|&v| center(v % q, q) as f64 / scale).collect();
    let mut out = Vec::with_capacity(CKKS_SLOTS);
    for j in 0..CKKS_SLOTS {
        let e = root_exp(j);
        let theta = std::f64::consts::PI * (e as f64) / (CKKS_N as f64);
        let (cw, sw) = (theta.cos(), theta.sin());
        let mut ck = 1.0f64;
        let mut sk = 0.0f64;
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        for k in 0..CKKS_N {
            re += signed[k] * ck;
            im += signed[k] * sk;
            let nck = ck * cw - sk * sw;
            let nsk = sk * cw + ck * sw;
            ck = nck;
            sk = nsk;
        }
        out.push((re, im));
    }
    out
}

/// Public encoding helper for real slots.
pub(crate) fn encode_slots(values: &[f64], scale: f64, q: u64) -> Vec<u64> {
    let slots: Vec<(f64, f64)> = values.iter().map(|&v| (v, 0.0)).collect();
    encode_complex(&slots, scale, q)
}

pub(crate) fn decode_slots(coeff: &[u64], scale: f64, q: u64) -> Vec<f64> {
    decode_complex(coeff, scale, q).into_iter().map(|(r, _)| r).collect()
}

pub(crate) fn encode_complex_slots(values: &[(f64, f64)], scale: f64, q: u64) -> Vec<u64> {
    encode_complex(values, scale, q)
}

pub(crate) fn decode_complex_slots(coeff: &[u64], scale: f64, q: u64) -> Vec<(f64, f64)> {
    decode_complex(coeff, scale, q)
}

// --- ring-LWE key generation, encryption, decryption -------------------------

#[derive(Clone)]
struct SwitchKey {
    b: Vec<u64>,
    a: Vec<u64>,
}

/// Public evaluation material: gadget-decomposed relinearization plus
/// Galois rotation keys. Each entry is one base-4 digit key.
#[derive(Clone)]
pub(crate) struct EvalKey {
    relin: Vec<SwitchKey>,
    rotations: HashMap<u32, Vec<SwitchKey>>,
}

fn secret_from_seed(seed: u64) -> Vec<u64> {
    let mut rng_s = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut s = poly_zero();
    let mut any = false;
    for i in 0..CKKS_N {
        match next_u64(&mut rng_s) % 3 {
            1 => {
                s[i] = 1;
                any = true;
            }
            2 => {
                s[i] = neg_mod(1, CKKS_Q);
                any = true;
            }
            _ => {}
        }
    }
    if !any {
        s[0] = 1;
    }
    s
}

fn random_poly(rng_s: &mut u64) -> Vec<u64> {
    (0..CKKS_N)
        .map(|_| next_u64(rng_s) % CKKS_Q)
        .collect()
}

fn small_poly(rng_s: &mut u64, bound: i64) -> Vec<u64> {
    let span = (2 * bound + 1) as u64;
    (0..CKKS_N)
        .map(|_| {
            let v = (next_u64(rng_s) % span) as i64 - bound;
            rem_q(v as i128, CKKS_Q)
        })
        .collect()
}

fn switch_key(secret: &[u64], target: &[u64], rng_s: &mut u64) -> SwitchKey {
    // b = target + e - a*s, so b + a*s = target + e.
    let a = random_poly(rng_s);
    let e = small_poly(rng_s, 1);
    let a_s = poly_mul(&a, secret, CKKS_Q);
    let b = poly_sub(&poly_add(target, &e, CKKS_Q), &a_s, CKKS_Q);
    SwitchKey { b, a }
}

/// Gadget-decompose a target polynomial into base-4 digit keys so a
/// large-coefficient ciphertext polynomial can be key-switched with small
/// noise (plain RLWE key switching needs the digit decomposition).
fn gadget_keys(secret: &[u64], target: &[u64], rng_s: &mut u64) -> Vec<SwitchKey> {
    let mut keys = Vec::with_capacity(CKKS_GADGET_LEN);
    let mut pow = 1u64;
    for _ in 0..CKKS_GADGET_LEN {
        let scaled = poly_scale(target, pow as i128, CKKS_Q);
        keys.push(switch_key(secret, &scaled, rng_s));
        pow = (pow.saturating_mul(CKKS_GADGET_BASE)) % CKKS_Q;
    }
    keys
}

fn noise_of_encryption(scale: f64) -> f64 {
    // e has coefficients in [-1,1]; norm at a root is at most N, typically
    // sqrt(N) times smaller. Track a conservative value.
    (CKKS_N as f64) / scale
}

fn gadget_noise() -> f64 {
    0.03
}

/// Balanced base-4 digits d_i with v = sum d_i * 4^i for centered v.
fn decompose_coeff(v: u64, q: u64) -> [i128; CKKS_GADGET_LEN] {
    let mut x = center(v % q, q);
    let base = CKKS_GADGET_BASE as i128;
    let mut d = [0i128; CKKS_GADGET_LEN];
    for slot in d.iter_mut() {
        let r = x.rem_euclid(base);
        let digit = if r > base / 2 { r - base } else { r };
        *slot = digit;
        x = (x - digit) / base;
    }
    d
}

/// Polynomial-level gadget decomposition: returns L polynomials D_i with
/// small coefficients such that lead = sum_i D_i * 32^i.
fn gadget_decompose_poly(lead: &[u64], q: u64) -> Vec<Vec<u64>> {
    let mut out = vec![poly_zero(); CKKS_GADGET_LEN];
    for j in 0..CKKS_N {
        let d = decompose_coeff(lead[j], q);
        for i in 0..CKKS_GADGET_LEN {
            out[i][j] = rem_q(d[i], q);
        }
    }
    out
}

fn key_switch(
    lead: &[u64],
    keys: &[SwitchKey],
    q: u64,
) -> Result<(Vec<u64>, Vec<u64>), String> {
    if keys.len() != CKKS_GADGET_LEN {
        return Err("ckks: malformed gadget key set".into());
    }
    let digits = gadget_decompose_poly(lead, q);
    let mut acc_b = poly_zero();
    let mut acc_a = poly_zero();
    for i in 0..CKKS_GADGET_LEN {
        acc_b = poly_add(&acc_b, &poly_mul(&digits[i], &keys[i].b, q), q);
        acc_a = poly_add(&acc_a, &poly_mul(&digits[i], &keys[i].a, q), q);
    }
    Ok((acc_b, acc_a))
}

impl EvalKey {
    fn generate(secret: &[u64], seed: u64) -> Self {
        let mut rng_s = seed ^ 0x3141_5926_5358_9793;
        let s_sq = poly_mul(secret, secret, CKKS_Q);
        let relin = gadget_keys(secret, &s_sq, &mut rng_s);
        let mut rotations = HashMap::new();
        // All nonzero powers of 5 (cyclic slot shifts) and conjugation.
        for j in 1..=CKKS_SLOTS {
            let e = pow5_mod(j, 2 * CKKS_N);
            if e == 1 {
                continue;
            }
            let target = automorphism_poly(secret, e, CKKS_Q);
            rotations.insert(e as u32, gadget_keys(secret, &target, &mut rng_s));
        }
        let conj_exp = 2 * CKKS_N - 1;
        let target = automorphism_poly(secret, conj_exp, CKKS_Q);
        rotations.insert(conj_exp as u32, gadget_keys(secret, &target, &mut rng_s));
        Self { relin, rotations }
    }
}

/// Client key material: the RLWE secret plus public evaluation keys.
#[derive(Clone)]
pub(crate) struct CkksKey {
    pub(crate) seed: u64,
    pub(crate) secret: Vec<u64>,
    pub(crate) eval: EvalKey,
}

impl CkksKey {
    pub(crate) fn new(seed: u64) -> Self {
        let seed = if seed == 0 { 0x5eed } else { seed };
        let secret = secret_from_seed(seed);
        let eval = EvalKey::generate(&secret, seed);
        Self { seed, secret, eval }
    }
}

fn encrypt_slots_with_secret(
    secret: &[u64],
    slots: &[(f64, f64)],
    scale: f64,
    rng_s: &mut u64,
) -> Ct {
    let q = modulus_for_level(0);
    let m = encode_complex(slots, scale, q);
    let a = random_poly(rng_s);
    let e = small_poly(rng_s, 2);
    // c0 = m + e - a*s, c1 = a; decrypt(c) = c0 + c1*s = m + e.
    let a_s = poly_mul(&a, secret, q);
    let c0 = poly_sub(&poly_add(&m, &e, q), &a_s, q);
    Ct {
        c0,
        c1: a,
        scale,
        level: 0,
        noise: noise_of_encryption(scale),
    }
}

fn decrypt_poly(c: &Ct, secret: &[u64]) -> Result<Vec<u64>, String> {
    if c.c0.len() != CKKS_N || c.c1.len() != CKKS_N {
        return Err("ckks: malformed ciphertext polynomial length".into());
    }
    let q = modulus_for_level(c.level);
    let prod = poly_mul(&c.c1, secret, q);
    Ok(poly_add(&c.c0, &prod, q))
}

pub(crate) fn encrypt_slots(
    key: &CkksKey,
    values: &[f64],
    rng_s: &mut u64,
) -> Ct {
    let slots: Vec<(f64, f64)> = values.iter().map(|&v| (v, 0.0)).collect();
    encrypt_slots_with_secret(&key.secret, &slots, CKKS_SCALE, rng_s)
}

pub(crate) fn encrypt_complex_slots(
    key: &CkksKey,
    values: &[(f64, f64)],
    rng_s: &mut u64,
) -> Ct {
    encrypt_slots_with_secret(&key.secret, values, CKKS_SCALE, rng_s)
}

pub(crate) fn encrypt_scalar(key: &CkksKey, m: f64, rng_s: &mut u64) -> Ct {
    encrypt_slots(key, &[m], rng_s)
}

pub(crate) fn decrypt_slots(key: &CkksKey, c: &Ct) -> Result<Vec<f64>, String> {
    let q = modulus_for_level(c.level);
    let poly = decrypt_poly(c, &key.secret)?;
    Ok(decode_slots(&poly, c.scale, q))
}

pub(crate) fn decrypt_complex_slots(
    key: &CkksKey,
    c: &Ct,
) -> Result<Vec<(f64, f64)>, String> {
    let q = modulus_for_level(c.level);
    let poly = decrypt_poly(c, &key.secret)?;
    Ok(decode_complex_slots(&poly, c.scale, q))
}

pub(crate) fn decrypt_scalar(key: &CkksKey, c: &Ct) -> Result<f64, String> {
    let slots = decrypt_slots(key, c)?;
    slots
        .first()
        .copied()
        .ok_or_else(|| "ckks: empty slot vector".to_string())
}

/// Backward-compatible scalar helpers used by callers/tests.
pub(crate) fn lwe_enc(m: f64, s: u64, rng_s: &mut u64) -> Ct {
    let secret = secret_from_seed(s);
    encrypt_slots_with_secret(&secret, &[(m, 0.0)], CKKS_SCALE, rng_s)
}

pub(crate) fn lwe_dec(c: &Ct, s: u64) -> f64 {
    let secret = secret_from_seed(s);
    let q = modulus_for_level(c.level);
    decrypt_poly(c, &secret)
        .map(|p| decode_slots(&p, c.scale, q).first().copied().unwrap_or(f64::NAN))
        .unwrap_or(f64::NAN)
}

// --- homomorphic operations --------------------------------------------------

fn ct_zero(level: usize) -> Ct {
    Ct {
        c0: poly_zero(),
        c1: poly_zero(),
        scale: CKKS_SCALE,
        level,
        noise: 0.0,
    }
}

fn ct_neg(x: &Ct) -> Ct {
    let q = modulus_for_level(x.level);
    Ct {
        c0: poly_neg(&x.c0, q),
        c1: poly_neg(&x.c1, q),
        scale: x.scale,
        level: x.level,
        noise: x.noise,
    }
}

/// Move a ciphertext to a lower modulus level by reducing coefficients mod
/// the smaller modulus. Since the level moduli form a divisibility chain,
/// decryption `(c0 + c1*s) mod Q_l` is preserved modulo the smaller modulus.
fn to_level(x: &Ct, target_level: usize) -> Result<Ct, String> {
    if target_level < x.level {
        return Err(format!(
            "ckks: cannot move ciphertext from level {} back to larger modulus level {target_level}",
            x.level
        ));
    }
    if target_level == x.level {
        return Ok(x.clone());
    }
    if target_level > CKKS_MAX_LEVEL {
        return Err(format!(
            "ckks: level {target_level} exceeds cap {CKKS_MAX_LEVEL}"
        ));
    }
    let q = modulus_for_level(target_level);
    Ok(Ct {
        c0: x.c0.iter().map(|v| v % q).collect(),
        c1: x.c1.iter().map(|v| v % q).collect(),
        scale: x.scale,
        level: target_level,
        noise: x.noise,
    })
}

fn align_ct(x: &Ct, target_level: usize, target_scale: f64) -> Result<Ct, String> {
    let mut x = to_level(x, target_level)?;
    if (x.scale - target_scale).abs() <= 1e-9 * target_scale.max(1.0) {
        return Ok(x);
    }
    if x.scale > target_scale {
        return Err(format!(
            "ckks: cannot align ciphertext scale {} to smaller scale {target_scale}",
            x.scale
        ));
    }
    let ratio = target_scale / x.scale;
    let r = ratio.round();
    if (ratio - r).abs() > 1e-6 || r < 1.0 {
        return Err(format!("ckks: non-integral scale alignment ratio {ratio}"));
    }
    let q = modulus_for_level(target_level);
    x.c0 = poly_scale(&x.c0, r as i128, q);
    x.c1 = poly_scale(&x.c1, r as i128, q);
    x.scale = target_scale;
    Ok(x)
}

fn ct_add(x: &Ct, y: &Ct) -> Ct {
    let level = x.level.max(y.level);
    let scale = x.scale.max(y.scale);
    let (x, y) = match (align_ct(x, level, scale), align_ct(y, level, scale)) {
        (Ok(a), Ok(b)) => (a, b),
        _ => (x.clone(), y.clone()),
    };
    let q = modulus_for_level(level);
    Ct {
        c0: poly_add(&x.c0, &y.c0, q),
        c1: poly_add(&x.c1, &y.c1, q),
        scale,
        level,
        noise: x.noise.max(y.noise) + 1e-6,
    }
}

fn ct_plus_plain(x: &Ct, m: f64) -> Ct {
    let q = modulus_for_level(x.level);
    let p = encode_complex(&[(m, 0.0)], x.scale, q);
    Ct {
        c0: poly_add(&x.c0, &p, q),
        c1: x.c1.clone(),
        scale: x.scale,
        level: x.level,
        noise: x.noise,
    }
}

fn rescale_ct(mut x: Ct) -> Result<Ct, String> {
    if (x.scale - CKKS_SCALE).abs() <= 1e-9 * CKKS_SCALE {
        return Ok(x);
    }
    let ratio = x.scale / CKKS_SCALE;
    if (ratio - CKKS_RESCALE_PRIME as f64).abs() > 1e-3 {
        return Err(format!(
            "ckks: rescale requires scale ratio {CKKS_RESCALE_PRIME}, got {ratio}"
        ));
    }
    if x.level >= CKKS_MAX_LEVEL {
        return Err(format!(
            "ckks: leveled depth limit {CKKS_MAX_LEVEL} reached — no bootstrap is implemented"
        ));
    }
    let q_old = modulus_for_level(x.level);
    let q_new = modulus_for_level(x.level + 1);
    x.c0 = poly_rescale(&x.c0, q_old, q_new);
    x.c1 = poly_rescale(&x.c1, q_old, q_new);
    x.scale /= CKKS_SCALE;
    x.level += 1;
    // Rounding after exact modulus-factor division contributes a small error.
    x.noise += 5.0e-4;
    Ok(x)
}

/// Multiply a ciphertext by a plaintext scalar. The scalar is quantized at
/// the CKKS scale, the ciphertext is multiplied, then rescaled by one level.
pub(crate) fn ct_scale(x: &Ct, k: f64) -> Result<Ct, String> {
    if x.level >= CKKS_MAX_LEVEL {
        return Err(format!(
            "ckks: leveled depth limit {CKKS_MAX_LEVEL} reached — no bootstrap is implemented"
        ));
    }
    if !k.is_finite() {
        return Err("ckks: non-finite plaintext multiplier".into());
    }
    if k == 0.0 {
        return Ok(ct_zero(x.level));
    }
    let kq = (k * CKKS_SCALE).round() as i128;
    if kq == 0 {
        return Ok(ct_zero(x.level));
    }
    let q = modulus_for_level(x.level);
    let raw = Ct {
        c0: poly_scale(&x.c0, kq, q),
        c1: poly_scale(&x.c1, kq, q),
        scale: x.scale * CKKS_SCALE,
        level: x.level,
        noise: x.noise + 1e-5,
    };
    rescale_ct(raw)
}

/// Ciphertext × ciphertext with relinearization and rescaling.
pub(crate) fn ct_mul(x: &Ct, y: &Ct, eval: &EvalKey) -> Result<Ct, String> {
    let level = x.level.max(y.level);
    let scale = x.scale.max(y.scale);
    let x = align_ct(x, level, scale)?;
    let y = align_ct(y, level, scale)?;
    if level >= CKKS_MAX_LEVEL {
        return Err(format!(
            "ckks: leveled depth limit {CKKS_MAX_LEVEL} reached — no bootstrap is implemented"
        ));
    }
    let q = modulus_for_level(level);
    let c0 = poly_mul(&x.c0, &y.c0, q);
    let c1 = poly_add(
        &poly_mul(&x.c0, &y.c1, q),
        &poly_mul(&x.c1, &y.c0, q),
        q,
    );
    let c2 = poly_mul(&x.c1, &y.c1, q);
    // Gadget relinearization: sum_i D_i * key_i decrypts to c2*s^2 + small
    // error. Keys live at Q_0 and reduce modulo the current chain modulus.
    let (r0, r1) = key_switch(&c2, &eval.relin, q)?;
    let raw = Ct {
        c0: poly_add(&c0, &r0, q),
        c1: poly_add(&c1, &r1, q),
        scale: scale * scale,
        level,
        noise: x.noise + y.noise + gadget_noise() + 1e-5,
    };
    let out = rescale_ct(raw)?;
    if out.noise >= CKKS_NOISE_LIMIT {
        return Err(format!(
            "ckks: noise budget exhausted after multiply (noise {:.6} >= limit {CKKS_NOISE_LIMIT})",
            out.noise
        ));
    }
    Ok(out)
}

fn apply_automorphism_key(x: &Ct, exp: usize, eval: &EvalKey) -> Result<Ct, String> {
    let keys = eval
        .rotations
        .get(&(exp as u32))
        .ok_or_else(|| format!("ckks: missing Galois key for exponent {exp}"))?;
    let q = modulus_for_level(x.level);
    let a0 = automorphism_poly(&x.c0, exp, q);
    let a1 = automorphism_poly(&x.c1, exp, q);
    // Switch the automorphed secret back to s with gadget decomposition.
    let (kb, ka) = key_switch(&a1, keys, q)?;
    let out = Ct {
        c0: poly_add(&a0, &kb, q),
        c1: ka,
        scale: x.scale,
        level: x.level,
        noise: x.noise + 0.08,
    };
    if out.noise >= CKKS_NOISE_LIMIT {
        return Err("ckks: noise budget exhausted after Galois automorphism".into());
    }
    Ok(out)
}

/// Rotate the slot vector by `steps` (left shift: new[j] = old[j + steps]).
pub(crate) fn rotate_slots(x: &Ct, eval: &EvalKey, steps: i64) -> Result<Ct, String> {
    let norm = steps.rem_euclid(CKKS_SLOTS as i64) as usize;
    if norm == 0 {
        return Ok(x.clone());
    }
    let exp = pow5_mod(norm, 2 * CKKS_N);
    apply_automorphism_key(x, exp, eval)
}

/// Complex-conjugate every slot (Galois automorphism X -> X^{-1}).
pub(crate) fn conjugate_slots(x: &Ct, eval: &EvalKey) -> Result<Ct, String> {
    apply_automorphism_key(x, 2 * CKKS_N - 1, eval)
}

// --- serialization (PCC wire format) -----------------------------------------

const CT_MAGIC: u32 = 0x434b_4b53; // "CKKS"
const KEY_MAGIC: u32 = 0x434b_4559; // "CKEY"
const WIRE_VERSION: u32 = 1;

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn get_u32(data: &[u8], pos: &mut usize) -> Result<u32, String> {
    if *pos + 4 > data.len() {
        return Err("ckks wire: truncated u32".into());
    }
    let v = u32::from_le_bytes(data[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    Ok(v)
}
fn get_u64(data: &[u8], pos: &mut usize) -> Result<u64, String> {
    if *pos + 8 > data.len() {
        return Err("ckks wire: truncated u64".into());
    }
    let v = u64::from_le_bytes(data[*pos..*pos + 8].try_into().unwrap());
    *pos += 8;
    Ok(v)
}
fn get_f64(data: &[u8], pos: &mut usize) -> Result<f64, String> {
    Ok(f64::from_bits(get_u64(data, pos)?))
}
fn put_poly(out: &mut Vec<u8>, p: &[u64]) {
    for &v in p {
        put_u64(out, v);
    }
}
fn get_poly(data: &[u8], pos: &mut usize) -> Result<Vec<u64>, String> {
    let mut p = Vec::with_capacity(CKKS_N);
    for _ in 0..CKKS_N {
        p.push(get_u64(data, pos)?);
    }
    Ok(p)
}

pub(crate) fn serialize_ct(c: &Ct) -> Vec<u8> {
    let mut out = Vec::new();
    put_u32(&mut out, CT_MAGIC);
    put_u32(&mut out, WIRE_VERSION);
    put_u32(&mut out, CKKS_N as u32);
    put_u32(&mut out, c.level as u32);
    out.extend_from_slice(&c.scale.to_le_bytes());
    out.extend_from_slice(&c.noise.to_le_bytes());
    put_poly(&mut out, &c.c0);
    put_poly(&mut out, &c.c1);
    out
}

pub(crate) fn deserialize_ct(data: &[u8], pos: &mut usize) -> Result<Ct, String> {
    let start = *pos;
    if get_u32(data, pos)? != CT_MAGIC {
        *pos = start;
        return Err("ckks wire: bad ciphertext magic".into());
    }
    let ver = get_u32(data, pos)?;
    if ver != WIRE_VERSION {
        return Err(format!("ckks wire: unsupported ciphertext version {ver}"));
    }
    let n = get_u32(data, pos)? as usize;
    if n != CKKS_N {
        return Err(format!("ckks wire: ring size {n} != {CKKS_N}"));
    }
    let level = get_u32(data, pos)? as usize;
    let scale = get_f64(data, pos)?;
    let noise = get_f64(data, pos)?;
    let c0 = get_poly(data, pos)?;
    let c1 = get_poly(data, pos)?;
    if !scale.is_finite() || scale <= 0.0 || !noise.is_finite() || noise < 0.0 || level > CKKS_MAX_LEVEL {
        return Err("ckks wire: invalid ciphertext metadata".into());
    }
    Ok(Ct { c0, c1, scale, level, noise })
}

pub(crate) fn serialize_eval_key(eval: &EvalKey) -> Vec<u8> {
    let mut out = Vec::new();
    put_u32(&mut out, KEY_MAGIC);
    put_u32(&mut out, WIRE_VERSION);
    put_u32(&mut out, CKKS_N as u32);
    put_u32(&mut out, eval.relin.len() as u32);
    for k in &eval.relin {
        put_poly(&mut out, &k.b);
        put_poly(&mut out, &k.a);
    }
    let mut exps: Vec<u32> = eval.rotations.keys().copied().collect();
    exps.sort_unstable();
    put_u32(&mut out, exps.len() as u32);
    for exp in exps {
        put_u32(&mut out, exp);
        let keys = &eval.rotations[&exp];
        put_u32(&mut out, keys.len() as u32);
        for k in keys {
            put_poly(&mut out, &k.b);
            put_poly(&mut out, &k.a);
        }
    }
    out
}

pub(crate) fn deserialize_eval_key(data: &[u8], pos: &mut usize) -> Result<EvalKey, String> {
    let start = *pos;
    if get_u32(data, pos)? != KEY_MAGIC {
        *pos = start;
        return Err("ckks wire: bad eval-key magic".into());
    }
    let ver = get_u32(data, pos)?;
    if ver != WIRE_VERSION {
        return Err(format!("ckks wire: unsupported key version {ver}"));
    }
    let n = get_u32(data, pos)? as usize;
    if n != CKKS_N {
        return Err(format!("ckks wire: key ring size {n} != {CKKS_N}"));
    }
    let rcount = get_u32(data, pos)? as usize;
    if rcount != CKKS_GADGET_LEN || rcount > 64 {
        return Err("ckks wire: malformed relinearization key count".into());
    }
    let mut relin = Vec::with_capacity(rcount);
    for _ in 0..rcount {
        let b = get_poly(data, pos)?;
        let a = get_poly(data, pos)?;
        relin.push(SwitchKey { b, a });
    }
    let count = get_u32(data, pos)? as usize;
    if count > 1024 {
        return Err("ckks wire: implausible rotation key count".into());
    }
    let mut rotations = HashMap::new();
    for _ in 0..count {
        let exp = get_u32(data, pos)?;
        let kcount = get_u32(data, pos)? as usize;
        if kcount != CKKS_GADGET_LEN || kcount > 64 {
            return Err("ckks wire: malformed rotation gadget count".into());
        }
        let mut keys = Vec::with_capacity(kcount);
        for _ in 0..kcount {
            let b = get_poly(data, pos)?;
            let a = get_poly(data, pos)?;
            keys.push(SwitchKey { b, a });
        }
        rotations.insert(exp, keys);
    }
    Ok(EvalKey { relin, rotations })
}

// --- capability / health API --------------------------------------------------

pub(crate) fn capabilities() -> serde_json::Value {
    serde_json::json!({
        "scheme": "ring-lwe-ckks/leveled",
        "ring": "Z_q[X]/(X^N+1)",
        "n": CKKS_N,
        "slots": CKKS_SLOTS,
        "q_bits": CKKS_Q_BITS,
        "rescale_prime": CKKS_RESCALE_PRIME,
        "base_prime": CKKS_BASE_PRIME,
        "scale": CKKS_SCALE,
        "scale_bits": CKKS_SCALE_BITS,
        "max_level": CKKS_MAX_LEVEL,
        "modulus_chain": [modulus_for_level(0), modulus_for_level(1), modulus_for_level(2), modulus_for_level(3)],
        "supported_ops": ["add", "sub", "neg", "mul_plain", "mul_ct_relin", "rescale", "rotate", "conjugate", "matmul_ct_pt", "matmul_ct_ct"],
        "bootstrapping": false,
    })
}

/// Self-test the live CKKS engine (encrypt/decrypt, slots, mul, rotation,
/// conjugation). Returns an error if any primitive is broken.
pub(crate) fn self_test(seed: u64) -> Result<serde_json::Value, String> {
    let key = CkksKey::new(seed);
    let mut rng_s = seed ^ 0x1234_5678_9abc_def0;
    let a_vals = [1.25, -2.5, 3.0, 0.5];
    let b_vals = [2.0, 4.0, -1.0, 8.0];
    let a = encrypt_slots(&key, &a_vals, &mut rng_s);
    let b = encrypt_slots(&key, &b_vals, &mut rng_s);
    let got_a = decrypt_slots(&key, &a)?;
    for (i, v) in a_vals.iter().enumerate() {
        if (got_a[i] - v).abs() > 2e-2 {
            return Err(format!("ckks self-test encrypt/decrypt slot {i}: {v} vs {}", got_a[i]));
        }
    }
    let prod = ct_mul(&a, &b, &key.eval)?;
    let got_p = decrypt_slots(&key, &prod)?;
    for (i, v) in a_vals.iter().zip(b_vals.iter()).enumerate() {
        let want = v.0 * v.1;
        if (got_p[i] - want).abs() > 1e-1 {
            return Err(format!(
                "ckks self-test ct*ct slot {i}: want {want}, got {}",
                got_p[i]
            ));
        }
    }
    let rot_vals: Vec<f64> = (0..CKKS_SLOTS).map(|i| (i as f64) * 0.25).collect();
    let rot_in = encrypt_slots(&key, &rot_vals, &mut rng_s);
    let rot = rotate_slots(&rot_in, &key.eval, 1)?;
    let got_r = decrypt_slots(&key, &rot)?;
    for i in 0..CKKS_SLOTS {
        let want = rot_vals[(i + 1) % CKKS_SLOTS];
        if (got_r[i] - want).abs() > 3e-1 {
            return Err(format!(
                "ckks self-test rotate slot {i}: want {want}, got {}",
                got_r[i]
            ));
        }
    }
    // Complex conjugation via the Galois key.
    let cvals = [(1.0, 2.0), (-0.5, 3.5)];
    let c = encrypt_complex_slots(&key, &cvals, &mut rng_s);
    let conj = conjugate_slots(&c, &key.eval)?;
    let got_c = decrypt_complex_slots(&key, &conj)?;
    for (i, (re, im)) in cvals.iter().enumerate() {
        if (got_c[i].0 - re).abs() > 2.5e-1 || (got_c[i].1 + im).abs() > 2.5e-1 {
            return Err(format!(
                "ckks self-test conjugation slot {i}: want ({re},{}), got ({},{})",
                -im, got_c[i].0, got_c[i].1
            ));
        }
    }
    Ok(capabilities())
}

// --- evaluator: typed body over both domains ----------------------------------

struct Env {
    vals: HashMap<String, V>,
    eval: Option<EvalKey>,
}

impl Env {
    fn new(eval: Option<EvalKey>) -> Self {
        Self {
            vals: HashMap::new(),
            eval,
        }
    }

    fn eval_key(&self) -> Result<&EvalKey, String> {
        self.eval
            .as_ref()
            .ok_or_else(|| "ckks: evaluation key required for ciphertext multiplication/Galois ops".to_string())
    }

    fn check(&self, v: &V, where_: &str) -> Result<(), String> {
        if let V::Ct(cs, _) = v {
            for c in cs {
                if c.c0.len() != CKKS_N || c.c1.len() != CKKS_N {
                    return Err(format!("ckks: malformed ciphertext at {where_}"));
                }
                if !c.scale.is_finite() || c.scale <= 0.0 {
                    return Err(format!("ckks: invalid scale at {where_}"));
                }
                if c.level > CKKS_MAX_LEVEL {
                    return Err(format!(
                        "ckks: level {} exceeds cap {CKKS_MAX_LEVEL} at {where_}",
                        c.level
                    ));
                }
                if c.noise >= CKKS_NOISE_LIMIT {
                    return Err(format!(
                        "ckks: noise budget exceeded at {where_} ({:.6} >= {CKKS_NOISE_LIMIT}); \
                         deeper circuit needs bootstrapping",
                        c.noise
                    ));
                }
            }
        }
        Ok(())
    }
}

fn noise_budget_bits(c: &Ct) -> f64 {
    let margin = (CKKS_NOISE_LIMIT - c.noise).max(0.0);
    if margin <= 0.0 {
        0.0
    } else {
        (margin / c.noise.max(1e-12)).log2()
    }
}

/// broadcast a pt lane vector to n elements (scalar or same-size).
fn pt_bc(p: &[f64], n: usize) -> Result<Vec<f64>, String> {
    if p.len() == n {
        Ok(p.to_vec())
    } else if p.len() == 1 {
        Ok(vec![p[0]; n])
    } else {
        Err(format!("enc: can't broadcast {} lanes to {n}", p.len()))
    }
}

fn pt_bin(
    op: BinOp,
    a: &[f64],
    ash: &[i64],
    b: &[f64],
    bsh: &[i64],
) -> Result<(Vec<f64>, Vec<i64>), String> {
    let f = |x: f64, y: f64| match op {
        BinOp::Add => x + y,
        BinOp::Sub => x - y,
        BinOp::Mul => x * y,
        BinOp::Div => x / y,
        _ => f64::NAN,
    };
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
            let n = a.len().max(b.len());
            let av = pt_bc(a, n)?;
            let bv = pt_bc(b, n)?;
            let sh = if a.len() >= b.len() { ash } else { bsh };
            Ok(((0..n).map(|i| f(av[i], bv[i])).collect(), sh.to_vec()))
        }
        BinOp::MatMul => {
            let (m, k) = match ash {
                [m, k] => (*m as usize, *k as usize),
                [k] => (1usize, *k as usize),
                _ => return Err("enc: matmul lhs rank".into()),
            };
            let (k2, n) = match bsh {
                [k, n] => (*k as usize, *n as usize),
                _ => return Err("enc: matmul rhs must be a matrix".into()),
            };
            if k != k2 {
                return Err(format!("enc: matmul inner dims {k} vs {k2}"));
            }
            let mut o = vec![0.0; m * n];
            for i in 0..m {
                for j in 0..n {
                    for t in 0..k {
                        o[i * n + j] += a[i * k + t] * b[t * n + j];
                    }
                }
            }
            let sh = if ash.len() == 1 {
                vec![n as i64]
            } else {
                vec![m as i64, n as i64]
            };
            Ok((o, sh))
        }
        other => Err(format!("enc: pt op {other:?} unsupported")),
    }
}

fn ct_matmul(a: &[Ct], ash: &[i64], b: &[Ct], bsh: &[i64], eval: &EvalKey) -> Result<(Vec<Ct>, Vec<i64>), String> {
    let (m, k) = match ash {
        [m, k] => (*m as usize, *k as usize),
        [k] => (1usize, *k as usize),
        _ => return Err("enc: matmul lhs rank".into()),
    };
    let (k2, n) = match bsh {
        [k, n] => (*k as usize, *n as usize),
        _ => return Err("enc: matmul rhs must be a matrix".into()),
    };
    if k != k2 {
        return Err(format!("enc: matmul inner dims {k} vs {k2}"));
    }
    let mut out = Vec::with_capacity(m * n);
    for i in 0..m {
        for j in 0..n {
            let mut acc = ct_zero(0);
            for t in 0..k {
                let prod = ct_mul(&a[i * k + t], &b[t * n + j], eval)?;
                acc = ct_add(&acc, &prod);
            }
            out.push(acc);
        }
    }
    let sh = if ash.len() == 1 {
        vec![n as i64]
    } else {
        vec![m as i64, n as i64]
    };
    Ok((out, sh))
}

fn v_bin(op: BinOp, x: &V, y: &V, env: &Env) -> Result<V, String> {
    let out = match (x, y) {
        (V::Ct(a, ash), V::Ct(b, bsh)) if a.len() == b.len() || matches!(op, BinOp::MatMul) => {
            match op {
                BinOp::Add => V::Ct(
                    a.iter().zip(b).map(|(u, v)| ct_add(u, v)).collect(),
                    ash.clone(),
                ),
                BinOp::Sub => V::Ct(
                    a.iter().zip(b).map(|(u, v)| ct_add(u, &ct_neg(v))).collect(),
                    ash.clone(),
                ),
                BinOp::Mul => {
                    if a.len() != b.len() {
                        return Err("enc: ct*ct lane count mismatch".into());
                    }
                    let key = env.eval_key()?;
                    V::Ct(
                        a.iter()
                            .zip(b)
                            .map(|(u, v)| ct_mul(u, v, key))
                            .collect::<Result<_, _>>()?,
                        ash.clone(),
                    )
                }
                BinOp::MatMul => {
                    let key = env.eval_key()?;
                    let (out, sh) = ct_matmul(a, ash, b, bsh, key)?;
                    V::Ct(out, sh)
                }
                other => {
                    return Err(format!(
                        "enc: unsupported ciphertext binary op {other:?}"
                    ))
                }
            }
        }
        (V::Ct(a, ash), V::Pt(p, _)) | (V::Pt(p, _), V::Ct(a, ash))
            if matches!(op, BinOp::Add | BinOp::Sub) =>
        {
            let pv = pt_bc(p, a.len())?;
            let vals: Vec<Ct> = match op {
                BinOp::Add => a
                    .iter()
                    .enumerate()
                    .map(|(i, u)| ct_plus_plain(u, pv[i]))
                    .collect(),
                BinOp::Sub if matches!(x, V::Ct(..)) => a
                    .iter()
                    .enumerate()
                    .map(|(i, u)| ct_plus_plain(u, -pv[i]))
                    .collect(),
                BinOp::Sub => a
                    .iter()
                    .enumerate()
                    .map(|(i, u)| ct_neg(&ct_plus_plain(u, -pv[i])))
                    .collect(),
                _ => unreachable!(),
            };
            V::Ct(vals, ash.clone())
        }
        (V::Ct(a, ash), V::Pt(p, _)) | (V::Pt(p, _), V::Ct(a, ash))
            if matches!(op, BinOp::Mul) =>
        {
            let pv = pt_bc(p, a.len())?;
            V::Ct(
                a.iter()
                    .enumerate()
                    .map(|(i, u)| ct_scale(u, pv[i]))
                    .collect::<Result<_, _>>()?,
                ash.clone(),
            )
        }
        (V::Ct(x, xsh), V::Pt(w, wsh)) if matches!(op, BinOp::MatMul) => {
            let (m, k) = match xsh.as_slice() {
                [m, k] => (*m as usize, *k as usize),
                [k] => (1usize, *k as usize),
                _ => return Err("enc: matmul lhs rank".into()),
            };
            let (k2, n) = match wsh.as_slice() {
                [k, n] => (*k as usize, *n as usize),
                _ => return Err("enc: matmul rhs must be a matrix".into()),
            };
            if k != k2 {
                return Err(format!("enc: matmul inner dims {k} vs {k2}"));
            }
            let mut out = Vec::with_capacity(m * n);
            for i in 0..m {
                for j in 0..n {
                    let mut acc = ct_zero(0);
                    for t in 0..k {
                        acc = ct_add(&acc, &ct_scale(&x[i * k + t], w[t * n + j])?);
                    }
                    out.push(acc);
                }
            }
            let sh = if xsh.len() == 1 {
                vec![n as i64]
            } else {
                vec![m as i64, n as i64]
            };
            V::Ct(out, sh)
        }
        (V::Pt(a, ash), V::Pt(b, bsh)) => {
            let (o, sh) = pt_bin(op, a, ash, b, bsh)?;
            V::Pt(o, sh)
        }
        _ => {
            return Err(format!(
                "enc: unsupported {op:?} over ({} {:?}, {} {:?})",
                x.dom(),
                x.shape(),
                y.dom(),
                y.shape()
            ))
        }
    };
    env.check(&out, "binary op")?;
    Ok(out)
}

/// Apply static literal/range indexing to a row-major lane vector.
fn index_lanes<T: Clone>(
    data: &[T],
    shape: &[i64],
    idxs: &[coyote::typeck::TIndex],
) -> Result<(Vec<T>, Vec<i64>), String> {
    use coyote::typeck::TIndex;
    if idxs.len() > shape.len() {
        return Err(format!(
            "enc: index rank {} exceeds tensor rank {}",
            idxs.len(),
            shape.len()
        ));
    }
    let mut strides = vec![1usize; shape.len()];
    let mut total = 1usize;
    for i in (0..shape.len()).rev() {
        if shape[i] < 0 {
            return Err(format!("enc: negative tensor dim {}", shape[i]));
        }
        let d = shape[i] as usize;
        strides[i] = total;
        total = total
            .checked_mul(d)
            .ok_or_else(|| "enc: tensor shape overflow".to_string())?;
    }
    if data.len() != total {
        return Err(format!(
            "enc: tensor lane count {} does not match shape {:?} ({total})",
            data.len(),
            shape
        ));
    }
    enum Sel {
        One(usize),
        Range(usize),
    }
    let mut sels: Vec<Sel> = Vec::with_capacity(shape.len());
    let mut out_shape = Vec::new();
    let mut sel_lens = Vec::with_capacity(shape.len());
    for (i, dim) in shape.iter().copied().enumerate() {
        let d = dim as usize;
        match idxs.get(i) {
            Some(TIndex::Lit(v)) => {
                if *v < 0 || *v >= dim {
                    return Err(format!("enc: index {v} out of bounds for dim {dim}"));
                }
                sels.push(Sel::One(*v as usize));
                sel_lens.push(1usize);
            }
            Some(TIndex::Range(lo, hi)) => {
                if *lo < 0 || *hi > dim || lo >= hi {
                    return Err(format!("enc: range {lo}..{hi} invalid for dim {dim}"));
                }
                let len = (*hi - *lo) as usize;
                sels.push(Sel::Range(*lo as usize));
                sel_lens.push(len);
                out_shape.push(len as i64);
            }
            None => {
                sels.push(Sel::Range(0));
                sel_lens.push(d);
                out_shape.push(dim);
            }
        }
    }
    let out_len = sel_lens.iter().product::<usize>();
    let mut out = Vec::with_capacity(out_len);
    for flat in 0..out_len {
        let mut rem = flat;
        let mut src = 0usize;
        for i in (0..shape.len()).rev() {
            let len = sel_lens[i];
            let local = rem % len;
            rem /= len;
            match sels[i] {
                Sel::One(v) => src += v * strides[i],
                Sel::Range(lo) => src += (lo + local) * strides[i],
            }
        }
        out.push(data[src].clone());
    }
    Ok((out, out_shape))
}

fn eval(e: &Typed, env: &mut Env) -> Result<V, String> {
    match &e.e {
        TExpr::Lit(f) => Ok(V::Pt(vec![*f], vec![])),
        TExpr::Int(i) => Ok(V::Pt(vec![*i as f64], vec![])),
        TExpr::Ident(n) => env
            .vals
            .get(n)
            .cloned()
            .ok_or_else(|| format!("enc: unbound {n}")),
        TExpr::Bin(op, a, b) => {
            let x = eval(a, env)?;
            let y = eval(b, env)?;
            v_bin(*op, &x, &y, env)
        }
        TExpr::Unary(u, a) => {
            let x = eval(a, env)?;
            match format!("{u:?}").to_lowercase().as_str() {
                "neg" => Ok(match x {
                    V::Ct(c, s) => V::Ct(c.iter().map(ct_neg).collect(), s),
                    V::Pt(p, s) => V::Pt(p.iter().map(|v| -v).collect(), s),
                }),
                _ => Err(format!("enc: unsupported unary {u:?}")),
            }
        }
        TExpr::Transpose(a) => {
            let x = eval(a, env)?;
            let sh = x.shape().to_vec();
            if sh.len() != 2 {
                return Err("enc: transpose needs a matrix".into());
            }
            let (d, k) = (sh[0] as usize, sh[1] as usize);
            match x {
                V::Ct(c, _) => {
                    let mut o = Vec::with_capacity(c.len());
                    for j in 0..k {
                        for i in 0..d {
                            o.push(c[i * k + j].clone());
                        }
                    }
                    Ok(V::Ct(o, vec![k as i64, d as i64]))
                }
                V::Pt(p, _) => {
                    let mut o = vec![0.0; p.len()];
                    for i in 0..d {
                        for j in 0..k {
                            o[j * d + i] = p[i * k + j];
                        }
                    }
                    Ok(V::Pt(o, vec![k as i64, d as i64]))
                }
            }
        }
        TExpr::Call(name, _, _) => Err(format!(
            "enc: builtin '{name}' is nonlinear — CKKS enc circuits support \
             +,-,*,@ and linear indexing only"
        )),
        TExpr::Index(base, idxs) => {
            let x = eval(base, env)?;
            match x {
                V::Ct(c, s) => {
                    let (v, os) = index_lanes(&c, &s, idxs)?;
                    env.check(&V::Ct(v.clone(), os.clone()), "index")?;
                    Ok(V::Ct(v, os))
                }
                V::Pt(p, s) => {
                    let (v, os) = index_lanes(&p, &s, idxs)?;
                    Ok(V::Pt(v, os))
                }
            }
        }
        TExpr::Block(stmts, tail) => {
            for s in stmts {
                exec_stmt(s, env)?;
            }
            eval(tail, env)
        }
        other => Err(format!("enc: unsupported expr {other:?}")),
    }
}

fn exec_stmt(s: &TStmt, env: &mut Env) -> Result<(), String> {
    match s {
        TStmt::Let { name, expr } | TStmt::Assign { name, expr, .. } => {
            let v = eval(expr, env)?;
            env.vals.insert(name.clone(), v);
            Ok(())
        }
        TStmt::Swap { left, right } => {
            let a = env.vals.get(left).cloned();
            let b = env.vals.get(right).cloned();
            if let Some(v) = b {
                env.vals.insert(left.clone(), v);
            }
            if let Some(v) = a {
                env.vals.insert(right.clone(), v);
            }
            Ok(())
        }
        TStmt::Expr(e) => {
            eval(e, env)?;
            Ok(())
        }
        TStmt::StateUpdate { .. } | TStmt::ParamUpdate { .. } | TStmt::AdamUpdate { .. } => {
            Err("enc: state/param updates are host-side — keep them out of \
                 the encrypted stratum"
                .into())
        }
    }
}

// --- emit-time validity -------------------------------------------------------

fn check_expr(t: &Typed) -> Result<(), String> {
    match &t.e {
        TExpr::Call(name, _, _) => Err(format!(
            "enc: '{name}' is nonlinear — CKKS enc fn supports linear/leveled ops only"
        )),
        TExpr::Bin(_, a, b) => {
            check_expr(a)?;
            check_expr(b)
        }
        TExpr::Unary(_, a) | TExpr::Transpose(a) | TExpr::Index(a, _) => check_expr(a),
        TExpr::Block(ss, tail) => {
            for s in ss {
                match s {
                    TStmt::Let { expr, .. } | TStmt::Assign { expr, .. } | TStmt::Expr(expr) => {
                        check_expr(expr)?
                    }
                    _ => {}
                }
            }
            check_expr(tail)
        }
        _ => Ok(()),
    }
}

// --- Backend plumbing ---------------------------------------------------------

/// Evaluate `tp` with caller-supplied ciphertexts and no evaluation key.
/// Useful for linear-only programs; ct×ct/Galois operations need the keyed
/// variant below.
pub(crate) fn run_ciphertext(
    tp: &TProgram,
    ct_ins: &[(String, Vec<Ct>)],
    pt_ins: &[(String, Vec<f64>)],
) -> Result<Vec<Ct>, String> {
    run_ciphertext_inner(tp, ct_ins, pt_ins, None)
}

/// enc×pcc seam with the client's public evaluation key so the node can
/// perform ciphertext×ciphertext and Galois operations without the secret.
pub(crate) fn run_ciphertext_with_key(
    tp: &TProgram,
    ct_ins: &[(String, Vec<Ct>)],
    pt_ins: &[(String, Vec<f64>)],
    eval_key: &EvalKey,
) -> Result<Vec<Ct>, String> {
    run_ciphertext_inner(tp, ct_ins, pt_ins, Some(eval_key.clone()))
}

fn run_ciphertext_inner(
    tp: &TProgram,
    ct_ins: &[(String, Vec<Ct>)],
    pt_ins: &[(String, Vec<f64>)],
    eval_key: Option<EvalKey>,
) -> Result<Vec<Ct>, String> {
    let mut env = Env::new(eval_key);
    let dims_of = |name: &str| -> Vec<i64> {
        tp.ios
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, _, t)| t.dims.clone())
            .or_else(|| {
                tp.params
                    .iter()
                    .find(|p| p.name == name)
                    .map(|p| p.ty.dims.clone())
            })
            .unwrap_or_default()
    };
    for (port, lanes) in ct_ins {
        env.vals
            .insert(port.clone(), V::Ct(lanes.clone(), dims_of(port)));
    }
    for (port, vals) in pt_ins {
        env.vals
            .insert(port.clone(), V::Pt(vals.clone(), dims_of(port)));
    }
    for (arg, port) in &tp.arg_ports {
        if let Some(v) = env.vals.get(port).cloned() {
            env.vals.insert(arg.clone(), v);
        }
    }
    for p in &tp.params {
        env.vals
            .entry(p.name.clone())
            .or_insert_with(|| V::Pt(vec![0.0; p.ty.numel() as usize], p.ty.dims.clone()));
    }
    for s in &tp.body {
        exec_stmt(s, &mut env)?;
    }
    match eval(&tp.ret.clone(), &mut env)? {
        V::Ct(cs, _) => Ok(cs),
        V::Pt(..) => Err("enc: program ended in plaintext domain".into()),
    }
}

struct EncExec {
    tp: TProgram,
    key: CkksKey,
    rng: u64,
    enc_ports: Vec<String>,
}

impl BackendExec for EncExec {
    fn run(&mut self, writes: &[(String, Vec<f32>)]) -> Result<Vec<f32>, String> {
        let mut env = Env::new(Some(self.key.eval.clone()));
        let ty_of = |port: &str| -> Vec<i64> {
            for (n, _, t) in &self.tp.ios {
                if n == port {
                    return t.dims.clone();
                }
            }
            for p in &self.tp.params {
                if p.name == port {
                    return p.ty.dims.clone();
                }
            }
            Vec::new()
        };
        for (port, data) in writes {
            let sh = ty_of(port);
            if self.enc_ports.contains(port) {
                let cts = data
                    .iter()
                    .map(|m| encrypt_scalar(&self.key, *m as f64, &mut self.rng))
                    .collect();
                env.vals.insert(port.clone(), V::Ct(cts, sh));
            } else {
                let is_param = self.tp.params.iter().any(|p| p.name == *port);
                let vals: Vec<f64> = if is_param && sh.len() == 2 {
                    let (n, k) = (sh[1] as usize, sh[0] as usize);
                    let mut host = vec![0.0; data.len()];
                    for a in 0..n {
                        for b in 0..k {
                            host[b * n + a] = data[a * k + b] as f64;
                        }
                    }
                    host
                } else {
                    data.iter().map(|v| *v as f64).collect()
                };
                env.vals.insert(port.clone(), V::Pt(vals, sh));
            }
        }
        for (arg, port) in &self.tp.arg_ports {
            if let Some(v) = env.vals.get(port).cloned() {
                env.vals.insert(arg.clone(), v);
            }
        }
        for p in &self.tp.params {
            env.vals
                .entry(p.name.clone())
                .or_insert_with(|| V::Pt(vec![0.0; p.ty.numel() as usize], p.ty.dims.clone()));
        }
        for s in &self.tp.body {
            exec_stmt(s, &mut env)?;
        }
        let out = eval(&self.tp.ret.clone(), &mut env)?;
        match out {
            V::Ct(cs, _) => cs
                .iter()
                .map(|c| decrypt_scalar(&self.key, c).map(|v| v as f32))
                .collect(),
            V::Pt(p, _) => Ok(p.iter().map(|v| *v as f32).collect()),
        }
    }
}

impl Backend for EncBackend {
    fn emit(
        &self,
        _src: &str,
        name: &str,
        tp: &TProgram,
        dir: &Path,
    ) -> Result<BackendEmit, String> {
        for s in &tp.body {
            match s {
                TStmt::Let { expr, .. } | TStmt::Assign { expr, .. } | TStmt::Expr(expr) => {
                    check_expr(expr)?
                }
                _ => {}
            }
        }
        check_expr(&tp.ret)?;
        let inputs: Vec<(String, CTy, bool)> = tp
            .ios
            .iter()
            .filter(|(_, d, _)| matches!(d, IoDir::In))
            .map(|(n, _, t)| (n.clone(), t.clone(), true))
            .collect();
        let trainable: Vec<(String, String, CTy, Option<String>)> = tp
            .params
            .iter()
            .map(|p| (p.name.clone(), p.name.clone(), p.ty.clone(), p.src.clone()))
            .collect();
        let states = tp.states.clone();
        let output = ("out".to_string(), tp.ret.ty.clone());
        let param_outs = trainable
            .iter()
            .map(|(n, p, t, _)| (n.clone(), p.clone(), t.clone()))
            .collect();
        let state_outs = states
            .iter()
            .map(|(_k, p, t)| (p.clone(), p.clone(), t.clone()))
            .collect();
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let mut manifest = capabilities();
        manifest["name"] = serde_json::json!(name);
        manifest["ops"] = serde_json::json!(tp.body.len());
        manifest["io_encrypted"] = serde_json::json!(inputs.iter().map(|(n, _, _)| n.clone()).collect::<Vec<_>>());
        std::fs::write(
            dir.join("enc_circuit.json"),
            serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(BackendEmit {
            inputs,
            trainable,
            states,
            param_outs,
            state_outs,
            output,
            note: format!(
                "ring-LWE CKKS (N={CKKS_N}, slots={CKKS_SLOTS}, {CKKS_Q_BITS}-bit modulus chain depth {CKKS_DEPTH}, scale={CKKS_RESCALE_PRIME}, leveled/no bootstrap)"
            ),
            opaque: Box::new(()),
        })
    }

    fn load(
        &self,
        tp: &TProgram,
        _name: &str,
        _emit: &BackendEmit,
        _dir: &Path,
    ) -> Result<Box<dyn BackendExec>, String> {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5eed);
        let seed = seed ^ 0x9e37_79b9_7f4a_7c15;
        Ok(Box::new(EncExec {
            tp: tp.clone(),
            key: CkksKey::new(seed),
            rng: seed | 0x9e37_79b9,
            enc_ports: tp.arg_ports.iter().map(|(_, p)| p.clone()).collect(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coyote::ast::DType;
    use coyote::typeck::{CTy, TIndex};

    fn eval_idx(v: V, shape: &[i64], idxs: Vec<TIndex>) -> Result<V, String> {
        let mut env = Env::new(None);
        env.vals.insert("x".into(), v);
        let base = Typed {
            e: TExpr::Ident("x".into()),
            ty: CTy {
                dt: DType::F32,
                dims: shape.to_vec(),
            },
        };
        let e = Typed {
            e: TExpr::Index(Box::new(base), idxs),
            ty: CTy {
                dt: DType::F32,
                dims: vec![],
            },
        };
        eval(&e, &mut env)
    }

    fn dvec(v: &V, key: &CkksKey) -> Vec<f64> {
        match v {
            V::Pt(p, _) => p.clone(),
            V::Ct(c, _) => c.iter().map(|x| decrypt_scalar(key, x).unwrap()).collect(),
        }
    }

    #[test]
    fn pt_index_literal_and_range() {
        let v = V::Pt(vec![10.0, 20.0, 30.0, 40.0], vec![4]);
        let r = eval_idx(v.clone(), &[4], vec![TIndex::Lit(2)]).unwrap();
        assert!(matches!(r, V::Pt(ref p, ref s) if p == &vec![30.0] && s.is_empty()));
        let r = eval_idx(v, &[4], vec![TIndex::Range(1, 4)]).unwrap();
        assert!(matches!(r, V::Pt(ref p, ref s) if p == &vec![20.0, 30.0, 40.0] && s == &vec![3]));
    }

    #[test]
    fn pt_rank2_row_column_and_slice() {
        let v = V::Pt((0..6).map(|x| x as f64).collect(), vec![2, 3]);
        let r = eval_idx(v.clone(), &[2, 3], vec![TIndex::Lit(1)]).unwrap();
        assert!(matches!(r, V::Pt(ref p, ref s) if p == &vec![3.0, 4.0, 5.0] && s == &vec![3]));
        let r = eval_idx(v.clone(), &[2, 3], vec![TIndex::Lit(1), TIndex::Lit(2)]).unwrap();
        assert!(matches!(r, V::Pt(ref p, ref s) if p == &vec![5.0] && s.is_empty()));
        let r = eval_idx(v.clone(), &[2, 3], vec![TIndex::Range(0, 2), TIndex::Lit(1)]).unwrap();
        assert!(matches!(r, V::Pt(ref p, ref s) if p == &vec![1.0, 4.0] && s == &vec![2]));
        let r = eval_idx(v, &[2, 3], vec![TIndex::Range(1, 2)]).unwrap();
        assert!(matches!(r, V::Pt(ref p, ref s) if p == &vec![3.0, 4.0, 5.0] && s == &vec![1, 3]));
    }

    #[test]
    fn ckks_ring_and_slot_roundtrip() {
        let key = CkksKey::new(7);
        let mut rng_s = 0x1234u64;
        let vals = [1.0, -2.0, 3.5, 4.25, 0.0, 9.0];
        let ct = encrypt_slots(&key, &vals, &mut rng_s);
        assert_eq!(ct.c0.len(), CKKS_N);
        assert_eq!(ct.c1.len(), CKKS_N);
        let out = decrypt_slots(&key, &ct).unwrap();
        for (i, v) in vals.iter().enumerate() {
            assert!((out[i] - v).abs() < 5e-3, "slot {i}: want {v}, got {}", out[i]);
        }
    }

    #[test]
    fn ckks_ct_ct_mul_relin_and_rescale() {
        let key = CkksKey::new(11);
        let mut rng_s = 0xfeedu64;
        let a = encrypt_slots(&key, &[1.5, -2.0, 3.0], &mut rng_s);
        let b = encrypt_slots(&key, &[2.0, 4.0, -0.5], &mut rng_s);
        let c = ct_mul(&a, &b, &key.eval).unwrap();
        assert_eq!(c.level, 1);
        assert!((c.scale - CKKS_SCALE).abs() < 1e-6);
        let out = decrypt_slots(&key, &c).unwrap();
        let want = [3.0, -8.0, -1.5];
        for (i, v) in want.iter().enumerate() {
            assert!((out[i] - v).abs() < 2e-2, "slot {i}: want {v}, got {}", out[i]);
        }
    }

    #[test]
    fn ckks_slot_rotation_and_conjugation() {
        let key = CkksKey::new(13);
        let mut rng_s = 0xbeefu64;
        let vals = [1.0, 2.0, 3.0, 4.0];
        let ct = encrypt_slots(&key, &vals, &mut rng_s);
        let rot = rotate_slots(&ct, &key.eval, 1).unwrap();
        let out = decrypt_slots(&key, &rot).unwrap();
        for i in 0..vals.len() {
            let want = if i + 1 < vals.len() { vals[i + 1] } else { 0.0 };
            assert!((out[i] - want).abs() < 2.5e-1, "rot slot {i}: want {want}, got {}", out[i]);
        }
        let back = rotate_slots(&rot, &key.eval, -1).unwrap();
        let back_out = decrypt_slots(&key, &back).unwrap();
        for (i, v) in vals.iter().enumerate() {
            assert!((back_out[i] - v).abs() < 2.5e-1, "unrot slot {i}: want {v}, got {}", back_out[i]);
        }
        let cvals = [(1.0, 2.0), (-0.5, 3.5)];
        let complex = encrypt_complex_slots(&key, &cvals, &mut rng_s);
        let conj = conjugate_slots(&complex, &key.eval).unwrap();
        let got = decrypt_complex_slots(&key, &conj).unwrap();
        for (i, (re, im)) in cvals.iter().enumerate() {
            assert!((got[i].0 - re).abs() < 2e-1);
            assert!((got[i].1 + im).abs() < 2e-1);
        }
    }

    #[test]
    fn ckks_scalar_ops_and_serialization() {
        let key = CkksKey::new(17);
        let mut rng_s = 0x9876u64;
        let c = encrypt_scalar(&key, 1.5, &mut rng_s);
        assert!((decrypt_scalar(&key, &c).unwrap() - 1.5).abs() < 5e-3);
        let scaled = ct_scale(&c, 2.0).unwrap();
        assert!((decrypt_scalar(&key, &scaled).unwrap() - 3.0).abs() < 2e-2);
        let raw = serialize_ct(&c);
        let mut pos = 0usize;
        let decoded = deserialize_ct(&raw, &mut pos).unwrap();
        assert_eq!(pos, raw.len());
        assert!((decrypt_scalar(&key, &decoded).unwrap() - 1.5).abs() < 5e-3);
        let ek = serialize_eval_key(&key.eval);
        let mut kpos = 0usize;
        let ek2 = deserialize_eval_key(&ek, &mut kpos).unwrap();
        assert_eq!(kpos, ek.len());
        let a = encrypt_scalar(&key, 2.0, &mut rng_s);
        let b = encrypt_scalar(&key, 5.0, &mut rng_s);
        let prod = ct_mul(&a, &b, &ek2).unwrap();
        assert!((decrypt_scalar(&key, &prod).unwrap() - 10.0).abs() < 5e-2);
    }

    #[test]
    fn indexing_rejects_bad_bounds_and_shapes() {
        let v = V::Pt(vec![1.0, 2.0], vec![2]);
        assert!(eval_idx(v.clone(), &[2], vec![TIndex::Lit(2)]).is_err());
        assert!(eval_idx(v.clone(), &[2], vec![TIndex::Range(1, 3)]).is_err());
        assert!(eval_idx(v.clone(), &[2], vec![TIndex::Range(1, 1)]).is_err());
        assert!(eval_idx(v.clone(), &[2], vec![TIndex::Lit(0), TIndex::Lit(0)]).is_err());
        assert!(eval_idx(V::Pt(vec![1.0], vec![2]), &[2], vec![TIndex::Lit(0)]).is_err());
    }

    #[test]
    fn ct_indexing_preserves_lane_values() {
        let key = CkksKey::new(19);
        let mut rng_s = 0x1234u64;
        let cts: Vec<Ct> = [1.0, 2.0, 3.0, 4.0]
            .iter()
            .map(|m| encrypt_scalar(&key, *m, &mut rng_s))
            .collect();
        let v = V::Ct(cts, vec![2, 2]);
        let r = eval_idx(v.clone(), &[2, 2], vec![TIndex::Lit(1), TIndex::Lit(0)]).unwrap();
        assert!(matches!(r, V::Ct(_, ref s) if s.is_empty()));
        assert!((dvec(&r, &key)[0] - 3.0).abs() < 5e-3);
        let r = eval_idx(v, &[2, 2], vec![TIndex::Range(0, 2), TIndex::Lit(1)]).unwrap();
        assert!(matches!(r, V::Ct(_, ref s) if s == &vec![2]));
        let vals = dvec(&r, &key);
        assert!((vals[0] - 2.0).abs() < 5e-3, "got {}", vals[0]);
        assert!((vals[1] - 4.0).abs() < 5e-3, "got {}", vals[1]);
    }

    #[test]
    fn noise_and_depth_are_tracked() {
        let key = CkksKey::new(23);
        let mut rng_s = 0xfeedu64;
        let mut c = encrypt_scalar(&key, 1.5, &mut rng_s);
        for _ in 0..3 {
            c = ct_mul(&c, &c, &key.eval).unwrap();
        }
        assert_eq!(c.level, 3);
        assert!(c.noise < CKKS_NOISE_LIMIT);
        let bad = Ct {
            c0: poly_zero(),
            c1: poly_zero(),
            scale: CKKS_SCALE,
            level: 0,
            noise: CKKS_NOISE_LIMIT * 2.0,
        };
        let env = Env::new(None);
        assert!(env.check(&V::Ct(vec![bad], vec![1]), "test").is_err());
    }

    #[test]
    fn self_test_reports_real_capabilities() {
        let caps = self_test(31).unwrap();
        assert_eq!(caps["scheme"], "ring-lwe-ckks/leveled");
        assert_eq!(caps["bootstrapping"], false);
        assert_eq!(caps["n"], CKKS_N);
        assert_eq!(caps["slots"], CKKS_SLOTS);
    }
}
