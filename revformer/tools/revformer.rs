// RevFormer — a tiny exact-integer reversible transformer-style language model.
//
// Pure Rust (std only). Train -> quantize -> emit `.cy` reversible kernel ->
// measure zero-stored-activation backward -> un-generate the last token.
//
// Architecture (fixed):
//   T = 4 token positions, D = 2 hidden lanes per token, V = 32 byte vocab,
//   L = 2 layers.
//   init:      h[t] = emb[x_t] + pos[t]                    (nonnegative fixed point)
//   per layer:
//     causal:  h[t] += Wmix[l] @ h[t-1]   (t = 1..T-1, in place, causal)
//     coupling: h[t].0 += alpha[l]*h[t].1 + nl(h[t].1)
//               h[t].1 += beta[l]*h[t].0 + nl(h[t].0)      (t = 0..T-1)
//   readout:   logits[v] = bias[v] + sum_{t,d} R[v,t,d] * h_final[t,d]
//
// The reversible block is a bijection on the hidden state for fixed
// embeddings. The `.cy` kernel implements the exact integer arithmetic as
// shift-add terms (weights quantized to Q8), with zero garbage bits.
//
// Subcommands:
//   train <corpus> <outdir>     train, quantize, emit kernels + artifacts
//   selvtest                    (internal) gradcheck used by train as well
//   --help

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::Instant;

const T: usize = 12;
const D: usize = 2;
const P: usize = D / 2;
const V: usize = 144;
const L: usize = 3;
const Q_BITS: i32 = 8;
const Q: i64 = 1 << Q_BITS; // 256
const NL_MASK: i64 = 1023;
const NL_SHIFT: u32 = 6;
const UNK: usize = V - 1;
const SEED: u64 = 0x5eed_2026_1228;

#[derive(Clone, Copy)]
struct Layout {
    emb: usize,
    pos: usize,
    wmix: usize,
    alpha: usize,
    beta: usize,
    readout: usize,
    bias: usize,
    bigram: usize,
    n: usize,
}

