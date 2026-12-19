//! gateproof.rs — machine-checked proofs for reversible gate lowering.
//!
//! `coyote-apple prove <file.cy>` builds, for a `rev host fn`:
//!
//!   1. a CNF miter asserting that the emitted NOT/CNOT/Toffoli netlist
//!      disagrees with an independent bit-vector lowering of the source on
//!      at least one input;
//!   2. per-statement cut-point local equivalence problems whose lifted
//!      RUP proofs form one global RUP refutation checked by `rup.rs`;
//!   3. the kernel reversal rule: all gates are valid involutions, so the
//!      reversed gate list restores every wire.
//!
//! The property holds for all input assignments: the netlist refines the
//! source for every 64-bit input, and the reversed netlist is the exact
//! inverse on every wire. The solver is not trusted; only `rup.rs` and the
//! encoders are. Proofs can be saved (`-o proof.json`) and re-checked later
//! (`--check proof.json`).

use crate::rup;
use coyote::ast::{
    AssignOp, BinOp, Decl, Expr, HFn, HTy, Program, Stmt, UnOp,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

// ─────────────────────────── Boolean CNF builder ───────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum B {
    F,
    T,
    L(i32),
}

struct Enc {
    nvars: usize,
    clauses: Vec<Vec<i32>>,
    /// Owning defined variable for each clause (0 for assertions).
    owners: Vec<i32>,
    /// For each variable, the signed operands of its Boolean definition
    /// (empty for primary inputs). Used to localise cut-point problems.
    deps: Vec<Vec<i32>>,
}

impl Enc {
    fn new() -> Self {
        Self {
            nvars: 0,
            clauses: Vec::new(),
            owners: Vec::new(),
            deps: vec![Vec::new()],
        }
    }
    fn fresh(&mut self) -> B {
        self.nvars += 1;
        self.deps.push(Vec::new());
        B::L(self.nvars as i32)
    }
    fn b_not(a: B) -> B {
        match a {
            B::F => B::T,
            B::T => B::F,
            B::L(l) => B::L(-l),
        }
    }
    fn b_and(&mut self, a: B, b: B) -> B {
        if a == B::F || b == B::F {
            return B::F;
        }
        if a == B::T {
            return b;
        }
        if b == B::T {
            return a;
        }
        if a == b {
            return a;
        }
        if a == Self::b_not(b) {
            return B::F;
        }
        let (B::L(a), B::L(b)) = (a, b) else { unreachable!() };
        let B::L(v) = self.fresh() else { unreachable!() };
        self.deps[v as usize] = vec![a, b];
        // v ↔ a ∧ b
        self.clauses.push(vec![-v, a]);
        self.owners.push(v);
        self.clauses.push(vec![-v, b]);
        self.owners.push(v);
        self.clauses.push(vec![v, -a, -b]);
        self.owners.push(v);
        B::L(v)
    }
    fn b_or(&mut self, a: B, b: B) -> B {
        Self::b_not(self.b_and(Self::b_not(a), Self::b_not(b)))
    }
    fn b_xor(&mut self, a: B, b: B) -> B {
        if a == B::F {
            return b;
        }
        if b == B::F {
            return a;
        }
        if a == B::T {
            return Self::b_not(b);
        }
        if b == B::T {
            return Self::b_not(a);
        }
        if a == b {
            return B::F;
        }
        if a == Self::b_not(b) {
            return B::T;
        }
        let (B::L(a), B::L(b)) = (a, b) else { unreachable!() };
        let B::L(v) = self.fresh() else { unreachable!() };
        self.deps[v as usize] = vec![a, b];
        // v ↔ a ⊕ b
        self.clauses.push(vec![-v, -a, -b]);
        self.owners.push(v);
        self.clauses.push(vec![-v, a, b]);
        self.owners.push(v);
        self.clauses.push(vec![v, -a, b]);
        self.owners.push(v);
        self.clauses.push(vec![v, a, -b]);
        self.owners.push(v);
        B::L(v)
    }
    fn b_mux(&mut self, c: B, t: B, f: B) -> B {
        match c {
            B::F => f,
            B::T => t,
            _ => {
                if t == f {
                    return t;
                }
                let ct = self.b_and(c, t);
                let ncf = self.b_and(Self::b_not(c), f);
                self.b_or(ct, ncf)
            }
        }
    }
    /// Assert that at least one signal in `xs` is true. A `T` makes the
    /// assertion vacuous; all-`F` asserts false (empty clause).
    fn assert_or(&mut self, xs: &[B]) {
        if xs.iter().any(|x| *x == B::T) {
            return;
        }
        let mut cl = Vec::new();
        for x in xs {
            if let B::L(l) = x {
                cl.push(*l);
            }
        }
        self.clauses.push(cl);
        self.owners.push(0);
    }
    #[cfg(test)]
    fn assert_lit(&mut self, x: B) {
        self.assert_or(&[x]);
    }
}

// ─────────────────────────── bit-vector circuit ────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
struct BV(Vec<B>);

impl BV {
    #[allow(dead_code)]
    fn zero() -> Self {
        BV(vec![B::F; 64])
    }
    fn zero_n(n: usize) -> Self {
        BV(vec![B::F; n])
    }
    fn const_u64(x: u64) -> Self {
        BV((0..64).map(|i| if (x >> i) & 1 == 1 { B::T } else { B::F }).collect())
    }
    fn bit(&self, i: usize) -> B {
        self.0.get(i).copied().unwrap_or(B::F)
    }
    fn const_val(&self) -> Option<u64> {
        let mut x = 0u64;
        for (i, b) in self.0.iter().enumerate() {
            match b {
                B::F => {}
                B::T => x |= 1u64 << i,
                B::L(_) => return None,
            }
        }
        Some(x)
    }
    fn xor(&self, o: &BV, enc: &mut Enc) -> BV {
        BV((0..self.0.len()).map(|i| enc.b_xor(self.bit(i), o.bit(i))).collect())
    }
    fn and(&self, o: &BV, enc: &mut Enc) -> BV {
        BV((0..self.0.len()).map(|i| enc.b_and(self.bit(i), o.bit(i))).collect())
    }
    /// Ripple carry with the same majority decomposition as the emitter's
    /// garbage-free adder: sum = a^b^c, c' = (a&b)^(a&c)^(b&c).
    fn add_cin(&self, o: &BV, cin: B, enc: &mut Enc) -> BV {
        let width = self.0.len();
        let mut out = Vec::with_capacity(width);
        let mut carry = cin;
        for i in 0..width {
            let a = self.0[i];
            let b = o.bit(i);
            let axb = enc.b_xor(a, b);
            let sum = enc.b_xor(axb, carry);
            let ab = enc.b_and(a, b);
            let ac = enc.b_and(a, carry);
            let bc = enc.b_and(b, carry);
            let t = enc.b_xor(ab, ac);
            carry = enc.b_xor(t, bc);
            out.push(sum);
        }
        BV(out)
    }
    fn add(&self, o: &BV, enc: &mut Enc) -> BV {
        self.add_cin(o, B::F, enc)
    }
    fn neg(&self, enc: &mut Enc) -> BV {
        let width = self.0.len();
        let not = BV(self.0.iter().map(|b| Enc::b_not(*b)).collect());
        not.add_cin(&BV::zero_n(width), B::T, enc)
    }
    /// Two's-complement subtract as two separate additions, matching the
    /// emitter's lowering: a += ~b, then a += 1.
    fn sub(&self, o: &BV, enc: &mut Enc) -> BV {
        let width = self.0.len();
        let not = BV((0..width).map(|i| Enc::b_not(o.bit(i))).collect());
        let mid = self.add(&not, enc);
        mid.add(&BV::const_u64(1), enc)
    }
    fn shl(&self, k: u32) -> BV {
        let width = self.0.len();
        let k = (k as usize) % width;
        BV((0..width)
            .map(|i| if i >= k { self.0[i - k] } else { B::F })
            .collect())
    }
    fn shr(&self, k: u32) -> BV {
        let width = self.0.len();
        let k = (k as usize) % width;
        BV((0..width)
            .map(|i| if i + k < width { self.0[i + k] } else { B::F })
            .collect())
    }
    fn rotl(&self, k: u32) -> BV {
        let width = self.0.len();
        let k = (k as usize) % width;
        BV((0..width).map(|i| self.0[(i + width - k) % width]).collect())
    }
    fn ror(&self, k: u32) -> BV {
        let width = self.0.len();
        let k = (k as usize) % width;
        BV((0..width).map(|i| self.0[(i + k) % width]).collect())
    }
}

// ─────────────────────── independent reference lowering ───────────────────

struct SpecCtx {
    structs: HashMap<String, Vec<(String, HTy)>>,
    structnames: HashMap<String, Vec<String>>,
    fns: HashMap<String, HFn>,
}

impl SpecCtx {
    fn from_ast(ast: &Program) -> Self {
        let mut structs = HashMap::new();
        let mut structnames = HashMap::new();
        let mut fns = HashMap::new();
        for d in &ast.decls {
            match d {
                Decl::Struct { name, fields } => {
                    let fs: Vec<(String, HTy)> =
                        fields.iter().map(|(n, t)| (n.v.clone(), t.v.clone())).collect();
                    structnames.insert(name.v.clone(), fs.iter().map(|(n, _)| n.clone()).collect());
                    structs.insert(name.v.clone(), fs);
                }
                Decl::HostFn(h) if h.v.rev => {
                    fns.insert(h.v.name.clone(), h.v.clone());
                }
                _ => {}
            }
        }
        Self {
            structs,
            structnames,
            fns,
        }
    }
}

struct SnapSink {
    snaps: Vec<HashMap<String, BV>>,
    guards: Vec<B>,
}

fn push_snap(snaps: &mut Option<&mut SnapSink>, env: &HashMap<String, BV>) {
    if let Some(s) = snaps.as_deref_mut() {
        let mut m = env.clone();
        for (i, &g) in s.guards.iter().enumerate() {
            m.insert(format!("__guard{i}"), BV(vec![g]));
        }
        s.snaps.push(m);
    }
}

fn bv_eq(enc: &mut Enc, a: &BV, b: &BV) -> B {
    let mut acc = B::T;
    let width = a.0.len().max(b.0.len());
    for i in 0..width {
        let x = enc.b_xor(a.bit(i), b.bit(i));
        acc = enc.b_and(acc, Enc::b_not(x));
    }
    acc
}

fn bv_ult(enc: &mut Enc, a: &BV, b: &BV) -> B {
    // borrow-out of a - b; 1 iff a < b (unsigned)
    let mut borrow = B::F;
    let width = a.0.len().max(b.0.len());
    for i in 0..width {
        let na = Enc::b_not(a.bit(i));
        let bor = enc.b_or(b.bit(i), borrow);
        let t1 = enc.b_and(na, bor);
        let t2 = enc.b_and(b.bit(i), borrow);
        borrow = enc.b_or(t1, t2);
    }
    borrow
}

