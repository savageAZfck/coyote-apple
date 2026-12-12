//! `lineage` — lineage-carrying values.
//!
//! Noninterference (rung 3) is a whole-program, two-point property:
//! changing a secret cannot change a public observation. This is finer:
//! every value carries the **set of source atoms** it was computed from,
//! propagated through tensors and host arithmetic, and contracts can
//! demand either containment or **non-dependence**.
//!
//! ```cy
//! param w: frozen f16[4,4] lineage dataset
//! param b: frozen f16[4]   lineage secret_seed
//!
//! // @lineage fn mix: io:x, param:w, lineage:dataset
//! // @lineage fn mix ! param:b
//! fn mix(x: f16[4], b: f16[4], w: f16[4,4]) -> f16[4] { … }
//! ```
//!
//! Atoms:
//!
//! | atom | source |
//! | --- | --- |
//! | `param:NAME` | a weight tensor |
//! | `io:NAME` | a tensor-stratum input |
//! | `state:KEY` | a state field |
//! | `table:NAME` | a host data table |
//! | `arg:NAME` | a host function argument |
//! | `nondet:rand` / `nondet:cortex_ask` / `nondet:self_token` | entropy / untracked external |
//! | `extern` / `dyn` | an FFI call or a dynamic program call |
//!
//! `lineage <key>` on a param makes the param's provenance traceable to
//! a declared provenance key; a contract may say `lineage:dataset`
//! instead of enumerating every weight that cites it.
//!
//! Propagation is a conservative may-depend-on analysis: addition, matmul,
//! indexing, function calls, and parameter updates union their inputs'
//! atoms; literals carry none. It is an over-approximation, so a weak
//! pass is meaningful and a failure is a real dependence.
//!
//! `certify` records the per-output manifest and a root digest as
//! `lineage_carrying`; `certify --check` re-derives both.

use coyote::ast::{Decl, IoDir, Program};
use coyote::hostck::{GVal, HProgram};
use coyote::typeck::{Checked, TExpr, TIndex, TProgram, TStmt};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

type Atoms = BTreeSet<String>;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Allow,
    Deny,
}

#[derive(Clone)]
struct Contract {
    name: String,
    kind: Kind,
    atoms: Vec<String>,
}

#[derive(Default)]
struct Meta {
    /// param name → declared `lineage <key>` citation
    param_lineage: BTreeMap<String, String>,
    /// lineage key → params citing it
    key_params: BTreeMap<String, Vec<String>>,
    params: BTreeSet<String>,
    ios: BTreeSet<String>,
    states: BTreeSet<String>,
    tables: BTreeSet<String>,
    lineage_keys: BTreeSet<String>,
}

fn param_atom(n: &str) -> String {
    format!("param:{n}")
}
fn io_atom(n: &str) -> String {
    format!("io:{n}")
}
fn state_atom(n: &str) -> String {
    format!("state:{n}")
}
fn table_atom(n: &str) -> String {
    format!("table:{n}")
}
fn arg_atom(n: &str) -> String {
    format!("arg:{n}")
}

fn meta_from_ast(ast: &Program) -> Meta {
    let mut m = Meta::default();
    for d in &ast.decls {
        match d {
            Decl::Param { name, lineage, .. } => {
                m.params.insert(name.v.clone());
                if let Some(k) = lineage {
                    m.param_lineage.insert(name.v.clone(), k.v.clone());
                    m.key_params.entry(k.v.clone()).or_default().push(name.v.clone());
                }
            }
            Decl::Io { name, dir, .. } => {
                if matches!(*dir, IoDir::In | IoDir::Out) {
                    m.ios.insert(name.v.clone());
                }
            }
            Decl::State { name, .. } => {
                m.states.insert(name.v.clone());
            }
            Decl::Table { name, .. } => {
                m.tables.insert(name.v.clone());
            }
            Decl::Provenance(kv) => {
                for (k, _) in kv {
                    m.lineage_keys.insert(k.v.clone());
                }
            }
            _ => {}
        }
    }
    m
}

// ---------------------------------------------------------------------------
// tensor stratum
// ---------------------------------------------------------------------------

