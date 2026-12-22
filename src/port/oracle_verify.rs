//! Legacy-oracle parity verification.
//!
//! The imported `.cy` is only allowed to exist if the lifted host program
//! and the legacy binary agree bit-for-bit on a deterministic corpus. This
//! module owns that gate:
//!
//! * **boundary vectors** — every flattened argument word is driven through
//!   `i64::MIN/MAX`, the 32-bit seams, ±1 and 0, first jointly and then as
//!   per-leaf isolates;
//! * **deterministic fuzz** — a SplitMix64 stream seeded from the function
//!   name, so the same legacy source always produces the same corpus;
//! * **exhaustive low-bit assigns** — `--bits K` enumerates the signed
//!   `K`-bit range for every leaf, capped at `2^20` total assignments.
//!
//! The oracle is a persistent child process speaking one line per call:
//!
//! ```text
//! → settle 3 100 -5 9
//! ← ok 2 12345 0
//! ```
//!
//! `n` is the number of *flattened* argument words (struct fields in
//! declaration order), and `m` is the flattened output count. A line that
//! starts with `err` declares the input outside the oracle's domain
//! (division by zero, a failed precondition) and is skipped rather than
//! counted as a mismatch — the legacy binary defines the domain.
//!
//! Any divergence fails closed: the report carries a minimized
//! counterexample and the output words that disagreed, so the operator can
//! see exactly which legacy expression to fix.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use serde_json::{json, Value};

use coyote::hostck::HProgram;
use coyote::vm::{Val, Vm};

use super::c_lifter::{lifted_field_types, CFunc, CType, Lifted};

/// Total assignment budget for the exhaustive sweep. `2^20` keeps the gate
/// under a few seconds even on a slow VM while still being a real proof of
/// the low-bit slice.
const CASE_CAP: i128 = 1 << 20;

/// How long a single oracle round-trip may take before we declare the
/// binary hung and abort the port.
const CASE_TIMEOUT: Duration = Duration::from_secs(10);

// ---------------------------------------------------------------------------
// Oracle process
// ---------------------------------------------------------------------------

struct Oracle {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<Result<String, String>>,
}

impl Oracle {
    fn spawn(path: &Path) -> Result<Self, String> {
        let mut child = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start oracle `{}`: {e}", path.display()))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "oracle stdin unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "oracle stdout unavailable".to_string())?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                match line {
                    Ok(l) => {
                        if tx.send(Ok(l)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(format!("oracle read: {e}")));
                        break;
                    }
                }
            }
            // EOF: tell the caller rather than hanging forever.
            let _ = tx.send(Err("oracle closed its stdout".to_string()));
        });
        Ok(Self {
            child,
            stdin,
            lines: rx,
        })
    }

    fn call(&mut self, fname: &str, words: &[i64], max_out: usize) -> Result<OracleReply, String> {
        let mut line = String::with_capacity(16 + words.len() * 12);
        line.push_str(fname);
        line.push(' ');
        line.push_str(&words.len().to_string());
        for w in words {
            line.push(' ');
            line.push_str(&w.to_string());
        }
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|_| self.stdin.flush())
            .map_err(|e| format!("oracle write: {e}"))?;
        let resp = match self.lines.recv_timeout(CASE_TIMEOUT) {
            Ok(Ok(l)) => l,
            Ok(Err(e)) => return Err(e),
            Err(RecvTimeoutError::Timeout) => {
                return Err(format!(
                    "oracle did not answer `{fname}` within {}s",
                    CASE_TIMEOUT.as_secs()
                ))
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err("oracle reader thread stopped".to_string())
            }
        };
        parse_reply(&resp, max_out)
    }
}

