// revexchange — reference limit-order book, matching engine, `.cy` emitter and
// production CLI for the reversible clearing exchange (v2).
//
// Pure Rust (std only). No Python, no external crates, no floating point in the
// clearing math. Every clearing kernel is a `.cy` `rev host fn`; the generated
// mains run the day forward and `uncall` the compiler-derived inverse backward.
//
// Subcommands (run with --help for usage):
//   gen        generate `.cy` sources + receipts/expected/tape artifacts
//   verify     recompute and check every generated source and artifact
//   replay     replay the certified tape and check invariants
//   stress     reverse stress scenarios (first breach + exact prefix states)
//   recover    after-hack recovery scenarios (attack, rewind, exact pre-state)
//   report     print the verified report from artifacts/receipts.json
//   bench      measure replay/rewind throughput, write artifacts/bench.json
//   check-tape check a tape file against conservation + slot invariants
//   fuzz       randomized roundtrip + invariants property run
//   stats      per-trader equity telemetry (diagnostic)
//
// Scale: SLOTS=6 levels per side (12 resting slots), TRADERS=8 accounts,
// SESSIONS=5 real SPY sessions, EVENTS=10,000 order events plus one close
// event per session. State Market = 52 i64 fields. The kernel family is
// 12 slot-adjust kernels + 36 crossing-fill kernels + 1 settle kernel = 49
// reversible kernels.

#![allow(dead_code, unused_assignments)]

use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

const SLOTS: usize = 6;
const TRADERS: usize = 8;
const SESSIONS: usize = 5;
const EVENTS: usize = 10_000;
const PER_SESSION: usize = EVENTS / SESSIONS;
const NFIELDS: usize = 6 * SLOTS + 2 * TRADERS; // 52
const NARGS: usize = 2 * TRADERS; // 16
const FILL_KIND0: i64 = (2 * SLOTS) as i64;
const SETTLE_KIND: i64 = FILL_KIND0 + (SLOTS * SLOTS) as i64;
const NKERNELS: usize = 2 * SLOTS + SLOTS * SLOTS + 1;
const SPY_SHA256: &str =
    "63354d3ef98612377f855dc6daf4e008d5697763d76dca92db0745893291bf0a";
const LONG_ONLY_TRADER: usize = 3;
const TAIL_OPS: usize = 32;
const SCHEMA_RECEIPTS: &str = "revexchange.receipts/2";
const SCHEMA_BENCH: &str = "revexchange.bench/1";

// Opening endowments: $20M cash and 2,000 shares per trader.
const CASH0: [i64; TRADERS] = [2_000_000_000; TRADERS];
const SHARES0: [i64; TRADERS] = [2_000; TRADERS];

#[derive(Clone, Copy)]
struct StressScenario {
    id: usize,
    trader: usize,
    threshold_cents: i64,
    label: &'static str,
}

// Thresholds are policy scenario constants chosen for this five-session tape.
// They are not claims about real SPY margin rules.
fn stress_scenarios() -> Vec<StressScenario> {
    vec![
        StressScenario { id: 1, trader: 3, threshold_cents: 2_132_000_000, label: "long-only holder maintenance" },
        StressScenario { id: 2, trader: 5, threshold_cents: 2_140_000_000, label: "market-maker intraday drawdown" },
        StressScenario { id: 3, trader: 7, threshold_cents: 2_139_500_000, label: "short-horizon clearing stress" },
    ]
}

// Field layout:
//   bid slots: 3*i = price, 3*i+1 = qty, 3*i+2 = owner (i in 0..SLOTS)
//   ask slots: 3*SLOTS+3*j = price, +1 qty, +2 owner (j in 0..SLOTS)
//   cash:      6*SLOTS + i (i in 0..TRADERS)
//   shares:    6*SLOTS + TRADERS + i
fn f_bp(i: usize) -> usize { 3 * i }
fn f_bq(i: usize) -> usize { 3 * i + 1 }
fn f_bo(i: usize) -> usize { 3 * i + 2 }
fn f_ap(j: usize) -> usize { 3 * SLOTS + 3 * j }
fn f_aq(j: usize) -> usize { 3 * SLOTS + 3 * j + 1 }
fn f_ao(j: usize) -> usize { 3 * SLOTS + 3 * j + 2 }
fn f_cash(i: usize) -> usize { 6 * SLOTS + i }
fn f_shares(i: usize) -> usize { 6 * SLOTS + TRADERS + i }

fn field_names() -> Vec<String> {
    let mut v = Vec::with_capacity(NFIELDS);
    for i in 0..SLOTS {
        v.push(format!("b{}p", i));
        v.push(format!("b{}q", i));
        v.push(format!("b{}o", i));
    }
    for j in 0..SLOTS {
        v.push(format!("a{}p", j));
        v.push(format!("a{}q", j));
        v.push(format!("a{}o", j));
    }
    for i in 0..TRADERS {
        v.push(format!("c{}", i));
    }
    for i in 0..TRADERS {
        v.push(format!("s{}", i));
    }
    debug_assert_eq!(v.len(), NFIELDS);
    v
}

type Market = [i64; NFIELDS];

#[derive(Clone)]
struct Op {
    kind: i64,
    args: [i64; NARGS],
}

#[derive(Clone)]
struct Event {
    start_op: usize,
    end_op: usize,
    kind: &'static str,
    fills: usize,
    mark: i64,
    trade_id: usize,
    session_idx: usize,
}

#[derive(Clone)]
struct Session {
    ts: i64,
    date: String,
    open_c: i64,
    high_c: i64,
    low_c: i64,
    close_c: i64,
    volume: i64,
    range_c: i64,
}

fn kind_adj(side: usize, slot: usize) -> i64 {
    if side == 0 { slot as i64 } else { (SLOTS + slot) as i64 }
}

fn adj_name(kind: i64) -> String {
    if kind < SLOTS as i64 {
        format!("adj_b{}", kind)
    } else {
        format!("adj_a{}", kind - SLOTS as i64)
    }
}

fn fill_kind(bi: usize, aj: usize) -> i64 {
    FILL_KIND0 + (bi * SLOTS + aj) as i64
}

fn fill_name(kind: i64) -> String {
    let x = (kind - FILL_KIND0) as usize;
    format!("fill_{}_{}", x / SLOTS, x % SLOTS)
}

fn op_name(kind: i64) -> String {
    if kind < FILL_KIND0 {
        adj_name(kind)
    } else if kind < SETTLE_KIND {
        fill_name(kind)
    } else {
        "settle".to_string()
    }
}

fn opening_market() -> Market {
    let mut m = [0i64; NFIELDS];
    for i in 0..TRADERS {
        m[f_cash(i)] = CASH0[i];
        m[f_shares(i)] = SHARES0[i];
    }
    m
}

fn total_cash(m: &Market) -> i64 {
    let mut c = 0i64;
    for i in 0..TRADERS { c += m[f_cash(i)]; }
    c
}

fn total_shares(m: &Market) -> i64 {
    let mut s = 0i64;
    for i in 0..TRADERS { s += m[f_shares(i)]; }
    s
}

fn market_literal(m: &Market) -> String {
    let names = field_names();
    let mut s = String::from("Market { ");
    for i in 0..NFIELDS {
        if i > 0 { s.push_str(", "); }
        s.push_str(&format!("{}: {}", names[i], m[i]));
    }
    s.push_str(" }");
    s
}

fn state_lines(m: &Market) -> Vec<String> {
    let names = field_names();
    (0..NFIELDS).map(|i| format!("state_{} {}", names[i], m[i])).collect()
}

fn state_canon(m: &Market) -> String {
    m.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn state_sha(m: &Market) -> String {
    sha256_hex(state_canon(m).as_bytes())
}

// ── SHA-256 (FIPS 180-4), std only ────────────────────────────────────────
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 { out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes()); }
    out
}

fn sha256_hex(data: &[u8]) -> String {
    sha256_bytes(data).iter().map(|b| format!("{:02x}", b)).collect()
}

// ── tiny JSON array extractor (for the pinned Yahoo chart file) ───────────
fn find_array_body<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let mut from = 0usize;
    loop {
        let pos = text[from..].find(&needle)? + from;
        let mut rest = &text[pos + needle.len()..];
        rest = rest.trim_start();
        if let Some(r) = rest.strip_prefix(':') {
            let mut r = r.trim_start();
            if r.starts_with('[') {
                r = &r[1..];
                let end = r.find(']')?;
                return Some(&r[..end]);
            }
        }
        from = pos + needle.len();
        if from >= text.len() { return None; }
    }
}

fn parse_f64_list(body: &str) -> Vec<Option<f64>> {
    let mut out = Vec::new();
    for tok in body.split(',') {
        let t = tok.trim();
        if t.is_empty() { continue; }
        if t == "null" { out.push(None); } else { out.push(t.parse::<f64>().ok()); }
    }
    out
}

fn parse_i64_list(body: &str) -> Vec<Option<i64>> {
    let mut out = Vec::new();
    for tok in body.split(',') {
        let t = tok.trim();
        if t.is_empty() { continue; }
        if t == "null" { out.push(None); } else { out.push(t.parse::<i64>().ok()); }
    }
    out
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

fn date_from_ts(ts: i64) -> String {
    let days = ts.div_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}", y, m, d)
}

// ── RNG (deterministic xorshift64*) ───────────────────────────────────────
struct Rng { s: u64 }