fn t_ev(e: &TExpr, env: &HashMap<String, Atoms>) -> Atoms {
    let mut out = Atoms::new();
    match e {
        TExpr::Lit(_) | TExpr::Int(_) => {}
        TExpr::Ident(n) => {
            if let Some(a) = env.get(n) {
                out.extend(a.iter().cloned());
            }
        }
        TExpr::Unary(_, x) => out.extend(t_ev(&x.e, env)),
        TExpr::Bin(_, a, b) => {
            out.extend(t_ev(&a.e, env));
            out.extend(t_ev(&b.e, env));
        }
        TExpr::Transpose(x) => out.extend(t_ev(&x.e, env)),
        TExpr::Call(name, args, named) => {
            for a in args {
                out.extend(t_ev(&a.e, env));
            }
            for (_, a) in named {
                out.extend(t_ev(&a.e, env));
            }
            if name == "rand" {
                out.insert("nondet:rand".into());
            }
        }
        TExpr::Index(base, idx) => {
            out.extend(t_ev(&base.e, env));
            for i in idx {
                match i {
                    TIndex::Lit(_) => {}
                    TIndex::Range(a, b) => {
                        // ranges are literal in the typed surface
                        let _ = (a, b);
                    }
                }
            }
        }
        TExpr::Field(base, _) => out.extend(t_ev(&base.e, env)),
        TExpr::Block(stmts, ret) => {
            let mut e2 = env.clone();
            t_stmts(stmts, &mut e2);
            out.extend(t_ev(&ret.e, &e2));
        }
        TExpr::Grad { loss, wrt } => {
            out.extend(t_ev(&loss.e, env));
            if let Some(a) = env.get(wrt) {
                out.extend(a.iter().cloned());
            }
        }
    }
    out
}

fn t_stmts(stmts: &[TStmt], env: &mut HashMap<String, Atoms>) {
    for s in stmts {
        match s {
            TStmt::Let { name, expr } => {
                let a = t_ev(&expr.e, env);
                env.insert(name.clone(), a);
            }
            TStmt::Assign { name, expr, .. } => {
                let a = t_ev(&expr.e, env);
                env.entry(name.clone()).or_default().extend(a);
            }
            TStmt::ParamUpdate { param, grad, .. } => {
                let a = t_ev(&grad.e, env);
                env.entry(param.clone()).or_default().extend(a);
            }
            TStmt::AdamUpdate { param, grad, .. } => {
                let a = t_ev(&grad.e, env);
                env.entry(param.clone()).or_default().extend(a);
            }
            TStmt::StateUpdate { key, expr, .. } => {
                let a = t_ev(&expr.e, env);
                env.entry(key.clone()).or_default().extend(a);
            }
            TStmt::Swap { left, right } => {
                let l = env.get(left).cloned().unwrap_or_default();
                let r = env.get(right).cloned().unwrap_or_default();
                let mut u = l;
                u.extend(r);
                env.insert(left.clone(), u.clone());
                env.insert(right.clone(), u);
            }
            TStmt::Expr(e) => {
                let _ = t_ev(&e.e, env);
            }
        }
    }
}

/// Analyze a typed tensor program with caller-supplied lineage for its
/// inputs (used when a host `CallAne` invokes it).
fn analyze_tp_inputs(tp: &TProgram, inputs: &[Atoms]) -> (Atoms, Vec<(String, Atoms)>) {
    let mut env: HashMap<String, Atoms> = HashMap::new();
    let ins: Vec<&String> = tp
        .ios
        .iter()
        .filter(|(_, d, _)| matches!(d, IoDir::In))
        .map(|(n, _, _)| n)
        .collect();
    for (i, n) in ins.iter().enumerate() {
        env.insert(
            (*n).clone(),
            inputs.get(i).cloned().unwrap_or_default(),
        );
    }
    for (name, _, _) in &tp.ios {
        env.entry(name.clone()).or_default();
    }
    for p in &tp.params {
        env.insert(p.name.clone(), [param_atom(&p.name)].into_iter().collect());
    }
    for (key, _, _) in &tp.states {
        env.insert(key.clone(), [state_atom(key)].into_iter().collect());
    }
    t_stmts(&tp.body, &mut env);
    let mut rows = Vec::new();
    let mut all = Atoms::new();
    for (name, d, _) in &tp.ios {
        if matches!(d, IoDir::Out) {
            let a = env.get(name).cloned().unwrap_or_default();
            all.extend(a.iter().cloned());
            // the organism form synthesizes an `out` port that mirrors
            // the return value; record explicit outputs only.
            if !a.is_empty() {
                rows.push((io_atom(name), a));
            }
        }
    }
    let ret = t_ev(&tp.ret.e, &env);
    all.extend(ret.iter().cloned());
    rows.push(("ret".into(), ret));
    (all, rows)
}

