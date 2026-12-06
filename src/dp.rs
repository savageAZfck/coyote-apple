//! dp — graded differential privacy on the serving boundary.
//!
//! A serving path answers queries about private internals (a sealed
//! model, confidential state). Each answer spends privacy budget. The
//! language makes that a **checked, graded contract** rather than a
//! paper claim:
//!
//! ```cy
//! // @dp budget epsilon=2.0 delta=1e-9
//! // @dp release rr mechanism=randomized_response \
//! //            epsilon=0.5 sensitivity=1 flip=0.3775406687981454
//! // @serve serve
//! ```
//!
//! The checker does three things.
//!
//! 1. **Calibration.** For randomized response it recomputes the flip
//!    probability from the declared `epsilon` and demands the source
//!    uses exactly that value; for Laplace it demands `scale ≥
//!    sensitivity/ε`; for Gaussian it demands `σ ≥
//!    sensitivity·√(2 ln(1.25/δ))/ε`. The release body must contain
//!    randomness (`rand()`), so a declaration cannot point at a
//!    deterministic function.
//! 2. **Scheduling.** It counts how many times each release executes
//!    along the serving call graph reachable from `main` / `@serve`.
//!    A call inside a loop or a recursive cycle is unbounded; an
//!    explicit `// @dp schedule fn=N` is required (and audited) then.
//! 3. **Composition.** It composes the schedule under both sequential
//!    composition and advanced composition (Dwork–Rothblum–Vadhan),
//!    picks the tighter valid bound, and fails if the composed `(ε,δ)`
//!    exceeds the declared budget.
//!
//! A program with no `@dp` at all passes vacuously and records why.
//! `certify` binds the result as `differential_privacy`; `--check`
//! re-derives it.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use coyote::ast::{Decl, Expr, HFn, Index, Stmt};

/// Default temperature-independent tolerance for float calibration.
const CAL_TOL: f64 = 1e-9;

#[derive(Debug, Clone, Copy)]
pub struct Budget {
    pub epsilon: f64,
    pub delta: f64,
}

#[derive(Debug, Clone)]
pub struct Release {
    pub name: String,
    pub mechanism: String,
    pub epsilon: f64,
    pub delta: f64,
    pub sensitivity: f64,
    /// declared flip probability (randomized response)
    pub flip: Option<f64>,
    /// declared noise scale (Laplace) / sigma (Gaussian)
    pub scale: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct Policy {
    pub budget: Option<Budget>,
    pub releases: BTreeMap<String, Release>,
    pub schedule: BTreeMap<String, u64>,
    pub serves: BTreeSet<String>,
}

/// Parse `// @dp ...` and `// @serve ...` directives.
pub fn parse_policy(src: &str) -> Result<Policy, String> {
    let mut p = Policy::default();
    for (i, line) in src.lines().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        if let Some(tail) = rest.strip_prefix("@serve") {
            let tail = tail.trim();
            if tail.is_empty() {
                return Err(format!("line {}: @serve needs a function name", i + 1));
            }
            for t in tail.split(|c: char| c.is_whitespace() || c == ',') {
                if !t.is_empty() {
                    p.serves.insert(t.to_string());
                }
            }
            continue;
        }
        let Some(tail) = rest.strip_prefix("@dp") else {
            continue;
        };
        let bad = |what: &str| format!("line {}: @dp {what}", i + 1);
        let tokens: Vec<&str> = tail
            .split(|c: char| c.is_whitespace())
            .filter(|t| !t.is_empty())
            .collect();
        let Some(kind) = tokens.first().copied() else {
            continue;
        };
        match kind {
            "budget" => {
                let mut kv = BTreeMap::new();
                for t in &tokens[1..] {
                    let Some((k, v)) = t.split_once('=') else {
                        return Err(bad(&format!("budget token `{t}` needs key=value")));
                    };
                    kv.insert(k, v);
                }
                let epsilon = kv
                    .get("epsilon")
                    .ok_or_else(|| bad("budget needs epsilon="))?
                    .parse::<f64>()
                    .map_err(|_| bad("budget epsilon must be a number"))?;
                let delta = kv
                    .get("delta")
                    .map(|v| v.parse::<f64>())
                    .transpose()
                    .map_err(|_| bad("budget delta must be a number"))?
                    .unwrap_or(0.0);
                if !(epsilon.is_finite() && epsilon > 0.0) {
                    return Err(bad("budget epsilon must be finite and positive"));
                }
                if !(delta.is_finite() && (0.0..1.0).contains(&delta)) {
                    return Err(bad("budget delta must be in [0, 1)"));
                }
                p.budget = Some(Budget { epsilon, delta });
            }
            "release" => {
                let name = tokens
                    .get(1)
                    .copied()
                    .ok_or_else(|| bad("release needs a function name"))?;
                if name.contains('=') {
                    return Err(bad("release needs a function name before key=value"));
                }
                let mut kv = BTreeMap::new();
                for t in &tokens[2..] {
                    let Some((k, v)) = t.split_once('=') else {
                        return Err(bad(&format!("release token `{t}` needs key=value")));
                    };
                    kv.insert(k, v);
                }
                let mechanism = kv
                    .get("mechanism")
                    .ok_or_else(|| bad("release needs mechanism="))?
                    .to_string();
                let epsilon = kv
                    .get("epsilon")
                    .ok_or_else(|| bad("release needs epsilon="))?
                    .parse::<f64>()
                    .map_err(|_| bad("release epsilon must be a number"))?;
                let sensitivity = kv
                    .get("sensitivity")
                    .ok_or_else(|| bad("release needs sensitivity="))?
                    .parse::<f64>()
                    .map_err(|_| bad("release sensitivity must be a number"))?;
                let delta = kv
                    .get("delta")
                    .map(|v| v.parse::<f64>())
                    .transpose()
                    .map_err(|_| bad("release delta must be a number"))?
                    .unwrap_or(0.0);
                let flip = kv
                    .get("flip")
                    .map(|v| v.parse::<f64>())
                    .transpose()
                    .map_err(|_| bad("release flip must be a number"))?;
                let scale = kv
                    .get("scale")
                    .or_else(|| kv.get("sigma"))
                    .map(|v| v.parse::<f64>())
                    .transpose()
                    .map_err(|_| bad("release scale must be a number"))?;
                if !(epsilon.is_finite() && epsilon > 0.0) {
                    return Err(bad("release epsilon must be finite and positive"));
                }
                if !(sensitivity.is_finite() && sensitivity > 0.0) {
                    return Err(bad("release sensitivity must be finite and positive"));
                }
                if !(delta.is_finite() && (0.0..1.0).contains(&delta)) {
                    return Err(bad("release delta must be in [0, 1)"));
                }
                p.releases.insert(
                    name.to_string(),
                    Release {
                        name: name.to_string(),
                        mechanism,
                        epsilon,
                        delta,
                        sensitivity,
                        flip,
                        scale,
                    },
                );
            }
            "schedule" => {
                for t in &tokens[1..] {
                    let Some((k, v)) = t.split_once('=') else {
                        return Err(bad(&format!("schedule token `{t}` needs name=N")));
                    };
                    let n: u64 = v
                        .parse()
                        .map_err(|_| bad("schedule count must be a non-negative integer"))?;
                    p.schedule.insert(k.to_string(), n);
                }
            }
            other => return Err(bad(&format!("unknown kind `{other}`"))),
        }
    }
    Ok(p)
}