impl Rng {
    fn new(seed: u64) -> Rng { Rng { s: seed.max(1) } }
    fn next(&mut self) -> u64 {
        let mut x = self.s;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.s = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn range(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
}

// ── data loader: five widest-range complete sessions, chronological ───────
fn load_sessions(data_path: &Path, count: usize) -> Result<Vec<Session>, String> {
    let text = fs::read_to_string(data_path)
        .map_err(|e| format!("read {}: {e}", data_path.display()))?;
    let ts_v = parse_i64_list(find_array_body(&text, "timestamp").ok_or("no timestamp array")?);
    let o_v = parse_f64_list(find_array_body(&text, "open").ok_or("no open array")?);
    let h_v = parse_f64_list(find_array_body(&text, "high").ok_or("no high array")?);
    let l_v = parse_f64_list(find_array_body(&text, "low").ok_or("no low array")?);
    let c_v = parse_f64_list(find_array_body(&text, "close").ok_or("no close array")?);
    let vol_v = parse_i64_list(find_array_body(&text, "volume").ok_or("no volume array")?);
    let n = ts_v.len().min(o_v.len()).min(h_v.len()).min(l_v.len()).min(c_v.len()).min(vol_v.len());
    let mut rows: Vec<Session> = Vec::new();
    for i in 0..n {
        let (Some(ts), Some(o), Some(h), Some(l), Some(c), Some(v)) =
            (ts_v[i], o_v[i], h_v[i], l_v[i], c_v[i], vol_v[i])
        else { continue; };
        if !(o.is_finite() && h.is_finite() && l.is_finite() && c.is_finite()) { continue; }
        let open_c = (o * 100.0).round() as i64;
        let high_c = (h * 100.0).round() as i64;
        let low_c = (l * 100.0).round() as i64;
        let close_c = (c * 100.0).round() as i64;
        if open_c <= 0 || high_c < low_c { continue; }
        rows.push(Session {
            ts,
            date: date_from_ts(ts),
            open_c,
            high_c,
            low_c,
            close_c,
            volume: v,
            range_c: high_c - low_c,
        });
    }
    if rows.len() < count {
        return Err(format!("only {} complete sessions in data; need {}", rows.len(), count));
    }
    rows.sort_by(|a, b| b.range_c.cmp(&a.range_c).then(a.ts.cmp(&b.ts)));
    let mut sel: Vec<Session> = rows.into_iter().take(count).collect();
    sel.sort_by_key(|s| s.ts);
    Ok(sel)
}

// ── exact clearing-kernel semantics (mirror of the `.cy` kernels) ─────────
fn apply_adj(m: &mut Market, k: usize, dp: i64, dq: i64, dow: i64) {
    let base = if k < SLOTS { 3 * k } else { 3 * SLOTS + 3 * (k - SLOTS) };
    m[base] += dp;
    m[base + 1] += dq;
    m[base + 2] += dow;
}

fn apply_fill(m: &mut Market, bi: usize, aj: usize, fq: i64) {
    if m[f_bp(bi)] >= m[f_ap(aj)] {
        m[f_bq(bi)] -= fq;
        m[f_aq(aj)] -= fq;
    }
}

fn apply_settle(m: &mut Market, args: &[i64; NARGS]) {
    for t in 0..TRADERS {
        m[f_cash(t)] += args[t];
        m[f_shares(t)] += args[TRADERS + t];
    }
}

fn apply_op(m: &mut Market, op: &Op) -> i64 {
    if op.kind < FILL_KIND0 {
        let k = op.kind as usize;
        apply_adj(m, k, op.args[0], op.args[1], op.args[2]);
        3
    } else if op.kind < SETTLE_KIND {
        let x = (op.kind - FILL_KIND0) as usize;
        apply_fill(m, x / SLOTS, x % SLOTS, op.args[0]);
        2
    } else if op.kind == SETTLE_KIND {
        apply_settle(m, &op.args);
        (2 * TRADERS) as i64
    } else {
        -1
    }
}

fn apply_inv(m: &mut Market, op: &Op) {
    let mut inv = op.clone();
    if inv.kind < FILL_KIND0 {
        inv.args[0] = -inv.args[0];
        inv.args[1] = -inv.args[1];
        inv.args[2] = -inv.args[2];
    } else if inv.kind < SETTLE_KIND {
        inv.args[0] = -inv.args[0];
    } else {
        for a in inv.args.iter_mut() { *a = -*a; }
    }
    let _ = apply_op(m, &inv);
}

fn push_adj(ops: &mut Vec<Op>, m: &mut Market, kind: i64, dp: i64, dq: i64, dow: i64, updates: &mut i64) {
    let mut args = [0i64; NARGS];
    args[0] = dp;
    args[1] = dq;
    args[2] = dow;
    let op = Op { kind, args };
    *updates += apply_op(m, &op);
    ops.push(op);
}

fn push_fill(ops: &mut Vec<Op>, m: &mut Market, bi: usize, aj: usize, fq: i64, updates: &mut i64) {
    let mut args = [0i64; NARGS];
    args[0] = fq;
    let op = Op { kind: fill_kind(bi, aj), args };
    *updates += apply_op(m, &op);
    ops.push(op);
}

fn push_settle(ops: &mut Vec<Op>, m: &mut Market, dc: &[i64; TRADERS], ds: &[i64; TRADERS], updates: &mut i64) {
    let mut args = [0i64; NARGS];
    for i in 0..TRADERS {
        args[i] = dc[i];
        args[TRADERS + i] = ds[i];
    }
    let op = Op { kind: SETTLE_KIND, args };
    *updates += apply_op(m, &op);
    ops.push(op);
}

fn slot_qty_side(m: &Market, side: usize, i: usize) -> i64 {
    if side == 0 { m[f_bq(i)] } else { m[f_aq(i)] }
}
fn slot_price_side(m: &Market, side: usize, i: usize) -> i64 {
    if side == 0 { m[f_bp(i)] } else { m[f_ap(i)] }
}
fn slot_own_side(m: &Market, side: usize, i: usize) -> i64 {
    if side == 0 { m[f_bo(i)] } else { m[f_ao(i)] }
}

fn free_cash(m: &Market, trader: usize) -> i64 {
    let mut used = 0i64;
    for i in 0..SLOTS {
        if m[f_bq(i)] > 0 && m[f_bo(i)] as usize == trader {
            used += m[f_bp(i)] * m[f_bq(i)];
        }
    }
    m[f_cash(trader)] - used
}

fn free_shares(m: &Market, trader: usize) -> i64 {
    let mut used = 0i64;
    for j in 0..SLOTS {
        if m[f_aq(j)] > 0 && m[f_ao(j)] as usize == trader {
            used += m[f_aq(j)];
        }
    }
    m[f_shares(trader)] - used
}

fn invariant_reason(m: &Market, want_cash: i64, want_shares: i64) -> Option<String> {
    let mut c = 0i64;
    let mut s = 0i64;
    for i in 0..TRADERS {
        if m[f_cash(i)] < 0 || m[f_shares(i)] < 0 {
            return Some(format!("acc {i} cash={} shares={}", m[f_cash(i)], m[f_shares(i)]));
        }
        c += m[f_cash(i)];
        s += m[f_shares(i)];
    }
    if c != want_cash || s != want_shares {
        return Some(format!("totals cash {c} vs {want_cash}, shares {s} vs {want_shares}"));
    }
    for i in 0..SLOTS {
        let (bp, bq, bo) = (m[f_bp(i)], m[f_bq(i)], m[f_bo(i)]);
        let (ap, aq, ao) = (m[f_ap(i)], m[f_aq(i)], m[f_ao(i)]);
        if bp < 0 || bq < 0 || bo < 0 || ap < 0 || aq < 0 || ao < 0 {
            return Some(format!("slot {i} negative b=({bp},{bq},{bo}) a=({ap},{aq},{ao})"));
        }
        if (bq == 0) != (bp == 0 && bo == 0) {
            return Some(format!("slot {i} bid empty mismatch b=({bp},{bq},{bo}) a=({ap},{aq},{ao})"));
        }
        if bq > 0 && (bp <= 0 || bo as usize >= TRADERS) {
            return Some(format!("slot {i} bid bad active b=({bp},{bq},{bo})"));
        }
        if (aq == 0) != (ap == 0 && ao == 0) {
            return Some(format!("slot {i} ask empty mismatch b=({bp},{bq},{bo}) a=({ap},{aq},{ao})"));
        }
        if aq > 0 && (ap <= 0 || ao as usize >= TRADERS) {
            return Some(format!("slot {i} ask bad active a=({ap},{aq},{ao})"));
        }
    }
    // Reserve invariants: resting bids must be backed by cash and resting asks
    // by shares. A phantom order (tampered qty) violates this.
    for t in 0..TRADERS {
        let mut res_cash = 0i64;
        let mut res_shares = 0i64;
        for i in 0..SLOTS {
            if m[f_bq(i)] > 0 && m[f_bo(i)] as usize == t {
                res_cash += m[f_bp(i)] * m[f_bq(i)];
            }
            if m[f_aq(i)] > 0 && m[f_ao(i)] as usize == t {
                res_shares += m[f_aq(i)];
            }
        }
        if m[f_cash(t)] < res_cash {
            return Some(format!("trader {t} cash {} below reserved {res_cash}", m[f_cash(t)]));
        }
        if m[f_shares(t)] < res_shares {
            return Some(format!("trader {t} shares {} below reserved {res_shares}", m[f_shares(t)]));
        }
    }
    None
}

fn invariants_ok(m: &Market, want_cash: i64, want_shares: i64) -> bool {
    invariant_reason(m, want_cash, want_shares).is_none()
}

struct Sim {
    sessions: Vec<Session>,
    data_sha256: String,
    data_bytes: usize,
    opening: Market,
    ops: Vec<Op>,
    events: Vec<Event>,
    states_after: Vec<Market>,
    marks_after: Vec<i64>,
    equities_after: Vec<Vec<i64>>,
    state_updates_forward: i64,
    trades: usize,
    cancels: usize,
    submits: usize,
    skipped: usize,
    order_events: usize,
    close_events: usize,
    close_cancels: usize,
    invariants: bool,
}

fn compute_equities(m: &Market, mark: i64) -> Vec<i64> {
    (0..TRADERS).map(|t| m[f_cash(t)] + m[f_shares(t)] * mark).collect()
}

fn build_sim(root: &Path) -> Result<Sim, String> {
    let data_path = root.join("data/spy_1y_yahoo.json");
    let raw = fs::read(&data_path).map_err(|e| format!("read {}: {e}", data_path.display()))?;
    let data_sha = sha256_hex(&raw);
    if data_sha != SPY_SHA256 {
        return Err(format!(
            "data SHA-256 mismatch for {}: got {data_sha}, want {SPY_SHA256}",
            data_path.display()
        ));
    }
    let sessions = load_sessions(&data_path, SESSIONS)?;

    let opening = opening_market();
    let want_cash = total_cash(&opening);
    let want_shares = total_shares(&opening);
    let mut m = opening;
    let mut ops: Vec<Op> = Vec::new();
    let mut events: Vec<Event> = Vec::new();
    let mut states_after: Vec<Market> = Vec::new();
    let mut marks_after: Vec<i64> = Vec::new();
    let mut equities_after: Vec<Vec<i64>> = Vec::new();
    let mut trades = 0usize;
    let mut trade_id = 0usize;
    let mut cancels = 0usize;
    let mut submits = 0usize;
    let mut skipped = 0usize;
    let mut updates = 0i64;
    let mut order_events = 0usize;
    let mut close_events = 0usize;
    let mut close_cancels = 0usize;

    for (sidx, sess) in sessions.iter().enumerate() {
        let mut path_rng = Rng::new(
            0x9E3779B97F4A7C15u64
                ^ (sess.close_c as u64)
                ^ ((sess.volume as u64) << 1)
                ^ ((sidx as u64) << 57),
        );
        let mut flow_rng = Rng::new(
            0xD1B54A32D192ED03u64
                ^ (sess.open_c as u64)
                ^ ((sess.ts as u64) << 7)
                ^ ((sidx as u64) << 41),
        );
        let lo_band = sess.low_c;
        let hi_band = sess.high_c;
        let mut mark = sess.open_c;
        let mut sess_ev = 0usize;
        let mut attempts = 0usize;
        let attempt_limit = PER_SESSION * 80;

        while sess_ev < PER_SESSION && attempts < attempt_limit {
            attempts += 1;
            let t = sess_ev as i64;
            let denom = (PER_SESSION as i64 - 1).max(1);
            let lin = sess.open_c + ((sess.close_c - sess.open_c) * t) / denom;
            let wobble = (path_rng.range(241) as i64) - 120;
            let mid = (lin + wobble).clamp(lo_band, hi_band);

            // Cancel 18% of the time when the book is not empty.
            let do_cancel = flow_rng.range(100) < 18;
            if do_cancel {
                let mut nonempty: Vec<(usize, usize)> = Vec::new();
                for i in 0..SLOTS {
                    if m[f_bq(i)] > 0 { nonempty.push((0, i)); }
                    if m[f_aq(i)] > 0 { nonempty.push((1, i)); }
                }
                if !nonempty.is_empty() {
                    let (side, s) = nonempty[flow_rng.range(nonempty.len() as u64) as usize];
                    let start = ops.len();
                    let price = slot_price_side(&m, side, s);
                    let qty = slot_qty_side(&m, side, s);
                    let own = slot_own_side(&m, side, s);
                    let kind = kind_adj(side, s);
                    push_adj(&mut ops, &mut m, kind, -price, -qty, -own, &mut updates);
                    cancels += 1;
                    events.push(Event {
                        start_op: start,
                        end_op: ops.len(),
                        kind: "cancel",
                        fills: 0,
                        mark,
                        trade_id,
                        session_idx: sidx,
                    });
                    if let Some(why) = invariant_reason(&m, want_cash, want_shares) {
                        return Err(format!("invariant failed after cancel (session {sidx}, event {order_events}): {why}"));
                    }
                    states_after.push(m);
                    marks_after.push(mark);
                    equities_after.push(compute_equities(&m, mark));
                    sess_ev += 1;
                    order_events += 1;
                    continue;
                }
            }

            // Submit event.
            let start = ops.len();
            let trader = flow_rng.range(TRADERS as u64) as usize;
            let mut side = flow_rng.range(2) as usize;
            if trader == LONG_ONLY_TRADER && side == 1 { side = 0; }
            let mut qty = 1 + flow_rng.range(6) as i64;
            let aggressive = flow_rng.range(100) < 40;

            let best_bid = (0..SLOTS).filter(|&i| m[f_bq(i)] > 0).map(|i| m[f_bp(i)]).max();
            let best_ask = (0..SLOTS).filter(|&j| m[f_aq(j)] > 0).map(|j| m[f_ap(j)]).min();

            let price = if side == 0 {
                if aggressive {
                    match best_ask { Some(a) => a, None => mid + 40 }
                } else {
                    mid - (1 + flow_rng.range(80) as i64)
                }
            } else {
                if aggressive {
                    match best_bid { Some(b) => b, None => mid - 40 }
                } else {
                    mid + (1 + flow_rng.range(80) as i64)
                }
            };
            let price = price.clamp(lo_band, hi_band).max(1);

            // Reserve check: cap qty by free cash (buys) or free shares (sells).
            if side == 0 {
                let cap = free_cash(&m, trader) / price.max(1);
                if cap <= 0 { skipped += 1; continue; }
                if qty > cap { qty = cap; }
            } else {
                let cap = free_shares(&m, trader);
                if cap <= 0 { skipped += 1; continue; }
                if qty > cap { qty = cap; }
            }

            // Pick an empty slot on this side; if none, cancel a resting slot.
            let mut slot_opt: Option<usize> = None;
            let empties: Vec<usize> = (0..SLOTS)
                .filter(|&i| slot_qty_side(&m, side, i) == 0)
                .collect();
            if !empties.is_empty() {
                slot_opt = Some(empties[flow_rng.range(empties.len() as u64) as usize]);
            } else {
                let occupied: Vec<usize> = (0..SLOTS)
                    .filter(|&i| slot_qty_side(&m, side, i) > 0)
                    .collect();
                if occupied.is_empty() { skipped += 1; continue; }
                let victim = occupied[flow_rng.range(occupied.len() as u64) as usize];
                let vp = slot_price_side(&m, side, victim);
                let vq = slot_qty_side(&m, side, victim);
                let vo = slot_own_side(&m, side, victim);
                push_adj(&mut ops, &mut m, kind_adj(side, victim), -vp, -vq, -vo, &mut updates);
                cancels += 1;
                slot_opt = Some(victim);
            }
            let slot = slot_opt.unwrap();
            push_adj(&mut ops, &mut m, kind_adj(side, slot), price, qty, trader as i64, &mut updates);

            let mut rem = qty;
            let mut fills_here = 0usize;
            while rem > 0 {
                let mut chosen: Option<usize> = None;
                if side == 0 {
                    let bp = m[f_bp(slot)];
                    let mut best: Option<(i64, usize)> = None;
                    for j in 0..SLOTS {
                        if m[f_aq(j)] > 0 && m[f_ap(j)] <= bp {
                            let key = (m[f_ap(j)], j);
                            if best.map_or(true, |b| key < b) { best = Some(key); }
                        }
                    }
                    chosen = best.map(|(_, j)| j);
                } else {
                    let ap = m[f_ap(slot)];
                    let mut best: Option<((i64, i64), usize)> = None;
                    for i in 0..SLOTS {
                        if m[f_bq(i)] > 0 && m[f_bp(i)] >= ap {
                            let key = (m[f_bp(i)], -(i as i64));
                            if best.map_or(true, |(b, _)| key > b) { best = Some((key, i)); }
                        }
                    }
                    chosen = best.map(|(_, i)| i);
                }
                let Some(opp) = chosen else { break };
                let (bi, aj) = if side == 0 { (slot, opp) } else { (opp, slot) };
                let resting_qty = m[f_aq(aj)].min(m[f_bq(bi)]);
                let fq = rem.min(resting_qty);
                if fq <= 0 { break; }
                let buyer = m[f_bo(bi)] as usize;
                let seller = m[f_ao(aj)] as usize;
                if buyer >= TRADERS || seller >= TRADERS {
                    return Err(format!("invalid slot owner buyer={buyer} seller={seller}"));
                }
                let tp = if side == 0 { m[f_ap(aj)] } else { m[f_bp(bi)] };
                let amt = tp * fq;
                push_fill(&mut ops, &mut m, bi, aj, fq, &mut updates);
                let mut dc = [0i64; TRADERS];
                let mut ds = [0i64; TRADERS];
                dc[buyer] -= amt;
                dc[seller] += amt;
                ds[buyer] += fq;
                ds[seller] -= fq;
                push_settle(&mut ops, &mut m, &dc, &ds, &mut updates);
                mark = tp;
                rem -= fq;
                fills_here += 1;
                trades += 1;
                trade_id += 1;
                if m[f_aq(aj)] == 0 {
                    let ap = m[f_ap(aj)];
                    let ao = m[f_ao(aj)];
                    push_adj(&mut ops, &mut m, kind_adj(1, aj), -ap, 0, -ao, &mut updates);
                }
                if m[f_bq(bi)] == 0 {
                    let bp = m[f_bp(bi)];
                    let bo = m[f_bo(bi)];
                    push_adj(&mut ops, &mut m, kind_adj(0, bi), -bp, 0, -bo, &mut updates);
                }
            }
            if fills_here == 0 { submits += 1; }
            events.push(Event {
                start_op: start,
                end_op: ops.len(),
                kind: if fills_here > 0 { "trade" } else { "submit" },
                fills: fills_here,
                mark,
                trade_id,
                session_idx: sidx,
            });
            if let Some(why) = invariant_reason(&m, want_cash, want_shares) {
                return Err(format!(
                    "invariant failed at event {} (session {sidx}, kind={}): {why}",
                    events.len() - 1,
                    events.last().unwrap().kind
                ));
            }
            states_after.push(m);
            marks_after.push(mark);
            equities_after.push(compute_equities(&m, mark));
            sess_ev += 1;
            order_events += 1;
        }

        if sess_ev != PER_SESSION {
            return Err(format!(
                "session {sidx} generated only {sess_ev} / {PER_SESSION} order events after {attempts} attempts"
            ));
        }

        // Session close: flatten any resting slots so the next session opens
        // with an empty book; cash and shares carry over exactly.
        let start = ops.len();
        for side in 0..2usize {
            for slot in 0..SLOTS {
                let q = slot_qty_side(&m, side, slot);
                if q > 0 {
                    let p = slot_price_side(&m, side, slot);
                    let o = slot_own_side(&m, side, slot);
                    push_adj(&mut ops, &mut m, kind_adj(side, slot), -p, -q, -o, &mut updates);
                    close_cancels += 1;
                }
            }
        }
        mark = sess.close_c;
        events.push(Event {
            start_op: start,
            end_op: ops.len(),
            kind: "close",
            fills: 0,
            mark,
            trade_id,
            session_idx: sidx,
        });
        if let Some(why) = invariant_reason(&m, want_cash, want_shares) {
            return Err(format!("invariant failed after close of session {sidx}: {why}"));
        }
        states_after.push(m);
        marks_after.push(mark);
        equities_after.push(compute_equities(&m, mark));
        close_events += 1;
    }

    if order_events != EVENTS {
        return Err(format!("only generated {order_events} / {EVENTS} order events"));
    }
    if events.len() != EVENTS + SESSIONS {
        return Err(format!("event count {} != {} order + {} close", events.len(), EVENTS, SESSIONS));
    }
    if close_events != SESSIONS {
        return Err(format!("close events {close_events} != {SESSIONS}"));
    }

    // Replay through the exact kernel semantics and compare at every event.
    let mut replay = opening;
    let mut idx = 0usize;
    for (e, ev) in events.iter().enumerate() {
        while idx < ev.end_op {
            if apply_op(&mut replay, &ops[idx]) < 0 {
                return Err(format!("invalid op kind {} at op {idx}", ops[idx].kind));
            }
            idx += 1;
        }
        if replay != states_after[e] {
            return Err(format!("kernel mirror diverged from reference at event {e}"));
        }
        if let Some(why) = invariant_reason(&replay, want_cash, want_shares) {
            return Err(format!("replay invariant failed at event {e}: {why}"));
        }
    }
    if idx != ops.len() || replay != m {
        return Err("kernel mirror final state mismatch".into());
    }

    Ok(Sim {
        sessions,
        data_sha256: data_sha,
        data_bytes: raw.len(),
        opening,
        ops,
        events,
        states_after,
        marks_after,
        equities_after,
        state_updates_forward: updates,
        trades,
        cancels,
        submits,
        skipped,
        order_events,
        close_events,
        close_cancels,
        invariants: true,
    })
}

fn state_at_op(sim: &Sim, n_ops: usize) -> Market {
    let mut m = sim.opening;
    for op in sim.ops.iter().take(n_ops) {
        apply_op(&mut m, op);
    }
    m
}

struct Breach {
    scenario_id: usize,
    label: &'static str,
    trader: usize,
    threshold_cents: i64,
    event_index: Option<usize>,
    trade_id: i64,
    equity_before: i64,
    equity_at: i64,
    mark_before: i64,
    mark_at: i64,
    cash_before: i64,
    shares_before: i64,
    cash_at: i64,
    shares_at: i64,
    breach_kind: &'static str,
    breach_fills: usize,
    prehack_ops_keep: usize,
    prehack_state: Market,
}

fn compute_breach(sim: &Sim, sc: StressScenario) -> Result<Breach, String> {
    let equities: Vec<i64> = sim.equities_after.iter().map(|v| v[sc.trader]).collect();
    let k = equities.iter().position(|&eq| eq < sc.threshold_cents).ok_or_else(|| {
        format!(
            "no breach of threshold {} for trader {} (min equity {} at event {}); all trader minima: {:?}",
            sc.threshold_cents,
            sc.trader,
            equities.iter().min().unwrap(),
            equities.iter().enumerate().min_by_key(|(_, &v)| v).unwrap().0,
            (0..TRADERS).map(|t| (t, sim.equities_after.iter().map(|v| v[t]).min().unwrap())).collect::<Vec<_>>()
        )
    })?;
    if k == 0 {
        return Err(format!("scenario {}: breach at event 0; need a before event", sc.id));
    }
    let before = &sim.states_after[k - 1];
    let at = &sim.states_after[k];
    let ev = &sim.events[k];
    let eq_before = sim.equities_after[k - 1][sc.trader];
    let eq_at = sim.equities_after[k][sc.trader];
    let mark_before = sim.marks_after[k - 1];
    let mark_at = sim.marks_after[k];
    if !(eq_before >= sc.threshold_cents && eq_at < sc.threshold_cents) {
        return Err(format!(
            "scenario {}: breach minimality check failed: before={} at={} thr={}",
            sc.id, eq_before, eq_at, sc.threshold_cents
        ));
    }
    Ok(Breach {
        scenario_id: sc.id,
        label: sc.label,
        trader: sc.trader,
        threshold_cents: sc.threshold_cents,
        event_index: Some(k),
        trade_id: ev.trade_id as i64,
        equity_before: eq_before,
        equity_at: eq_at,
        mark_before,
        mark_at,
        cash_before: before[f_cash(sc.trader)],
        shares_before: before[f_shares(sc.trader)],
        cash_at: at[f_cash(sc.trader)],
        shares_at: at[f_shares(sc.trader)],
        breach_kind: ev.kind,
        breach_fills: ev.fills,
        prehack_ops_keep: ev.start_op,
        prehack_state: sim.states_after[k - 1],
    })
}

fn compute_breaches(sim: &Sim) -> Result<Vec<Breach>, String> {
    let mut out = Vec::new();
    for sc in stress_scenarios() {
        out.push(compute_breach(sim, sc)?);
    }
    Ok(out)
}

#[derive(Clone)]
struct AttackPlan {
    id: usize,
    kind: &'static str,
    prefix_event: usize,
    prefix_ops: usize,
    tail_ops: Vec<Op>,
    op: Op,
    pre_state: Market,
    attacked_state: Market,
    attacked_after_tail_state: Market,
    recovered_state: Market,
    pre_sha: String,
    attacked_sha: String,
    attacked_tail_sha: String,
    recovered_sha: String,
    detection_reason: String,
}

fn make_adj_op(kind: i64, dp: i64, dq: i64, dow: i64) -> Op {
    let mut args = [0i64; NARGS];
    args[0] = dp;
    args[1] = dq;
    args[2] = dow;
    Op { kind, args }
}

fn make_settle_op(cash: &[(usize, i64)], shares: &[(usize, i64)]) -> Op {
    let mut args = [0i64; NARGS];
    for &(i, d) in cash { args[i] += d; }
    for &(i, d) in shares { args[TRADERS + i] += d; }
    Op { kind: SETTLE_KIND, args }
}

fn finish_attack(
    sim: &Sim,
    id: usize,
    kind: &'static str,
    prefix_event: usize,
    op: Op,
) -> Result<AttackPlan, String> {
    if prefix_event >= sim.events.len() {
        return Err(format!("attack {id}: prefix event out of range"));
    }
    let want_cash = total_cash(&sim.opening);
    let want_shares = total_shares(&sim.opening);
    let pre_state = sim.states_after[prefix_event];
    let prefix_ops = sim.events[prefix_event].end_op;
    if prefix_ops + TAIL_OPS > sim.ops.len() {
        return Err(format!("attack {id}: not enough tail ops after prefix"));
    }
    let tail_ops: Vec<Op> = sim.ops[prefix_ops..prefix_ops + TAIL_OPS].to_vec();
    let mut attacked = pre_state;
    if apply_op(&mut attacked, &op) < 0 {
        return Err(format!("attack {id}: invalid attack op kind"));
    }
    if attacked == pre_state {
        return Err(format!("attack {id}: attack op changed nothing"));
    }
    let detection_reason = match invariant_reason(&attacked, want_cash, want_shares) {
        Some(r) => format!("invariant: {r}"),
        None => "state hash differs from certified tape".to_string(),
    };
    let mut tail_state = attacked;
    for t in &tail_ops { apply_op(&mut tail_state, t); }
    let attacked_after_tail_state = tail_state;
    let mut rec = tail_state;
    for t in tail_ops.iter().rev() { apply_inv(&mut rec, t); }
    apply_inv(&mut rec, &op);
    let recovered_state = rec;
    if recovered_state != pre_state {
        return Err(format!("attack {id}: inverse did not recover the exact pre-attack state"));
    }
    Ok(AttackPlan {
        id,
        kind,
        prefix_event,
        prefix_ops,
        tail_ops,
        op,
        pre_state,
        attacked_state: attacked,
        attacked_after_tail_state,
        recovered_state,
        pre_sha: state_sha(&pre_state),
        attacked_sha: state_sha(&attacked),
        attacked_tail_sha: state_sha(&attacked_after_tail_state),
        recovered_sha: state_sha(&recovered_state),
        detection_reason,
    })
}

fn compute_attacks(sim: &Sim) -> Result<Vec<AttackPlan>, String> {
    let mut plans = Vec::new();

    // Attack 1: unauthorized cash transfer (conservation-preserving).
    let p1 = EVENTS / 3;
    let op1 = make_settle_op(&[(TRADERS - 1, 50_000_000), (LONG_ONLY_TRADER, -50_000_000)], &[]);
    plans.push(finish_attack(sim, 1, "unauthorized_cash_transfer", p1, op1)?);

    // Attack 2: phantom order quantity on a resting slot at a real event
    // boundary (breaks the reserve invariant).
    let mut p2_opt: Option<(usize, usize, usize)> = None;
    for p in (EVENTS / 5)..sim.events.len() {
        if sim.events[p].end_op + TAIL_OPS > sim.ops.len() { break; }
        let st = &sim.states_after[p];
        for side in 0..2usize {
            for slot in 0..SLOTS {
                if slot_qty_side(st, side, slot) > 0 {
                    p2_opt = Some((p, side, slot));
                    break;
                }
            }
            if p2_opt.is_some() { break; }
        }
        if p2_opt.is_some() { break; }
    }
    let (p2, side2, slot2) = p2_opt.ok_or("attack 2: no resting slot found")?;
    let op2 = make_adj_op(kind_adj(side2, slot2), 0, 100_000, 0);
    plans.push(finish_attack(sim, 2, "phantom_order", p2, op2)?);

    // Attack 3: settlement tamper (unauthorized share transfer).
    let p3 = (2 * EVENTS) / 3;
    let victim_shares = sim.states_after[p3][f_shares(LONG_ONLY_TRADER)];
    if victim_shares < 10 {
        return Err(format!("attack 3: victim has only {victim_shares} shares"));
    }
    let op3 = make_settle_op(&[], &[(5usize, 10), (LONG_ONLY_TRADER, -10)]);
    plans.push(finish_attack(sim, 3, "settlement_share_tamper", p3, op3)?);

    Ok(plans)
}

// ── `.cy` emitters ────────────────────────────────────────────────────────
fn emit_kernels() -> String {
    let names = field_names();
    let mut s = String::new();
    s.push_str("// GENERATED by tools/revexchange.rs. Reversible clearing-kernel family.\n");
    s.push_str(&format!(
        "// Market state: {} bid slots, {} ask slots (price, qty lots, owner),\n// {} cash accounts and {} share accounts, all i64 ({} fields).\n\n",
        SLOTS, SLOTS, TRADERS, TRADERS, NFIELDS
    ));
    s.push_str("// @budget garbage_bits 0\n");
    s.push_str("// @budget landauer_joules 0\n\n");
    s.push_str("struct Market {\n");
    for n in &names { s.push_str(&format!("    {}: i64,\n", n)); }
    s.push_str("}\n\n");

    // Slot adjust kernels: bids then asks.
    for k in 0..(2 * SLOTS) {
        let side = if k < SLOTS { 0 } else { 1 };
        let slot = if side == 0 { k } else { k - SLOTS };
        let (pf, qf, of) = if side == 0 {
            (f_bp(slot), f_bq(slot), f_bo(slot))
        } else {
            (f_ap(slot), f_aq(slot), f_ao(slot))
        };
        let name = adj_name(k as i64);
        s.push_str(&format!("rev host fn {}(st: Market, dp: i64, dq: i64, dow: i64) -> Market {{\n", name));
        for n in &names { s.push_str(&format!("    var {} = st.{};\n", n, n)); }
        s.push_str(&format!("    {} += dp;\n", names[pf]));
        s.push_str(&format!("    {} += dq;\n", names[qf]));
        s.push_str(&format!("    {} += dow;\n", names[of]));
        s.push_str("    return Market {\n");
        for (i, n) in names.iter().enumerate() {
            s.push_str(&format!("        {}: {}{}\n", n, n, if i + 1 < NFIELDS { "," } else { "" }));
        }
        s.push_str("    };\n}\n\n");
    }

    // Crossing-fill kernels.
    for bi in 0..SLOTS {
        for aj in 0..SLOTS {
            let name = fill_name(fill_kind(bi, aj));
            let bp = &names[f_bp(bi)];
            let bq = &names[f_bq(bi)];
            let ap = &names[f_ap(aj)];
            let aq = &names[f_aq(aj)];
            s.push_str(&format!("rev host fn {}(st: Market, fq: i64) -> Market {{\n", name));
            for n in &names { s.push_str(&format!("    var {} = st.{};\n", n, n)); }
            s.push_str(&format!("    if {} >= {} {{\n", bp, ap));
            s.push_str(&format!("        {} -= fq;\n", bq));
            s.push_str(&format!("        {} -= fq;\n", aq));
            s.push_str(&format!("    }} else {{ c0 += 0; }} fi ({} >= {});\n", bp, ap));
            s.push_str("    return Market {\n");
            for (i, n) in names.iter().enumerate() {
                s.push_str(&format!("        {}: {}{}\n", n, n, if i + 1 < NFIELDS { "," } else { "" }));
            }
            s.push_str("    };\n}\n\n");
        }
    }

    // Settlement kernel: per-trader cash and share deltas from the tape.
    let args: Vec<String> = (0..TRADERS)
        .map(|i| format!("dc{}: i64", i))
        .chain((0..TRADERS).map(|i| format!("ds{}: i64", i)))
        .collect();
    s.push_str(&format!("rev host fn settle(st: Market, {}) -> Market {{\n", args.join(", ")));
    for n in &names { s.push_str(&format!("    var {} = st.{};\n", n, n)); }
    for i in 0..TRADERS { s.push_str(&format!("    c{} += dc{};\n", i, i)); }
    for i in 0..TRADERS { s.push_str(&format!("    s{} += ds{};\n", i, i)); }
    s.push_str("    return Market {\n");
    for (i, n) in names.iter().enumerate() {
        s.push_str(&format!("        {}: {}{}\n", n, n, if i + 1 < NFIELDS { "," } else { "" }));
    }
    s.push_str("    };\n}\n\n");
    s
}

fn fmt_array(name: &str, vals: &[i64]) -> String {
    let mut s = format!("    let {}: [i64] = [", name);
    for (i, v) in vals.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push_str(&v.to_string());
    }
    s.push_str("];\n");
    s
}

fn op_call(op: &Op, inv: bool) -> String {
    let pfx = if inv { "uncall " } else { "" };
    if op.kind < FILL_KIND0 {
        format!("{}{}(m, {}, {}, {})", pfx, adj_name(op.kind), op.args[0], op.args[1], op.args[2])
    } else if op.kind < SETTLE_KIND {
        format!("{}{}(m, {})", pfx, fill_name(op.kind), op.args[0])
    } else {
        let a: Vec<String> = (0..NARGS).map(|i| op.args[i].to_string()).collect();
        format!("{}settle(m, {})", pfx, a.join(", "))
    }
}

fn emit_main_for(
    sim: &Sim,
    f_ops: usize,
    rewind_target_ops: usize,
    expected_state: &Market,
    print_after_rewind: bool,
) -> String {
    let names = field_names();
    let ops = &sim.ops[..f_ops];
    let kinds: Vec<i64> = ops.iter().map(|o| o.kind).collect();
    let mut cols: Vec<Vec<i64>> = vec![Vec::with_capacity(ops.len()); NARGS];
    for op in ops {
        for a in 0..NARGS { cols[a].push(op.args[a]); }
    }
    let mut s = String::new();
    s.push_str("host fn main() -> i64 {\n");
    s.push_str(&format!("    let m0 = {};\n", market_literal(&sim.opening)));
    s.push_str(&format!("    let mexp = {};\n", market_literal(expected_state)));
    s.push_str("    var m = m0;\n");
    s.push_str(&fmt_array("kinds", &kinds));
    for a in 0..NARGS {
        s.push_str(&fmt_array(&format!("a{}", a + 1), &cols[a]));
    }
    s.push_str(&format!("    var i = 0;\n    while i < {} {{\n        let k = kinds[i];\n", f_ops));
    for k in 0..(2 * SLOTS) as i64 {
        s.push_str(&format!("        if k == {} {{ m = {}(m, a1[i], a2[i], a3[i]); }}\n", k, adj_name(k)));
    }
    for bi in 0..SLOTS {
        for aj in 0..SLOTS {
            s.push_str(&format!("        if k == {} {{ m = {}(m, a1[i]); }}\n", fill_kind(bi, aj), fill_name(fill_kind(bi, aj))));
        }
    }
    let sargs: Vec<String> = (0..NARGS).map(|a| format!("a{}[i]", a + 1)).collect();
    s.push_str(&format!("        if k == {} {{ m = settle(m, {}); }}\n", SETTLE_KIND, sargs.join(", ")));
    s.push_str("        i += 1;\n    }\n");

    let mut print_block = String::new();
    for n in names.iter() {
        print_block.push_str(&format!("    print(\"state_{}\", m.{});\n", n, n));
    }
    if !print_after_rewind { s.push_str(&print_block); }
    s.push_str(&format!("    i = {};\n    while i > {} {{\n        i -= 1;\n        let k = kinds[i];\n", f_ops, rewind_target_ops));
    for k in 0..(2 * SLOTS) as i64 {
        s.push_str(&format!("        if k == {} {{ m = uncall {}(m, a1[i], a2[i], a3[i]); }}\n", k, adj_name(k)));
    }
    for bi in 0..SLOTS {
        for aj in 0..SLOTS {
            s.push_str(&format!("        if k == {} {{ m = uncall {}(m, a1[i]); }}\n", fill_kind(bi, aj), fill_name(fill_kind(bi, aj))));
        }
    }
    s.push_str(&format!("        if k == {} {{ m = uncall settle(m, {}); }}\n", SETTLE_KIND, sargs.join(", ")));
    s.push_str("    }\n");
    if print_after_rewind { s.push_str(&print_block); }
    s.push_str("    var ok = 1;\n");
    for n in &names {
        s.push_str(&format!("    if m.{} != mexp.{} {{ ok = 0; }}\n", n, n));
    }
    s.push_str("    print(\"rewind_ok\", ok);\n");
    s.push_str("    print(\"result ok\");\n    return 0;\n}\n");
    s
}

fn emit_source(
    sim: &Sim,
    f_ops: usize,
    rewind_target_ops: usize,
    expected_state: &Market,
    print_after_rewind: bool,
    header: &str,
) -> String {
    let mut s = String::new();
    s.push_str(&format!("// {}\n", header));
    s.push_str(&emit_kernels());
    s.push_str(&emit_main_for(sim, f_ops, rewind_target_ops, expected_state, print_after_rewind));
    s
}

fn emit_attack_source(plan: &AttackPlan) -> String {
    let names = field_names();
    let mut s = String::new();
    s.push_str(&format!(
        "// GENERATED by tools/revexchange.rs. After-hack recovery scenario {}: {} at event {} (prefix ops {}), {} tail ops, exact uncall back to the pre-attack state.\n",
        plan.id, plan.kind, plan.prefix_event, plan.prefix_ops, plan.tail_ops.len()
    ));
    s.push_str(&emit_kernels());
    s.push_str("host fn main() -> i64 {\n");
    s.push_str(&format!("    let m0 = {};\n", market_literal(&plan.pre_state)));
    s.push_str("    var m = m0;\n");
    s.push_str(&format!("    m = {};\n", op_call(&plan.op, false)));
    s.push_str("    var changed = 0;\n");
    for n in &names {
        s.push_str(&format!("    if m.{} != m0.{} {{ changed = 1; }}\n", n, n));
    }
    s.push_str("    print(\"attack_changed\", changed);\n");
    for op in &plan.tail_ops {
        s.push_str(&format!("    m = {};\n", op_call(op, false)));
    }
    for op in plan.tail_ops.iter().rev() {
        s.push_str(&format!("    m = {};\n", op_call(op, true)));
    }
    s.push_str(&format!("    m = {};\n", op_call(&plan.op, true)));
    for n in &names {
        s.push_str(&format!("    print(\"state_{}\", m.{});\n", n, n));
    }
    s.push_str("    var ok = 1;\n");
    for n in &names {
        s.push_str(&format!("    if m.{} != m0.{} {{ ok = 0; }}\n", n, n));
    }
    s.push_str("    print(\"recovered_ok\", ok);\n");
    s.push_str("    print(\"result ok\");\n    return 0;\n}\n");
    s
}

fn render_expected(m: &Market) -> String {
    state_lines(m).join("\n") + "\nrewind_ok 1\nresult ok\n"
}

fn render_expected_attack(plan: &AttackPlan) -> String {
    format!("attack_changed 1\n{}\nrecovered_ok 1\nresult ok\n", state_lines(&plan.pre_state).join("\n"))
}

fn render_tape(sim: &Sim) -> String {
    let mut head = String::from("op\tkind\topname");
    for a in 0..NARGS { head.push_str(&format!("\ta{}", a + 1)); }
    let mut tsv = head + "\n";
    for (i, op) in sim.ops.iter().enumerate() {
        tsv.push_str(&format!("{}\t{}\t{}", i, op.kind, op_name(op.kind)));
        for a in 0..NARGS { tsv.push_str(&format!("\t{}", op.args[a])); }
        tsv.push('\n');
    }
    tsv
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let file = path.file_name().and_then(|s| s.to_str()).ok_or("atomic_write: bad path")?;
    let tmp = path.with_file_name(format!(".{}.tmp", file));
    fs::write(&tmp, bytes).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), path.display()))?;
    Ok(())
}

