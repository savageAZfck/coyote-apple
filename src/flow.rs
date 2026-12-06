//! flow — noninterference for organism internals.
//!
//! The organism's *internals* — sealed weights, sealed keys, declared
//! confidential state, and function arguments the source marks secret —
//! form the **High** security level. Everything that leaves the organism
//! — `print`, `witness`, file/ckpt writes, `die`/`migrate`, and the
//! return value of a declared sink (by default `main`) — is **Low**.
//!
//! A program is noninterfering when no High value can reach a Low
//! channel. This module checks that statically, over the host stratum,
//! with the two things a naive taint pass misses:
//!
//! * **implicit flows** — a secret that only *decides* a branch which
//!   then writes a public value still leaks. The analysis tracks a
//!   program-counter label and joins it into every assignment, store,
//!   call and return inside the branch (Denning / Volpano–Smith).
//! * **interprocedural flow** — a callee that reads a secret returns a
//!   secret, and a secret argument may not enter a parameter the callee
//!   treats as public. Summaries are computed to a fixed point, so
//!   recursion and call chains are covered.
//!
//! Release is explicit and audited. `// @declassify infer` endorses the
//! *return value* of `infer` as public — the model's intended output
//! channel — while its internal sink writes are still checked. Every
//! declassification that is actually used is recorded in the claim, so
//! a reviewer sees the exact set of secrets deliberately released.
//!
//! Directives (comments, so the contract travels with the source):
//!
//! ```cy
//! // @secret param:enclave_root      sealed is secret by default too
//! // @secret state:kv                a whole state block is confidential
//! // @secret state:kv.key            or a single field
//! // @secret arg:gate.k              a host-function argument is secret
//! // @declassify infer               fn return is an endorsed public channel
//! // @sink report                    fn return is observable (main is implicit)
//! ```
//!
//! The check is deliberately conservative: it rejects some safe
//! programs, never accepts an unsafe one. A violation is a *proof
//! obligation*, not a warning — `flow` exits non-zero, `certify` binds
//! `noninterference`, and `--check` re-derives it.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use coyote::ast::{Expr, Decl, HFn, Index, Pat, Qual, Stmt};

/// The two-point security lattice. Join is `max`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum L {
    Public,
    Secret,
}

impl L {
    fn join(self, other: L) -> L {
        self.max(other)
    }
    fn is_secret(self) -> bool {
        self == L::Secret
    }
    fn name(self) -> &'static str {
        match self {
            L::Public => "public",
            L::Secret => "secret",
        }
    }
}

/// Effects that leave the organism and are therefore observable.
const SINK_BUILTINS: &[&str] = &[
    "print",
    "witness",
    "write_file",
    "ckpt",
    "migrate",
    "die",
    "cortex_ask",
];

#[derive(Debug, Clone, Default)]
pub struct Policy {
    pub secret_params: BTreeSet<String>,
    pub secret_state: BTreeSet<String>,
    /// function → secret argument names
    pub secret_args: BTreeMap<String, BTreeSet<String>>,
    pub declassify: BTreeSet<String>,
    pub sinks: BTreeSet<String>,
}

impl Policy {
    fn param_label(&self, fname: &str, arg: &str) -> L {
        if self
            .secret_args
            .get(fname)
            .map(|s| s.contains(arg))
            .unwrap_or(false)
        {
            L::Secret
        } else {
            L::Public
        }
    }
    fn is_sink(&self, fname: &str) -> bool {
        fname == "main" || self.sinks.contains(fname)
    }
}