impl Layout {
    fn new() -> Layout {
        let emb = 0;
        let pos = emb + V * D;
        let wmix = pos + T * D;
        let alpha = wmix + L * D * D;
        let beta = alpha + L * P;
        let readout = beta + L * P;
        let bias = readout + V * T * D;
        let bigram = bias + V;
        let n = bigram + V * V;
        Layout { emb, pos, wmix, alpha, beta, readout, bias, bigram, n }
    }
    fn w(&self, l: usize, d: usize, e: usize) -> usize {
        self.wmix + (l * D + d) * D + e
    }
    fn r(&self, v: usize, t: usize, d: usize) -> usize {
        self.readout + (v * T + t) * D + d
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn f(&mut self) -> f64 {
        ((self.next() >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut child = Command::new("shasum")
        .args(["-a", "256"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn shasum");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(bytes).expect("write shasum");
    }
    let mut out = String::new();
    child.stdout.as_mut().unwrap().read_to_string(&mut out).expect("read shasum");
    let _ = child.wait();
    out.split_whitespace().next().unwrap_or("").to_string()
}

fn build_vocab(corpus: &[u8]) -> (Vec<u8>, [usize; 256]) {
    let mut counts = [0usize; 256];
    for &b in corpus {
        counts[b as usize] += 1;
    }
    let mut bytes: Vec<u8> = (0..256).filter(|&b| counts[b] > 0).map(|b| b as u8).collect();
    bytes.sort_by(|&a, &b| counts[b as usize].cmp(&counts[a as usize]).then(a.cmp(&b)));
    let take = bytes.len().min(V - 1);
    let vocab: Vec<u8> = bytes[..take].to_vec();
    let mut map = [UNK; 256];
    for (i, &b) in vocab.iter().enumerate() {
        map[b as usize] = i;
    }
    (vocab, map)
}

type Window = ([usize; T], usize);

fn make_windows(corpus: &[u8], map: &[usize; 256]) -> Vec<Window> {
    let toks: Vec<usize> = corpus.iter().map(|&b| map[b as usize]).collect();
    let mut w = Vec::new();
    for i in 0..toks.len().saturating_sub(T) {
        let mut inp = [0usize; T];
        for t in 0..T {
            inp[t] = toks[i + t];
        }
        w.push((inp, toks[i + T]));
    }
    w
}

fn init_params(lay: &Layout, seed: u64) -> Vec<f64> {
    let mut rng = Rng(seed);
    let mut p = vec![0.0f64; lay.n];
    for j in lay.emb..lay.pos {
        p[j] = 0.05 + 0.35 * rng.f();
    }
    for j in lay.pos..lay.wmix {
        p[j] = 0.01 + 0.10 * rng.f();
    }
    for j in lay.wmix..lay.alpha {
        p[j] = 0.05 + 0.25 * rng.f();
    }
    for j in lay.alpha..lay.beta {
        p[j] = 0.10 + 0.20 * rng.f();
    }
    for j in lay.beta..lay.readout {
        p[j] = 0.10 + 0.20 * rng.f();
    }
    for j in lay.readout..lay.bias {
        p[j] = (rng.f() - 0.5) * 0.20;
    }
    for j in lay.bias..lay.bigram {
        p[j] = 0.0;
    }
    for j in lay.bigram..lay.n {
        p[j] = (rng.f() - 0.5) * 0.30;
    }
    p
}

fn forward_float(
    p: &[f64],
    lay: &Layout,
    inp: &[usize; T],
) -> (Vec<[[f64; D]; T]>, Vec<[[f64; D]; T]>, Vec<f64>) {
    let mut h = [[0.0f64; D]; T];
    for t in 0..T {
        for d in 0..D {
            h[t][d] = p[lay.emb + inp[t] * D + d] + p[lay.pos + t * D + d];
        }
    }
    let mut hs: Vec<[[f64; D]; T]> = Vec::with_capacity(L + 1);
    hs.push(h);
    let mut mids: Vec<[[f64; D]; T]> = Vec::with_capacity(L);
    for l in 0..L {
        // causal in-place mixing: h[t] += Wmix[l] @ h[t-1] (h[t-1] already updated)
        for t in 1..T {
            let prev = h[t - 1];
            for d in 0..D {
                let mut s = 0.0;
                for e in 0..D {
                    s += p[lay.w(l, d, e)] * prev[e];
                }
                h[t][d] += s;
            }
        }
        mids.push(h);
        // additive coupling per token (nonlinearity not present in the f64 twin)
        for t in 0..T {
            for pair in 0..P {
                let d0 = 2 * pair;
                let d1 = d0 + 1;
                let a = h[t][d0];
                let b = h[t][d1];
                let a2 = a + p[lay.alpha + l * P + pair] * b;
                let b2 = b + p[lay.beta + l * P + pair] * a2;
                h[t][d0] = a2;
                h[t][d1] = b2;
            }
        }
        hs.push(h);
    }
    let prev_tok = inp[T - 1];
    let mut logits = vec![0.0f64; V];
    for v in 0..V {
        let mut s = p[lay.bias + v] + p[lay.bigram + prev_tok * V + v];
        for t in 0..T {
            for d in 0..D {
                s += p[lay.r(v, t, d)] * h[t][d];
            }
        }
        logits[v] = s;
    }
    (hs, mids, logits)
}

fn softmax_ce(logits: &[f64], target: usize) -> (Vec<f64>, f64) {
    let maxl = logits.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut pv = vec![0.0f64; V];
    let mut sum = 0.0;
    for v in 0..V {
        pv[v] = (logits[v] - maxl).exp();
        sum += pv[v];
    }
    for v in 0..V {
        pv[v] /= sum;
    }
    let loss = -(pv[target].max(1e-300)).ln();
    (pv, loss)
}

fn backward(
    p: &[f64],
    lay: &Layout,
    inp: &[usize; T],
    target: usize,
    hs: &[[[f64; D]; T]],
    mids: &[[[f64; D]; T]],
    grads: &mut [f64],
) -> f64 {
    let hlast = &hs[L];
    let prev_tok = inp[T - 1];
    let mut logits = vec![0.0f64; V];
    for v in 0..V {
        let mut s = p[lay.bias + v] + p[lay.bigram + prev_tok * V + v];
        for t in 0..T {
            for d in 0..D {
                s += p[lay.r(v, t, d)] * hlast[t][d];
            }
        }
        logits[v] = s;
    }
    let (pv, loss) = softmax_ce(&logits, target);
    let mut dh = [[0.0f64; D]; T];
    for v in 0..V {
        let dl = pv[v] - if v == target { 1.0 } else { 0.0 };
        grads[lay.bias + v] += dl;
        grads[lay.bigram + prev_tok * V + v] += dl;
        for t in 0..T {
            for d in 0..D {
                grads[lay.r(v, t, d)] += dl * hlast[t][d];
                dh[t][d] += dl * p[lay.r(v, t, d)];
            }
        }
    }
    for l in (0..L).rev() {
        let mut dy = [[0.0f64; D]; T];
        for t in 0..T {
            for pair in 0..P {
                let d0 = 2 * pair;
                let d1 = d0 + 1;
                let alpha = p[lay.alpha + l * P + pair];
                let beta = p[lay.beta + l * P + pair];
                let y0 = mids[l][t][d0];
                let y1 = mids[l][t][d1];
                let dz0 = dh[t][d0];
                let dz1 = dh[t][d1];
                let z0 = y0 + alpha * y1;
                grads[lay.beta + l * P + pair] += dz1 * z0;
                let dz0tot = dz0 + dz1 * beta;
                grads[lay.alpha + l * P + pair] += dz0tot * y1;
                dy[t][d0] = dz0tot;
                dy[t][d1] = dz1 + dz0tot * alpha;
            }
        }
        // causal backward: forward y[t] = x[t] + W y[t-1]
        for t in (1..T).rev() {
            let prev = mids[l][t - 1];
            for d in 0..D {
                let dytd = dy[t][d];
                for e in 0..D {
                    grads[lay.w(l, d, e)] += dytd * prev[e];
                }
            }
            for e in 0..D {
                let mut s = 0.0;
                for d in 0..D {
                    s += dy[t][d] * p[lay.w(l, d, e)];
                }
                dy[t - 1][e] += s;
            }
        }
        dh = dy;
    }
    for t in 0..T {
        for d in 0..D {
            let g = dh[t][d];
            grads[lay.emb + inp[t] * D + d] += g;
            grads[lay.pos + t * D + d] += g;
        }
    }
    loss
}

fn eval_float(p: &[f64], lay: &Layout, wins: &[Window]) -> (f64, f64) {
    let mut loss = 0.0;
    let mut correct = 0usize;
    for (inp, tgt) in wins {
        let (_, _, logits) = forward_float(p, lay, inp);
        let (pv, l) = softmax_ce(&logits, *tgt);
        loss += l;
        let mut best = 0usize;
        for v in 1..V {
            if logits[v] > logits[best] {
                best = v;
            }
        }
        if best == *tgt {
            correct += 1;
        }
        let _ = pv;
    }
    (loss / wins.len() as f64, correct as f64 / wins.len() as f64)
}

fn gradcheck(p: &[f64], lay: &Layout, win: &Window) -> f64 {
    let (inp, tgt) = win;
    let mut g = vec![0.0f64; lay.n];
    let (hs, mids, _) = forward_float(p, lay, inp);
    let _ = backward(p, lay, inp, *tgt, &hs, &mids, &mut g);
    let eps = 1e-5;
    let mut maxerr = 0.0f64;
    let probes = [
        lay.emb + inp[0] * D,
        lay.pos + 1,
        lay.w(0, 0, 1),
        lay.alpha,
        lay.beta + 1,
        lay.r(3, 2, 1),
        lay.bias + *tgt,
        lay.bias,
    ];
    for &j in &probes {
        let mut pp = p.to_vec();
        pp[j] += eps;
        let lp = {
            let (_, _, lg) = forward_float(&pp, lay, inp);
            softmax_ce(&lg, *tgt).1
        };
        let mut pm = p.to_vec();
        pm[j] -= eps;
        let lm = {
            let (_, _, lg) = forward_float(&pm, lay, inp);
            softmax_ce(&lg, *tgt).1
        };
        let fd = (lp - lm) / (2.0 * eps);
        let err = (fd - g[j]).abs();
        if err > maxerr {
            maxerr = err;
        }
    }
    maxerr
}

fn train_model(
    train: &[Window],
    test: &[Window],
    lay: &Layout,
    epochs: usize,
    lr: f64,
    batch: usize,
) -> (Vec<f64>, f64) {
    let seed = SEED;
    println!("seed 0x{:x} epochs {} lr {} batch {}", seed, epochs, lr, batch);
    let mut p = init_params(lay, seed);
    let mut rng = Rng(seed ^ 0x9e37_79b9_7f4a_7c15);
    let gc = gradcheck(&p, lay, &train[0]);
    println!("gradcheck max|abs err| = {:.6e}", gc);
    let mut m = vec![0.0f64; lay.n];
    let mut v = vec![0.0f64; lay.n];
    let mut step: u64 = 0;
    let mut idx: Vec<usize> = (0..train.len()).collect();
    for ep in 0..epochs {
        for i in (1..idx.len()).rev() {
            let j = (rng.next() as usize) % (i + 1);
            idx.swap(i, j);
        }
        let mut pos = 0usize;
        while pos < idx.len() {
            let end = (pos + batch).min(idx.len());
            let mut g = vec![0.0f64; lay.n];
            for &wi in &idx[pos..end] {
                let (inp, tgt) = &train[wi];
                let (hs, mids, _) = forward_float(&p, lay, inp);
                backward(&p, lay, inp, *tgt, &hs, &mids, &mut g);
            }
            let nb = (end - pos) as f64;
            for j in 0..lay.n {
                g[j] /= nb;
            }
            step += 1;
            let b1 = 0.9f64;
            let b2 = 0.999f64;
            let eps = 1e-8f64;
            let lr_t = lr * (0.5f64).powf((ep as f64) / (epochs.max(1) as f64));
            let bc1 = 1.0 - b1.powi(step as i32);
            let bc2 = 1.0 - b2.powi(step as i32);
            for j in 0..lay.n {
                m[j] = b1 * m[j] + (1.0 - b1) * g[j];
                v[j] = b2 * v[j] + (1.0 - b2) * g[j] * g[j];
                let mh = m[j] / bc1;
                let vh = v[j] / bc2;
                p[j] -= lr_t * mh / (vh.sqrt() + eps);
            }
            for j in 0..lay.readout {
                if p[j] < 1e-3 {
                    p[j] = 1e-3;
                }
            }
            pos = end;
        }
        let (te_ce, te_acc) = eval_float(&p, lay, test);
        if ep + 1 == epochs {
            let (tr_ce, tr_acc) = eval_float(&p, lay, train);
            println!(
                "epoch {:02}  train_ce {:.5} train_acc {:.4}  heldout_ce {:.5} heldout_acc {:.4}",
                ep + 1, tr_ce, tr_acc, te_ce, te_acc
            );
        } else {
            println!(
                "epoch {:02}  heldout_ce {:.5} heldout_acc {:.4}",
                ep + 1, te_ce, te_acc
            );
        }
    }
    (p, gc)
}

// ---------------- quantized exact-integer model ----------------

fn quantize(p: &[f64], lay: &Layout) -> Vec<i64> {
    let mut q = vec![0i64; lay.n];
    for j in 0..lay.readout {
        let v = (p[j] * Q as f64).round() as i64;
        q[j] = if v < 0 { 0 } else { v };
    }
    for j in lay.readout..lay.n {
        q[j] = (p[j] * Q as f64).round() as i64;
    }
    q
}

fn nl(x: i64) -> i64 {
    (x & NL_MASK) >> NL_SHIFT
}

fn mul_shift_pos(v: i64, w: i64) -> i64 {
    if w <= 0 || v == 0 {
        return 0;
    }
    let mut acc: i64 = 0;
    let mut ww = w as u64;
    let mut b: i32 = 0;
    while ww != 0 {
        if ww & 1 == 1 {
            if b < Q_BITS {
                acc = acc.wrapping_add(v >> ((Q_BITS - b) as u32));
            } else if b == Q_BITS {
                acc = acc.wrapping_add(v);
            } else {
                acc = acc.wrapping_add(v.wrapping_shl((b - Q_BITS) as u32));
            }
        }
        ww >>= 1;
        b += 1;
    }
    acc
}

fn exact_init(q: &[i64], lay: &Layout, inp: &[usize; T]) -> [[i64; D]; T] {
    let mut h = [[0i64; D]; T];
    for t in 0..T {
        for d in 0..D {
            h[t][d] = q[lay.emb + inp[t] * D + d] + q[lay.pos + t * D + d];
        }
    }
    h
}

fn layer_fwd(h: &mut [[i64; D]; T], q: &[i64], lay: &Layout, l: usize) {
    for t in 1..T {
        let prev = h[t - 1];
        for d in 0..D {
            let mut acc: i64 = 0;
            for e in 0..D {
                acc = acc.wrapping_add(mul_shift_pos(prev[e], q[lay.w(l, d, e)]));
            }
            h[t][d] = h[t][d].wrapping_add(acc);
        }
    }
    for t in 0..T {
        for pair in 0..P {
            let d0 = 2 * pair;
            let d1 = d0 + 1;
            let b = h[t][d1];
            let add1 = mul_shift_pos(b, q[lay.alpha + l * P + pair]).wrapping_add(nl(b));
            h[t][d0] = h[t][d0].wrapping_add(add1);
            let a = h[t][d0];
            let add2 = mul_shift_pos(a, q[lay.beta + l * P + pair]).wrapping_add(nl(a));
            h[t][d1] = h[t][d1].wrapping_add(add2);
        }
    }
}

fn layer_inv(h: &mut [[i64; D]; T], q: &[i64], lay: &Layout, l: usize) {
    for t in 0..T {
        for pair in 0..P {
            let d0 = 2 * pair;
            let d1 = d0 + 1;
            let a2 = h[t][d0];
            let b2 = h[t][d1];
            let sub2 = mul_shift_pos(a2, q[lay.beta + l * P + pair]).wrapping_add(nl(a2));
            let b = b2.wrapping_sub(sub2);
            let sub1 = mul_shift_pos(b, q[lay.alpha + l * P + pair]).wrapping_add(nl(b));
            let a = a2.wrapping_sub(sub1);
            h[t][d0] = a;
            h[t][d1] = b;
        }
    }
    for t in (1..T).rev() {
        let prev = h[t - 1];
        for d in 0..D {
            let mut acc: i64 = 0;
            for e in 0..D {
                acc = acc.wrapping_add(mul_shift_pos(prev[e], q[lay.w(l, d, e)]));
            }
            h[t][d] = h[t][d].wrapping_sub(acc);
        }
    }
}

fn exact_forward_layers(q: &[i64], lay: &Layout, inp: &[usize; T]) -> Vec<[[i64; D]; T]> {
    let mut h = exact_init(q, lay, inp);
    let mut layers = Vec::with_capacity(L + 1);
    layers.push(h);
    for l in 0..L {
        layer_fwd(&mut h, q, lay, l);
        layers.push(h);
    }
    layers
}

fn state_bytes(h: &[[i64; D]; T], buf: &mut Vec<u8>) {
    for t in 0..T {
        for d in 0..D {
            buf.extend_from_slice(&h[t][d].to_le_bytes());
        }
    }
}

fn exact_logits(q: &[i64], lay: &Layout, h: &[[i64; D]; T], prev_tok: usize) -> Vec<f64> {
    let mut logits = vec![0.0f64; V];
    let qf = Q as f64;
    for v in 0..V {
        let mut s = ((q[lay.bias + v] + q[lay.bigram + prev_tok * V + v]) as f64) / qf;
        for t in 0..T {
            for d in 0..D {
                s += (q[lay.r(v, t, d)] as f64) * (h[t][d] as f64) / (qf * qf);
            }
        }
        logits[v] = s;
    }
    logits
}

fn eval_exact(q: &[i64], lay: &Layout, wins: &[Window]) -> (f64, f64) {
    let mut loss = 0.0;
    let mut correct = 0usize;
    for (inp, tgt) in wins {
        let layers = exact_forward_layers(q, lay, inp);
        let h = layers[L];
        let logits = exact_logits(q, lay, &h, inp[T - 1]);
        let (_, l) = softmax_ce(&logits, *tgt);
        loss += l;
        let mut best = 0usize;
        for v in 1..V {
            if logits[v] > logits[best] {
                best = v;
            }
        }
        if best == *tgt {
            correct += 1;
        }
    }
    (loss / wins.len() as f64, correct as f64 / wins.len() as f64)
}

// ---------------- `.cy` emission ----------------

fn emit_weight_stmts(out: &mut String, lhs: &str, src: &str, w: i64) {
    let mut ww = w as u64;
    let mut b: i32 = 0;
    while ww != 0 {
        if ww & 1 == 1 {
            let shift = Q_BITS - b;
            if shift > 0 {
                out.push_str(&format!("    {} += shr({}, {});\n", lhs, src, shift));
            } else if shift == 0 {
                out.push_str(&format!("    {} += {};\n", lhs, src));
            } else {
                out.push_str(&format!("    {} += shl({}, {});\n", lhs, src, -shift));
            }
        }
        ww >>= 1;
        b += 1;
    }
}

fn fld(t: usize, d: usize) -> String {
    format!("h{}{}", t, d)
}

fn emit_block_cy(q: &[i64], lay: &Layout, init: &[[i64; D]; T]) -> String {
    let mut s = String::new();
    s.push_str("// revformer.cy — GENERATED by `revformer train` from data/corpus.txt.\n");
    s.push_str(&format!("// Exact-integer reversible transformer block (T={}, D={}, L={}, Q8).\n", T, D, L));
    s.push_str("// Every weight is emitted as shift-add terms; every statement is a\n");
    s.push_str("// Janus update (LHS not in RHS), so `uncall block` is the derived inverse.\n");
    s.push_str("// @budget garbage_bits 0\n// @budget landauer_joules 0\n\n");
    s.push_str("struct State { ");
    for t in 0..T {
        for d in 0..D {
            if t != 0 || d != 0 { s.push_str(", "); }
            s.push_str(&format!("{}: i64", fld(t, d)));
        }
    }
    s.push_str(" }\n\n");
    s.push_str("rev host fn block(st: State) -> State {\n");
    for t in 0..T {
        for d in 0..D {
            s.push_str(&format!("    var {} = st.{};\n", fld(t, d), fld(t, d)));
        }
    }
    let mut stmts = 0usize;
    for l in 0..L {
        for t in 1..T {
            for d in 0..D {
                for e in 0..D {
                    let mut chunk = String::new();
                    let lhs = fld(t, d);
                    let src = fld(t - 1, e);
                    emit_weight_stmts(&mut chunk, &lhs, &src, q[lay.w(l, d, e)]);
                    stmts += chunk.matches('\n').count();
                    s.push_str(&chunk);
                }
            }
        }
        for t in 0..T {
            for pair in 0..P {
                let d0 = 2 * pair;
                let d1 = d0 + 1;
                let lhs = fld(t, d0);
                let src = fld(t, d1);
                let mut chunk = String::new();
                emit_weight_stmts(&mut chunk, &lhs, &src, q[lay.alpha + l * P + pair]);
                chunk.push_str(&format!("    {} += shr(bitand({}, 1023), 6);\n", lhs, src));
                stmts += chunk.matches('\n').count();
                s.push_str(&chunk);
                let lhs = fld(t, d1);
                let src = fld(t, d0);
                let mut chunk = String::new();
                emit_weight_stmts(&mut chunk, &lhs, &src, q[lay.beta + l * P + pair]);
                chunk.push_str(&format!("    {} += shr(bitand({}, 1023), 6);\n", lhs, src));
                stmts += chunk.matches('\n').count();
                s.push_str(&chunk);
            }
        }
    }
    s.push_str("    return State { ");
    for t in 0..T {
        for d in 0..D {
            if t != 0 || d != 0 {
                s.push_str(", ");
            }
            s.push_str(&format!("{}: {}", fld(t, d), fld(t, d)));
        }
    }
    s.push_str(" };\n}\n\n");
    s.push_str(&format!("// statements: {}\n", stmts));
    s.push_str("host fn main() -> i64 {\n");
    s.push_str("    let s0 = State { ");
    for t in 0..T {
        for d in 0..D {
            if t != 0 || d != 0 {
                s.push_str(", ");
            }
            s.push_str(&format!("{}: {}", fld(t, d), init[t][d]));
        }
    }
    s.push_str(" };\n");
    s.push_str("    let f = block(s0);\n");
    s.push_str("    let r = uncall block(f);\n");
    s.push_str("    var ok = 1;\n    var d = 0;\n");
    for t in 0..T {
        for d in 0..D {
            s.push_str(&format!(
                "    if r.{} != s0.{} {{ ok = 0; d += 1; }}\n",
                fld(t, d),
                fld(t, d)
            ));
        }
    }
    s.push_str("    print(\"forward\"");
    for t in 0..T {
        for d in 0..D {
            s.push_str(&format!(", f.{}", fld(t, d)));
        }
    }
    s.push_str(");\n");
    s.push_str("    print(\"initial\"");
    for t in 0..T {
        for d in 0..D {
            s.push_str(&format!(", s0.{}", fld(t, d)));
        }
    }
    s.push_str(");\n");
    s.push_str("    print(\"recovered\"");
    for t in 0..T {
        for d in 0..D {
            s.push_str(&format!(", r.{}", fld(t, d)));
        }
    }
    s.push_str(");\n");
    s.push_str("    print(\"xor_diff_fields =\", d);\n");
    s.push_str("    print(\"roundtrip ok =\", ok);\n");
    s.push_str("    return ok;\n}\n");
    s
}

fn emit_core_cy(q: &[i64], lay: &Layout, sample: &[[i64; D]; T]) -> String {
    let alpha = q[lay.alpha];
    let beta = q[lay.beta];
    let mut s = String::new();
    s.push_str("// revformer_core.cy — the single-token coupling core of layer 0\n");
    s.push_str("// (alpha, beta baked from the trained model; reduced-size proof target).\n");
    s.push_str("// @budget garbage_bits 0\n// @budget landauer_joules 0\n// @xlate core\n\n");
    s.push_str("struct Core { a: i64, b: i64 }\n\n");
    s.push_str("rev host fn core(st: Core) -> Core {\n");
    s.push_str("    var a = st.a;\n    var b = st.b;\n");
    emit_weight_stmts(&mut s, "a", "b", alpha);
    s.push_str("    a += shr(bitand(b, 1023), 6);\n");
    emit_weight_stmts(&mut s, "b", "a", beta);
    s.push_str("    b += shr(bitand(a, 1023), 6);\n");
    s.push_str("    return Core { a: a, b: b };\n}\n\n");
    s.push_str("host fn main() -> i64 {\n");
    s.push_str(&format!("    let s0 = Core {{ a: {}, b: {} }};\n", sample[0][0], sample[0][1]));
    s.push_str("    let f = core(s0);\n");
    s.push_str("    let r = uncall core(f);\n");
    s.push_str("    var ok = 0;\n");
    s.push_str("    if r.a == s0.a && r.b == s0.b { ok = 1; }\n");
    s.push_str("    print(\"core forward\", f.a, f.b);\n");
    s.push_str("    print(\"core roundtrip ok =\", ok);\n");
    s.push_str("    return ok;\n}\n");
    s
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn fmt_state(h: &[[i64; D]; T]) -> String {
    let mut v = Vec::new();
    for t in 0..T {
        for d in 0..D {
            v.push(h[t][d].to_string());
        }
    }
    v.join(" ")
}

fn write_atomic(path: &str, data: &[u8]) -> Result<(), String> {
    let tmp = format!("{}.tmp.{}", path, std::process::id());
    fs::write(&tmp, data).map_err(|e| format!("write {}: {}", tmp, e))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("rename {}: {}", path, e)
    })
}

fn write_atomic_str(path: &str, s: &str) -> Result<(), String> {
    write_atomic(path, s.as_bytes())
}

fn die(msg: &str) -> ! {
    eprintln!("revformer: {}", msg);
    std::process::exit(2);
}

fn usage_exit(code: i32) -> ! {
    let msg = "revformer — exact-integer reversible transformer-style language model\n\
usage:\n\
  revformer train [--epochs N] [--lr F] [--batch N] [--stride K] <corpus> <outdir>\n\
  revformer eval [--split heldout|train] <corpus> <model_q.txt> <vocab.txt>\n\
  revformer generate <model_q.txt> <vocab.txt> <prompt> <n>\n\
  revformer ungenerate <model_q.txt> <final state i64s...>\n\
  revformer bench <corpus> <outdir> [--samples N]\n\
  revformer verify <corpus> <outdir>\n\
  revformer selftest\n\
  revformer --help";
    if code == 0 {
        println!("{}", msg);
    } else {
        eprintln!("{}", msg);
    }
    std::process::exit(code);
}

fn parse_args(args: &[String], allowed: &[&str]) -> (Vec<(String, String)>, Vec<String>) {
    let mut flags: Vec<(String, String)> = Vec::new();
    let mut pos: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        if a == "--help" || a == "-h" {
            usage_exit(0);
        }
        if let Some(rest) = a.strip_prefix("--") {
            let (k, v) = if let Some((k, v)) = rest.split_once('=') {
                (k.to_string(), v.to_string())
            } else {
                if i + 1 >= args.len() {
                    die(&format!("flag --{} needs a value", rest));
                }
                i += 1;
                (rest.to_string(), args[i].clone())
            };
            if !allowed.contains(&k.as_str()) {
                die(&format!("unknown flag --{}", k));
            }
            flags.push((k, v));
        } else {
            pos.push(a.clone());
        }
        i += 1;
    }
    (flags, pos)
}

fn flag_val<'a>(flags: &'a [(String, String)], name: &str) -> Option<&'a str> {
    flags.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

fn flag_usize(flags: &[(String, String)], name: &str, default: usize) -> usize {
    match flag_val(flags, name) {
        None => default,
        Some(v) => match v.parse::<usize>() {
            Ok(n) if n > 0 => n,
            _ => die(&format!("--{} must be a positive integer (got {})", name, v)),
        },
    }
}

fn flag_f64(flags: &[(String, String)], name: &str, default: f64) -> f64 {
    match flag_val(flags, name) {
        None => default,
        Some(v) => match v.parse::<f64>() {
            Ok(x) if x.is_finite() && x > 0.0 => x,
            _ => die(&format!("--{} must be a positive finite number (got {})", name, v)),
        },
    }
}

fn load_model(path: &str) -> (Vec<i64>, Layout) {
    let txt = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => die(&format!("cannot read model {}: {}", path, e)),
    };
    let mut lines = txt.lines();
    let head = lines.next().unwrap_or("");
    let expect = format!(
        "revformer-q-v1 T{} D{} V{} L{} Q_BITS{} NL_MASK{} NL_SHIFT{}",
        T, D, V, L, Q_BITS, NL_MASK, NL_SHIFT
    );
    if head != expect {
        die(&format!("bad model header in {} (expected '{}', got '{}')", path, expect, head));
    }
    let lay = Layout::new();
    let mut q = vec![0i64; lay.n];
    let mut seen = vec![false; lay.n];
    let mut count = 0usize;
    for ln in lines {
        if ln.trim().is_empty() {
            continue;
        }
        let p: Vec<&str> = ln.split_whitespace().collect();
        if p.len() != 3 || p[0] != "q" {
            die(&format!("malformed model line in {}: '{}'", path, ln));
        }
        let i: usize = match p[1].parse() {
            Ok(x) => x,
            Err(_) => die(&format!("bad model index in {}: '{}'", path, ln)),
        };
        let v: i64 = match p[2].parse() {
            Ok(x) => x,
            Err(_) => die(&format!("bad model value in {}: '{}'", path, ln)),
        };
        if i >= lay.n || seen[i] {
            die(&format!("model index out of range or duplicate in {}: {}", path, i));
        }
        q[i] = v;
        seen[i] = true;
        count += 1;
    }
    if count != lay.n {
        die(&format!("model {} has {} params, expected {}", path, count, lay.n));
    }
    (q, lay)
}

fn load_vocab(path: &str) -> (Vec<u8>, [usize; 256]) {
    let txt = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => die(&format!("cannot read vocab {}: {}", path, e)),
    };
    let mut vocab: Vec<u8> = Vec::new();
    let mut map = [UNK; 256];
    let mut expect_id = 0usize;
    for ln in txt.lines() {
        if ln.trim().is_empty() {
            continue;
        }
        let p: Vec<&str> = ln.split_whitespace().collect();
        if p.len() != 3 {
            die(&format!("malformed vocab line '{}'", ln));
        }
        let id: usize = match p[0].parse() {
            Ok(x) => x,
            Err(_) => die(&format!("bad vocab id '{}'", ln)),
        };
        if id != expect_id {
            die(&format!("vocab ids out of order at {}", id));
        }
        expect_id += 1;
        if p[1] == "<unk>" {
            if id != UNK {
                die("vocab <unk> is not at the expected UNK id");
            }
        } else {
            let b: u8 = match p[1].parse() {
                Ok(x) => x,
                Err(_) => die(&format!("bad vocab byte '{}'", ln)),
            };
            if id >= UNK || vocab.len() != id {
                die("vocab id/byte table is inconsistent");
            }
            vocab.push(b);
            map[b as usize] = id;
        }
    }
    if vocab.is_empty() || vocab.len() > UNK || expect_id != vocab.len() + 1 {
        die(&format!("vocab {} is incomplete ({} rows, {} bytes)", path, expect_id, vocab.len()));
    }
    (vocab, map)
}