fn state_obj_json(m: &Market, indent: &str) -> String {
    let names = field_names();
    let inner = format!("{}  ", indent);
    let mut o = String::from("{\n");
    for (i, n) in names.iter().enumerate() {
        o.push_str(&format!(
            "{}\"{}\": {}{}\n",
            inner, n, m[i], if i + 1 < NFIELDS { "," } else { "" }
        ));
    }
    o.push_str(&format!("{}}}", indent));
    o
}

fn breach_fields(b: &Breach, include_pre_state: bool, indent: &str) -> String {
    let inner = format!("{}  ", indent);
    let mut fields: Vec<(String, String)> = Vec::new();
    fields.push(("scenario".into(), b.scenario_id.to_string()));
    fields.push(("label".into(), format!("\"{}\"", json_escape(b.label))));
    fields.push(("trader".into(), b.trader.to_string()));
    fields.push(("threshold_cents".into(), b.threshold_cents.to_string()));
    fields.push(("found".into(), b.event_index.is_some().to_string()));
    fields.push(("event_index".into(), b.event_index.map(|x| x as i64).unwrap_or(-1).to_string()));
    fields.push(("trade_id".into(), b.trade_id.to_string()));
    fields.push(("equity_before_cents".into(), b.equity_before.to_string()));
    fields.push(("equity_at_cents".into(), b.equity_at.to_string()));
    fields.push(("mark_before_cents".into(), b.mark_before.to_string()));
    fields.push(("mark_at_cents".into(), b.mark_at.to_string()));
    fields.push(("cash_before".into(), b.cash_before.to_string()));
    fields.push(("shares_before".into(), b.shares_before.to_string()));
    fields.push(("cash_at".into(), b.cash_at.to_string()));
    fields.push(("shares_at".into(), b.shares_at.to_string()));
    fields.push(("breach_kind".into(), format!("\"{}\"", b.breach_kind)));
    fields.push(("breach_fills".into(), b.breach_fills.to_string()));
    fields.push(("prehack_ops_keep".into(), b.prehack_ops_keep.to_string()));
    fields.push(("prehack_state_sha256".into(), format!("\"{}\"", state_sha(&b.prehack_state))));
    if include_pre_state {
        fields.push(("prehack_state".into(), state_obj_json(&b.prehack_state, &inner)));
    }
    let mut s = String::from("{\n");
    for (i, (k, v)) in fields.iter().enumerate() {
        s.push_str(&format!("{}\"{}\": {}{}\n", inner, k, v, if i + 1 < fields.len() { "," } else { "" }));
    }
    s.push_str(&format!("{}}}", indent));
    s
}