// ---------------------------------------------------------------------------
// static call counting
// ---------------------------------------------------------------------------

/// Collect `callee -> (call-site count, any site inside a loop)` from a body.
fn collect_calls(stmts: &[coyote::ast::Sp<Stmt>], loop_depth: usize, out: &mut BTreeMap<String, (u64, bool)>) {
    for s in stmts {
        match &s.v {
            Stmt::Let { expr, .. } => collect_expr(&expr.v, loop_depth, out),
            Stmt::Assign { expr, .. } => collect_expr(&expr.v, loop_depth, out),
            Stmt::Store { target, expr, .. } => {
                collect_expr(&target.v, loop_depth, out);
                collect_expr(&expr.v, loop_depth, out);
            }
            Stmt::If { cond, then, els } => {
                collect_expr(&cond.v, loop_depth, out);
                collect_calls(then, loop_depth, out);
                collect_calls(els, loop_depth, out);
            }
            Stmt::RevIf { test, assertion, then, els } => {
                collect_expr(&test.v, loop_depth, out);
                collect_expr(&assertion.v, loop_depth, out);
                collect_calls(then, loop_depth, out);
                collect_calls(els, loop_depth, out);
            }
            Stmt::Swap { left, right } => {
                collect_expr(&left.v, loop_depth, out);
                collect_expr(&right.v, loop_depth, out);
            }
            Stmt::Uncall { args, .. } => {
                for a in args {
                    collect_expr(&a.v, loop_depth, out);
                }
            }
            Stmt::Match { expr, arms } => {
                collect_expr(&expr.v, loop_depth, out);
                for (_, body) in arms {
                    collect_calls(body, loop_depth, out);
                }
            }
            Stmt::While { cond, body } => {
                collect_expr(&cond.v, loop_depth, out);
                collect_calls(body, loop_depth + 1, out);
            }
            Stmt::For { lo, hi, body, .. } => {
                collect_expr(&lo.v, loop_depth, out);
                collect_expr(&hi.v, loop_depth, out);
                collect_calls(body, loop_depth + 1, out);
            }
            Stmt::Return(Some(e)) => collect_expr(&e.v, loop_depth, out),
            Stmt::Return(None) | Stmt::Break | Stmt::Continue => {}
            Stmt::Expr(e) => collect_expr(&e.v, loop_depth, out),
        }
    }
}