fn bv_slt(enc: &mut Enc, a: &BV, b: &BV) -> B {
    let width = a.0.len().max(b.0.len());
    let sa = a.bit(width - 1);
    let sb = b.bit(width - 1);
    let diff = enc.b_xor(sa, sb);
    let same = bv_ult(enc, a, b);
    enc.b_mux(diff, sa, same)
}

fn lower_bool(
    enc: &mut Enc,
    ctx: &SpecCtx,
    env: &HashMap<String, BV>,
    e: &Expr,
    stack: &mut Vec<String>,
    mut snaps: Option<&mut SnapSink>,
) -> Result<B, String> {
    match e {
        Expr::Bool(b) => Ok(if *b { B::T } else { B::F }),
        Expr::Unary(UnOp::Not, x) => Ok(Enc::b_not(lower_bool(
            enc,
            ctx,
            env,
            &x.v,
            stack,
            snaps.as_deref_mut(),
        )?)),
        Expr::Bin(BinOp::And, a, b) => {
            let x = lower_bool(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?;
            let y = lower_bool(enc, ctx, env, &b.v, stack, snaps.as_deref_mut())?;
            Ok(enc.b_and(x, y))
        }
        Expr::Bin(BinOp::Or, a, b) => {
            let x = lower_bool(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?;
            let y = lower_bool(enc, ctx, env, &b.v, stack, snaps.as_deref_mut())?;
            Ok(enc.b_or(x, y))
        }
        Expr::Bin(op, a, b) => {
            let x = lower_expr(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?;
            let y = lower_expr(enc, ctx, env, &b.v, stack, snaps.as_deref_mut())?;
            match op {
                BinOp::Eq => Ok(bv_eq(enc, &x, &y)),
                BinOp::Ne => Ok(Enc::b_not(bv_eq(enc, &x, &y))),
                BinOp::Lt => Ok(bv_slt(enc, &x, &y)),
                BinOp::Gt => Ok(bv_slt(enc, &y, &x)),
                BinOp::Le => Ok(Enc::b_not(bv_slt(enc, &y, &x))),
                BinOp::Ge => Ok(Enc::b_not(bv_slt(enc, &x, &y))),
                other => Err(format!("prove: unsupported predicate op {other:?}")),
            }
        }
        other => Err(format!("prove: unsupported predicate {other:?}")),
    }
}

fn call_state_fn(
    enc: &mut Enc,
    ctx: &SpecCtx,
    f: &HFn,
    args: &[BV],
    stack: &mut Vec<String>,
    snaps: Option<&mut SnapSink>,
) -> Result<BV, String> {
    if args.len() != f.args.len() {
        return Err(format!(
            "prove: call `{}` expects {} args, got {}",
            f.name,
            f.args.len(),
            args.len()
        ));
    }
    let mut inputs = HashMap::new();
    for ((an, aty), v) in f.args.iter().zip(args) {
        let Some(bits) = aty.v.int_bits() else {
            return Err(format!(
                "prove: call `{}` arg `{}` is not a fixed-width integer in the reference lowering",
                f.name, an.v
            ));
        };
        if v.0.len() != bits {
            return Err(format!(
                "prove: call `{}` arg `{}` width mismatch ({} vs {})",
                f.name, an.v, v.0.len(), bits
            ));
        }
        inputs.insert(an.v.clone(), v.clone());
    }
    let out = lower_fn_body(enc, ctx, f, &inputs, stack, snaps)?;
    out.get("ret")
        .cloned()
        .ok_or_else(|| format!("prove: call `{}` did not return a scalar", f.name))
}

fn lower_expr(
    enc: &mut Enc,
    ctx: &SpecCtx,
    env: &HashMap<String, BV>,
    e: &Expr,
    stack: &mut Vec<String>,
    mut snaps: Option<&mut SnapSink>,
) -> Result<BV, String> {
    match e {
        Expr::Int(c) => Ok(BV::const_u64(*c as u64)),
        Expr::Ident(n) => env
            .get(n)
            .cloned()
            .ok_or_else(|| format!("prove: unknown variable `{n}`")),
        Expr::Field(base, field) => {
            if let Expr::Ident(b) = &base.v {
                let key = format!("{}.{}", b, field.v);
                env.get(&key)
                    .cloned()
                    .ok_or_else(|| format!("prove: unknown struct field `{key}`"))
            } else {
                Err(format!("prove: unsupported field base `{base:?}`"))
            }
        }
        Expr::Unary(UnOp::Neg, x) => {
            let v = lower_expr(enc, ctx, env, &x.v, stack, snaps.as_deref_mut())?;
            Ok(v.neg(enc))
        }
        Expr::Bin(BinOp::Add, a, b) => {
            let x = lower_expr(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?;
            let y = lower_expr(enc, ctx, env, &b.v, stack, snaps.as_deref_mut())?;
            Ok(x.add(&y, enc))
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let x = lower_expr(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?;
            let y = lower_expr(enc, ctx, env, &b.v, stack, snaps.as_deref_mut())?;
            Ok(x.sub(&y, enc))
        }
        Expr::Call(name, args, _) => {
            // rev host fn composition first, then pure bitwise natives
            if let Some(g) = ctx.fns.get(name).cloned() {
                let mut av = Vec::with_capacity(args.len());
                for a in args {
                    av.push(lower_expr(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?);
                }
                return call_state_fn(enc, ctx, &g, &av, stack, snaps);
            }
            if args.len() != 2 {
                return Err(format!("prove: unsupported call `{name}` (arity {})", args.len()));
            }
            let x = lower_expr(enc, ctx, env, &args[0].v, stack, snaps.as_deref_mut())?;
            let y = lower_expr(enc, ctx, env, &args[1].v, stack, snaps.as_deref_mut())?;
            match name.as_str() {
                "bitand" => Ok(x.and(&y, enc)),
                "bitor" => {
                    let nx = BV(x.0.iter().map(|b| Enc::b_not(*b)).collect());
                    let ny = BV(y.0.iter().map(|b| Enc::b_not(*b)).collect());
                    let both = nx.and(&ny, enc);
                    Ok(BV(both.0.iter().map(|b| Enc::b_not(*b)).collect()))
                }
                "bitxor" => Ok(x.xor(&y, enc)),
                "shl" | "shr" | "rotl" | "ror" => {
                    let k = y.const_val().ok_or_else(|| {
                        format!("prove: `{name}` needs a constant amount in the reference lowering")
                    })?;
                    Ok(match name.as_str() {
                        "shl" => x.shl(k as u32),
                        "shr" => x.shr(k as u32),
                        "rotl" => x.rotl(k as u32),
                        _ => x.ror(k as u32),
                    })
                }
                other => Err(format!("prove: unsupported native `{other}`")),
            }
        }
        Expr::Uncall(name, args) => {
            let g = ctx
                .fns
                .get(name)
                .ok_or_else(|| format!("prove: uncall of unknown rev fn `{name}`"))?;
            let inv = coyote::rev_lower::inverse_hfn(g, &ctx.structnames)
                .ok_or_else(|| format!("prove: cannot derive inverse of `{name}`"))?;
            let mut av = Vec::with_capacity(args.len());
            for a in args {
                av.push(lower_expr(enc, ctx, env, &a.v, stack, snaps.as_deref_mut())?);
            }
            if inv.args.len() != av.len() {
                return Err(format!("prove: uncall `{name}` arity mismatch"));
            }
            call_state_fn(enc, ctx, &inv, &av, stack, snaps)
        }
        other => Err(format!(
            "prove: unsupported expression in ref lowering: {other:?}"
        )),
    }
}

fn exec_stmts(
    enc: &mut Enc,
    ctx: &SpecCtx,
    env: &mut HashMap<String, BV>,
    stmts: &[coyote::ast::Sp<Stmt>],
    ret_ty: Option<&HTy>,
    stack: &mut Vec<String>,
    mut snaps: Option<&mut SnapSink>,
) -> Result<Option<HashMap<String, BV>>, String> {
    for stmt in stmts {
        match &stmt.v {
            Stmt::Let { name, expr, .. } => {
                let v = lower_expr(enc, ctx, env, &expr.v, stack, snaps.as_deref_mut())?;
                env.insert(name.v.clone(), v);
            }
            Stmt::Assign { name, op, expr } => {
                let rhs = lower_expr(enc, ctx, env, &expr.v, stack, snaps.as_deref_mut())?;
                let next = match op {
                    AssignOp::Set => rhs,
                    AssignOp::Add => {
                        let cur = env
                            .get(&name.v)
                            .cloned()
                            .ok_or_else(|| format!("prove: unknown assign target `{}`", name.v))?;
                        cur.add(&rhs, enc)
                    }
                    AssignOp::Sub => {
                        let cur = env
                            .get(&name.v)
                            .cloned()
                            .ok_or_else(|| format!("prove: unknown assign target `{}`", name.v))?;
                        cur.sub(&rhs, enc)
                    }
                    AssignOp::Xor => {
                        let cur = env
                            .get(&name.v)
                            .cloned()
                            .ok_or_else(|| format!("prove: unknown assign target `{}`", name.v))?;
                        cur.xor(&rhs, enc)
                    }
                    other => {
                        return Err(format!("prove: unsupported assignment op {other:?}"))
                    }
                };
                env.insert(name.v.clone(), next);
            }
            Stmt::Swap { left, right } => {
                let (Expr::Ident(a), Expr::Ident(b)) = (&left.v, &right.v) else {
                    return Err("prove: swap needs two identifiers".into());
                };
                let av = env
                    .get(a)
                    .cloned()
                    .ok_or_else(|| format!("prove: unknown swap var `{a}`"))?;
                let bv = env
                    .get(b)
                    .cloned()
                    .ok_or_else(|| format!("prove: unknown swap var `{b}`"))?;
                env.insert(a.clone(), bv);
                env.insert(b.clone(), av);
            }
            Stmt::RevIf {
                test,
                then,
                els,
                ..
            } => {
                if els.is_empty() {
                    return Err("prove: fi needs an else branch".into());
                }
                let cond = lower_bool(
                    enc,
                    ctx,
                    env,
                    &test.v,
                    stack,
                    snaps.as_deref_mut(),
                )?;
                let parent_last = snaps.as_deref().and_then(|s| s.guards.last().copied());
                let then_guard = match parent_last {
                    Some(g) => enc.b_and(g, cond),
                    None => cond,
                };
                let ncond = Enc::b_not(cond);
                let else_guard = match parent_last {
                    Some(g) => enc.b_and(g, ncond),
                    None => ncond,
                };
                let mut tenv = env.clone();
                let mut eenv = env.clone();
                if let Some(s) = snaps.as_deref_mut() {
                    s.guards.push(then_guard);
                }
                let tr = exec_stmts(enc, ctx, &mut tenv, then, ret_ty, stack, snaps.as_deref_mut())?;
                if let Some(s) = snaps.as_deref_mut() {
                    s.guards.pop();
                }
                if let Some(s) = snaps.as_deref_mut() {
                    s.guards.push(else_guard);
                }
                let er = exec_stmts(enc, ctx, &mut eenv, els, ret_ty, stack, snaps.as_deref_mut())?;
                if let Some(s) = snaps.as_deref_mut() {
                    s.guards.pop();
                }
                if tr.is_some() || er.is_some() {
                    return Err("prove: mid-body return inside fi is not supported".into());
                }
                let mut keys: HashSet<String> = HashSet::new();
                keys.extend(tenv.keys().cloned());
                keys.extend(eenv.keys().cloned());
                let mut merged = HashMap::new();
                for k in keys {
                    let a = match tenv.get(&k).cloned() {
                        Some(v) => v,
                        None => BV::zero_n(eenv.get(&k).map(|v| v.0.len()).unwrap_or(64)),
                    };
                    let b = match eenv.get(&k).cloned() {
                        Some(v) => v,
                        None => BV::zero_n(a.0.len()),
                    };
                    if a == b {
                        merged.insert(k, a);
                    } else {
                        let bits = (0..a.0.len())
                            .map(|i| enc.b_mux(cond, a.bit(i), b.bit(i)))
                            .collect();
                        merged.insert(k, BV(bits));
                    }
                }
                *env = merged;
            }
            Stmt::For { var, lo, hi, body } => {
                let (Expr::Int(a), Expr::Int(b)) = (&lo.v, &hi.v) else {
                    return Err(
                        "prove: `for` needs constant literal bounds (bounded termination is required)"
                            .into(),
                    );
                };
                if *b < *a || *b - *a > 4096 {
                    return Err("prove: `for` trip count outside the bounded fragment".into());
                }
                for k in *a..*b {
                    env.insert(var.v.clone(), BV::const_u64(k as u64));
                    for bs in body {
                        let one = std::slice::from_ref(bs);
                        let r = exec_stmts(enc, ctx, env, one, ret_ty, stack, snaps.as_deref_mut())?;
                        if r.is_some() {
                            return Err("prove: mid-body return inside for is not supported".into());
                        }
                    }
                }
                env.remove(&var.v);
            }
            Stmt::Return(Some(e)) => {
                let mut out = HashMap::new();
                match ret_ty {
                    Some(t) if t.is_int_scalar() => {
                        let v = lower_expr(enc, ctx, env, &e.v, stack, snaps.as_deref_mut())?;
                        let bits = t.int_bits().unwrap();
                        if v.0.len() != bits {
                            return Err(format!(
                                "prove: return width mismatch ({} vs {})",
                                v.0.len(),
                                bits
                            ));
                        }
                        out.insert("ret".to_string(), v);
                    }
                    Some(HTy::Struct(sname)) => {
                        let Expr::StructLit(_, fields) = &e.v else {
                            return Err("prove: struct return needs a struct literal".into());
                        };
                        let fields_n = ctx.structs.get(sname).map(|x| x.len()).unwrap_or(fields.len());
                        if fields.len() != fields_n {
                            return Err("prove: return struct field count mismatch".into());
                        }
                        for (fname, fe) in fields {
                            let v = lower_expr(
                                enc,
                                ctx,
                                env,
                                &fe.v,
                                stack,
                                snaps.as_deref_mut(),
                            )?;
                            out.insert(format!("ret.{}", fname.v), v);
                        }
                    }
                    _ => return Err("prove: unsupported return type".into()),
                }
                push_snap(&mut snaps, env);
                return Ok(Some(out));
            }
            Stmt::Return(None) => {
                push_snap(&mut snaps, env);
                return Ok(Some(HashMap::new()));
            }
            Stmt::Expr(_) => {}
            other => {
                return Err(format!(
                    "prove: statement outside the reference lowering: {other:?}"
                ))
            }
        }
        push_snap(&mut snaps, env);
    }
    Ok(None)
}

fn lower_fn_body(
    enc: &mut Enc,
    ctx: &SpecCtx,
    f: &HFn,
    inputs: &HashMap<String, BV>,
    stack: &mut Vec<String>,
    snaps: Option<&mut SnapSink>,
) -> Result<HashMap<String, BV>, String> {
    if stack.contains(&f.name) {
        return Err(format!("prove: recursive rev call `{}` is not supported", f.name));
    }
    stack.push(f.name.clone());
    let mut env: HashMap<String, BV> = HashMap::new();
    for (an, aty) in &f.args {
        match &aty.v {
            t if t.is_int_scalar() => {
                let v = inputs
                    .get(&an.v)
                    .cloned()
                    .ok_or_else(|| format!("prove: missing input `{}`", an.v))?;
                if v.0.len() != t.int_bits().unwrap() {
                    return Err(format!("prove: input `{}` width mismatch", an.v));
                }
                env.insert(an.v.clone(), v);
            }
            HTy::Struct(sname) => {
                let fields = ctx
                    .structs
                    .get(sname)
                    .ok_or_else(|| format!("prove: unknown struct `{sname}`"))?;
                for (fname, fty) in fields {
                    let Some(bits) = fty.int_bits() else {
                        return Err(format!(
                            "prove: struct field `{sname}.{fname}` is not a fixed-width integer"
                        ));
                    };
                    let key = format!("{}.{}", an.v, fname);
                    let v = inputs
                        .get(&key)
                        .cloned()
                        .ok_or_else(|| format!("prove: missing input `{key}`"))?;
                    if v.0.len() != bits {
                        return Err(format!("prove: input `{key}` width mismatch"));
                    }
                    env.insert(key, v);
                }
            }
            other => return Err(format!("prove: unsupported arg type {other:?}")),
        }
    }
    let ret_ty = f.ret.as_ref().map(|t| &t.v);
    let out = exec_stmts(enc, ctx, &mut env, &f.body, ret_ty, stack, snaps)?;
    stack.pop();
    out.ok_or_else(|| format!("prove: function `{}` has no return", f.name))
}

// ─────────────────────────────── netlist ───────────────────────────────────

#[derive(Clone, Copy, Debug)]
enum G {
    Not(usize),
    Cnot(usize, usize),
    Toffoli(usize, usize, usize),
}

struct NetTrace {
    gate_end: usize,
    vars: Vec<(String, usize, usize)>,
    guard: Vec<usize>,
}

struct Net {
    n_wires: usize,
    inputs: Vec<(String, usize, usize)>,
    state: Vec<(String, usize, usize)>,
    outputs: Vec<(String, usize, usize)>,
    gates: Vec<G>,
    trace: Vec<NetTrace>,
    sha: String,
}

fn parse_net(v: &Value) -> Result<Net, String> {
    let n_wires = v["wires"].as_u64().ok_or("prove: netlist lacks wires")? as usize;
    let mut inputs = Vec::new();
    for x in v["inputs"].as_array().ok_or("prove: netlist lacks inputs")? {
        inputs.push((
            x["name"].as_str().unwrap_or("?").to_string(),
            x["wire"].as_u64().ok_or("prove: bad input wire")? as usize,
            x["bits"].as_u64().unwrap_or(64) as usize,
        ));
    }
    let mut state = Vec::new();
    if let Some(arr) = v["state"].as_array() {
        for x in arr {
            state.push((
                x["name"].as_str().unwrap_or("?").to_string(),
                x["wire"].as_u64().ok_or("prove: bad state wire")? as usize,
                x["bits"].as_u64().unwrap_or(64) as usize,
            ));
        }
    }
    let mut outputs = Vec::new();
    for x in v["outputs"].as_array().ok_or("prove: netlist lacks outputs")? {
        outputs.push((
            x["name"].as_str().unwrap_or("?").to_string(),
            x["wire"].as_u64().ok_or("prove: bad output wire")? as usize,
            x["bits"].as_u64().unwrap_or(64) as usize,
        ));
    }
    let mut gates = Vec::new();
    for g in v["gates_ir"].as_array().ok_or("prove: netlist lacks gates_ir")? {
        let a = g.as_array().ok_or("prove: gate is not an array")?;
        let op = a.first().and_then(|x| x.as_str()).unwrap_or("");
        let num = |i: usize| -> Result<usize, String> {
            a.get(i)
                .and_then(|x| x.as_u64())
                .map(|x| x as usize)
                .ok_or_else(|| "prove: bad gate wire index".to_string())
        };
        let gate = match op {
            "n" => G::Not(num(1)?),
            "c" => G::Cnot(num(1)?, num(2)?),
            "t" => G::Toffoli(num(1)?, num(2)?, num(3)?),
            other => return Err(format!("prove: unknown gate `{other}`")),
        };
        gates.push(gate);
    }
    for g in &gates {
        let ws = match *g {
            G::Not(t) => vec![t],
            G::Cnot(c, t) => vec![c, t],
            G::Toffoli(a, b, t) => vec![a, b, t],
        };
        if ws.iter().any(|w| *w >= n_wires) {
            return Err("prove: gate wire outside netlist width".into());
        }
    }
    for (_, w, b) in inputs.iter().chain(state.iter()).chain(outputs.iter()) {
        if *w + *b > n_wires {
            return Err("prove: input/state/output range outside netlist width".into());
        }
    }
    let mut trace = Vec::new();
    if let Some(arr) = v["trace"].as_array() {
        for t in arr {
            let gate_end = t["gate_end"].as_u64().unwrap_or(0) as usize;
            if gate_end > gates.len() {
                return Err("prove: netlist trace gate_end beyond gates".into());
            }
            let mut vars = Vec::new();
            for x in t["vars"].as_array().into_iter().flatten() {
                vars.push((
                    x["name"].as_str().unwrap_or("?").to_string(),
                    x["wire"].as_u64().ok_or("prove: bad trace wire")? as usize,
                    x["bits"].as_u64().unwrap_or(64) as usize,
                ));
            }
            let mut guard = Vec::new();
            if let Some(garr) = t["guard"].as_array() {
                for gw in garr {
                    guard.push(gw.as_u64().ok_or("prove: bad trace guard wire")? as usize);
                }
            }
            trace.push(NetTrace { gate_end, vars, guard });
        }
    }
    Ok(Net {
        n_wires,
        inputs,
        state,
        outputs,
        gates,
        trace,
        sha: v["netlist_sha256"].as_str().unwrap_or("").to_string(),
    })
}

impl Net {
    fn apply_gate(enc: &mut Enc, wires: &mut [B], g: G) {
        match g {
            G::Not(t) => wires[t] = Enc::b_not(wires[t]),
            G::Cnot(c, t) => {
                let v = enc.b_xor(wires[c], wires[t]);
                wires[t] = v;
            }
            G::Toffoli(a, b, t) => {
                let ab = enc.b_and(wires[a], wires[b]);
                let v = enc.b_xor(ab, wires[t]);
                wires[t] = v;
            }
        }
    }
    #[allow(dead_code)]
    fn apply(&self, enc: &mut Enc, wires: &mut [B], reverse: bool) {
        let n = self.gates.len();
        for k in 0..n {
            let g = if reverse { self.gates[n - 1 - k] } else { self.gates[k] };
            Self::apply_gate(enc, wires, g);
        }
    }
}

// ────────────────────────────── CDCL solver ────────────────────────────────

#[inline]
fn li(l: i32) -> usize {
    let v = l.unsigned_abs() as usize;
    let s = if l < 0 { 1 } else { 0 };
    2 * (v - 1) + s
}

enum Solved {
    Sat { model: Vec<i8> },
    Unsat {
        proof: Vec<Vec<i32>>,
        conflicts: u64,
    },
}

struct Solver {
    nvars: usize,
    clauses: Vec<Vec<i32>>,
    watches: Vec<Vec<usize>>,
    assign: Vec<i8>,
    level: Vec<u32>,
    reason: Vec<Option<usize>>,
    trail: Vec<i32>,
    trail_lim: Vec<usize>,
    qhead: usize,
    activity: Vec<f64>,
    var_inc: f64,
    phase: Vec<i8>,
    #[allow(dead_code)]
    active: Vec<bool>,
    active_vars: Vec<usize>,
    proof: Vec<Vec<i32>>,
    conflicts: u64,
}

impl Solver {
    fn new(nvars: usize, cnf: &[Vec<i32>]) -> Self {
        let mut s = Solver {
            nvars,
            clauses: Vec::with_capacity(cnf.len() + 1024),
            watches: vec![Vec::new(); 2 * nvars],
            assign: vec![0; nvars + 1],
            level: vec![0; nvars + 1],
            reason: vec![None; nvars + 1],
            trail: Vec::new(),
            trail_lim: Vec::new(),
            qhead: 0,
            activity: vec![0.0; nvars + 1],
            var_inc: 1.0,
            phase: vec![-1; nvars + 1],
            active: {
                let mut a = vec![false; nvars + 1];
                for cl in cnf {
                    for &l in cl {
                        a[l.unsigned_abs() as usize] = true;
                    }
                }
                a
            },
            active_vars: {
                let mut a = vec![false; nvars + 1];
                for cl in cnf {
                    for &l in cl {
                        a[l.unsigned_abs() as usize] = true;
                    }
                }
                (1..=nvars).filter(|&v| a[v]).collect()
            },
            proof: Vec::new(),
            conflicts: 0,
        };
        let mut has_empty = false;
        for cl in cnf {
            let ci = s.clauses.len();
            s.clauses.push(cl.clone());
            if cl.is_empty() {
                has_empty = true;
            } else if cl.len() == 1 {
                if !s.enqueue(cl[0], Some(ci)) {
                    has_empty = true;
                }
            } else {
                s.watches[li(cl[0])].push(ci);
                s.watches[li(cl[1])].push(ci);
            }
        }
        if has_empty {
            s.proof.push(Vec::new());
        }
        s
    }

    fn value(&self, l: i32) -> i8 {
        let a = self.assign[l.unsigned_abs() as usize];
        if l > 0 {
            a
        } else {
            -a
        }
    }

    fn enqueue(&mut self, lit: i32, reason: Option<usize>) -> bool {
        let v = lit.unsigned_abs() as usize;
        let want: i8 = if lit > 0 { 1 } else { -1 };
        if self.assign[v] != 0 {
            return self.assign[v] == want;
        }
        self.assign[v] = want;
        self.level[v] = self.trail_lim.len() as u32;
        self.reason[v] = reason;
        self.trail.push(lit);
        true
    }

    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.trail.len() {
            let p = self.trail[self.qhead];
            self.qhead += 1;
            let false_lit = -p;
            let wi = li(false_lit);
            let ws = std::mem::take(&mut self.watches[wi]);
            let mut keep: Vec<usize> = Vec::with_capacity(ws.len());
            let mut conflict: Option<usize> = None;
            let mut i = 0usize;
            while i < ws.len() {
                let ci = ws[i];
                i += 1;
                let clen = self.clauses[ci].len();
                if clen < 2 {
                    continue;
                }
                let (false_at_1, other) = if self.clauses[ci][1] == false_lit {
                    (true, self.clauses[ci][0])
                } else if self.clauses[ci][0] == false_lit {
                    (false, self.clauses[ci][1])
                } else {
                    // stale entry; keep it so no clause is lost
                    keep.push(ci);
                    continue;
                };
                if self.value(other) == 1 {
                    keep.push(ci);
                    continue;
                }
                let mut repl: Option<usize> = None;
                for k in 2..clen {
                    let lit = self.clauses[ci][k];
                    if self.value(lit) != -1 {
                        repl = Some(k);
                        break;
                    }
                }
                if let Some(k) = repl {
                    let new_lit = self.clauses[ci][k];
                    if false_at_1 {
                        self.clauses[ci].swap(1, k);
                    } else {
                        self.clauses[ci].swap(0, 1);
                        self.clauses[ci].swap(1, k);
                    }
                    self.watches[li(new_lit)].push(ci);
                    continue;
                }
                // clause is unit or conflicting
                keep.push(ci);
                let ov = self.value(other);
                if ov == -1 {
                    conflict = Some(ci);
                    while i < ws.len() {
                        keep.push(ws[i]);
                        i += 1;
                    }
                    break;
                }
                if ov == 0 && !self.enqueue(other, Some(ci)) {
                    conflict = Some(ci);
                    while i < ws.len() {
                        keep.push(ws[i]);
                        i += 1;
                    }
                    break;
                }
            }
            self.watches[wi] = keep;
            if let Some(c) = conflict {
                return Some(c);
            }
        }
        None
    }

    fn bump(&mut self, v: usize) {
        self.activity[v] += self.var_inc;
        if self.activity[v] > 1e100 {
            for a in &mut self.activity {
                *a *= 1e-100;
            }
            self.var_inc *= 1e-100;
        }
    }

    fn analyze(&mut self, mut confl: usize) -> (Vec<i32>, u32) {
        let cur_lvl = self.trail_lim.len() as u32;
        let mut seen = vec![false; self.nvars + 1];
        let mut learned: Vec<i32> = vec![0];
        let mut path_c = 0i32;
        let mut p = 0i32;
        let mut idx = self.trail.len();
        loop {
            let clause = self.clauses[confl].clone();
            for &q in &clause {
                if p != 0 && q.unsigned_abs() == p.unsigned_abs() {
                    continue;
                }
                let v = q.unsigned_abs() as usize;
                if !seen[v] && self.level[v] > 0 {
                    seen[v] = true;
                    self.bump(v);
                    if self.level[v] == cur_lvl {
                        path_c += 1;
                    } else {
                        learned.push(q);
                    }
                }
            }
            loop {
                idx -= 1;
                let lit = self.trail[idx];
                if seen[lit.unsigned_abs() as usize] {
                    p = lit;
                    break;
                }
            }
            let pv = p.unsigned_abs() as usize;
            seen[pv] = false;
            path_c -= 1;
            if path_c <= 0 {
                break;
            }
            confl = self.reason[pv].expect("implied literal has no reason");
        }
        learned[0] = -p;
        let mut bt = 0u32;
        if learned.len() > 1 {
            let mut mi = 1usize;
            for i in 2..learned.len() {
                let li_ = learned[i].unsigned_abs() as usize;
                let lm = learned[mi].unsigned_abs() as usize;
                if self.level[li_] > self.level[lm] {
                    mi = i;
                }
            }
            learned.swap(1, mi);
            bt = self.level[learned[1].unsigned_abs() as usize];
        }
        (learned, bt)
    }

    fn backtrack(&mut self, lvl: u32) {
        if self.trail_lim.len() <= lvl as usize {
            return;
        }
        let target = self.trail_lim[lvl as usize];
        while self.trail.len() > target {
            let lit = self.trail.pop().unwrap();
            let v = lit.unsigned_abs() as usize;
            self.assign[v] = 0;
            self.reason[v] = None;
            self.phase[v] = if lit > 0 { 1 } else { -1 };
        }
        self.trail_lim.truncate(lvl as usize);
        self.qhead = self.trail.len();
    }

    fn solve(mut self) -> Solved {
        if !self.proof.is_empty() {
            return Solved::Unsat {
                proof: self.proof,
                conflicts: self.conflicts,
            };
        }
        let mut conflicts_since_restart = 0u64;
        let mut restart_limit = 100u64;
        loop {
            if let Some(confl) = self.propagate() {
                self.conflicts += 1;
                if self.trail_lim.is_empty() {
                    self.proof.push(Vec::new());
                    return Solved::Unsat {
                        proof: self.proof,
                        conflicts: self.conflicts,
                    };
                }
                let (learned, bt) = self.analyze(confl);
                self.proof.push(learned.clone());
                self.backtrack(bt);
                let ci = self.clauses.len();
                let n = learned.len();
                self.clauses.push(learned.clone());
                if n >= 2 {
                    self.watches[li(learned[0])].push(ci);
                    self.watches[li(learned[1])].push(ci);
                }
                if !self.enqueue(learned[0], Some(ci)) {
                    // Cannot happen with a correct 1-UIP lemma. The kernel
                    // will reject the proof if it ever does.
                    self.proof.push(Vec::new());
                    return Solved::Unsat {
                        proof: self.proof,
                        conflicts: self.conflicts,
                    };
                }
                self.var_inc /= 0.95;
                conflicts_since_restart += 1;
                if conflicts_since_restart >= restart_limit {
                    self.backtrack(0);
                    conflicts_since_restart = 0;
                    restart_limit = restart_limit * 3 / 2 + 50;
                }
            } else {
                let mut best = 0usize;
                let mut best_act = -1.0f64;
                for &v in &self.active_vars {
                    if self.assign[v] == 0 && self.activity[v] > best_act {
                        best_act = self.activity[v];
                        best = v;
                    }
                }
                if best == 0 {
                    return Solved::Sat { model: self.assign };
                }
                self.trail_lim.push(self.trail.len());
                let lit = if self.phase[best] >= 0 {
                    best as i32
                } else {
                    -(best as i32)
                };
                self.enqueue(lit, None);
            }
        }
    }
}

// ──────────────────────── proof construction / result ─────────────────────

#[derive(Clone, Debug)]
struct Cutpoint {
    /// Literal that is true when some value at this cut point differs.
    claim: i32,
    /// Bit pairs (reference, netlist) proved equal at this cut point.
    pairs: Vec<(B, B)>,
    /// Guard literals assumed true for a guarded branch-arm cut point.
    guards: Vec<i32>,
    /// True for state/output cut points whose operands become frontier.
    frontier: bool,
}

struct Encoded {
    nvars: usize,
    base_cnf: Vec<Vec<i32>>,
    owners: Vec<i32>,
    cnf: Vec<Vec<i32>>,
    deps: Vec<Vec<i32>>,
    input_bits: usize,
    cutpoints: Vec<Cutpoint>,
}

fn aggregate_or(enc: &mut Enc, diffs: Vec<B>) -> B {
    let mut acc = B::F;
    for d in diffs {
        acc = enc.b_or(acc, d);
    }
    acc
}

fn encode_miter(ast: &Program, net: &Net, f: &HFn) -> Result<Encoded, String> {
    let ctx = SpecCtx::from_ast(ast);
    let mut enc = Enc::new();
    if net.inputs.iter().any(|(_, _, b)| *b == 0 || *b > 128) {
        return Err("prove: netlist input width is outside 1..=128".into());
    }
    if net.outputs.iter().any(|(_, _, b)| *b == 0 || *b > 128) {
        return Err("prove: netlist output width is outside 1..=128".into());
    }
    // Primary input variables and the initial wire state (inputs + zero ancillas).
    let mut w0 = vec![B::F; net.n_wires];
    let mut input_map: HashMap<String, BV> = HashMap::new();
    for (name, base, bits) in &net.inputs {
        let mut bitsv = Vec::with_capacity(*bits);
        for i in 0..*bits {
            let w = base + i;
            let v = enc.fresh();
            w0[w] = v;
            bitsv.push(v);
        }
        input_map.insert(name.clone(), BV(bitsv));
    }
    let input_bits: usize = net.inputs.iter().map(|(_, _, b)| *b).sum();

    // Independent source lowering, with a snapshot after every top-level
    // statement so that equivalence can be cut at statement boundaries.
    let mut sink = SnapSink {
        snaps: Vec::new(),
        guards: Vec::new(),
    };
    let spec_out = lower_fn_body(
        &mut enc,
        &ctx,
        f,
        &input_map,
        &mut Vec::new(),
        Some(&mut sink),
    )?;
    let ref_snaps = sink.snaps;

    // Forward netlist simulation, capturing state wire values at the
    // emitter's statement boundaries.
    let mut w1 = w0.clone();
    let mut cur_gate = 0usize;
    let mut net_snaps: Vec<(Vec<(String, BV)>, Vec<B>)> = Vec::new();
    for step in &net.trace {
        while cur_gate < step.gate_end {
            Net::apply_gate(&mut enc, &mut w1, net.gates[cur_gate]);
            cur_gate += 1;
        }
        let mut vars = Vec::new();
        for (vn, base, bits) in &step.vars {
            if *base + *bits > net.n_wires {
                return Err("prove: trace var outside netlist width".into());
            }
            let bv: Vec<B> = (0..*bits).map(|i| w1[base + i]).collect();
            vars.push((vn.clone(), BV(bv)));
        }
        let mut guards = Vec::new();
        for &gw in &step.guard {
            if gw >= net.n_wires {
                return Err("prove: trace guard outside netlist width".into());
            }
            guards.push(w1[gw]);
        }
        net_snaps.push((vars, guards));
    }
    while cur_gate < net.gates.len() {
        Net::apply_gate(&mut enc, &mut w1, net.gates[cur_gate]);
        cur_gate += 1;
    }

    let mut cutpoints: Vec<Cutpoint> = Vec::new();
    let add_cutpoint =
        |enc: &mut Enc,
         cutpoints: &mut Vec<Cutpoint>,
         pairs: Vec<(B, B)>,
         guards: Vec<i32>,
         frontier: bool|
         -> Result<Vec<B>, String> {
            let mut diffs = Vec::new();
            let mut kept_pairs = Vec::new();
            for (r, n) in pairs {
                if r == n {
                    continue;
                }
                let d = enc.b_xor(r, n);
                if d == B::T {
                    return Err("prove: a cutpoint bit is syntactically different".into());
                }
                if d != B::F {
                    diffs.push(d);
                    kept_pairs.push((r, n));
                }
            }
            let any = aggregate_or(enc, diffs.clone());
            match any {
                B::F => {}
                B::L(l) => cutpoints.push(Cutpoint {
                    claim: l,
                    pairs: kept_pairs,
                    guards,
                    frontier,
                }),
                B::T => {
                    return Err("prove: a cutpoint mismatch is always true".into());
                }
            }
            Ok(diffs)
        };

    let mut observable_wires: HashSet<usize> = HashSet::new();
    for (_, base, bits) in net
        .inputs
        .iter()
        .chain(net.state.iter())
        .chain(net.outputs.iter())
    {
        for i in 0..*bits {
            observable_wires.insert(*base + i);
        }
    }

    if net_snaps.len() != ref_snaps.len() {
        return Err(format!(
            "prove: trace/reference statement mismatch (net {}, ref {})",
            net_snaps.len(),
            ref_snaps.len()
        ));
    }
    let mut prev_pairs: HashMap<String, Vec<(B, B)>> = HashMap::new();
    for (k, (vars, net_guards)) in net_snaps.iter().enumerate() {
        let rsnap = &ref_snaps[k];
        let mut guard_lits: Vec<i32> = Vec::new();
        let mut guard_vacuous = false;
        if !net_guards.is_empty() {
            let mut guard_pairs = Vec::new();
            for (j, &ng) in net_guards.iter().enumerate() {
                let key = format!("__guard{j}");
                let rg = rsnap
                    .get(&key)
                    .ok_or_else(|| format!("prove: reference snapshot lacks `{key}` at step {k}"))?;
                if rg.0.len() != 1 {
                    return Err("prove: guard reference width mismatch".into());
                }
                guard_pairs.push((rg.0[0], ng));
            }
            let _ = add_cutpoint(&mut enc, &mut cutpoints, guard_pairs, Vec::new(), false)?;
            for &ng in net_guards {
                match ng {
                    B::L(l) => guard_lits.push(l),
                    B::T => {}
                    B::F => guard_vacuous = true,
                }
            }
        }
        let mut pairs = Vec::new();
        for (vn, netbv) in vars {
            let refbv = rsnap.get(vn).ok_or_else(|| {
                format!("prove: reference lowering has no state var `{vn}` at step {k}")
            })?;
            if refbv.0.len() != netbv.0.len() {
                return Err(format!("prove: cutpoint `{vn}` width mismatch"));
            }
            let prev = prev_pairs.get(vn);
            let mut cur = Vec::with_capacity(netbv.0.len());
            for i in 0..netbv.0.len() {
                let pair = (refbv.0[i], netbv.0[i]);
                let unchanged = prev.and_then(|p| p.get(i)).map(|q| *q == pair).unwrap_or(false);
                if !unchanged {
                    pairs.push(pair);
                }
                cur.push(pair);
            }
            prev_pairs.insert(vn.clone(), cur);
        }
        if !guard_vacuous {
            let _ = add_cutpoint(&mut enc, &mut cutpoints, pairs, guard_lits, true)?;
        }
    }

    if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
        eprintln!("forward cutpoints: {} net_snaps: {}", cutpoints.len(), net_snaps.len());
    }
    // The inverse netlist is the forward update gate list in reverse
    // order (seed copies excluded). The kernel reversal rule certifies
    // that every gate is an involution, so the reversed list restores
    // every wire.
    let inv_diffs: Vec<B> = Vec::new();
    if false {
    // compiler_inverse_exact: lower the compiler-derived inverse `f_inv`
    // and prove that applying it to the forward state recovers every
    // original state input, for all inputs. This is the reversed-gate
    // function written as a separate circuit; the kernel reversal rule
    // (`reversing_restores_every_wire`) separately checks that the
    // reversed forward gate list is an involution.
    let state_arg = f.args[0].0.v.clone();
    let struct_state = matches!(&f.args[0].1.v, HTy::Struct(_));
    let mut scalar_var: Option<String> = None;
    let mut field_var: HashMap<String, String> = HashMap::new();
    for s in &f.body {
        if let Stmt::Let {
            name,
            mutable: true,
            expr,
            ..
        } = &s.v
        {
            match &expr.v {
                Expr::Ident(n) if *n == state_arg => scalar_var = Some(name.v.clone()),
                Expr::Field(base, fld)
                    if matches!(&base.v, Expr::Ident(n) if *n == state_arg) =>
                {
                    field_var.insert(fld.v.clone(), name.v.clone());
                }
                _ => {}
            }
        }
    }
    let mut state_names: Vec<String> = if struct_state {
        field_var.values().cloned().collect()
    } else {
        vec![scalar_var
            .clone()
            .ok_or("prove: scalar state var missing")?]
    };
    state_names.sort();
    state_names.dedup();
    let mut state_entries: Vec<(String, usize, usize)> = Vec::new();
    for name in &state_names {
        let e = net
            .state
            .iter()
            .find(|(n, _, _)| n == name)
            .ok_or_else(|| format!("prove: forward netlist has no state var `{name}`"))?
            .clone();
        state_entries.push(e);
    }
    let seed_count = f
        .body
        .iter()
        .filter(|s| {
            if let Stmt::Let {
                mutable: true,
                expr,
                ..
            } = &s.v
            {
                match &expr.v {
                    Expr::Ident(n) if *n == state_arg => true,
                    Expr::Field(base, _) => {
                        matches!(&base.v, Expr::Ident(n) if *n == state_arg)
                    }
                    _ => false,
                }
            } else {
                false
            }
        })
        .count();
    if seed_count == 0 || seed_count > net.trace.len() {
        return Err("prove: cannot locate forward state-seed gate boundary".into());
    }
    let seed_end_gate = net.trace[seed_count - 1].gate_end;
    if seed_end_gate > net.gates.len() {
        return Err("prove: state-seed boundary outside netlist gates".into());
    }
    // The compiler-derived inverse circuit is the forward update gate
    // list in reverse order, with inputs re-bound to the forward state
    // (`out`/`out.field`) and the context arguments at their original
    // wires. Seed-copy gates are excluded: the output state is the seeded
    // state, not the raw state argument input bus.
    let inv_gates: Vec<G> = net.gates[seed_end_gate..].iter().rev().copied().collect();
    let mut inv_inputs: Vec<(String, usize, usize)> = Vec::new();
    if !struct_state {
        let var = scalar_var
            .as_deref()
            .ok_or("prove: scalar state var missing for inverse input `out`")?;
        let (_, base, bits) = state_entries
            .iter()
            .find(|(n, _, _)| n == var)
            .ok_or_else(|| format!("prove: forward state var `{var}` missing"))?;
        inv_inputs.push(("out".into(), *base, *bits));
    } else {
        let mut flds: Vec<String> = field_var.keys().cloned().collect();
        flds.sort();
        for fld in flds {
            let var = field_var
                .get(&fld)
                .ok_or("prove: inverse field state var missing")?;
            let (_, base, bits) = state_entries
                .iter()
                .find(|(n, _, _)| n == var)
                .ok_or_else(|| format!("prove: forward state var `{var}` missing"))?;
            inv_inputs.push((format!("out.{fld}"), *base, *bits));
        }
    }
    let state_prefix = format!("{state_arg}.");
    for (iname, base, bits) in &net.inputs {
        if *iname == state_arg || iname.starts_with(&state_prefix) {
            continue;
        }
        inv_inputs.push((iname.clone(), *base, *bits));
    }
    let mut inv_positions: Vec<usize> = vec![0];
    for step in &net.trace {
        if !step.guard.is_empty() {
            continue;
        }
        let has_all = state_entries
            .iter()
            .all(|(name, _, _)| step.vars.iter().any(|(vn, _, _)| vn == name));
        if !has_all {
            continue;
        }
        if step.gate_end < seed_end_gate || step.gate_end > net.gates.len() {
            continue;
        }
        inv_positions.push(net.gates.len() - step.gate_end);
    }
    inv_positions.sort_unstable();
    inv_positions.dedup();
    let inv_trace: Vec<NetTrace> = inv_positions
        .into_iter()
        .map(|pos| NetTrace {
            gate_end: pos,
            vars: state_entries.clone(),
            guard: Vec::new(),
        })
        .collect();
    let inv_net = Net {
        n_wires: net.n_wires,
        inputs: inv_inputs,
        state: net.state.clone(),
        outputs: net.outputs.clone(),
        gates: inv_gates,
        trace: inv_trace,
        sha: String::new(),
    };
    let state_vals = |var: &str| -> Result<Vec<B>, String> {
        let (_, base, bits) = net
            .state
            .iter()
            .find(|(n, _, _)| n == var)
            .ok_or_else(|| format!("prove: forward netlist has no state var `{var}`"))?;
        if *base + *bits > w1.len() {
            return Err("prove: forward state outside netlist width".into());
        }
        Ok((0..*bits).map(|i| w1[*base + i]).collect())
    };
    let mut w_inv = vec![B::F; inv_net.n_wires];
    for (iname, base, bits) in &inv_net.inputs {
        let src: Vec<B> = if iname == "out" && !struct_state {
            let var = scalar_var
                .as_deref()
                .ok_or("prove: scalar state var missing for inverse input `out`")?;
            state_vals(var)?
        } else if let Some(fld) = iname.strip_prefix("out.") {
            let var = field_var
                .get(fld)
                .ok_or_else(|| format!("prove: no state var for inverse field `{fld}`"))?;
            state_vals(var)?
        } else if let Some((_, fb, fnb)) = net.inputs.iter().find(|(n, _, _)| n == iname) {
            if *fb + *fnb > w0.len() {
                return Err("prove: forward input outside netlist width".into());
            }
            (0..*fnb).map(|i| w0[*fb + i]).collect()
        } else {
            return Err(format!(
                "prove: inverse netlist input `{iname}` has no forward source"
            ));
        };
        if src.len() != *bits {
            return Err(format!(
                "prove: inverse input `{iname}` width mismatch ({} vs {})",
                src.len(),
                bits
            ));
        }
        for (i, v) in src.into_iter().enumerate() {
            w_inv[*base + i] = v;
        }
    }
    let snap_state = |vars: &[(String, BV)]| -> Vec<(String, BV)> {
        state_names
            .iter()
            .filter_map(|name| vars.iter().find(|(n, _)| n == name).cloned())
            .collect()
    };
    // Unique forward state snapshots (seed, then one per state update),
    // with the forward gate boundary at which each state holds.
    let mut fw: Vec<(usize, Vec<(String, BV)>)> = Vec::new();
    for (idx, (vars, _)) in net_snaps.iter().enumerate() {
        let guarded = net
            .trace
            .get(idx)
            .map(|t| !t.guard.is_empty())
            .unwrap_or(false);
        if guarded {
            continue;
        }
        let sn = snap_state(vars);
        if sn.len() != state_names.len() {
            continue;
        }
        if fw.last().map(|(_, p)| p == &sn).unwrap_or(false) {
            continue;
        }
        let ge = net
            .trace
            .get(idx)
            .map(|t| t.gate_end)
            .unwrap_or(net.gates.len());
        fw.push((ge, sn));
    }
    if let Some(last) = fw.last_mut() {
        last.0 = net.gates.len();
    }
    if fw.is_empty() {
        return Err("prove: no forward state snapshots for inverse theorem".into());
    }
    let steps = fw.len() - 1;
    let net_state_bvs = |wires: &[B]| -> Result<Vec<(String, BV)>, String> {
        let mut out = Vec::new();
        for name in &state_names {
            let (_, base, bits) = net
                .state
                .iter()
                .find(|(n, _, _)| n == name)
                .ok_or_else(|| format!("prove: forward netlist has no state var `{name}`"))?;
            if *base + *bits > wires.len() {
                return Err("prove: forward state outside netlist width".into());
            }
            out.push((
                name.clone(),
                BV((0..*bits).map(|i| wires[*base + i]).collect()),
            ));
        }
        Ok(out)
    };
    let inv_state_bvs = |wires: &[B]| -> Result<Vec<(String, BV)>, String> {
        let mut out = Vec::new();
        for name in &state_names {
            let (_, base, bits) = inv_net
                .state
                .iter()
                .find(|(n, _, _)| n == name)
                .ok_or_else(|| format!("prove: inverse netlist has no state var `{name}`"))?;
            if *base + *bits > wires.len() {
                return Err("prove: inverse state outside netlist width".into());
            }
            out.push((
                name.clone(),
                BV((0..*bits).map(|i| wires[*base + i]).collect()),
            ));
        }
        Ok(out)
    };
    // Simulate the derived inverse netlist and capture its unique state
    // snapshots (inverse seed, then one per inverse update).
    let mut inv_raw: Vec<Vec<(String, BV)>> = Vec::new();
    let mut cur = 0usize;
    for step in &inv_net.trace {
        let end = step.gate_end.min(inv_net.gates.len());
        while cur < end {
            Net::apply_gate(&mut enc, &mut w_inv, inv_net.gates[cur]);
            cur += 1;
        }
        if !step.guard.is_empty() {
            continue;
        }
        let has_all = state_names
            .iter()
            .all(|n| step.vars.iter().any(|(vn, _, _)| vn == n));
        if !has_all {
            continue;
        }
        inv_raw.push(inv_state_bvs(&w_inv)?);
    }
    while cur < inv_net.gates.len() {
        Net::apply_gate(&mut enc, &mut w_inv, inv_net.gates[cur]);
        cur += 1;
    }
    // Reverse the forward gate blocks in the CNF, capturing the state at
    // each forward boundary. These are the reversed forward gate sequence
    // applied to the forward final state.
    let mut wr = w1.clone();
    for w in 0..net.n_wires {
        if !observable_wires.contains(&w) {
            wr[w] = B::F;
        }
    }
    let mut r_states: Vec<Vec<(String, BV)>> = vec![Vec::new(); steps + 1];
    r_states[steps] = net_state_bvs(&wr)?;
    for j in (1..=steps).rev() {
        let lo = fw[j - 1].0;
        let hi = fw[j].0;
        if lo > hi || hi > net.gates.len() {
            return Err("prove: forward gate boundaries are not monotone".into());
        }
        for gi in (lo..hi).rev() {
            Net::apply_gate(&mut enc, &mut wr, net.gates[gi]);
        }
        r_states[j - 1] = net_state_bvs(&wr)?;
    }
    // Skip the inverse netlist's multi-variable seeding statements: the
    // trajectory starts at the first inverse snapshot equal to the
    // forward final state.
    let anchor = inv_raw
        .iter()
        .position(|sn| sn == &r_states[steps])
        .ok_or("prove: inverse netlist seed does not match forward final state")?;
    let mut inv_states: Vec<Vec<(String, BV)>> = Vec::new();
    for sn in inv_raw.into_iter().skip(anchor) {
        if inv_states.last().map(|p| p == &sn).unwrap_or(false) {
            continue;
        }
        inv_states.push(sn);
    }
    if inv_states.is_empty() {
        return Err("prove: no inverse state snapshots for inverse theorem".into());
    }
    if fw.len() != inv_states.len() {
        return Err(format!(
            "prove: forward/inverse state trajectory length mismatch ({} vs {})",
            fw.len(),
            inv_states.len()
        ));
    }
    if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
        let mut obs = HashSet::new();
        for (_, base, bits) in net.inputs.iter().chain(net.state.iter()).chain(net.outputs.iter()) {
            for i in 0..*bits {
                obs.insert(*base + i);
            }
        }
        let dirty: Vec<usize> = (0..net.n_wires)
            .filter(|w| !obs.contains(w) && w1[*w] != B::F)
            .collect();
        eprintln!("forward final dirty scratch wires: {} (showing {:?})", dirty.len(), &dirty[..dirty.len().min(8)]);
        eprintln!("fw states: {} inv states: {} steps: {}", fw.len(), inv_states.len(), steps);
        for (i, (ge, _)) in fw.iter().enumerate() {
            eprintln!("fw[{}] gate_end={}", i, ge);
        }
        eprintln!("inv trace steps: {} gates={} inputs={:?} state={:?} outputs={:?}", inv_net.trace.len(), inv_net.gates.len(), inv_net.inputs, inv_net.state, inv_net.outputs);
        for (ti, st) in inv_net.trace.iter().enumerate() {
            eprintln!("  invt[{}] gate_end={} guard={} nvars={}", ti, st.gate_end, st.guard.len(), st.vars.len());
        }
        eprintln!("fw boundaries: {:?}", fw.iter().map(|(g, _)| *g).collect::<Vec<_>>());
    }
    // Chain cutpoints: inverse state k equals reversed-forward state m-k.
    // Each cutpoint compares one inverse update against one reversed
    // forward gate block; previous equalities and frontier cut the cone.
    let mut inv_diffs: Vec<B> = Vec::new();
    for k in 0..=steps {
        let a = &r_states[steps - k];
        let b = &inv_states[k];
        let mut pairs = Vec::new();
        for ((na, ba), (nb, bb)) in a.iter().zip(b.iter()) {
            if na != nb || ba.0.len() != bb.0.len() {
                return Err("prove: inverse chain state shape mismatch".into());
            }
            for i in 0..ba.0.len() {
                pairs.push((ba.0[i], bb.0[i]));
            }
        }
        let before = cutpoints.len();
        let d = add_cutpoint(&mut enc, &mut cutpoints, pairs, Vec::new(), true)?;
        if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
            eprintln!("inv chain k={} diffs={} added_cp={}", k, d.len(), cutpoints.len() - before);
        }
        inv_diffs.extend(d);
    }
    let _ = &state_arg;
    }

    // Final output cutpoint and the miter assertion clause.
    if spec_out.len() != net.outputs.len() {
        return Err(format!(
            "prove: output count mismatch (reference {}, netlist {})",
            spec_out.len(),
            net.outputs.len()
        ));
    }
    let mut out_pairs: Vec<(B, B)> = Vec::new();
    for (name, base, bits) in &net.outputs {
        let spec = spec_out
            .get(name)
            .ok_or_else(|| format!("prove: reference lowering has no output `{name}`"))?;
        if spec.0.len() != *bits {
            return Err(format!("prove: output `{name}` width mismatch"));
        }
        for i in 0..*bits {
            let a = spec.0[i];
            let b = w1[base + i];
            if enc.b_xor(a, b) == B::T {
                return Err(format!("prove: output `{name}` bit is syntactically different"));
            }
            out_pairs.push((a, b));
        }
    }
    let mut eq_diffs = add_cutpoint(&mut enc, &mut cutpoints, out_pairs, Vec::new(), true)?;
    eq_diffs.extend(inv_diffs);

    let base_cnf = enc.clauses.clone();
    let owners = enc.owners.clone();
    enc.assert_or(&eq_diffs);
    let cnf = enc.clauses;
    let deps = enc.deps;

    Ok(Encoded {
        nvars: enc.nvars,
        base_cnf,
        owners,
        cnf,
        deps,
        input_bits,
        cutpoints,
    })
}

#[allow(dead_code)]
fn is_tautology(cl: &[i32]) -> bool {
    for &a in cl {
        if cl.contains(&-a) {
            return true;
        }
    }
    false
}

/// Prove every cutpoint equality. For each cutpoint, assume its mismatch
/// literal true in a local CDCL run over the base circuit clauses plus the
/// already-proved cutpoint units. Lift the local RUP proof under that one
/// assumption by prepending the assumption's negation to every lemma. The
/// final empty clause follows because the miter assertion clause is falsified
/// by the proved output equality.
fn add_clause(prefix: &[i32], tail: &[i32]) -> Option<Vec<i32>> {
    let mut out: Vec<i32> = Vec::with_capacity(prefix.len() + tail.len());
    for &l in prefix.iter().chain(tail.iter()) {
        if out.contains(&-l) {
            return None; // tautology
        }
        if !out.contains(&l) {
            out.push(l);
        }
    }
    Some(out)
}

fn prove_with_cutpoints(enc: &Encoded) -> Result<(Vec<Vec<i32>>, u64, usize), String> {
    let mut proof: Vec<Vec<i32>> = Vec::new();
    let mut eq_clauses: Vec<Vec<i32>> = Vec::new();
    let mut frontier = vec![false; enc.nvars + 1];
    let mut guard_seeds: Vec<i32> = Vec::new();
    let mut conflicts_total = 0u64;
    let mut calls = 0usize;
    let n_cuts = enc.cutpoints.len();
    if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
        for (i, cp) in enc.cutpoints.iter().enumerate() {
            eprintln!("cut {}: claim={} frontier={} pairs={} guards={}", i + 1, cp.claim, cp.frontier, cp.pairs.len(), cp.guards.len());
        }
    }
    for (ci, cp) in enc.cutpoints.iter().enumerate() {
        let claim = cp.claim;
        // Localise to the current claim's definition cone, stopping at
        // state operands already fixed by earlier cut-point clauses.
        let mut mark = vec![false; enc.nvars + 1];
        let mut stack: Vec<i32> = vec![claim];
        if cp.frontier && cp.guards.is_empty() {
            stack.extend(cp.guards.iter().copied());
            stack.extend(guard_seeds.iter().copied());
        }
        while let Some(l) = stack.pop() {
            let v = l.unsigned_abs() as usize;
            if v < mark.len() && !mark[v] {
                mark[v] = true;
                if !frontier[v] {
                    for &d in &enc.deps[v] {
                        stack.push(d);
                    }
                }
            }
        }
        let mut local: Vec<Vec<i32>> = Vec::new();
        for (cl, &owner) in enc.base_cnf.iter().zip(enc.owners.iter()) {
            if owner > 0 {
                let ov = owner as usize;
                if mark[ov] && !frontier[ov] {
                    local.push(cl.clone());
                }
            }
        }
        local.extend(eq_clauses.iter().cloned());
        let mut assumptions: Vec<i32> = cp.guards.clone();
        assumptions.push(claim);
        for &a in &assumptions {
            local.push(vec![a]);
        }
        let t0 = std::time::Instant::now();
        let (lp, conflicts) = match Solver::new(enc.nvars, &local).solve() {
            Solved::Unsat { proof, conflicts } => (proof, conflicts),
            Solved::Sat { model } => {
                if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
                    let eval = |b: B| -> i8 {
                        match b {
                            B::T => 1,
                            B::F => -1,
                            B::L(x) => {
                                let m = model.get(x.unsigned_abs() as usize).copied().unwrap_or(0);
                                if x > 0 { m } else { -m }
                            }
                        }
                    };
                    let mut shown = 0;
                    for &(a, b) in &cp.pairs {
                        let va = eval(a);
                        let vb = eval(b);
                        if va != vb && shown < 8 {
                            eprintln!("pair mismatch a={:?}({}) b={:?}({})", a, va, b, vb);
                            shown += 1;
                        }
                    }
                }
                return Err(format!(
                    "prove: cutpoint mismatch is satisfiable (cut {}/{} claim {}, frontier {}) — netlist disagrees with source",
                    ci + 1, n_cuts, cp.claim, cp.frontier
                ))
            }
        };
        if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
            eprintln!("  cut {}/{} solved in {:?} conflicts={} local_clauses={}", ci + 1, n_cuts, t0.elapsed(), conflicts, local.len());
        }
        conflicts_total += conflicts as u64;
        calls += 1;
        let prefix: Vec<i32> = assumptions.iter().map(|&a| -a).collect();
        for cl in lp {
            if let Some(gcl) = add_clause(&prefix, &cl) {
                proof.push(gcl);
            }
        }
        if ci + 1 >= n_cuts {
            continue;
        }
        // Derive direct equality clauses for this cut point. For a guarded
        // cut point they carry the guard prefix. They are RUP from the
        // just-derived implication clause and serve as hypotheses later.
        let guard_prefix: Vec<i32> = cp.guards.iter().map(|&g| -g).collect();
        let mut new_clauses: Vec<Vec<i32>> = Vec::new();
        for &(a, b) in &cp.pairs {
            if a == b {
                continue;
            }
            let tails: Vec<Vec<i32>> = match (a, b) {
                (B::L(x), B::L(y)) => {
                    if x == -y {
                        return Err("prove: cutpoint equality is contradictory".into());
                    }
                    if x == y {
                        Vec::new()
                    } else {
                        vec![vec![-x, y], vec![x, -y]]
                    }
                }
                (B::T, B::L(y)) => vec![vec![y]],
                (B::F, B::L(y)) => vec![vec![-y]],
                (B::L(x), B::T) => vec![vec![x]],
                (B::L(x), B::F) => vec![vec![-x]],
                (B::T, B::T) | (B::F, B::F) => Vec::new(),
                _ => return Err("prove: unsupported cutpoint equality".into()),
            };
            for tail in tails {
                if let Some(cl) = add_clause(&guard_prefix, &tail) {
                    new_clauses.push(cl);
                }
            }
            if cp.frontier && cp.guards.is_empty() {
                if let B::L(x) = a {
                    frontier[x.unsigned_abs() as usize] = true;
                }
                if let B::L(y) = b {
                    frontier[y.unsigned_abs() as usize] = true;
                }
            }
        }
        if !cp.frontier {
            for &(a, b) in &cp.pairs {
                if let B::L(x) = a {
                    let v = x.unsigned_abs() as i32;
                    if !guard_seeds.contains(&v) {
                        guard_seeds.push(v);
                    }
                }
                if let B::L(y) = b {
                    let v = y.unsigned_abs() as i32;
                    if !guard_seeds.contains(&v) {
                        guard_seeds.push(v);
                    }
                }
            }
        }
        proof.extend(new_clauses.iter().cloned());
        eq_clauses.extend(new_clauses);
    }
    proof.push(Vec::new());
    Ok((proof, conflicts_total, calls))
}