fn attack_fields(a: &AttackPlan, indent: &str) -> String {
    let inner = format!("{}  ", indent);
    let args: Vec<String> = (0..NARGS).map(|i| a.op.args[i].to_string()).collect();
    let mut fields: Vec<(String, String)> = Vec::new();
    fields.push(("scenario".into(), a.id.to_string()));
    fields.push(("kind".into(), format!("\"{}\"", json_escape(a.kind))));
    fields.push(("prefix_event".into(), a.prefix_event.to_string()));
    fields.push(("prefix_ops".into(), a.prefix_ops.to_string()));
    fields.push(("tail_ops".into(), a.tail_ops.len().to_string()));
    fields.push(("attack_kind".into(), format!("\"{}\"", op_name(a.op.kind))));
    fields.push(("attack_args".into(), format!("[{}]", args.join(", "))));
    fields.push(("pre_state_sha256".into(), format!("\"{}\"", a.pre_sha)));
    fields.push(("attacked_state_sha256".into(), format!("\"{}\"", a.attacked_sha)));
    fields.push(("attacked_after_tail_sha256".into(), format!("\"{}\"", a.attacked_tail_sha)));
    fields.push(("recovered_state_sha256".into(), format!("\"{}\"", a.recovered_sha)));
    fields.push(("recovered_exact".into(), (a.recovered_state == a.pre_state).to_string()));
    fields.push(("detected".into(), "true".to_string()));
    fields.push(("detection_reason".into(), format!("\"{}\"", json_escape(&a.detection_reason))));
    let mut s = String::from("{\n");
    for (i, (k, v)) in fields.iter().enumerate() {
        s.push_str(&format!("{}\"{}\": {}{}\n", inner, k, v, if i + 1 < fields.len() { "," } else { "" }));
    }
    s.push_str(&format!("{}}}", indent));
    s
}