fn json_field(text: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    for line in text.lines() {
        if let Some(pos) = line.find(&pat) {
            let rest = line[pos + pat.len()..].trim_start();
            let rest = rest.strip_prefix(':')?.trim_start();
            if let Some(r) = rest.strip_prefix('"') {
                return r.find('"').map(|e| r[..e].to_string());
            }
            let end = rest.find(|c| c == ',' || c == '}').unwrap_or(rest.len());
            return Some(rest[..end].trim().to_string());
        }
    }
    None
}

fn bigram_eval(train: &[Window], test: &[Window]) -> (f64, f64) {
    let mut cnt = vec![0f64; V * V];
    let mut row = vec![0f64; V];
    for (inp, tgt) in train {
        let prev = inp[T - 1];
        cnt[prev * V + *tgt] += 1.0;
        row[prev] += 1.0;
    }
    let mut ce = 0.0f64;
    let mut correct = 0usize;
    for (inp, tgt) in test {
        let prev = inp[T - 1];
        let pv = (cnt[prev * V + *tgt] + 1.0) / (row[prev] + V as f64);
        ce += -pv.ln();
        let mut best = 0usize;
        for v in 1..V {
            if cnt[prev * V + v] > cnt[prev * V + best] {
                best = v;
            }
        }
        if best == *tgt {
            correct += 1;
        }
    }
    (ce / test.len() as f64, correct as f64 / test.len() as f64)
}