fn analyze_tp(tp: &TProgram) -> (Atoms, Vec<(String, Atoms)>) {
    let ins = tp
        .ios
        .iter()
        .filter(|(_, d, _)| matches!(d, IoDir::In))
        .map(|(n, _, _)| [io_atom(n)].into_iter().collect::<Atoms>())
        .collect::<Vec<_>>();
    analyze_tp_inputs(tp, &ins)
}

// ---------------------------------------------------------------------------
// host stratum
// ---------------------------------------------------------------------------

struct HCtx<'a> {
    ck: &'a Checked,
    host: &'a HProgram,
    cache: RefCell<HashMap<usize, Atoms>>,
    stack: RefCell<Vec<usize>>,
}

impl<'a> HCtx<'a> {
    fn new(ck: &'a Checked, host: &'a HProgram) -> Self {
        Self {
            ck,
            host,
            cache: RefCell::new(HashMap::new()),
            stack: RefCell::new(Vec::new()),
        }
    }

    fn global_atom(&self, i: usize) -> Atoms {
        match self.host.globals.get(i) {
            Some((_, GVal::Param { name, .. }, _)) => [param_atom(name)].into_iter().collect(),
            Some((_, GVal::Table { name, .. }, _)) => [table_atom(name)].into_iter().collect(),
            Some((_, GVal::State { key, .. }, _)) => [state_atom(key)].into_iter().collect(),
            Some((name, _, _)) => [format!("global:{name}")].into_iter().collect(),
            None => ["global:?".to_string()].into_iter().collect(),
        }
    }

    fn summary(&self, fi: usize) -> Atoms {
        if let Some(a) = self.cache.borrow().get(&fi) {
            return a.clone();
        }
        if self.stack.borrow().contains(&fi) {
            // recursion: conservatively depend on every global and arg
            let mut a = Atoms::new();
            for g in 0..self.host.globals.len() {
                a.extend(self.global_atom(g));
            }
            if let Some(f) = self.host.fns.get(fi) {
                for (n, _) in &f.args {
                    a.insert(arg_atom(n));
                }
            }
            return a;
        }
        self.stack.borrow_mut().push(fi);
        let f = &self.host.fns[fi];
        let mut env: HashMap<String, Atoms> = HashMap::new();
        for (n, _) in &f.args {
            env.insert(n.clone(), [arg_atom(n)].into_iter().collect());
        }
        let mut ret = Atoms::new();
        self.walk(&f.body, &mut env, &mut ret);
        self.stack.borrow_mut().pop();
        self.cache.borrow_mut().insert(fi, ret.clone());
        ret
    }

    fn walk(&self, stmts: &[coyote::hostck::HS], env: &mut HashMap<String, Atoms>, ret: &mut Atoms) {
        use coyote::hostck::{HS, StoreT};
        for s in stmts {
            match s {
                HS::Let { name, expr, .. } => {
                    let a = self.ev(expr, env);
                    env.insert(name.clone(), a);
                }
                HS::Assign { name, expr, .. } => {
                    let a = self.ev(expr, env);
                    env.entry(name.clone()).or_default().extend(a);
                }
                HS::Store { target, expr } => {
                    let ea = self.ev(expr, env);
                    match target {
                        StoreT::Field(base, _) => {
                            if let coyote::hostck::HE::Var(n) = &base.e {
                                env.entry(n.clone()).or_default().extend(ea);
                            }
                        }
                        StoreT::Index(base, idx) => {
                            if let coyote::hostck::HE::Var(n) = &base.e {
                                let ia = self.ev(idx, env);
                                let e = env.entry(n.clone()).or_default();
                                e.extend(ea);
                                e.extend(ia);
                            }
                        }
                    }
                }
                HS::If { cond, then, els } => {
                    let _ = self.ev(cond, env);
                    let base = env.clone();
                    let mut e1 = base.clone();
                    self.walk(then, &mut e1, ret);
                    let mut e2 = base.clone();
                    self.walk(els, &mut e2, ret);
                    *env = merge_env(e1, e2);
                }
                HS::Match { expr, arms } => {
                    let _ = self.ev(expr, env);
                    let base = env.clone();
                    let mut merged = base.clone();
                    for (_, binders, body) in arms {
                        let mut e = base.clone();
                        for (n, _) in binders {
                            e.insert(n.clone(), Atoms::new());
                        }
                        self.walk(body, &mut e, ret);
                        merged = merge_env(merged, e);
                    }
                    *env = merged;
                }
                HS::While { cond, body } => {
                    let ca = self.ev(cond, env);
                    let base = env.clone();
                    let mut e = base.clone();
                    self.walk(body, &mut e, ret);
                    for v in e.values_mut() {
                        v.extend(ca.iter().cloned());
                    }
                    *env = merge_env(base, e);
                }
                HS::For { var, lo, hi, body } => {
                    let la = self.ev(lo, env);
                    let ha = self.ev(hi, env);
                    let base = env.clone();
                    let mut e = base.clone();
                    let mut va = la.clone();
                    va.extend(ha);
                    e.insert(var.clone(), va);
                    self.walk(body, &mut e, ret);
                    *env = merge_env(base, e);
                }
                HS::Break | HS::Continue => {}
                HS::Return(Some(e)) => {
                    let a = self.ev(e, env);
                    ret.extend(a);
                }
                HS::Return(None) => {}
                HS::Expr(e) => {
                    let _ = self.ev(e, env);
                }
            }
        }
    }