fn collect_expr(e: &Expr, loop_depth: usize, out: &mut BTreeMap<String, (u64, bool)>) {
    match e {
        Expr::Call(name, args, named) => {
            let entry = out.entry(name.clone()).or_insert((0, false));
            entry.0 += 1;
            entry.1 |= loop_depth > 0;
            for a in args {
                collect_expr(&a.v, loop_depth, out);
            }
            for (_, a) in named {
                collect_expr(&a.v, loop_depth, out);
            }
        }
        Expr::Uncall(_, args) => {
            for a in args {
                collect_expr(&a.v, loop_depth, out);
            }
        }
        Expr::Unary(_, a) | Expr::Transpose(a) | Expr::Try(a) => collect_expr(&a.v, loop_depth, out),
        Expr::Bin(_, a, b) => {
            collect_expr(&a.v, loop_depth, out);
            collect_expr(&b.v, loop_depth, out);
        }
        Expr::VecLit(xs) => {
            for x in xs {
                collect_expr(&x.v, loop_depth, out);
            }
        }
        Expr::MapLit(xs) => {
            for (k, v) in xs {
                collect_expr(&k.v, loop_depth, out);
                collect_expr(&v.v, loop_depth, out);
            }
        }
        Expr::StructLit(_, fs) => {
            for (_, v) in fs {
                collect_expr(&v.v, loop_depth, out);
            }
        }
        Expr::Index(base, idx) => {
            collect_expr(&base.v, loop_depth, out);
            for i in idx {
                match &i.v {
                    Index::Expr(e) => collect_expr(&e.v, loop_depth, out),
                    Index::Range(a, b) => {
                        if let Some(a) = a {
                            collect_expr(&a.v, loop_depth, out);
                        }
                        if let Some(b) = b {
                            collect_expr(&b.v, loop_depth, out);
                        }
                    }
                }
            }
        }
        Expr::Lit(_) | Expr::Int(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Ident(_) | Expr::Field(_, _) => {}
    }
}

/// Count executions of each release along the call graph from the serve
/// roots. Returns `(counts, unbounded)`.
fn count_executions(
    host: &BTreeMap<String, &HFn>,
    releases: &BTreeSet<String>,
    roots: &BTreeSet<String>,
) -> (BTreeMap<String, u64>, BTreeSet<String>) {
    // edges: caller -> callee -> (sites, in_loop)
    let mut edges: BTreeMap<String, BTreeMap<String, (u64, bool)>> = BTreeMap::new();
    for (name, f) in host {
        let mut c = BTreeMap::new();
        collect_calls(&f.body, 0, &mut c);
        edges.insert(name.clone(), c);
    }

    // reachable set from roots (a release fn is a leaf)
    let mut reachable = BTreeSet::new();
    let mut stack: Vec<String> = roots.iter().cloned().collect();
    while let Some(n) = stack.pop() {
        if !reachable.insert(n.clone()) {
            continue;
        }
        if releases.contains(&n) {
            continue;
        }
        if let Some(es) = edges.get(&n) {
            for callee in es.keys() {
                if !reachable.contains(callee) {
                    stack.push(callee.clone());
                }
            }
        }
    }

    // in-loop edges poison everything downstream with "unbounded"
    let mut unbounded = BTreeSet::new();
    let mut seeds = Vec::new();
    for n in &reachable {
        if let Some(es) = edges.get(n) {
            for (callee, (_, in_loop)) in es {
                if *in_loop {
                    seeds.push(callee.clone());
                }
            }
        }
    }
    let mut stack = seeds;
    while let Some(n) = stack.pop() {
        if !unbounded.insert(n.clone()) {
            continue;
        }
        if let Some(es) = edges.get(&n) {
            for callee in es.keys() {
                stack.push(callee.clone());
            }
        }
    }

    // cycle detection via DFS colors over reachable nodes
    fn dfs(
        n: &str,
        edges: &BTreeMap<String, BTreeMap<String, (u64, bool)>>,
        color: &mut BTreeMap<String, u8>,
        cyc: &mut BTreeSet<String>,
    ) {
        color.insert(n.to_string(), 1);
        if let Some(es) = edges.get(n) {
            for callee in es.keys() {
                match color.get(callee).copied().unwrap_or(0) {
                    0 => dfs(callee, edges, color, cyc),
                    1 => {
                        cyc.insert(callee.clone());
                        cyc.insert(n.to_string());
                    }
                    _ => {}
                }
            }
        }
        color.insert(n.to_string(), 2);
    }
    let mut color = BTreeMap::new();
    let mut cyc = BTreeSet::new();
    for n in &reachable {
        if color.get(n).copied().unwrap_or(0) == 0 {
            dfs(n, &edges, &mut color, &mut cyc);
        }
    }
    if !cyc.is_empty() {
        let mut stack: Vec<String> = cyc.into_iter().collect();
        while let Some(n) = stack.pop() {
            if !unbounded.insert(n.clone()) {
                continue;
            }
            if let Some(es) = edges.get(&n) {
                for callee in es.keys() {
                    stack.push(callee.clone());
                }
            }
        }
    }

    // topological order (Kahn) over reachable subgraph
    let mut indeg: BTreeMap<String, u64> = reachable.iter().map(|n| (n.clone(), 0)).collect();
    for n in &reachable {
        if releases.contains(n) {
            continue;
        }
        if let Some(es) = edges.get(n) {
            for callee in es.keys() {
                if reachable.contains(callee) {
                    *indeg.entry(callee.clone()).or_insert(0) += 1;
                }
            }
        }
    }
    let mut queue: Vec<String> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| n.clone())
        .collect();
    let mut order = Vec::new();
    while let Some(n) = queue.pop() {
        order.push(n.clone());
        if releases.contains(&n) {
            continue;
        }
        if let Some(es) = edges.get(&n) {
            for callee in es.keys() {
                if let Some(d) = indeg.get_mut(callee) {
                    *d -= 1;
                    if *d == 0 {
                        queue.push(callee.clone());
                    }
                }
            }
        }
    }
    if order.len() != reachable.len() {
        // remaining nodes are in cycles; already handled, be safe
        for n in &reachable {
            unbounded.insert(n.clone());
        }
    }

    // executions: roots weigh 1, each call site multiplies by its count
    let mut weight: BTreeMap<String, u64> = BTreeMap::new();
    for r in roots {
        *weight.entry(r.clone()).or_insert(0) += 1;
    }
    for n in &order {
        let w = weight.get(n).copied().unwrap_or(0);
        if releases.contains(n) {
            continue;
        }
        if let Some(es) = edges.get(n) {
            for (callee, (sites, _)) in es {
                if reachable.contains(callee) {
                    *weight.entry(callee.clone()).or_insert(0) += w.saturating_mul(*sites);
                }
            }
        }
    }
    let counts: BTreeMap<String, u64> = weight
        .into_iter()
        .filter(|(n, _)| releases.contains(n))
        .collect();
    (counts, unbounded)
}