/// Parse `// @secret ...`, `// @declassify ...`, `// @sink ...`.
pub fn parse_policy(src: &str) -> Result<Policy, String> {
    let mut p = Policy::default();
    for (i, line) in src.lines().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let (key, tail) = if let Some(t) = rest.strip_prefix("@secret") {
            ("secret", t)
        } else if let Some(t) = rest.strip_prefix("@declassify") {
            ("declassify", t)
        } else if let Some(t) = rest.strip_prefix("@sink") {
            ("sink", t)
        } else {
            continue;
        };
        let tokens: Vec<&str> = tail
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|t| !t.is_empty())
            .collect();
        let bad = |what: &str| format!("line {}: @{key} {what}", i + 1);
        match key {
            "secret" => {
                if tokens.is_empty() {
                    return Err(bad("needs a selector (param:, state:, arg:)"));
                }
                for tok in tokens {
                    if let Some(name) = tok.strip_prefix("param:") {
                        if name.is_empty() {
                            return Err(bad("param: needs a name"));
                        }
                        p.secret_params.insert(name.to_string());
                    } else if let Some(name) = tok.strip_prefix("state:") {
                        if name.is_empty() {
                            return Err(bad("state: needs a name"));
                        }
                        p.secret_state.insert(name.to_string());
                    } else if let Some(name) = tok.strip_prefix("arg:") {
                        let Some((f, a)) = name.split_once('.') else {
                            return Err(bad("arg: needs `fn.arg`"));
                        };
                        p.secret_args
                            .entry(f.to_string())
                            .or_default()
                            .insert(a.to_string());
                    } else {
                        return Err(bad(&format!(
                            "unknown selector `{tok}` (use param:, state:, or arg:)"
                        )));
                    }
                }
            }
            "declassify" => {
                if tokens.is_empty() {
                    return Err(bad("needs a function name"));
                }
                for tok in tokens {
                    p.declassify.insert(tok.to_string());
                }
            }
            "sink" => {
                if tokens.is_empty() {
                    return Err(bad("needs a function name"));
                }
                for tok in tokens {
                    p.sinks.insert(tok.to_string());
                }
            }
            _ => unreachable!(),
        }
    }
    Ok(p)
}

#[derive(Clone, Copy, Default)]
struct Summary {
    ret: L,
    reads_secret: bool,
}

impl Default for L {
    fn default() -> Self {
        L::Public
    }
}

struct Analyzer<'a> {
    policy: Policy,
    host: BTreeMap<String, &'a HFn>,
    tensor: BTreeMap<String, &'a coyote::ast::Fn>,
    /// sealed/secret tensor references per tensor fn (static over-approx)
    tensor_secret: BTreeMap<String, bool>,
    summaries: BTreeMap<String, Summary>,
    collect: bool,
    violations: Vec<Value>,
    releases: Vec<Value>,
    env: Vec<BTreeMap<String, L>>,
    pc: L,
    ret: L,
    secret_seen: bool,
    cur: String,
}

impl<'a> Analyzer<'a> {
    fn new(policy: &Policy, ast: &'a coyote::ast::Program) -> Self {
        let mut host = BTreeMap::new();
        let mut tensor = BTreeMap::new();
        let mut effective = policy.clone();
        for d in &ast.decls {
            match d {
                Decl::Param { name, qual, .. } => {
                    // sealed is secret by default — the language already
                    // forbids naming it in host code; this extends the
                    // guarantee to noninterference at the boundary.
                    if *qual == Qual::Sealed {
                        effective.secret_params.insert(name.v.clone());
                    }
                }
                Decl::Fn(f) => {
                    tensor.insert(f.v.name.clone(), &f.v);
                }
                Decl::HostFn(f) => {
                    host.insert(f.v.name.clone(), &f.v);
                }
                _ => {}
            }
        }
        let mut this = Analyzer {
            policy: effective,
            host,
            tensor,
            tensor_secret: BTreeMap::new(),
            summaries: BTreeMap::new(),
            collect: false,
            violations: Vec::new(),
            releases: Vec::new(),
            env: Vec::new(),
            pc: L::Public,
            ret: L::Public,
            secret_seen: false,
            cur: String::new(),
        };
        // tensor fns: does the body mention any secret global?
        let names: Vec<String> = this.tensor.keys().cloned().collect();
        for n in names {
            let f = this.tensor[&n];
            let mut hit = false;
            for s in &f.body {
                hit |= this.stmt_mentions(&s.v, &this.policy.secret_params);
            }
            this.tensor_secret.insert(n, hit);
        }
        this.summaries = this
            .host
            .keys()
            .map(|n| (n.clone(), Summary::default()))
            .collect();
        this
    }

    fn push(&mut self) {
        self.env.push(BTreeMap::new());
    }
    fn pop(&mut self) {
        self.env.pop();
    }
    fn bind(&mut self, name: &str, l: L) {
        if let Some(top) = self.env.last_mut() {
            top.insert(name.to_string(), l);
        }
    }
    fn local(&self, name: &str) -> Option<L> {
        self.env.iter().rev().find_map(|s| s.get(name).copied())
    }