impl Drop for Oracle {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

enum OracleReply {
    Ok(Vec<i64>),
    Err,
}

fn parse_reply(line: &str, max_out: usize) -> Result<OracleReply, String> {
    let mut parts = line.split_whitespace();
    let tag = parts
        .next()
        .ok_or_else(|| "oracle replied with an empty line".to_string())?;
    match tag {
        "err" => Ok(OracleReply::Err),
        "ok" => {
            let m: usize = parts
                .next()
                .ok_or_else(|| format!("malformed oracle reply `{line}`"))?
                .parse()
                .map_err(|_| format!("malformed output count in `{line}`"))?;
            // An untrusted oracle controls `m`. Never size an allocation
            // from it: a reply like `ok 18446744073709551615` used to
            // overflow `Vec::with_capacity` and abort the whole process.
            // The lifted function has a fixed return arity, so any claim
            // above it is malformed by construction.
            if m > max_out {
                return Err(format!(
                    "oracle promised {m} output words but the function returns {max_out}: `{line}`"
                ));
            }
            let mut out = Vec::with_capacity(m);
            for _ in 0..m {
                let w = parts
                    .next()
                    .ok_or_else(|| format!("oracle promised {m} words but sent fewer: `{line}`"))?;
                let v: i64 = w
                    .parse()
                    .map_err(|_| format!("oracle sent a non-integer `{w}`"))?;
                out.push(v);
            }
            Ok(OracleReply::Ok(out))
        }
        other => Err(format!("oracle replied with unknown tag `{other}`")),
    }
}

// ---------------------------------------------------------------------------
// Shapes: flattening and rebuilding arguments
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Shape {
    Scalar,
    Struct(Vec<CType>),
}

impl Shape {
    fn words(&self) -> usize {
        match self {
            Shape::Scalar => 1,
            Shape::Struct(f) => f.len(),
        }
    }
}

fn shape_of(ty: &CType, lifted: &Lifted) -> Result<Shape, String> {
    match ty {
        CType::I64 | CType::U64 => Ok(Shape::Scalar),
        CType::Struct(name) => {
            let fields = lifted_field_types(lifted, name)
                .ok_or_else(|| format!("oracle_verify: unknown struct `{name}`"))?;
            Ok(Shape::Struct(fields))
        }
        CType::Void => Err("oracle_verify: a void argument has no representation".into()),
    }
}

fn host_struct_index(host: &HProgram, name: &str) -> Option<u32> {
    host.structs
        .iter()
        .position(|(n, _)| n == name)
        .map(|i| i as u32)
}

fn build_arg(
    host: &HProgram,
    ty: &CType,
    shape: &Shape,
    words: &[i64],
    at: &mut usize,
) -> Result<Val, String> {
    match shape {
        Shape::Scalar => {
            let w = *words
                .get(*at)
                .ok_or_else(|| "internal: argument word underflow".to_string())?;
            *at += 1;
            Ok(Val::I(w))
        }
        Shape::Struct(fields) => {
            let CType::Struct(name) = ty else {
                return Err("internal: struct shape on a scalar type".into());
            };
            let si = host_struct_index(host, name)
                .ok_or_else(|| format!("oracle_verify: struct `{name}` missing from host program"))?;
            let mut vals = Vec::with_capacity(fields.len());
            for _ in fields {
                let w = *words
                    .get(*at)
                    .ok_or_else(|| "internal: argument word underflow".to_string())?;
                *at += 1;
                vals.push(Val::I(w));
            }
            Ok(Val::St(
                si,
                std::rc::Rc::new(std::cell::RefCell::new(vals)),
            ))
        }
    }
}

fn flatten_ret(shape: &Shape, v: &Val, out: &mut Vec<i64>) -> Result<(), String> {
    match shape {
        Shape::Scalar => match v {
            Val::I(x) => {
                out.push(*x);
                Ok(())
            }
            other => Err(format!(
                "oracle_verify: scalar return produced {}",
                val_kind(other)
            )),
        },
        Shape::Struct(fields) => match v {
            Val::St(_, vals) => {
                let vals = vals.borrow();
                if vals.len() != fields.len() {
                    return Err(format!(
                        "oracle_verify: struct return has {} fields, expected {}",
                        vals.len(),
                        fields.len()
                    ));
                }
                for x in vals.iter() {
                    match x {
                        Val::I(n) => out.push(*n),
                        other => {
                            return Err(format!(
                                "oracle_verify: struct field produced {}",
                                val_kind(other)
                            ))
                        }
                    }
                }
                Ok(())
            }
            other => Err(format!(
                "oracle_verify: struct return produced {}",
                val_kind(other)
            )),
        },
    }
}

fn val_kind(v: &Val) -> &'static str {
    match v {
        Val::Unit => "unit",
        Val::I(_) => "int",
        Val::F(_) => "float",
        Val::B(_) => "bool",
        Val::S(_) => "string",
        Val::V(_) => "vector",
        Val::M(_) => "map",
        Val::St(_, _) => "struct",
        Val::En(_, _, _) => "enum",
        Val::Dfa(_) => "dfa",
        Val::T(_) => "tensor",
        Val::Ane(_) => "ane program",
        Val::Tok { .. } => "token",
        Val::Peer(_) => "peer",
        Val::Qubit(_) => "Qubit",
        Val::QReg(_, _) => "QReg",
    }
}