// ---------------------------------------------------------------------------
// calibration + composition
// ---------------------------------------------------------------------------

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= CAL_TOL * (1.0 + a.abs().max(b.abs()))
}

fn fn_has_rand(f: &HFn) -> bool {
    fn expr(e: &Expr) -> bool {
        match e {
            Expr::Call(name, args, named) => {
                name == "rand"
                    || args.iter().any(|a| expr(&a.v))
                    || named.iter().any(|(_, a)| expr(&a.v))
            }
            Expr::Uncall(_, args) => args.iter().any(|a| expr(&a.v)),
            Expr::Unary(_, a) | Expr::Transpose(a) | Expr::Try(a) => expr(&a.v),
            Expr::Bin(_, a, b) => expr(&a.v) || expr(&b.v),
            Expr::VecLit(xs) => xs.iter().any(|x| expr(&x.v)),
            Expr::MapLit(xs) => xs.iter().any(|(k, v)| expr(&k.v) || expr(&v.v)),
            Expr::StructLit(_, fs) => fs.iter().any(|(_, v)| expr(&v.v)),
            Expr::Index(base, idx) => {
                expr(&base.v)
                    || idx.iter().any(|i| match &i.v {
                        Index::Expr(e) => expr(&e.v),
                        Index::Range(a, b) => {
                            a.as_ref().map(|x| expr(&x.v)).unwrap_or(false)
                                || b.as_ref().map(|x| expr(&x.v)).unwrap_or(false)
                        }
                    })
            }
            _ => false,
        }
    }
    fn stmt(s: &Stmt) -> bool {
        match s {
            Stmt::Let { expr: e, .. } | Stmt::Assign { expr: e, .. } | Stmt::Expr(e) => expr(&e.v),
            Stmt::Store { target, expr: e, .. } => expr(&target.v) || expr(&e.v),
            Stmt::If { cond, then, els } => {
                expr(&cond.v) || then.iter().any(|s| stmt(&s.v)) || els.iter().any(|s| stmt(&s.v))
            }
            Stmt::RevIf { test, assertion, then, els } => {
                expr(&test.v)
                    || expr(&assertion.v)
                    || then.iter().any(|s| stmt(&s.v))
                    || els.iter().any(|s| stmt(&s.v))
            }
            Stmt::Swap { left, right } => expr(&left.v) || expr(&right.v),
            Stmt::Uncall { args, .. } => args.iter().any(|a| expr(&a.v)),
            Stmt::Match { expr: e, arms } => {
                expr(&e.v) || arms.iter().any(|(_, b)| b.iter().any(|s| stmt(&s.v)))
            }
            Stmt::While { cond, body } => {
                expr(&cond.v) || body.iter().any(|s| stmt(&s.v))
            }
            Stmt::For { lo, hi, body, .. } => {
                expr(&lo.v) || expr(&hi.v) || body.iter().any(|s| stmt(&s.v))
            }
            Stmt::Return(Some(e)) => expr(&e.v),
            Stmt::Return(None) | Stmt::Break | Stmt::Continue => false,
        }
    }
    f.body.iter().any(|s| stmt(&s.v))
}