    fn global(&self, name: &str) -> L {
        if self.policy.secret_params.contains(name) {
            return L::Secret;
        }
        if self.policy.secret_state.contains(name) {
            return L::Secret;
        }
        if let Some((block, _)) = name.split_once('.') {
            if self.policy.secret_state.contains(block)
                || self.policy.secret_state.contains(name)
            {
                return L::Secret;
            }
        }
        L::Public
    }

    fn var(&self, name: &str) -> L {
        self.local(name).unwrap_or_else(|| self.global(name))
    }

    // ---- static scan of tensor bodies (and host bodies) for secrets ----

    fn expr_mentions(&self, e: &Expr, secret: &BTreeSet<String>) -> bool {
        let hit = |name: &str| {
            if secret.contains(name) {
                return true;
            }
            if let Some((block, _)) = name.split_once('.') {
                secret.contains(block) || secret.contains(name)
            } else {
                false
            }
        };
        match e {
            Expr::Ident(n) => hit(n),
            Expr::Field(base, f) => {
                if let Expr::Ident(b) = &base.v {
                    if hit(b) || hit(&format!("{}.{}", b, f.v)) {
                        return true;
                    }
                }
                self.expr_mentions(&base.v, secret)
            }
            Expr::Unary(_, a) | Expr::Transpose(a) | Expr::Try(a) => {
                self.expr_mentions(&a.v, secret)
            }
            Expr::Bin(_, a, b) => {
                self.expr_mentions(&a.v, secret) || self.expr_mentions(&b.v, secret)
            }
            Expr::Call(_, args, named) => {
                args.iter().any(|a| self.expr_mentions(&a.v, secret))
                    || named.iter().any(|(_, a)| self.expr_mentions(&a.v, secret))
            }
            Expr::Uncall(_, args) => args.iter().any(|a| self.expr_mentions(&a.v, secret)),
            Expr::VecLit(xs) => xs.iter().any(|x| self.expr_mentions(&x.v, secret)),
            Expr::MapLit(xs) => xs
                .iter()
                .any(|(k, v)| self.expr_mentions(&k.v, secret) || self.expr_mentions(&v.v, secret)),
            Expr::StructLit(_, fs) => fs.iter().any(|(_, v)| self.expr_mentions(&v.v, secret)),
            Expr::Index(base, idx) => {
                self.expr_mentions(&base.v, secret)
                    || idx.iter().any(|i| match &i.v {
                        Index::Expr(e) => self.expr_mentions(&e.v, secret),
                        Index::Range(a, b) => {
                            a.as_ref().map(|x| self.expr_mentions(&x.v, secret)).unwrap_or(false)
                                || b.as_ref()
                                    .map(|x| self.expr_mentions(&x.v, secret))
                                    .unwrap_or(false)
                        }
                    })
            }
            Expr::Lit(_) | Expr::Int(_) | Expr::Bool(_) | Expr::Str(_) => false,
        }
    }

    fn stmt_mentions(&self, s: &Stmt, secret: &BTreeSet<String>) -> bool {
        match s {
            Stmt::Let { expr, .. } => self.expr_mentions(&expr.v, secret),
            Stmt::Assign { name, expr, .. } => {
                secret.contains(&name.v) || self.expr_mentions(&expr.v, secret)
            }
            Stmt::Store { target, expr, .. } => {
                self.expr_mentions(&target.v, secret) || self.expr_mentions(&expr.v, secret)
            }
            Stmt::If { cond, then, els } => {
                self.expr_mentions(&cond.v, secret)
                    || then.iter().any(|s| self.stmt_mentions(&s.v, secret))
                    || els.iter().any(|s| self.stmt_mentions(&s.v, secret))
            }
            Stmt::RevIf { test, assertion, then, els } => {
                self.expr_mentions(&test.v, secret)
                    || self.expr_mentions(&assertion.v, secret)
                    || then.iter().any(|s| self.stmt_mentions(&s.v, secret))
                    || els.iter().any(|s| self.stmt_mentions(&s.v, secret))
            }
            Stmt::Swap { left, right } => {
                self.expr_mentions(&left.v, secret) || self.expr_mentions(&right.v, secret)
            }
            Stmt::Uncall { name, args } => {
                secret.contains(&name.v)
                    || args.iter().any(|a| self.expr_mentions(&a.v, secret))
            }
            Stmt::Match { expr, arms } => {
                self.expr_mentions(&expr.v, secret)
                    || arms.iter().any(|(_, body)| {
                        body.iter().any(|s| self.stmt_mentions(&s.v, secret))
                    })
            }
            Stmt::While { cond, body } => {
                self.expr_mentions(&cond.v, secret)
                    || body.iter().any(|s| self.stmt_mentions(&s.v, secret))
            }
            Stmt::For { lo, hi, body, .. } => {
                self.expr_mentions(&lo.v, secret)
                    || self.expr_mentions(&hi.v, secret)
                    || body.iter().any(|s| self.stmt_mentions(&s.v, secret))
            }
            Stmt::Return(Some(e)) => self.expr_mentions(&e.v, secret),
            Stmt::Return(None) | Stmt::Break | Stmt::Continue => false,
            Stmt::Expr(e) => self.expr_mentions(&e.v, secret),
        }
    }

