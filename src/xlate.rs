//! `xlate` — semantic translation validation between strata.
//!
//! A `.cy` program is compiled through several semantic strata: the host
//! VM executes word-level `i64`, while `rev_emit` lowers the same
//! function to a bit-level NOT/CNOT/Toffoli netlist. Those are two
//! independent implementations of the same source semantics. `xlate`
//! treats the VM as the *source oracle* and the gate netlist as the
//! *artifact*, then checks that the artifact refines the source on a
//! deterministic corpus with boundary coverage — and, when asked, over
//! an exhaustive bit-slice.
//!
//! ```cy
//! // @xlate arx8
//! rev host fn arx8(st: Pair, key: i64) -> Pair { … }
//! ```
//!
//! ```
//!   source ──VM word semantics──► expected leaves
//!                                      ║  refinement
//!   netlist ──bit-level gates───► artifact leaves
//! ```
//!
//! The point is supply chain: `xlate f.cy --netlist proof.json` validates
//! a netlist you did **not** just emit. The tool recomputes the digest
//! over the artifact's gate list, refuses a substituted artifact, and
//! runs the artifact's own gates against the VM oracle rather than
//! trusting the emitter a second time.
//!
//! Coverage is stated exactly: `cases` deterministic vectors plus
//! boundary vectors (`i64::MIN`, `i64::MAX`, ±1, alternating bits, …),
//! and with `--bits K` every assignment of the low `K` bits of every
//! leaf when `K × leaves ≤ 20`. That is a bounded proof, not a theorem
//! over all 2^64 inputs; the docs say so.

use coyote::ast::Program;
use coyote::hostck::{HFnT, HProgram, RTy};
use coyote::typeck::Checked;
use coyote::vm::{Val, Vm};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const DEFAULT_CASES: usize = 24;
const MAX_REPORT: usize = 8;