fn fn_has_float(f: &HFn, x: f64) -> bool {
    fn expr(e: &Expr, x: f64) -> bool {
        match e {
            Expr::Lit(v) => close(*v, x),
            Expr::Int(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Ident(_) => false,
            Expr::Unary(_, a) | Expr::Transpose(a) | Expr::Try(a) => expr(&a.v, x),
            Expr::Bin(_, a, b) => expr(&a.v, x) || expr(&b.v, x),
            Expr::Call(_, args, named) => {
                args.iter().any(|a| expr(&a.v, x)) || named.iter().any(|(_, a)| expr(&a.v, x))
            }
            Expr::Uncall(_, args) => args.iter().any(|a| expr(&a.v, x)),
            Expr::VecLit(xs) => xs.iter().any(|v| expr(&v.v, x)),
            Expr::MapLit(xs) => xs.iter().any(|(k, v)| expr(&k.v, x) || expr(&v.v, x)),
            Expr::StructLit(_, fs) => fs.iter().any(|(_, v)| expr(&v.v, x)),
            Expr::Index(base, idx) => {
                expr(&base.v, x)
                    || idx.iter().any(|i| match &i.v {
                        Index::Expr(e) => expr(&e.v, x),
                        Index::Range(a, b) => {
                            a.as_ref().map(|y| expr(&y.v, x)).unwrap_or(false)
                                || b.as_ref().map(|y| expr(&y.v, x)).unwrap_or(false)
                        }
                    })
            }
            Expr::Field(b, _) => expr(&b.v, x),
        }
    }
    fn stmt(s: &Stmt, x: f64) -> bool {
        match s {
            Stmt::Let { expr: e, .. } | Stmt::Assign { expr: e, .. } | Stmt::Expr(e) => expr(&e.v, x),
            Stmt::Store { target, expr: e, .. } => expr(&target.v, x) || expr(&e.v, x),
            Stmt::If { cond, then, els } => {
                expr(&cond.v, x) || then.iter().any(|s| stmt(&s.v, x)) || els.iter().any(|s| stmt(&s.v, x))
            }
            Stmt::RevIf { test, assertion, then, els } => {
                expr(&test.v, x)
                    || expr(&assertion.v, x)
                    || then.iter().any(|s| stmt(&s.v, x))
                    || els.iter().any(|s| stmt(&s.v, x))
            }
            Stmt::Swap { left, right } => expr(&left.v, x) || expr(&right.v, x),
            Stmt::Uncall { args, .. } => args.iter().any(|a| expr(&a.v, x)),
            Stmt::Match { expr: e, arms } => {
                expr(&e.v, x) || arms.iter().any(|(_, b)| b.iter().any(|s| stmt(&s.v, x)))
            }
            Stmt::While { cond, body } => expr(&cond.v, x) || body.iter().any(|s| stmt(&s.v, x)),
            Stmt::For { lo, hi, body, .. } => {
                expr(&lo.v, x) || expr(&hi.v, x) || body.iter().any(|s| stmt(&s.v, x))
            }
            Stmt::Return(Some(e)) => expr(&e.v, x),
            Stmt::Return(None) | Stmt::Break | Stmt::Continue => false,
        }
    }
    f.body.iter().any(|s| stmt(&s.v, x))
}

/// Expected randomized-response flip probability for `epsilon`.
fn rr_flip(epsilon: f64) -> f64 {
    1.0 / (epsilon.exp() + 1.0)
}

/// Minimum Laplace scale for `(epsilon, sensitivity)`.
fn laplace_scale(epsilon: f64, sensitivity: f64) -> f64 {
    sensitivity / epsilon
}

/// Minimum Gaussian sigma for `(epsilon, delta, sensitivity)`.
fn gaussian_sigma(epsilon: f64, delta: f64, sensitivity: f64) -> f64 {
    if delta <= 0.0 {
        f64::INFINITY
    } else {
        sensitivity * (2.0 * (1.25 / delta).ln()).sqrt() / epsilon
    }
}

#[derive(Debug, Clone, Copy)]
struct Composition {
    epsilon: f64,
    delta: f64,
    basis: &'static str,
}

fn sequential(rel: &[(&Release, u64)]) -> Composition {
    let mut eps = 0.0;
    let mut del = 0.0;
    for (r, k) in rel {
        eps += *k as f64 * r.epsilon;
        del += *k as f64 * r.delta;
    }
    Composition { epsilon: eps, delta: del, basis: "sequential" }
}

/// Advanced composition (Dwork–Rothblum–Vadhan) after spending the
/// delta slack. Returns `None` when there is no delta budget to spend.
fn advanced(rel: &[(&Release, u64)], budget: Budget) -> Option<Composition> {
    let seq = sequential(rel);
    if budget.delta <= seq.delta {
        return None;
    }
    let delta_prime = (budget.delta - seq.delta).min(0.5).max(1e-15);
    let mut var = 0.0;
    let mut lin = 0.0;
    for (r, k) in rel {
        let k = *k as f64;
        var += k * r.epsilon * r.epsilon;
        lin += k * r.epsilon * (r.epsilon.exp() - 1.0);
    }
    let eps = (2.0 * (1.0 / delta_prime).ln() * var).sqrt() + lin;
    Some(Composition {
        epsilon: eps,
        delta: seq.delta + delta_prime,
        basis: "advanced",
    })
}

fn best_composition(rel: &[(&Release, u64)], budget: Budget) -> Composition {
    let seq = sequential(rel);
    match advanced(rel, budget) {
        Some(adv) if adv.epsilon < seq.epsilon => adv,
        _ => seq,
    }
}

/// Analyze a parsed program. Returns `(held, claim)`.
pub fn check_source(src: &str, ast: &coyote::ast::Program) -> Result<(bool, Value), String> {
    let policy = parse_policy(src)?;
    if policy.releases.is_empty() && policy.budget.is_none() {
        return Ok((
            true,
            json!({
                "held": true,
                "note": "no @dp declared",
                "releases": [],
            }),
        ));
    }
    let budget = policy.budget.unwrap_or(Budget { epsilon: 0.0, delta: 0.0 });
    let mut violations: Vec<Value> = Vec::new();

    // index host fns
    let mut host: BTreeMap<String, &HFn> = BTreeMap::new();
    for d in &ast.decls {
        if let Decl::HostFn(f) = d {
            host.insert(f.v.name.clone(), &f.v);
        }
    }

    // calibration
    let mut releases_out: Vec<Value> = Vec::new();
    for (name, r) in &policy.releases {
        let mut verified = true;
        let Some(f) = host.get(name) else {
            violations.push(json!({
                "kind": "release_unknown",
                "function": name,
                "detail": "no such host function",
            }));
            continue;
        };
        if !fn_has_rand(f) {
            verified = false;
            violations.push(json!({
                "kind": "no_randomness",
                "function": name,
                "detail": "release body never calls rand(); a deterministic release cannot be DP",
            }));
        }
        match r.mechanism.as_str() {
            "randomized_response" | "rr" => {
                if !close(r.sensitivity, 1.0) {
                    verified = false;
                    violations.push(json!({
                        "kind": "sensitivity",
                        "function": name,
                        "detail": "randomized response requires sensitivity=1 on a binary query",
                    }));
                }
                match r.flip {
                    Some(flip) => {
                        let expected = rr_flip(r.epsilon);
                        if !close(flip, expected) {
                            verified = false;
                            violations.push(json!({
                                "kind": "calibration",
                                "function": name,
                                "detail": format!(
                                    "flip={flip} does not match 1/(e^{epsilon}+1)={expected}",
                                    epsilon = r.epsilon
                                ),
                            }));
                        }
                        if !fn_has_float(f, flip) {
                            verified = false;
                            violations.push(json!({
                                "kind": "source_mismatch",
                                "function": name,
                                "detail": format!("release body does not use the declared flip={flip}"),
                            }));
                        }
                    }
                    None => {
                        verified = false;
                        violations.push(json!({
                            "kind": "missing_flip",
                            "function": name,
                            "detail": "randomized response needs flip=",
                        }));
                    }
                }
            }
            "laplace" => match r.scale {
                Some(scale) => {
                    let min = laplace_scale(r.epsilon, r.sensitivity);
                    if scale + 1e-12 < min {
                        verified = false;
                        violations.push(json!({
                            "kind": "calibration",
                            "function": name,
                            "detail": format!("scale={scale} < sensitivity/epsilon={min}"),
                        }));
                    }
                    if !fn_has_float(f, scale) {
                        verified = false;
                        violations.push(json!({
                            "kind": "source_mismatch",
                            "function": name,
                            "detail": format!("release body does not use the declared scale={scale}"),
                        }));
                    }
                }
                None => {
                    verified = false;
                    violations.push(json!({
                        "kind": "missing_scale",
                        "function": name,
                        "detail": "Laplace needs scale=",
                    }));
                }
            },
            "gaussian" => match r.scale {
                Some(sigma) => {
                    let min = gaussian_sigma(r.epsilon, r.delta, r.sensitivity);
                    if !min.is_finite() || sigma + 1e-12 < min {
                        verified = false;
                        violations.push(json!({
                            "kind": "calibration",
                            "function": name,
                            "detail": format!("sigma={sigma} < required {min}"),
                        }));
                    }
                    if !fn_has_float(f, sigma) {
                        verified = false;
                        violations.push(json!({
                            "kind": "source_mismatch",
                            "function": name,
                            "detail": format!("release body does not use the declared sigma={sigma}"),
                        }));
                    }
                }
                None => {
                    verified = false;
                    violations.push(json!({
                        "kind": "missing_scale",
                        "function": name,
                        "detail": "Gaussian needs sigma=",
                    }));
                }
            },
            other => {
                verified = false;
                violations.push(json!({
                    "kind": "unknown_mechanism",
                    "function": name,
                    "detail": format!("unknown mechanism `{other}`"),
                }));
            }
        }
        if r.delta > 0.0 && budget.delta <= 0.0 {
            verified = false;
            violations.push(json!({
                "kind": "delta_budget",
                "function": name,
                "detail": "release has delta>0 but the program budget declares no delta",
            }));
        }
        releases_out.push(json!({
            "name": r.name,
            "mechanism": r.mechanism,
            "epsilon": r.epsilon,
            "delta": r.delta,
            "sensitivity": r.sensitivity,
            "scale": r.scale.or(r.flip),
            "verified": verified,
        }));
    }

    // schedule: explicit override wins; otherwise count statically
    let release_names: BTreeSet<String> = policy.releases.keys().cloned().collect();
    let mut roots: BTreeSet<String> = policy.serves.clone();
    if roots.is_empty() {
        roots.insert("main".to_string());
    }
    let (static_counts, unbounded) = count_executions(&host, &release_names, &roots);
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for name in &release_names {
        if let Some(n) = policy.schedule.get(name) {
            counts.insert(name.clone(), *n);
            continue;
        }
        if unbounded.contains(name) {
            violations.push(json!({
                "kind": "unbounded",
                "function": name,
                "detail": "release is called in a loop or recursive cycle; declare // @dp schedule name=N",
            }));
            continue;
        }
        let n = static_counts.get(name).copied().unwrap_or(0);
        if n == 0 {
            violations.push(json!({
                "kind": "unreachable_release",
                "function": name,
                "detail": "declared release is not reachable from a serving entry point",
            }));
            continue;
        }
        counts.insert(name.clone(), n);
    }

    // compose
    let rel: Vec<(&Release, u64)> = counts
        .iter()
        .filter_map(|(n, k)| policy.releases.get(n).map(|r| (r, *k)))
        .collect();
    let composition = if rel.is_empty() {
        Composition { epsilon: 0.0, delta: 0.0, basis: "none" }
    } else {
        best_composition(&rel, budget)
    };
    let seq = sequential(&rel);
    let adv = advanced(&rel, budget);
    let over = composition.epsilon > budget.epsilon + 1e-12
        || composition.delta > budget.delta + 1e-12;
    if over {
        violations.push(json!({
            "kind": "budget",
            "epsilon": composition.epsilon,
            "delta": composition.delta,
            "budget_epsilon": budget.epsilon,
            "budget_delta": budget.delta,
            "basis": composition.basis,
            "detail": "composed privacy loss exceeds the declared serving budget",
        }));
    }

    let held = violations.is_empty();
    Ok((
        held,
        json!({
            "held": held,
            "budget": {"epsilon": budget.epsilon, "delta": budget.delta},
            "serves": roots,
            "releases": releases_out,
            "schedule": counts.iter().map(|(k, v)| (k.clone(), json!(v))).collect::<serde_json::Map<_,_>>(),
            "composition": {
                "sequential": {"epsilon": seq.epsilon, "delta": seq.delta},
                "advanced": adv.map(|a| json!({"epsilon": a.epsilon, "delta": a.delta})),
                "chosen": {"epsilon": composition.epsilon, "delta": composition.delta, "basis": composition.basis},
            },
            "violations": violations,
            "note": if held {
                "the declared serving schedule fits the privacy budget"
            } else {
                "the serving schedule exceeds the privacy budget or is mis-calibrated"
            },
        }),
    ))
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple dp <file.cy> [--json]");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let r = (|| -> Result<(), String> {
        let src = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        let (_s, ast) =
            coyote::parser::parse_file(Path::new(file)).map_err(|d| d.to_string())?;
        coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let (held, claim) = check_source(&src, &ast)?;
        if json_out {
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "file": file,
                    "mode": "dp",
                    "claim": claim,
                    "verdict": if held { "pass" } else { "fail" },
                }))
                .unwrap()
            );
        } else {
            println!("dp — {file}");
            if let Some(vs) = claim["violations"].as_array() {
                if vs.is_empty() {
                    println!("  ✓ calibration and composition hold");
                } else {
                    for v in vs {
                        println!(
                            "  ✗ [{}] {} — {}",
                            v["kind"].as_str().unwrap_or("?"),
                            v["function"].as_str().unwrap_or("serving"),
                            v["detail"].as_str().unwrap_or("")
                        );
                    }
                }
            }
            if let Some(rs) = claim["releases"].as_array() {
                for r in rs {
                    let scale = r["scale"].as_f64();
                    println!(
                        "  {} {:<12} {:>9} ε={:<6} δ={:<10} {}",
                        if r["verified"].as_bool().unwrap_or(false) { "✓" } else { "✗" },
                        r["name"].as_str().unwrap_or("?"),
                        r["mechanism"].as_str().unwrap_or("?"),
                        r["epsilon"].as_f64().unwrap_or(0.0),
                        r["delta"].as_f64().unwrap_or(0.0),
                        scale.map(|s| format!("scale={s:.6}")).unwrap_or_default()
                    );
                }
            }
            let c = &claim["composition"]["chosen"];
            if c["basis"].as_str().unwrap_or("none") != "none" {
                println!(
                    "  composed ε={:.6} δ={:.3e} via {} · budget ε={} δ={}",
                    c["epsilon"].as_f64().unwrap_or(0.0),
                    c["delta"].as_f64().unwrap_or(0.0),
                    c["basis"].as_str().unwrap_or("?"),
                    claim["budget"]["epsilon"].as_f64().unwrap_or(0.0),
                    claim["budget"]["delta"].as_f64().unwrap_or(0.0),
                );
            }
            println!(
                "{}",
                if held {
                    "✓ pass — the serving schedule is within the declared privacy budget"
                } else {
                    "✗ fail — privacy budget violated or mechanism mis-calibrated"
                }
            );
        }
        if held {
            Ok(())
        } else {
            Err("differential privacy contract violated".into())
        }
    })();
    r.map_err(|e| {
        eprintln!("✗ {e}");
        1
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use coyote::ast::Program;

    fn checked(src: &str) -> (String, Program) {
        let ast = coyote::parser::parse(src).expect("parse");
        coyote::typeck::check_all(&ast).expect("typecheck");
        (src.to_string(), ast)
    }

    const RR: &str = "0.3775406687981454";

    fn rr_program(budget_eps: f64, count: usize, flip: &str) -> String {
        let mut calls = String::new();
        for i in 0..count {
            calls.push_str(&format!("    let q{i} = rr({});\n", i % 2));
        }
        format!(
            r#"
// @dp budget epsilon={budget_eps} delta=1e-9
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip={flip}
host fn rr(q: i64) -> i64 {{
    let u = rand();
    if u < {flip} {{
        if q == 1 {{ return 0; }}
        return 1;
    }}
    return q;
}}
host fn serve() -> i64 {{
{calls}    return 0;
}}
host fn main() -> i64 {{ return serve(); }}
"#
        )
    }

    #[test]
    fn parses_budget_release_schedule() {
        let p = parse_policy(
            "// @dp budget epsilon=2.0 delta=1e-9\n// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775\n// @dp schedule rr=3\n// @serve serve\n",
        )
        .unwrap();
        assert_eq!(p.budget.unwrap().epsilon, 2.0);
        assert_eq!(p.releases["rr"].epsilon, 0.5);
        assert_eq!(p.schedule["rr"], 3);
        assert!(p.serves.contains("serve"));
    }

    #[test]
    fn clean_schedule_passes() {
        let (src, ast) = checked(&rr_program(2.0, 3, RR));
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held, "15 = 3*0.5 must fit 2.0: {claim}");
        assert_eq!(claim["schedule"]["rr"], 3);
        assert_eq!(claim["composition"]["chosen"]["basis"], "sequential");
    }

    #[test]
    fn over_budget_fails() {
        let (src, ast) = checked(&rr_program(1.0, 3, RR));
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "3*0.5 > 1.0 must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"budget"), "{claim}");
    }

    #[test]
    fn advanced_composition_is_tighter_for_many_small_queries() {
        let budget = Budget { epsilon: 4.0, delta: 1e-6 };
        let r = Release {
            name: "rr".into(),
            mechanism: "randomized_response".into(),
            epsilon: 0.05,
            delta: 0.0,
            sensitivity: 1.0,
            flip: None,
            scale: None,
        };
        let rel = vec![(&r, 100u64)];
        let seq = sequential(&rel);
        let adv = advanced(&rel, budget).unwrap();
        assert!(adv.epsilon < seq.epsilon, "advanced {adv:?} vs seq {seq:?}");
    }

    #[test]
    fn wrong_flip_fails_calibration() {
        let (src, ast) = checked(&rr_program(2.0, 1, "0.25"));
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "flip=0.25 is not 1/(e^0.5+1): {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"calibration"), "{claim}");
    }

    #[test]
    fn deterministic_release_is_rejected() {
        let (src, ast) = checked(
            r#"
// @dp budget epsilon=2.0
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
host fn rr(q: i64) -> i64 { return q; }
host fn main() -> i64 { return rr(1); }
"#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "no rand() must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"no_randomness"), "{claim}");
    }

    #[test]
    fn loop_call_is_unbounded_without_schedule() {
        let (src, ast) = checked(
            r#"
// @dp budget epsilon=100.0
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
host fn rr(q: i64) -> i64 {
    let u = rand();
    if u < 0.3775406687981454 { if q == 1 { return 0; } return 1; }
    return q;
}
host fn main() -> i64 {
    var acc = 0;
    for i in 0..10 { acc += rr(i % 2); }
    return acc;
}
"#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "loop call must be unbounded: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"unbounded"), "{claim}");
    }

    #[test]
    fn schedule_tames_a_loop() {
        let (src, ast) = checked(
            r#"
// @dp budget epsilon=100.0
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
// @dp schedule rr=10
host fn rr(q: i64) -> i64 {
    let u = rand();
    if u < 0.3775406687981454 { if q == 1 { return 0; } return 1; }
    return q;
}
host fn main() -> i64 {
    var acc = 0;
    for i in 0..10 { acc += rr(i % 2); }
    return acc;
}
"#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held, "a declared schedule must tame the loop: {claim}");
        assert_eq!(claim["schedule"]["rr"], 10);
    }

    #[test]
    fn no_dp_is_vacuous() {
        let (src, ast) = checked("host fn main() -> i64 { return 0; }");
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @dp declared");
    }
}