fn render_receipts(sim: &Sim, breaches: &[Breach], attacks: &[AttackPlan]) -> String {
    let tape_bytes = render_tape(sim).len();
    let state_bytes = NFIELDS * 8;
    let snapshot_bytes = sim.events.len() * NFIELDS * 8;
    let final_m = sim.states_after.last().unwrap();
    let nops = sim.ops.len();
    let trade_events = sim.events.iter().filter(|e| e.kind == "trade").count();
    let submit_events = sim.events.iter().filter(|e| e.kind == "submit").count();
    let cancel_events = sim.events.iter().filter(|e| e.kind == "cancel").count();
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str(&format!("  \"schema\": \"{}\",\n", SCHEMA_RECEIPTS));
    s.push_str("  \"tool\": \"revexchange\",\n");
    s.push_str(&format!(
        "  \"engine\": {{\"slots_per_side\": {}, \"traders\": {}, \"kernels\": {}, \"order_events\": {}, \"sessions\": {}, \"state_fields\": {}, \"tape_args\": {}}},\n",
        SLOTS, TRADERS, NKERNELS, EVENTS, SESSIONS, NFIELDS, NARGS
    ));
    s.push_str("  \"data\": {\n");
    s.push_str("    \"file\": \"data/spy_1y_yahoo.json\",\n");
    s.push_str(&format!("    \"sha256\": \"{}\",\n", sim.data_sha256));
    s.push_str(&format!("    \"bytes\": {},\n", sim.data_bytes));
    s.push_str("    \"symbol\": \"SPY\",\n");
    s.push_str("    \"selection\": \"five widest-range complete sessions in the pinned year, chronological\",\n");
    s.push_str(&format!("    \"session_count\": {},\n", sim.sessions.len()));
    s.push_str("    \"sessions\": [\n");
    for (i, sess) in sim.sessions.iter().enumerate() {
        s.push_str(&format!(
            "      {{\"index\": {}, \"date\": \"{}\", \"timestamp\": {}, \"open_cents\": {}, \"high_cents\": {}, \"low_cents\": {}, \"close_cents\": {}, \"range_cents\": {}, \"volume\": {}}}{}\n",
            i, sess.date, sess.ts, sess.open_c, sess.high_c, sess.low_c, sess.close_c, sess.range_c, sess.volume,
            if i + 1 < sim.sessions.len() { "," } else { "" }
        ));
    }
    s.push_str("    ]\n  },\n");
    s.push_str("  \"day\": {\n");
    let day_fields: Vec<(&str, String)> = vec![
        ("order_events", sim.order_events.to_string()),
        ("total_events", sim.events.len().to_string()),
        ("trade_events", trade_events.to_string()),
        ("submit_only_events", submit_events.to_string()),
        ("cancel_events", cancel_events.to_string()),
        ("close_events", sim.close_events.to_string()),
        ("close_cancel_ops", sim.close_cancels.to_string()),
        ("trades", sim.trades.to_string()),
        ("cancels", sim.cancels.to_string()),
        ("skipped_orders", sim.skipped.to_string()),
        ("kernel_ops_forward", nops.to_string()),
        ("kernel_ops_forward_and_rewind", (nops * 2).to_string()),
        ("state_updates_forward", sim.state_updates_forward.to_string()),
        ("state_updates_forward_and_rewind", (sim.state_updates_forward * 2).to_string()),
        ("tape_bytes", tape_bytes.to_string()),
        ("state_bytes", state_bytes.to_string()),
        ("snapshot_bytes_avoided", snapshot_bytes.to_string()),
        ("opening_total_cash_cents", total_cash(&sim.opening).to_string()),
        ("opening_total_shares_lots", total_shares(&sim.opening).to_string()),
        ("invariants_ok", sim.invariants.to_string()),
    ];
    for (i, (k, v)) in day_fields.iter().enumerate() {
        s.push_str(&format!("    \"{}\": {}{}\n", k, v, if i + 1 < day_fields.len() { "," } else { "" }));
    }
    s.push_str("  },\n");
    s.push_str(&format!("  \"opening_state\": {},\n", state_obj_json(&sim.opening, "  ")));
    s.push_str(&format!("  \"final_state\": {},\n", state_obj_json(final_m, "  ")));
    s.push_str(&format!("  \"opening_state_sha256\": \"{}\",\n", state_sha(&sim.opening)));
    s.push_str(&format!("  \"final_state_sha256\": \"{}\",\n", state_sha(final_m)));
    s.push_str(&format!("  \"reverse_stress\": {},\n", breach_fields(&breaches[0], true, "  ")));
    s.push_str("  \"reverse_stress_scenarios\": [\n");
    for (i, b) in breaches.iter().enumerate() {
        s.push_str(&format!("    {}{}\n", breach_fields(b, false, "    "), if i + 1 < breaches.len() { "," } else { "" }));
    }
    s.push_str("  ],\n");
    s.push_str("  \"attacks\": [\n");
    for (i, a) in attacks.iter().enumerate() {
        s.push_str(&format!("    {}{}\n", attack_fields(a, "    "), if i + 1 < attacks.len() { "," } else { "" }));
    }
    s.push_str("  ],\n");
    s.push_str("  \"receipt_sha256\": \"pending\"\n");
    s.push_str("}\n");
    let hash = sha256_hex(s.as_bytes());
    s.replace("\"receipt_sha256\": \"pending\"", &format!("\"receipt_sha256\": \"{}\"", hash))
}