fn mix(seed: u64, i: u64) -> u64 {
    let mut x = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(i.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn seed_of(name: &str, sha: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in name.bytes().chain(sha.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// Flat `i64` leaves of an argument type, in declaration order. Names
/// match the netlist's flattened inputs (`st.x`, `key`).
fn leaf_paths(host: &HProgram, ty: &RTy, prefix: &str) -> Result<Vec<String>, String> {
    match ty {
        RTy::I64 => Ok(vec![prefix.to_string()]),
        RTy::Struct(i) => {
            let (sname, fields) = host
                .structs
                .get(*i as usize)
                .ok_or_else(|| format!("xlate: unknown struct {i}"))?;
            let mut out = Vec::new();
            for (fname, fty) in fields {
                out.extend(leaf_paths(host, fty, &format!("{prefix}.{fname}"))?);
            }
            let _ = sname;
            Ok(out)
        }
        other => Err(format!(
            "xlate: unsupported host arg type {other:?} for `{prefix}` (i64/struct-of-i64 only)"
        )),
    }
}

fn build_arg(
    host: &HProgram,
    ty: &RTy,
    prefix: &str,
    vals: &BTreeMap<String, i64>,
) -> Result<Val, String> {
    match ty {
        RTy::I64 => vals
            .get(prefix)
            .map(|v| Val::I(*v))
            .ok_or_else(|| format!("xlate: missing value for `{prefix}`")),
        RTy::Struct(i) => {
            let (_, fields) = host
                .structs
                .get(*i as usize)
                .ok_or_else(|| format!("xlate: unknown struct {i}"))?;
            let mut fs = Vec::new();
            for (fname, fty) in fields {
                fs.push(build_arg(host, fty, &format!("{prefix}.{fname}"), vals)?);
            }
            Ok(Val::St(*i, Rc::new(RefCell::new(fs))))
        }
        other => Err(format!("xlate: unsupported host arg type {other:?}")),
    }
}

fn flat_val(
    host: &HProgram,
    v: &Val,
    prefix: &str,
    out: &mut BTreeMap<String, i64>,
) -> Result<(), String> {
    match v {
        Val::I(x) => {
            out.insert(prefix.to_string(), *x);
            Ok(())
        }
        Val::B(b) => {
            out.insert(prefix.to_string(), *b as i64);
            Ok(())
        }
        Val::Unit => Ok(()),
        Val::St(i, fields) => {
            let (_, defs) = host
                .structs
                .get(*i as usize)
                .ok_or_else(|| format!("xlate: unknown struct {i}"))?;
            let fs = fields.borrow();
            if fs.len() != defs.len() {
                return Err("xlate: struct value arity mismatch".into());
            }
            for (k, (fname, _)) in defs.iter().enumerate() {
                flat_val(host, &fs[k], &format!("{prefix}.{fname}"), out)?;
            }
            Ok(())
        }
        _other => Err(format!(
            "xlate: returned value is not an i64 leaf — refinement is only defined on i64/struct-of-i64"
        )),
    }
}

/// Bit-level execution of the gate list. This is deliberately a second
/// implementation of the arithmetic: no word operations, only the three
/// gate shapes.
fn eval_gates(
    gates: &[Value],
    n_wires: usize,
    inputs: &[(usize, usize, i64)],
) -> Result<Vec<bool>, String> {
    let mut w = vec![false; n_wires];
    for &(wire, bits, val) in inputs {
        if wire + bits > n_wires {
            return Err(format!(
                "xlate: input wire {wire}+{bits} exceeds netlist width {n_wires}"
            ));
        }
        for b in 0..bits {
            w[wire + b] = ((val as u64 >> b) & 1) != 0;
        }
    }
    for (i, g) in gates.iter().enumerate() {
        let arr = g
            .as_array()
            .ok_or_else(|| format!("xlate: gate {i} is not an array"))?;
        let op = arr
            .first()
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("xlate: gate {i} has no opcode"))?;
        let ix = |k: usize| -> Result<usize, String> {
            arr.get(k)
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .ok_or_else(|| format!("xlate: gate {i} operand {k} is not an index"))
        };
        let t = ix(arr.len() - 1)?;
        let mut ops = Vec::with_capacity(arr.len() - 1);
        for k in 1..arr.len() {
            let v = ix(k)?;
            if v >= n_wires {
                return Err(format!("xlate: gate {i} operand {k} out of range"));
            }
            ops.push(v);
        }
        if t >= n_wires {
            return Err(format!("xlate: gate {i} target {t} out of range"));
        }
        let on = match op {
            "n" => true,
            "c" => w[ops[0]],
            "t" => w[ops[0]] && w[ops[1]],
            other => return Err(format!("xlate: gate {i} has unknown opcode `{other}`")),
        };
        if on {
            w[t] = !w[t];
        }
    }
    Ok(w)
}

fn decode_block(w: &[bool], wire: usize, bits: usize) -> i64 {
    let mut v = 0u64;
    for b in 0..bits {
        if w[wire + b] {
            v |= 1u64 << b;
        }
    }
    v as i64
}

fn boundary(i: usize) -> i64 {
    const EDGE: [i64; 8] = [
        0,
        1,
        -1,
        i64::MIN,
        i64::MAX,
        0x5555_5555_5555_5555,
        -0x5555_5555_5555_5555,
        2,
    ];
    EDGE[i % EDGE.len()]
}

/// One validated function's report.
fn validate_fn(
    vm: &mut Vm,
    host: &HProgram,
    f: &HFnT,
    net: &Value,
    cases: usize,
    bits: Option<usize>,
    artifact: bool,
) -> Result<Value, String> {
    let name = f.name.clone();
    let supported = net["supported"].as_bool().unwrap_or(false);
    if !supported {
        return Ok(json!({
            "name": name,
            "held": false,
            "error": net["error"].as_str().unwrap_or("not gate-lowerable"),
            "note": "the source cannot be lowered to gates, so there is nothing to validate",
        }));
    }
    let wires = net["wires"].as_u64().unwrap_or(0) as usize;
    let gates = net["gates_ir"]
        .as_array()
        .ok_or_else(|| format!("xlate: `{name}` netlist has no gates_ir"))?;
    let sha = net["netlist_sha256"].as_str().unwrap_or("").to_string();
    let inputs = net["inputs"]
        .as_array()
        .ok_or_else(|| format!("xlate: `{name}` netlist has no inputs"))?;
    let outputs = net["outputs"]
        .as_array()
        .ok_or_else(|| format!("xlate: `{name}` netlist has no outputs"))?;

    // source leaves, in argument order
    let mut leaves: Vec<String> = Vec::new();
    for (an, aty) in &f.args {
        leaves.extend(leaf_paths(host, aty, an)?);
    }
    // every leaf must have a netlist input wire
    let mut input_meta: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for i in inputs {
        let n = i["name"].as_str().unwrap_or("");
        let wire = i["wire"].as_u64().unwrap_or(0) as usize;
        let b = i["bits"].as_u64().unwrap_or(64) as usize;
        input_meta.insert(n.to_string(), (wire, b));
    }
    for lname in &leaves {
        if !input_meta.contains_key(lname) {
            return Ok(json!({
                "name": name,
                "held": false,
                "error": format!("source leaf `{lname}` has no netlist input"),
                "note": "the artifact does not expose the same argument surface as the source",
            }));
        }
    }

    // generated value vectors
    let seed = seed_of(&name, &sha);
    let mut vectors: Vec<Vec<i64>> = Vec::new();
    let mut bounded_bits: Option<usize> = None;
    if let Some(k) = bits {
        let total = k
            .checked_mul(leaves.len())
            .ok_or_else(|| "xlate: --bits overflows".to_string())?;
        if total > 20 {
            return Err(format!(
                "xlate: --bits {k} × {} leaves = 2^{total} cases exceeds the 2^20 bound",
                leaves.len()
            ));
        }
        let count = 1usize << total;
        let mask = if k == 64 { u64::MAX } else { (1u64 << k) - 1 };
        for combo in 0..count {
            let mut v = Vec::with_capacity(leaves.len());
            for j in 0..leaves.len() {
                let x = ((combo as u64) >> (j * k)) & mask;
                v.push(x as i64);
            }
            vectors.push(v);
        }
        bounded_bits = Some(k);
    } else {
        for c in 0..cases.max(1) {
            let mut v = Vec::with_capacity(leaves.len());
            for j in 0..leaves.len() {
                v.push(mix(seed, (c * 131 + j * 17 + 1) as u64) as i64);
            }
            vectors.push(v);
        }
        // all-leaves boundary vectors
        for j in 0..8 {
            let v: Vec<i64> = leaves.iter().map(|_| boundary(j)).collect();
            vectors.push(v);
        }
        // isolate each leaf at each boundary, others deterministic 0
        for li in 0..leaves.len() {
            for j in 0..8 {
                let mut v = vec![0i64; leaves.len()];
                v[li] = boundary(j);
                vectors.push(v);
            }
        }
    }

    let mut mismatches: Vec<Value> = Vec::new();
    let mut compared = 0usize;
    let mut held = true;
    let mut run_error: Option<String> = None;

    'cases: for (ci, vals) in vectors.iter().enumerate() {
        let mut valmap = BTreeMap::new();
        for (k, lname) in leaves.iter().enumerate() {
            valmap.insert(lname.clone(), vals[k]);
        }
        // source oracle
        let mut args = Vec::with_capacity(f.args.len());
        for (an, aty) in &f.args {
            args.push(build_arg(host, aty, an, &valmap)?);
        }
        let out = match vm.call_fn(&name, args) {
            Ok(v) => v,
            Err(e) => {
                run_error = Some(format!("VM call failed: {e}"));
                held = false;
                break 'cases;
            }
        };
        let mut expected = BTreeMap::new();
        if let Err(e) = flat_val(host, &out, "ret", &mut expected) {
            run_error = Some(e);
            held = false;
            break 'cases;
        }
        // artifact semantics
        let nin: Vec<(usize, usize, i64)> = leaves
            .iter()
            .map(|lname| {
                let (wire, b) = input_meta[lname];
                (wire, b, valmap[lname])
            })
            .collect();
        let w = match eval_gates(gates, wires, &nin) {
            Ok(w) => w,
            Err(e) => {
                run_error = Some(e);
                held = false;
                break 'cases;
            }
        };
        // compare every returned leaf
        for o in outputs {
            let oname = o["name"].as_str().unwrap_or("");
            let Some(want) = expected.get(oname) else {
                continue;
            };
            let wire = o["wire"].as_u64().unwrap_or(0) as usize;
            let b = o["bits"].as_u64().unwrap_or(64) as usize;
            let got = decode_block(&w, wire, b);
            compared += 1;
            if got != *want {
                held = false;
                if mismatches.len() < MAX_REPORT {
                    mismatches.push(json!({
                        "case": ci,
                        "leaf": oname,
                        "expected": want,
                        "artifact": got,
                    }));
                }
            }
        }
        for oname in expected.keys() {
            if !outputs.iter().any(|o| o["name"] == *oname) {
                held = false;
                if mismatches.len() < MAX_REPORT {
                    mismatches.push(json!({
                        "case": ci,
                        "leaf": oname,
                        "error": "returned leaf missing from the artifact",
                    }));
                }
            }
        }
    }

    let gate_count = gates.len();
    Ok(json!({
        "name": name,
        "held": held && run_error.is_none(),
        "cases": vectors.len(),
        "compared_leaves": compared,
        "gates": gate_count,
        "wires": wires,
        "netlist_sha256": sha,
        "artifact": artifact,
        "bounded_bits": bounded_bits,
        "mismatches": mismatches,
        "error": run_error,
        "note": if held && run_error.is_none() {
            "the bit-level artifact refines the VM's word semantics on every case checked"
        } else {
            "the artifact and the source disagree, or the artifact could not be evaluated"
        },
    }))
}

fn directive(src: &str) -> Result<Option<Vec<String>>, String> {
    for line in src.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(tail) = rest.strip_prefix("@xlate") else {
            continue;
        };
        if !tail.is_empty() && !tail.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let tail = tail.trim();
        if tail.is_empty() {
            return Err("@xlate needs at least one function name".into());
        }
        let names: Vec<String> = tail
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        if names.is_empty() {
            return Err("@xlate needs at least one function name".into());
        }
        return Ok(Some(names));
    }
    Ok(None)
}

fn load_artifact(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if v["functions"].is_array() || v["name"].is_string() {
        Ok(v)
    } else {
        Err(format!("{}: not a rev_emit netlist file", path.display()))
    }
}

fn artifact_fn<'a>(art: &'a Value, name: &str) -> Option<&'a Value> {
    if let Some(fns) = art["functions"].as_array() {
        fns.iter().find(|f| f["name"] == *name)
    } else if art["name"] == *name {
        Some(art)
    } else {
        None
    }
}