    fn ev(&self, e: &coyote::hostck::HT, env: &HashMap<String, Atoms>) -> Atoms {
        use coyote::hostck::HE;
        let mut out = Atoms::new();
        match &e.e {
            HE::I64(_) | HE::F64(_) | HE::Bool(_) | HE::Str(_) => {}
            HE::Var(n) => {
                if let Some(a) = env.get(n) {
                    out.extend(a.iter().cloned());
                }
            }
            HE::Global(i) => out.extend(self.global_atom(*i as usize)),
            HE::Un(_, x) => out.extend(self.ev(x, env)),
            HE::Transpose(x) => out.extend(self.ev(x, env)),
            HE::Bin(_, a, b) => {
                out.extend(self.ev(a, env));
                out.extend(self.ev(b, env));
            }
            HE::Call(fi, args) => {
                let summ = self.summary(*fi as usize);
                let callee = &self.host.fns[*fi as usize];
                let mut sub: HashMap<String, Atoms> = HashMap::new();
                for (k, a) in args.iter().enumerate() {
                    if let Some((n, _)) = callee.args.get(k) {
                        sub.insert(arg_atom(n), self.ev(a, env));
                    }
                }
                for a in &summ {
                    if let Some(sym) = a.strip_prefix("arg:") {
                        if let Some(v) = sub.get(&arg_atom(sym)) {
                            out.extend(v.iter().cloned());
                        }
                    } else {
                        out.insert(a.clone());
                    }
                }
            }
            HE::CallExt(_, args) => {
                for a in args {
                    out.extend(self.ev(a, env));
                }
                out.insert("extern".into());
            }
            HE::CallAne(pi, args) => {
                let ins: Vec<Atoms> = args.iter().map(|a| self.ev(a, env)).collect();
                if let Some((_, tp)) = self.ck.ane.get(*pi as usize) {
                    let (a, _) = analyze_tp_inputs(tp, &ins);
                    out.extend(a);
                } else {
                    for a in ins {
                        out.extend(a);
                    }
                    out.insert("ane:?".into());
                }
            }
            HE::CallDyn(f, args) => {
                out.extend(self.ev(f, env));
                for a in args {
                    out.extend(self.ev(a, env));
                }
                out.insert("dyn".into());
            }
            HE::Native(ni, args) => {
                for a in args {
                    out.extend(self.ev(a, env));
                }
                if let Some(name) = coyote::hostck::NATIVE_NAMES.get(*ni as usize) {
                    match *name {
                        "rand" | "cortex_ask" | "self_token" => {
                            out.insert(format!("nondet:{name}"));
                        }
                        _ => {}
                    }
                }
            }
            HE::Index(a, b) => {
                out.extend(self.ev(a, env));
                out.extend(self.ev(b, env));
            }
            HE::Field(a, _) => out.extend(self.ev(a, env)),
            HE::VecLit(xs) => {
                for x in xs {
                    out.extend(self.ev(x, env));
                }
            }
            HE::MapLit(kv) => {
                for (k, v) in kv {
                    out.extend(self.ev(k, env));
                    out.extend(self.ev(v, env));
                }
            }
            HE::StructLit(_, xs) => {
                for x in xs {
                    out.extend(self.ev(x, env));
                }
            }
            HE::EnumLit(_, _, xs) => {
                for x in xs {
                    out.extend(self.ev(x, env));
                }
            }
        }
        out
    }
}