fn parse_tape(text: &str) -> Result<Vec<Op>, String> {
    let mut header = String::from("op\tkind\topname");
    for a in 0..NARGS { header.push_str(&format!("\ta{}", a + 1)); }
    let mut ops = Vec::new();
    let mut got_header = false;
    for (ln, line) in text.lines().enumerate() {
        if line.trim().is_empty() { continue; }
        if !got_header {
            if line != header {
                return Err(format!("tape line {}: bad header", ln + 1));
            }
            got_header = true;
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 3 + NARGS {
            return Err(format!("tape line {}: {} columns, need {}", ln + 1, cols.len(), 3 + NARGS));
        }
        let idx: usize = cols[0].parse().map_err(|_| format!("tape line {}: bad op index", ln + 1))?;
        if idx != ops.len() {
            return Err(format!("tape line {}: op index {} != {}", ln + 1, idx, ops.len()));
        }
        let kind: i64 = cols[1].parse().map_err(|_| format!("tape line {}: bad kind", ln + 1))?;
        if !(0..=SETTLE_KIND).contains(&kind) {
            return Err(format!("tape line {}: kind {kind} out of range", ln + 1));
        }
        if cols[2] != op_name(kind) {
            return Err(format!("tape line {}: opname {} does not match kind {}", ln + 1, cols[2], kind));
        }
        let mut args = [0i64; NARGS];
        for a in 0..NARGS {
            args[a] = cols[3 + a].parse().map_err(|_| format!("tape line {}: bad arg a{}", ln + 1, a + 1))?;
        }
        ops.push(Op { kind, args });
    }
    if !got_header { return Err("tape: missing header".into()); }
    Ok(ops)
}

fn generated_sources(sim: &Sim, breaches: &[Breach], attacks: &[AttackPlan]) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();
    let nops = sim.ops.len();
    files.push((
        "src/exchange.cy".to_string(),
        emit_source(sim, nops, 0, &sim.opening, false,
            "GENERATED by tools/revexchange.rs. Full multi-session day: forward + exact uncall rewind to the opening state."),
    ));
    for b in breaches {
        let k = b.event_index.unwrap();
        let before_ops = sim.events[k - 1].end_op;
        let at_ops = sim.events[k].end_op;
        files.push((
            format!("src/stress_{}_before.cy", b.scenario_id),
            emit_source(sim, before_ops, 0, &sim.opening, false,
                &format!("GENERATED by tools/revexchange.rs. Reverse stress scenario {} prefix: tape through event k-1 (equity above threshold) + rewind.", b.scenario_id)),
        ));
        files.push((
            format!("src/stress_{}_at.cy", b.scenario_id),
            emit_source(sim, at_ops, 0, &sim.opening, false,
                &format!("GENERATED by tools/revexchange.rs. Reverse stress scenario {} prefix: tape through event k (first breach) + rewind.", b.scenario_id)),
        ));
    }
    let primary = &breaches[0];
    files.push((
        "src/recovery.cy".to_string(),
        emit_source(sim, nops, primary.prehack_ops_keep, &primary.prehack_state, true,
            "GENERATED by tools/revexchange.rs. After-hack recovery (primary scenario): full day forward, then uncall down to the exact state before the flagged event."),
    ));
    for a in attacks {
        files.push((format!("src/attack_{}.cy", a.id), emit_attack_source(a)));
    }
    files
}

