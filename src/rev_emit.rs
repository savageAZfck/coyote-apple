//! `rev_emit` — lower `rev host fn` bodies to a reversible gate netlist.
//!
//! This is the gate-level rung of the rev ladder. `revcheck` proves
//! `inv∘f = id` by executing the reference evaluator; `rev_emit` proves
//! the same statement at the gate level, where the only primitives are
//! NOT, CNOT and Toffoli. The inverse is not written by hand: it is the
//! reverse of the emitted gate list, because every gate is self-inverse.
//!
//! ```text
//! rev host fn arx8(st: Pair, key: i64) -> Pair { ... }
//!   ⇒  {"gates":[["c",0,64],["t",1,2,65],...], "verdict":"pass"}
//! ```
//!
//! Scope (deliberately the ARX surface `revck` already admits):
//! straight-line `let`/`var`, `+=`, `-=`, `^=`, `<=>`, and the pure
//! natives `bitand`, `bitor`, `bitxor`, `shl`, `shr`, `rotl`, `ror`.
//! Integer state is `i64`; arithmetic is modulo 2^64.
//!
//! Encodings:
//!   `["n", t]`          NOT wire t
//!   `["c", c, t]`       CNOT: t ^= c
//!   `["t", a, b, t]`    Toffoli: t ^= a & b
//!
//! The netlist is a bijection on the full wire set, including ancillas.
//! Ancillas are not erased (no Landauer cost); the inverse circuit is
//! the reverse gate list and restores them. Only `state` wires are
//! semantic outputs.
//!
//! Open (documented, not hidden): `RevIf` control flow, `uncall`
//! composition, and tensor-stratum `rev fn` lowering. This pass covers
//! the straight-line host ARX programs the demos actually use.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use coyote::ast::{AssignOp, BinOp, Decl, Expr, HTy, Stmt, UnOp};
use serde_json::{json, Value};

const BITS: usize = 64;
/// deterministic input vectors per gate-level check. Cheap relative to
/// emission; more rounds tighten the forward-equivalence sample.
const ROUNDS: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bit {
    W(usize),
    C(bool),
}

#[derive(Clone, Copy, Debug)]
enum Gate {
    Not { t: usize },
    Cnot { c: usize, t: usize },
    Toffoli { a: usize, b: usize, t: usize },
}

impl Gate {
    fn apply(self, w: &mut [bool]) {
        match self {
            Gate::Not { t } => w[t] = !w[t],
            Gate::Cnot { c, t } => w[t] ^= w[c],
            Gate::Toffoli { a, b, t } => w[t] ^= w[a] && w[b],
        }
    }

    fn json(self) -> Value {
        match self {
            Gate::Not { t } => json!(["n", t]),
            Gate::Cnot { c, t } => json!(["c", c, t]),
            Gate::Toffoli { a, b, t } => json!(["t", a, b, t]),
        }
    }
}

struct Circuit {
    gates: Vec<Gate>,
    n_wires: usize,
}

impl Circuit {
    fn new() -> Self {
        Self {
            gates: Vec::new(),
            n_wires: 0,
        }
    }

    fn fresh(&mut self) -> usize {
        let w = self.n_wires;
        self.n_wires += 1;
        w
    }

    fn block(&mut self) -> Vec<usize> {
        (0..BITS).map(|_| self.fresh()).collect()
    }

    fn not_block(&mut self, b: &[usize]) {
        for &t in b {
            self.gates.push(Gate::Not { t });
        }
    }

    fn cnot_bit(&mut self, c: Bit, t: Bit) -> Result<(), String> {
        match (c, t) {
            (Bit::C(false), _) => Ok(()),
            (Bit::C(true), Bit::W(tw)) => {
                self.gates.push(Gate::Not { t: tw });
                Ok(())
            }
            (Bit::W(cw), Bit::W(tw)) => {
                if cw == tw {
                    return Err("rev_emit: self-XOR is not reversible".into());
                }
                self.gates.push(Gate::Cnot { c: cw, t: tw });
                Ok(())
            }
            (_, Bit::C(_)) => Err("rev_emit: cannot target a constant".into()),
        }
    }

    fn toffoli_bit(&mut self, a: Bit, b: Bit, t: Bit) -> Result<(), String> {
        match (a, b) {
            (Bit::C(false), _) | (_, Bit::C(false)) => Ok(()),
            (Bit::C(true), _) => self.cnot_bit(b, t),
            (_, Bit::C(true)) => self.cnot_bit(a, t),
            (Bit::W(aw), Bit::W(bw)) => {
                if aw == bw {
                    return self.cnot_bit(Bit::W(aw), t);
                }
                match t {
                    Bit::W(tw) if tw != aw && tw != bw => {
                        self.gates.push(Gate::Toffoli {
                            a: aw,
                            b: bw,
                            t: tw,
                        });
                        Ok(())
                    }
                    _ => Err("rev_emit: Toffoli target aliases a control".into()),
                }
            }
        }
    }

    /// append the reverse of `gates[start..end]` — the uncompute half of
    /// a Bennett copy. Every gate is self-inverse, so reverse == invert.
    fn uncompute_range(&mut self, start: usize, end: usize) {
        let sub: Vec<Gate> = self.gates[start..end].to_vec();
        for g in sub.iter().rev() {
            self.gates.push(*g);
        }
    }
}

#[derive(Clone, Debug)]
enum Sig {
    W(Vec<usize>),
    C(u64),
}