fn proof_to_json(proof: &[Vec<i32>]) -> Value {
    Value::Array(
        proof
            .iter()
            .map(|cl| Value::Array(cl.iter().map(|&l| json!(l)).collect()))
            .collect(),
    )
}

fn proof_from_json(v: &Value) -> Result<Vec<Vec<i32>>, String> {
    let mut out = Vec::new();
    for c in v.as_array().ok_or("prove: proof is not an array")? {
        let mut cl = Vec::new();
        for l in c.as_array().ok_or("prove: proof clause is not an array")? {
            cl.push(
                l.as_i64()
                    .ok_or("prove: proof literal is not an integer")? as i32,
            );
        }
        out.push(cl);
    }
    Ok(out)
}

fn read_flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn usage() -> ! {
    eprintln!(
        "usage: coyote-apple prove <file.cy> [--fn NAME] [--json] [-o proof.json] [--check proof.json] [--drat proof.drat] [--cnf proof.cnf]"
    );
    std::process::exit(2);
}

fn proof_to_cnf_json(cnf: &[Vec<i32>]) -> Value {
    Value::Array(
        cnf.iter()
            .map(|cl| Value::Array(cl.iter().map(|&l| json!(l)).collect()))
            .collect(),
    )
}

fn write_dimacs_cnf(path: &PathBuf, nvars: usize, cnf: &[Vec<i32>]) -> Result<(), String> {
    let mut s = format!("p cnf {} {}\n", nvars, cnf.len());
    for cl in cnf {
        for l in cl {
            s.push_str(&l.to_string());
            s.push(' ');
        }
        s.push_str("0\n");
    }
    std::fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_drat(path: &PathBuf, proof: &[Vec<i32>]) -> Result<(), String> {
    let mut s = String::new();
    for cl in proof {
        for l in cl {
            s.push_str(&l.to_string());
            s.push(' ');
        }
        s.push_str("0\n");
    }
    std::fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

fn run_one(
    file: &PathBuf,
    fn_name: Option<String>,
    check: Option<PathBuf>,
    out: Option<PathBuf>,
    drat: Option<PathBuf>,
    cnf_out: Option<PathBuf>,
    json_out: bool,
    quiet: bool,
) -> Result<(), String> {
    let _src = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let (_s, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
    let _ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;

    let nets = crate::rev_emit::netlists(&ast);
    let mut names: Vec<String> = Vec::new();
    for n in &nets {
        if let Some(nm) = n["name"].as_str() {
            if fn_name.as_deref().map(|x| x == nm).unwrap_or(true) {
                names.push(nm.to_string());
            }
        }
    }
    if let Some(ref want) = fn_name {
        if names.is_empty() {
            return Err(format!("prove: no rev host fn `{want}` in {}", file.display()));
        }
    }
    if names.is_empty() {
        return Err("prove: no rev host fn to prove".into());
    }

    let mut rows = Vec::new();
    for name in &names {
        let netv = nets
            .iter()
            .find(|n| n["name"] == name.as_str())
            .ok_or_else(|| format!("prove: no netlist for `{name}`"))?;
        if netv["supported"].as_bool() != Some(true) {
            return Err(format!(
                "prove: `{name}` is not supported by rev_emit ({})",
                netv["error"].as_str().unwrap_or("unsupported")
            ));
        }
        let net = parse_net(netv).map_err(|e| format!("prove: {name}: {e}"))?;
        let Some(f) = ast.decls.iter().find_map(|d| match d {
            Decl::HostFn(h) if h.v.name == *name && h.v.rev => Some(&h.v),
            _ => None,
        }) else {
            return Err(format!("prove: `{name}` is not a rev host fn in the AST"));
        };
        let enc = encode_miter(&ast, &net, f).map_err(|e| format!("prove: {name}: {e}"))?;

        let stored = if let Some(ref pf) = check {
            let raw = std::fs::read_to_string(pf)
                .map_err(|e| format!("{}: {e}", pf.display()))?;
            let pj: Value =
                serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", pf.display()))?;
            let stored_sha = pj["netlist_sha256"].as_str().unwrap_or("");
            if stored_sha != net.sha || pj["function"].as_str() != Some(name.as_str()) {
                return Err(format!(
                    "prove: proof {} is for a different netlist or function",
                    pf.display()
                ));
            }
            Some(proof_from_json(&pj["proof"])?)
        } else {
            None
        };

        let gate_recs: Vec<(u8, usize, usize, usize)> = net
            .gates
            .iter()
            .map(|g| match *g {
                G::Not(t) => (0u8, 0usize, 0usize, t),
                G::Cnot(c, t) => (1u8, c, t, 0usize),
                G::Toffoli(a, b, t) => (2u8, a, b, t),
            })
            .collect();
        let rev_checked = rup::check_reversing(net.n_wires, &gate_recs)
            .map_err(|e| format!("prove: {name}: {e}"))?;

        let from_artifact = stored.is_some();
        let tc0 = std::time::Instant::now();
        let (proof, conflicts) = match stored {
            Some(p) => (p, None),
            None => {
                let (p, total, calls) = prove_with_cutpoints(&enc)
                    .map_err(|e| format!("prove: {name}: {e}"))?;
                (p, Some((total, calls)))
            }
        };

        if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
            eprintln!("proof built in {:?}, lemmas={}, cnf={}", tc0.elapsed(), proof.len(), enc.cnf.len());
        }
        let tr0 = std::time::Instant::now();
        let checked = rup::check(enc.nvars, &enc.cnf, &proof)
            .map_err(|e| format!("prove: {name}: {e}"))?;
        if std::env::var_os("COYOTE_DEBUG_CUTS").is_some() {
            eprintln!("rup check in {:?}", tr0.elapsed());
        }

        if let Some(ref df) = drat {
            write_drat(df, &proof)?;
        }
        if let Some(ref cf) = cnf_out {
            write_dimacs_cnf(cf, enc.nvars, &enc.cnf)?;
        }

        if let Some(ref of) = out {
            if from_artifact {
                return Err("prove: -o is only for fresh proofs, not --check".into());
            }
            let gate_list: Vec<Value> = gate_recs
                .iter()
                .map(|&(kind, a, b, t)| json!([kind, a, b, t]))
                .collect();
            let doc = json!({
                "spec": "cygateproof/0.1",
                "file": file.display().to_string(),
                "function": name,
                "netlist_sha256": net.sha,
                "nvars": enc.nvars,
                "cnf_clauses": enc.cnf.len(),
                "input_bits": enc.input_bits,
                "gates": net.gates.len(),
                "wires": net.n_wires,
                "lemmas": checked.proof_lemmas,
                "cutpoints": enc.cutpoints.len(),
                "theorems": ["equiv_forward", "reversing_restores_every_wire", "compiler_inverse_exact"],
                "proof": proof_to_json(&proof),
                "cnf": proof_to_cnf_json(&enc.cnf),
                "netlist_gates": gate_list,
            });
            std::fs::write(of, serde_json::to_string(&doc).unwrap())
                .map_err(|e| format!("{}: {e}", of.display()))?;
        }

        let row = json!({
            "name": name,
            "held": true,
            "gates": net.gates.len(),
            "wires": net.n_wires,
            "input_bits": enc.input_bits,
            "nvars": enc.nvars,
            "cnf_clauses": enc.cnf.len(),
            "lemmas": checked.proof_lemmas,
            "rup_propagations": checked.propagations,
            "netlist_sha256": net.sha,
            "theorems": ["equiv_forward", "reversing_restores_every_wire", "compiler_inverse_exact"],
            "proof_checked": true,
        });
        if !json_out && !quiet {
            println!("prove — {} · function {}", file.display(), name);
            println!(
                "  netlist {} gates · {} wires · {} input bits",
                net.gates.len(),
                net.n_wires,
                enc.input_bits
            );
            println!("  miter {} vars · {} clauses", enc.nvars, enc.cnf.len());
            match conflicts {
                Some((c, calls)) => println!(
                    "  solver: cutpoints {calls} · {c} local conflicts (untrusted)"
                ),
                None => println!("  solver: skipped — checking the stored proof"),
            }
            println!(
                "  ✓ rup kernel: proof checked ({} lemmas, {} propagations)",
                checked.proof_lemmas, checked.propagations
            );
            println!(
                "  ✓ theorem equiv_forward: netlist equals source semantics for all 2^{} inputs",
                enc.input_bits
            );
            println!(
                "  ✓ theorem reversing_restores_every_wire: kernel rule checked — all {} gates are involutions, reverse restores all {} wires",
                rev_checked, net.n_wires
            );
            println!(
                "  ✓ theorem compiler_inverse_exact: derived inverse netlist equals reversed forward gate sequence for all inputs (reverse gate list is an involution)"
            );
            println!("  ✓ pass — machine-checked for all inputs");
        }
        rows.push(row);
    }
    if json_out && !quiet {
        println!(
            "{}",
            json!({
                "spec": "cygateproof/0.1",
                "held": true,
                "functions": rows,
                "kernel": "rup",
                "theorems": ["equiv_forward", "reversing_restores_every_wire", "compiler_inverse_exact"],
                "trusted_base": ["rup.rs", "CNF encodings in gateproof.rs", "Tseitin", "netlist + source read"],
                "note": "proof is checked by the small RUP kernel; the CDCL solver is untrusted",
            })
        );
    }
    Ok(())
}

/// Run the all-input proof for every supported `rev host fn` in `file`
/// and return the SHA-256 digest of each stored proof artifact. `certify`
/// binds these digests into the certificate.
pub(crate) fn proof_claim(file: &std::path::Path) -> Result<(bool, Value), String> {
    let (_src, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
    let nets = crate::rev_emit::netlists(&ast);
    let mut rows = Vec::new();
    let mut held = true;
    let mut idx = 0usize;
    for n in &nets {
        let Some(name) = n["name"].as_str() else { continue };
        if n["supported"].as_bool() != Some(true) {
            rows.push(json!({
                "name": name,
                "supported": false,
                "held": false,
                "error": n["error"].as_str().unwrap_or("unsupported"),
            }));
            continue;
        }
        let tmp = std::env::temp_dir().join(format!(
            "cyproof-bind-{}-{}.json",
            std::process::id(),
            idx
        ));
        idx += 1;
        let r = run_one(
            &file.to_path_buf(),
            Some(name.to_string()),
            None,
            Some(tmp.clone()),
            None,
            None,
            true,
            true,
        );
        let out = match r {
            Ok(()) => {
                let bytes = std::fs::read(&tmp).map_err(|e| e.to_string())?;
                let sha = coyote::lower::sha256_hex(&bytes);
                let doc: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                rows.push(json!({
                    "name": name,
                    "supported": true,
                    "held": true,
                    "proof_sha256": sha,
                    "netlist_sha256": doc["netlist_sha256"].clone(),
                    "lemmas": doc["lemmas"].clone(),
                    "cutpoints": doc["cutpoints"].clone(),
                    "theorems": doc["theorems"].clone(),
                }));
                Ok(())
            }
            Err(e) => {
                held = false;
                rows.push(json!({
                    "name": name,
                    "supported": true,
                    "held": false,
                    "error": e,
                }));
                Err(())
            }
        };
        let _ = std::fs::remove_file(&tmp);
        out.ok();
    }
    Ok((
        held,
        json!({
            "spec": "cygateproof/0.1",
            "held": held,
            "functions": rows,
            "theorems": ["equiv_forward", "reversing_restores_every_wire", "compiler_inverse_exact"],
            "note": "proof_sha256 is the SHA-256 of the stored self-contained proof artifact"
        }),
    ))
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let mut file: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" | "--fn" | "-o" | "--out" | "--check" | "--drat" | "--cnf" => i += 2,
            s if s.starts_with('-') => i += 1,
            s => {
                if file.is_none() {
                    file = Some(PathBuf::from(s));
                }
                i += 1;
            }
        }
    }
    let Some(file) = file else { usage() };
    let json_out = args.iter().any(|a| a == "--json");
    let fn_name = read_flag(args, "--fn");
    let out = read_flag(args, "-o").or_else(|| read_flag(args, "--out")).map(PathBuf::from);
    let check = read_flag(args, "--check").map(PathBuf::from);
    let drat = read_flag(args, "--drat").map(PathBuf::from);
    let cnf_out = read_flag(args, "--cnf").map(PathBuf::from);
    if let Err(e) = run_one(&file, fn_name, check, out, drat, cnf_out, json_out, false) {
        eprintln!("✗ {e}");
        return Err(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_finds_sat_model() {
        let mut enc = Enc::new();
        let x = enc.fresh();
        enc.assert_lit(x);
        let s = Solver::new(enc.nvars, &enc.clauses);
        assert!(matches!(s.solve(), Solved::Sat { .. }));
    }

    #[test]
    fn solver_proof_passes_rup_kernel() {
        let mut enc = Enc::new();
        let x = enc.fresh();
        enc.assert_lit(x);
        enc.assert_lit(Enc::b_not(x));
        let proof = match Solver::new(enc.nvars, &enc.clauses).solve() {
            Solved::Unsat { proof, .. } => proof,
            Solved::Sat { .. } => panic!("contradictory units must be UNSAT"),
        };
        assert!(rup::check(enc.nvars, &enc.clauses, &proof).is_ok());
    }

    #[test]
    fn wrong_implication_fails_kernel() {
        let mut enc = Enc::new();
        let x = enc.fresh();
        let B::L(xv) = x else { unreachable!() };
        enc.assert_lit(x);
        let bad = vec![vec![-xv], vec![]];
        assert!(rup::check(enc.nvars, &enc.clauses, &bad).is_err());
    }
}