fn generated_artifacts(sim: &Sim, breaches: &[Breach], attacks: &[AttackPlan]) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();
    files.push(("artifacts/expected_exchange.txt".to_string(), render_expected(sim.states_after.last().unwrap())));
    for b in breaches {
        let k = b.event_index.unwrap();
        files.push((format!("artifacts/expected_stress_{}_before.txt", b.scenario_id), render_expected(&sim.states_after[k - 1])));
        files.push((format!("artifacts/expected_stress_{}_at.txt", b.scenario_id), render_expected(&sim.states_after[k])));
    }
    files.push(("artifacts/expected_recovery.txt".to_string(), render_expected(&breaches[0].prehack_state)));
    for a in attacks {
        files.push((format!("artifacts/expected_attack_{}.txt", a.id), render_expected_attack(a)));
    }
    files.push(("artifacts/tape.tsv".to_string(), render_tape(sim)));
    files.push(("artifacts/receipts.json".to_string(), render_receipts(sim, breaches, attacks)));
    files
}

fn expected_files_match(got: &str, want: &str) -> bool { got == want }

fn cmd_gen(root: &Path) -> Result<(), String> {
    let sim = build_sim(root)?;
    let breaches = compute_breaches(&sim)?;
    let attacks = compute_attacks(&sim)?;
    for (rel, src) in generated_sources(&sim, &breaches, &attacks) {
        atomic_write(&root.join(&rel), src.as_bytes())?;
    }
    for (rel, body) in generated_artifacts(&sim, &breaches, &attacks) {
        atomic_write(&root.join(&rel), body.as_bytes())?;
    }
    for d in ["artifacts/logs", "artifacts/proofs", "artifacts/certs", "artifacts/netlists"] {
        fs::create_dir_all(root.join(d)).map_err(|e| format!("mkdir {d}: {e}"))?;
    }
    let nops = sim.ops.len();
    let tape_bytes = render_tape(&sim).len();
    println!("schema {}", SCHEMA_RECEIPTS);
    println!("data_sha256 {}", sim.data_sha256);
    println!("data_bytes {}", sim.data_bytes);
    println!("session_count {}", sim.sessions.len());
    for sess in &sim.sessions {
        println!(
            "session {} {} open {} high {} low {} close {} range {} vol {}",
            sess.date, sess.ts, sess.open_c, sess.high_c, sess.low_c, sess.close_c, sess.range_c, sess.volume
        );
    }
    println!("order_events {}", sim.order_events);
    println!("total_events {}", sim.events.len());
    println!("trade_events {}", sim.events.iter().filter(|e| e.kind == "trade").count());
    println!("submit_only_events {}", sim.events.iter().filter(|e| e.kind == "submit").count());
    println!("cancel_events {}", sim.events.iter().filter(|e| e.kind == "cancel").count());
    println!("close_events {}", sim.close_events);
    println!("close_cancel_ops {}", sim.close_cancels);
    println!("trades {}", sim.trades);
    println!("cancels {}", sim.cancels);
    println!("skipped_orders {}", sim.skipped);
    println!("kernel_ops_forward {}", nops);
    println!("kernel_ops_forward_and_rewind {}", nops * 2);
    println!("state_updates_forward {}", sim.state_updates_forward);
    println!("state_updates_forward_and_rewind {}", sim.state_updates_forward * 2);
    println!("kernels {}", NKERNELS);
    println!("slots_per_side {}", SLOTS);
    println!("traders {}", TRADERS);
    println!("state_fields {}", NFIELDS);
    println!("state_bytes {}", NFIELDS * 8);
    println!("snapshot_bytes_avoided {}", sim.events.len() * NFIELDS * 8);
    println!("tape_bytes {}", tape_bytes);
    println!("opening_total_cash_cents {}", total_cash(&sim.opening));
    println!("opening_total_shares_lots {}", total_shares(&sim.opening));
    println!("opening_state_sha256 {}", state_sha(&sim.opening));
    println!("final_state_sha256 {}", state_sha(sim.states_after.last().unwrap()));
    for b in &breaches {
        println!(
            "scenario_{} trader {} threshold_cents {} event_index {} trade_id {} equity_before_cents {} equity_at_cents {} mark_before_cents {} mark_at_cents {} cash_before {} shares_before {} cash_at {} shares_at {} breach_kind {} breach_fills {} prehack_ops_keep {} prehack_state_sha256 {}",
            b.scenario_id, b.trader, b.threshold_cents, b.event_index.unwrap(), b.trade_id,
            b.equity_before, b.equity_at, b.mark_before, b.mark_at,
            b.cash_before, b.shares_before, b.cash_at, b.shares_at,
            b.breach_kind, b.breach_fills, b.prehack_ops_keep, state_sha(&b.prehack_state)
        );
    }
    for a in &attacks {
        println!(
            "attack_{} kind {} prefix_event {} prefix_ops {} tail_ops {} attacked_state_sha256 {} recovered_state_sha256 {} recovered_exact {} detected {} detection_reason {}",
            a.id, a.kind, a.prefix_event, a.prefix_ops, a.tail_ops.len(),
            a.attacked_sha, a.recovered_sha, a.recovered_state == a.pre_state, true, a.detection_reason
        );
    }
    println!("invariants_ok {}", sim.invariants);
    Ok(())
}

fn cmd_verify(root: &Path, receipt_path: Option<&Path>) -> Result<(), String> {
    let sim = build_sim(root)?;
    let breaches = compute_breaches(&sim)?;
    let attacks = compute_attacks(&sim)?;
    for (rel, want) in generated_sources(&sim, &breaches, &attacks) {
        let got = fs::read_to_string(root.join(&rel)).map_err(|e| format!("read {rel}: {e}"))?;
        if !expected_files_match(&got, &want) {
            return Err(format!("{rel} does not match the deterministic generator output"));
        }
    }
    for (rel, want) in generated_artifacts(&sim, &breaches, &attacks) {
        let path = if rel == "artifacts/receipts.json" {
            match receipt_path {
                Some(p) => p.to_path_buf(),
                None => root.join(&rel),
            }
        } else {
            root.join(&rel)
        };
        let got = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if !expected_files_match(&got, &want) {
            return Err(format!("{} does not match the recomputed reference artifact", path.display()));
        }
    }
    println!(
        "verify ok schema={} order_events={} trades={} ops={} final_state_sha256={} prehack_state_sha256={} attacks={}",
        SCHEMA_RECEIPTS, sim.order_events, sim.trades, sim.ops.len(),
        state_sha(sim.states_after.last().unwrap()), state_sha(&breaches[0].prehack_state), attacks.len()
    );
    Ok(())
}

fn cmd_load_and_check_tape(root: &Path, tape_path: &Path) -> Result<(Sim, usize), String> {
    let sim = build_sim(root)?;
    let text = fs::read_to_string(tape_path).map_err(|e| format!("read {}: {e}", tape_path.display()))?;
    let ops = parse_tape(&text)?;
    let opening = opening_market();
    let want_cash = total_cash(&opening);
    let want_shares = total_shares(&opening);
    let mut m = opening;
    for (i, op) in ops.iter().enumerate() {
        if apply_op(&mut m, op) < 0 {
            return Err(format!("tape op {i}: invalid kind {}", op.kind));
        }
    }
    if let Some(why) = invariant_reason(&m, want_cash, want_shares) {
        return Err(format!("tape final state breaks invariants: {why}"));
    }
    if m != *sim.states_after.last().unwrap() {
        return Err("tape final state does not match the reference day".into());
    }
    Ok((sim, ops.len()))
}

fn cmd_check_tape(root: &Path, tape_path: &Path) -> Result<(), String> {
    let (sim, nops) = cmd_load_and_check_tape(root, tape_path)?;
    let m = sim.states_after.last().unwrap();
    println!("check_tape ok ops={} final_state_sha256={}", nops, state_sha(m));
    Ok(())
}

fn cmd_replay(root: &Path) -> Result<(), String> {
    let sim = build_sim(root)?;
    let tape_path = root.join("artifacts/tape.tsv");
    let (_, nops) = cmd_load_and_check_tape(root, &tape_path)?;
    if nops != sim.ops.len() {
        return Err(format!("tape ops {nops} != reference ops {}", sim.ops.len()));
    }
    println!(
        "replay ok order_events={} total_events={} trades={} ops={} final_state_sha256={} invariants_ok true",
        sim.order_events, sim.events.len(), sim.trades, nops, state_sha(sim.states_after.last().unwrap())
    );
    Ok(())
}