fn ret_shape(cf: &CFunc, lifted: &Lifted) -> Result<Shape, String> {
    match &cf.ret {
        CType::Void => Err(format!(
            "oracle_verify: `{}` returns void — a portable legacy function returns a value",
            cf.name
        )),
        t => shape_of(t, lifted),
    }
}

// ---------------------------------------------------------------------------
// Case construction
// ---------------------------------------------------------------------------

struct Prober<'a> {
    host: &'a HProgram,
    vm: &'a mut Vm,
    oracle: &'a mut Oracle,
    name: &'a str,
    args: Vec<(CType, Shape)>,
    ret: Shape,
    cases: u64,
    skipped: u64,
    max_abs_delta: u128,
}

impl<'a> Prober<'a> {
    fn check(&mut self, input: &[i64]) -> Result<Option<Divergence>, String> {
        let reply = self.oracle.call(self.name, input, self.ret.words())?;
        let expected = match reply {
            OracleReply::Err => {
                // outside the oracle's domain — skip, do not count
                self.skipped += 1;
                return Ok(None);
            }
            OracleReply::Ok(v) => v,
        };
        self.cases += 1;

        let mut at = 0usize;
        let mut args = Vec::with_capacity(self.args.len());
        for (ty, shape) in &self.args {
            args.push(build_arg(self.host, ty, shape, input, &mut at)?);
        }

        let out = match self.vm.call_fn(self.name, args) {
            Ok(v) => v,
            Err(e) => {
                // A lifted program that traps is a divergence, not a pass.
                return Ok(Some(Divergence {
                    input: input.to_vec(),
                    expected,
                    got: Vec::new(),
                    vm_error: Some(e),
                }));
            }
        };
        let mut got = Vec::with_capacity(expected.len());
        flatten_ret(&self.ret, &out, &mut got)?;

        if got.len() != expected.len() {
            let (gn, en) = (got.len(), expected.len());
            return Ok(Some(Divergence {
                input: input.to_vec(),
                expected,
                got,
                vm_error: Some(format!("output arity {gn} != oracle arity {en}")),
            }));
        }

        let mut delta: u128 = 0;
        let mut same = true;
        for (e, g) in expected.iter().zip(got.iter()) {
            if e != g {
                same = false;
            }
            let d = (*e as i128 - *g as i128).unsigned_abs();
            delta = delta.max(d);
        }
        self.max_abs_delta = self.max_abs_delta.max(delta);
        if !same {
            return Ok(Some(Divergence {
                input: input.to_vec(),
                expected,
                got,
                vm_error: None,
            }));
        }
        Ok(None)
    }

    fn still_diverges(&mut self, input: &[i64]) -> Result<bool, String> {
        Ok(self.check(input)?.is_some())
    }
}

struct Divergence {
    input: Vec<i64>,
    expected: Vec<i64>,
    got: Vec<i64>,
    vm_error: Option<String>,
}

// ---------------------------------------------------------------------------
// Vector generation
// ---------------------------------------------------------------------------

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn fnv1a(name: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

const BOUNDARY: &[i64] = &[
    0,
    1,
    -1,
    2,
    -2,
    0x7fff_ffff,
    -0x8000_0000,
    0xffff_ffff,
    -0x1_0000_0000,
    0x7fff_ffff_ffff_ffff,
    i64::MIN,
    i64::MIN + 1,
    i64::MAX - 1,
    i64::MAX,
];

/// Boundary union: joint sweeps, per-leaf isolates, and a deterministic
/// fuzz stream. Duplicates are removed so a wide struct doesn't pay twice
/// for correlated zeros.
fn boundary_vectors(words: usize, fuzz: usize, seed: u64) -> Vec<Vec<i64>> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    let mut push = |v: Vec<i64>, out: &mut Vec<Vec<i64>>| {
        if seen.insert(v.clone()) {
            out.push(v);
        }
    };

    push(vec![0; words], &mut out);
    for &b in BOUNDARY {
        push(vec![b; words], &mut out);
    }
    for i in 0..words {
        for &b in BOUNDARY {
            let mut v = vec![0; words];
            v[i] = b;
            push(v, &mut out);
        }
    }
    // mixed sign seams: alternate extremes across leaves
    for i in 0..words {
        let mut v = vec![0; words];
        for (j, w) in v.iter_mut().enumerate() {
            *w = if (i + j) % 2 == 0 { i64::MAX } else { i64::MIN };
        }
        push(v, &mut out);
    }

    let mut state = seed | 1;
    for _ in 0..fuzz {
        let mut v = Vec::with_capacity(words);
        for _ in 0..words {
            v.push(splitmix(&mut state) as i64);
        }
        push(v, &mut out);
    }
    out
}