    // ---- expression labelling ----

    fn label(&mut self, e: &Expr) -> L {
        let l = match e {
            Expr::Lit(_) | Expr::Int(_) | Expr::Bool(_) | Expr::Str(_) => L::Public,
            Expr::Ident(n) => self.var(n),
            Expr::Field(base, f) => {
                if let Expr::Ident(b) = &base.v {
                    let compound = format!("{}.{}", b, f.v);
                    let g = self.global(&compound);
                    if g.is_secret() {
                        L::Secret
                    } else {
                        self.label(&base.v)
                    }
                } else {
                    self.label(&base.v)
                }
            }
            Expr::Unary(_, a) | Expr::Transpose(a) | Expr::Try(a) => self.label(&a.v),
            Expr::Bin(_, a, b) => self.label(&a.v).join(self.label(&b.v)),
            Expr::VecLit(xs) => xs.iter().fold(L::Public, |acc, x| acc.join(self.label(&x.v))),
            Expr::MapLit(xs) => xs.iter().fold(L::Public, |acc, (k, v)| {
                acc.join(self.label(&k.v)).join(self.label(&v.v))
            }),
            Expr::StructLit(_, fs) => fs
                .iter()
                .fold(L::Public, |acc, (_, v)| acc.join(self.label(&v.v))),
            Expr::Index(base, idx) => {
                let mut l = self.label(&base.v);
                for i in idx {
                    match &i.v {
                        Index::Expr(e) => l = l.join(self.label(&e.v)),
                        Index::Range(a, b) => {
                            if let Some(a) = a {
                                l = l.join(self.label(&a.v));
                            }
                            if let Some(b) = b {
                                l = l.join(self.label(&b.v));
                            }
                        }
                    }
                }
                l
            }
            Expr::Call(name, args, named) => self.call_label(name, args, named),
            Expr::Uncall(name, args) => {
                let argl = args.iter().fold(L::Public, |a, e| a.join(self.label(&e.v)));
                self.secret_seen |= argl.is_secret();
                let s = self.summaries.get(name).copied().unwrap_or_default();
                if self.policy.declassify.contains(name) {
                    let line = args.first().map(|a| a.line).unwrap_or(0);
                    self.release(name, line);
                    L::Public
                } else {
                    s.ret.join(argl)
                }
            }
        };
        if l.is_secret() {
            self.secret_seen = true;
        }
        l
    }