fn cmd_stress(root: &Path) -> Result<(), String> {
    let sim = build_sim(root)?;
    let breaches = compute_breaches(&sim)?;
    for b in &breaches {
        println!(
            "scenario {} label={:?} trader {} threshold_cents {} event_index {} trade_id {} equity_before_cents {} equity_at_cents {} mark_before_cents {} mark_at_cents {} cash_before {} shares_before {} cash_at {} shares_at {} breach_kind {} breach_fills {} prehack_ops_keep {} prehack_state_sha256 {}",
            b.scenario_id, b.label, b.trader, b.threshold_cents, b.event_index.unwrap(), b.trade_id,
            b.equity_before, b.equity_at, b.mark_before, b.mark_at, b.cash_before, b.shares_before,
            b.cash_at, b.shares_at, b.breach_kind, b.breach_fills, b.prehack_ops_keep,
            state_sha(&b.prehack_state)
        );
        if !(b.equity_before >= b.threshold_cents && b.equity_at < b.threshold_cents) {
            return Err(format!("scenario {}: minimality lost", b.scenario_id));
        }
    }
    println!("stress ok scenarios={} minimal=true", breaches.len());
    Ok(())
}

fn cmd_recover(root: &Path) -> Result<(), String> {
    let sim = build_sim(root)?;
    let attacks = compute_attacks(&sim)?;
    for a in &attacks {
        if a.recovered_state != a.pre_state {
            return Err(format!("attack {}: recovered state differs from pre-attack state", a.id));
        }
        println!(
            "attack {} kind {} prefix_event {} prefix_ops {} tail_ops {} pre_sha256 {} attacked_sha256 {} recovered_sha256 {} recovered_exact true detected true detection_reason={:?}",
            a.id, a.kind, a.prefix_event, a.prefix_ops, a.tail_ops.len(), a.pre_sha,
            a.attacked_sha, a.recovered_sha, a.detection_reason
        );
    }
    println!("recover ok attacks={} exact=true", attacks.len());
    Ok(())
}

fn json_num(text: &str, key: &str) -> Result<i64, String> {
    let pat = format!("\"{}\": ", key);
    let pos = text.find(&pat).ok_or_else(|| format!("report: missing key {key}"))? + pat.len();
    let rest = &text[pos..];
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-')).unwrap_or(rest.len());
    rest[..end].parse::<i64>().map_err(|_| format!("report: bad number for {key}"))
}

fn json_str(text: &str, key: &str) -> Result<String, String> {
    let pat = format!("\"{}\": \"", key);
    let pos = text.find(&pat).ok_or_else(|| format!("report: missing key {key}"))? + pat.len();
    let rest = &text[pos..];
    let end = rest.find('"').ok_or_else(|| format!("report: unterminated string for {key}"))?;
    Ok(rest[..end].to_string())
}

fn cmd_report(root: &Path) -> Result<(), String> {
    let path = root.join("artifacts/receipts.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let schema = json_str(&text, "schema")?;
    if schema != SCHEMA_RECEIPTS {
        return Err(format!("report: schema {schema} != {SCHEMA_RECEIPTS}"));
    }
    let events = json_num(&text, "order_events")?;
    let trades = json_num(&text, "trades")?;
    let ops = json_num(&text, "kernel_ops_forward")?;
    let ops_rw = json_num(&text, "kernel_ops_forward_and_rewind")?;
    let snap = json_num(&text, "snapshot_bytes_avoided")?;
    let state_bytes = json_num(&text, "state_bytes")?;
    let final_sha = json_str(&text, "final_state_sha256")?;
    println!(
        "report schema={} order_events={} trades={} kernel_ops_forward={} kernel_ops_forward_and_rewind={} state_bytes={} snapshot_bytes_avoided={} final_state_sha256={}",
        schema, events, trades, ops, ops_rw, state_bytes, snap, final_sha
    );
    Ok(())
}

fn write_bench(root: &Path, nops: usize, build_s: f64, fwd_s: f64, rew_s: f64) -> Result<(), String> {
    if fwd_s <= 0.0 || rew_s <= 0.0 || build_s <= 0.0 {
        return Err("bench: nonpositive timing".into());
    }
    let fwd_ops_s = nops as f64 / fwd_s;
    let rew_ops_s = nops as f64 / rew_s;
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str(&format!("  \"schema\": \"{}\",\n", SCHEMA_BENCH));
    s.push_str(&format!("  \"ops\": {},\n", nops));
    s.push_str(&format!("  \"build_seconds\": {:.6},\n", build_s));
    s.push_str(&format!("  \"forward_seconds\": {:.6},\n", fwd_s));
    s.push_str(&format!("  \"rewind_seconds\": {:.6},\n", rew_s));
    s.push_str(&format!("  \"forward_ops_per_sec\": {:.1},\n", fwd_ops_s));
    s.push_str(&format!("  \"rewind_ops_per_sec\": {:.1}\n", rew_ops_s));
    s.push_str("}\n");
    let path = root.join("artifacts/bench.json");
    atomic_write(&path, s.as_bytes())?;
    println!(
        "bench ok ops={} build_seconds={:.6} forward_ops_per_sec={:.1} rewind_ops_per_sec={:.1}",
        nops, build_s, fwd_ops_s, rew_ops_s
    );
    Ok(())
}

fn cmd_bench(root: &Path) -> Result<(), String> {
    let t0 = Instant::now();
    let sim = build_sim(root)?;
    let build_s = t0.elapsed().as_secs_f64();
    let mut m = sim.opening;
    let t1 = Instant::now();
    for op in &sim.ops {
        apply_op(&mut m, op);
    }
    let fwd_s = t1.elapsed().as_secs_f64();
    if m != *sim.states_after.last().unwrap() {
        return Err("bench: forward replay state mismatch".into());
    }
    let t2 = Instant::now();
    for op in sim.ops.iter().rev() {
        apply_inv(&mut m, op);
    }
    let rew_s = t2.elapsed().as_secs_f64();
    if m != sim.opening {
        return Err("bench: rewind did not restore opening state".into());
    }
    write_bench(root, sim.ops.len(), build_s, fwd_s, rew_s)
}

fn next_rand(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn cmd_fuzz(root: &Path, cases: usize) -> Result<(), String> {
    let sim = build_sim(root)?;
    let mut rng: u64 = 0x5eed20261228;
    let max_kind = SETTLE_KIND;
    let mut mismatches = 0usize;
    let mut checked_ops = 0usize;
    for _ in 0..cases {
        let mut m0 = sim.opening;
        // randomize opening slightly with signed shifts so negative values appear too
        for v in m0.iter_mut() {
            *v += (next_rand(&mut rng) % 2001) as i64 - 1000;
        }
        let mut ops: Vec<Op> = Vec::with_capacity(64);
        let len = 16 + (next_rand(&mut rng) % 49) as usize;
        let mut m = m0;
        for _ in 0..len {
            let kind = (next_rand(&mut rng) % (max_kind as u64 + 1)) as i64;
            let mut args = [0i64; NARGS];
            let bound = if kind == SETTLE_KIND { 2 * TRADERS } else { 3 };
            for a in 0..bound {
                args[a] = (next_rand(&mut rng) % 401) as i64 - 200;
            }
            let op = Op { kind, args };
            if apply_op(&mut m, &op) < 0 {
                return Err("fuzz: invalid generated kind".into());
            }
            ops.push(op);
        }
        let mut r = m;
        for op in ops.iter().rev() {
            apply_inv(&mut r, op);
        }
        if r != m0 {
            mismatches += 1;
        }
        checked_ops += ops.len();
    }
    if mismatches != 0 {
        return Err(format!("fuzz: {mismatches} roundtrip mismatches"));
    }
    let path = root.join("artifacts/fuzz.json");
    let body = format!(
        "{{\n  \"schema\": \"revexchange.fuzz/1\",\n  \"cases\": {},\n  \"ops_checked\": {},\n  \"roundtrip_mismatches\": {},\n  \"kernels_covered\": {}\n}}\n",
        cases, checked_ops, mismatches, NKERNELS
    );
    atomic_write(&path, body.as_bytes())?;
    println!(
        "fuzz ok cases={} ops_checked={} roundtrip_mismatches=0 kernels_covered={}",
        cases, checked_ops, NKERNELS
    );
    Ok(())
}

fn cmd_stats(root: &Path) -> Result<(), String> {
    let sim = build_sim(root)?;
    let mark = *sim.marks_after.last().unwrap();
    let final_m = sim.states_after.last().unwrap();
    let eq = compute_equities(final_m, mark);
    for t in 0..TRADERS {
        println!(
            "trader {} cash {} shares {} mark {} equity {}",
            t, final_m[f_cash(t)], final_m[f_shares(t)], mark, eq[t]
        );
    }
    Ok(())
}

fn usage() {
    println!(
        "usage: revexchange <command> <root> [args]\n\
         commands:\n\
         \x20 gen <root>                 generate .cy sources + artifacts\n\
         \x20 verify <root> [receipts]   recompute and verify generated files\n\
         \x20 replay <root>              replay certified tape\n\
         \x20 stress <root>              reverse stress scenarios\n\
         \x20 recover <root>             after-hack recovery scenarios\n\
         \x20 report <root>              report from artifacts/receipts.json\n\
         \x20 bench <root>               measure replay/rewind throughput\n\
         \x20 check-tape <root> <tape>   validate a tape file\n\
         \x20 fuzz <root> [cases]        randomized roundtrip check\n\
         \x20 stats <root>               per-trader final equity"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        usage();
        std::process::exit(2);
    }
    let cmd = args[1].as_str();
    let root = Path::new(&args[2]);
    let res = match cmd {
        "gen" => cmd_gen(root),
        "verify" => cmd_verify(root, args.get(3).map(|s| Path::new(s))),
        "replay" => cmd_replay(root),
        "stress" => cmd_stress(root),
        "recover" => cmd_recover(root),
        "report" => cmd_report(root),
        "bench" => cmd_bench(root),
        "check-tape" => {
            if args.len() < 4 {
                Err("check-tape needs a tape path".into())
            } else {
                cmd_check_tape(root, Path::new(&args[3]))
            }
        }
        "fuzz" => {
            let parsed = match args.get(3) {
                Some(s) => s.parse::<usize>().map_err(|_| "fuzz: bad case count".to_string()),
                None => Ok(200usize),
            };
            match parsed {
                Ok(n) => cmd_fuzz(root, n),
                Err(e) => Err(e),
            }
        }
        "stats" => cmd_stats(root),
        "help" | "--help" | "-h" => { usage(); Ok(()) }
        other => Err(format!("unknown command {other}")),
    };
    if let Err(e) = res {
        eprintln!("revexchange: {e}");
        std::process::exit(1);
    }
}