fn merge_env(mut a: HashMap<String, Atoms>, b: HashMap<String, Atoms>) -> HashMap<String, Atoms> {
    for (k, v) in b {
        a.entry(k).or_default().extend(v);
    }
    a
}

// ---------------------------------------------------------------------------
// contracts
// ---------------------------------------------------------------------------

fn directive(raw: &str) -> Result<Option<Vec<Contract>>, String> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(tail) = rest.strip_prefix("@lineage") else {
            continue;
        };
        if !tail.is_empty() && !tail.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let tail = tail.trim();
        let tail = tail
            .strip_prefix("fn")
            .map(|s| s.trim_start())
            .ok_or_else(|| "@lineage needs `fn NAME: atoms` or `fn NAME ! atoms`".to_string())?;
        // the separator is the first `:` or `!`; atoms themselves may
        // contain `:` (`param:x`, `lineage:dataset`).
        let cpos = tail.find(':');
        let epos = tail.find('!');
        let (pos, sep) = match (cpos, epos) {
            (Some(a), Some(b)) if a < b => (a, Kind::Allow),
            (Some(_), Some(b)) => (b, Kind::Deny),
            (Some(a), None) => (a, Kind::Allow),
            (None, Some(b)) => (b, Kind::Deny),
            (None, None) => {
                return Err("@lineage needs `fn NAME: atoms` or `fn NAME ! atoms`".into())
            }
        };
        let name = tail[..pos].trim();
        let atoms_s = &tail[pos + 1..];
        if name.is_empty() {
            return Err("@lineage needs a function name".into());
        }
        let atoms: Vec<String> = atoms_s
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        if atoms.is_empty() && sep == Kind::Deny {
            return Err(format!("@lineage fn {name} ! needs at least one atom"));
        }
        out.push(Contract {
            name: name.to_string(),
            kind: sep,
            atoms,
        });
    }
    Ok(if out.is_empty() { None } else { Some(out) })
}

fn known_for(meta: &Meta, fn_name: &str, argc: usize, arg_names: &[String]) -> BTreeSet<String> {
    let _ = argc;
    let mut k = BTreeSet::new();
    for p in &meta.params {
        k.insert(param_atom(p));
    }
    for i in &meta.ios {
        k.insert(io_atom(i));
    }
    for s in &meta.states {
        k.insert(state_atom(s));
    }
    for t in &meta.tables {
        k.insert(table_atom(t));
    }
    for l in &meta.lineage_keys {
        k.insert(format!("lineage:{l}"));
    }
    for a in arg_names {
        k.insert(arg_atom(a));
        k.insert(io_atom(a));
    }
    for extra in ["extern", "dyn", "nondet:rand", "nondet:cortex_ask", "nondet:self_token"] {
        k.insert(extra.to_string());
    }
    let _ = fn_name;
    k
}

fn expand_atom(atom: &str, meta: &Meta) -> Vec<String> {
    if let Some(k) = atom.strip_prefix("lineage:") {
        meta.key_params
            .get(k)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|p| param_atom(&p))
            .collect()
    } else {
        vec![atom.to_string()]
    }
}

fn atom_json(atom: &str, meta: &Meta) -> Value {
    let lineage = atom
        .strip_prefix("param:")
        .and_then(|p| meta.param_lineage.get(p))
        .cloned();
    json!({"atom": atom, "lineage": lineage})
}

fn atoms_json(a: &Atoms, meta: &Meta) -> Value {
    json!(a.iter().map(|x| atom_json(x, meta)).collect::<Vec<_>>())
}

struct Checked_ {
    contract: Value,
    held: bool,
}