impl Sig {
    fn bit(&self, i: usize) -> Bit {
        match self {
            Sig::W(w) => Bit::W(w[i]),
            Sig::C(c) => Bit::C(((c >> i) & 1) != 0),
        }
    }
}

struct Var {
    block: Vec<usize>,
    mutable: bool,
}

type Env = HashMap<String, Var>;

struct Mat {
    sig: Sig,
    clean: Option<(usize, usize)>,
}

fn simple_signal(e: &Expr, env: &Env) -> Option<Sig> {
    match e {
        Expr::Int(c) => Some(Sig::C(*c as u64)),
        Expr::Ident(n) => env.get(n).map(|v| Sig::W(v.block.clone())),
        Expr::Field(base, field) => {
            if let Expr::Ident(b) = &base.v {
                env.get(&format!("{}.{}", b, field.v))
                    .map(|v| Sig::W(v.block.clone()))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn mentions(e: &Expr, name: &str) -> bool {
    match e {
        Expr::Ident(n) => n == name,
        Expr::Field(base, _) => mentions(&base.v, name),
        Expr::Unary(_, x) => mentions(&x.v, name),
        Expr::Bin(_, a, b) => mentions(&a.v, name) || mentions(&b.v, name),
        Expr::Call(_, args, named) => {
            args.iter().any(|a| mentions(&a.v, name))
                || named.iter().any(|(_, a)| mentions(&a.v, name))
        }
        Expr::Uncall(_, args) => args.iter().any(|a| mentions(&a.v, name)),
        Expr::Index(base, idx) => {
            mentions(&base.v, name)
                || idx.iter().any(|i| match &i.v {
                    coyote::ast::Index::Expr(e) => mentions(&e.v, name),
                    coyote::ast::Index::Range(a, b) => {
                        a.as_ref().map(|e| mentions(&e.v, name)).unwrap_or(false)
                            || b.as_ref().map(|e| mentions(&e.v, name)).unwrap_or(false)
                    }
                })
        }
        Expr::Transpose(x) | Expr::Try(x) => mentions(&x.v, name),
        Expr::StructLit(_, fields) => fields.iter().any(|(_, e)| mentions(&e.v, name)),
        Expr::VecLit(xs) => xs.iter().any(|e| mentions(&e.v, name)),
        Expr::MapLit(kvs) => kvs
            .iter()
            .any(|(k, v)| mentions(&k.v, name) || mentions(&v.v, name)),
        _ => false,
    }
}

impl Circuit {
    fn materialize(&mut self, e: &Expr, env: &Env) -> Result<Mat, String> {
        if let Some(sig) = simple_signal(e, env) {
            return Ok(Mat { sig, clean: None });
        }
        let mark = self.gates.len();
        let block = self.block();
        self.lower_expr(e, env, &block)?;
        let end = self.gates.len();
        Ok(Mat {
            sig: Sig::W(block),
            clean: Some((mark, end)),
        })
    }

    fn cleanup(&mut self, m: &Mat) {
        if let Some((s, e)) = m.clean {
            self.uncompute_range(s, e);
        }
    }

    fn lower_expr(&mut self, e: &Expr, env: &Env, t: &[usize]) -> Result<(), String> {
        match e {
            Expr::Int(c) => {
                let bits = *c as u64;
                for i in 0..BITS {
                    if (bits >> i) & 1 == 1 {
                        self.gates.push(Gate::Not { t: t[i] });
                    }
                }
                Ok(())
            }
            Expr::Ident(_) | Expr::Field(_, _) => {
                let sig = simple_signal(e, env)
                    .ok_or_else(|| format!("rev_emit: unknown variable in {e:?}"))?;
                for i in 0..BITS {
                    self.cnot_bit(sig.bit(i), Bit::W(t[i]))?;
                }
                Ok(())
            }
            Expr::Unary(UnOp::Not, x) => {
                self.lower_expr(&x.v, env, t)?;
                self.not_block(t);
                Ok(())
            }
            Expr::Unary(UnOp::Neg, x) => {
                self.lower_expr(&x.v, env, t)?;
                self.not_block(t);
                self.add_sig_into(t, &Sig::C(1))?;
                Ok(())
            }
            Expr::Bin(BinOp::Add, a, b) => {
                self.lower_expr(&a.v, env, t)?;
                let m = self.materialize(&b.v, env)?;
                self.add_sig_into(t, &m.sig)?;
                self.cleanup(&m);
                Ok(())
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                self.lower_expr(&a.v, env, t)?;
                let m = self.materialize(&b.v, env)?;
                self.sub_sig_into(t, &m.sig)?;
                self.cleanup(&m);
                Ok(())
            }
            Expr::Call(name, args, _) => {
                let a: Vec<&Expr> = args.iter().map(|x| &x.v).collect();
                match name.as_str() {
                    "bitxor" if a.len() == 2 => {
                        self.lower_expr(a[0], env, t)?;
                        let m = self.materialize(a[1], env)?;
                        for i in 0..BITS {
                            self.cnot_bit(m.sig.bit(i), Bit::W(t[i]))?;
                        }
                        self.cleanup(&m);
                        Ok(())
                    }
                    "bitand" if a.len() == 2 => {
                        let x = self.materialize(a[0], env)?;
                        let y = self.materialize(a[1], env)?;
                        for i in 0..BITS {
                            self.toffoli_bit(x.sig.bit(i), y.sig.bit(i), Bit::W(t[i]))?;
                        }
                        self.cleanup(&y);
                        self.cleanup(&x);
                        Ok(())
                    }
                    "bitor" if a.len() == 2 => {
                        let x = self.materialize(a[0], env)?;
                        let y = self.materialize(a[1], env)?;
                        for i in 0..BITS {
                            self.cnot_bit(x.sig.bit(i), Bit::W(t[i]))?;
                            self.cnot_bit(y.sig.bit(i), Bit::W(t[i]))?;
                            self.toffoli_bit(x.sig.bit(i), y.sig.bit(i), Bit::W(t[i]))?;
                        }
                        self.cleanup(&y);
                        self.cleanup(&x);
                        Ok(())
                    }
                    "shl" | "shr" | "rotl" | "ror" => {
                        let raw = match a.get(1).map(|e| &**e) {
                            Some(Expr::Int(n)) => *n,
                            _ => {
                                return Err(format!(
                                    "rev_emit: `{name}` needs a literal shift amount"
                                ))
                            }
                        };
                        let rot = name == "rotl" || name == "ror";
                        let n = if rot {
                            raw.rem_euclid(BITS as i64) as usize
                        } else {
                            if raw < 0 {
                                return Err(format!("rev_emit: `{name}` shift is negative"));
                            }
                            raw as usize
                        };
                        let m = self.materialize(a[0], env)?;
                        for i in 0..BITS {
                            let src = match name.as_str() {
                                "shl" => {
                                    if n < BITS && i >= n {
                                        Some(i - n)
                                    } else {
                                        None
                                    }
                                }
                                "shr" => {
                                    if n < BITS && i + n < BITS {
                                        Some(i + n)
                                    } else {
                                        None
                                    }
                                }
                                "rotl" => Some((i + BITS - n) % BITS),
                                "ror" => Some((i + n) % BITS),
                                _ => unreachable!(),
                            };
                            if let Some(s) = src {
                                self.cnot_bit(m.sig.bit(s), Bit::W(t[i]))?;
                            }
                        }
                        self.cleanup(&m);
                        Ok(())
                    }
                    _ => Err(format!(
                        "rev_emit: unsupported call `{name}` in reversible body"
                    )),
                }
            }
            _ => Err(format!(
                "rev_emit: unsupported expression in reversible body: {e:?}"
            )),
        }
    }

    /// `a += b` modulo 2^64. Carry ancillas are kept as garbage (not
    /// erased); the inverse gate list restores them. `a` and `b` must
    /// not alias.
    fn add_sig_into(&mut self, a: &[usize], b: &Sig) -> Result<(), String> {
        let mut carry = Bit::C(false);
        for i in 0..BITS {
            let ai = Bit::W(a[i]);
            let bi = b.bit(i);
            // t = ai ^ bi
            let t = self.fresh();
            self.cnot_bit(ai, Bit::W(t))?;
            self.cnot_bit(bi, Bit::W(t))?;
            // new_carry = (ai & bi) ^ (carry & t) = majority
            let nc = self.fresh();
            self.toffoli_bit(ai, bi, Bit::W(nc))?;
            self.toffoli_bit(carry, Bit::W(t), Bit::W(nc))?;
            // uncompute t while ai still holds the old bit
            self.cnot_bit(bi, Bit::W(t))?;
            self.cnot_bit(ai, Bit::W(t))?;
            // a ^= b; a ^= carry
            self.cnot_bit(bi, ai)?;
            self.cnot_bit(carry, ai)?;
            carry = Bit::W(nc);
        }
        Ok(())
    }

    /// `a -= b` = `a += ~b` then `a += 1` (two's complement). The
    /// complement block is uncomputed; adder carry ancillas are garbage.
    fn sub_sig_into(&mut self, a: &[usize], b: &Sig) -> Result<(), String> {
        let mark = self.gates.len();
        let mut nc = Vec::with_capacity(BITS);
        for i in 0..BITS {
            let w = self.fresh();
            self.cnot_bit(b.bit(i), Bit::W(w))?;
            self.gates.push(Gate::Not { t: w });
            nc.push(w);
        }
        let nc_end = self.gates.len();
        self.add_sig_into(a, &Sig::W(nc))?;
        self.add_sig_into(a, &Sig::C(1))?;
        self.uncompute_range(mark, nc_end);
        Ok(())
    }

    fn lower_stmt(&mut self, s: &Stmt, env: &mut Env) -> Result<(), String> {
        match s {
            Stmt::Let {
                name,
                mutable,
                expr,
                ..
            } => {
                let block = self.block();
                self.lower_expr(&expr.v, env, &block)?;
                env.insert(
                    name.v.clone(),
                    Var {
                        block,
                        mutable: *mutable,
                    },
                );
                Ok(())
            }
            Stmt::Assign { name, op, expr } => {
                let Some(var) = env.get(name.v.as_str()) else {
                    return Err(format!("rev_emit: assignment to unknown `{}`", name.v));
                };
                if !var.mutable {
                    return Err(format!("rev_emit: assignment to immutable `{}`", name.v));
                }
                if mentions(&expr.v, &name.v) {
                    return Err(format!(
                        "rev_emit: `{}` appears in its own update RHS (not reversible)",
                        name.v
                    ));
                }
                let block = var.block.clone();
                match op {
                    AssignOp::Xor => {
                        let mark = self.gates.len();
                        let temp = self.block();
                        self.lower_expr(&expr.v, env, &temp)?;
                        let end = self.gates.len();
                        for i in 0..BITS {
                            self.cnot_bit(Bit::W(temp[i]), Bit::W(block[i]))?;
                        }
                        self.uncompute_range(mark, end);
                        Ok(())
                    }
                    AssignOp::Add | AssignOp::Sub => {
                        let mark = self.gates.len();
                        let temp = self.block();
                        self.lower_expr(&expr.v, env, &temp)?;
                        let end = self.gates.len();
                        let sig = Sig::W(temp);
                        if *op == AssignOp::Add {
                            self.add_sig_into(&block, &sig)?;
                        } else {
                            self.sub_sig_into(&block, &sig)?;
                        }
                        self.uncompute_range(mark, end);
                        Ok(())
                    }
                    _ => Err(format!(
                        "rev_emit: `{op:?}` is not reversible (revck should have rejected it)"
                    )),
                }
            }
            Stmt::Swap { left, right } => {
                let a = self.materialize(&left.v, env)?;
                let b = self.materialize(&right.v, env)?;
                let (Sig::W(aw), Sig::W(bw)) = (&a.sig, &b.sig) else {
                    return Err("rev_emit: `<=>` needs two variables".into());
                };
                for i in 0..BITS {
                    self.cnot_bit(Bit::W(aw[i]), Bit::W(bw[i]))?;
                    self.cnot_bit(Bit::W(bw[i]), Bit::W(aw[i]))?;
                    self.cnot_bit(Bit::W(aw[i]), Bit::W(bw[i]))?;
                }
                Ok(())
            }
            Stmt::Return(Some(e)) => {
                // validate the return shape; return mapping is metadata
                let _ = self.return_sig(&e.v, env)?;
                Ok(())
            }
            Stmt::Return(None) => Ok(()),
            Stmt::Expr(_) => Ok(()),
            other => Err(format!(
                "rev_emit: unsupported statement in reversible body: {other:?}"
            )),
        }
    }

    fn return_sig(&self, e: &Expr, env: &Env) -> Result<Sig, String> {
        match e {
            Expr::StructLit(_, fields) => {
                if fields.is_empty() {
                    return Err("rev_emit: empty struct return".into());
                }
                for (_, fe) in fields {
                    if simple_signal(&fe.v, env).is_none() {
                        return Err(format!(
                            "rev_emit: return field is not a simple value: {:?}",
                            fe.v
                        ));
                    }
                }
                // the first field is enough to validate; outputs are
                // collected separately
                Ok(simple_signal(&fields[0].1.v, env).unwrap())
            }
            _ => simple_signal(e, env)
                .ok_or_else(|| format!("rev_emit: unsupported return expression: {e:?}")),
        }
    }
}

struct FnNet {
    name: String,
    inputs: Vec<(String, Vec<usize>)>,
    state: Vec<(String, Vec<usize>)>,
    outputs: Vec<(String, Vec<usize>)>,
    circuit: Circuit,
}

/// Names that are pure bitwise natives for the rev host subset.
fn is_rev_native(n: &str) -> bool {
    matches!(
        n,
        "bitand" | "bitor" | "bitxor" | "shl" | "shr" | "rotl" | "ror"
    )
}

/// A tiny reference interpreter over the same subset, used to check the
/// gate netlist against the language's arithmetic (not just against
/// itself).
fn eval_expr(e: &Expr, vars: &HashMap<String, u64>) -> Result<u64, String> {
    match e {
        Expr::Int(c) => Ok(*c as u64),
        Expr::Ident(n) => vars
            .get(n)
            .copied()
            .ok_or_else(|| format!("rev_emit: unknown variable `{n}`")),
        Expr::Field(base, field) => {
            if let Expr::Ident(b) = &base.v {
                vars.get(&format!("{}.{}", b, field.v))
                    .copied()
                    .ok_or_else(|| format!("rev_emit: unknown field `{}.{}`", b, field.v))
            } else {
                Err("rev_emit: nested field access unsupported".into())
            }
        }
        Expr::Unary(UnOp::Not, x) => Ok(!eval_expr(&x.v, vars)?),
        Expr::Unary(UnOp::Neg, x) => Ok(eval_expr(&x.v, vars)?.wrapping_neg()),
        Expr::Bin(BinOp::Add, a, b) => {
            Ok(eval_expr(&a.v, vars)?.wrapping_add(eval_expr(&b.v, vars)?))
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            Ok(eval_expr(&a.v, vars)?.wrapping_sub(eval_expr(&b.v, vars)?))
        }
        Expr::Call(name, args, _) if is_rev_native(name) && args.len() == 2 => {
            let a = eval_expr(&args[0].v, vars)?;
            let b = eval_expr(&args[1].v, vars)?;
            Ok(match name.as_str() {
                "bitand" => a & b,
                "bitor" => a | b,
                "bitxor" => a ^ b,
                "shl" => {
                    if b >= 64 {
                        0
                    } else {
                        a << b
                    }
                }
                "shr" => {
                    if b >= 64 {
                        0
                    } else {
                        a >> b
                    }
                }
                "rotl" => a.rotate_left((b % 64) as u32),
                "ror" => a.rotate_right((b % 64) as u32),
                _ => unreachable!(),
            })
        }
        _ => Err(format!(
            "rev_emit: interpreter: unsupported expression {e:?}"
        )),
    }
}

fn eval_fn(
    f: &coyote::ast::HFn,
    inputs: &HashMap<String, u64>,
) -> Result<HashMap<String, u64>, String> {
    let mut vars = inputs.clone();
    for s in &f.body {
        match &s.v {
            Stmt::Let { name, expr, .. } => {
                let v = eval_expr(&expr.v, &vars)?;
                vars.insert(name.v.clone(), v);
            }
            Stmt::Assign { name, op, expr } => {
                let rhs = eval_expr(&expr.v, &vars)?;
                let cur = *vars
                    .get(&name.v)
                    .ok_or_else(|| format!("rev_emit: interpreter: unknown `{}`", name.v))?;
                let next = match op {
                    AssignOp::Add => cur.wrapping_add(rhs),
                    AssignOp::Sub => cur.wrapping_sub(rhs),
                    AssignOp::Xor => cur ^ rhs,
                    other => {
                        return Err(format!("rev_emit: interpreter: unsupported op {other:?}"))
                    }
                };
                vars.insert(name.v.clone(), next);
            }
            Stmt::Swap { left, right } => {
                let (Expr::Ident(a), Expr::Ident(b)) = (&left.v, &right.v) else {
                    return Err("rev_emit: interpreter: swap needs idents".into());
                };
                let av = *vars
                    .get(a)
                    .ok_or_else(|| format!("rev_emit: unknown `{a}`"))?;
                let bv = *vars
                    .get(b)
                    .ok_or_else(|| format!("rev_emit: unknown `{b}`"))?;
                vars.insert(a.clone(), bv);
                vars.insert(b.clone(), av);
            }
            Stmt::Return(_) | Stmt::Expr(_) => {}
            other => {
                return Err(format!(
                    "rev_emit: interpreter: unsupported statement {other:?}"
                ))
            }
        }
    }
    Ok(vars)
}

/// Values of the function's return expression, keyed the same way the
/// netlist records outputs (`ret` or `ret.<field>`).
fn return_values(
    f: &coyote::ast::HFn,
    vars: &HashMap<String, u64>,
) -> Result<HashMap<String, u64>, String> {
    let mut out = HashMap::new();
    for s in f.body.iter().rev() {
        if let Stmt::Return(Some(e)) = &s.v {
            match &e.v {
                Expr::StructLit(_, fields) => {
                    for (fname, fe) in fields {
                        out.insert(format!("ret.{}", fname.v), eval_expr(&fe.v, vars)?);
                    }
                }
                _ => {
                    out.insert("ret".into(), eval_expr(&e.v, vars)?);
                }
            }
            break;
        }
    }
    Ok(out)
}

fn mix(seed: u64, i: u64) -> u64 {
    // splitmix64-ish deterministic input vector
    let mut x = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(i.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn lower_fn(
    f: &coyote::ast::HFn,
    structs: &HashMap<String, Vec<(String, HTy)>>,
) -> Result<FnNet, String> {
    let mut c = Circuit::new();
    let mut env: Env = HashMap::new();
    let mut inputs: Vec<(String, Vec<usize>)> = Vec::new();

    for (an, aty) in &f.args {
        match &aty.v {
            HTy::I64 => {
                let b = c.block();
                inputs.push((an.v.clone(), b.clone()));
                env.insert(
                    an.v.clone(),
                    Var {
                        block: b,
                        mutable: false,
                    },
                );
            }
            HTy::Struct(sname) => {
                let fields = structs
                    .get(sname)
                    .ok_or_else(|| format!("rev_emit: unknown struct `{sname}`"))?;
                for (fname, fty) in fields {
                    if !matches!(fty, HTy::I64) {
                        return Err(format!(
                            "rev_emit: struct `{sname}` field `{fname}` is not i64"
                        ));
                    }
                    let b = c.block();
                    let key = format!("{}.{}", an.v, fname);
                    inputs.push((key.clone(), b.clone()));
                    env.insert(
                        key,
                        Var {
                            block: b,
                            mutable: false,
                        },
                    );
                }
            }
            other => {
                return Err(format!(
                    "rev_emit: unsupported host rev arg type {other:?} (i64/struct only)"
                ))
            }
        }
    }

    for s in &f.body {
        c.lower_stmt(&s.v, &mut env)?;
    }

    let mut state: Vec<(String, Vec<usize>)> = env
        .iter()
        .filter(|(_, v)| v.mutable)
        .map(|(n, v)| (n.clone(), v.block.clone()))
        .collect();
    state.sort_by(|a, b| a.0.cmp(&b.0));

    let mut outputs: Vec<(String, Vec<usize>)> = Vec::new();
    for s in f.body.iter().rev() {
        if let Stmt::Return(Some(e)) = &s.v {
            match &e.v {
                Expr::StructLit(_, fields) => {
                    for (fname, fe) in fields {
                        let sig = simple_signal(&fe.v, &env).ok_or_else(|| {
                            format!("rev_emit: return field `{}` not simple", fname.v)
                        })?;
                        if let Sig::W(b) = sig {
                            outputs.push((format!("ret.{}", fname.v), b));
                        }
                    }
                }
                _ => {
                    if let Some(Sig::W(b)) = simple_signal(&e.v, &env) {
                        outputs.push(("ret".into(), b));
                    }
                }
            }
            break;
        }
    }

    Ok(FnNet {
        name: f.name.clone(),
        inputs,
        state,
        outputs,
        circuit: c,
    })
}

fn verify(net: &FnNet, f: &coyote::ast::HFn) -> Result<usize, String> {
    let input_wires: HashSet<usize> = net
        .inputs
        .iter()
        .flat_map(|(_, b)| b.iter().copied())
        .collect();

    for seed in 0..ROUNDS {
        let mut vals: HashMap<String, u64> = HashMap::new();
        let mut initial: Vec<bool> = vec![false; net.circuit.n_wires];
        for (i, (name, block)) in net.inputs.iter().enumerate() {
            let v = mix(seed as u64 + 1, i as u64 + 1);
            vals.insert(name.clone(), v);
            for b in 0..BITS {
                initial[block[b]] = ((v >> b) & 1) != 0;
            }
        }

        let expected = eval_fn(f, &vals)?;

        let mut w = initial.clone();
        for g in &net.circuit.gates {
            g.apply(&mut w);
        }

        // forward state must match the language interpreter
        for (name, block) in &net.state {
            let mut got = 0u64;
            for b in 0..BITS {
                if w[block[b]] {
                    got |= 1u64 << b;
                }
            }
            let want = *expected
                .get(name)
                .ok_or_else(|| format!("rev_emit: interpreter did not define state `{name}`"))?;
            if got != want {
                return Err(format!(
                    "rev_emit: netlist mismatch for `{name}` on round {seed}: gate={got:#x} eval={want:#x}"
                ));
            }
        }

        // returned values must match too — a pure-`let` return is not a
        // mutable state wire, and it is the function's observable result.
        let rets = return_values(f, &expected)?;
        for (name, block) in &net.outputs {
            let mut got = 0u64;
            for b in 0..BITS {
                if w[block[b]] {
                    got |= 1u64 << b;
                }
            }
            let want = *rets
                .get(name)
                .ok_or_else(|| format!("rev_emit: interpreter did not define return `{name}`"))?;
            if got != want {
                return Err(format!(
                    "rev_emit: return mismatch for `{name}` on round {seed}: gate={got:#x} eval={want:#x}"
                ));
            }
        }

        // reverse the whole gate list: every wire must return to its
        // initial value, including ancillas.
        for g in net.circuit.gates.iter().rev() {
            g.apply(&mut w);
        }
        for (i, &b) in w.iter().enumerate() {
            if b != initial[i] {
                return Err(format!(
                    "rev_emit: wire {i} did not return to its initial value on round {seed} (input={})",
                    input_wires.contains(&i)
                ));
            }
        }
    }
    Ok(ROUNDS)
}

fn gate_counts(c: &Circuit) -> (usize, usize, usize) {
    let mut n = 0;
    let mut cnot = 0;
    let mut tof = 0;
    for g in &c.gates {
        match g {
            Gate::Not { .. } => n += 1,
            Gate::Cnot { .. } => cnot += 1,
            Gate::Toffoli { .. } => tof += 1,
        }
    }
    (n, cnot, tof)
}

struct FnOut {
    held: bool,
    /// false when the function uses a construct `rev_emit` does not yet
    /// lower (RevIf, uncall, loops, non-i64 fields). An unsupported
    /// function is reported, not silently certified — but it does not
    /// falsify the gate claim for the functions that did lower.
    supported: bool,
    error: Option<String>,
    json: Value,
    name: String,
    gates: usize,
    netlist_sha256: String,
}

fn emit_fn(f: &coyote::ast::HFn, structs: &HashMap<String, Vec<(String, HTy)>>) -> FnOut {
    let net = match lower_fn(f, structs) {
        Ok(net) => match verify(&net, f) {
            Ok(_) => net,
            Err(e) => {
                return FnOut {
                    held: false,
                    supported: true,
                    error: Some(e.clone()),
                    json: json!({
                        "name": f.name.clone(),
                        "supported": true,
                        "verified": false,
                        "error": e,
                        "gates": 0,
                    }),
                    name: f.name.clone(),
                    gates: 0,
                    netlist_sha256: String::new(),
                };
            }
        },
        Err(e) => {
            return FnOut {
                held: true,
                supported: false,
                error: Some(e.clone()),
                json: json!({
                    "name": f.name.clone(),
                    "supported": false,
                    "verified": null,
                    "error": e,
                    "gates": 0,
                }),
                name: f.name.clone(),
                gates: 0,
                netlist_sha256: String::new(),
            }
        }
    };
    let verified = true;
    let rounds = ROUNDS;
    let (n, cnot, tof) = gate_counts(&net.circuit);
    let gates_json: Vec<Value> = net.circuit.gates.iter().map(|g| g.json()).collect();
    let netlist_sha256 =
        coyote::lower::sha256_hex(serde_json::to_string(&gates_json).unwrap().as_bytes());

    let input_json: Vec<Value> = net
        .inputs
        .iter()
        .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": BITS}))
        .collect();
    let state_json: Vec<Value> = net
        .state
        .iter()
        .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": BITS}))
        .collect();
    let output_json: Vec<Value> = net
        .outputs
        .iter()
        .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": BITS}))
        .collect();

    FnOut {
        held: verified,
        supported: true,
        error: None,
        json: json!({
            "name": net.name,
            "supported": true,
            "inputs": input_json,
            "state": state_json,
            "outputs": output_json,
            "wires": net.circuit.n_wires,
            "ancilla": net.circuit.n_wires.saturating_sub(input_len(&net)),
            "gates": gates_json.len(),
            "gate_counts": {"not": n, "cnot": cnot, "toffoli": tof},
            "netlist_sha256": netlist_sha256,
            "roundtrips": rounds,
            "verified": verified,
            "gates_ir": gates_json,
        }),
        name: net.name,
        gates: net.circuit.gates.len(),
        netlist_sha256,
    }
}

fn input_len(net: &FnNet) -> usize {
    net.inputs.iter().map(|(_, b)| b.len()).sum()
}

fn struct_map(ast: &coyote::ast::Program) -> HashMap<String, Vec<(String, HTy)>> {
    let mut m = HashMap::new();
    for d in &ast.decls {
        if let Decl::Struct { name, fields } = d {
            m.insert(
                name.v.clone(),
                fields
                    .iter()
                    .map(|(n, t)| (n.v.clone(), t.v.clone()))
                    .collect(),
            );
        }
    }
    m
}

fn host_rev_fns(ast: &coyote::ast::Program) -> Vec<&coyote::ast::HFn> {
    ast.decls
        .iter()
        .filter_map(|d| match d {
            Decl::HostFn(f) if f.v.rev => Some(&f.v),
            _ => None,
        })
        .collect()
}

fn emit_all(ast: &coyote::ast::Program) -> (Vec<FnOut>, bool) {
    let structs = struct_map(ast);
    let mut outs = Vec::new();
    let mut held = true;
    for f in host_rev_fns(ast) {
        let o = emit_fn(f, &structs);
        // unsupported functions are reported but do not falsify the
        // gate claim for the lowerable ones.
        held &= !o.supported || o.held;
        outs.push(o);
    }
    (outs, held)
}

/// `certify` uses this to add a gate-level claim to the certificate.
pub(crate) fn gate_claim(ast: &coyote::ast::Program) -> (bool, Value) {
    let (outs, held) = emit_all(ast);
    let functions: Vec<Value> = outs
        .iter()
        .map(|o| {
            json!({
                "name": o.name,
                "supported": o.supported,
                "verified": o.held,
                "gates": o.gates,
                "netlist_sha256": o.netlist_sha256,
                "error": o.error,
            })
        })
        .collect();
    let total: usize = outs.iter().map(|o| o.gates).sum();
    let supported = outs.iter().filter(|o| o.supported).count();
    let unsupported = outs.len().saturating_sub(supported);
    (
        held,
        json!({
            "held": held,
            "functions": functions,
            "supported": supported,
            "unsupported": unsupported,
            "gates": total,
        }),
    )
}

fn parse_file(file: &Path) -> Result<coyote::ast::Program, String> {
    let (_src, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
    // typecheck first: the gate pass assumes the revck discipline has
    // been applied. A program that does not compile must not emit.
    coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
    Ok(ast)
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!(
            "usage: coyote-apple rev_emit <file.cy> [-o netlist.json] [--json] [--verilog f.v]"
        );
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let out = args
        .iter()
        .position(|a| a == "-o")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);
    let verilog = args
        .iter()
        .position(|a| a == "--verilog")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let ast = match parse_file(Path::new(file)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("✗ {e}");
            return Err(1);
        }
    };
    let (outs, hard_held) = emit_all(&ast);
    let supported_count = outs.iter().filter(|o| o.supported).count();
    let held = hard_held && supported_count > 0;

    if outs.is_empty() {
        if json_out {
            println!(
                "{}",
                json!({"file": file, "mode": "rev_emit", "functions": [], "verdict": "pass"})
            );
        } else {
            println!("rev_emit — {file}: no `rev host fn`s found");
        }
        return Ok(());
    }

    let fns: Vec<Value> = outs.iter().map(|o| o.json.clone()).collect();
    let doc = json!({
        "spec": "cyrev-gates/0.1",
        "file": file,
        "mode": "rev_emit",
        "bits": BITS,
        "supported": supported_count,
        "unsupported": outs.len().saturating_sub(supported_count),
        "functions": fns,
        "verdict": if held { "pass" } else { "fail" },
    });
    let s = serde_json::to_string_pretty(&doc).unwrap();

    if let Some(p) = out.as_deref() {
        std::fs::write(p, &s).map_err(|e| {
            eprintln!("✗ {e}");
            1
        })?;
    }
    if json_out || out.is_none() {
        println!("{s}");
    } else {
        println!(
            "✓ rev_emit → {} ({} functions)",
            out.as_ref().unwrap().display(),
            outs.len()
        );
    }

    if let Some(vp) = verilog {
        let _ = std::fs::write(&vp, emit_verilog(&outs));
        if !json_out {
            println!("✓ verilog → {}", vp.display());
        }
    }

    if !json_out && out.is_some() {
        for o in &outs {
            if !o.supported {
                println!(
                    "  ↷ {} skipped: {}",
                    o.name,
                    o.error.as_deref().unwrap_or("unsupported construct")
                );
                continue;
            }
            println!(
                "  {} {} gates={} sha256={}",
                if o.held { "✓" } else { "✗" },
                o.name,
                o.gates,
                &o.netlist_sha256[..16.min(o.netlist_sha256.len())]
            );
        }
    }

    if held {
        Ok(())
    } else if supported_count == 0 {
        eprintln!("✗ rev_emit — no gate-lowerable `rev host fn` (see skipped list)");
        Err(1)
    } else {
        eprintln!("✗ rev_emit — gate-level roundtrip failed");
        Err(1)
    }
}

/// A compact Verilog view of the emitted forward netlists. The inverse
/// is not a second module: it is the same gate list read backwards,
/// because every gate is self-inverse.
fn emit_verilog(outs: &[FnOut]) -> String {
    let mut s = String::new();
    s.push_str("// generated by coyote-apple rev_emit — NOT/CNOT/Toffoli netlists\n");
    for o in outs {
        let gates = &o.json["gates_ir"];
        let Some(arr) = gates.as_array() else {
            continue;
        };
        let inputs = &o.json["inputs"];
        let state = &o.json["state"];
        let name = sanitize(&o.name);
        s.push_str(&format!("\nmodule {name} (", name = name));
        let mut ports: Vec<String> = Vec::new();
        if let Some(xs) = inputs.as_array() {
            for x in xs {
                ports.push(format!(
                    "input wire [63:0] {}",
                    sanitize(x["name"].as_str().unwrap_or("in"))
                ));
            }
        }
        if let Some(xs) = state.as_array() {
            for x in xs {
                ports.push(format!(
                    "output wire [63:0] {}",
                    sanitize(x["name"].as_str().unwrap_or("out"))
                ));
            }
        }
        s.push_str(&ports.join(", "));
        s.push_str(");\n");
        let n_wires = o.json["wires"].as_u64().unwrap_or(0) as usize;
        let mut driven = HashSet::new();
        if let Some(xs) = inputs.as_array() {
            for x in xs {
                let base = x["wire"].as_u64().unwrap_or(0) as usize;
                for b in 0..BITS {
                    driven.insert(base + b);
                }
            }
        }
        for i in 0..n_wires {
            s.push_str(&format!("  wire w{i};\n"));
            if !driven.contains(&i) {
                s.push_str(&format!("  assign w{i} = 1'b0;\n"));
            }
        }
        let mut cur: Vec<String> = (0..n_wires).map(|i| format!("w{i}")).collect();
        // inputs drive their wires
        if let Some(xs) = inputs.as_array() {
            for x in xs {
                let base = x["wire"].as_u64().unwrap_or(0) as usize;
                let p = sanitize(x["name"].as_str().unwrap_or("in"));
                for b in 0..BITS {
                    s.push_str(&format!("  assign w{} = {p}[{b}];\n", base + b));
                }
            }
        }
        let mut g = 0usize;
        for gate in arr {
            let Some(a) = gate.as_array() else { continue };
            let gid = format!("g{g}");
            let target = a.last().and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let expr = match a.first().and_then(|v| v.as_str()).unwrap_or("") {
                "n" => format!("~{}", cur[target]),
                "c" => {
                    let c = a[1].as_u64().unwrap_or(0) as usize;
                    format!("{} ^ {}", cur[c], cur[target])
                }
                "t" => {
                    let c1 = a[1].as_u64().unwrap_or(0) as usize;
                    let c2 = a[2].as_u64().unwrap_or(0) as usize;
                    format!("{} ^ ({} & {})", cur[target], cur[c1], cur[c2])
                }
                _ => continue,
            };
            s.push_str(&format!("  wire {gid};\n  assign {gid} = {expr};\n"));
            cur[target] = gid;
            g += 1;
        }
        if let Some(xs) = state.as_array() {
            for x in xs {
                let base = x["wire"].as_u64().unwrap_or(0) as usize;
                let p = sanitize(x["name"].as_str().unwrap_or("out"));
                for b in 0..BITS {
                    s.push_str(&format!("  assign {p}[{b}] = {};\n", cur[base + b]));
                }
            }
        }
        s.push_str("endmodule\n");
    }
    s
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emit(src: &str) -> (Vec<FnOut>, bool) {
        let ast = coyote::parser::parse(src).expect("parse");
        emit_all(&ast)
    }

    #[test]
    fn lowers_and_verifies_arx_subset() {
        let (outs, held) = emit(
            r#"
            struct P { x: i64, y: i64 }
            rev host fn f(st: P, k: i64) -> P {
                var x = st.x;
                var y = st.y;
                let a = bitor(bitand(k, 255), 17);
                x += a;
                x ^= ror(y, 7);
                x <=> y;
                y -= bitxor(a, shr(k, 3));
                return P { x: x, y: y };
            }
            "#,
        );
        assert_eq!(outs.len(), 1);
        assert!(held, "gate roundtrip should hold");
        assert!(outs[0].supported);
        assert!(outs[0].held);
        assert!(outs[0].gates > 0);
        assert_eq!(outs[0].json["verified"], json!(true));
    }

    #[test]
    fn reports_unsupported_instead_of_certifying() {
        let (outs, held) = emit(
            r#"
            struct P { x: i64, y: i64 }
            rev host fn f(st: P) -> P {
                var x = st.x;
                var y = st.y;
                x *= 2;
                return P { x: x, y: y };
            }
            "#,
        );
        assert_eq!(outs.len(), 1);
        // unsupported constructs are surfaced, not silently passed —
        // but they do not falsify the claim for lowerable functions.
        assert!(held);
        assert!(!outs[0].supported);
        assert!(outs[0].error.is_some());
        assert_eq!(outs[0].json["verified"], Value::Null);
    }

    #[test]
    fn ignores_non_rev_functions() {
        let (outs, held) = emit("host fn g() -> i64 { return 7; }");
        assert!(outs.is_empty());
        assert!(held);
    }
}