/// `@xlate` claim for `certify`. No directive is a vacuous pass.
pub fn claim(src: &str, ast: &Program, ck: &Checked) -> Result<(bool, Value), String> {
    let Some(names) = directive(src)? else {
        return Ok((true, json!({"held": true, "note": "no @xlate declared"})));
    };
    let host = ck
        .host
        .as_ref()
        .ok_or_else(|| "@xlate names a function but there is no host stratum".to_string())?;
    let nets = crate::rev_emit::netlists(ast);
    let mut rows = Vec::new();
    let mut held = true;
    let mut vm = Vm::new(host, Vec::new(), "xlate").map_err(|e| e)?;
    for name in &names {
        let Some(f) = host.fns.iter().find(|f| f.name == *name) else {
            held = false;
            rows.push(json!({
                "name": name, "held": false,
                "error": "no such host function",
                "note": "the @xlate directive names a function that is not defined",
            }));
            continue;
        };
        let Some(net) = nets.iter().find(|n| n["name"] == *name) else {
            held = false;
            rows.push(json!({
                "name": name, "held": false,
                "error": "not a `rev host fn` — nothing was lowered",
                "note": "translation validation compares a reversible netlist to the source",
            }));
            continue;
        };
        let r = validate_fn(&mut vm, host, f, net, DEFAULT_CASES, None, false)?;
        held &= r["held"].as_bool().unwrap_or(false);
        rows.push(r);
    }
    Ok((
        held,
        json!({
            "spec": "cyxlate/0.1",
            "held": held,
            "functions": rows,
            "note": if held {
                "every validated netlist refines the VM's word-level semantics"
            } else {
                "a netlist disagrees with the source semantics"
            },
        }),
    ))
}

fn one_line(r: &Value) -> String {
    let name = r["name"].as_str().unwrap_or("?");
    if r["held"].as_bool().unwrap_or(false) {
        format!(
            "  ✓ {name} · {} cases · {} leaves · {} gates{}",
            r["cases"],
            r["compared_leaves"],
            r["gates"],
            match r["bounded_bits"].as_u64() {
                Some(k) => format!(" · bounded {k}-bit exhaustive"),
                None => String::new(),
            }
        )
    } else {
        let e = if r["digest_ok"].as_bool() == Some(false) {
            "artifact digest does not match its gate list".to_string()
        } else {
            r["error"]
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| {
                    r["mismatches"]
                        .as_array()
                        .and_then(|m| m.first())
                        .map(|m| m.to_string())
                })
                .unwrap_or_else(|| "artifact/source mismatch".into())
        };
        format!("  ✗ {name} · {e}")
    }
}


// ─────────────────────── cross-substrate equivalence ───────────────────────
//
// Canonical mathematical specification vs three *simulated* implementations.
// These rows are models, not live Metal/ANE/CKKS execution:
//   metal_tiled_sim  — 2x2 output tiles, f16 input rounding, f32 accumulation
//   ane_mil_sim      — fixed-shape MIL-style tiling, f16 product/accumulation
//   enc_ckks_sim     — CKKS-like scaled arithmetic (scale 4096) with modelled noise
//
// The receipt is a finite-corpus translation-validation artifact: it fails
// closed on non-finite values or when any maximum absolute error exceeds the
// declared tolerance. It does not claim a theorem over all inputs.