fn check_contract(
    c: &Contract,
    support: &Atoms,
    known: &BTreeSet<String>,
    meta: &Meta,
) -> Checked_ {
    let mut violations = Vec::new();
    let mut expanded = Atoms::new();
    for a in &c.atoms {
        if !known.contains(a) {
            violations.push(json!({
                "kind": "unknown_atom",
                "atom": a,
                "detail": format!("`{a}` is not a param, io, state, table, argument, provenance key, or nondet source"),
            }));
            continue;
        }
        for e in expand_atom(a, meta) {
            expanded.insert(e);
        }
    }
    let mut bad: Vec<String> = Vec::new();
    match c.kind {
        Kind::Allow => {
            for a in support {
                if !expanded.contains(a) {
                    bad.push(a.clone());
                }
            }
        }
        Kind::Deny => {
            for a in support {
                if expanded.contains(a) {
                    bad.push(a.clone());
                }
            }
        }
    }
    for a in &bad {
        violations.push(json!({
            "kind": if c.kind == Kind::Allow { "outside_allowed" } else { "depends_on_denied" },
            "atom": a,
            "detail": if c.kind == Kind::Allow {
                format!("output depends on `{a}`, which is not in the allowed lineage")
            } else {
                format!("output depends on `{a}`, which was declared absent")
            },
        }));
    }
    let held = violations.is_empty();
    Checked_ {
        contract: json!({
            "fn": c.name,
            "kind": if c.kind == Kind::Allow { "allow" } else { "deny" },
            "declared": c.atoms,
            "expanded": expanded.into_iter().collect::<Vec<_>>(),
            "support": support.iter().cloned().collect::<Vec<_>>(),
            "violations": violations,
            "held": held,
        }),
        held,
    }
}

fn fn_support<'a>(
    ast: &Program,
    ck: &'a Checked,
    hctx: &mut Option<HCtx<'a>>,
    name: &str,
) -> Result<(String, Atoms, Vec<(String, Atoms)>, Vec<String>), String> {
    // host function?
    if let Some(host) = &ck.host {
        if let Some(fi) = host.fns.iter().position(|f| f.name == name) {
            if hctx.is_none() {
                *hctx = Some(HCtx::new(ck, host));
            }
            let h = hctx.as_ref().unwrap();
            let support = h.summary(fi);
            let args: Vec<String> = host.fns[fi].args.iter().map(|(n, _)| n.clone()).collect();
            return Ok(("host".into(), support.clone(), vec![("ret".into(), support)], args));
        }
    }
    // tensor program?
    if let Some((_, tp)) = ck.ane.iter().find(|(n, _)| n == name) {
        let (support, rows) = analyze_tp(tp);
        let args: Vec<String> = tp
            .ios
            .iter()
            .filter(|(_, d, _)| matches!(d, IoDir::In))
            .map(|(n, _, _)| n.clone())
            .collect();
        return Ok(("tensor".into(), support, rows, args));
    }
    let _ = ast;
    Err(format!("`{name}` is not a host function or tensor program"))
}

/// `@lineage` claim for `certify`.
pub fn claim(src: &str, ast: &Program, ck: &Checked) -> Result<(bool, Value), String> {
    let Some(contracts) = directive(src)? else {
        return Ok((true, json!({"held": true, "note": "no @lineage declared"})));
    };
    let meta = meta_from_ast(ast);
    let mut hctx: Option<HCtx<'_>> = None;
    let mut rows = Vec::new();
    let mut manifest = Vec::new();
    let mut held = true;
    for c in &contracts {
        let (stratum, support, outputs, args) = match fn_support(ast, ck, &mut hctx, &c.name) {
            Ok(x) => x,
            Err(e) => {
                held = false;
                rows.push(json!({
                    "fn": c.name, "held": false, "error": e,
                    "note": "the @lineage directive names an unknown function",
                }));
                continue;
            }
        };
        let known = known_for(&meta, &c.name, args.len(), &args);
        let r = check_contract(c, &support, &known, &meta);
        held &= r.held;
        rows.push(r.contract);
        manifest.push(json!({
            "fn": c.name,
            "stratum": stratum,
            "outputs": outputs.iter().map(|(leaf, a)| json!({
                "leaf": leaf,
                "atoms": atoms_json(a, &meta),
            })).collect::<Vec<_>>(),
            "support": atoms_json(&support, &meta),
        }));
    }
    let root = coyote::lower::sha256_hex(serde_json::to_string(&manifest).unwrap().as_bytes());
    Ok((
        held,
        json!({
            "spec": "cylineage/0.1",
            "held": held,
            "root": root,
            "contracts": rows,
            "functions": manifest,
            "note": if held {
                "every output's lineage satisfies its declared contract; the root commits to the per-value manifest"
            } else {
                "an output depends on lineage its contract excludes, or a contract is malformed"
            },
        }),
    ))
}