fn exact_argmax(q: &[i64], lay: &Layout, h: &[[i64; D]; T], prev: usize) -> usize {
    let mut best_v = 0usize;
    let mut best_s: i128 = i128::MIN;
    for v in 0..V {
        let mut s = ((q[lay.bias + v] as i128) + (q[lay.bigram + prev * V + v] as i128))
            * (Q as i128);
        for t in 0..T {
            for d in 0..D {
                s += (q[lay.r(v, t, d)] as i128) * (h[t][d] as i128);
            }
        }
        if s > best_s {
            best_s = s;
            best_v = v;
        }
    }
    best_v
}

fn generate_bytes(
    q: &[i64],
    lay: &Layout,
    vocab: &[u8],
    map: &[usize; 256],
    prompt: &[u8],
    n: usize,
) -> Vec<u8> {
    let space = map[32];
    let mut win = [space; T];
    let plen = prompt.len().min(T);
    for j in 0..plen {
        let b = prompt[prompt.len() - plen + j];
        win[T - plen + j] = map[b as usize];
    }
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let layers = exact_forward_layers(q, lay, &win);
        let h = layers[L];
        let tok = exact_argmax(q, lay, &h, win[T - 1]);
        out.push(if tok < vocab.len() { vocab[tok] } else { b'?' });
        for t in 1..T {
            win[t - 1] = win[t];
        }
        win[T - 1] = tok;
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        usage_exit(if args.len() < 2 { 2 } else { 0 });
    }
    let cmd = args[1].as_str();
    if cmd == "selftest" {
        let lay = Layout::new();
        let p = init_params(&lay, SEED);
        let mut inp = [0usize; T];
        for t in 0..T {
            inp[t] = (t + 1) % (V - 1);
        }
        let err = gradcheck(&p, &lay, &(inp, 5));
        println!("gradcheck max abs err = {:.6e}", err);
        if err > 1e-4 {
            std::process::exit(1);
        }
        return;
    }
    if cmd == "eval" {
        let (flags, pos) = parse_args(&args[2..], &["split"]);
        if pos.len() != 3 {
            die("eval needs <corpus> <model_q.txt> <vocab.txt>");
        }
        let split_mode = flag_val(&flags, "split").unwrap_or("heldout");
        let corpus = match fs::read(&pos[0]) {
            Ok(c) if c.len() > T + 1 => c,
            Ok(_) => die("corpus too small"),
            Err(e) => die(&format!("cannot read corpus {}: {}", pos[0], e)),
        };
        let (q, lay) = load_model(&pos[1]);
        let (vocab, map) = load_vocab(&pos[2]);
        if vocab.len() > V - 1 {
            die("vocab larger than model V");
        }
        let windows = make_windows(&corpus, &map);
        let split = windows.len() * 85 / 100;
        let set = match split_mode {
            "train" => &windows[..split],
            "heldout" => &windows[split..],
            other => die(&format!("--split must be train or heldout (got {})", other)),
        };
        let (ce, acc) = eval_exact(&q, &lay, set);
        println!(
            "eval split={} examples={} exact_ce={:.6} exact_acc={:.6} ppl={:.6} params={}",
            split_mode, set.len(), ce, acc, ce.exp(), lay.n
        );
        return;
    }
    if cmd == "generate" {
        let (_flags, pos) = parse_args(&args[2..], &[]);
        if pos.len() != 4 {
            die("generate needs <model_q.txt> <vocab.txt> <prompt> <n>");
        }
        let n: usize = match pos[3].parse() {
            Ok(x) if x > 0 && x <= 4096 => x,
            _ => die("generate n must be 1..4096"),
        };
        let (q, lay) = load_model(&pos[0]);
        let (vocab, map) = load_vocab(&pos[1]);
        let out = generate_bytes(&q, &lay, &vocab, &map, pos[2].as_bytes(), n);
        let text = String::from_utf8_lossy(&out);
        println!("{}", text.replace('\n', "\\n"));
        return;
    }
    if cmd == "ungenerate" {
        let (_flags, pos) = parse_args(&args[2..], &[]);
        if pos.len() != 2 + T * D {
            die("ungenerate needs <model_q.txt> followed by T*D final-state integers");
        }
        let (q, lay) = load_model(&pos[0]);
        let mut vals = vec![0i64; T * D];
        for i in 0..T * D {
            vals[i] = match pos[1 + i].parse() {
                Ok(x) => x,
                Err(_) => die("ungenerate state value is not an i64"),
            };
        }
        let mut h = [[0i64; D]; T];
        for t in 0..T {
            for d in 0..D {
                h[t][d] = vals[t * D + d];
            }
        }
        for l in (0..L).rev() {
            layer_inv(&mut h, &q, &lay, l);
        }
        let mut emb = [0i64; D];
        for d in 0..D {
            emb[d] = h[T - 1][d].wrapping_sub(q[lay.pos + (T - 1) * D + d]);
        }
        let mut matches = 0usize;
        let mut found = -1i64;
        for v in 0..V {
            let mut ok = true;
            for d in 0..D {
                if q[lay.emb + v * D + d] != emb[d] {
                    ok = false;
                }
            }
            if ok {
                matches += 1;
                found = v as i64;
            }
        }
        let state = fmt_state(&h);
        println!("recovered {}", state);
        println!("recovered_last_token {} matches {}", found, matches);
        return;
    }
    if cmd == "bench" {
        let (flags, pos) = parse_args(&args[2..], &["samples"]);
        if pos.len() != 2 {
            die("bench needs <corpus> <outdir>");
        }
        let outdir = &pos[1];
        let corpus = match fs::read(&pos[0]) {
            Ok(c) if c.len() > T + 1 => c,
            Ok(_) => die("corpus too small"),
            Err(e) => die(&format!("cannot read corpus {}: {}", pos[0], e)),
        };
        let (q, lay) = load_model(&format!("{}/model_q.txt", outdir));
        let (vocab, map) = load_vocab(&format!("{}/vocab.txt", outdir));
        if vocab.len() > V - 1 {
            die("vocab larger than model V");
        }
        let windows = make_windows(&corpus, &map);
        let split = windows.len() * 85 / 100;
        let test = &windows[split..];
        let samples = flag_usize(&flags, "samples", 2000).min(test.len());
        let step = (test.len() / samples).max(1);
        let chosen: Vec<Window> = test.iter().step_by(step).take(samples).cloned().collect();
        let t = Instant::now();
        let mut sink: i64 = 0;
        for (inp, _) in &chosen {
            let layers = exact_forward_layers(&q, &lay, inp);
            sink = sink.wrapping_add(layers[L][0][0]);
        }
        let fwd_s = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let mut mismatches = 0usize;
        for (inp, _) in &chosen {
            let layers = exact_forward_layers(&q, &lay, inp);
            let init = layers[0];
            let mut r = layers[L];
            for l in (0..L).rev() {
                layer_inv(&mut r, &q, &lay, l);
            }
            if r != init {
                mismatches += 1;
            }
            sink = sink.wrapping_add(r[0][0]);
        }
        let fwd_inv_s = t.elapsed().as_secs_f64();
        let gates_file = format!("{}/revformer.net.json", outdir);
        let gates: u64 = fs::read_to_string(&gates_file)
            .ok()
            .and_then(|s| json_field(&s, "gates"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let per_example = L * T * D * 8;
        let baseline_total = per_example * test.len();
        let examples_per_s = chosen.len() as f64 / fwd_s.max(1e-9);
        let roundtrip_per_s = chosen.len() as f64 / fwd_inv_s.max(1e-9);
        let mut b = String::new();
        b.push_str("{\n");
        b.push_str("  \"schema_version\": \"revformer.bench/2\",\n");
        b.push_str(&format!("  \"params\": {},\n", lay.n));
        b.push_str(&format!("  \"layers\": {},\n  \"tokens\": {},\n  \"lanes\": {},\n", L, T, D));
        b.push_str(&format!("  \"samples\": {},\n", chosen.len()));
        b.push_str(&format!("  \"forward_seconds\": {:.6},\n  \"forward_roundtrip_seconds\": {:.6},\n", fwd_s, fwd_inv_s));
        b.push_str(&format!("  \"forward_examples_per_sec\": {:.3},\n  \"roundtrip_examples_per_sec\": {:.3},\n", examples_per_s, roundtrip_per_s));
        b.push_str(&format!("  \"mismatches\": {},\n", mismatches));
        b.push_str(&format!("  \"baseline_activation_bytes_per_example\": {},\n  \"baseline_activation_bytes_heldout_total\": {},\n  \"reversible_activation_bytes_total\": 0,\n", per_example, baseline_total));
        b.push_str(&format!("  \"kernel_gates\": {},\n", gates));
        b.push_str(&format!("  \"sink\": {}\n", sink.wrapping_abs() % 1000003));
        b.push_str("}\n");
        if let Err(e) = write_atomic_str(&format!("{}/bench.json", outdir), &b) {
            die(&e);
        }
        println!(
            "bench examples={} forward_seconds={:.4} roundtrip_seconds={:.4} forward_ex/s={:.1} roundtrip_ex/s={:.1} mismatches={} params={} baseline_bytes={}",
            chosen.len(), fwd_s, fwd_inv_s, examples_per_s, roundtrip_per_s, mismatches, lay.n, baseline_total
        );
        if mismatches != 0 {
            std::process::exit(1);
        }
        return;
    }
    if cmd == "verify" {
        let (_flags, pos) = parse_args(&args[2..], &[]);
        if pos.len() != 2 {
            die("verify needs <corpus> <outdir>");
        }
        let outdir = &pos[1];
        let corpus = match fs::read(&pos[0]) {
            Ok(c) if c.len() > T + 1 => c,
            Ok(_) => die("corpus too small"),
            Err(e) => die(&format!("cannot read corpus {}: {}", pos[0], e)),
        };
        let model_path = format!("{}/model_q.txt", outdir);
        let model_bytes = match fs::read(&model_path) {
            Ok(b) => b,
            Err(e) => die(&format!("cannot read {}: {}", model_path, e)),
        };
        let model_sha = sha256_hex(&model_bytes);
        if let Ok(m) = fs::read_to_string(format!("{}/metrics.json", outdir)) {
            match json_field(&m, "model_sha256") {
                Some(s) if s == model_sha => {}
                Some(s) => die(&format!("model sha {} != metrics {}", model_sha, s)),
                None => die("metrics.json has no model_sha256"),
            }
        }
        let (q, lay) = load_model(&model_path);
        for j in 0..lay.readout {
            if q[j] < 0 {
                die(&format!("hidden parameter {} is negative ({})", j, q[j]));
            }
        }
        let (vocab, map) = load_vocab(&format!("{}/vocab.txt", outdir));
        if vocab.len() > V - 1 {
            die("vocab larger than model V");
        }
        let windows = make_windows(&corpus, &map);
        let split = windows.len() * 85 / 100;
        let test = &windows[split..];
        let check = test.len().min(256);
        let mut mismatches = 0usize;
        for (inp, _) in test.iter().take(check) {
            let layers = exact_forward_layers(&q, &lay, inp);
            let init = layers[0];
            let mut r = layers[L];
            for l in (0..L).rev() {
                layer_inv(&mut r, &q, &lay, l);
            }
            if r != init {
                mismatches += 1;
            }
        }
        if mismatches != 0 {
            die(&format!("verify failed: {} roundtrip mismatches", mismatches));
        }
        println!(
            "verify OK model_sha256={} params={} windows_checked={} mismatches=0",
            model_sha, lay.n, check
        );
        return;
    }
    if cmd != "train" {
        die(&format!("unknown command '{}'", cmd));
    }
    let (flags, pos) = parse_args(&args[2..], &["epochs", "lr", "batch", "stride"]);
    if pos.len() != 2 {
        die("train needs <corpus> <outdir>");
    }
    let corpus_path = pos[0].clone();
    let outdir = pos[1].clone();
    let corpus_path = &corpus_path;
    let outdir = &outdir;
    let corpus = match fs::read(corpus_path) {
        Ok(c) if c.len() > T + 1 => c,
        Ok(_) => die(&format!("corpus too small: {}", corpus_path)),
        Err(e) => die(&format!("cannot read corpus {}: {}", corpus_path, e)),
    };
    let corpus_sha = sha256_hex(&corpus);
    let lay = Layout::new();
    let (vocab, map) = build_vocab(&corpus);
    let windows = make_windows(&corpus, &map);
    let split = windows.len() * 85 / 100;
    let train = &windows[..split];
    let test = &windows[split..];
    let epochs = flag_usize(&flags, "epochs", 3);
    let lr = flag_f64(&flags, "lr", 0.02);
    let batch = flag_usize(&flags, "batch", 64);
    let stride = flag_usize(&flags, "stride", 1);
    let train_fit: Vec<Window> = train.iter().step_by(stride).cloned().collect();
    if train_fit.is_empty() || test.is_empty() {
        die("corpus produced no train/heldout windows");
    }
    println!("corpus {} bytes {} sha256 {}", corpus_path, corpus.len(), corpus_sha);
    println!(
        "vocab {} (unk id {}) params {} windows {} train {} (optimizer {}) heldout {}",
        vocab.len(), UNK, lay.n, windows.len(), train.len(), train_fit.len(), test.len()
    );

    let t0 = Instant::now();
    let (p, gc_err) = train_model(&train_fit, test, &lay, epochs, lr, batch);
    let train_secs = t0.elapsed().as_secs_f64();
    let (f_tr_ce, f_tr_acc) = eval_float(&p, &lay, train);
    let (f_te_ce, f_te_acc) = eval_float(&p, &lay, test);

    // unigram baseline (Laplace +1 over V)
    let mut cnt = vec![0f64; V];
    for (_, tgt) in train {
        cnt[*tgt] += 1.0;
    }
    let tot: f64 = cnt.iter().sum();
    let mut uni_ce = 0.0;
    let mut uni_acc = 0usize;
    let mut uni_best = 0usize;
    for v in 1..V {
        if cnt[v] > cnt[uni_best] {
            uni_best = v;
        }
    }
    for (_, tgt) in test {
        let pv = (cnt[*tgt] + 1.0) / (tot + V as f64);
        uni_ce += -pv.ln();
        if *tgt == uni_best {
            uni_acc += 1;
        }
    }
    uni_ce /= test.len() as f64;
    let uni_accf = uni_acc as f64 / test.len() as f64;
    let (bi_ce, bi_acc) = bigram_eval(train, test);

    let q = quantize(&p, &lay);
    let (e_tr_ce, e_tr_acc) = eval_exact(&q, &lay, train);
    let te_t = Instant::now();
    let (e_te_ce, e_te_acc) = eval_exact(&q, &lay, test);
    let eval_secs = te_t.elapsed().as_secs_f64();
    let params = lay.n;
    let mut nonzero_w = 0usize;
    let mut set_bits = 0usize;
    for l in 0..L {
        for d in 0..D {
            for e in 0..D {
                let w = q[lay.w(l, d, e)];
                if w > 0 {
                    nonzero_w += 1;
                    set_bits += (w as u64).count_ones() as usize;
                }
            }
        }
    }
    let mut set_bits_c = 0usize;
    for l in 0..L {
        for pair in 0..P {
            for j in [lay.alpha + l * P + pair, lay.beta + l * P + pair] {
                set_bits_c += (q[j] as u64).count_ones() as usize;
            }
        }
    }

    for d in &["proofs", "logs", "certs"] {
        let _ = fs::create_dir_all(format!("{}/{}", outdir, d));
    }
    let model_text = {
        let mut out = String::new();
        out.push_str(&format!(
            "revformer-q-v1 T{} D{} V{} L{} Q_BITS{} NL_MASK{} NL_SHIFT{}\n",
            T, D, V, L, Q_BITS, NL_MASK, NL_SHIFT
        ));
        for (i, v) in q.iter().enumerate() {
            out.push_str(&format!("q {} {}\n", i, v));
        }
        out
    };
    if let Err(e) = write_atomic_str(&format!("{}/model_q.txt", outdir), &model_text) {
        die(&e);
    }
    let model_sha = sha256_hex(model_text.as_bytes());
    let vocab_text = {
        let mut out = String::new();
        let mut counts = [0usize; 256];
        for &b in &corpus {
            counts[b as usize] += 1;
        }
        for (i, &b) in vocab.iter().enumerate() {
            out.push_str(&format!("{} {} {}\n", i, b, counts[b as usize]));
        }
        out.push_str(&format!("{} <unk> 0\n", UNK));
        out
    };
    if let Err(e) = write_atomic_str(&format!("{}/vocab.txt", outdir), &vocab_text) {
        die(&e);
    }

    // Pick a held-out example whose last-token embedding row is unique.
    let mut ex_idx = split;
    for (k, (inp, _)) in test.iter().enumerate().take(1000) {
        let last_t = T - 1;
        let mut emb = [0i64; D];
        for d in 0..D {
            emb[d] = q[lay.emb + inp[last_t] * D + d];
        }
        let mut matches = 0usize;
        for v in 0..V {
            let mut ok = true;
            for d in 0..D {
                if q[lay.emb + v * D + d] != emb[d] {
                    ok = false;
                }
            }
            if ok {
                matches += 1;
            }
        }
        if matches == 1 {
            ex_idx = split + k;
            break;
        }
    }
    let (ex_inp, ex_tgt) = windows[ex_idx];
    let ex_init = exact_init(&q, &lay, &ex_inp);
    let ex_layers = exact_forward_layers(&q, &lay, &ex_inp);
    let ex_final = ex_layers[L];
    let cy_block = emit_block_cy(&q, &lay, &ex_init);
    if let Err(e) = write_atomic_str("src/revformer.cy", &cy_block) {
        die(&e);
    }
    let cy_core = emit_core_cy(&q, &lay, &ex_init);
    if let Err(e) = write_atomic_str("src/revformer_core.cy", &cy_core) {
        die(&e);
    }
    {
        let mut out = String::new();
        out.push_str(&format!("initial {}\n", fmt_state(&ex_init)));
        out.push_str(&format!("forward {}\n", fmt_state(&ex_final)));
        out.push_str(&format!(
            "heldout_input {}\n",
            ex_inp.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")
        ));
        out.push_str(&format!("heldout_target {}\n", ex_tgt));
        if let Err(e) = write_atomic_str(&format!("{}/expected_forward.txt", outdir), &out) {
            die(&e);
        }
    }

    // Zero-stored-activation backward measurement across all held-out windows.
    let mut fwd_act_buf: Vec<u8> = Vec::new();
    let mut rec_act_buf: Vec<u8> = Vec::new();
    let mut init_buf: Vec<u8> = Vec::new();
    let mut rec_init_buf: Vec<u8> = Vec::new();
    let mut act_mismatches = 0usize;
    let mut init_mismatches = 0usize;
    let mut tamper_detected = 0usize;
    let mut tamper_equal = 0usize;
    let n_examples = test.len();
    let base_bytes_per_example = L * T * D * 8;
    let rev_bytes_per_example = 0usize;
    for (inp, _) in test {
        let layers = exact_forward_layers(&q, &lay, inp);
        let init = layers[0];
        let baseline = layers.clone();
        for l in 0..L {
            state_bytes(&baseline[l], &mut fwd_act_buf);
        }
        let mut r = baseline[L];
        let mut rec = vec![r];
        for l in (0..L).rev() {
            layer_inv(&mut r, &q, &lay, l);
            rec.push(r);
        }
        for l in 0..L {
            state_bytes(&rec[L - l], &mut rec_act_buf);
        }
        for l in 0..=L {
            if rec[L - l] != baseline[l] {
                act_mismatches += 1;
            }
        }
        state_bytes(&init, &mut init_buf);
        state_bytes(&rec[L], &mut rec_init_buf);
        if rec[L] != init {
            init_mismatches += 1;
        }
    }
    {
        let (inp, _) = test[0];
        let layers = exact_forward_layers(&q, &lay, &inp);
        let init = layers[0];
        let mut bad = layers[L];
        bad[T - 1][0] ^= 1;
        for l in (0..L).rev() {
            layer_inv(&mut bad, &q, &lay, l);
        }
        if bad == init {
            tamper_equal += 1;
        } else {
            tamper_detected += 1;
        }
    }
    let fwd_act_sha = sha256_hex(&fwd_act_buf);
    let rec_act_sha = sha256_hex(&rec_act_buf);
    let init_sha = sha256_hex(&init_buf);
    let rec_init_sha = sha256_hex(&rec_init_buf);
    let total_baseline_bytes = base_bytes_per_example * n_examples;
    let total_rev_bytes = rev_bytes_per_example * n_examples;
    let mut rev_json = String::new();
    rev_json.push_str("{\n");
    rev_json.push_str("  \"schema_version\": \"revformer.reversible/2\",\n");
    rev_json.push_str(&format!("  \"examples\": {},\n", n_examples));
    rev_json.push_str(&format!("  \"layers\": {},\n", L));
    rev_json.push_str(&format!("  \"state_lanes\": {},\n", T * D));
    rev_json.push_str(&format!("  \"baseline_activation_bytes_per_example\": {},\n", base_bytes_per_example));
    rev_json.push_str(&format!("  \"working_state_bytes_per_example\": {},\n", T * D * 8));
    rev_json.push_str(&format!("  \"reversible_activation_bytes_per_example\": {},\n", rev_bytes_per_example));
    rev_json.push_str(&format!("  \"baseline_activation_bytes_total\": {},\n", total_baseline_bytes));
    rev_json.push_str(&format!("  \"reversible_activation_bytes_total\": {},\n", total_rev_bytes));
    rev_json.push_str(&format!("  \"activation_mismatches\": {},\n", act_mismatches));
    rev_json.push_str(&format!("  \"init_mismatches\": {},\n", init_mismatches));
    rev_json.push_str(&format!("  \"forward_activation_sha256\": \"{}\",\n", fwd_act_sha));
    rev_json.push_str(&format!("  \"recomputed_activation_sha256\": \"{}\",\n", rec_act_sha));
    rev_json.push_str(&format!("  \"forward_init_sha256\": \"{}\",\n", init_sha));
    rev_json.push_str(&format!("  \"recovered_init_sha256\": \"{}\",\n", rec_init_sha));
    rev_json.push_str(&format!("  \"tamper_detected\": {},\n", tamper_detected));
    rev_json.push_str(&format!("  \"tamper_equal\": {}\n", tamper_equal));
    rev_json.push_str("}\n");
    if let Err(e) = write_atomic_str(&format!("{}/reversible.json", outdir), &rev_json) {
        die(&e);
    }

    // Un-generate the last token from the final hidden state.
    let rec_init = {
        let mut r = ex_final;
        for l in (0..L).rev() {
            layer_inv(&mut r, &q, &lay, l);
        }
        r
    };
    let last_t = T - 1;
    let mut recovered_emb = [0i64; D];
    for d in 0..D {
        recovered_emb[d] = rec_init[last_t][d].wrapping_sub(q[lay.pos + last_t * D + d]);
    }
    let mut found_token: i32 = -1;
    let mut token_matches = 0usize;
    for v in 0..V {
        let mut ok = true;
        for d in 0..D {
            if q[lay.emb + v * D + d] != recovered_emb[d] {
                ok = false;
            }
        }
        if ok {
            found_token = v as i32;
            token_matches += 1;
        }
    }
    let orig_last = ex_inp[last_t] as i32;
    {
        let mut ib = Vec::new();
        state_bytes(&ex_init, &mut ib);
        let mut rb = Vec::new();
        state_bytes(&rec_init, &mut rb);
        let text = format!(
            "{{\n  \"schema_version\": \"revformer.ungenerate/2\",\n  \"heldout_window_index\": {},\n  \"input_tokens\": \"{}\",\n  \"target_token\": {},\n  \"final_state\": \"{}\",\n  \"recovered_initial_matches\": {},\n  \"recovered_last_embedding\": \"{}\",\n  \"recovered_last_embedding_matches\": {},\n  \"recovered_last_token\": {},\n  \"original_last_token\": {},\n  \"last_token_exact\": {},\n  \"init_sha256\": \"{}\",\n  \"recovered_sha256\": \"{}\"\n}}\n",
            ex_idx,
            ex_inp.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" "),
            ex_tgt,
            fmt_state(&ex_final),
            if rec_init == ex_init { 1 } else { 0 },
            recovered_emb.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" "),
            token_matches,
            found_token,
            orig_last,
            if found_token == orig_last && token_matches == 1 { 1 } else { 0 },
            sha256_hex(&ib),
            sha256_hex(&rb)
        );
        if let Err(e) = write_atomic_str(&format!("{}/ungenerate.json", outdir), &text) {
            die(&e);
        }
    }

    // Deterministic greedy generation sample.
    let prompt_bytes: Vec<u8> = ex_inp
        .iter()
        .map(|&t| if t < vocab.len() { vocab[t] } else { b' ' })
        .collect();
    let gen_n = 64usize;
    let gt = Instant::now();
    let gen_bytes = generate_bytes(&q, &lay, &vocab, &map, &prompt_bytes, gen_n);
    let gen_secs = gt.elapsed().as_secs_f64();
    let gen_text = String::from_utf8_lossy(&gen_bytes).to_string();
    if let Err(e) = write_atomic(
        &format!("{}/generated.txt", outdir),
        &gen_bytes,
    ) {
        die(&e);
    }

    let mut m = String::new();
    m.push_str("{\n");
    m.push_str("  \"schema_version\": \"revformer.receipts/2\",\n");
    m.push_str(&format!("  \"corpus\": \"{}\",\n", json_escape(corpus_path)));
    m.push_str(&format!("  \"corpus_sha256\": \"{}\",\n", corpus_sha));
    m.push_str(&format!("  \"corpus_bytes\": {},\n", corpus.len()));
    m.push_str(&format!("  \"vocab_size\": {},\n", vocab.len()));
    m.push_str(&format!("  \"unk_id\": {},\n", UNK));
    m.push_str(&format!("  \"T\": {},\n  \"D\": {},\n  \"P\": {},\n  \"L\": {},\n  \"V\": {},\n", T, D, P, L, V));
    m.push_str(&format!("  \"Q_BITS\": {},\n  \"Q\": {},\n  \"NL_MASK\": {},\n  \"NL_SHIFT\": {},\n", Q_BITS, Q, NL_MASK, NL_SHIFT));
    m.push_str(&format!("  \"seed\": \"0x{:x}\",\n", SEED));
    m.push_str(&format!("  \"epochs\": {},\n  \"lr\": {},\n  \"batch\": {},\n  \"stride\": {},\n", epochs, lr, batch, stride));
    m.push_str(&format!("  \"params\": {},\n", params));
    m.push_str(&format!("  \"windows_total\": {},\n  \"windows_train\": {},\n  \"windows_train_optimizer\": {},\n  \"windows_heldout\": {},\n", windows.len(), train.len(), train_fit.len(), test.len()));
    m.push_str(&format!("  \"gradcheck_max_abs_err\": {:.6e},\n", gc_err));
    m.push_str(&format!("  \"float_train_ce\": {:.6},\n  \"float_train_acc\": {:.6},\n  \"float_heldout_ce\": {:.6},\n  \"float_heldout_acc\": {:.6},\n", f_tr_ce, f_tr_acc, f_te_ce, f_te_acc));
    m.push_str(&format!("  \"exact_train_ce\": {:.6},\n  \"exact_train_acc\": {:.6},\n  \"exact_heldout_ce\": {:.6},\n  \"exact_heldout_acc\": {:.6},\n", e_tr_ce, e_tr_acc, e_te_ce, e_te_acc));
    m.push_str(&format!("  \"unigram_heldout_ce\": {:.6},\n  \"unigram_heldout_acc\": {:.6},\n", uni_ce, uni_accf));
    m.push_str(&format!("  \"bigram_heldout_ce\": {:.6},\n  \"bigram_heldout_acc\": {:.6},\n", bi_ce, bi_acc));
    m.push_str(&format!("  \"exact_heldout_ppl\": {:.6},\n  \"float_heldout_ppl\": {:.6},\n", e_te_ce.exp(), f_te_ce.exp()));
    m.push_str(&format!("  \"nonzero_wmix_weights\": {},\n  \"wmix_set_bits\": {},\n  \"coupling_set_bits\": {},\n", nonzero_w, set_bits, set_bits_c));
    m.push_str(&format!("  \"model_sha256\": \"{}\",\n", model_sha));
    m.push_str(&format!("  \"train_seconds\": {:.6},\n  \"train_windows_per_sec\": {:.3},\n", train_secs, train_fit.len() as f64 / train_secs.max(1e-9)));
    m.push_str(&format!("  \"eval_heldout_seconds\": {:.6},\n  \"eval_heldout_windows_per_sec\": {:.3},\n", eval_secs, test.len() as f64 / eval_secs.max(1e-9)));
    m.push_str(&format!("  \"reversible_examples\": {},\n  \"baseline_activation_bytes_total\": {},\n  \"reversible_activation_bytes_total\": {},\n", n_examples, total_baseline_bytes, total_rev_bytes));
    m.push_str(&format!("  \"generation_tokens\": {},\n  \"generation_seconds\": {:.6},\n  \"generation_tokens_per_sec\": {:.3},\n", gen_n, gen_secs, gen_n as f64 / gen_secs.max(1e-9)));
    m.push_str(&format!("  \"ungenerate_last_token_exact\": {}\n", if found_token == orig_last && token_matches == 1 { 1 } else { 0 }));
    m.push_str("}\n");
    if let Err(e) = write_atomic_str(&format!("{}/metrics.json", outdir), &m) {
        die(&e);
    }

    println!("float:  train_ce {:.4} acc {:.4} | heldout_ce {:.4} acc {:.4} ppl {:.2}", f_tr_ce, f_tr_acc, f_te_ce, f_te_acc, f_te_ce.exp());
    println!("exact:  train_ce {:.4} acc {:.4} | heldout_ce {:.4} acc {:.4} ppl {:.2}", e_tr_ce, e_tr_acc, e_te_ce, e_te_acc, e_te_ce.exp());
    println!("unigram heldout_ce {:.4} acc {:.4}", uni_ce, uni_accf);
    println!("bigram heldout_ce {:.4} acc {:.4}", bi_ce, bi_acc);
    println!("reversible: examples {} activation_bytes_baseline {} activation_bytes_rev {} act_mismatches {} init_mismatches {} tamper_detected {}", n_examples, total_baseline_bytes, total_rev_bytes, act_mismatches, init_mismatches, tamper_detected);
    println!("activation sha256 forward {} recomputed {}", fwd_act_sha, rec_act_sha);
    println!("ungenerate last token recovered {} original {} exact {}", found_token, orig_last, if found_token == orig_last && token_matches == 1 { 1 } else { 0 });
    println!("generated sample: {}", gen_text.replace('\n', "\\n"));
    println!("train wall {:.3}s", train_secs);
    println!("wrote {}/metrics.json {}/model_q.txt src/revformer.cy src/revformer_core.cy", outdir, outdir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_has_expected_parameter_count() {
        let lay = Layout::new();
        let expect = V * D + T * D + L * D * D + L * P + L * P + V * T * D + V + V * V;
        assert_eq!(lay.n, expect);
        assert!(lay.n >= 10 * 372, "scaled model should be >=10x old parameter count");
        assert_eq!(lay.w(0, 0, 0), lay.wmix);
        assert_eq!(lay.r(0, 0, 0), lay.readout);
    }

    #[test]
    fn exact_layer_roundtrip_is_bit_exact() {
        let lay = Layout::new();
        let mut rng = Rng(0x1234_5678_9abc_def0);
        let mut q = vec![0i64; lay.n];
        for j in 0..lay.readout {
            q[j] = (rng.next() % 64) as i64;
        }
        for j in lay.readout..lay.n {
            q[j] = ((rng.next() % 129) as i64) - 64;
        }
        for trial in 0..32u64 {
            let mut h = [[0i64; D]; T];
            for t in 0..T {
                for d in 0..D {
                    h[t][d] = ((rng.next() % 2048) as i64) - 1024 + trial as i64;
                }
            }
            let orig = h;
            for l in 0..L {
                layer_fwd(&mut h, &q, &lay, l);
            }
            for l in (0..L).rev() {
                layer_inv(&mut h, &q, &lay, l);
            }
            assert_eq!(h, orig, "roundtrip failed on trial {}", trial);
        }
    }

    #[test]
    fn gradient_check_passes() {
        let lay = Layout::new();
        let p = init_params(&lay, SEED);
        let mut inp = [0usize; T];
        for t in 0..T {
            inp[t] = (t * 7 + 3) % (V - 1);
        }
        let err = gradcheck(&p, &lay, &(inp, 5));
        assert!(err < 1e-4, "gradcheck error {}", err);
    }

    #[test]
    fn quantize_keeps_hidden_weights_nonnegative_and_signed_readout() {
        let lay = Layout::new();
        let mut p = vec![0.0f64; lay.n];
        for j in 0..lay.n {
            p[j] = -0.1 + 0.001 * (j % 300) as f64;
        }
        let q = quantize(&p, &lay);
        for j in 0..lay.readout {
            assert!(q[j] >= 0, "hidden weight {} negative", j);
        }
        assert!(q[lay.readout..lay.n].iter().any(|&v| v < 0));
    }

    #[test]
    fn bigram_baseline_is_finite() {
        let lay = Layout::new();
        let _ = lay;
        let train = vec![([0usize; T], 1usize), ([1usize; T], 2usize)];
        let test = vec![([0usize; T], 1usize), ([2usize; T], 2usize)];
        let (ce, acc) = bigram_eval(&train, &test);
        assert!(ce.is_finite() && ce > 0.0);
        assert!(acc >= 0.0 && acc <= 1.0);
    }
}