const SUB_MAX_TOL: f64 = 0.05;
const CKKS_SCALE: f64 = 4096.0;
const CKKS_NOISE: f64 = 1e-5;

fn f16r(x: f64) -> f64 {
    half::f16::from_f32(x as f32).to_f32() as f64
}

fn corpus_unit(seed: u64, idx: u64) -> f64 {
    let bits = mix(seed, idx);
    let u = (bits >> 11) as f64 / ((1u64 << 53) as f64);
    (u * 2.0 - 1.0) * 0.75
}

fn ckks_noise(seed: u64, idx: u64) -> f64 {
    let bits = mix(seed ^ 0xC1C5_5A17, idx);
    let u = (bits >> 11) as f64 / ((1u64 << 53) as f64);
    (u * 2.0 - 1.0) * CKKS_NOISE
}

fn all_finite(v: &[f64]) -> bool {
    v.iter().all(|x| x.is_finite())
}

fn canonical_matmul(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<f64> {
    let mut out = vec![0.0; m * n];
    for i in 0..m {
        for j in 0..n {
            let mut acc = 0.0f64;
            for kk in 0..k {
                acc += a[i * k + kk] * b[kk * n + j];
            }
            out[i * n + j] = acc;
        }
    }
    out
}

fn metal_matmul_sim(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<f64> {
    let ah: Vec<f64> = a.iter().map(|&x| f16r(x)).collect();
    let bh: Vec<f64> = b.iter().map(|&x| f16r(x)).collect();
    let mut out = vec![0.0; m * n];
    let mut ti = 0;
    while ti < m {
        let mut tj = 0;
        while tj < n {
            for i in ti..(ti + 2).min(m) {
                for j in tj..(tj + 2).min(n) {
                    let mut acc = 0.0f32;
                    for kk in 0..k {
                        acc += (ah[i * k + kk] as f32) * (bh[kk * n + j] as f32);
                    }
                    out[i * n + j] = acc as f64;
                }
            }
            tj += 2;
        }
        ti += 2;
    }
    out
}

fn ane_matmul_sim(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<f64> {
    let ah: Vec<f64> = a.iter().map(|&x| f16r(x)).collect();
    let bh: Vec<f64> = b.iter().map(|&x| f16r(x)).collect();
    let mut out = vec![0.0; m * n];
    for i in 0..m {
        for j in 0..n {
            let mut acc = 0.0f32;
            for kk in 0..k {
                let prod = half::f16::from_f32(
                    (ah[i * k + kk] as f32) * (bh[kk * n + j] as f32),
                )
                .to_f32();
                acc = half::f16::from_f32(acc + prod).to_f32();
            }
            out[i * n + j] = acc as f64;
        }
    }
    out
}

fn enc_matmul_sim(a: &[f64], b: &[f64], m: usize, k: usize, n: usize, seed: u64) -> Vec<f64> {
    let aq: Vec<f64> = a.iter().map(|&x| (x * CKKS_SCALE).round()).collect();
    let bq: Vec<f64> = b.iter().map(|&x| (x * CKKS_SCALE).round()).collect();
    let mut out = vec![0.0; m * n];
    for i in 0..m {
        for j in 0..n {
            let mut acc = 0.0f64;
            for kk in 0..k {
                let prod = (aq[i * k + kk] * bq[kk * n + j]) / CKKS_SCALE;
                acc += prod.round();
            }
            out[i * n + j] =
                acc / CKKS_SCALE + ckks_noise(seed, (i * n + j) as u64);
        }
    }
    out
}

fn softmax_rows(scores: &[f64], rows: usize, cols: usize) -> Vec<f64> {
    let mut out = vec![0.0; rows * cols];
    for i in 0..rows {
        let row = &scores[i * cols..(i + 1) * cols];
        let mx = row.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut sum = 0.0f64;
        for j in 0..cols {
            let e = (row[j] - mx).exp();
            out[i * cols + j] = e;
            sum += e;
        }
        if sum > 0.0 && sum.is_finite() {
            for j in 0..cols {
                out[i * cols + j] /= sum;
            }
        }
    }
    out
}

fn softmax_rows_f32(scores: &[f64], rows: usize, cols: usize) -> Vec<f64> {
    let mut out = vec![0.0; rows * cols];
    for i in 0..rows {
        let mut mx = f32::NEG_INFINITY;
        for j in 0..cols {
            mx = mx.max(scores[i * cols + j] as f32);
        }
        let mut sum = 0.0f32;
        for j in 0..cols {
            let e = ((scores[i * cols + j] as f32) - mx).exp();
            out[i * cols + j] = e as f64;
            sum += e;
        }
        for j in 0..cols {
            out[i * cols + j] = if sum > 0.0 && sum.is_finite() {
                ((out[i * cols + j] as f32) / sum) as f64
            } else {
                0.0
            };
        }
    }
    out
}

fn canonical_attention(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq: usize,
    d: usize,
    dv: usize,
) -> Vec<f64> {
    let scale = (d as f64).sqrt();
    let mut scores = vec![0.0; seq * seq];
    for i in 0..seq {
        for j in 0..seq {
            let mut acc = 0.0f64;
            for t in 0..d {
                acc += q[i * d + t] * k[j * d + t];
            }
            scores[i * seq + j] = acc / scale;
        }
    }
    let w = softmax_rows(&scores, seq, seq);
    let mut out = vec![0.0; seq * dv];
    for i in 0..seq {
        for l in 0..dv {
            let mut acc = 0.0f64;
            for j in 0..seq {
                acc += w[i * seq + j] * v[j * dv + l];
            }
            out[i * dv + l] = acc;
        }
    }
    out
}

fn metal_attention_sim(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq: usize,
    d: usize,
    dv: usize,
) -> Vec<f64> {
    let qh: Vec<f64> = q.iter().map(|&x| f16r(x)).collect();
    let kh: Vec<f64> = k.iter().map(|&x| f16r(x)).collect();
    let vh: Vec<f64> = v.iter().map(|&x| f16r(x)).collect();
    let scale = (d as f64).sqrt() as f32;
    let mut scores = vec![0.0; seq * seq];
    for i in 0..seq {
        for j in 0..seq {
            let mut acc = 0.0f32;
            for t in 0..d {
                acc += (qh[i * d + t] as f32) * (kh[j * d + t] as f32);
            }
            scores[i * seq + j] = (acc / scale) as f64;
        }
    }
    let w = softmax_rows_f32(&scores, seq, seq);
    let mut out = vec![0.0; seq * dv];
    for i in 0..seq {
        for l in 0..dv {
            let mut acc = 0.0f32;
            for j in 0..seq {
                acc += (w[i * seq + j] as f32) * (vh[j * dv + l] as f32);
            }
            out[i * dv + l] = acc as f64;
        }
    }
    out
}

fn ane_attention_sim(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq: usize,
    d: usize,
    dv: usize,
) -> Vec<f64> {
    let qh: Vec<f64> = q.iter().map(|&x| f16r(x)).collect();
    let kh: Vec<f64> = k.iter().map(|&x| f16r(x)).collect();
    let vh: Vec<f64> = v.iter().map(|&x| f16r(x)).collect();
    let scale = (d as f64).sqrt();
    let mut scores = vec![0.0; seq * seq];
    for i in 0..seq {
        for j in 0..seq {
            let mut acc = 0.0f32;
            for t in 0..d {
                let prod = half::f16::from_f32(
                    (qh[i * d + t] as f32) * (kh[j * d + t] as f32),
                )
                .to_f32();
                acc = half::f16::from_f32(acc + prod).to_f32();
            }
            scores[i * seq + j] = f16r((acc as f64) / scale);
        }
    }
    let w = softmax_rows_f32(&scores, seq, seq);
    let wq: Vec<f64> = w.iter().map(|&x| f16r(x)).collect();
    let mut out = vec![0.0; seq * dv];
    for i in 0..seq {
        for l in 0..dv {
            let mut acc = 0.0f32;
            for j in 0..seq {
                let prod = half::f16::from_f32(
                    (wq[i * seq + j] as f32) * (vh[j * dv + l] as f32),
                )
                .to_f32();
                acc = half::f16::from_f32(acc + prod).to_f32();
            }
            out[i * dv + l] = acc as f64;
        }
    }
    out
}

fn enc_attention_sim(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq: usize,
    d: usize,
    dv: usize,
    seed: u64,
) -> Vec<f64> {
    let qq: Vec<f64> = q.iter().map(|&x| (x * CKKS_SCALE).round()).collect();
    let kq: Vec<f64> = k.iter().map(|&x| (x * CKKS_SCALE).round()).collect();
    let vq: Vec<f64> = v.iter().map(|&x| (x * CKKS_SCALE).round()).collect();
    let scale = (d as f64).sqrt();
    let mut scores = vec![0.0; seq * seq];
    for i in 0..seq {
        for j in 0..seq {
            let mut acc = 0.0f64;
            for t in 0..d {
                let prod = (qq[i * d + t] * kq[j * d + t]) / CKKS_SCALE;
                acc += prod.round();
            }
            let enc_score = acc / CKKS_SCALE;
            scores[i * seq + j] =
                enc_score / scale + ckks_noise(seed, (i * seq + j) as u64);
        }
    }
    let w = softmax_rows(&scores, seq, seq);
    let wq: Vec<f64> = w.iter().map(|&x| (x * CKKS_SCALE).round()).collect();
    let mut out = vec![0.0; seq * dv];
    for i in 0..seq {
        for l in 0..dv {
            let mut acc = 0.0f64;
            for j in 0..seq {
                let prod = (wq[i * seq + j] * vq[j * dv + l]) / CKKS_SCALE;
                acc += prod.round();
            }
            out[i * dv + l] =
                acc / CKKS_SCALE + ckks_noise(seed, 1000 + (i * dv + l) as u64);
        }
    }
    out
}

fn hash_push_f64(buf: &mut String, x: f64) {
    buf.push_str(&format!("{:016x}\n", x.to_bits()));
}

fn push_substrate_rows(
    receipts: &mut Vec<Value>,
    max_err: &mut BTreeMap<String, f64>,
    failures: &mut Vec<String>,
    names: &[&str],
    tolerance: f64,
) {
    for name in names {
        let e = max_err.get(*name).copied().unwrap_or(f64::INFINITY);
        let ok = e.is_finite() && e <= tolerance;
        if !ok {
            failures.push(format!("{name}: max_abs_error {e} exceeds tolerance {tolerance}"));
        }
        receipts.push(json!({
            "name": name,
            "max_abs_error": e,
            "tolerance": tolerance,
            "held": ok,
        }));
    }
}

fn attach_models(mut receipt: Value, op: &str) -> Value {
    let models = if op == "matmul" {
        json!({
            "metal_tiled_sim": "2x2 output tiles; f16 input rounding; f32 products and accumulation",
            "ane_mil_sim": "fixed-shape MIL-style tiling; f16 input, product, and accumulation rounding",
            "enc_ckks_sim": "CKKS-like scaled arithmetic; scale=4096; rounded per-product rescale; deterministic additive noise <= 1e-5 per output"
        })
    } else {
        json!({
            "metal_tiled_sim": "2x2 score/output tiles; f16 input rounding; f32 dot products, softmax, and V accumulation",
            "ane_mil_sim": "fixed-shape MIL-style tiling; f16 input and intermediate rounding for scores and output accumulation; f32 softmax",
            "enc_ckks_sim": "CKKS-like scaled arithmetic for QK^T and WV; scale=4096; approximate scores feed f32 softmax; deterministic additive noise <= 1e-5 per value"
        })
    };
    if let Some(obj) = receipt.as_object_mut() {
        obj.insert("models".into(), models);
    }
    receipt
}

/// Build a proof-carrying cross-substrate receipt for matmul or attention.
/// Exposed for `certify`: returns `(held, receipt)` where receipt has spec
/// `cysubstrate/0.1`.
pub fn substrate_claim(op: &str, tolerance: f64) -> (bool, Value) {
    let op = op.to_ascii_lowercase();
    if op != "matmul" && op != "attention" {
        return (
            false,
            json!({
                "spec": "cysubstrate/0.1",
                "op": op,
                "tolerance": tolerance,
                "held": false,
                "cases": 0,
                "max_abs_error": {},
                "substrates": [],
                "hashes": {},
                "error": "unknown substrate op; expected matmul or attention"
            }),
        );
    }
    let names = ["metal_tiled_sim", "ane_mil_sim", "enc_ckks_sim"];
    let mut max_err: BTreeMap<String, f64> = BTreeMap::new();
    for n in names {
        max_err.insert(n.into(), 0.0);
    }
    let mut failures: Vec<String> = Vec::new();
    let mut input_trace = String::new();
    let mut output_trace = String::new();
    let mut cases = 0usize;

    if !tolerance.is_finite() || tolerance < 0.0 {
        failures.push(format!("invalid tolerance {tolerance}"));
    }

    if op == "matmul" {
        // Several matrix sizes, including non-tile-multiple dimensions.
        let shapes: [(usize, usize, usize); 5] = [
            (2, 2, 2),
            (2, 3, 4),
            (3, 4, 2),
            (4, 4, 4),
            (5, 3, 4),
        ];
        for (ci, &(m, k, n)) in shapes.iter().enumerate() {
            cases += 1;
            let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_add((ci as u64 + 1) * 0x101);
            let a: Vec<f64> = (0..m * k)
                .map(|i| corpus_unit(seed, i as u64))
                .collect();
            let b: Vec<f64> = (0..k * n)
                .map(|i| corpus_unit(seed ^ 0xA5A5_5A5A_1234_5678, i as u64))
                .collect();
            if !all_finite(&a) || !all_finite(&b) {
                failures.push(format!("case {ci}: non-finite canonical input"));
                continue;
            }
            input_trace.push_str(&format!("matmul {m} {k} {n}\n"));
            for x in a.iter().chain(b.iter()) {
                hash_push_f64(&mut input_trace, *x);
            }
            let canon = canonical_matmul(&a, &b, m, k, n);
            if !all_finite(&canon) {
                failures.push(format!("case {ci}: non-finite canonical output"));
                continue;
            }
            for x in &canon {
                hash_push_f64(&mut output_trace, *x);
            }
            let outs: [(&str, Vec<f64>); 3] = [
                ("metal_tiled_sim", metal_matmul_sim(&a, &b, m, k, n)),
                ("ane_mil_sim", ane_matmul_sim(&a, &b, m, k, n)),
                ("enc_ckks_sim", enc_matmul_sim(&a, &b, m, k, n, seed)),
            ];
            for (name, out) in outs {
                if out.len() != canon.len() || !all_finite(&out) {
                    failures.push(format!("{name}: non-finite or malformed output in case {ci}"));
                    max_err.insert(name.into(), f64::INFINITY);
                    continue;
                }
                let e = canon
                    .iter()
                    .zip(out.iter())
                    .map(|(x, y)| (x - y).abs())
                    .fold(0.0f64, f64::max);
                if e > max_err[name] {
                    max_err.insert(name.into(), e);
                }
            }
        }
    } else {
        // Scaled dot-product attention: Q/K [seq,d], V [seq,dv].
        let (seq, d, dv) = (4usize, 4usize, 3usize);
        for ci in 0..4usize {
            cases += 1;
            let seed = 0xD1B5_4A32_D192_ED03u64.wrapping_add((ci as u64 + 1) * 0x211);
            let q: Vec<f64> = (0..seq * d)
                .map(|i| corpus_unit(seed, i as u64))
                .collect();
            let k: Vec<f64> = (0..seq * d)
                .map(|i| corpus_unit(seed ^ 0x55AA_33CC_0F0F_1234, i as u64))
                .collect();
            let v: Vec<f64> = (0..seq * dv)
                .map(|i| corpus_unit(seed ^ 0x1234_5678_9ABC_DEF0, i as u64))
                .collect();
            if !all_finite(&q) || !all_finite(&k) || !all_finite(&v) {
                failures.push(format!("case {ci}: non-finite canonical input"));
                continue;
            }
            input_trace.push_str(&format!("attention {seq} {d} {dv}\n"));
            for x in q.iter().chain(k.iter()).chain(v.iter()) {
                hash_push_f64(&mut input_trace, *x);
            }
            let canon = canonical_attention(&q, &k, &v, seq, d, dv);
            if !all_finite(&canon) {
                failures.push(format!("case {ci}: non-finite canonical output"));
                continue;
            }
            for x in &canon {
                hash_push_f64(&mut output_trace, *x);
            }
            let outs: [(&str, Vec<f64>); 3] = [
                ("metal_tiled_sim", metal_attention_sim(&q, &k, &v, seq, d, dv)),
                ("ane_mil_sim", ane_attention_sim(&q, &k, &v, seq, d, dv)),
                ("enc_ckks_sim", enc_attention_sim(&q, &k, &v, seq, d, dv, seed)),
            ];
            for (name, out) in outs {
                if out.len() != canon.len() || !all_finite(&out) {
                    failures.push(format!("{name}: non-finite or malformed output in case {ci}"));
                    max_err.insert(name.into(), f64::INFINITY);
                    continue;
                }
                let e = canon
                    .iter()
                    .zip(out.iter())
                    .map(|(x, y)| (x - y).abs())
                    .fold(0.0f64, f64::max);
                if e > max_err[name] {
                    max_err.insert(name.into(), e);
                }
            }
        }
    }

    let mut rows = Vec::new();
    push_substrate_rows(&mut rows, &mut max_err, &mut failures, &names, tolerance);
    let all_ok = failures.is_empty()
        && names
            .iter()
            .all(|n| max_err[*n].is_finite() && max_err[*n] <= tolerance);
    let max_obj: serde_json::Map<String, Value> = names
        .iter()
        .map(|n| (n.to_string(), json!(max_err[*n])))
        .collect();
    let input_sha = coyote::lower::sha256_hex(input_trace.as_bytes());
    let output_sha = coyote::lower::sha256_hex(output_trace.as_bytes());
    let core = attach_models(
        json!({
            "spec": "cysubstrate/0.1",
            "op": op,
            "tolerance": tolerance,
            "held": all_ok,
            "cases": cases,
            "max_abs_error": Value::Object(max_obj),
            "substrates": rows,
            "failures": failures,
            "model_note": "simulated implementations, not live Metal/ANE/CKKS execution",
            "note": "finite-corpus translation validation; receipt_body_sha256 covers this receipt before the hashes object",
        }),
        &op,
    );
    let body_sha = coyote::lower::sha256_hex(serde_json::to_string(&core).unwrap().as_bytes());
    let mut receipt = core;
    if let Some(obj) = receipt.as_object_mut() {
        obj.insert(
            "hashes".into(),
            json!({
                "canonical_input_sha256": input_sha,
                "canonical_output_sha256": output_sha,
                "receipt_body_sha256": body_sha,
            }),
        );
    }
    (all_ok, receipt)
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let flag = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let json_out = args.iter().any(|a| a == "--json");

    if let Some(op) = flag("--substrate") {
        let tolerance = match flag("--tolerance") {
            Some(v) => match v.parse::<f64>() {
                Ok(t) => t,
                Err(_) => {
                    eprintln!("✗ --tolerance must be a number");
                    return Err(2);
                }
            },
            None => SUB_MAX_TOL,
        };
        let (held, receipt) = substrate_claim(&op, tolerance);
        if json_out {
            println!("{}", serde_json::to_string_pretty(&receipt).unwrap());
        } else {
            println!("xlate substrate — {} (tolerance {})", op, tolerance);
            if let Some(e) = receipt["error"].as_str() {
                println!("  ✗ {e}");
            }
            if let Some(rows) = receipt["substrates"].as_array() {
                for r in rows {
                    let name = r["name"].as_str().unwrap_or("?");
                    let err = r["max_abs_error"].as_f64().unwrap_or(f64::NAN);
                    let ok = r["held"].as_bool().unwrap_or(false);
                    let model = receipt["models"][name].as_str().unwrap_or("");
                    println!(
                        "  {} {} · max_abs_error {:.6} · {}",
                        if ok { "✓" } else { "✗" },
                        name,
                        err,
                        model
                    );
                }
            }
            if held {
                println!("✓ pass — all substrate simulations match canonical within tolerance");
            } else {
                println!("✗ fail — substrate equivalence outside tolerance or invalid");
            }
        }
        return if held { Ok(()) } else { Err(1) };
    }

    let file = match args.first() {
        Some(f) if !f.starts_with('-') => PathBuf::from(f),
        _ => {
            eprintln!(
                "usage: coyote-apple xlate <file.cy> [--fn NAME] [--netlist proof.json] [--cases N] [--bits K] [--json]\n       coyote-apple xlate [file.cy] --substrate matmul|attention [--tolerance X] [--json]"
            );
            return Err(2);
        }
    };
    let cases = flag("--cases")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(DEFAULT_CASES);
    let bits = flag("--bits").and_then(|v| v.parse::<usize>().ok());
    if let Some(k) = bits {
        if k == 0 || k > 64 {
            eprintln!("✗ --bits must be in 1..=64");
            return Err(2);
        }
    }
    let art = flag("--netlist").map(PathBuf::from);

    let r = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let (_s, ast) =
            coyote::parser::parse_file(&file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let host = ck
            .host
            .as_ref()
            .ok_or_else(|| "no host stratum — xlate validates host functions".to_string())?;
        let nets = crate::rev_emit::netlists(&ast);

        let names: Vec<String> = match (flag("--fn"), directive(&src)?) {
            (Some(n), _) => vec![n],
            (None, Some(ns)) => ns,
            (None, None) => nets
                .iter()
                .filter_map(|n| n["name"].as_str().map(|s| s.to_string()))
                .collect(),
        };
        if names.is_empty() {
            return Err("no `rev host fn` to validate — name one with --fn or @xlate".into());
        }
        let artifact = match &art {
            Some(p) => Some(load_artifact(p)?),
            None => None,
        };

        let mut rows = Vec::new();
        let mut held = true;
        let mut vm = Vm::new(host, Vec::new(), "xlate").map_err(|e| e)?;
        for name in &names {
            let Some(f) = host.fns.iter().find(|f| f.name == *name) else {
                return Err(format!("no host function `{name}`"));
            };
            let net = if let Some(a) = &artifact {
                artifact_fn(a, name).ok_or_else(|| {
                    format!(
                        "{}: no function `{name}` in the artifact",
                        art.as_ref().unwrap().display()
                    )
                })?
            } else {
                nets.iter()
                    .find(|n| n["name"] == *name)
                    .ok_or_else(|| format!("`{name}` is not a `rev host fn`"))?
            };
            // recompute the artifact digest over its own gate list
            let mut digest_ok = true;
            if let Some(ir) = net["gates_ir"].as_array() {
                let fresh =
                    coyote::lower::sha256_hex(serde_json::to_string(ir).unwrap().as_bytes());
                if !net["netlist_sha256"].as_str().unwrap_or("").is_empty()
                    && net["netlist_sha256"].as_str() != Some(fresh.as_str())
                {
                    digest_ok = false;
                }
            }
            let mut row = validate_fn(&mut vm, host, f, net, cases, bits, artifact.is_some())?;
            row["digest_ok"] = json!(digest_ok);
            if !digest_ok {
                row["held"] = json!(false);
                row["note"] = json!("the artifact's recorded digest does not match its gate list");
            }
            held &= row["held"].as_bool().unwrap_or(false);
            rows.push(row);
        }
        if json_out {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "spec": "cyxlate/0.1",
                    "held": held,
                    "functions": rows,
                }))
                .unwrap()
            );
        } else {
            println!("xlate — {}", file.display());
            for r in &rows {
                println!("{}", one_line(r));
                if !r["held"].as_bool().unwrap_or(false) {
                    if let Some(ms) = r["mismatches"].as_array() {
                        for m in ms.iter().take(3) {
                            println!("      {m}");
                        }
                    }
                }
            }
            if held {
                println!("✓ pass — artifact refines source on every checked case");
            } else {
                println!("✗ fail — artifact and source semantics disagree");
            }
        }
        Ok(held)
    })();
    match r {
        Ok(true) => Ok(()),
        Ok(false) => Err(1),
        Err(e) => {
            eprintln!("✗ {e}");
            Err(1)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn checked(src: &str) -> (Program, Checked) {
        let ast = coyote::parser::parse(src).unwrap();
        let ck = coyote::typeck::check_all(&ast).unwrap();
        (ast, ck)
    }

    #[test]
    fn scalar_netlist_refines_the_vm() {
        let src = r#"
            // @xlate bump
            rev host fn bump(x: i64) -> i64 {
                var v = x;
                v += 3;
                v ^= 12;
                v += 5;
                return v;
            }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held, "{claim}");
        assert_eq!(claim["functions"][0]["cases"].as_u64().unwrap() >= 24, true);
    }

    #[test]
    fn struct_netlist_refines_the_vm() {
        let src = r#"
            // @xlate mix2
            struct P { x: i64, y: i64 }
            rev host fn mix2(st: P, k: i64) -> P {
                var x = st.x;
                var y = st.y;
                x += y; x ^= rotl(y, 7); x ^= k;
                y += x; y ^= ror(x, 11);
                return P { x: x, y: y };
            }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held, "{claim}");
        assert_eq!(claim["functions"][0]["compared_leaves"].as_u64().unwrap() > 0, true);
    }

    #[test]
    fn a_tampered_gate_breaks_refinement() {
        let src = r#"
            rev host fn bump(x: i64) -> i64 { var v = x; v += 7; v ^= 3; return v; }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let host = ck.host.as_ref().unwrap();
        let mut nets = crate::rev_emit::netlists(&ast);
        let net = &mut nets[0];
        let sha = net["netlist_sha256"].as_str().unwrap().to_string();
        let f = host.fns.iter().find(|f| f.name == "bump").unwrap();
        // flip the first gate into a NOT on wire 0 — a different function
        net["gates_ir"][0] = json!(["n", 0]);
        let mut vm = Vm::new(host, Vec::new(), "xlate-test").unwrap();
        let r = validate_fn(&mut vm, host, f, net, 24, None, false).unwrap();
        assert_eq!(r["held"], false, "{r}");
        let _ = sha;
    }

    #[test]
    fn no_directive_is_vacuous() {
        let src = "host fn main() -> i64 { return 0; }";
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @xlate declared");
    }

    #[test]
    fn unknown_name_fails_rather_than_skipping() {
        let src = "// @xlate nope\nhost fn main() -> i64 { return 0; }";
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(!held);
        assert_eq!(claim["functions"][0]["error"], "no such host function");
    }

    #[test]
    fn bounded_exhaustive_covers_every_low_bit_assignment() {
        let src = r#"
            rev host fn inc(x: i64) -> i64 { var v = x; v += 1; return v; }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let host = ck.host.as_ref().unwrap();
        let nets = crate::rev_emit::netlists(&ast);
        let f = host.fns.iter().find(|f| f.name == "inc").unwrap();
        let mut vm = Vm::new(host, Vec::new(), "xlate-test").unwrap();
        let r = validate_fn(&mut vm, host, f, &nets[0], 24, Some(8), false).unwrap();
        assert_eq!(r["held"], true, "{r}");
        assert_eq!(r["cases"], 256);
        assert_eq!(r["bounded_bits"], 8);
    }

    #[test]
    fn substrate_matmul_receipt_holds() {
        let (held, r) = substrate_claim("matmul", 0.05);
        assert!(held, "{r}");
        assert_eq!(r["spec"], "cysubstrate/0.1");
        assert_eq!(r["op"], "matmul");
        assert!(r["cases"].as_u64().unwrap() >= 5);
        for name in ["metal_tiled_sim", "ane_mil_sim", "enc_ckks_sim"] {
            let e = r["max_abs_error"][name].as_f64().expect("max error");
            assert!(e.is_finite() && e <= 0.05, "{name} error {e}");
        }
        assert!(r["hashes"]["canonical_input_sha256"].as_str().unwrap().len() == 64);
        assert!(r["hashes"]["receipt_body_sha256"].as_str().unwrap().len() == 64);
    }

    #[test]
    fn substrate_attention_receipt_holds() {
        let (held, r) = substrate_claim("attention", 0.05);
        assert!(held, "{r}");
        assert_eq!(r["op"], "attention");
        assert!(r["cases"].as_u64().unwrap() >= 4);
    }

    #[test]
    fn substrate_impossible_tolerance_fails_closed() {
        let (held, r) = substrate_claim("matmul", 0.0);
        assert!(!held, "{r}");
        assert_eq!(r["held"], false);
        assert!(!r["failures"].as_array().unwrap().is_empty());
        let (held_bad, r_bad) = substrate_claim("nope", 0.05);
        assert!(!held_bad, "{r_bad}");
        assert_eq!(r_bad["held"], false);
    }
}