    fn call_label(
        &mut self,
        name: &str,
        args: &[coyote::ast::Sp<Expr>],
        named: &[(coyote::ast::Sp<String>, coyote::ast::Sp<Expr>)],
    ) -> L {
        let mut argl = L::Public;
        for a in args {
            argl = argl.join(self.label(&a.v));
        }
        for (_, a) in named {
            argl = argl.join(self.label(&a.v));
        }
        if argl.is_secret() {
            self.secret_seen = true;
        }

        // observable sinks: secret data may not cross, even implicitly
        if SINK_BUILTINS.contains(&name) {
            if self.collect && (argl.join(self.pc)).is_secret() {
                self.violation(
                    "sink_call",
                    format!(
                        "`{name}` writes {} data to an observable channel",
                        if argl.is_secret() { "secret" } else { "secret-conditioned" }
                    ),
                    args.first().map(|a| a.line).unwrap_or(0),
                );
            }
            return L::Public;
        }

        if self.tensor.contains_key(name) {
            let secret_ref = self.tensor_secret.get(name).copied().unwrap_or(false);
            if self.policy.declassify.contains(name) {
                let line = args.first().map(|a| a.line).unwrap_or(0);
                self.release(name, line);
                return L::Public;
            }
            return argl.join(if secret_ref { L::Secret } else { L::Public });
        }

        if let Some(f) = self.host.get(name).copied() {
            // call-site rule: actual argument level ≤ formal parameter level
            if self.collect {
                for (i, a) in args.iter().enumerate() {
                    if let Some((pname, _)) = f.args.get(i) {
                        let formal = self.policy.param_label(name, &pname.v);
                        let actual = self.label(&a.v).join(self.pc);
                        if actual > formal {
                            self.violation(
                                "call_arg",
                                format!(
                                    "secret argument `{}` enters public parameter `{}.{}`",
                                    expr_name(&a.v),
                                    name,
                                    pname.v
                                ),
                                a.line,
                            );
                        }
                    }
                }
            }
            if self.policy.declassify.contains(name) {
                let line = args.first().map(|a| a.line).unwrap_or(0);
                self.release(name, line);
                return L::Public;
            }
            let s = self.summaries.get(name).copied().unwrap_or_default();
            self.secret_seen |= s.reads_secret;
            return s.ret.join(argl);
        }

        // unknown / extern / pure native: result depends on arguments
        argl
    }

    fn release(&mut self, name: &str, line: usize) {
        if self.collect {
            self.releases.push(json!({
                "function": name,
                "line": line,
                "detail": "declared @declassify — return value endorsed public",
            }));
        }
    }

    fn violation(&mut self, kind: &str, detail: String, line: usize) {
        self.violations.push(json!({
            "kind": kind,
            "function": self.cur,
            "line": line,
            "detail": detail,
        }));
    }

    fn target_label(&mut self, e: &Expr) -> L {
        match e {
            Expr::Ident(n) => self.var(n),
            Expr::Field(base, f) => {
                if let Expr::Ident(b) = &base.v {
                    self.global(&format!("{}.{}", b, f.v))
                } else {
                    L::Public
                }
            }
            Expr::Index(base, idx) => {
                let mut l = self.target_label(&base.v);
                for i in idx {
                    match &i.v {
                        Index::Expr(e) => l = l.join(self.label(&e.v)),
                        Index::Range(a, b) => {
                            if let Some(a) = a {
                                l = l.join(self.label(&a.v));
                            }
                            if let Some(b) = b {
                                l = l.join(self.label(&b.v));
                            }
                        }
                    }
                }
                l
            }
            other => self.label(other),
        }
    }

    // ---- statement walk ----