/// Enumerate the signed `bits`-bit range for every leaf. The cartesian
/// product is bounded by `CASE_CAP`; the caller has already checked that
/// it fits. Returns the number of assignments visited.
fn exhaustive<F>(words: usize, bits: usize, mut f: F) -> Result<u64, String>
where
    F: FnMut(&[i64]) -> Result<bool, String>,
{
    if words == 0 {
        return Ok(0);
    }
    if bits == 0 {
        return Ok(0);
    }
    if bits >= 64 {
        return Err("--bits must be < 64 for an exhaustive sweep".into());
    }
    let lo: i64 = -(1i64 << (bits - 1));
    let hi: i64 = (1i64 << (bits - 1)) - 1;
    let n = (hi as i128 - lo as i128 + 1) as u64;
    let mut counter = vec![0u64; words];
    let mut visited: u64 = 0;
    loop {
        let input: Vec<i64> = counter
            .iter()
            .map(|&c| lo.wrapping_add(c as i64))
            .collect();
        let keep_going = f(&input)?;
        visited += 1;
        if !keep_going {
            break;
        }
        // odometer, last leaf fastest so related inputs stay adjacent
        let mut i = 0;
        loop {
            if i == words {
                return Ok(visited);
            }
            counter[i] += 1;
            if counter[i] < n {
                break;
            }
            counter[i] = 0;
            i += 1;
        }
    }
    Ok(visited)
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

pub fn verify_function(
    host: &HProgram,
    vm: &mut Vm,
    cf: &CFunc,
    lifted: &Lifted,
    name: &str,
    oracle_path: &Path,
    bits: usize,
    cases: usize,
) -> Result<Value, String> {
    let mut args = Vec::with_capacity(cf.params.len());
    let mut words = 0usize;
    for p in &cf.params {
        let shape = shape_of(&p.ty, lifted)?;
        words += shape.words();
        args.push((p.ty.clone(), shape));
    }
    if words == 0 {
        return Err(format!(
            "`{}` takes no arguments — a constant function is not a useful port",
            cf.name
        ));
    }
    let ret = ret_shape(cf, lifted)?;

    // refuse an exhaustive request that cannot be met honestly
    let mut bounded_bits = 0usize;
    if bits > 0 {
        if bits >= 64 {
            return Err(format!(
                "`{}`: --bits {bits} is not an exhaustive slice (use 1..=63)",
                cf.name
            ));
        }
        let per_leaf = 1i128 << bits;
        let product = per_leaf.pow(words as u32);
        if product > CASE_CAP {
            return Err(format!(
                "`{}`: exhaustive {bits}-bit sweep over {words} leaves is {product} cases \
                 (cap {CASE_CAP}) — lower --bits or split the struct",
                cf.name
            ));
        }
        bounded_bits = bits;
    }

    let mut oracle = Oracle::spawn(oracle_path)?;
    let mut prober = Prober {
        host,
        vm,
        oracle: &mut oracle,
        name,
        args,
        ret,
        cases: 0,
        skipped: 0,
        max_abs_delta: 0,
    };

    let seed = fnv1a(name);
    let vectors = boundary_vectors(words, cases.max(1), seed);
    let mut failure: Option<Divergence> = None;
    for v in &vectors {
        if let Some(d) = prober.check(v)? {
            failure = Some(d);
            break;
        }
    }

    if failure.is_none() && bits > 0 {
        exhaustive(words, bits, |input| {
            if let Some(d) = prober.check(input)? {
                failure = Some(d);
                return Ok(false);
            }
            Ok(true)
        })?;
    }

    // A port is a parity claim. If the oracle declared every probe out
    // of domain, nothing was compared and `max|Δ| = 0` is vacuous.
    // Fail closed instead of certifying an empty corpus.
    if prober.cases == 0 {
        return Err(format!(
            "`{}`: oracle declared all {} probes out of domain — no parity evidence \
             ({} skipped). Refusing a vacuous port; widen the oracle's domain or \
             provide an in-domain corpus.",
            cf.name,
            prober.cases + prober.skipped,
            prober.skipped
        ));
    }

    if let Some(mut d) = failure {
        // minimize the counterexample: greedily zero the most significant
        // words, keeping the divergence alive. This is delta debugging on
        // the input, and it is what turns a 64-bit hash into an expression
        // the operator can reason about.
        let mut minimized = d.input.clone();
        for i in 0..minimized.len() {
            if minimized[i] == 0 {
                continue;
            }
            let saved = minimized[i];
            minimized[i] = 0;
            if prober.still_diverges(&minimized)? == false {
                // dropping it masked the bug — try halving instead
                minimized[i] = saved / 2;
                if minimized[i] == 0 || prober.still_diverges(&minimized)? == false {
                    minimized[i] = saved;
                }
            }
        }
        d.input = minimized;
        let counter = format_case(&cf.name, &d, &prober.shape_names());
        let bisection = describe_divergence(&d, &prober.ret, cf);
        return Ok(json!({
            "name": cf.name,
            "params": prober.param_reprs(),
            "ret": cf.ret.show(),
            "expected_words": d.expected.len(),
            "cases": prober.cases,
            "skipped": prober.skipped,
            "bounded_bits": bounded_bits,
            "max_abs_delta": clamp_u128(prober.max_abs_delta),
            "held": false,
            "counterexample": counter,
            "bisection": bisection,
            "expected": d.expected,
            "got": d.got,
            "vm_error": d.vm_error,
        }));
    }

    Ok(json!({
        "name": cf.name,
        "params": prober.param_reprs(),
        "ret": cf.ret.show(),
        "output_words": prober.ret.words(),
        "cases": prober.cases,
        "skipped": prober.skipped,
        "bounded_bits": bounded_bits,
        "max_abs_delta": 0,
        "held": true,
    }))
}

impl<'a> Prober<'a> {
    fn shape_names(&self) -> Vec<(String, &'static str)> {
        self.args
            .iter()
            .map(|(ty, _)| (ty.show(), "arg"))
            .collect()
    }

    fn param_reprs(&self) -> Vec<Value> {
        self.args
            .iter()
            .map(|(ty, shape)| {
                json!({
                    "type": ty.show(),
                    "words": shape.words(),
                })
            })
            .collect()
    }
}

fn clamp_u128(v: u128) -> u64 {
    if v > u64::MAX as u128 {
        u64::MAX
    } else {
        v as u64
    }
}

fn format_case(name: &str, d: &Divergence, params: &[(String, &'static str)]) -> String {
    let mut s = String::new();
    s.push_str(name);
    s.push('(');
    let mut idx = 0usize;
    for (i, (ty, _)) in params.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        // we do not know field boundaries here without the shapes; print
        // raw words grouped per parameter type
        let _ = ty;
        let w = *d.input.get(idx).unwrap_or(&0);
        s.push_str(&w.to_string());
        idx += 1;
    }
    // append any remaining flattened words
    while idx < d.input.len() {
        s.push_str(", ");
        s.push_str(&d.input[idx].to_string());
        idx += 1;
    }
    s.push(')');
    s
}

fn describe_divergence(d: &Divergence, ret: &Shape, cf: &CFunc) -> String {
    let mut parts = Vec::new();
    if let Some(e) = &d.vm_error {
        parts.push(format!("the lifted program failed: {e}"));
    }
    match ret {
        Shape::Struct(fields) => {
            for (i, ty) in fields.iter().enumerate() {
                let e = d.expected.get(i).copied();
                let g = d.got.get(i).copied();
                if e != g {
                    let name = match cf.ret {
                        CType::Struct(ref s) => s.clone(),
                        _ => "?".into(),
                    };
                    parts.push(format!(
                        "return field {name}.{i} ({}): oracle {}, lifted {}",
                        ty.show(),
                        e.map(|x| x.to_string()).unwrap_or_else(|| "—".into()),
                        g.map(|x| x.to_string()).unwrap_or_else(|| "—".into()),
                    ));
                }
            }
        }
        Shape::Scalar => {
            let e = d.expected.first().copied();
            let g = d.got.first().copied();
            if e != g {
                parts.push(format!(
                    "return value: oracle {}, lifted {}",
                    e.map(|x| x.to_string()).unwrap_or_else(|| "—".into()),
                    g.map(|x| x.to_string()).unwrap_or_else(|| "—".into()),
                ));
            }
        }
    }
    if parts.is_empty() {
        "the programs disagree on the minimized input".to_string()
    } else {
        parts.join("; ")
    }
}