fn print_functions(rows: &[Value]) {
    for f in rows {
        let name = f["fn"].as_str().unwrap_or("?");
        let st = f["stratum"].as_str().unwrap_or("?");
        let supp: Vec<String> = f["support"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|x| {
                        let atom = x["atom"].as_str().unwrap_or("?");
                        match x["lineage"].as_str() {
                            Some(l) => format!("{atom}({l})"),
                            None => atom.to_string(),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        println!("  {name} [{st}] ← {}", if supp.is_empty() { "∅".into() } else { supp.join(", ") });
        for o in f["outputs"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
            let leaf = o["leaf"].as_str().unwrap_or("?");
            let atoms: Vec<String> = o["atoms"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| x["atom"].as_str().unwrap_or("?").to_string())
                        .collect()
                })
                .unwrap_or_default();
            if leaf != "ret" || atoms.len() != supp.len() {
                println!(
                    "      {leaf} ← {}",
                    if atoms.is_empty() { "∅".into() } else { atoms.join(", ") }
                );
            }
        }
    }
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let file = match args.first() {
        Some(f) if !f.starts_with('-') => PathBuf::from(f),
        _ => {
            eprintln!(
                "usage: coyote-apple lineage <file.cy> [--fn NAME] [--atom lineage:k] [--json]"
            );
            return Err(2);
        }
    };
    let flag = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let json_out = args.iter().any(|a| a == "--json");

    let r = (|| -> Result<bool, String> {
        let src = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let (_s, ast) = coyote::parser::parse_file(&file).map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let meta = meta_from_ast(&ast);

        if let Some(atom) = flag("--atom") {
            let exp = expand_atom(&atom, &meta);
            if json_out {
                println!("{}", json!({"atom": atom, "resolves_to": exp}));
            } else if exp.is_empty() {
                println!("{atom} → ∅ (no param cites it)");
            } else {
                println!("{atom} → {}", exp.join(", "));
            }
            return Ok(true);
        }

        let chosen: Vec<String> = match flag("--fn") {
            Some(n) => vec![n],
            None => match directive(&src)? {
                Some(cs) => cs.into_iter().map(|c| c.name).collect(),
                None => {
                    let mut all = Vec::new();
                    if let Some(h) = &ck.host {
                        all.extend(h.fns.iter().map(|f| f.name.clone()));
                    }
                    all.extend(ck.ane.iter().map(|(n, _)| n.clone()));
                    all
                }
            },
        };
        let mut seen = BTreeSet::new();
        let chosen: Vec<String> = chosen.into_iter().filter(|n| seen.insert(n.clone())).collect();
        let mut hctx: Option<HCtx<'_>> = None;
        let mut rows = Vec::new();
        for n in &chosen {
            let (stratum, support, outputs, _args) = fn_support(&ast, &ck, &mut hctx, n)?;
            rows.push(json!({
                "fn": n, "stratum": stratum,
                "support": atoms_json(&support, &meta),
                "outputs": outputs.iter().map(|(leaf, a)| json!({
                    "leaf": leaf, "atoms": atoms_json(a, &meta),
                })).collect::<Vec<_>>(),
            }));
        }

        let (held, cl) = claim(&src, &ast, &ck)?;
        if json_out {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "spec": "cylineage/0.1",
                    "manifest": rows,
                    "claim": cl,
                }))
                .unwrap()
            );
        } else {
            println!("lineage — {}", file.display());
            print_functions(&rows);
            if let Some(cs) = cl["contracts"].as_array() {
                for c in cs {
                    let ok = c["held"].as_bool().unwrap_or(false);
                    let kind = c["kind"].as_str().unwrap_or("?");
                    let name = c["fn"].as_str().unwrap_or("?");
                    println!(
                        "  {} {name} · {kind} · {}",
                        if ok { "✓" } else { "✗" },
                        c["expanded"]
                            .as_array()
                            .map(|a| a.len())
                            .unwrap_or(0)
                    );
                    for v in c["violations"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                        println!("      ✗ {}", v["detail"].as_str().unwrap_or("violation"));
                    }
                }
            }
            if cl["note"] == "no @lineage declared" {
                println!("  (no @lineage contracts — manifest only)");
            } else if held {
                println!("✓ pass — lineage contracts hold");
            } else {
                println!("✗ fail — lineage contract violated");
            }
        }
        Ok(held || cl["note"] == "no @lineage declared")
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
    fn tensor_support_tracks_params_and_inputs() {
        let src = r#"
            provenance { dataset: "shard-a", secret_seed: "s3" }
            param w: frozen f16[4,4] lineage dataset
            param b: frozen f16[4] lineage secret_seed
            fn mix(x: f16[4]) -> f16[4] { x @ w + b }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let meta = meta_from_ast(&ast);
        let tp = &ck.ane.iter().find(|(n, _)| n == "mix").unwrap().1;
        let (support, _) = analyze_tp(tp);
        assert!(support.contains("param:w"), "{support:?}");
        assert!(support.contains("param:b"), "{support:?}");
        assert!(support.contains("io:x"), "{support:?}");
        assert_eq!(meta.param_lineage["w"], "dataset");
    }

    #[test]
    fn deny_contract_proves_non_dependence() {
        let src = r#"
            provenance { dataset: "shard-a", secret_seed: "s3" }
            param w: frozen f16[4,4] lineage dataset
            param b: frozen f16[4] lineage secret_seed
            // @lineage fn clean ! param:b
            // @lineage fn clean: io:x, param:w, lineage:dataset
            fn clean(x: f16[4]) -> f16[4] { x @ w }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held, "{claim}");
        assert_eq!(claim["contracts"].as_array().unwrap().len(), 2);
        assert!(claim["root"].as_str().unwrap().len() == 64);
    }

    #[test]
    fn deny_contract_catches_a_real_dependence() {
        let src = r#"
            param seed: frozen f16[4]
            // @lineage fn leaky ! param:seed
            fn leaky(x: f16[4]) -> f16[4] { x + seed }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(!held, "{claim}");
        assert_eq!(claim["contracts"][0]["violations"][0]["kind"], "depends_on_denied");
    }

    #[test]
    fn allow_contract_rejects_an_unlisted_param() {
        let src = r#"
            param a: frozen f16[4]
            param b: frozen f16[4]
            // @lineage fn f: io:x, param:a
            fn f(x: f16[4]) -> f16[4] { x + a + b }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(!held, "{claim}");
        assert_eq!(claim["contracts"][0]["violations"][0]["kind"], "outside_allowed");
    }

    #[test]
    fn lineage_key_expands_to_citing_params() {
        let src = r#"
            provenance { dataset: "shard-a" }
            param w: frozen f16[4] lineage dataset
            param v: frozen f16[4] lineage dataset
            // @lineage fn f: io:x, lineage:dataset
            fn f(x: f16[4]) -> f16[4] { x + w + v }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held, "{claim}");
        let exp = claim["contracts"][0]["expanded"].as_array().unwrap();
        assert!(exp.iter().any(|v| v == "param:w"));
        assert!(exp.iter().any(|v| v == "param:v"));
    }

    #[test]
    fn unknown_atom_is_an_error_not_a_pass() {
        let src = r#"
            // @lineage fn f: io:x, param:typo
            fn f(x: f16[4]) -> f16[4] { x }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(!held, "{claim}");
        assert_eq!(claim["contracts"][0]["violations"][0]["kind"], "unknown_atom");
    }

    #[test]
    fn host_argument_lineage_is_tracked() {
        let src = r#"
            // @lineage fn add: arg:x, arg:y
            // @lineage fn add ! arg:w
            host fn add(x: i64, y: i64, w: i64) -> i64 { return x + y; }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held, "{claim}");
        assert_eq!(claim["functions"][0]["stratum"], "host");
    }

    #[test]
    fn host_call_substitutes_caller_lineage() {
        let src = r#"
            host fn add(x: i64, y: i64) -> i64 { return x + y; }
            // @lineage fn outer: arg:a
            // @lineage fn outer ! arg:b
            host fn outer(a: i64, b: i64) -> i64 { return add(a, 1); }
            host fn main() -> i64 { return 0; }
        "#;
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held, "{claim}");
    }

    #[test]
    fn no_directive_is_vacuous() {
        let src = "host fn main() -> i64 { return 0; }";
        let (ast, ck) = checked(src);
        let (held, claim) = claim(src, &ast, &ck).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @lineage declared");
    }
}