    fn block(&mut self, body: &[coyote::ast::Sp<Stmt>]) {
        self.push();
        for s in body {
            self.stmt(&s.v);
        }
        self.pop();
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Let { name, expr, .. } => {
                let l = self.label(&expr.v).join(self.pc);
                self.bind(&name.v, l);
            }
            Stmt::Assign { name, expr, .. } => {
                let rhs = self.label(&expr.v).join(self.pc);
                let target = self.var(&name.v);
                if self.collect && rhs > target {
                    self.violation(
                        "assign",
                        format!(
                            "{} value written to {} variable `{}`",
                            rhs.name(),
                            target.name(),
                            name.v
                        ),
                        name.line,
                    );
                }
            }
            Stmt::Store { target, expr, .. } => {
                let rhs = self.label(&expr.v).join(self.pc);
                let t = self.target_label(&target.v);
                if self.collect && rhs > t {
                    self.violation(
                        "store",
                        format!(
                            "{} value stored through a {} target",
                            rhs.name(),
                            t.name()
                        ),
                        target.line,
                    );
                }
            }
            Stmt::If { cond, then, els } => {
                let c = self.label(&cond.v);
                let saved = self.pc;
                self.pc = self.pc.join(c);
                self.block(then);
                self.block(els);
                self.pc = saved;
            }
            Stmt::RevIf { test, assertion, then, els } => {
                let c = self.label(&test.v).join(self.label(&assertion.v));
                let saved = self.pc;
                self.pc = self.pc.join(c);
                self.block(then);
                self.block(els);
                self.pc = saved;
            }
            Stmt::Swap { left, right } => {
                let l = self.label(&left.v).join(self.label(&right.v)).join(self.pc);
                self.secret_seen |= l.is_secret();
            }
            Stmt::Uncall { name, args } => {
                let argl = args.iter().fold(L::Public, |a, e| a.join(self.label(&e.v)));
                let reads = self
                    .summaries
                    .get(&name.v)
                    .map(|s| s.reads_secret)
                    .unwrap_or(false);
                if self.collect && (argl.join(self.pc)).is_secret() && !reads {
                    self.violation(
                        "uncall_arg",
                        format!(
                            "secret argument enters `uncall {}` whose body does not read secrets",
                            name.v
                        ),
                        name.line,
                    );
                }
            }
            Stmt::Match { expr, arms } => {
                let l = self.label(&expr.v);
                let saved = self.pc;
                self.pc = self.pc.join(l);
                for (pat, body) in arms {
                    self.push();
                    if let Pat::Variant { binds, .. } = pat {
                        for b in binds {
                            self.bind(&b.v, l);
                        }
                    }
                    for s in body {
                        self.stmt(&s.v);
                    }
                    self.pop();
                }
                self.pc = saved;
            }
            Stmt::While { cond, body } => {
                let c = self.label(&cond.v);
                let saved = self.pc;
                self.pc = self.pc.join(c);
                self.block(body);
                self.pc = saved;
            }
            Stmt::For { var, lo, hi, body } => {
                let c = self.label(&lo.v).join(self.label(&hi.v));
                let saved = self.pc;
                self.pc = self.pc.join(c);
                self.push();
                self.bind(&var.v, L::Public);
                for s in body {
                    self.stmt(&s.v);
                }
                self.pop();
                self.pc = saved;
            }
            Stmt::Break | Stmt::Continue => {}
            Stmt::Return(Some(e)) => {
                let l = self.label(&e.v).join(self.pc);
                self.ret = self.ret.join(l);
                if self.collect && self.policy.is_sink(&self.cur) && l.is_secret() {
                    self.violation(
                        "sink_return",
                        format!(
                            "`{}` returns {} data across the observable boundary",
                            self.cur,
                            l.name()
                        ),
                        e.line,
                    );
                }
            }
            Stmt::Return(None) => {}
            Stmt::Expr(e) => {
                self.label(&e.v);
            }
        }
    }

    fn reset(&mut self, fname: &str, f: &HFn) {
        self.env.clear();
        self.push();
        for (n, _) in &f.args {
            let l = self.policy.param_label(fname, &n.v);
            self.bind(&n.v, l);
        }
        self.pc = L::Public;
        self.ret = L::Public;
        self.secret_seen = false;
        self.cur = fname.to_string();
    }

    fn summarize(&mut self, fname: &str, f: &HFn) -> Summary {
        self.collect = false;
        self.reset(fname, f);
        for s in &f.body {
            self.stmt(&s.v);
        }
        Summary {
            ret: self.ret,
            reads_secret: self.secret_seen,
        }
    }

    fn analyze(&mut self) {
        // fixed point over summaries (labels only rise)
        let names: Vec<String> = self.host.keys().cloned().collect();
        loop {
            let mut changed = false;
            for n in &names {
                let f = self.host[n];
                let s = self.summarize(n, f);
                let old = self.summaries.get(n).copied().unwrap_or_default();
                if s.ret > old.ret || (s.reads_secret && !old.reads_secret) {
                    self.summaries.insert(n.clone(), Summary {
                        ret: old.ret.join(s.ret),
                        reads_secret: old.reads_secret || s.reads_secret,
                    });
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // final pass: collect violations and releases with full summaries
        self.collect = true;
        for n in &names {
            let f = self.host[n];
            self.reset(n, f);
            for s in &f.body {
                self.stmt(&s.v);
            }
            // sink functions with no explicit return are fine; their
            // returns were checked inline.
            let s = Summary {
                ret: self.ret,
                reads_secret: self.secret_seen,
            };
            self.summaries.insert(n.clone(), s);
        }
    }
}

fn expr_name(e: &Expr) -> String {
    match e {
        Expr::Ident(n) => n.clone(),
        Expr::Field(b, f) => format!("{}.{}", expr_name(&b.v), f.v),
        Expr::Call(n, _, _) | Expr::Uncall(n, _) => format!("{n}(...)"),
        Expr::Int(i) => i.to_string(),
        Expr::Lit(x) => x.to_string(),
        Expr::Str(s) => format!("\"{s}\""),
        Expr::Bool(b) => b.to_string(),
        _ => "expression".to_string(),
    }
}

/// Analyze a parsed program. Returns `(held, claim)`.
pub fn check_source(src: &str, ast: &coyote::ast::Program) -> Result<(bool, Value), String> {
    let policy = parse_policy(src)?;
    let mut a = Analyzer::new(&policy, ast);
    a.analyze();
    a.violations
        .sort_by_key(|v| v["line"].as_u64().unwrap_or(0));

    let mut fns: Vec<Value> = Vec::new();
    let mut all_held = true;
    for (n, s) in &a.summaries {
        let fn_violations: Vec<&Value> = a
            .violations
            .iter()
            .filter(|v| v["function"].as_str() == Some(n.as_str()))
            .collect();
        let held = fn_violations.is_empty();
        all_held &= held;
        fns.push(json!({
            "name": n,
            "return": s.ret.name(),
            "reads_secret": s.reads_secret,
            "declassified": policy.declassify.contains(n),
            "sink": policy.is_sink(n),
            "held": held,
            "violations": fn_violations.len(),
        }));
    }
    // tensor fns are classified statically: does the body name a secret?
    let tensor_fns: Vec<Value> = a
        .tensor_secret
        .iter()
        .map(|(n, s)| {
            json!({
                "name": n,
                "reads_secret": s,
                "declassified": a.policy.declassify.contains(n),
            })
        })
        .collect();
    // de-duplicate releases (one per site is enough to audit)
    let mut seen = BTreeSet::new();
    let mut releases = Vec::new();
    for r in &a.releases {
        let key = r["function"].as_str().unwrap_or("").to_string();
        if seen.insert(key) {
            releases.push(r.clone());
        }
    }
    let held = all_held && a.violations.is_empty();
    let policy = a.policy.clone();
    Ok((
        held,
        json!({
            "held": held,
            "lattice": "public ⊑ secret",
            "secrets": {
                "params": policy.secret_params,
                "state": policy.secret_state,
                "args": policy.secret_args,
            },
            "sinks": {
                "builtins": SINK_BUILTINS,
                "functions": {
                    "default": ["main"],
                    "declared": policy.sinks,
                },
            },
            "functions": fns,
            "tensor_functions": tensor_fns,
            "releases": releases,
            "violations": a.violations,
            "note": if held {
                "no secret reaches an observable channel without an audited declassification"
            } else {
                "secret data reaches a public channel — the organism leaks its internals"
            },
        }),
    ))
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple flow <file.cy> [--json]");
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
                    "mode": "flow",
                    "claim": claim,
                    "verdict": if held { "pass" } else { "fail" },
                }))
                .unwrap()
            );
        } else {
            println!("flow — {file}");
            println!("  lattice public ⊑ secret · default sink main");
            if let Some(vs) = claim["violations"].as_array() {
                if vs.is_empty() {
                    println!("  ✓ no secret crosses the observable boundary");
                } else {
                    for v in vs {
                        println!(
                            "  ✗ [{}] line {} — {}",
                            v["kind"].as_str().unwrap_or("?"),
                            v["line"].as_u64().unwrap_or(0),
                            v["detail"].as_str().unwrap_or("")
                        );
                    }
                }
            }
            if let Some(rs) = claim["releases"].as_array() {
                if !rs.is_empty() {
                    print!("  releases:");
                    for r in rs {
                        print!(" {}", r["function"].as_str().unwrap_or("?"));
                    }
                    println!();
                }
            }
            if let Some(fs) = claim["functions"].as_array() {
                for f in fs {
                    println!(
                        "  {} {:<18} return:{} reads_secret:{}",
                        if f["held"].as_bool().unwrap_or(false) {
                            "✓"
                        } else {
                            "✗"
                        },
                        f["name"].as_str().unwrap_or("?"),
                        f["return"].as_str().unwrap_or("?"),
                        f["reads_secret"].as_bool().unwrap_or(false),
                    );
                }
            }
            if let Some(fs) = claim["tensor_functions"].as_array() {
                for f in fs {
                    if f["reads_secret"].as_bool().unwrap_or(false) {
                        println!(
                            "  · tensor {:<11} reads_secret:true{}",
                            f["name"].as_str().unwrap_or("?"),
                            if f["declassified"].as_bool().unwrap_or(false) {
                                " (declassified)"
                            } else {
                                ""
                            }
                        );
                    }
                }
            }
            println!(
                "{}",
                if held {
                    "✓ pass — internals are noninterfering with the observable boundary"
                } else {
                    "✗ fail — secret data reaches a public channel"
                }
            );
        }
        if held {
            Ok(())
        } else {
            Err("noninterference violated".into())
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

    #[test]
    fn parses_policy() {
        let p = parse_policy(
            "// @secret param:root\n// @secret state:kv.k\n// @secret arg:gate.k\n// @declassify infer\n// @sink report\n",
        )
        .unwrap();
        assert!(p.secret_params.contains("root"));
        assert!(p.secret_state.contains("kv.k"));
        assert!(p.secret_args["gate"].contains("k"));
        assert!(p.declassify.contains("infer"));
        assert!(p.sinks.contains("report"));
        assert!(p.is_sink("main"));
    }

    #[test]
    fn unknown_selector_is_an_error() {
        assert!(parse_policy("// @secret entropy:3\n").is_err());
    }

    #[test]
    fn public_program_is_clean() {
        let (src, ast) = checked(
            r#"
            host fn inc(x: i64) -> i64 { return x + 1; }
            host fn main() -> i64 {
                let y = inc(2);
                return y;
            }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held, "public program must pass: {claim}");
    }

    #[test]
    fn explicit_leak_is_caught() {
        let (src, ast) = checked(
            r#"
            // @secret arg:leak.k
            host fn leak(k: i64) -> i64 {
                var o = 0;
                o = k;
                return o;
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "explicit leak must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"assign"), "{claim}");
    }

    #[test]
    fn implicit_leak_is_caught() {
        let (src, ast) = checked(
            r#"
            // @secret arg:leak.k
            host fn leak(k: i64) -> i64 {
                var o = 0;
                if k == 0 { o = 1; }
                return o;
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "implicit leak must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"assign"), "{claim}");
    }

    #[test]
    fn sink_leak_is_caught() {
        let (src, ast) = checked(
            r#"
            // @secret arg:emit.k
            host fn emit(k: i64) -> i64 {
                print("key is", k);
                return 0;
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "print of a secret must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"sink_call"), "{claim}");
    }

    #[test]
    fn secret_arg_into_public_param_is_caught() {
        let (src, ast) = checked(
            r#"
            // @secret arg:caller.k
            host fn helper(x: i64) -> i64 { return x; }
            host fn caller(k: i64) -> i64 {
                return helper(k);
            }
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "secret into public param must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"call_arg"), "{claim}");
    }

    #[test]
    fn main_returning_secret_is_caught() {
        let (src, ast) = checked(
            r#"
            // @secret arg:leak.k
            host fn leak(k: i64) -> i64 { return k; }
            host fn main() -> i64 {
                return leak(7);
            }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(!held, "main returning secret must fail: {claim}");
        let kinds: Vec<&str> = claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["kind"].as_str().unwrap_or(""))
            .collect();
        assert!(kinds.contains(&"sink_return") || kinds.contains(&"call_arg"), "{claim}");
    }

    #[test]
    fn declassification_releases_and_is_audited() {
        let (src, ast) = checked(
            r#"
            // @secret arg:model.k
            // @declassify model
            host fn model(k: i64) -> i64 { return k * 2; }
            host fn main() -> i64 {
                return model(21);
            }
            "#,
        );
        let (held, claim) = check_source(&src, &ast).unwrap();
        assert!(held, "declassified model must pass: {claim}");
        let releases = claim["releases"].as_array().unwrap();
        assert_eq!(releases.len(), 1);
        assert_eq!(releases[0]["function"], "model");
    }

    #[test]
    fn sealed_param_is_secret_without_directive() {
        let (src, ast) = checked(
            r#"
            param root: sealed f16[8]
            host fn main() -> i64 { return 0; }
            "#,
        );
        let (_held, claim) = check_source(&src, &ast).unwrap();
        assert!(
            claim["secrets"]["params"]
                .as_array()
                .map(|a| a.iter().any(|v| v == "root"))
                .unwrap_or(false),
            "sealed params are secret by default: {claim}"
        );
    }
}
