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
//! straight-line `let`/`var`, `+=`, `-=`, `^=`, `<=>`, the pure
//! natives `bitand`, `bitor`, `bitxor`, `shl`, `shr`, `rotl`, `ror`,
//! the dual-branch `fi` conditional, and reversible composition
//! (`x = g(x, ctx)` / `x = uncall g(x, ctx)`). Integer state is
//! `i64`; arithmetic is modulo 2^64.
//!
//! Encodings:
//!   `["n", t]`          NOT wire t
//!   `["c", c, t]`       CNOT: t ^= c
//!   `["t", a, b, t]`    Toffoli: t ^= a & b
//!
//! The netlist is a bijection on the full wire set, including ancillas.
//! The inverse circuit is the reverse gate list and restores every wire,
//! so uncomputing is zero-erasure. `rev_emit` additionally reports the
//! ancilla *garbage* left at forward exit and the Landauer floor for
//! erasing it when a caller wants to reuse the wire set without running
//! the inverse. Only `state` wires are semantic outputs.
//!
//! Scope: straight-line host ARX, the dual-branch `fi` conditional,
//! constant-trip `for`, bounded counter `while`, context-dispatched
//! `switch`/`match`, scalar-state composition, and tensor-stratum `rev fn`
//! lowering. Struct-state composition is type-checked by `revck` for
//! state cells whose type matches a struct-state callee; gate-level
//! inlining currently supports scalar integer state cells (nested-struct
//! composition is reported unsupported rather than silently accepted).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use coyote::ast::{sp, AssignOp, BinOp, Decl, DType, Expr, HFn, HTy, Stmt, Target, UnOp};
use coyote::eval::Evaluator;
use coyote::typeck::{Checked, TExpr, TProgram, TStmt, Typed};
use serde_json::{json, Value};

const BITS: usize = 64;
/// deterministic input vectors per gate-level check. Cheap relative to
/// emission; more rounds tighten the forward-equivalence sample.
const ROUNDS: usize = 128;

/// Boltzmann constant, joules per kelvin (SI).
const K_B: f64 = 1.380_649e-23;
/// Reference temperature for the Landauer floor (room temperature).
const LANDAUER_TEMPERATURE_K: f64 = 300.0;

/// Thermodynamic bookkeeping for a closed reversible netlist. A
/// reversible circuit erases nothing during evaluation — the inverse is
/// the reverse gate list. The only irreversibility is *ancilla garbage*:
/// scratch wires left set at forward exit, which must be either
/// uncomputed (free, extra gates) or erased (Landauer cost). Both sides
/// are reported so the claim is exact rather than rhetorical.
///
/// Invariant: over one forward pass ancillas start at zero, so
/// `ancilla_sets - ancilla_clears == garbage_bits` for every round.
#[derive(Clone, Debug, Default)]
pub(crate) struct ErasureStats {
    #[allow(dead_code)]
    wires: usize,
    input_bits: usize,
    /// true scratch space: wires that are not inputs, state, or returns
    ancilla_bits: usize,
    /// worst-case number of ancilla wires left set at forward exit
    garbage_bits_max: usize,
    /// mean number of ancilla wires left set at forward exit
    garbage_bits_avg: f64,
    /// mean ancilla 0→1 target toggles per round (scratch births)
    ancilla_sets_avg: f64,
    /// mean ancilla 1→0 target toggles per round (Bennett uncompute)
    ancilla_clears_avg: f64,
    /// worst-case ancilla 0→1 / 1→0 toggles in one round
    ancilla_sets_max: usize,
    ancilla_clears_max: usize,
    /// Landauer floor for erasing `garbage_bits_max` at 300 K, joules
    landauer_floor_joules: f64,
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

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
    /// functions currently being inlined — recursion guard for
    /// reversible composition.
    inline_stack: Vec<String>,
    /// pure `let` bindings lowered at the current function/callee top
    /// level, with the gate range that computes each block. Unused lets
    /// are uncomputed at exit so the netlist carries no let garbage.
    let_stack: Vec<LetRec>,
    /// false while lowering `fi` branches: branch scratch is uncomputed
    /// wholesale, so inner lets must not be recorded for a later pass.
    record_lets: bool,
    /// statement-boundary snapshots for cutpoint equivalence proofs
    trace: Vec<TraceStep>,
    /// active branch-condition wire indices for guarded cut points
    guard_stack: Vec<usize>,
    /// statically known integer values for local loop counters / lets
    static_ints: HashMap<String, i128>,
    /// Use direct active-guard lowering for clean `fi` branches. Set only
    /// when the replay path would produce an oversized netlist (deeply
    /// nested conditionals expand controls exponentially); existing small
    /// netlists keep their exact gate list.
    force_merge: bool,
    /// Current active branch guard wire. Computational gates are emitted
    /// controlled by this single wire; reversing/uncomputing ranges and the
    /// multi-control helper write physical gates directly.
    active_guard: Option<usize>,
}

#[derive(Clone, Debug)]
struct LetRec {
    block: Vec<usize>,
    mark: usize,
    end: usize,
}

impl Circuit {
    fn new() -> Self {
        Self {
            gates: Vec::new(),
            n_wires: 0,
            inline_stack: Vec::new(),
            let_stack: Vec::new(),
            record_lets: true,
            trace: Vec::new(),
            guard_stack: Vec::new(),
            static_ints: HashMap::new(),
            force_merge: false,
            active_guard: None,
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

    fn block_n(&mut self, n: usize) -> Vec<usize> {
        (0..n).map(|_| self.fresh()).collect()
    }

    /// Emit one computational gate, controlled by the active branch guard
    /// when there is one. The guard is folded once per gate; it is never
    /// re-applied on top of already-controlled gates, so nested branches
    /// grow linearly rather than exponentially.
    fn emit_gate(&mut self, g: Gate) -> Result<(), String> {
        let Some(cg) = self.active_guard else {
            self.gates.push(g);
            return Ok(());
        };
        match g {
            Gate::Not { t } => self.multi_control(&[Bit::W(cg)], t),
            Gate::Cnot { c, t } => self.multi_control(&[Bit::W(cg), Bit::W(c)], t),
            Gate::Toffoli { a, b, t } => {
                self.multi_control(&[Bit::W(cg), Bit::W(a), Bit::W(b)], t)
            }
        }
    }

    fn not_block(&mut self, b: &[usize]) -> Result<(), String> {
        for &t in b {
            self.emit_gate(Gate::Not { t })?;
        }
        Ok(())
    }

    fn cnot_bit(&mut self, c: Bit, t: Bit) -> Result<(), String> {
        match (c, t) {
            (Bit::C(false), _) => Ok(()),
            (Bit::C(true), Bit::W(tw)) => self.emit_gate(Gate::Not { t: tw }),
            (Bit::W(cw), Bit::W(tw)) => {
                if cw == tw {
                    return Err("rev_emit: self-XOR is not reversible".into());
                }
                self.emit_gate(Gate::Cnot { c: cw, t: tw })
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
                        self.emit_gate(Gate::Toffoli {
                            a: aw,
                            b: bw,
                            t: tw,
                        })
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

    /// Uncompute pure `let` bindings recorded above `base`, newest first,
    /// unless their block is observable (state or return). Reversing each
    /// binding's construction range clears it; dependencies are earlier
    /// lets/inputs that are still live at that point.
    fn uncompute_lets(&mut self, base: usize, observable: &HashSet<usize>) {
        let recs: Vec<LetRec> = self.let_stack.drain(base..).collect();
        for r in recs.into_iter().rev() {
            if r.block.iter().any(|w| observable.contains(w)) {
                continue;
            }
            self.uncompute_range(r.mark, r.end);
        }
    }

    /// Append `t ^= AND(control wires)` for any number of controls, using
    /// clean ancillas to fold the conjunction tree. Every ancilla returns
    /// to zero, so the construction adds no garbage.
    fn and_into(&mut self, ws: &[usize], t: usize) -> Result<(), String> {
        match ws.len() {
            0 => {
                self.gates.push(Gate::Not { t });
                Ok(())
            }
            1 => {
                self.gates.push(Gate::Cnot { c: ws[0], t });
                Ok(())
            }
            2 => {
                if ws[0] == ws[1] {
                    self.gates.push(Gate::Cnot { c: ws[0], t });
                } else {
                    self.gates.push(Gate::Toffoli {
                        a: ws[0],
                        b: ws[1],
                        t,
                    });
                }
                Ok(())
            }
            n => {
                let mid = n / 2;
                let parts: [&[usize]; 2] = [&ws[..mid], &ws[mid..]];
                let mut temps = Vec::with_capacity(2);
                for part in parts {
                    let h = self.fresh();
                    self.and_into(part, h)?;
                    temps.push(h);
                }
                self.and_into(&temps, t)?;
                // uncompute the pair temps (their inputs are unchanged)
                for (part, h) in parts.into_iter().zip(temps) {
                    self.and_into(part, h)?;
                }
                Ok(())
            }
        }
    }

    /// Append a gate of the same effect as `t ^= c & AND(ctrls)`. Constant
    /// controls are folded away; duplicate wires are collapsed.
    fn multi_control(&mut self, ctrls: &[Bit], t: usize) -> Result<(), String> {
        let mut ws: Vec<usize> = Vec::with_capacity(ctrls.len());
        for c in ctrls {
            match *c {
                Bit::C(false) => return Ok(()),
                Bit::C(true) => {}
                Bit::W(w) => {
                    if w == t {
                        return Err("rev_emit: controlled gate target aliases its control".into());
                    }
                    if !ws.contains(&w) {
                        ws.push(w);
                    }
                }
            }
        }
        if ws.is_empty() {
            // unconditional NOT (a constant-true control)
            self.gates.push(Gate::Not { t });
            return Ok(());
        }
        self.and_into(&ws, t)
    }

    /// Re-emit a captured gate list with an extra control bit: each NOT
    /// becomes CNOT, each CNOT becomes Toffoli, each Toffoli becomes a
    /// 3-control Toffoli folded through a clean ancilla. When `ctrl` is
    /// false the whole block is a no-op; when true it is the original.
    #[allow(dead_code)]
    fn emit_controlled(&mut self, gates: &[Gate], ctrl: Bit) -> Result<(), String> {
        for g in gates {
            match *g {
                Gate::Not { t } => self.multi_control(&[ctrl], t)?,
                Gate::Cnot { c, t } => self.multi_control(&[ctrl, Bit::W(c)], t)?,
                Gate::Toffoli { a, b, t } => {
                    self.multi_control(&[ctrl, Bit::W(a), Bit::W(b)], t)?
                }
            }
        }
        Ok(())
    }

    fn record_trace(&mut self, env: &Env) {
        let guard = if self.guard_stack.is_empty() {
            None
        } else {
            Some(self.guard_stack.clone())
        };
        self.trace.push(TraceStep {
            gate_end: self.gates.len(),
            vars: mutable_snapshot(env),
            guard,
        });
    }

    fn replay_controlled(
        &mut self,
        gates: &[Gate],
        ctrl: Bit,
        base_old: usize,
        pending: Vec<TraceStep>,
    ) -> Result<(), String> {
        let mut pi = 0usize;
        while pi < pending.len() && pending[pi].gate_end <= base_old {
            let mut st = pending[pi].clone();
            st.gate_end = self.gates.len();
            self.trace.push(st);
            pi += 1;
        }
        for (i, g) in gates.iter().enumerate() {
            match *g {
                Gate::Not { t } => self.multi_control(&[ctrl], t)?,
                Gate::Cnot { c, t } => self.multi_control(&[ctrl, Bit::W(c)], t)?,
                Gate::Toffoli { a, b, t } => {
                    self.multi_control(&[ctrl, Bit::W(a), Bit::W(b)], t)?
                }
            }
            let old_cur = base_old + i + 1;
            while pi < pending.len() && pending[pi].gate_end <= old_cur {
                let mut st = pending[pi].clone();
                st.gate_end = self.gates.len();
                self.trace.push(st);
                pi += 1;
            }
        }
        while pi < pending.len() {
            let mut st = pending[pi].clone();
            st.gate_end = self.gates.len();
            self.trace.push(st);
            pi += 1;
        }
        Ok(())
    }
}

fn subst_for_expr(e: &Expr, var: &str, val: i64) -> Expr {
    match e {
        Expr::Ident(n) if n == var => Expr::Int(val),
        Expr::Unary(op, a) => Expr::Unary(*op, Box::new(sp(subst_for_expr(&a.v, var, val), a.line, a.col))),
        Expr::Bin(op, a, b) => Expr::Bin(
            *op,
            Box::new(sp(subst_for_expr(&a.v, var, val), a.line, a.col)),
            Box::new(sp(subst_for_expr(&b.v, var, val), b.line, b.col)),
        ),
        Expr::Call(n, args, named) => Expr::Call(
            n.clone(),
            args.iter().map(|a| sp(subst_for_expr(&a.v, var, val), a.line, a.col)).collect(),
            named.iter().map(|(k, a)| (k.clone(), sp(subst_for_expr(&a.v, var, val), a.line, a.col))).collect(),
        ),
        Expr::Uncall(n, args) => Expr::Uncall(
            n.clone(),
            args.iter().map(|a| sp(subst_for_expr(&a.v, var, val), a.line, a.col)).collect(),
        ),
        Expr::StructLit(n, fields) => Expr::StructLit(
            n.clone(),
            fields.iter().map(|(k, a)| (k.clone(), sp(subst_for_expr(&a.v, var, val), a.line, a.col))).collect(),
        ),
        Expr::Field(base, f) => Expr::Field(Box::new(sp(subst_for_expr(&base.v, var, val), base.line, base.col)), f.clone()),
        other => other.clone(),
    }
}

fn subst_for_stmt(st: &coyote::ast::Sp<Stmt>, var: &str, val: i64) -> coyote::ast::Sp<Stmt> {
    let r = match &st.v {
        Stmt::Let { name, hty, ty, mutable, expr } => Stmt::Let {
            name: name.clone(), hty: hty.clone(), ty: ty.clone(), mutable: *mutable,
            expr: sp(subst_for_expr(&expr.v, var, val), expr.line, expr.col),
        },
        Stmt::Assign { name, op, expr } => Stmt::Assign {
            name: name.clone(), op: *op,
            expr: sp(subst_for_expr(&expr.v, var, val), expr.line, expr.col),
        },
        Stmt::RevIf { test, assertion, then, els } => Stmt::RevIf {
            test: sp(subst_for_expr(&test.v, var, val), test.line, test.col),
            assertion: sp(subst_for_expr(&assertion.v, var, val), assertion.line, assertion.col),
            then: then.iter().map(|x| subst_for_stmt(x, var, val)).collect(),
            els: els.iter().map(|x| subst_for_stmt(x, var, val)).collect(),
        },
        Stmt::For { var: fv, lo, hi, body } => Stmt::For {
            var: fv.clone(),
            lo: sp(subst_for_expr(&lo.v, var, val), lo.line, lo.col),
            hi: sp(subst_for_expr(&hi.v, var, val), hi.line, hi.col),
            body: if fv.v == var { body.clone() } else { body.iter().map(|x| subst_for_stmt(x, var, val)).collect() },
        },
        other => other.clone(),
    };
    sp(r, st.line, st.col)
}

/// Names assigned (or swapped) anywhere in `stmts`, recursing into `fi`.
fn collect_writes(stmts: &[coyote::ast::Sp<Stmt>], out: &mut HashSet<String>) {
    for s in stmts {
        match &s.v {
            Stmt::Assign { name, .. } => {
                out.insert(name.v.clone());
            }
            Stmt::Swap { left, right } => {
                if let Expr::Ident(n) = &left.v {
                    out.insert(n.clone());
                }
                if let Expr::Ident(n) = &right.v {
                    out.insert(n.clone());
                }
            }
            Stmt::RevIf { then, els, .. } => {
                collect_writes(then, out);
                collect_writes(els, out);
            }
            Stmt::For { body, .. } => collect_writes(body, out),
            _ => {}
        }
    }
}

/// A `fi` branch is safe for controlled lowering when it has no branch-local
/// mutable binding and every pure `let` reads only values the branch does
/// not write (so reversing the let's construction at branch exit is exact).
fn branch_is_clean(
    stmts: &[coyote::ast::Sp<Stmt>],
    state_names: &HashSet<String>,
    writes: &HashSet<String>,
) -> bool {
    for s in stmts {
        match &s.v {
            Stmt::Let { mutable, expr, .. } => {
                if *mutable {
                    return false;
                }
                for n in state_names.iter().chain(writes.iter()) {
                    if mentions(&expr.v, n) {
                        return false;
                    }
                }
            }
            Stmt::RevIf {
                test, then, els, ..
            } => {
                if !branch_is_clean(then, state_names, writes)
                    || !branch_is_clean(els, state_names, writes)
                {
                    return false;
                }
                let mut inner = HashSet::new();
                collect_writes(then, &mut inner);
                collect_writes(els, &mut inner);
                for n in &inner {
                    if mentions(&test.v, n) {
                        return false;
                    }
                }
            }
            _ => {}
        }
    }
    true
}

#[derive(Clone, Debug)]
enum Sig {
    W(Vec<usize>),
    C(u128),
}

impl Sig {
    fn bit(&self, i: usize) -> Bit {
        match self {
            Sig::W(w) => w.get(i).copied().map(Bit::W).unwrap_or(Bit::C(false)),
            Sig::C(c) => Bit::C(c.checked_shr(i as u32).map(|v| v & 1 != 0).unwrap_or(false)),
        }
    }

    fn width(&self) -> Option<usize> {
        match self {
            Sig::W(w) => Some(w.len()),
            Sig::C(_) => None,
        }
    }
}

fn sig_len(x: &Sig, y: &Sig) -> usize {
    x.width().or_else(|| y.width()).unwrap_or(BITS)
}

fn const_signed(c: u128, width: usize) -> i128 {
    if width >= 128 {
        return c as i128;
    }
    let mask = (1u128 << width) - 1;
    let v = c & mask;
    let sign = 1u128 << (width - 1);
    if v & sign != 0 {
        (v as i128) - (1i128 << width)
    } else {
        v as i128
    }
}

fn expr_width(e: &Expr, env: &Env) -> Option<usize> {
    match e {
        Expr::Int(_) => None,
        Expr::Ident(n) => env.get(n).map(|v| v.block.len()),
        Expr::Field(base, f) => {
            if let Expr::Ident(b) = &base.v {
                env.get(&format!("{}.{}", b, f.v)).map(|v| v.block.len())
            } else {
                None
            }
        }
        Expr::Unary(_, x) => expr_width(&x.v, env),
        Expr::Bin(_, a, b) => expr_width(&a.v, env).or_else(|| expr_width(&b.v, env)),
        Expr::Call(_, args, _) => args.iter().find_map(|a| expr_width(&a.v, env)),
        _ => None,
    }
}

#[derive(Clone)]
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
        Expr::Int(c) => Some(Sig::C(*c as i128 as u128)),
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

/// Boolean predicates accepted by the `fi` lowering: literals, `!`,
/// `&&`/`||`, and the six i64 comparisons. Kept in one place so the
/// gate emitter and the reference interpreter agree on the surface.
fn check_bool(e: &Expr) -> Result<(), String> {
    match e {
        Expr::Bool(_) => Ok(()),
        Expr::Unary(UnOp::Not, x) => check_bool(&x.v),
        Expr::Bin(BinOp::And, a, b) | Expr::Bin(BinOp::Or, a, b) => {
            check_bool(&a.v)?;
            check_bool(&b.v)
        }
        Expr::Bin(
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge,
            _,
            _,
        ) => Ok(()),
        _ => Err(format!(
            "rev_emit: unsupported `fi` predicate (bool literals, !, &&, ||, comparisons only): {e:?}"
        )),
    }
}

fn has_muldiv(e: &Expr) -> bool {
    match e {
        Expr::Unary(_, x) => has_muldiv(&x.v),
        Expr::Bin(BinOp::Mul, _, _) | Expr::Bin(BinOp::Div, _, _) => true,
        Expr::Bin(_, a, b) => has_muldiv(&a.v) || has_muldiv(&b.v),
        Expr::Call(_, args, named) => {
            args.iter().any(|a| has_muldiv(&a.v))
                || named.iter().any(|(_, a)| has_muldiv(&a.v))
        }
        _ => false,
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
        let width = expr_width(e, env).unwrap_or(BITS);
        let block = self.block_n(width);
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
                let bits = *c as i128 as u128;
                for i in 0..t.len() {
                    if bits.checked_shr(i as u32).map(|v| v & 1 == 1).unwrap_or(false) {
                        self.emit_gate(Gate::Not { t: t[i] })?;
                    }
                }
                Ok(())
            }
            Expr::Ident(_) | Expr::Field(_, _) => {
                let sig = simple_signal(e, env)
                    .ok_or_else(|| format!("rev_emit: unknown variable in {e:?}"))?;
                for i in 0..t.len() {
                    self.cnot_bit(sig.bit(i), Bit::W(t[i]))?;
                }
                Ok(())
            }
            Expr::Unary(UnOp::Not, x) => {
                self.lower_expr(&x.v, env, t)?;
                self.not_block(t)?;
                Ok(())
            }
            Expr::Unary(UnOp::Neg, x) => {
                self.lower_expr(&x.v, env, t)?;
                self.not_block(t)?;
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
            Expr::Bin(BinOp::Mul, _, _) | Expr::Bin(BinOp::Div, _, _) => {
                if t.len() != BITS {
                    return Err(
                        "rev_emit: Mul/Div gate lowering requires a 64-bit target"
                            .into(),
                    );
                }
                let mark = self.gates.len();
                let r = self.raw_value64(e, env)?;
                let end = self.gates.len();
                if r.len() != BITS {
                    return Err(
                        "rev_emit: Mul/Div gate lowering produced a non-64-bit value"
                            .into(),
                    );
                }
                for i in 0..BITS {
                    self.cnot_bit(Bit::W(r[i]), Bit::W(t[i]))?;
                }
                self.uncompute_range(mark, end);
                Ok(())
            }
            Expr::Call(name, args, _) => {
                let a: Vec<&Expr> = args.iter().map(|x| &x.v).collect();
                match name.as_str() {
                    "bitxor" if a.len() == 2 => {
                        let w = t.len();
                        self.lower_expr(a[0], env, t)?;
                        let m = self.materialize(a[1], env)?;
                        for i in 0..w {
                            self.cnot_bit(m.sig.bit(i), Bit::W(t[i]))?;
                        }
                        self.cleanup(&m);
                        Ok(())
                    }
                    "bitand" if a.len() == 2 => {
                        let w = t.len();
                        let x = self.materialize(a[0], env)?;
                        let y = self.materialize(a[1], env)?;
                        for i in 0..w {
                            self.toffoli_bit(x.sig.bit(i), y.sig.bit(i), Bit::W(t[i]))?;
                        }
                        self.cleanup(&y);
                        self.cleanup(&x);
                        Ok(())
                    }
                    "bitor" if a.len() == 2 => {
                        let w = t.len();
                        let x = self.materialize(a[0], env)?;
                        let y = self.materialize(a[1], env)?;
                        for i in 0..w {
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
                        let w = t.len();
                        let rot = name == "rotl" || name == "ror";
                        let n = if rot {
                            raw.rem_euclid(w as i64) as usize
                        } else {
                            if raw < 0 {
                                return Err(format!("rev_emit: `{name}` shift is negative"));
                            }
                            raw as usize
                        };
                        let m = self.materialize(a[0], env)?;
                        for i in 0..w {
                            let src = match name.as_str() {
                                "shl" => {
                                    if n < w && i >= n {
                                        Some(i - n)
                                    } else {
                                        None
                                    }
                                }
                                "shr" => {
                                    if n < w && i + n < w {
                                        Some(i + n)
                                    } else {
                                        None
                                    }
                                }
                                "rotl" => Some((i + w - n) % w),
                                "ror" => Some((i + n) % w),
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

    /// Compute a boolean expression into a fresh wire and return it with
    /// the gate range that computed it. The caller uncomputes the range
    /// after the value has been used, so predicate ancillas do not leak
    /// into the netlist's semantic state.
    fn materialize_bool(
        &mut self,
        e: &Expr,
        env: &Env,
    ) -> Result<(Bit, Option<(usize, usize)>), String> {
        check_bool(e)?;
        let mark = self.gates.len();
        let w = self.fresh();
        self.lower_bool_into(e, env, w)?;
        Ok((Bit::W(w), Some((mark, self.gates.len()))))
    }

    /// `w` starts at 0 and ends holding the predicate. Everything is
    /// reversible: comparisons build a difference block, reduce it, and
    /// leave the ancillas for the caller's Bennett cleanup.
    fn lower_bool_into(&mut self, e: &Expr, env: &Env, w: usize) -> Result<(), String> {
        match e {
            Expr::Bool(true) => self.emit_gate(Gate::Not { t: w }),
            Expr::Bool(false) => Ok(()),
            Expr::Unary(UnOp::Not, x) => {
                self.lower_bool_into(&x.v, env, w)?;
                self.emit_gate(Gate::Not { t: w })
            }
            Expr::Bin(BinOp::And, a, b) => {
                let x = self.fresh();
                let y = self.fresh();
                self.lower_bool_into(&a.v, env, x)?;
                self.lower_bool_into(&b.v, env, y)?;
                self.toffoli_bit(Bit::W(x), Bit::W(y), Bit::W(w))
            }
            Expr::Bin(BinOp::Or, a, b) => {
                let x = self.fresh();
                let y = self.fresh();
                self.lower_bool_into(&a.v, env, x)?;
                self.lower_bool_into(&b.v, env, y)?;
                self.cnot_bit(Bit::W(x), Bit::W(w))?;
                self.cnot_bit(Bit::W(y), Bit::W(w))?;
                self.toffoli_bit(Bit::W(x), Bit::W(y), Bit::W(w))
            }
            Expr::Bin(op, a, b)
                if matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge
                ) =>
            {
                let x = self.materialize(&a.v, env)?;
                let y = self.materialize(&b.v, env)?;
                self.cmp_into(op, &x.sig, &y.sig, w)
            }
            _ => Err(format!(
                "rev_emit: unsupported `fi` predicate expression: {e:?}"
            )),
        }
    }

    fn cmp_into(&mut self, op: &BinOp, x: &Sig, y: &Sig, w: usize) -> Result<(), String> {
        let width = sig_len(x, y);
        if let (Sig::C(a), Sig::C(b)) = (x, y) {
            let a = const_signed(*a, width);
            let b = const_signed(*b, width);
            let held = match op {
                BinOp::Eq => a == b,
                BinOp::Ne => a != b,
                BinOp::Lt => a < b,
                BinOp::Gt => a > b,
                BinOp::Le => a <= b,
                BinOp::Ge => a >= b,
                _ => unreachable!(),
            };
            if held {
                self.emit_gate(Gate::Not { t: w })?;
            }
            return Ok(());
        }
        match op {
            BinOp::Eq | BinOp::Ne => {
                let d = self.diff_block(x, y)?;
                self.or_reduce_into(&d, w)?;
                if *op == BinOp::Eq {
                    self.emit_gate(Gate::Not { t: w })?;
                }
                Ok(())
            }
            BinOp::Lt => self.lt_bits(x, y, w),
            BinOp::Gt => self.lt_bits(y, x, w),
            BinOp::Le => {
                self.lt_bits(y, x, w)?;
                self.emit_gate(Gate::Not { t: w })?;
                Ok(())
            }
            BinOp::Ge => {
                self.lt_bits(x, y, w)?;
                self.emit_gate(Gate::Not { t: w })?;
                Ok(())
            }
            _ => unreachable!(),
        }
    }

    /// `d = x - y` as a fresh block. The caller leaves it for the
    /// predicate's Bennett cleanup.
    fn diff_block(&mut self, x: &Sig, y: &Sig) -> Result<Vec<usize>, String> {
        let width = sig_len(x, y);
        let d = self.block_n(width);
        for i in 0..width {
            self.cnot_bit(x.bit(i), Bit::W(d[i]))?;
        }
        self.sub_sig_into(&d, y)?;
        Ok(d)
    }

    fn or_reduce_into(&mut self, bits: &[usize], w: usize) -> Result<(), String> {
        for &b in bits {
            let nw = self.fresh();
            self.gates.push(Gate::Not { t: nw });
            self.cnot_bit(Bit::W(w), Bit::W(nw))?;
            self.toffoli_bit(Bit::W(nw), Bit::W(b), Bit::W(w))?;
        }
        Ok(())
    }

    /// Signed `x < y` into `w`, without relying on the sign of `x - y`
    /// alone (that is wrong on overflow). If the signs differ, the
    /// negative operand is smaller; if they agree, the difference's sign
    /// is exact.
    fn lt_bits(&mut self, x: &Sig, y: &Sig, w: usize) -> Result<(), String> {
        let width = sig_len(x, y);
        if let (Sig::C(a), Sig::C(b)) = (x, y) {
            if const_signed(*a, width) < const_signed(*b, width) {
                self.emit_gate(Gate::Not { t: w })?;
            }
            return Ok(());
        }
        let d = self.diff_block(x, y)?;
        let xs = x.bit(width - 1);
        let ys = y.bit(width - 1);
        let ds = Bit::W(d[width - 1]);
        let diff = self.fresh();
        self.cnot_bit(xs, Bit::W(diff))?;
        self.cnot_bit(ys, Bit::W(diff))?;
        // xs & !ys
        let nys = self.fresh();
        self.emit_gate(Gate::Not { t: nys })?;
        self.cnot_bit(ys, Bit::W(nys))?;
        self.toffoli_bit(xs, Bit::W(nys), Bit::W(w))?;
        // !(xs ^ ys) & ds
        let same = self.fresh();
        self.emit_gate(Gate::Not { t: same })?;
        self.cnot_bit(Bit::W(diff), Bit::W(same))?;
        let term = self.fresh();
        self.toffoli_bit(Bit::W(same), ds, Bit::W(term))?;
        self.cnot_bit(Bit::W(term), Bit::W(w))?;
        Ok(())
    }

    /// Complement a control bit into scratch. `clear_complement` undoes it.
    fn complement(&mut self, b: Bit) -> Result<Bit, String> {
        Ok(match b {
            Bit::C(x) => Bit::C(!x),
            Bit::W(w) => {
                let nw = self.fresh();
                self.emit_gate(Gate::Not { t: nw })?;
                self.cnot_bit(Bit::W(w), Bit::W(nw))?;
                Bit::W(nw)
            }
        })
    }

    /// Reverse `complement(orig) == not_bit`, leaving no scratch.
    fn clear_complement(&mut self, orig: Bit, not_bit: Bit) -> Result<(), String> {
        if let (Bit::W(w), Bit::W(nw)) = (orig, not_bit) {
            self.cnot_bit(Bit::W(w), Bit::W(nw))?;
            self.emit_gate(Gate::Not { t: nw })?;
        }
        Ok(())
    }

    /// `fi` lowering. When the predicate reads only values the branches do
    /// not write, both branches are applied to the live state *controlled*
    /// by the test bit: exactly one branch runs, no state copies are made,
    /// and every branch-internal ancilla is born and uncomputed inside its
    /// own controlled block, so the conditional adds no garbage. Otherwise
    /// (a predicate that watches a variable a branch mutates) we fall back
    /// to the copy-and-select lowering, which is always correct but leaves
    /// the unselected copies on scratch.
    fn lower_rev_if(
        &mut self,
        test: &Expr,
        then: &[coyote::ast::Sp<Stmt>],
        els: &[coyote::ast::Sp<Stmt>],
        env: &Env,
        fns: &HashMap<String, HFn>,
    ) -> Result<(), String> {
        let (test_bit, test_clean) = self.materialize_bool(test, env)?;

        let state_names: HashSet<String> = env
            .iter()
            .filter(|(_, v)| v.mutable)
            .map(|(n, _)| n.clone())
            .collect();
        let mut writes = HashSet::new();
        collect_writes(then, &mut writes);
        collect_writes(els, &mut writes);

        let mut safe = true;
        for w in &writes {
            if mentions(test, w) {
                safe = false;
                break;
            }
        }
        if safe
            && !(branch_is_clean(then, &state_names, &writes)
                && branch_is_clean(els, &state_names, &writes))
        {
            safe = false;
        }

        if self.force_merge {
            return self.lower_rev_if_guarded(test_bit, test_clean, then, els, env, fns);
        }
        if !safe {
            return self.lower_rev_if_merge(test_bit, test_clean, then, els, env, fns);
        }

        // Clean path: run the branch in place, capture its gates, then
        // re-emit them under the test control. The capture is discarded
        // un-emitted, so only the controlled copies reach the netlist.
        let state_wires: HashSet<usize> = env
            .iter()
            .filter(|(_, v)| v.mutable)
            .flat_map(|(_, v)| v.block.iter().copied())
            .collect();
        let was_recording = self.record_lets;
        self.record_lets = true;

        let not_test = self.complement(test_bit)?;

        let then_mark = self.gates.len();
        let then_trace = self.trace.len();
        let test_guard = match test_bit {
            Bit::W(w) => {
                self.guard_stack.push(w);
                true
            }
            Bit::C(_) => false,
        };
        let let_base = self.let_stack.len();
        let mut tenv = env.clone();
        for s in then {
            self.lower_stmt(&s.v, &mut tenv, fns)?;
            self.record_trace(&tenv);
        }
        self.uncompute_lets(let_base, &state_wires);
        if test_guard {
            self.guard_stack.pop();
        }
        let then_gates: Vec<Gate> = self.gates[then_mark..].to_vec();
        let then_pending: Vec<TraceStep> = self.trace[then_trace..].to_vec();
        self.gates.truncate(then_mark);
        self.trace.truncate(then_trace);
        self.replay_controlled(&then_gates, test_bit, then_mark, then_pending)?;

        let else_mark = self.gates.len();
        let else_trace = self.trace.len();
        let not_guard = match not_test {
            Bit::W(w) => {
                self.guard_stack.push(w);
                true
            }
            Bit::C(_) => false,
        };
        let let_base = self.let_stack.len();
        let mut eenv = env.clone();
        for s in els {
            self.lower_stmt(&s.v, &mut eenv, fns)?;
            self.record_trace(&eenv);
        }
        self.uncompute_lets(let_base, &state_wires);
        if not_guard {
            self.guard_stack.pop();
        }
        let else_gates: Vec<Gate> = self.gates[else_mark..].to_vec();
        let else_pending: Vec<TraceStep> = self.trace[else_trace..].to_vec();
        self.gates.truncate(else_mark);
        self.trace.truncate(else_trace);
        self.replay_controlled(&else_gates, not_test, else_mark, else_pending)?;

        self.record_lets = was_recording;
        self.clear_complement(test_bit, not_test)?;
        if let Some((s, e)) = test_clean {
            self.uncompute_range(s, e);
        }
        Ok(())
    }

    /// Direct active-guard `fi` lowering for oversized netlists. The test
    /// was materialized under the enclosing guard, so `test_bit` already
    /// equals the reference then-guard (`parent & test`). Its complement
    /// under the same guard equals the else-guard (`parent & !test`). Each
    /// branch runs in place with a single active guard wire, so nested
    /// conditionals grow linearly instead of replaying controlled gates
    /// exponentially. Branch traces are recorded with the guard wire so
    /// the proof tool can check each branch arm under its guard.
    fn lower_rev_if_guarded(
        &mut self,
        test_bit: Bit,
        test_clean: Option<(usize, usize)>,
        then: &[coyote::ast::Sp<Stmt>],
        els: &[coyote::ast::Sp<Stmt>],
        env: &Env,
        fns: &HashMap<String, HFn>,
    ) -> Result<(), String> {
        let parent_guard = self.active_guard;
        let Bit::W(tw) = test_bit else {
            return Err("rev_emit: guarded fi test is not a wire".into());
        };
        let not_test = self.complement(test_bit)?;
        let Bit::W(nw) = not_test else {
            return Err("rev_emit: guarded fi complement is not a wire".into());
        };

        let state_wires: HashSet<usize> = env
            .iter()
            .filter(|(_, v)| v.mutable)
            .flat_map(|(_, v)| v.block.iter().copied())
            .collect();
        let was_recording = self.record_lets;
        self.record_lets = true;

        self.active_guard = Some(tw);
        self.guard_stack.push(tw);
        let let_base = self.let_stack.len();
        let mut tenv = env.clone();
        for s in then {
            let st = &s.v;
            if matches!(st, Stmt::Return(_)) {
                return Err("rev_emit: mid-body return inside fi is not supported".into());
            }
            self.lower_stmt(st, &mut tenv, fns)?;
            self.record_trace(&tenv);
        }
        self.uncompute_lets(let_base, &state_wires);
        self.guard_stack.pop();

        self.active_guard = Some(nw);
        self.guard_stack.push(nw);
        let let_base = self.let_stack.len();
        let mut eenv = env.clone();
        for s in els {
            let st = &s.v;
            if matches!(st, Stmt::Return(_)) {
                return Err("rev_emit: mid-body return inside fi is not supported".into());
            }
            self.lower_stmt(st, &mut eenv, fns)?;
            self.record_trace(&eenv);
        }
        self.uncompute_lets(let_base, &state_wires);
        self.guard_stack.pop();

        self.active_guard = parent_guard;
        self.record_lets = was_recording;
        self.clear_complement(test_bit, not_test)?;
        if let Some((s, e)) = test_clean {
            self.uncompute_range(s, e);
        }
        Ok(())
    }

    /// Fallback `fi` lowering for predicates that read a variable a branch
    /// mutates: run each branch on a private copy of the state, select one
    /// copy with the test bit, then uncompute the copies. Always correct;
    /// the unselected copies are residual garbage.
    fn lower_rev_if_merge(
        &mut self,
        test_bit: Bit,
        test_clean: Option<(usize, usize)>,
        then: &[coyote::ast::Sp<Stmt>],
        els: &[coyote::ast::Sp<Stmt>],
        env: &Env,
        fns: &HashMap<String, HFn>,
    ) -> Result<(), String> {
        let mut state: Vec<(String, Vec<usize>)> = env
            .iter()
            .filter(|(_, v)| v.mutable)
            .map(|(n, v)| (n.clone(), v.block.clone()))
            .collect();
        state.sort_by(|a, b| a.0.cmp(&b.0));

        // copies: A and B both start as the incoming state
        let snap = self.gates.len();
        let mut then_blocks = Vec::with_capacity(state.len());
        let mut else_blocks = Vec::with_capacity(state.len());
        for (_, orig) in &state {
            let a = self.block();
            let b = self.block();
            for i in 0..orig.len() {
                self.cnot_bit(Bit::W(orig[i]), Bit::W(a[i]))?;
                self.cnot_bit(Bit::W(orig[i]), Bit::W(b[i]))?;
            }
            then_blocks.push(a);
            else_blocks.push(b);
        }

        // Branch scratch is uncomputed wholesale below; inner lets must
        // not be queued for the function-level let cleanup.
        let was_recording = self.record_lets;
        self.record_lets = false;
        let mut tenv = env.clone();
        for ((name, _), a) in state.iter().zip(&then_blocks) {
            if let Some(v) = tenv.get_mut(name) {
                v.block = a.clone();
            }
        }
        for s in then {
            self.lower_stmt(&s.v, &mut tenv, fns)?;
        }

        let mut eenv = env.clone();
        for ((name, _), b) in state.iter().zip(&else_blocks) {
            if let Some(v) = eenv.get_mut(name) {
                v.block = b.clone();
            }
        }
        for s in els {
            self.lower_stmt(&s.v, &mut eenv, fns)?;
        }
        self.record_lets = was_recording;

        let branches_end = self.gates.len();

        // !test, used to select the else copy. `test` itself is kept until
        // both selections are done, then its whole Bennett range is
        // reversed.
        let not_test = self.complement(test_bit)?;

        for (idx, (_, orig)) in state.iter().enumerate() {
            for j in 0..orig.len() {
                // orig ^= test & (then ^ orig)
                let tmp = self.fresh();
                self.cnot_bit(Bit::W(orig[j]), Bit::W(tmp))?;
                self.cnot_bit(Bit::W(then_blocks[idx][j]), Bit::W(tmp))?;
                self.toffoli_bit(test_bit, Bit::W(tmp), Bit::W(orig[j]))?;
                self.cnot_bit(Bit::W(then_blocks[idx][j]), Bit::W(tmp))?;
                self.cnot_bit(Bit::W(orig[j]), Bit::W(tmp))?;

                // orig ^= !test & (else ^ orig); if test held, this is a
                // no-op and the stale `orig` in tmp is irrelevant.
                let tmp2 = self.fresh();
                self.cnot_bit(Bit::W(orig[j]), Bit::W(tmp2))?;
                self.cnot_bit(Bit::W(else_blocks[idx][j]), Bit::W(tmp2))?;
                self.toffoli_bit(not_test, Bit::W(tmp2), Bit::W(orig[j]))?;
                self.cnot_bit(Bit::W(else_blocks[idx][j]), Bit::W(tmp2))?;
                self.cnot_bit(Bit::W(orig[j]), Bit::W(tmp2))?;
            }
        }

        self.clear_complement(test_bit, not_test)?;

        // Erase the branch scratch and copies, then the test ancillas.
        self.uncompute_range(snap, branches_end);
        if let Some((s, e)) = test_clean {
            self.uncompute_range(s, e);
        }
        Ok(())
    }

    /// `x = g(x, ctx)` / `x = uncall g(x, ctx)` — inline the callee's
    /// gate list. The callee's scalar state thread aliases the target
    /// wire block, so the call mutates `x` in place. `uncall` inlines
    /// the compiler-derived inverse function `g_inv` forward, which is
    /// exactly the source-level inverse revcheck already proves.
    fn lower_compose(
        &mut self,
        name: &str,
        expr: &Expr,
        env: &Env,
        fns: &HashMap<String, HFn>,
    ) -> Result<(), String> {
        let (callee, args, inverse) = match expr {
            Expr::Call(g, args, named) if named.is_empty() => (g.as_str(), args, false),
            Expr::Uncall(g, args) => (g.as_str(), args, true),
            _ => {
                return Err(format!(
                    "rev_emit: `{name} = ...` is only reversible composition (forward call or `uncall`)"
                ))
            }
        };
        let fn_name = if inverse {
            format!("{callee}_inv")
        } else {
            callee.to_string()
        };
        let g = fns.get(&fn_name).ok_or_else(|| {
            format!(
                "rev_emit: `{fn_name}` is not an available rev host fn — composition needs a reversible callee"
            )
        })?;
        if g.args.is_empty() || !g.args[0].1.v.is_int_scalar() {
            return Err(format!(
                "rev_emit: composition needs a scalar integer state callee — `{callee}` is not"
            ));
        }
        if args.len() != g.args.len() {
            return Err(format!(
                "rev_emit: `{fn_name}` expects {} args, found {}",
                g.args.len(),
                args.len()
            ));
        }
        match &args[0].v {
            Expr::Ident(n) if n == name => {}
            other => {
                return Err(format!(
                "rev_emit: first argument to `{callee}` must be `{name}` itself, found {other:?}"
            ))
            }
        }
        if self.inline_stack.iter().any(|n| n == &fn_name) {
            return Err(format!(
                "rev_emit: recursive composition through `{fn_name}` is not supported"
            ));
        }
        let state_block = env
            .get(name)
            .ok_or_else(|| format!("rev_emit: composition target `{name}` is unbound"))?
            .block
            .clone();
        let mut ctx = Vec::with_capacity(args.len() - 1);
        for a in &args[1..] {
            let sig = simple_signal(&a.v, env).ok_or_else(|| {
                format!(
                    "rev_emit: composition context arg must be a simple value (ident/const/field): {:?}",
                    a.v
                )
            })?;
            ctx.push(sig);
        }
        self.inline_stack.push(fn_name);
        let r = self.inline_callee(g, &state_block, &ctx, fns);
        self.inline_stack.pop();
        r
    }

    fn inline_callee(
        &mut self,
        g: &HFn,
        state_block: &[usize],
        ctx: &[Sig],
        fns: &HashMap<String, HFn>,
    ) -> Result<(), String> {
        let state_arg = g.args[0].0.v.clone();
        let state_bits = g.args[0].1.v.int_bits().unwrap();
        if state_block.len() != state_bits {
            return Err(format!(
                "rev_emit: composed callee `{}` state width mismatch ({} vs {})",
                g.name,
                state_block.len(),
                state_bits
            ));
        }
        match &g.ret {
            Some(r) if r.v.int_bits().is_some() => {}
            _ => {
                return Err(format!(
                    "rev_emit: composed callee `{}` must return an integer scalar",
                    g.name
                ))
            }
        }
        let mut env: Env = HashMap::new();
        env.insert(
            state_arg.clone(),
            Var {
                block: state_block.to_vec(),
                mutable: false,
            },
        );
        let mut const_blocks: Vec<Vec<usize>> = Vec::new();
        for ((an, aty), sig) in g.args.iter().skip(1).zip(ctx.iter()) {
            let Some(bits) = aty.v.int_bits() else {
                return Err(format!(
                    "rev_emit: composed callee context arg `{}` must be an integer scalar",
                    an.v
                ));
            };
            match sig {
                Sig::W(b) => {
                    if b.len() != bits {
                        return Err(format!(
                            "rev_emit: composed callee context arg `{}` width mismatch ({} vs {})",
                            an.v,
                            b.len(),
                            bits
                        ));
                    }
                    env.insert(
                        an.v.clone(),
                        Var {
                            block: b.clone(),
                            mutable: false,
                        },
                    );
                }
                Sig::C(c) => {
                    let b = self.block_n(bits);
                    for i in 0..bits {
                        if c.checked_shr(i as u32).map(|v| v & 1 == 1).unwrap_or(false) {
                            self.emit_gate(Gate::Not { t: b[i] })?;
                        }
                    }
                    const_blocks.push(b.clone());
                    env.insert(
                        an.v.clone(),
                        Var {
                            block: b,
                            mutable: false,
                        },
                    );
                }
            }
        }

        let let_base = self.let_stack.len();
        for s in &g.body {
            // scalar state seed `var v = st` becomes an alias: the
            // callee updates the caller's thread in place.
            if let Stmt::Let {
                name,
                mutable: true,
                expr,
                ..
            } = &s.v
            {
                if matches!(&expr.v, Expr::Ident(n) if *n == state_arg) {
                    env.insert(
                        name.v.clone(),
                        Var {
                            block: state_block.to_vec(),
                            mutable: true,
                        },
                    );
                    self.record_trace(&env);
                    continue;
                }
            }
            self.lower_stmt(&s.v, &mut env, fns)?;
            self.record_trace(&env);
        }
        // the callee's pure lets are local scratch: uncompute them now,
        // before the constant context seeds are cleared (the uncompute
        // reads those seeds).
        let observable: HashSet<usize> = state_block.iter().copied().collect();
        self.uncompute_lets(let_base, &observable);
        // constant context seeds were read-only and are still intact;
        // clearing them restores the ancilla budget.
        for b in &const_blocks {
            self.not_block(b)?;
        }
        Ok(())
    }

    // ---- raw reversible 64-bit arithmetic circuits ----
    // These routines only read their inputs and write fresh ancestors.
    // Callers copy the result into the target and immediately reverse the
    // whole compute range (Bennett copy/uncompute), so every scratch wire
    // returns to zero and the emitted segment is an involution that both
    // computes and uncomputes cleanly. Mul wraps modulo 2^64; Div is signed
    // truncating division for nonzero denominators (and INT64_MIN / -1 is
    // outside the declared domain, matching the Coyote VM trap case).

    /// Evaluate a 64-bit arithmetic expression into fresh wires without
    /// uncomputing intermediates. Inputs are only read. The caller copies
    /// the returned value into its target and reverses the entire range, so
    /// all intermediates return to zero with a single Bennett uncompute.
    fn raw_value64(&mut self, e: &Expr, env: &Env) -> Result<Vec<usize>, String> {
        match e {
            Expr::Int(c) => self.raw_const64(*c),
            Expr::Ident(_) | Expr::Field(_, _) => {
                let seg = simple_signal(e, env)
                    .ok_or_else(|| format!("rev_emit: unknown variable in {e:?}"))?;
                match seg {
                    Sig::W(w) if w.len() == BITS => Ok(w),
                    Sig::W(w) => Err(format!(
                        "rev_emit: Mul/Div raw evaluation requires 64-bit operand (got {})",
                        w.len()
                    )),
                    Sig::C(c) => self.raw_const64(c as u64 as i64),
                }
            }
            Expr::Unary(UnOp::Neg, x) => {
                let v = self.raw_value64(&x.v, env)?;
                let z = self.raw_const64(0)?;
                self.raw_sub_regs64(&z, &v)
            }
            Expr::Unary(UnOp::Not, x) => {
                let v = self.raw_value64(&x.v, env)?;
                let r = self.raw_copy64(&v)?;
                for i in 0..BITS {
                    self.emit_gate(Gate::Not { t: r[i] })?;
                }
                Ok(r)
            }
            Expr::Bin(BinOp::Add, a, b) => {
                let x = self.raw_value64(&a.v, env)?;
                let y = self.raw_value64(&b.v, env)?;
                self.raw_add_regs64(&x, &y)
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                let x = self.raw_value64(&a.v, env)?;
                let y = self.raw_value64(&b.v, env)?;
                self.raw_sub_regs64(&x, &y)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let x = self.raw_value64(&a.v, env)?;
                let y = self.raw_value64(&b.v, env)?;
                self.raw_mul64(&x, &y)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let x = self.raw_value64(&a.v, env)?;
                let y = self.raw_value64(&b.v, env)?;
                self.raw_sdiv64(&x, &y)
            }
            _ => {
                let m = self.materialize(e, env)?;
                match m.sig {
                    Sig::W(w) if w.len() == BITS => Ok(w),
                    Sig::W(w) => Err(format!(
                        "rev_emit: Mul/Div raw evaluation requires 64-bit operand (got {})",
                        w.len()
                    )),
                    Sig::C(c) => self.raw_const64(c as u64 as i64),
                }
            }
        }
    }

    fn raw_const64(&mut self, c: i64) -> Result<Vec<usize>, String> {
        let r = self.block_n(BITS);
        let u = c as u64;
        for b in 0..BITS {
            if ((u >> b) & 1) != 0 {
                self.emit_gate(Gate::Not { t: r[b] })?;
            }
        }
        Ok(r)
    }

    fn raw_copy64(&mut self, a: &[usize]) -> Result<Vec<usize>, String> {
        let r = self.block_n(a.len());
        for b in 0..a.len() {
            self.cnot_bit(Bit::W(a[b]), Bit::W(r[b]))?;
        }
        Ok(r)
    }

    fn raw_add_into64(
        &mut self,
        y: &mut [usize],
        b: &[Option<usize>],
        cin: Option<usize>,
    ) -> Result<(), String> {
        let len = y.len();
        let mut prev = cin;
        for i in 0..len {
            let cn = self.fresh();
            if let Some(bi) = b[i] {
                self.toffoli_bit(Bit::W(y[i]), Bit::W(bi), Bit::W(cn))?;
            }
            if let Some(ci) = prev {
                self.toffoli_bit(Bit::W(y[i]), Bit::W(ci), Bit::W(cn))?;
                if let Some(bi) = b[i] {
                    self.toffoli_bit(Bit::W(bi), Bit::W(ci), Bit::W(cn))?;
                }
            }
            if let Some(bi) = b[i] {
                self.cnot_bit(Bit::W(bi), Bit::W(y[i]))?;
            }
            if let Some(ci) = prev {
                self.cnot_bit(Bit::W(ci), Bit::W(y[i]))?;
            }
            prev = Some(cn);
        }
        Ok(())
    }

    fn raw_sub_into64(&mut self, y: &mut [usize], b: &[usize]) -> Result<(), String> {
        let len = y.len();
        let mut e: Vec<Option<usize>> = Vec::with_capacity(len);
        for i in 0..len {
            let ew = self.fresh();
            self.cnot_bit(Bit::W(b[i]), Bit::W(ew))?;
            self.emit_gate(Gate::Not { t: ew })?;
            e.push(Some(ew));
        }
        let one = self.fresh();
        self.emit_gate(Gate::Not { t: one })?;
        self.raw_add_into64(y, &e, Some(one))
    }

    fn raw_add_regs64(&mut self, a: &[usize], b: &[usize]) -> Result<Vec<usize>, String> {
        let mut out = self.raw_copy64(a)?;
        let ob: Vec<Option<usize>> = b.iter().map(|&w| Some(w)).collect();
        self.raw_add_into64(&mut out, &ob, None)?;
        Ok(out)
    }

    fn raw_sub_regs64(&mut self, a: &[usize], b: &[usize]) -> Result<Vec<usize>, String> {
        let mut out = self.raw_copy64(a)?;
        self.raw_sub_into64(&mut out, b)?;
        Ok(out)
    }

    fn raw_abs_copy64(&mut self, x: &[usize]) -> Result<Vec<usize>, String> {
        let mut out = self.raw_copy64(x)?;
        let sign = x[BITS - 1];
        for i in 0..BITS {
            self.cnot_bit(Bit::W(sign), Bit::W(out[i]))?;
        }
        let zeros: Vec<Option<usize>> = vec![None; BITS];
        self.raw_add_into64(&mut out, &zeros, Some(sign))?;
        Ok(out)
    }

    fn raw_mul64(&mut self, a: &[usize], b: &[usize]) -> Result<Vec<usize>, String> {
        let mut p = self.block_n(BITS);
        for j in 0..BITS {
            let mut m: Vec<Option<usize>> = vec![None; BITS];
            for i in j..BITS {
                let mw = self.fresh();
                self.toffoli_bit(Bit::W(a[i - j]), Bit::W(b[j]), Bit::W(mw))?;
                m[i] = Some(mw);
            }
            self.raw_add_into64(&mut p, &m, None)?;
        }
        Ok(p)
    }

    fn raw_ge_inner64(&mut self, r: &[usize], d: &[usize]) -> Result<usize, String> {
        let w = d.len();
        let mut eq = self.fresh();
        self.emit_gate(Gate::Not { t: eq })?;
        let mut lt = self.fresh();
        for b in (0..=w).rev() {
            let rb = r[b];
            let db = if b < w { Some(d[b]) } else { None };
            if let Some(dw) = db {
                let nr = self.fresh();
                self.cnot_bit(Bit::W(rb), Bit::W(nr))?;
                self.emit_gate(Gate::Not { t: nr })?;
                let term = self.fresh();
                self.toffoli_bit(Bit::W(nr), Bit::W(dw), Bit::W(term))?;
                self.toffoli_bit(Bit::W(eq), Bit::W(term), Bit::W(lt))?;
            }
            let eqb = self.fresh();
            self.cnot_bit(Bit::W(rb), Bit::W(eqb))?;
            if let Some(dw) = db {
                self.cnot_bit(Bit::W(dw), Bit::W(eqb))?;
            }
            self.emit_gate(Gate::Not { t: eqb })?;
            let neq = self.fresh();
            self.toffoli_bit(Bit::W(eq), Bit::W(eqb), Bit::W(neq))?;
            eq = neq;
        }
        let ge = self.fresh();
        self.cnot_bit(Bit::W(lt), Bit::W(ge))?;
        self.emit_gate(Gate::Not { t: ge })?;
        Ok(ge)
    }

    fn raw_udiv64(
        &mut self,
        a: &[usize],
        d: &[usize],
    ) -> Result<(Vec<usize>, Vec<usize>), String> {
        let mut r = self.block_n(BITS + 1);
        let mut q = self.block_n(BITS);
        for i in (0..BITS).rev() {
            for j in (0..BITS).rev() {
                let (lo, hi) = (r[j], r[j + 1]);
                self.cnot_bit(Bit::W(lo), Bit::W(hi))?;
                self.cnot_bit(Bit::W(hi), Bit::W(lo))?;
                self.cnot_bit(Bit::W(lo), Bit::W(hi))?;
            }
            self.cnot_bit(Bit::W(a[i]), Bit::W(r[0]))?;
            let ge = self.raw_ge_inner64(&r, d)?;
            let one = self.fresh();
            self.emit_gate(Gate::Not { t: one })?;
            let mut eb: Vec<Option<usize>> = Vec::with_capacity(BITS + 1);
            for k in 0..BITS {
                let t = self.fresh();
                self.toffoli_bit(Bit::W(ge), Bit::W(d[k]), Bit::W(t))?;
                self.emit_gate(Gate::Not { t })?;
                eb.push(Some(t));
            }
            eb.push(Some(one));
            self.raw_add_into64(&mut r, &eb, Some(one))?;
            self.cnot_bit(Bit::W(ge), Bit::W(q[i]))?;
        }
        Ok((q, r))
    }

    fn raw_sdiv64(&mut self, num: &[usize], den: &[usize]) -> Result<Vec<usize>, String> {
        let na = self.raw_abs_copy64(num)?;
        let da = self.raw_abs_copy64(den)?;
        let (uq, _ur) = self.raw_udiv64(&na, &da)?;
        let qs = self.fresh();
        self.cnot_bit(Bit::W(num[BITS - 1]), Bit::W(qs))?;
        self.cnot_bit(Bit::W(den[BITS - 1]), Bit::W(qs))?;
        let mut q = self.raw_copy64(&uq)?;
        for i in 0..BITS {
            self.cnot_bit(Bit::W(qs), Bit::W(q[i]))?;
        }
        let zeros: Vec<Option<usize>> = vec![None; BITS];
        self.raw_add_into64(&mut q, &zeros, Some(qs))?;
        Ok(q)
    }

    /// `a += b` modulo 2^64, garbage-free. Carry ancillas are computed,
    /// used for the sums, then uncomputed in a descending pass that
    /// reconstructs each original `a` bit from the sum, `b`, and the
    /// (still-live) lower carry. Every ancilla returns to 0, so the
    /// adder adds no Landauer garbage. `a` and `b` must not alias; `b`
    /// is preserved.
    fn add_sig_into(&mut self, a: &[usize], b: &Sig) -> Result<(), String> {
        let width = a.len();
        // Phase 1 — carry chain c[i+1] = majority(a[i], b[i], c[i]).
        // c[0] is the constant carry-in 0; c[1..=width] are fresh.
        let mut c: Vec<Bit> = Vec::with_capacity(width + 1);
        c.push(Bit::C(false));
        for i in 0..width {
            let ai = Bit::W(a[i]);
            let bi = b.bit(i);
            let ci = c[i];
            let carry = self.fresh();
            self.toffoli_bit(ai, bi, Bit::W(carry))?;
            self.toffoli_bit(ai, ci, Bit::W(carry))?;
            self.toffoli_bit(bi, ci, Bit::W(carry))?;
            c.push(Bit::W(carry));
        }
        // Phase 2 — fold the carry into a: a[i] = orig_a ^ b ^ c.
        for i in 0..width {
            self.cnot_bit(b.bit(i), Bit::W(a[i]))?;
            self.cnot_bit(c[i], Bit::W(a[i]))?;
        }
        // Phase 3 — uncompute the carries in descending order. At step i
        // the lower carry c[i] is still live, so orig_a[i] and hence
        // c[i+1] are recoverable from the sum. The temp wires for the
        // reconstruction are themselves uncomputed, so nothing is left.
        for i in (0..width).rev() {
            let ai = Bit::W(a[i]);
            let bi = b.bit(i);
            let ci = c[i];
            let ta = self.fresh();
            self.cnot_bit(ai, Bit::W(ta))?;
            self.cnot_bit(bi, Bit::W(ta))?;
            self.cnot_bit(ci, Bit::W(ta))?;
            let tc = self.fresh();
            self.toffoli_bit(Bit::W(ta), bi, Bit::W(tc))?;
            self.toffoli_bit(Bit::W(ta), ci, Bit::W(tc))?;
            self.toffoli_bit(bi, ci, Bit::W(tc))?;
            // c[i+1] currently equals tc; XORing it away restores zero.
            self.cnot_bit(Bit::W(tc), c[i + 1])?;
            // uncompute tc then ta (reverse order, all gates self-inverse)
            self.toffoli_bit(bi, ci, Bit::W(tc))?;
            self.toffoli_bit(Bit::W(ta), ci, Bit::W(tc))?;
            self.toffoli_bit(Bit::W(ta), bi, Bit::W(tc))?;
            self.cnot_bit(ci, Bit::W(ta))?;
            self.cnot_bit(bi, Bit::W(ta))?;
            self.cnot_bit(ai, Bit::W(ta))?;
        }
        Ok(())
    }

    /// `a -= b` = `a += ~b` then `a += 1` (two's complement). The
    /// complement block is uncomputed; both additions are garbage-free.
    fn sub_sig_into(&mut self, a: &[usize], b: &Sig) -> Result<(), String> {
        let mark = self.gates.len();
        let width = a.len();
        let mut nc = Vec::with_capacity(width);
        for i in 0..width {
            let w = self.fresh();
            self.cnot_bit(b.bit(i), Bit::W(w))?;
            self.emit_gate(Gate::Not { t: w })?;
            nc.push(w);
        }
        let nc_end = self.gates.len();
        self.add_sig_into(a, &Sig::W(nc))?;
        self.add_sig_into(a, &Sig::C(1))?;
        self.uncompute_range(mark, nc_end);
        Ok(())
    }

    fn lower_stmt(
        &mut self,
        s: &Stmt,
        env: &mut Env,
        fns: &HashMap<String, HFn>,
    ) -> Result<(), String> {
        match s {
            Stmt::For { var, lo, hi, body } => {
                let (Expr::Int(a), Expr::Int(b)) = (&lo.v, &hi.v) else {
                    return Err(
                        "rev_emit: `for` needs constant literal bounds (bounded termination is required)"
                            .into(),
                    );
                };
                if *b < *a || *b - *a > coyote::revck::MAX_REV_LOOP_TRIPS {
                    return Err(format!(
                        "rev_emit: `for` trip count outside bounded fragment (max {})",
                        coyote::revck::MAX_REV_LOOP_TRIPS
                    ));
                }
                for k in *a..*b {
                    for bs in body {
                        let sub = subst_for_stmt(bs, &var.v, k);
                        self.lower_stmt(&sub.v, env, fns)?;
                        self.record_trace(env);
                    }
                }
                Ok(())
            }
            Stmt::While { cond, body } => {
                let Some((counter, cmp, bound)) = coyote::revck::loop_condition(cond) else {
                    return Err(
                        "rev_emit: `while` needs a bounded counter condition `i < constant`".into(),
                    );
                };
                let Some(&init) = self.static_ints.get(&counter) else {
                    return Err(format!(
                        "rev_emit: `while` counter `{counter}` has no constant initializer"
                    ));
                };
                let (step, _) = coyote::revck::loop_counter_step(body, &counter)?;
                let (trips, final_v) =
                    coyote::revck::loop_trips(cmp, init as i64, bound, step)?;
                let trip_limit = coyote::revck::MAX_REV_LOOP_TRIPS as usize;
                if trips > trip_limit {
                    return Err(format!(
                        "rev_emit: `while` trip count {trips} exceeds bounded fragment limit ({trip_limit})"
                    ));
                }
                for _ in 0..trips {
                    for bs in body {
                        self.lower_stmt(&bs.v, env, fns)?;
                        self.record_trace(env);
                    }
                }
                self.static_ints.insert(counter, final_v as i128);
                Ok(())
            }
            Stmt::Match { expr, arms } => {
                let Some(fi) = coyote::revck::expand_match_to_revif(expr, arms, 0, 0) else {
                    return Err(
                        "rev_emit: `match` needs literal int/bool arms with a final wildcard".into(),
                    );
                };
                self.lower_stmt(&fi, env, fns)
            }
            Stmt::Let {
                name,
                hty,
                mutable,
                expr,
                ..
            } => {
                let mark = self.gates.len();
                let width = hty
                    .as_ref()
                    .and_then(|t| t.v.int_bits())
                    .or_else(|| expr_width(&expr.v, env))
                    .unwrap_or(BITS);
                let block = self.block_n(width);
                self.lower_expr(&expr.v, env, &block)?;
                match &expr.v {
                    Expr::Int(k) => {
                        self.static_ints.insert(name.v.clone(), *k as i128);
                    }
                    _ => {
                        self.static_ints.remove(&name.v);
                    }
                }
                if !*mutable && self.record_lets {
                    self.let_stack.push(LetRec {
                        block: block.clone(),
                        mark,
                        end: self.gates.len(),
                    });
                }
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
                if *op != AssignOp::Set && mentions(&expr.v, &name.v) {
                    return Err(format!(
                        "rev_emit: `{}` appears in its own update RHS (not reversible)",
                        name.v
                    ));
                }
                let block = var.block.clone();
                match op {
                    AssignOp::Add | AssignOp::Sub => {
                        if let Expr::Int(k) = &expr.v {
                            if let Some(cur) = self.static_ints.get(&name.v).copied() {
                                let delta = if *op == AssignOp::Add { *k as i128 } else { -(*k as i128) };
                                self.static_ints.insert(name.v.clone(), cur.wrapping_add(delta));
                            } else {
                                self.static_ints.remove(&name.v);
                            }
                        } else {
                            self.static_ints.remove(&name.v);
                        }
                        if has_muldiv(&expr.v) && block.len() == BITS {
                            // Compute the nonlinear RHS once into fresh wires,
                            // fold it into the state, then reverse the whole
                            // compute range. This matches the single-Bennett
                            // shear structure and keeps the netlist compact.
                            let mark = self.gates.len();
                            let r = self.raw_value64(&expr.v, env)?;
                            let end = self.gates.len();
                            if r.len() != BITS {
                                return Err(
                                    "rev_emit: Mul/Div RHS did not produce 64 bits".into(),
                                );
                            }
                            let sig = Sig::W(r);
                            if *op == AssignOp::Add {
                                self.add_sig_into(&block, &sig)?;
                            } else {
                                self.sub_sig_into(&block, &sig)?;
                            }
                            self.uncompute_range(mark, end);
                            return Ok(());
                        }
                        let mark = self.gates.len();
                        let temp = self.block_n(block.len());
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
                    AssignOp::Xor => {
                        let mark = self.gates.len();
                        let temp = self.block_n(block.len());
                        self.lower_expr(&expr.v, env, &temp)?;
                        let end = self.gates.len();
                        for i in 0..block.len() {
                            self.cnot_bit(Bit::W(temp[i]), Bit::W(block[i]))?;
                        }
                        self.uncompute_range(mark, end);
                        Ok(())
                    }
                    AssignOp::Set => self.lower_compose(&name.v, &expr.v, env, fns),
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
                if aw.len() != bw.len() {
                    return Err("rev_emit: `<=>` operands must have equal width".into());
                }
                for i in 0..aw.len() {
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
            Stmt::RevIf {
                test,
                assertion,
                then,
                els,
            } => {
                if els.is_empty() {
                    return Err("rev_emit: `fi` needs an `else` branch".into());
                }
                // the assertion is the source-level reversibility contract
                // (it must equal the test at exit); the gate circuit selects
                // on the test. `verify` checks the contract against the
                // interpreter, so a bad assertion is a hard failure.
                check_bool(&assertion.v)?;
                self.lower_rev_if(&test.v, then, els, env, fns)
            }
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

#[derive(Clone, Debug)]
struct TraceStep {
    gate_end: usize,
    vars: Vec<(String, Vec<usize>)>,
    guard: Option<Vec<usize>>,
}

fn mutable_snapshot(env: &Env) -> Vec<(String, Vec<usize>)> {
    let mut mutable_blocks: HashSet<Vec<usize>> = HashSet::new();
    for v in env.values() {
        if v.mutable {
            mutable_blocks.insert(v.block.clone());
        }
    }
    let mut vars: Vec<(String, Vec<usize>)> = env
        .iter()
        .filter(|(_, v)| v.mutable || !mutable_blocks.contains(&v.block))
        .map(|(n, v)| (n.clone(), v.block.clone()))
        .collect();
    vars.sort_by(|a, b| a.0.cmp(&b.0));
    vars
}

struct FnNet {
    name: String,
    inputs: Vec<(String, Vec<usize>)>,
    state: Vec<(String, Vec<usize>)>,
    outputs: Vec<(String, Vec<usize>)>,
    circuit: Circuit,
    trace: Vec<TraceStep>,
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
fn mask_w(v: u128, width: usize) -> u128 {
    if width >= 128 {
        v
    } else {
        v & ((1u128 << width) - 1)
    }
}

fn width_of_expr(e: &Expr, widths: &HashMap<String, usize>) -> Option<usize> {
    match e {
        Expr::Int(_) => None,
        Expr::Ident(n) => widths.get(n).copied(),
        Expr::Field(base, f) => {
            if let Expr::Ident(b) = &base.v {
                widths.get(&format!("{}.{}", b, f.v)).copied()
            } else {
                None
            }
        }
        Expr::Unary(_, x) => width_of_expr(&x.v, widths),
        Expr::Bin(_, a, b) => width_of_expr(&a.v, widths).or_else(|| width_of_expr(&b.v, widths)),
        Expr::Call(_, args, _) => args.iter().find_map(|a| width_of_expr(&a.v, widths)),
        _ => None,
    }
}

fn eval_expr(
    e: &Expr,
    vars: &HashMap<String, u128>,
    widths: &HashMap<String, usize>,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<String>>,
) -> Result<u128, String> {
    match e {
        Expr::Int(c) => Ok(*c as i128 as u128),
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
        Expr::Unary(UnOp::Not, x) => {
            let w = width_of_expr(&x.v, widths).unwrap_or(BITS);
            Ok(mask_w(!eval_expr(&x.v, vars, widths, fns, structs)?, w))
        }
        Expr::Unary(UnOp::Neg, x) => {
            let w = width_of_expr(&x.v, widths).unwrap_or(BITS);
            Ok(mask_w(eval_expr(&x.v, vars, widths, fns, structs)?.wrapping_neg(), w))
        }
        Expr::Bin(BinOp::Add, a, b) => {
            let w = width_of_expr(e, widths).unwrap_or(BITS);
            Ok(mask_w(
                eval_expr(&a.v, vars, widths, fns, structs)?
                    .wrapping_add(eval_expr(&b.v, vars, widths, fns, structs)?),
                w,
            ))
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let w = width_of_expr(e, widths).unwrap_or(BITS);
            Ok(mask_w(
                eval_expr(&a.v, vars, widths, fns, structs)?
                    .wrapping_sub(eval_expr(&b.v, vars, widths, fns, structs)?),
                w,
            ))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let w = width_of_expr(e, widths).unwrap_or(BITS);
            if w != BITS {
                return Err(format!(
                    "rev_emit: interpreter: Mul gate lowering supports 64-bit integers only (got {w})"
                ));
            }
            let av = eval_expr(&a.v, vars, widths, fns, structs)?;
            let bv = eval_expr(&b.v, vars, widths, fns, structs)?;
            let x = av as u64 as i64;
            let y = bv as u64 as i64;
            Ok(mask_w(x.wrapping_mul(y) as i128 as u128, w))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let w = width_of_expr(e, widths).unwrap_or(BITS);
            if w != BITS {
                return Err(format!(
                    "rev_emit: interpreter: Div gate lowering supports 64-bit integers only (got {w})"
                ));
            }
            let av = eval_expr(&a.v, vars, widths, fns, structs)?;
            let bv = eval_expr(&b.v, vars, widths, fns, structs)?;
            let x = av as u64 as i64;
            let y = bv as u64 as i64;
            if y == 0 {
                return Err("rev_emit: division by zero is outside the reversible Div domain".into());
            }
            if x == i64::MIN && y == -1 {
                return Err(
                    "rev_emit: INT64_MIN / -1 is outside the reversible Div domain".into(),
                );
            }
            Ok(mask_w((x / y) as i128 as u128, w))
        }
        Expr::Call(name, args, _) if is_rev_native(name) && args.len() == 2 => {
            let w = width_of_expr(&args[0].v, widths).unwrap_or(BITS);
            let a = mask_w(eval_expr(&args[0].v, vars, widths, fns, structs)?, w);
            let b = eval_expr(&args[1].v, vars, widths, fns, structs)?;
            let k = if w >= 128 { (b % 128) as u32 } else { (b % w as u128) as u32 };
            Ok(mask_w(match name.as_str() {
                "bitand" => a & b,
                "bitor" => a | b,
                "bitxor" => a ^ b,
                "shl" => {
                    if b >= w as u128 {
                        0
                    } else {
                        a << b
                    }
                }
                "shr" => {
                    if b >= w as u128 {
                        0
                    } else {
                        a >> b
                    }
                }
                "rotl" => {
                    if w >= 128 {
                        a.rotate_left(k)
                    } else if k == 0 {
                        a
                    } else {
                        ((a << k) | (a >> (w as u32 - k))) & mask_w(u128::MAX, w)
                    }
                }
                "ror" => {
                    if w >= 128 {
                        a.rotate_right(k)
                    } else if k == 0 {
                        a
                    } else {
                        ((a >> k) | (a << (w as u32 - k))) & mask_w(u128::MAX, w)
                    }
                }
                _ => unreachable!(),
            }, w))
        }
        // reversible composition — the gate pass inlines these calls.
        Expr::Call(name, args, named) if named.is_empty() => {
            let g = fns
                .get(name)
                .ok_or_else(|| format!("rev_emit: interpreter: unknown fn `{name}`"))?;
            eval_call(g, args, vars, widths, fns, structs)
        }
        Expr::Uncall(name, args) => {
            let g = fns
                .get(name)
                .ok_or_else(|| format!("rev_emit: interpreter: unknown fn `{name}`"))?;
            let inv = coyote::rev_lower::inverse_hfn(g, structs).ok_or_else(|| {
                format!("rev_emit: interpreter: cannot derive inverse of `{name}`")
            })?;
            eval_call(&inv, args, vars, widths, fns, structs)
        }
        _ => Err(format!(
            "rev_emit: interpreter: unsupported expression {e:?}"
        )),
    }
}

/// call a scalar-state rev host fn, binding positional args.
fn eval_call(
    g: &HFn,
    args: &[coyote::ast::Sp<Expr>],
    vars: &HashMap<String, u128>,
    widths: &HashMap<String, usize>,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<String>>,
) -> Result<u128, String> {
    if args.len() != g.args.len() {
        return Err(format!(
            "rev_emit: interpreter: `{}` expects {} args, found {}",
            g.name,
            g.args.len(),
            args.len()
        ));
    }
    let mut inputs = HashMap::new();
    let mut in_widths = HashMap::new();
    for ((an, aty), a) in g.args.iter().zip(args) {
        let Some(bits) = aty.v.int_bits() else {
            return Err(format!(
                "rev_emit: interpreter: composition needs integer scalar params (`{}` has {aty:?})",
                an.v
            ));
        };
        inputs.insert(
            an.v.clone(),
            mask_w(eval_expr(&a.v, vars, widths, fns, structs)?, bits),
        );
        in_widths.insert(an.v.clone(), bits);
    }
    let (out, out_widths) = eval_fn(g, &inputs, &in_widths, fns, structs)?;
    for s in g.body.iter().rev() {
        if let Stmt::Return(Some(e)) = &s.v {
            return eval_expr(&e.v, &out, &out_widths, fns, structs);
        }
    }
    Err(format!("rev_emit: interpreter: `{}` has no return", g.name))
}

fn eval_fn(
    f: &coyote::ast::HFn,
    inputs: &HashMap<String, u128>,
    widths: &HashMap<String, usize>,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<String>>,
) -> Result<(HashMap<String, u128>, HashMap<String, usize>), String> {
    let mut vars = inputs.clone();
    let mut ws = widths.clone();
    for s in &f.body {
        eval_stmt(&s.v, &mut vars, &mut ws, fns, structs)?;
    }
    Ok((vars, ws))
}

/// Reference semantics for the same subset the gate emitter lowers.
/// `fi` runs the selected branch, then requires the exit assertion to
/// equal the branch test — the source-level reversibility contract.
fn eval_stmt(
    s: &Stmt,
    vars: &mut HashMap<String, u128>,
    widths: &mut HashMap<String, usize>,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<String>>,
) -> Result<(), String> {
    match s {
        Stmt::Let {
            name, hty, expr, ..
        } => {
            let w = hty
                .as_ref()
                .and_then(|t| t.v.int_bits())
                .or_else(|| width_of_expr(&expr.v, widths))
                .unwrap_or(BITS);
            let v = mask_w(eval_expr(&expr.v, vars, widths, fns, structs)?, w);
            vars.insert(name.v.clone(), v);
            widths.insert(name.v.clone(), w);
            Ok(())
        }
        Stmt::Assign { name, op, expr } => {
            let rhs = eval_expr(&expr.v, vars, widths, fns, structs)?;
            let cur = *vars
                .get(&name.v)
                .ok_or_else(|| format!("rev_emit: interpreter: unknown `{}`", name.v))?;
            let w = widths.get(&name.v).copied().unwrap_or(BITS);
            let next = match op {
                AssignOp::Set => rhs,
                AssignOp::Add => cur.wrapping_add(rhs),
                AssignOp::Sub => cur.wrapping_sub(rhs),
                AssignOp::Xor => cur ^ rhs,
                other => return Err(format!("rev_emit: interpreter: unsupported op {other:?}")),
            };
            vars.insert(name.v.clone(), mask_w(next, w));
            Ok(())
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
            if let (Some(aw), Some(bw)) = (widths.get(a).copied(), widths.get(b).copied()) {
                widths.insert(a.clone(), bw);
                widths.insert(b.clone(), aw);
            }
            Ok(())
        }
        Stmt::RevIf {
            test,
            assertion,
            then,
            els,
        } => {
            let took = eval_bool(&test.v, vars, widths, fns, structs)?;
            let mut local = vars.clone();
            let mut lw = widths.clone();
            for st in if took { then } else { els } {
                eval_stmt(&st.v, &mut local, &mut lw, fns, structs)?;
            }
            let asserted = eval_bool(&assertion.v, &local, &lw, fns, structs)?;
            if asserted != took {
                return Err(format!(
                    "rev_emit: interpreter: `fi` assertion is {asserted}, expected {took} \
                     (the assertion must identify the branch taken)"
                ));
            }
            *vars = local;
            *widths = lw;
            Ok(())
        }
        Stmt::For { var, lo, hi, body } => {
            let a = eval_expr(&lo.v, vars, widths, fns, structs)?;
            let b = eval_expr(&hi.v, vars, widths, fns, structs)?;
            if b < a || b - a > coyote::revck::MAX_REV_LOOP_TRIPS as u128 {
                return Err("rev_emit: interpreter: for trip count outside bounded fragment".into());
            }
            let w = width_of_expr(&hi.v, widths)
                .or_else(|| width_of_expr(&lo.v, widths))
                .unwrap_or(BITS);
            for k in a..b {
                vars.insert(var.v.clone(), mask_w(k, w));
                widths.insert(var.v.clone(), w);
                for bs in body {
                    eval_stmt(&bs.v, vars, widths, fns, structs)?;
                }
            }
            Ok(())
        }
        Stmt::While { cond, body } => {
            let mut guard: usize = 0;
            while eval_bool(&cond.v, vars, widths, fns, structs)? {
                guard += 1;
                if guard as i64 > coyote::revck::MAX_REV_LOOP_TRIPS {
                    return Err("rev_emit: interpreter: while loop exceeded bounded fragment limit".into());
                }
                for bs in body {
                    eval_stmt(&bs.v, vars, widths, fns, structs)?;
                }
            }
            Ok(())
        }
        Stmt::Match { expr, arms } => {
            let Some(fi) = coyote::revck::expand_match_to_revif(expr, arms, 0, 0) else {
                return Err("rev_emit: interpreter: unsupported match arm pattern".into());
            };
            eval_stmt(&fi, vars, widths, fns, structs)
        }
        Stmt::Return(_) | Stmt::Expr(_) => Ok(()),
        other => Err(format!(
            "rev_emit: interpreter: unsupported statement {other:?}"
        )),
    }
}

fn eval_bool(
    e: &Expr,
    vars: &HashMap<String, u128>,
    widths: &HashMap<String, usize>,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<String>>,
) -> Result<bool, String> {
    match e {
        Expr::Bool(b) => Ok(*b),
        Expr::Unary(UnOp::Not, x) => Ok(!eval_bool(&x.v, vars, widths, fns, structs)?),
        Expr::Bin(BinOp::And, a, b) => Ok(
            eval_bool(&a.v, vars, widths, fns, structs)?
                && eval_bool(&b.v, vars, widths, fns, structs)?,
        ),
        Expr::Bin(BinOp::Or, a, b) => Ok(
            eval_bool(&a.v, vars, widths, fns, structs)?
                || eval_bool(&b.v, vars, widths, fns, structs)?,
        ),
        Expr::Bin(op, a, b) => {
            let w = width_of_expr(e, widths).unwrap_or(BITS);
            let x = const_signed(eval_expr(&a.v, vars, widths, fns, structs)?, w);
            let y = const_signed(eval_expr(&b.v, vars, widths, fns, structs)?, w);
            Ok(match op {
                BinOp::Eq => x == y,
                BinOp::Ne => x != y,
                BinOp::Lt => x < y,
                BinOp::Gt => x > y,
                BinOp::Le => x <= y,
                BinOp::Ge => x >= y,
                _ => {
                    return Err(format!(
                        "rev_emit: interpreter: unsupported predicate operator {op:?}"
                    ))
                }
            })
        }
        _ => Err(format!(
            "rev_emit: interpreter: unsupported predicate {e:?}"
        )),
    }
}

/// Values of the function's return expression, keyed the same way the
/// netlist records outputs (`ret` or `ret.<field>`).
fn return_values(
    f: &coyote::ast::HFn,
    vars: &HashMap<String, u128>,
    widths: &HashMap<String, usize>,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<String>>,
) -> Result<HashMap<String, u128>, String> {
    let mut out = HashMap::new();
    for s in f.body.iter().rev() {
        if let Stmt::Return(Some(e)) = &s.v {
            match &e.v {
                Expr::StructLit(_, fields) => {
                    for (fname, fe) in fields {
                        out.insert(
                            format!("ret.{}", fname.v),
                            eval_expr(&fe.v, vars, widths, fns, structs)?,
                        );
                    }
                }
                _ => {
                    out.insert(
                        "ret".into(),
                        eval_expr(&e.v, vars, widths, fns, structs)?,
                    );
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

fn mix128(seed: u64, i: u64) -> u128 {
    let lo = mix(seed, i) as u128;
    let hi = mix(seed ^ 0xA5A5_A5A5_A5A5_A5A5, i ^ 0x5A5A_5A5A_5A5A_5A5A) as u128;
    lo | (hi << 64)
}

fn lower_fn(
    f: &coyote::ast::HFn,
    structs: &HashMap<String, Vec<(String, HTy)>>,
    fns: &HashMap<String, HFn>,
) -> Result<FnNet, String> {
    // Keep the established gate list for normal-sized functions. Only a
    // function whose clean if-replay netlist exceeds this bound is re-lowered
    // with copy-and-select, which avoids exponential control expansion on
    // deeply nested conditionals.
    const MAX_REPLAY_GATES: usize = 300_000;
    let net = lower_fn_with(f, structs, fns, false)?;
    if net.circuit.gates.len() <= MAX_REPLAY_GATES {
        return Ok(net);
    }
    lower_fn_with(f, structs, fns, true)
}

fn lower_fn_with(
    f: &coyote::ast::HFn,
    structs: &HashMap<String, Vec<(String, HTy)>>,
    fns: &HashMap<String, HFn>,
    force_merge: bool,
) -> Result<FnNet, String> {
    let mut c = Circuit::new();
    c.force_merge = force_merge;
    // a function may not directly compose with itself; recursion through
    // a helper is caught by the same stack during inlining.
    c.inline_stack.push(f.name.clone());
    let mut env: Env = HashMap::new();
    let mut inputs: Vec<(String, Vec<usize>)> = Vec::new();

    for (an, aty) in &f.args {
        match &aty.v {
            t if t.is_int_scalar() => {
                let b = c.block_n(t.int_bits().unwrap());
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
                    let Some(bits) = fty.int_bits() else {
                        return Err(format!(
                            "rev_emit: struct `{sname}` field `{fname}` is not a fixed-width integer scalar"
                        ));
                    };
                    let b = c.block_n(bits);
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
                    "rev_emit: unsupported host rev arg type {other:?} (fixed-width int/struct only)"
                ))
            }
        }
    }

    let let_base = c.let_stack.len();
    for s in &f.body {
        c.lower_stmt(&s.v, &mut env, fns)?;
        c.record_trace(&env);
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

    // pure lets that are not part of the state or a return are scratch:
    // uncompute them (newest first) so the function leaves no let
    // garbage. Observable lets (e.g. a returned key) are preserved.
    let mut observable: HashSet<usize> = HashSet::new();
    for (_, b) in inputs.iter().chain(state.iter()).chain(outputs.iter()) {
        observable.extend(b.iter().copied());
    }
    c.uncompute_lets(let_base, &observable);

    let trace = std::mem::take(&mut c.trace);
    Ok(FnNet {
        name: f.name.clone(),
        inputs,
        state,
        outputs,
        circuit: c,
        trace,
    })
}

fn verify(
    net: &FnNet,
    f: &coyote::ast::HFn,
    fns: &HashMap<String, HFn>,
    structs: &HashMap<String, Vec<(String, HTy)>>,
) -> Result<ErasureStats, String> {
    let input_wires: HashSet<usize> = net
        .inputs
        .iter()
        .flat_map(|(_, b)| b.iter().copied())
        .collect();
    let field_names: HashMap<String, Vec<String>> = structs
        .iter()
        .map(|(k, v)| (k.clone(), v.iter().map(|(n, _)| n.clone()).collect()))
        .collect();

    let input_bits = input_wires.len();
    // A wire is *observable* if it is an input, a state var, or a return
    // value. Everything else is true scratch (ancilla) space. Garbage is
    // scratch left set at forward exit; the result-carrying state copies
    // are outputs, not garbage.
    let mut observable: HashSet<usize> = input_wires.clone();
    for (_, b) in net.state.iter().chain(net.outputs.iter()) {
        observable.extend(b.iter().copied());
    }
    let ancilla_bits = net.circuit.n_wires.saturating_sub(observable.len());
    let mut garbage_sum = 0usize;
    let mut garbage_max = 0usize;
    let mut sets_sum = 0usize;
    let mut clears_sum = 0usize;
    let mut sets_max = 0usize;
    let mut clears_max = 0usize;

    let mut in_widths: HashMap<String, usize> = HashMap::new();
    for (name, block) in &net.inputs {
        in_widths.insert(name.clone(), block.len());
    }
    for seed in 0..ROUNDS {
        let mut vals: HashMap<String, u128> = HashMap::new();
        let mut initial: Vec<bool> = vec![false; net.circuit.n_wires];
        for (i, (name, block)) in net.inputs.iter().enumerate() {
            let v = mask_w(mix128(seed as u64 + 1, i as u64 + 1), block.len());
            vals.insert(name.clone(), v);
            for b in 0..block.len() {
                initial[block[b]] = ((v >> b) & 1) != 0;
            }
        }

        let (expected, exp_widths) = eval_fn(f, &vals, &in_widths, fns, &field_names)?;

        let mut w = initial.clone();
        let mut sets = 0usize;
        let mut clears = 0usize;
        for g in &net.circuit.gates {
            let t = match *g {
                Gate::Not { t } => t,
                Gate::Cnot { t, .. } => t,
                Gate::Toffoli { t, .. } => t,
            };
            let before = w[t];
            g.apply(&mut w);
            let after = w[t];
            if before != after && !observable.contains(&t) {
                if after {
                    sets += 1;
                } else {
                    clears += 1;
                }
            }
        }

        // forward state must match the language interpreter
        for (name, block) in &net.state {
            let mut got = 0u128;
            for b in 0..block.len() {
                if w[block[b]] {
                    got |= 1u128 << b;
                }
            }
            let want = mask_w(
                *expected
                    .get(name)
                    .ok_or_else(|| format!("rev_emit: interpreter did not define state `{name}`"))?,
                block.len(),
            );
            if got != want {
                return Err(format!(
                    "rev_emit: netlist mismatch for `{name}` on round {seed}: gate={got:#x} eval={want:#x}"
                ));
            }
        }

        // returned values must match too — a pure-`let` return is not a
        // mutable state wire, and it is the function's observable result.
        let rets = return_values(f, &expected, &exp_widths, fns, &field_names)?;
        for (name, block) in &net.outputs {
            let mut got = 0u128;
            for b in 0..block.len() {
                if w[block[b]] {
                    got |= 1u128 << b;
                }
            }
            let want = mask_w(
                *rets
                    .get(name)
                    .ok_or_else(|| format!("rev_emit: interpreter did not define return `{name}`"))?,
                block.len(),
            );
            if got != want {
                return Err(format!(
                    "rev_emit: return mismatch for `{name}` on round {seed}: gate={got:#x} eval={want:#x}"
                ));
            }
        }

        // true scratch garbage at forward exit, and scratch churn
        let dirty = w
            .iter()
            .enumerate()
            .filter(|(i, b)| **b && !observable.contains(i))
            .count();
        garbage_sum += dirty;
        garbage_max = garbage_max.max(dirty);
        sets_sum += sets;
        clears_sum += clears;
        sets_max = sets_max.max(sets);
        clears_max = clears_max.max(clears);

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
    let rf = ROUNDS as f64;
    Ok(ErasureStats {
        wires: net.circuit.n_wires,
        input_bits,
        ancilla_bits,
        garbage_bits_max: garbage_max,
        garbage_bits_avg: garbage_sum as f64 / rf,
        ancilla_sets_avg: sets_sum as f64 / rf,
        ancilla_clears_avg: clears_sum as f64 / rf,
        ancilla_sets_max: sets_max,
        ancilla_clears_max: clears_max,
        landauer_floor_joules: garbage_max as f64
            * K_B
            * LANDAUER_TEMPERATURE_K
            * std::f64::consts::LN_2,
    })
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

pub(crate) struct FnOut {
    pub(crate) held: bool,
    /// false when the function uses a construct `rev_emit` does not yet
    /// lower (for example nested-struct composition or non-integer host
    /// fields). An unsupported function is reported, not silently
    /// certified — but it does not falsify the gate claim for the
    /// functions that did lower.
    pub(crate) supported: bool,
    pub(crate) error: Option<String>,
    pub(crate) json: Value,
    pub(crate) name: String,
    pub(crate) gates: usize,
    pub(crate) netlist_sha256: String,
    pub(crate) erasure: ErasureStats,
}

fn emit_fn(
    f: &coyote::ast::HFn,
    structs: &HashMap<String, Vec<(String, HTy)>>,
    fns: &HashMap<String, HFn>,
    ck: Option<&Checked>,
) -> FnOut {
    if is_tensor_struct_state(f, structs) {
        return match ck {
            Some(ck) => tensor_struct_emit(f, structs, ck),
            None => FnOut {
                held: true,
                supported: false,
                error: Some(
                    "rev_emit: tensor-struct state requires a checked program (params)"
                        .to_string(),
                ),
                json: json!({
                    "name": f.name.clone(),
                    "supported": false,
                    "verified": null,
                    "error": "rev_emit: tensor-struct state requires a checked program (params)",
                    "gates": 0,
                }),
                name: f.name.clone(),
                gates: 0,
                netlist_sha256: String::new(),
                erasure: ErasureStats::default(),
            },
        };
    }
    let (net, erasure) = match lower_fn(f, structs, fns) {
        Ok(net) => match verify(&net, f, fns, structs) {
            Ok(stats) => (net, stats),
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
                    erasure: ErasureStats::default(),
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
                erasure: ErasureStats::default(),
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
        .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": b.len()}))
        .collect();
    let state_json: Vec<Value> = net
        .state
        .iter()
        .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": b.len()}))
        .collect();
    let output_json: Vec<Value> = net
        .outputs
        .iter()
        .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": b.len()}))
        .collect();
    let trace_json: Vec<Value> = net
        .trace
        .iter()
        .map(|t| {
            let vars: Vec<Value> = t
                .vars
                .iter()
                .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": b.len()}))
                .collect();
            json!({"gate_end": t.gate_end, "vars": vars, "guard": t.guard})
        })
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
            "trace": trace_json,
            "wires": net.circuit.n_wires,
            "ancilla": net.circuit.n_wires.saturating_sub(input_len(&net)),
            "gates": gates_json.len(),
            "gate_counts": {"not": n, "cnot": cnot, "toffoli": tof},
            "netlist_sha256": netlist_sha256,
            "roundtrips": rounds,
            "verified": verified,
            "erasure": {
                "input_bits": erasure.input_bits,
                "ancilla_bits": erasure.ancilla_bits,
                "garbage_bits_max": erasure.garbage_bits_max,
                "garbage_bits_avg": round3(erasure.garbage_bits_avg),
                "ancilla_sets_avg": round3(erasure.ancilla_sets_avg),
                "ancilla_clears_avg": round3(erasure.ancilla_clears_avg),
                "ancilla_sets_max": erasure.ancilla_sets_max,
                "ancilla_clears_max": erasure.ancilla_clears_max,
                "landauer_floor_joules": erasure.landauer_floor_joules,
                "temperature_k": LANDAUER_TEMPERATURE_K,
                "note": "garbage = ancillas left set at forward exit; uncompute is free, erasure costs kT ln2 per bit",
            },
            "gates_ir": gates_json,
        }),
        name: net.name,
        gates: net.circuit.gates.len(),
        netlist_sha256,
        erasure,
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

pub(crate) fn emit_all(
    ast: &coyote::ast::Program,
    ck: Option<&Checked>,
) -> (Vec<FnOut>, bool) {
    let structs = struct_map(ast);
    let rev = host_rev_fns(ast);
    let fns: HashMap<String, HFn> = rev.iter().map(|f| (f.name.clone(), (*f).clone())).collect();
    // `uncall g` inlines the compiler-derived inverse forward. Derive it
    // here once so the gate pass and the reference interpreter agree.
    let field_names: HashMap<String, Vec<String>> = structs
        .iter()
        .map(|(k, v)| (k.clone(), v.iter().map(|(n, _)| n.clone()).collect()))
        .collect();
    let mut fns = fns;
    for f in &rev {
        if let Some(inv) = coyote::rev_lower::inverse_hfn(f, &field_names) {
            fns.insert(inv.name.clone(), inv);
        }
    }
    let mut outs = Vec::new();
    let mut held = true;
    for f in rev {
        let o = emit_fn(f, &structs, &fns, ck);
        // unsupported functions are reported but do not falsify the
        // gate claim for the lowerable ones.
        held &= !o.supported || o.held;
        outs.push(o);
    }
    (outs, held)
}

// =====================================================================
// Tensor-stratum lowering — Phase 6.
// =====================================================================
//
// A tensor `rev fn` updates a single state thread by xor with aliases of
// its context arguments. `revck` guarantees the state RHS never reads
// the state arg, and the only reversible update on this stratum is
// `v ^= e` (bitwise xor on the f32 bit pattern, `eval.rs`). So the whole
// body is a sequence of block xors, each exactly 32 CNOTs per lane, and
// the netlist is a bijection with no ancillas at all: the inverse is the
// reverse gate list, garbage is 0, and the Landauer floor is 0 J.
//
// The pass proves forward equivalence by running every round through the
// reference `Evaluator` and comparing the resulting f32 bit patterns.

/// Bits per element on the tensor rung. The reference evaluator stores
/// f32, so the gate lowering matches its arithmetic bit-for-bit only at
/// this width — regardless of the declared tensor dtype.
const TENSOR_BITS: usize = 32;

/// Resolve a pure `let`/`assign` RHS to the context alias it names.
/// v1 scope: an identifier, or an identifier reached through a chain of
/// `let` aliases. Anything else (float arithmetic, indexing, calls) is
/// outside the exact-lowering class and is reported, not approximated.
fn tensor_alias(expr: &Typed, aliases: &HashMap<String, String>) -> Option<String> {
    match &expr.e {
        TExpr::Ident(n) => Some(aliases.get(n).cloned().unwrap_or_else(|| n.to_string())),
        _ => None,
    }
}

// =====================================================================
// i64 tensor-stratum lowering.
//
// Static-shape i64 `rev fn`s lower element-by-element onto the scalar
// gate machinery: each element is a 64-wire two's-complement lane,
// elementwise expressions become per-lane adder/shift circuits, and
// matmul by a *frozen parameter* matrix becomes const-coefficient
// shift-adds. Indexed stores stay banned (revck), so every let is a
// pure function of ctx/params/earlier lets and uncomputes cleanly:
// garbage_bits = 0 by construction, verified by simulation below.
// =====================================================================

#[derive(Clone)]
enum TV {
    W { wires: Vec<usize>, dims: Vec<i64> },
    C { vals: Vec<i64>, dims: Vec<i64> },
}

fn i64_load_params(tp: &TProgram) -> Result<HashMap<String, TV>, String> {
    let mut out: HashMap<String, TV> = HashMap::new();
    for p in &tp.params {
        if p.ty.dt != DType::I64 {
            return Err(format!(
                "i64 tensor pass: param `{}` is not I64 — const folding supports I64 params only",
                p.name
            ));
        }
        let Some(src) = &p.src else {
            return Err(format!(
                "i64 tensor pass: param `{}` has no safetensors source to const-fold",
                p.name
            ));
        };
        let (file, tensor) = src
            .rsplit_once("::")
            .ok_or_else(|| format!("i64 tensor pass: param source {src:?} is not file::tensor"))?;
        let buf = std::fs::read(file)
            .map_err(|e| format!("i64 tensor pass: reading {file}: {e}"))?;
        if buf.len() < 8 {
            return Err(format!("i64 tensor pass: {file} too short for a safetensors header"));
        }
        let hlen = u64::from_le_bytes(buf[..8].try_into().unwrap()) as usize;
        if 8 + hlen > buf.len() {
            return Err(format!("i64 tensor pass: {file} header overruns the file"));
        }
        let header: Value = serde_json::from_slice(&buf[8..8 + hlen])
            .map_err(|e| format!("i64 tensor pass: {file} bad JSON header: {e}"))?;
        let entry = header
            .get(tensor)
            .ok_or_else(|| format!("i64 tensor pass: {file} has no tensor `{tensor}`"))?;
        if entry.get("dtype").and_then(|v| v.as_str()) != Some("I64") {
            return Err(format!(
                "i64 tensor pass: {file}::{tensor} is not I64"
            ));
        }
        let offs = entry
            .get("data_offsets")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("i64 tensor pass: {file}::{tensor} lacks data_offsets"))?;
        // data_offsets are relative to the end of the header.
        let base = 8 + hlen;
        let (s, e) = (
            base + offs.first().and_then(|v| v.as_u64()).unwrap_or(u64::MAX) as usize,
            base + offs.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as usize,
        );
        if e < s || e > buf.len() || (e - s) % 8 != 0 {
            return Err(format!("i64 tensor pass: {file}::{tensor} bad data_offsets"));
        }
        let mut vals: Vec<i64> = Vec::with_capacity((e - s) / 8);
        for i in (s..e).step_by(8) {
            vals.push(i64::from_le_bytes(buf[i..i + 8].try_into().unwrap()));
        }
        let want: usize = p.ty.dims.iter().copied().product::<i64>().max(0) as usize;
        if vals.len() != want {
            return Err(format!(
                "i64 tensor pass: {file}::{tensor} holds {} values, param `{}` wants {want}",
                vals.len(),
                p.name
            ));
        }
        // Engine storage convention: rank-2 params are stored [N, K]
        // (transposed) in safetensors; transpose back to declared
        // [K, N] row-major order. Fail closed on shape mismatch.
        let file_shape: Vec<i64> = entry
            .get("shape")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
            .unwrap_or_default();
        if p.ty.dims.len() == 2 {
            let (k, n) = (p.ty.dims[0] as usize, p.ty.dims[1] as usize);
            if file_shape != vec![n as i64, k as i64] {
                return Err(format!(
                    "i64 tensor pass: {file}::{tensor} shape {file_shape:?} is not the [N,K] storage of declared {:?} for param `{}`",
                    p.ty.dims, p.name
                ));
            }
            let mut t: Vec<i64> = vec![0; vals.len()];
            for kk in 0..k {
                for nn in 0..n {
                    t[kk * n + nn] = vals[nn * k + kk];
                }
            }
            out.insert(
                p.name.clone(),
                TV::C {
                    vals: t,
                    dims: p.ty.dims.clone(),
                },
            );
            continue;
        } else if file_shape != p.ty.dims {
            return Err(format!(
                "i64 tensor pass: {file}::{tensor} shape {file_shape:?} != declared {:?}",
                p.ty.dims
            ));
        }
        out.insert(
            p.name.clone(),
            TV::C {
                vals,
                dims: p.ty.dims.clone(),
            },
        );
    }
    Ok(out)
}

fn i64_copy_bit(c: &mut Circuit, src: Bit, dst: usize) {
    match src {
        Bit::C(false) => {}
        Bit::C(true) => c.gates.push(Gate::Not { t: dst }),
        Bit::W(w) => {
            if w != dst {
                c.gates.push(Gate::Cnot { c: w, t: dst });
            }
        }
    }
}

fn i64_copy_sig(c: &mut Circuit, s: &Sig, dst: &[usize]) {
    for i in 0..BITS {
        i64_copy_bit(c, s.bit(i), dst[i]);
    }
}

/// Fresh block holding `coef * x` (coef const): shift-add over the set
/// bits of |coef|, negated (complement + 1) when coef < 0. Temporary
/// shift blocks are uncomputed before return; the result block's own
/// production gates stay for the caller to uncompute after use.
fn i64_mul_const(c: &mut Circuit, x: &Sig, coef: i64) -> Result<Vec<usize>, String> {
    let out = c.block();
    if coef == 0 {
        return Ok(out);
    }
    let neg = coef < 0;
    let mag = coef.unsigned_abs();
    for s in 0..64u32 {
        if (mag >> s) & 1 == 1 {
            let mark = c.gates.len();
            let tmp = c.block();
            for i in s as usize..BITS {
                i64_copy_bit(c, x.bit(i - s as usize), tmp[i]);
            }
            let add_start = c.gates.len();
            c.add_sig_into(&out, &Sig::W(tmp))?;
            c.uncompute_range(mark, add_start);
        }
    }
    if neg {
        c.not_block(&out)?;
        c.add_sig_into(&out, &Sig::C(1))?;
    }
    Ok(out)
}

/// Evaluate one element of an elementwise expression. Returns the
/// operand signal and the gate index where its production began;
/// the caller copies/consumes it, then uncomputes `[mark, end_of_eval)`.
fn i64_eval_elem(
    c: &mut Circuit,
    env: &HashMap<String, TV>,
    e: &Typed,
    idx: usize,
) -> Result<(Sig, usize), String> {
    let mark = c.gates.len();
    match &e.e {
        TExpr::Ident(n) => {
            let tv = env
                .get(n)
                .ok_or_else(|| format!("i64 tensor pass: unbound name `{n}`"))?;
            match tv {
                TV::C { vals, .. } => {
                    let v = if vals.len() == 1 {
                        vals[0]
                    } else {
                        *vals.get(idx).ok_or_else(|| {
                            format!("i64 tensor pass: const `{n}` index {idx} out of range")
                        })?
                    };
                    Ok((Sig::C(v as u128), mark))
                }
                TV::W { wires, .. } => {
                    let elems = wires.len() / BITS;
                    let ei = if elems == 1 { 0 } else { idx };
                    if ei >= elems {
                        return Err(format!(
                            "i64 tensor pass: tensor `{n}` element {idx} out of range"
                        ));
                    }
                    Ok((Sig::W(wires[ei * BITS..(ei + 1) * BITS].to_vec()), mark))
                }
            }
        }
        TExpr::Int(n) => Ok((Sig::C(*n as i128 as u128), mark)),
        TExpr::Unary(UnOp::Neg, a) => {
            let (sa, ma) = i64_eval_elem(c, env, a, idx)?;
            let out = c.block();
            i64_copy_sig(c, &sa, &out);
            let mid = c.gates.len();
            c.not_block(&out)?;
            c.add_sig_into(&out, &Sig::C(1))?;
            c.uncompute_range(ma, mid);
            Ok((Sig::W(out), mark))
        }
        TExpr::Bin(op, a, b) => {
            match op {
                BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or => {
                    let (sa, ma) = i64_eval_elem(c, env, a, idx)?;
                    let (sb, mb) = i64_eval_elem(c, env, b, idx)?;
                    let mid = c.gates.len();
                    let out_sig = match (&sa, &sb) {
                        (Sig::C(x), Sig::C(y)) => {
                            let r = match op {
                                BinOp::Add => x.wrapping_add(*y),
                                BinOp::Sub => x.wrapping_sub(*y),
                                BinOp::And => x & y,
                                _ => x | y,
                            };
                            Sig::C(r)
                        }
                        _ => {
                            let out = c.block();
                            match op {
                                BinOp::Add => {
                                    i64_copy_sig(c, &sa, &out);
                                    c.add_sig_into(&out, &sb)?;
                                }
                                BinOp::Sub => {
                                    i64_copy_sig(c, &sa, &out);
                                    c.sub_sig_into(&out, &sb)?;
                                }
                                BinOp::And => {
                                    for i in 0..BITS {
                                        c.toffoli_bit(sa.bit(i), sb.bit(i), Bit::W(out[i]))?;
                                    }
                                }
                                _ => {
                                    for i in 0..BITS {
                                        let t = c.fresh();
                                        c.toffoli_bit(sa.bit(i), sb.bit(i), Bit::W(t))?;
                                        i64_copy_bit(c, sa.bit(i), out[i]);
                                        i64_copy_bit(c, sb.bit(i), out[i]);
                                        i64_copy_bit(c, Bit::W(t), out[i]);
                                        c.toffoli_bit(sa.bit(i), sb.bit(i), Bit::W(t))?;
                                    }
                                }
                            }
                            Sig::W(out)
                        }
                    };
                    c.uncompute_range(mb, mid);
                    c.uncompute_range(ma, mb);
                    Ok((out_sig, mark))
                }
                BinOp::Mul => {
                    let (sa, ma) = i64_eval_elem(c, env, a, idx)?;
                    let (sb, mb) = i64_eval_elem(c, env, b, idx)?;
                    let mid = c.gates.len();
                    let out_sig = match (&sa, &sb) {
                        (Sig::C(x), Sig::C(y)) => Sig::C(x.wrapping_mul(*y)),
                        (Sig::C(x), _) => Sig::W(i64_mul_const(c, &sb, *x as i64)?),
                        (_, Sig::C(y)) => Sig::W(i64_mul_const(c, &sa, *y as i64)?),
                        _ => {
                            return Err(
                                "i64 tensor pass: elementwise Mul of two non-const operands is outside the lowering class"
                                    .into(),
                            )
                        }
                    };
                    c.uncompute_range(mb, mid);
                    c.uncompute_range(ma, mb);
                    Ok((out_sig, mark))
                }
                BinOp::Div => {
                    let (sa, ma) = i64_eval_elem(c, env, a, idx)?;
                    let (sb, mb) = i64_eval_elem(c, env, b, idx)?;
                    let mid = c.gates.len();
                    let out_sig = match &sb {
                        Sig::C(d) => {
                            let d = *d as i64;
                            if d <= 0 || !(d as u64).is_power_of_two() {
                                return Err(format!(
                                    "i64 tensor pass: Div by {d} is outside the lowering class (power-of-two divisors only)"
                                ));
                            }
                            let s = d.trailing_zeros() as usize;
                            let out = c.block();
                            for i in 0..BITS {
                                let src = sa.bit((i + s).min(BITS - 1));
                                i64_copy_bit(c, src, out[i]);
                            }
                            Sig::W(out)
                        }
                        _ => {
                            return Err(
                                "i64 tensor pass: Div divisor must be a constant".into()
                            )
                        }
                    };
                    c.uncompute_range(mb, mid);
                    c.uncompute_range(ma, mb);
                    Ok((out_sig, mark))
                }
                BinOp::MatMul => Err(
                    "i64 tensor pass: matmul must be a whole-tensor let/assign RHS".into(),
                ),
                other => Err(format!(
                    "i64 tensor pass: operator {other:?} is outside the lowering class"
                )),
            }
        }
        TExpr::Call(name, args, named) => {
            if !named.is_empty() || args.len() != 2 {
                return Err(format!(
                    "i64 tensor pass: call `{name}` is outside the lowering class"
                ));
            }
            let (sx, mx) = i64_eval_elem(c, env, &args[0], idx)?;
            let (ss, ms) = i64_eval_elem(c, env, &args[1], idx)?;
            let mid = c.gates.len();
            let amt = match &ss {
                Sig::C(v) => *v as i64,
                _ => {
                    return Err(format!(
                        "i64 tensor pass: `{name}` amount must be a constant"
                    ))
                }
            };
            if !(0..64).contains(&amt) {
                return Err(format!(
                    "i64 tensor pass: `{name}` amount {amt} outside 0..64"
                ));
            }
            let s = amt as usize;
            let out = c.block();
            match name.as_str() {
                "shl" => {
                    for i in s..BITS {
                        i64_copy_bit(c, sx.bit(i - s), out[i]);
                    }
                }
                "shr" => {
                    for i in 0..BITS - s {
                        i64_copy_bit(c, sx.bit(i + s), out[i]);
                    }
                }
                other => {
                    return Err(format!(
                        "i64 tensor pass: call `{other}` is outside the lowering class"
                    ))
                }
            }
            c.uncompute_range(ms, mid);
            c.uncompute_range(mx, ms);
            Ok((Sig::W(out), mark))
        }
        other => Err(format!(
            "i64 tensor pass: expression {other:?} is outside the lowering class"
        )),
    }
}

/// Compute a whole tensor value: dense matmul by a frozen param matrix,
/// or an elementwise expression evaluated per element.
fn i64_compute_tensor(
    c: &mut Circuit,
    env: &HashMap<String, TV>,
    e: &Typed,
) -> Result<TV, String> {
    if let TExpr::Bin(BinOp::MatMul, a, b) = &e.e {
        let (mname, kdim) = match &a.e {
            TExpr::Ident(n) => match env.get(n) {
                Some(TV::C { vals, dims }) if dims.len() == 2 => (n.clone(), (dims[0] as usize, dims[1] as usize, vals.clone())),
                _ => {
                    return Err(format!(
                        "i64 tensor pass: matmul lhs `{n}` must be a frozen param matrix"
                    ))
                }
            },
            _ => {
                return Err(
                    "i64 tensor pass: matmul lhs must be a frozen param tensor".into(),
                )
            }
        };
        let _ = mname;
        let (m, k) = (kdim.0, kdim.1);
        let mat = kdim.2;
        let bt = env
            .get(match &b.e {
                TExpr::Ident(n) => n,
                _ => {
                    return Err(
                        "i64 tensor pass: matmul rhs must be a plain tensor name".into()
                    )
                }
            })
            .ok_or_else(|| "i64 tensor pass: unbound matmul rhs".to_string())?;
        let (bdims, bwires, bconsts): (Vec<i64>, Option<Vec<usize>>, Option<Vec<i64>>) =
            match bt {
                TV::W { wires, dims } => (dims.clone(), Some(wires.clone()), None),
                TV::C { vals, dims } => (dims.clone(), None, Some(vals.clone())),
            };
        if bdims.len() != 2 || bdims[0] as usize != k {
            return Err(format!(
                "i64 tensor pass: matmul rhs dims {bdims:?} do not contract K={k}"
            ));
        }
        let nn = bdims[1] as usize;
        if let Some(bv) = &bconsts {
            let mut out: Vec<i64> = Vec::with_capacity(m * nn);
            for i in 0..m {
                for j in 0..nn {
                    let mut acc: i64 = 0;
                    for kk in 0..k {
                        acc = acc
                            .checked_add(
                                mat[i * k + kk]
                                    .checked_mul(bv[kk * nn + j])
                                    .ok_or("i64 tensor pass: const matmul overflow")?,
                            )
                            .ok_or("i64 tensor pass: const matmul overflow")?;
                    }
                    out.push(acc);
                }
            }
            return Ok(TV::C {
                vals: out,
                dims: vec![m as i64, nn as i64],
            });
        }
        let bwires = bwires.unwrap();
        let mut out_wires: Vec<usize> = Vec::with_capacity(m * nn * BITS);
        for i in 0..m {
            for j in 0..nn {
                let acc = c.block();
                for kk in 0..k {
                    let coef = mat[i * k + kk];
                    if coef == 0 {
                        continue;
                    }
                    let src = Sig::W(bwires[(kk * nn + j) * BITS..(kk * nn + j + 1) * BITS].to_vec());
                    let mark = c.gates.len();
                    let term = i64_mul_const(c, &src, coef)?;
                    let add_start = c.gates.len();
                    c.add_sig_into(&acc, &Sig::W(term))?;
                    c.uncompute_range(mark, add_start);
                }
                out_wires.extend(acc);
            }
        }
        return Ok(TV::W {
            wires: out_wires,
            dims: vec![m as i64, nn as i64],
        });
    }
    // Elementwise whole-tensor evaluation.
    let dims = e.ty.dims.clone();
    let numel: usize = dims.iter().copied().product::<i64>().max(1) as usize;
    let mut out: Vec<usize> = Vec::with_capacity(numel * BITS);
    for _ in 0..numel * BITS {
        out.push(c.fresh());
    }
    for idx in 0..numel {
        let (sig, mark) = i64_eval_elem(c, env, e, idx)?;
        let copy_start = c.gates.len();
        i64_copy_sig(c, &sig, &out[idx * BITS..(idx + 1) * BITS]);
        c.uncompute_range(mark, copy_start);
    }
    Ok(TV::W { wires: out, dims })
}

fn tensor_emit_i64(name: &str, tp: &TProgram) -> Result<FnOut, String> {
    let state_io = tp
        .ios
        .first()
        .ok_or_else(|| "tensor rev fn has no io ports".to_string())?;
    let state_port = state_io.0.clone();
    let n: usize = state_io.2.dims.iter().copied().product::<i64>().max(1) as usize;

    let params = i64_load_params(tp)?;

    // Wire blocks for input ports (params are constants — no wires).
    let mut wire_of: HashMap<String, Vec<usize>> = HashMap::new();
    let mut n_wires = 0usize;
    let mut env: HashMap<String, TV> = HashMap::new();
    for (port, dir, ty) in &tp.ios {
        if *dir != coyote::ast::IoDir::In {
            continue;
        }
        let m: usize = ty.dims.iter().copied().product::<i64>().max(1) as usize;
        let wires: Vec<usize> = (0..m * BITS).map(|_| {
            let w = n_wires;
            n_wires += 1;
            w
        }).collect();
        env.insert(
            port.clone(),
            TV::W {
                wires: wires.clone(),
                dims: ty.dims.clone(),
            },
        );
        wire_of.insert(port.clone(), wires);
    }
    for (pn, tv) in &params {
        env.insert(pn.clone(), tv.clone());
    }

    let state_name = tp
        .body
        .iter()
        .find_map(|s| match s {
            TStmt::Let { name, expr } => match &expr.e {
                TExpr::Ident(src) if *src == state_port => Some(name.clone()),
                _ => None,
            },
            _ => None,
        })
        .ok_or_else(|| {
            format!("tensor pass: `{name}` has no `var v = {state_port}` state thread")
        })?;
    let state_wires = wire_of
        .get(&state_port)
        .ok_or_else(|| "tensor pass: state wires missing".to_string())?
        .clone();
    env.insert(
        state_name.clone(),
        TV::W {
            wires: state_wires.clone(),
            dims: state_io.2.dims.clone(),
        },
    );

    let mut c = Circuit::new();
    c.n_wires = n_wires;
    let mut let_stack: Vec<LetRec> = Vec::new();

    for stmt in &tp.body {
        match stmt {
            TStmt::Let { name, expr } => {
                if let TExpr::Ident(src) = &expr.e {
                    let v = env
                        .get(src)
                        .ok_or_else(|| format!("i64 tensor pass: let `{name}` reads unbound `{src}`"))?
                        .clone();
                    env.insert(name.clone(), v);
                } else {
                    let mark = c.gates.len();
                    let tv = i64_compute_tensor(&mut c, &env, expr)?;
                    let end = c.gates.len();
                    if let TV::W { wires, .. } = &tv {
                        let_stack.push(LetRec {
                            block: wires.clone(),
                            mark,
                            end,
                        });
                    }
                    env.insert(name.clone(), tv);
                }
            }
            TStmt::Assign { name, op, expr } => {
                if name != &state_name {
                    return Err(format!(
                        "i64 tensor pass: update targets `{name}`, not the state thread `{state_port}`"
                    ));
                }
                match &expr.e {
                    TExpr::Bin(BinOp::MatMul, _, _) => {
                        let mark = c.gates.len();
                        let tv = i64_compute_tensor(&mut c, &env, expr)?;
                        let tvw = match &tv {
                            TV::W { wires, .. } => wires.clone(),
                            TV::C { .. } => {
                                return Err(
                                    "i64 tensor pass: const matmul cannot update state".into()
                                )
                            }
                        };
                        let apply_start = c.gates.len();
                        for idx in 0..n {
                            let dst: Vec<usize> =
                                state_wires[idx * BITS..(idx + 1) * BITS].to_vec();
                            let sig = Sig::W(tvw[idx * BITS..(idx + 1) * BITS].to_vec());
                            i64_apply_op(&mut c, &dst, *op, &sig)?;
                        }
                        c.uncompute_range(mark, apply_start);
                    }
                    _ => {
                        for idx in 0..n {
                            let (sig, mark) = i64_eval_elem(&mut c, &env, expr, idx)?;
                            let apply_start = c.gates.len();
                            let dst: Vec<usize> =
                                state_wires[idx * BITS..(idx + 1) * BITS].to_vec();
                            i64_apply_op(&mut c, &dst, *op, &sig)?;
                            c.uncompute_range(mark, apply_start);
                        }
                    }
                }
            }
            TStmt::Swap { .. } => {
                return Err(
                    "i64 tensor pass: `<=>` needs two state threads — v1 has one".into(),
                )
            }
            other => {
                return Err(format!(
                    "i64 tensor pass: unsupported statement {other:?}"
                ))
            }
        }
    }

    // Uncompute every let block (reverse definition order); lets that
    // alias the state block are observable and stay.
    let observable: HashSet<usize> = state_wires.iter().copied().collect();
    for r in let_stack.into_iter().rev() {
        if r.block.iter().any(|w| observable.contains(w)) {
            continue;
        }
        c.uncompute_range(r.mark, r.end);
    }

    // Verify forward equivalence against the reference evaluator and
    // require zero garbage at forward exit.
    let param_f32: HashMap<String, Vec<f32>> = params
        .iter()
        .map(|(pn, tv)| match tv {
            TV::C { vals, .. } => {
                let mut out: Vec<f32> = Vec::with_capacity(vals.len());
                for &v in vals {
                    if v.abs() > 16777216 {
                        return Err(format!(
                            "i64 tensor pass: param `{pn}` value {v} outside the exact domain"
                        ));
                    }
                    out.push(v as f32);
                }
                Ok((pn.clone(), out))
            }
            TV::W { .. } => Err("i64 tensor pass: internal param wire leak".into()),
        })
        .collect::<Result<HashMap<_, _>, String>>()?;

    let input_wires: HashSet<usize> = wire_of.values().flatten().copied().collect();
    let mut garbage_max = 0usize;
    for seed in 0..ROUNDS {
        let mut inputs: HashMap<String, Vec<f32>> = HashMap::new();
        let mut sample: HashMap<String, Vec<i64>> = HashMap::new();
        for (port, dir, ty) in &tp.ios {
            if *dir != coyote::ast::IoDir::In {
                continue;
            }
            let m: usize = ty.dims.iter().copied().product::<i64>().max(1) as usize;
            let vals: Vec<i64> = (0..m)
                .map(|i| (mix((seed as u64) + 1, (i as u64) + 1) % 8193) as i64 - 4096)
                .collect();
            inputs.insert(port.clone(), vals.iter().map(|&v| v as f32).collect());
            sample.insert(port.clone(), vals);
        }
        let mut ev = Evaluator::new(tp);
        ev.set_params(param_f32.clone());
        let expected = ev
            .run(&inputs)
            .map_err(|d| format!("tensor evaluator failed: {d}"))?;

        let mut w = vec![false; c.n_wires];
        for (port, wires) in &wire_of {
            let vals = &sample[port];
            for (i, &v) in vals.iter().enumerate() {
                let bits = v as u64;
                for b in 0..BITS {
                    w[wires[i * BITS + b]] = ((bits >> b) & 1) != 0;
                }
            }
        }
        let seed_state = w.clone();
        for g in &c.gates {
            g.apply(&mut w);
        }
        let mut back = w.clone();
        for g in c.gates.iter().rev() {
            g.apply(&mut back);
        }
        if back != seed_state {
            return Err(format!(
                "i64 tensor pass: reverse gate list did not restore the wire state in `{name}` (round {seed})"
            ));
        }
        let lanes = expected.len().min(n);
        for i in 0..lanes {
            if expected[i].fract() != 0.0 {
                return Err(format!(
                    "i64 tensor pass: evaluator lane {i} is non-integral ({}); outside the exact domain",
                    expected[i]
                ));
            }
            let mut got: u64 = 0;
            for b in 0..BITS {
                if w[state_wires[i * BITS + b]] {
                    got |= 1u64 << b;
                }
            }
            let want = expected[i] as i64;
            if got as i64 != want {
                return Err(format!(
                    "i64 tensor pass: netlist mismatch lane {i} round {seed} in `{name}`: gate={} eval={want}",
                    got as i64
                ));
            }
        }
        let garbage = w
            .iter()
            .enumerate()
            .filter(|(i, bit)| **bit && !observable.contains(i) && !input_wires.contains(i))
            .count();
        garbage_max = garbage_max.max(garbage);
        if garbage_max > 0 {
            return Err(format!(
                "i64 tensor pass: `{name}` leaves {garbage_max} garbage wires at forward exit"
            ));
        }
    }

    let gates_json: Vec<Value> = c.gates.iter().map(|g| g.json()).collect();
    let netlist_sha256 =
        coyote::lower::sha256_hex(serde_json::to_string(&gates_json).unwrap().as_bytes());
    let (n_not, n_cnot, n_tof) = gate_counts(&c);
    let io_wires: usize = wire_of.values().map(|w| w.len()).sum();
    let erasure = ErasureStats {
        wires: c.n_wires,
        input_bits: io_wires,
        ancilla_bits: c.n_wires - io_wires,
        garbage_bits_max: garbage_max,
        garbage_bits_avg: garbage_max as f64,
        ancilla_sets_avg: 0.0,
        ancilla_clears_avg: 0.0,
        ancilla_sets_max: 0,
        ancilla_clears_max: 0,
        landauer_floor_joules: 0.0,
    };
    let io_json: Vec<Value> = tp
        .ios
        .iter()
        .filter(|(_, dir, _)| *dir == coyote::ast::IoDir::In)
        .map(|(port, _, ty)| {
            let m: usize = ty.dims.iter().copied().product::<i64>().max(1) as usize;
            json!({"name": port, "wire": wire_of[port][0], "bits": BITS, "lanes": m})
        })
        .collect();

    Ok(FnOut {
        held: true,
        supported: true,
        error: None,
        json: json!({
            "name": name,
            "supported": true,
            "stratum": "tensor",
            "dtype": "i64",
            "inputs": io_json,
            "state": [json!({"name": state_port, "wire": state_wires[0], "bits": BITS, "lanes": n})],
            "outputs": [json!({"name": state_port, "wire": state_wires[0], "bits": BITS, "lanes": n})],
            "wires": c.n_wires,
            "ancilla": c.n_wires - io_wires,
            "bits_per_elem": BITS,
            "lanes": n,
            "gates": gates_json.len(),
            "gate_counts": {"not": n_not, "cnot": n_cnot, "toffoli": n_tof},
            "netlist_sha256": netlist_sha256,
            "roundtrips": ROUNDS,
            "verified": true,
            "erasure": {
                "input_bits": erasure.input_bits,
                "ancilla_bits": erasure.ancilla_bits,
                "garbage_bits_max": garbage_max,
                "garbage_bits_avg": round3(erasure.garbage_bits_avg),
                "ancilla_sets_avg": 0.0,
                "ancilla_clears_avg": 0.0,
                "ancilla_sets_max": 0,
                "ancilla_clears_max": 0,
                "landauer_floor_joules": erasure.landauer_floor_joules,
                "temperature_k": LANDAUER_TEMPERATURE_K,
                "note": "garbage = ancillas left set at forward exit; uncompute is free, erasure costs kT ln2 per bit",
            },
            "gates_ir": gates_json,
        }),
        name: name.to_string(),
        gates: c.gates.len(),
        netlist_sha256,
        erasure,
    })
}

fn i64_apply_op(c: &mut Circuit, dst: &[usize], op: AssignOp, sig: &Sig) -> Result<(), String> {
    match op {
        AssignOp::Add => c.add_sig_into(dst, sig),
        AssignOp::Sub => c.sub_sig_into(dst, sig),
        AssignOp::Xor => {
            for i in 0..BITS {
                c.cnot_bit(sig.bit(i), Bit::W(dst[i]))?;
            }
            Ok(())
        }
        other => Err(format!(
            "i64 tensor pass: update op {other:?} is outside the lowering class (only +=, -=, ^=)"
        )),
    }
}

// ----- i64 tensor struct-state lowering (rev host composition) -----
//
// `rev host fn step(st: Pair) -> Pair` where Pair fields are i64
// tensors: multi-var state threads on the tensor stratum. Lets may
// read other state vars (revck's per-var Janus rule), so a whole
// Verlet step composes inside one rev fn. Lowering mirrors
// tensor_emit_i64 (same Circuit machinery, same uncompute discipline)
// over the untyped host AST; unsupported constructs fail closed.

fn i64_load_globals(ck: &Checked) -> Result<HashMap<String, TV>, String> {
    let mut out: HashMap<String, TV> = HashMap::new();
    let Some(host) = &ck.host else {
        return Err("i64 tensor struct pass: no host program in checked input".into());
    };
    for (gname, gv, _ty) in &host.globals {
        let (pname, pdims, src) = match gv {
            coyote::hostck::GVal::Param { name, ty, src } => {
                if ty.dt != DType::I64 {
                    continue;
                }
                (name.clone(), ty.dims.clone(), src.clone())
            }
            _ => continue,
        };
        let Some(src) = src else {
            return Err(format!(
                "i64 tensor struct pass: param `{pname}` has no safetensors source to const-fold"
            ));
        };
        let (file, tensor) = src.rsplit_once("::").ok_or_else(|| {
            format!("i64 tensor struct pass: param source {src:?} is not file::tensor")
        })?;
        let buf = std::fs::read(file)
            .map_err(|e| format!("i64 tensor struct pass: reading {file}: {e}"))?;
        if buf.len() < 8 {
            return Err(format!("i64 tensor struct pass: {file} too short"));
        }
        let hlen = u64::from_le_bytes(buf[..8].try_into().unwrap()) as usize;
        if 8 + hlen > buf.len() {
            return Err(format!("i64 tensor struct pass: {file} header overruns"));
        }
        let header: Value = serde_json::from_slice(&buf[8..8 + hlen])
            .map_err(|e| format!("i64 tensor struct pass: {file} bad JSON: {e}"))?;
        let entry = header
            .get(tensor)
            .ok_or_else(|| format!("i64 tensor struct pass: {file} has no tensor `{tensor}`"))?;
        if entry.get("dtype").and_then(|v| v.as_str()) != Some("I64") {
            return Err(format!("i64 tensor struct pass: {file}::{tensor} is not I64"));
        }
        let offs = entry
            .get("data_offsets")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("i64 tensor struct pass: {file}::{tensor} lacks data_offsets"))?;
        let base = 8 + hlen;
        let (s, e) = (
            base + offs.first().and_then(|v| v.as_u64()).unwrap_or(u64::MAX) as usize,
            base + offs.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as usize,
        );
        if e < s || e > buf.len() || (e - s) % 8 != 0 {
            return Err(format!("i64 tensor struct pass: {file}::{tensor} bad data_offsets"));
        }
        let mut vals: Vec<i64> = Vec::with_capacity((e - s) / 8);
        for i in (s..e).step_by(8) {
            vals.push(i64::from_le_bytes(buf[i..i + 8].try_into().unwrap()));
        }
        let want: usize = pdims.iter().copied().product::<i64>().max(0) as usize;
        if vals.len() != want {
            return Err(format!(
                "i64 tensor struct pass: {file}::{tensor} holds {} values, param `{pname}` wants {want}",
                vals.len()
            ));
        }
        let file_shape: Vec<i64> = entry
            .get("shape")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
            .unwrap_or_default();
        if pdims.len() == 2 {
            let (k, n) = (pdims[0] as usize, pdims[1] as usize);
            if file_shape != vec![n as i64, k as i64] {
                return Err(format!(
                    "i64 tensor struct pass: {file}::{tensor} shape {file_shape:?} is not the [N,K] storage of declared {pdims:?} for param `{pname}`"
                ));
            }
            let mut t: Vec<i64> = vec![0; vals.len()];
            for kk in 0..k {
                for nn in 0..n {
                    t[kk * n + nn] = vals[nn * k + kk];
                }
            }
            out.insert(pname, TV::C { vals: t, dims: pdims });
        } else {
            if file_shape != pdims {
                return Err(format!(
                    "i64 tensor struct pass: {file}::{tensor} shape {file_shape:?} != declared {pdims:?}"
                ));
            }
            out.insert(pname, TV::C { vals, dims: pdims });
        }
        let _ = gname;
    }
    Ok(out)
}

fn ast_dims(e: &Expr, env: &HashMap<String, TV>) -> Result<Vec<i64>, String> {
    match e {
        Expr::Ident(n) => match env.get(n) {
            Some(TV::W { dims, .. }) | Some(TV::C { dims, .. }) => Ok(dims.clone()),
            None => Err(format!("i64 tensor struct pass: unbound name `{n}`")),
        },
        Expr::Int(_) => Ok(vec![]),
        Expr::Bin(op, a, b) => match op {
            BinOp::MatMul => {
                let da = ast_dims(&a.v, env)?;
                let db = ast_dims(&b.v, env)?;
                if da.len() < 2 || db.len() < 2 {
                    return Err("i64 tensor struct pass: matmul needs rank>=2".into());
                }
                let mut d = da[..da.len() - 1].to_vec();
                d.push(db[db.len() - 1]);
                Ok(d)
            }
            _ => {
                let da = ast_dims(&a.v, env)?;
                if da.is_empty() {
                    ast_dims(&b.v, env)
                } else {
                    Ok(da)
                }
            }
        },
        Expr::Call(name, args, _) if name == "shl" || name == "shr" => {
            ast_dims(&args[0].v, env)
        }
        Expr::Unary(UnOp::Neg, a) => ast_dims(&a.v, env),
        other => Err(format!(
            "i64 tensor struct pass: {other:?} is outside the lowering class"
        )),
    }
}

fn i64_eval_elem_ast(
    c: &mut Circuit,
    env: &HashMap<String, TV>,
    e: &Expr,
    idx: usize,
) -> Result<(Sig, Vec<i64>, usize), String> {
    let mark = c.gates.len();
    match e {
        Expr::Ident(n) => {
            let tv = env
                .get(n)
                .ok_or_else(|| format!("i64 tensor struct pass: unbound name `{n}`"))?;
            match tv {
                TV::C { vals, dims } => {
                    let v = if vals.len() == 1 {
                        vals[0]
                    } else {
                        *vals.get(idx).ok_or_else(|| {
                            format!("i64 tensor struct pass: const `{n}` index {idx} out of range")
                        })?
                    };
                    Ok((Sig::C(v as u128), dims.clone(), mark))
                }
                TV::W { wires, dims } => {
                    let elems = wires.len() / BITS;
                    let ei = if elems == 1 { 0 } else { idx };
                    if ei >= elems {
                        return Err(format!(
                            "i64 tensor struct pass: tensor `{n}` element {idx} out of range"
                        ));
                    }
                    Ok((
                        Sig::W(wires[ei * BITS..(ei + 1) * BITS].to_vec()),
                        dims.clone(),
                        mark,
                    ))
                }
            }
        }
        Expr::Int(n) => Ok((Sig::C(*n as i128 as u128), vec![], mark)),
        Expr::Unary(UnOp::Neg, a) => {
            let (sa, dims, ma) = i64_eval_elem_ast(c, env, &a.v, idx)?;
            let out = c.block();
            i64_copy_sig(c, &sa, &out);
            let mid = c.gates.len();
            c.not_block(&out)?;
            c.add_sig_into(&out, &Sig::C(1))?;
            c.uncompute_range(ma, mid);
            Ok((Sig::W(out), dims, mark))
        }
        Expr::Bin(op, a, b) => {
            match op {
                BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or => {
                    let (sa, da, ma) = i64_eval_elem_ast(c, env, &a.v, idx)?;
                    let (sb, db, mb) = i64_eval_elem_ast(c, env, &b.v, idx)?;
                    let mid = c.gates.len();
                    let dims = if da.is_empty() { db.clone() } else { da.clone() };
                    let out_sig = match (&sa, &sb) {
                        (Sig::C(x), Sig::C(y)) => Sig::C(match op {
                            BinOp::Add => x.wrapping_add(*y),
                            BinOp::Sub => x.wrapping_sub(*y),
                            BinOp::And => x & y,
                            _ => x | y,
                        }),
                        _ => {
                            let out = c.block();
                            match op {
                                BinOp::Add => {
                                    i64_copy_sig(c, &sa, &out);
                                    c.add_sig_into(&out, &sb)?;
                                }
                                BinOp::Sub => {
                                    i64_copy_sig(c, &sa, &out);
                                    c.sub_sig_into(&out, &sb)?;
                                }
                                BinOp::And => {
                                    for i in 0..BITS {
                                        c.toffoli_bit(sa.bit(i), sb.bit(i), Bit::W(out[i]))?;
                                    }
                                }
                                _ => {
                                    for i in 0..BITS {
                                        let t = c.fresh();
                                        c.toffoli_bit(sa.bit(i), sb.bit(i), Bit::W(t))?;
                                        i64_copy_bit(c, sa.bit(i), out[i]);
                                        i64_copy_bit(c, sb.bit(i), out[i]);
                                        i64_copy_bit(c, Bit::W(t), out[i]);
                                        c.toffoli_bit(sa.bit(i), sb.bit(i), Bit::W(t))?;
                                    }
                                }
                            }
                            Sig::W(out)
                        }
                    };
                    c.uncompute_range(mb, mid);
                    c.uncompute_range(ma, mb);
                    Ok((out_sig, dims, mark))
                }
                BinOp::Mul => {
                    let (sa, da, ma) = i64_eval_elem_ast(c, env, &a.v, idx)?;
                    let (sb, db, mb) = i64_eval_elem_ast(c, env, &b.v, idx)?;
                    let mid = c.gates.len();
                    let dims = if da.is_empty() { db.clone() } else { da.clone() };
                    let out_sig = match (&sa, &sb) {
                        (Sig::C(x), Sig::C(y)) => Sig::C(x.wrapping_mul(*y)),
                        (Sig::C(x), _) => Sig::W(i64_mul_const(c, &sb, *x as i64)?),
                        (_, Sig::C(y)) => Sig::W(i64_mul_const(c, &sa, *y as i64)?),
                        _ => {
                            return Err(
                                "i64 tensor struct pass: elementwise Mul of two non-const operands is outside the lowering class"
                                    .into(),
                            )
                        }
                    };
                    c.uncompute_range(mb, mid);
                    c.uncompute_range(ma, mb);
                    Ok((out_sig, dims, mark))
                }
                BinOp::Div => {
                    let (sa, da, ma) = i64_eval_elem_ast(c, env, &a.v, idx)?;
                    let (sb, _db, mb) = i64_eval_elem_ast(c, env, &b.v, idx)?;
                    let mid = c.gates.len();
                    let out_sig = match &sb {
                        Sig::C(d) => {
                            let d = *d as i64;
                            if d <= 0 || !(d as u64).is_power_of_two() {
                                return Err(format!(
                                    "i64 tensor struct pass: Div by {d} is outside the lowering class (power-of-two divisors only)"
                                ));
                            }
                            let s = d.trailing_zeros() as usize;
                            let out = c.block();
                            for i in 0..BITS {
                                i64_copy_bit(c, sa.bit((i + s).min(BITS - 1)), out[i]);
                            }
                            Sig::W(out)
                        }
                        _ => {
                            return Err(
                                "i64 tensor struct pass: Div divisor must be a constant".into()
                            )
                        }
                    };
                    c.uncompute_range(mb, mid);
                    c.uncompute_range(ma, mb);
                    Ok((out_sig, da, mark))
                }
                BinOp::MatMul => Err(
                    "i64 tensor struct pass: matmul must be a whole-tensor let/assign RHS".into(),
                ),
                other => Err(format!(
                    "i64 tensor struct pass: operator {other:?} is outside the lowering class"
                )),
            }
        }
        Expr::Call(name, args, named) => {
            if !named.is_empty() || args.len() != 2 {
                return Err(format!(
                    "i64 tensor struct pass: call `{name}` is outside the lowering class"
                ));
            }
            let (sx, dx, mx) = i64_eval_elem_ast(c, env, &args[0].v, idx)?;
            let (ss, _ds, ms) = i64_eval_elem_ast(c, env, &args[1].v, idx)?;
            let mid = c.gates.len();
            let amt = match &ss {
                Sig::C(v) => *v as i64,
                _ => {
                    return Err(format!(
                        "i64 tensor struct pass: `{name}` amount must be a constant"
                    ))
                }
            };
            if !(0..64).contains(&amt) {
                return Err(format!(
                    "i64 tensor struct pass: `{name}` amount {amt} outside 0..64"
                ));
            }
            let s = amt as usize;
            let out = c.block();
            match name.as_str() {
                "shl" => {
                    for i in s..BITS {
                        i64_copy_bit(c, sx.bit(i - s), out[i]);
                    }
                }
                "shr" => {
                    for i in 0..BITS - s {
                        i64_copy_bit(c, sx.bit(i + s), out[i]);
                    }
                }
                other => {
                    return Err(format!(
                        "i64 tensor struct pass: call `{other}` is outside the lowering class"
                    ))
                }
            }
            c.uncompute_range(ms, mid);
            c.uncompute_range(mx, ms);
            Ok((Sig::W(out), dx, mark))
        }
        other => Err(format!(
            "i64 tensor struct pass: {other:?} is outside the lowering class"
        )),
    }
}

/// Materialize matmul subexpressions into fresh env entries so the
/// elementwise evaluator only ever sees plain tensor names there.
/// Returns the rewritten expression; temp blocks are recorded in
/// `temps` with their production ranges for later uncomputation.
fn i64_hoist_matmuls(
    c: &mut Circuit,
    env: &mut HashMap<String, TV>,
    e: &Expr,
    counter: &mut usize,
    temps: &mut Vec<(usize, usize)>,
) -> Result<Expr, String> {
    match e {
        Expr::Bin(BinOp::MatMul, _, _) => {
            let mark = c.gates.len();
            let tv = i64_compute_tensor_ast(c, env, e)?;
            let end = c.gates.len();
            *counter += 1;
            let name = format!("__mm{}", counter);
            temps.push((mark, end));
            env.insert(name.clone(), tv);
            Ok(Expr::Ident(name))
        }
        Expr::Bin(op, a, b) => Ok(Expr::Bin(
            *op,
            Box::new(sp(i64_hoist_matmuls(c, env, &a.v, counter, temps)?, a.line, a.col)),
            Box::new(sp(i64_hoist_matmuls(c, env, &b.v, counter, temps)?, b.line, b.col)),
        )),
        Expr::Call(name, args, named) => {
            let mut na = Vec::with_capacity(args.len());
            for a in args {
                na.push(sp(
                    i64_hoist_matmuls(c, env, &a.v, counter, temps)?,
                    a.line,
                    a.col,
                ));
            }
            Ok(Expr::Call(name.clone(), na, named.clone()))
        }
        Expr::Unary(op, a) => Ok(Expr::Unary(
            *op,
            Box::new(sp(i64_hoist_matmuls(c, env, &a.v, counter, temps)?, a.line, a.col)),
        )),
        other => Ok(other.clone()),
    }
}

fn i64_compute_tensor_ast(
    c: &mut Circuit,
    env: &HashMap<String, TV>,
    e: &Expr,
) -> Result<TV, String> {
    if let Expr::Bin(BinOp::MatMul, a, b) = e {
        let (m, k, mat) = match &a.v {
            Expr::Ident(n) => match env.get(n) {
                Some(TV::C { vals, dims }) if dims.len() == 2 => {
                    (dims[0] as usize, dims[1] as usize, vals.clone())
                }
                _ => {
                    return Err(format!(
                        "i64 tensor struct pass: matmul lhs `{n}` must be a frozen param matrix"
                    ))
                }
            },
            _ => {
                return Err(
                    "i64 tensor struct pass: matmul lhs must be a frozen param tensor".into(),
                )
            }
        };
        let rhs_tv = match &b.v {
            Expr::Ident(n) => env
                .get(n)
                .ok_or_else(|| "i64 tensor struct pass: unbound matmul rhs".to_string())?
                .clone(),
            _ => i64_compute_tensor_ast(c, env, &b.v)?,
        };
        let (bdims, bwires, bconsts): (Vec<i64>, Option<Vec<usize>>, Option<Vec<i64>>) =
            match &rhs_tv {
                TV::W { wires, dims } => (dims.clone(), Some(wires.clone()), None),
                TV::C { vals, dims } => (dims.clone(), None, Some(vals.clone())),
            };
        if bdims.len() != 2 || bdims[0] as usize != k {
            return Err(format!(
                "i64 tensor struct pass: matmul rhs dims {bdims:?} do not contract K={k}"
            ));
        }
        let nn = bdims[1] as usize;
        if let Some(bv) = &bconsts {
            let mut out: Vec<i64> = Vec::with_capacity(m * nn);
            for i in 0..m {
                for j in 0..nn {
                    let mut acc: i64 = 0;
                    for kk in 0..k {
                        acc = acc
                            .checked_add(
                                mat[i * k + kk]
                                    .checked_mul(bv[kk * nn + j])
                                    .ok_or("i64 tensor struct pass: const matmul overflow")?,
                            )
                            .ok_or("i64 tensor struct pass: const matmul overflow")?;
                    }
                    out.push(acc);
                }
            }
            return Ok(TV::C {
                vals: out,
                dims: vec![m as i64, nn as i64],
            });
        }
        let bwires = bwires.unwrap();
        let mut out_wires: Vec<usize> = Vec::with_capacity(m * nn * BITS);
        for i in 0..m {
            for j in 0..nn {
                let acc = c.block();
                for kk in 0..k {
                    let coef = mat[i * k + kk];
                    if coef == 0 {
                        continue;
                    }
                    let src =
                        Sig::W(bwires[(kk * nn + j) * BITS..(kk * nn + j + 1) * BITS].to_vec());
                    let mark = c.gates.len();
                    let term = i64_mul_const(c, &src, coef)?;
                    let add_start = c.gates.len();
                    c.add_sig_into(&acc, &Sig::W(term))?;
                    c.uncompute_range(mark, add_start);
                }
                out_wires.extend(acc);
            }
        }
        return Ok(TV::W {
            wires: out_wires,
            dims: vec![m as i64, nn as i64],
        });
    }
    // Elementwise path: materialize any nested matmuls into temp
    // tensors first, evaluate per element, then uncompute the temps.
    let mut env2 = env.clone();
    let mut temps: Vec<(usize, usize)> = Vec::new();
    let mut counter = 0usize;
    let e2 = i64_hoist_matmuls(c, &mut env2, e, &mut counter, &mut temps)?;
    let dims = ast_dims(&e2, &env2)?;
    let numel: usize = dims.iter().copied().product::<i64>().max(1) as usize;
    let mut out: Vec<usize> = Vec::with_capacity(numel * BITS);
    for _ in 0..numel * BITS {
        out.push(c.fresh());
    }
    for idx in 0..numel {
        let (sig, _d, mark) = i64_eval_elem_ast(c, &env2, &e2, idx)?;
        let copy_start = c.gates.len();
        i64_copy_sig(c, &sig, &out[idx * BITS..(idx + 1) * BITS]);
        c.uncompute_range(mark, copy_start);
    }
    for (m, en) in temps.iter().rev() {
        c.uncompute_range(*m, *en);
    }
    Ok(TV::W { wires: out, dims })
}

fn tensor_struct_emit(
    f: &coyote::ast::HFn,
    structs: &HashMap<String, Vec<(String, HTy)>>,
    ck: &Checked,
) -> FnOut {
    let fail = |e: String| FnOut {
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
        erasure: ErasureStats::default(),
    };
    let run = |f: &coyote::ast::HFn,
               structs: &HashMap<String, Vec<(String, HTy)>>,
               ck: &Checked|
     -> Result<FnOut, String> {
        let host = ck
            .host
            .as_ref()
            .ok_or_else(|| "i64 tensor struct pass: no host program".to_string())?;
        let (state_arg, sname) = match &f.args[0].1.v {
            HTy::Struct(s) => (f.args[0].0.v.clone(), s.clone()),
            other => {
                return Err(format!(
                    "i64 tensor struct pass: state arg is not a struct ({other:?})"
                ))
            }
        };
        let fields = structs
            .get(&sname)
            .ok_or_else(|| format!("i64 tensor struct pass: unknown struct `{sname}`"))?
            .clone();
        let field_dims = |fty: &HTy| -> Result<Vec<i64>, String> {
            match fty {
                HTy::I64 => Ok(vec![]),
                HTy::Tensor(ty) if ty.dt == DType::I64 => {
                    let mut dims = Vec::new();
                    for d in &ty.dims {
                        match d {
                            coyote::ast::Dim::Lit(n) => dims.push(*n),
                            _ => {
                                return Err(
                                    "i64 tensor struct pass: generic dims unsupported".into()
                                )
                            }
                        }
                    }
                    Ok(dims)
                }
                other => Err(format!(
                    "i64 tensor struct pass: field type {other:?} unsupported (i64/tensor only)"
                )),
            }
        };
        let params = i64_load_globals(ck)?;

        let mut c = Circuit::new();
        let mut env: HashMap<String, TV> = HashMap::new();
        for (pn, tv) in &params {
            env.insert(pn.clone(), tv.clone());
        }
        // Wire blocks: state fields first (in decl order), then ctx args.
        let mut inputs: Vec<(String, Vec<usize>)> = Vec::new();
        let mut field_blocks: HashMap<String, Vec<usize>> = HashMap::new();
        let alloc = |c: &mut Circuit, elems: usize| -> Vec<usize> {
            let mut w = Vec::with_capacity(elems * BITS);
            for _ in 0..elems * BITS {
                w.push(c.fresh());
            }
            w
        };
        for (fname, fty) in &fields {
            let dims = field_dims(fty)?;
            let elems: usize = dims.iter().copied().product::<i64>().max(1) as usize;
            let wires = alloc(&mut c, elems);
            let key = format!("{state_arg}.{fname}");
            inputs.push((key.clone(), wires.clone()));
            field_blocks.insert(fname.clone(), wires.clone());
            env.insert(
                key,
                TV::W {
                    wires,
                    dims: dims.clone(),
                },
            );
            let _ = dims;
        }
        for (an, aty) in f.args.iter().skip(1) {
            let dims = field_dims(&aty.v)?;
            let elems: usize = dims.iter().copied().product::<i64>().max(1) as usize;
            let wires = alloc(&mut c, elems);
            inputs.push((an.v.clone(), wires.clone()));
            env.insert(
                an.v.clone(),
                TV::W {
                    wires,
                    dims,
                },
            );
        }
        let io_wires: usize = inputs.iter().map(|(_, w)| w.len()).sum();

        let mut state_vars: HashMap<String, String> = HashMap::new(); // var -> field
        let mut let_stack: Vec<LetRec> = Vec::new();
        let mut outputs: Vec<(String, Vec<usize>)> = Vec::new();
        let mut saw_return = false;
        for stmt in &f.body {
            match &stmt.v {
                Stmt::Let {
                    name,
                    mutable,
                    expr,
                    ..
                } => {
                    let seeded = if *mutable {
                        match &expr.v {
                            Expr::Field(base, fname)
                                if matches!(&base.v, Expr::Ident(s) if *s == state_arg) =>
                            {
                                Some(fname.v.clone())
                            }
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let Some(fname) = seeded {
                        let tv = env
                            .get(&format!("{state_arg}.{fname}"))
                            .ok_or_else(|| {
                                format!(
                                    "i64 tensor struct pass: `{}` has no field `{fname}`",
                                    state_arg
                                )
                            })?
                            .clone();
                        env.insert(name.v.clone(), tv);
                        state_vars.insert(name.v.clone(), fname);
                    } else if *mutable {
                        return Err(format!(
                            "i64 tensor struct pass: state var `{}` must seed from a state field",
                            name.v
                        ));
                    } else if let Expr::Ident(src) = &expr.v {
                        let tv = env.get(src).ok_or_else(|| {
                            format!("i64 tensor struct pass: let `{}` reads unbound `{src}`", name.v)
                        })?.clone();
                        env.insert(name.v.clone(), tv);
                    } else {
                        let mark = c.gates.len();
                        let tv = i64_compute_tensor_ast(&mut c, &env, &expr.v)?;
                        let end = c.gates.len();
                        if let TV::W { wires, .. } = &tv {
                            let_stack.push(LetRec {
                                block: wires.clone(),
                                mark,
                                end,
                            });
                        }
                        env.insert(name.v.clone(), tv);
                    }
                }
                Stmt::Assign { name, op, expr } => {
                    let Some(fname) = state_vars.get(&name.v).cloned() else {
                        return Err(format!(
                            "i64 tensor struct pass: update targets `{}` — not a state var",
                            name.v
                        ));
                    };
                    let block = field_blocks
                        .get(&fname)
                        .ok_or_else(|| "i64 tensor struct pass: state field wires missing".to_string())?
                        .clone();
                    let nelems = block.len() / BITS;
                    match &expr.v {
                        Expr::Bin(BinOp::MatMul, _, _) => {
                            let mark = c.gates.len();
                            let tv = i64_compute_tensor_ast(&mut c, &env, &expr.v)?;
                            let tvw = match &tv {
                                TV::W { wires, .. } => wires.clone(),
                                TV::C { .. } => {
                                    return Err(
                                        "i64 tensor struct pass: const matmul cannot update state".into()
                                    )
                                }
                            };
                            let apply_start = c.gates.len();
                            for idx in 0..nelems {
                                let dst: Vec<usize> =
                                    block[idx * BITS..(idx + 1) * BITS].to_vec();
                                let sig = Sig::W(tvw[idx * BITS..(idx + 1) * BITS].to_vec());
                                i64_apply_op(&mut c, &dst, *op, &sig)?;
                            }
                            c.uncompute_range(mark, apply_start);
                        }
                        _ => {
                            for idx in 0..nelems {
                                let (sig, _d, mark) =
                                    i64_eval_elem_ast(&mut c, &env, &expr.v, idx)?;
                                let apply_start = c.gates.len();
                                let dst: Vec<usize> =
                                    block[idx * BITS..(idx + 1) * BITS].to_vec();
                                i64_apply_op(&mut c, &dst, *op, &sig)?;
                                c.uncompute_range(mark, apply_start);
                            }
                        }
                    }
                }
                Stmt::Return(Some(e)) => {
                    saw_return = true;
                    match &e.v {
                        Expr::StructLit(_, rfields) => {
                            for (fname, fe) in rfields {
                                match &fe.v {
                                    Expr::Ident(var) => {
                                        let tv = env.get(var).ok_or_else(|| {
                                            format!(
                                                "i64 tensor struct pass: return field `{}` reads unbound `{var}`",
                                                fname.v
                                            )
                                        })?;
                                        match tv {
                                            TV::W { wires, .. } => outputs
                                                .push((format!("ret.{}", fname.v), wires.clone())),
                                            TV::C { .. } => {
                                                return Err(format!(
                                                    "i64 tensor struct pass: return field `{}` is const, not a state var",
                                                    fname.v
                                                ))
                                            }
                                        }
                                    }
                                    _ => {
                                        return Err(format!(
                                            "i64 tensor struct pass: return field `{}` is not a plain state var",
                                            fname.v
                                        ))
                                    }
                                }
                            }
                        }
                        _ => {
                            return Err(
                                "i64 tensor struct pass: return must pack the state struct".into(),
                            )
                        }
                    }
                }
                other => {
                    return Err(format!(
                        "i64 tensor struct pass: unsupported statement {other:?}"
                    ))
                }
            }
        }
        if !saw_return {
            return Err("i64 tensor struct pass: no struct return found".into());
        }

        let state_blocks: Vec<(String, Vec<usize>)> = fields
            .iter()
            .map(|(fname, _)| (fname.clone(), field_blocks[fname].clone()))
            .collect();
        let mut observable: HashSet<usize> = HashSet::new();
        for (_, b) in inputs.iter().chain(state_blocks.iter()).chain(outputs.iter()) {
            observable.extend(b.iter().copied());
        }
        for r in let_stack.into_iter().rev() {
            if r.block.iter().any(|w| observable.contains(w)) {
                continue;
            }
            c.uncompute_range(r.mark, r.end);
        }

        // Verify against the VM: sample small ints, run forward through
        // the host VM, compare gate-simulated state lanes bit-exactly,
        // and require a clean reverse restoration with zero garbage.
        let si = host
            .structs
            .iter()
            .position(|(n, _)| *n == sname)
            .ok_or_else(|| format!("i64 tensor struct pass: struct `{sname}` not in host program"))?;
        let mut vm = coyote::vm::Vm::new(host, Vec::new(), "rev_emit_struct")
            .map_err(|e| format!("i64 tensor struct pass: vm build: {e}"))?;
        let mut garbage_max = 0usize;
        for seed in 0..ROUNDS {
            let mut sample: HashMap<String, Vec<i64>> = HashMap::new();
            let mut scalar_samples: HashMap<String, i64> = HashMap::new();
            let mut counter = 0u64;
            let synth = |counter: &mut u64| -> i64 {
                *counter += 1;
                (mix((seed as u64) + 1, *counter) % 8193) as i64 - 4096
            };
            for (fname, _fty) in &fields {
                let elems = field_blocks[fname].len() / BITS;
                let vals: Vec<i64> = (0..elems).map(|_| synth(&mut counter)).collect();
                sample.insert(fname.clone(), vals);
            }
            for (an, _aty) in f.args.iter().skip(1) {
                scalar_samples.insert(an.v.clone(), synth(&mut counter));
            }
            // Build sampled args for the VM.
            let mut vm_args: Vec<coyote::vm::Val> = Vec::new();
            let mut field_vals: Vec<coyote::vm::Val> = Vec::new();
            for (fname, fty) in &fields {
                let dims = field_dims(fty)?;
                let vals = &sample[fname];
                let lanes: Vec<f32> = vals.iter().map(|&v| v as f32).collect();
                field_vals.push(vm.alloc_tensor_dt(
                    coyote::typeck::CTy {
                        dt: DType::I64,
                        dims,
                    },
                    lanes,
                ));
            }
            vm_args.push(coyote::vm::Val::St(
                si as u32,
                std::rc::Rc::new(std::cell::RefCell::new(field_vals)),
            ));
            for (an, aty) in f.args.iter().skip(1) {
                match &aty.v {
                    HTy::I64 => {
                        vm_args.push(coyote::vm::Val::I(scalar_samples[&an.v]));
                    }
                    HTy::Tensor(ty) => {
                        let dims = field_dims(&aty.v)?;
                        let elems: usize =
                            dims.iter().copied().product::<i64>().max(1) as usize;
                        let lanes: Vec<f32> =
                            (0..elems).map(|_| synth(&mut counter) as f32).collect();
                        vm_args.push(vm.alloc_tensor_dt(
                            coyote::typeck::CTy {
                                dt: DType::I64,
                                dims,
                            },
                            lanes,
                        ));
                        let _ = ty;
                    }
                    other => {
                        return Err(format!(
                            "i64 tensor struct pass: ctx arg `{}` type {other:?} unsupported",
                            an.v
                        ))
                    }
                }
            }
            let out = vm
                .call_fn(&f.name, vm_args)
                .map_err(|e| format!("i64 tensor struct pass: vm forward: {e}"))?;
            let out_fields = match &out {
                coyote::vm::Val::St(_, fields) => fields.borrow().clone(),
                _ => return Err("i64 tensor struct pass: vm output is not a struct".into()),
            };

            // Seed wires from the same samples and simulate.
            let mut w = vec![false; c.n_wires];
            for (fname, block) in &field_blocks {
                for (i, &v) in sample[fname].iter().enumerate() {
                    let bits = v as u64;
                    for b in 0..BITS {
                        w[block[i * BITS + b]] = ((bits >> b) & 1) != 0;
                    }
                }
            }
            for (an, block) in inputs.iter().skip(fields.len()) {
                let v = scalar_samples.get(an).copied().unwrap_or(0) as u64;
                for b in 0..BITS {
                    if b < block.len() {
                        w[block[b]] = ((v >> b) & 1) != 0;
                    }
                }
            }
            let seed_state = w.clone();
            for g in &c.gates {
                g.apply(&mut w);
            }
            let mut back = w.clone();
            for g in c.gates.iter().rev() {
                g.apply(&mut back);
            }
            if back != seed_state {
                return Err(format!(
                    "i64 tensor struct pass: reverse gate list did not restore the wire state in `{}` (round {seed})",
                    f.name
                ));
            }
            // Compare each field block against the VM output lanes.
            for (fi, (fname, _fty)) in fields.iter().enumerate() {
                let block = &field_blocks[fname];
                let ov = &out_fields[fi];
                let lanes = match ov {
                    coyote::vm::Val::T(h) => vm
                        .tensor_slice(*h)
                        .ok_or_else(|| "i64 tensor struct pass: bad output tensor".to_string())?
                        .to_vec(),
                    coyote::vm::Val::I(v) => vec![*v as f32],
                    _ => {
                        return Err(format!(
                            "i64 tensor struct pass: output field `{fname}` is not a tensor/scalar"
                        ))
                    }
                };
                for (i, &want_f) in lanes.iter().enumerate() {
                    if want_f.fract() != 0.0 {
                        return Err(format!(
                            "i64 tensor struct pass: vm lane non-integral in `{fname}`"
                        ));
                    }
                    let mut got: u64 = 0;
                    for b in 0..BITS {
                        if w[block[i * BITS + b]] {
                            got |= 1u64 << b;
                        }
                    }
                    if got as i64 != want_f as i64 {
                        return Err(format!(
                            "i64 tensor struct pass: netlist mismatch field `{fname}` lane {i} round {seed} in `{}`: gate={} eval={}",
                            f.name,
                            got as i64,
                            want_f as i64
                        ));
                    }
                }
            }
            let garbage = w
                .iter()
                .enumerate()
                .filter(|(i, bit)| **bit && !observable.contains(i))
                .count();
            garbage_max = garbage_max.max(garbage);
            if garbage_max > 0 {
                return Err(format!(
                    "i64 tensor struct pass: `{}` leaves {garbage_max} garbage wires at forward exit",
                    f.name
                ));
            }
        }

        let gates_json: Vec<Value> = c.gates.iter().map(|g| g.json()).collect();
        let netlist_sha256 =
            coyote::lower::sha256_hex(serde_json::to_string(&gates_json).unwrap().as_bytes());
        let (n_not, n_cnot, n_tof) = gate_counts(&c);
        let erasure = ErasureStats {
            wires: c.n_wires,
            input_bits: io_wires,
            ancilla_bits: c.n_wires.saturating_sub(io_wires),
            garbage_bits_max: garbage_max,
            garbage_bits_avg: garbage_max as f64,
            ancilla_sets_avg: 0.0,
            ancilla_clears_avg: 0.0,
            ancilla_sets_max: 0,
            ancilla_clears_max: 0,
            landauer_floor_joules: 0.0,
        };
        let io_json: Vec<Value> = inputs
            .iter()
            .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": BITS, "lanes": b.len() / BITS}))
            .collect();
        let state_json: Vec<Value> = state_blocks
            .iter()
            .map(|(n, b)| json!({"name": n, "wire": b[0], "bits": BITS, "lanes": b.len() / BITS}))
            .collect();
        Ok(FnOut {
            held: true,
            supported: true,
            error: None,
            json: json!({
                "name": f.name.clone(),
                "supported": true,
                "stratum": "tensor",
                "dtype": "i64",
                "inputs": io_json,
                "state": state_json,
                "outputs": state_json,
                "wires": c.n_wires,
                "ancilla": c.n_wires.saturating_sub(io_wires),
                "bits_per_elem": BITS,
                "gates": gates_json.len(),
                "gate_counts": {"not": n_not, "cnot": n_cnot, "toffoli": n_tof},
                "netlist_sha256": netlist_sha256,
                "roundtrips": ROUNDS,
                "verified": true,
                "erasure": {
                    "input_bits": erasure.input_bits,
                    "ancilla_bits": erasure.ancilla_bits,
                    "garbage_bits_max": garbage_max,
                    "garbage_bits_avg": round3(erasure.garbage_bits_avg),
                    "ancilla_sets_avg": 0.0,
                    "ancilla_clears_avg": 0.0,
                    "ancilla_sets_max": 0,
                    "ancilla_clears_max": 0,
                    "landauer_floor_joules": 0.0,
                    "temperature_k": LANDAUER_TEMPERATURE_K,
                    "note": "garbage = ancillas left set at forward exit; uncompute is free, erasure costs kT ln2 per bit",
                },
                "gates_ir": gates_json,
            }),
            name: f.name.clone(),
            gates: c.gates.len(),
            netlist_sha256,
            erasure,
        })
    };
    match run(f, structs, ck) {
        Ok(o) => o,
        Err(e) => fail(e),
    }
}

fn is_tensor_struct_state(
    f: &coyote::ast::HFn,
    structs: &HashMap<String, Vec<(String, HTy)>>,
) -> bool {
    let Some((_, aty)) = f.args.first() else {
        return false;
    };
    let HTy::Struct(sname) = &aty.v else {
        return false;
    };
    match structs.get(sname) {
        Some(fields) => fields
            .iter()
            .any(|(_, t)| matches!(t, HTy::Tensor(ty) if ty.dt == DType::I64)),
        None => false,
    }
}

fn tensor_emit_one(
    name: &str,
    tp: &TProgram,
) -> Result<FnOut, String> {
    if let Some((_, _, sty)) = tp.ios.first() {
        if sty.dt == DType::I64 {
            return tensor_emit_i64(name, tp);
        }
    }
    let Some(state_io) = tp.ios.first() else {
        return Err("tensor rev fn has no io ports".into());
    };
    let state_port = state_io.0.clone();
    let n: usize = state_io.2.dims.iter().copied().product::<i64>().max(1) as usize;
    let block = n * TENSOR_BITS;

    // Wire map: the state thread then every context argument, each a
    // contiguous block of `block` wires.
    let mut wire_of: HashMap<String, Vec<usize>> = HashMap::new();
    let mut n_wires = 0usize;
    for (port, _, ty) in &tp.ios {
        let m: usize = ty.dims.iter().copied().product::<i64>().max(1) as usize;
        let len = m * TENSOR_BITS;
        wire_of.insert(port.clone(), (n_wires..n_wires + len).collect());
        n_wires += len;
    }

    // Pure `let` aliases: name -> the ctx/let it names.
    let mut aliases: HashMap<String, String> = HashMap::new();
    for (port, _, _) in &tp.ios {
        aliases.insert(port.clone(), port.clone());
    }

    // The state thread is `var v = st`: the single mutable binding,
    // seeded by identity from the state argument. Its updates write the
    // state argument's own wire block — the input is consumed into the
    // output, exactly as on the host stratum.
    let state_name = tp
        .body
        .iter()
        .find_map(|s| match s {
            TStmt::Let { name, expr } => match &expr.e {
                TExpr::Ident(src) if *src == state_port => Some(name.clone()),
                _ => None,
            },
            _ => None,
        })
        .ok_or_else(|| {
            format!("tensor pass: `{name}` has no `var v = {state_port}` state thread")
        })?;
    aliases.insert(state_name.clone(), state_port.clone());

    let mut c = Circuit::new();
    c.n_wires = n_wires;

    for stmt in &tp.body {
        match stmt {
            TStmt::Let { name, expr } => {
                if let TExpr::Ident(src) = &expr.e {
                    let target = aliases.get(src).cloned().unwrap_or_else(|| src.clone());
                    if !wire_of.contains_key(&target) {
                        return Err(format!(
                            "tensor pass: let `{name}` reads `{src}`, which is not a context block"
                        ));
                    }
                    aliases.insert(name.clone(), target);
                }
                // A `let` that is not a plain alias has no gate lowering
                // on this rung; it is only legal if nothing uses it as a
                // mask, which the assign arm below enforces.
            }
            TStmt::Assign { name, op, expr } => {
                if name != &state_name {
                    return Err(format!(
                        "tensor pass: update targets `{name}`, not the state thread `{state_port}`"
                    ));
                }
                if !matches!(op, AssignOp::Xor) {
                    return Err(format!(
                        "tensor pass: `{name}` update is `{op:?}`, outside the xor-coupling class"
                    ));
                }
                let Some(src) = tensor_alias(expr, &aliases) else {
                    return Err(
                        "tensor pass: xor RHS is not a context alias (arithmetic is outside the exact class)"
                            .into(),
                    );
                };
                let Some(dst) = wire_of.get(&state_port) else {
                    return Err("tensor pass: state wires missing".into());
                };
                let Some(from) = wire_of.get(&src) else {
                    return Err(format!("tensor pass: mask `{src}` has no wires"));
                };
                for i in 0..block.min(dst.len()).min(from.len()) {
                    c.gates.push(Gate::Cnot {
                        c: from[i],
                        t: dst[i],
                    });
                }
            }
            TStmt::Swap { .. } => {
                return Err("tensor pass: `<=>` needs two state threads — v1 has one".into());
            }
            other => {
                return Err(format!(
                    "tensor pass: unsupported statement on the tensor rung: {other:?}"
                ));
            }
        }
    }

    // Verify forward equivalence against the reference evaluator, and
    // measure garbage (wires that are neither inputs nor the state).
    let state_wires: HashSet<usize> = wire_of[&state_port].iter().copied().collect();
    let mut garbage_max = 0usize;
    for seed in 0..ROUNDS {
        let mut inputs: HashMap<String, Vec<f32>> = HashMap::new();
        for (port, _, ty) in &tp.ios {
            let m: usize = ty.dims.iter().copied().product::<i64>().max(1) as usize;
            let vals: Vec<f32> = (0..m)
                .map(|i| f32::from_bits(mix((seed as u64) + 1, (i as u64) + 1) as u32))
                .collect();
            inputs.insert(port.clone(), vals);
        }
        let mut ev = Evaluator::new(tp);
        let expected = ev
            .run(&inputs)
            .map_err(|d| format!("tensor evaluator failed: {d}"))?;

        // Seed the wire vector from the same inputs.
        let mut w = vec![false; n_wires];
        for (port, wires) in &wire_of {
            let vals = &inputs[port];
            for (i, &v) in vals.iter().enumerate() {
                let bits = v.to_bits();
                for b in 0..TENSOR_BITS.min(wires.len() - i * TENSOR_BITS) {
                    w[wires[i * TENSOR_BITS + b]] = ((bits >> b) & 1) != 0;
                }
            }
        }
        let seed_state = w.clone();
        for g in &c.gates {
            g.apply(&mut w);
        }
        // The inverse is the reverse gate list. Run it and require every
        // wire to return to its seeded value — a gate-level proof that
        // uncomputing is exact, not a claim.
        let mut back = w.clone();
        for g in c.gates.iter().rev() {
            g.apply(&mut back);
        }
        if back != seed_state {
            return Err(format!(
                "tensor pass: reverse gate list did not restore the wire state in `{name}` (round {seed})"
            ));
        }
        // Compare the state output to the evaluator's return.
        let got_wires = &wire_of[&state_port];
        let lanes = expected.len().min(n);
        for i in 0..lanes {
            let mut got = 0u32;
            for b in 0..TENSOR_BITS {
                if w[got_wires[i * TENSOR_BITS + b]] {
                    got |= 1u32 << b;
                }
            }
            let want = expected[i].to_bits();
            if got != want {
                return Err(format!(
                    "tensor pass: netlist mismatch lane {i} round {seed} in `{name}`: gate={got:#010x} eval={want:#010x}"
                ));
            }
        }
        let garbage = w
            .iter()
            .enumerate()
            .filter(|(i, bit)| **bit && !state_wires.contains(i) && !is_input_wire(*i, &wire_of))
            .count();
        garbage_max = garbage_max.max(garbage);
    }

    let gates_json: Vec<Value> = c.gates.iter().map(|g| g.json()).collect();
    let netlist_sha256 =
        coyote::lower::sha256_hex(serde_json::to_string(&gates_json).unwrap().as_bytes());
    let (n_not, n_cnot, n_tof) = gate_counts(&c);
    let erasure = ErasureStats {
        wires: n_wires,
        input_bits: n_wires,
        ancilla_bits: 0,
        garbage_bits_max: garbage_max,
        garbage_bits_avg: garbage_max as f64,
        ancilla_sets_avg: 0.0,
        ancilla_clears_avg: 0.0,
        ancilla_sets_max: 0,
        ancilla_clears_max: 0,
        landauer_floor_joules: garbage_max as f64 * K_B * LANDAUER_TEMPERATURE_K * std::f64::consts::LN_2,
    };
    let io_json: Vec<Value> = tp
        .ios
        .iter()
        .map(|(port, _, ty)| {
            let m: usize = ty.dims.iter().copied().product::<i64>().max(1) as usize;
            json!({"name": port, "wire": wire_of[port][0], "bits": TENSOR_BITS, "lanes": m})
        })
        .collect();

    Ok(FnOut {
        held: true,
        supported: true,
        error: None,
        json: json!({
            "name": name,
            "supported": true,
            "stratum": "tensor",
            "inputs": io_json,
            "state": [json!({"name": state_port, "wire": wire_of[&state_port][0], "bits": TENSOR_BITS, "lanes": n})],
            "outputs": [json!({"name": state_port, "wire": wire_of[&state_port][0], "bits": TENSOR_BITS, "lanes": n})],
            "wires": n_wires,
            "ancilla": 0,
            "bits_per_elem": TENSOR_BITS,
            "lanes": n,
            "gates": gates_json.len(),
            "gate_counts": {"not": n_not, "cnot": n_cnot, "toffoli": n_tof},
            "netlist_sha256": netlist_sha256,
            "roundtrips": ROUNDS,
            "verified": true,
            "erasure": {
                "input_bits": erasure.input_bits,
                "ancilla_bits": 0,
                "garbage_bits_max": garbage_max,
                "garbage_bits_avg": round3(erasure.garbage_bits_avg),
                "ancilla_sets_avg": 0.0,
                "ancilla_clears_avg": 0.0,
                "ancilla_sets_max": 0,
                "ancilla_clears_max": 0,
                "landauer_floor_joules": erasure.landauer_floor_joules,
                "temperature_k": LANDAUER_TEMPERATURE_K,
                "note": "garbage = ancillas left set at forward exit; uncompute is free, erasure costs kT ln2 per bit",
            },
            "gates_ir": gates_json,
        }),
        name: name.to_string(),
        gates: c.gates.len(),
        netlist_sha256,
        erasure,
    })
}

fn is_input_wire(wire: usize, wire_of: &HashMap<String, Vec<usize>>) -> bool {
    wire_of.values().any(|b| b.contains(&wire))
}

/// Lower every tensor `rev fn` in the checked program. The derived
/// `{name}_inv` programs are skipped: the inverse is the reverse gate
/// list of the forward function, which the harness checks by reversal.
pub(crate) fn tensor_emit_all(ck: &Checked) -> (Vec<FnOut>, bool) {
    let mut outs = Vec::new();
    let mut held = true;
    for (name, tp) in &ck.ane {
        if name.ends_with("_inv") {
            continue;
        }
        // Only tensor `rev fn` programs are eligible: target Rev and the
        // argument is a tensor (has dims). A `rev host fn` never appears
        // in `ck.ane`, so anything here with dims is a tensor rev fn.
        let is_tensor_rev = tp.target == Target::Rev
            && tp.ios.first().map(|(_, _, ty)| !ty.dims.is_empty()).unwrap_or(false);
        if !is_tensor_rev {
            continue;
        }
        match tensor_emit_one(name, tp) {
            Ok(o) => {
                held &= o.held;
                outs.push(o);
            }
            Err(e) => {
                held = false;
                outs.push(FnOut {
                    held: false,
                    supported: false,
                    error: Some(e.clone()),
                    json: json!({
                        "name": name,
                        "stratum": "tensor",
                        "supported": false,
                        "verified": false,
                        "gates": 0,
                        "error": e,
                    }),
                    name: name.clone(),
                    gates: 0,
                    netlist_sha256: String::new(),
                    erasure: ErasureStats::default(),
                });
            }
        }
    }
    (outs, held)
}

/// The lowered netlists (with `gates_ir`) for the encrypted stratum.
/// Unsupported functions are included with `supported: false`; the
/// caller decides whether that is fatal.
pub(crate) fn netlists(ast: &coyote::ast::Program) -> Vec<Value> {
    emit_all(ast, None).0.into_iter().map(|o| o.json).collect()
}

/// Emit the netlist of the compiler-derived inverse `f_inv` for `f`
/// through the same lowering used for forward functions. The proof layer
/// keeps this helper for downstream diagnostics; the stored proof artifacts
/// certify only the two theorems they actually check.
#[allow(dead_code)]
pub(crate) fn inverse_netlist(ast: &coyote::ast::Program, f: &HFn) -> Result<Value, String> {
    let structs = struct_map(ast);
    let rev = host_rev_fns(ast);
    let field_names: HashMap<String, Vec<String>> = structs
        .iter()
        .map(|(k, v)| (k.clone(), v.iter().map(|(n, _)| n.clone()).collect()))
        .collect();
    let mut fns: HashMap<String, HFn> = rev.iter().map(|g| (g.name.clone(), (*g).clone())).collect();
    for g in &rev {
        if let Some(inv) = coyote::rev_lower::inverse_hfn(g, &field_names) {
            fns.insert(inv.name.clone(), inv);
        }
    }
    let inv = coyote::rev_lower::inverse_hfn(f, &field_names)
        .ok_or_else(|| "rev_emit: cannot derive inverse for netlist".to_string())?;
    let o = emit_fn(&inv, &structs, &fns, None);
    if !o.supported {
        return Err(format!(
            "rev_emit: inverse `{}` not supported: {}",
            inv.name,
            o.error.unwrap_or_default()
        ));
    }
    Ok(o.json)
}

/// The lowered tensor-stratum netlists (with `gates_ir`) for every
/// `rev fn` in a checked program. `revscale` runs these gate lists
/// directly at scale; the shapes are identical to `rev_emit --tensor`.
pub(crate) fn tensor_netlists(ck: &Checked) -> Vec<Value> {
    tensor_emit_all(ck).0.into_iter().map(|o| o.json).collect()
}

/// `certify` uses this to add a gate-level claim to the certificate.
/// When a checked program is supplied, tensor `rev fn`s are lowered on
/// the same claim as the host-stratum functions.
pub(crate) fn gate_claim_with(
    ast: &coyote::ast::Program,
    ck: Option<&Checked>,
) -> (bool, Value) {
    let (mut outs, mut held) = emit_all(ast, ck);
    if let Some(ck) = ck {
        let (touts, theld) = tensor_emit_all(ck);
        outs.extend(touts);
        held &= theld;
    }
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
                "garbage_bits": o.erasure.garbage_bits_max,
                "landauer_floor_joules": o.erasure.landauer_floor_joules,
            })
        })
        .collect();
    let total: usize = outs.iter().map(|o| o.gates).sum();
    let supported = outs.iter().filter(|o| o.supported).count();
    let unsupported = outs.len().saturating_sub(supported);
    let garbage: usize = outs
        .iter()
        .filter(|o| o.supported)
        .map(|o| o.erasure.garbage_bits_max)
        .sum();
    let landauer: f64 = outs
        .iter()
        .filter(|o| o.supported)
        .map(|o| o.erasure.landauer_floor_joules)
        .sum();
    (
        held,
        json!({
            "held": held,
            "functions": functions,
            "supported": supported,
            "unsupported": unsupported,
            "gates": total,
            "erasure": {
                "garbage_bits": garbage,
                "landauer_floor_joules": landauer,
                "temperature_k": LANDAUER_TEMPERATURE_K,
                "note": "uncompute is free; floor applies only to residual ancilla garbage at forward exit",
            },
        }),
    )
}

/// Backwards-compatible entry point: host stratum only.
pub(crate) fn gate_claim(ast: &coyote::ast::Program) -> (bool, Value) {
    gate_claim_with(ast, None)
}

pub(crate) fn parse_file(file: &Path) -> Result<coyote::ast::Program, String> {
    let (_src, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
    // typecheck first: the gate pass assumes the revck discipline has
    // been applied. A program that does not compile must not emit.
    coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
    Ok(ast)
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!(
            "usage: coyote-apple rev_emit <file.cy> [-o netlist.json] [--json] [--tensor] [--verilog f.v]"
        );
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let tensor = args.iter().any(|a| a == "--tensor");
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
    let ck = match coyote::typeck::check_all(&ast) {
        Ok(ck) => ck,
        Err(d) => {
            eprintln!("✗ {d}");
            return Err(1);
        }
    };
    let (outs, hard_held) = {
        let (mut outs, held) = emit_all(&ast, Some(&ck));
        if tensor {
            let (touts, theld) = tensor_emit_all(&ck);
            outs.extend(touts);
            (outs, held && theld)
        } else {
            (outs, held)
        }
    };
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
                "  {} {} gates={} garbage={} landauer={:.3e}J sha256={}",
                if o.held { "✓" } else { "✗" },
                o.name,
                o.gates,
                o.erasure.garbage_bits_max,
                o.erasure.landauer_floor_joules,
                &o.netlist_sha256[..16.min(o.netlist_sha256.len())]
            );
        }
    }

    // thermodynamic contract — a `// @budget` in the source is a
    // checked bound, not a comment. A violation fails the emit even
    // when the gate roundtrip itself holds.
    let budget_fail = match std::fs::read_to_string(file) {
        Ok(src) => match crate::therm::parse(&src) {
            Ok(b) if !b.is_empty() => match crate::therm::check_source(&src, &ast) {
                Ok((bh, claim)) => {
                    if !json_out {
                        if bh {
                            println!("  ✓ therm budget held");
                        } else {
                            eprintln!("✗ rev_emit — thermodynamic budget violated");
                            if let Some(vs) = claim["violations"].as_array() {
                                for v in vs {
                                    eprintln!("  {v}");
                                }
                            }
                        }
                    }
                    !bh
                }
                Err(e) => {
                    eprintln!("✗ rev_emit — therm: {e}");
                    true
                }
            },
            Ok(_) => false,
            Err(e) => {
                eprintln!("✗ rev_emit — therm: {e}");
                true
            }
        },
        Err(_) => false,
    };

    if budget_fail {
        Err(1)
    } else if held {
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
        emit_all(&ast, None)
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
        let e = &outs[0].erasure;
        assert!(e.ancilla_bits > 0);
        assert_eq!(
            e.garbage_bits_max, 0,
            "the clean adder and in-place updates leave no garbage"
        );
        assert_eq!(e.landauer_floor_joules, 0.0);
        assert_eq!(e.wires, outs[0].json["wires"].as_u64().unwrap() as usize);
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

    #[test]
    fn lowers_rev_if_and_signed_predicates() {
        let (outs, held) = emit(
            r#"
            struct P { x: i64, y: i64 }
            rev host fn pick(st: P, k: i64) -> P {
                var x = st.x;
                var y = st.y;
                if k < 0 {
                    x += y;
                    x ^= rotl(y, 7);
                } else {
                    y -= x;
                    y ^= ror(x, 11);
                } fi (k < 0);
                if x != y {
                    x ^= 1515870810;
                } else {
                    y += 3;
                } fi (x != y);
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
    fn rev_if_assertion_must_identify_the_branch() {
        let (outs, _) = emit(
            r#"
            struct P { x: i64 }
            rev host fn bad(st: P, k: i64) -> P {
                var x = st.x;
                if bitand(k, 1) == 1 {
                    x += 5;
                } else {
                    x -= 5;
                } fi (bitand(k, 1) == 0);
                return P { x: x };
            }
            "#,
        );
        assert_eq!(outs.len(), 1);
        assert!(!outs[0].held);
        assert!(outs[0].supported);
        assert!(
            outs[0].error.as_deref().unwrap_or("").contains("assertion"),
            "expected assertion diagnostic, got {:?}",
            outs[0].error
        );
    }

    #[test]
    fn clean_fi_lowering_leaves_no_garbage() {
        // the predicate reads only the context input, so both branches are
        // applied under the test control and no state copies are made.
        let (outs, held) = emit(
            r#"
            struct P { x: i64, y: i64 }
            rev host fn f(st: P, k: i64) -> P {
                var x = st.x;
                var y = st.y;
                if bitand(k, 1) == 1 {
                    x += y;
                    y ^= 1515870810;
                } else {
                    y -= x;
                    x ^= 252645135;
                } fi (bitand(k, 1) == 1);
                return P { x: x, y: y };
            }
            "#,
        );
        assert!(held);
        let e = &outs[0].erasure;
        assert_eq!(
            e.garbage_bits_max, 0,
            "controlled-branch fi must leave no residual garbage"
        );
        assert_eq!(e.landauer_floor_joules, 0.0);
        assert_eq!(e.ancilla_sets_avg, e.ancilla_clears_avg);
    }

    #[test]
    fn lowers_forward_and_uncall_composition() {
        let (outs, held) = emit(
            r#"
            rev host fn mix(st: i64, k: i64) -> i64 {
                var v = st;
                v += k;
                v ^= rotl(k, 7);
                return v;
            }
            rev host fn outer(st: i64, k: i64) -> i64 {
                var v = st;
                v = mix(v, k);
                v ^= 99;
                v = uncall mix(v, k);
                v = mix(v, 9);
                v = uncall mix(v, 11);
                v += k;
                return v;
            }
            "#,
        );
        assert_eq!(outs.len(), 2);
        assert!(held, "composition roundtrip should hold");
        let outer = outs.iter().find(|o| o.name == "outer").unwrap();
        assert!(outer.supported);
        assert!(outer.held);
        assert!(outer.gates > 0);
        assert_eq!(outer.json["verified"], json!(true));
    }

    #[test]
    fn composition_handles_fi_and_pure_lets_in_callee() {
        // the `fi` predicate is context-only, so the assertion stays true
        // after the branch — a valid reversible conditional.
        let (outs, held) = emit(
            r#"
            rev host fn round_fn(st: i64, k: i64) -> i64 {
                var v = st;
                let s = rotl(k, 13);
                v += s;
                if bitand(k, 1) == 1 {
                    v ^= s;
                    v += 3;
                } else {
                    v -= 1;
                    v ^= ror(s, 5);
                } fi (bitand(k, 1) == 1);
                return v;
            }
            rev host fn twice(st: i64, k: i64) -> i64 {
                var v = st;
                v = round_fn(v, k);
                v = uncall round_fn(v, k);
                return v;
            }
            "#,
        );
        assert!(held);
        let twice = outs.iter().find(|o| o.name == "twice").unwrap();
        assert!(twice.held && twice.gates > 0);
    }

    #[test]
    fn rejects_recursive_composition() {
        let (outs, _) = emit(
            r#"
            rev host fn loopf(st: i64, k: i64) -> i64 {
                var v = st;
                v = loopf(v, k);
                return v;
            }
            "#,
        );
        assert_eq!(outs.len(), 1);
        assert!(!outs[0].supported);
        assert!(
            outs[0].error.as_deref().unwrap_or("").contains("recursive"),
            "expected recursion diagnostic, got {:?}",
            outs[0].error
        );
    }

    #[test]
    fn erasure_churn_invariant_holds() {
        // over one forward pass ancillas start at zero, so
        // sets - clears must equal the residual garbage exactly.
        let (outs, held) = emit(
            r#"
            struct P { x: i64, y: i64 }
            rev host fn f(st: P, k: i64) -> P {
                var x = st.x;
                var y = st.y;
                x += k;
                y ^= rotl(x, 5);
                x -= bitand(y, 255);
                return P { x: x, y: y };
            }
            "#,
        );
        assert!(held);
        let e = &outs[0].erasure;
        assert!(e.ancilla_bits > 0);
        let diff = e.ancilla_sets_avg - e.ancilla_clears_avg;
        assert!(
            (diff - e.garbage_bits_avg).abs() < 0.01,
            "sets-clears={diff} != garbage_avg={}",
            e.garbage_bits_avg
        );
        assert!(e.garbage_bits_max as f64 + 0.001 >= e.garbage_bits_avg);
    }

    #[test]
    fn erasure_is_zero_for_ancilla_clean_networks() {
        // XOR against context and a swap leave nothing dirty: any
        // scratch born for a compound RHS is uncomputed, so the
        // Landauer floor is 0 even though wire allocation is non-zero.
        let (outs, held) = emit(
            r#"
            struct P { x: i64, y: i64 }
            rev host fn f(st: P, k: i64) -> P {
                var x = st.x;
                var y = st.y;
                x ^= k;
                x <=> y;
                y ^= ror(k, 9);
                return P { x: x, y: y };
            }
            "#,
        );
        assert!(held);
        let e = &outs[0].erasure;
        assert_eq!(e.garbage_bits_max, 0, "no residual ancilla garbage");
        assert_eq!(e.garbage_bits_avg, 0.0);
        assert_eq!(e.landauer_floor_joules, 0.0);
        assert_eq!(e.ancilla_sets_avg, e.ancilla_clears_avg);
        assert_eq!(e.ancilla_bits % BITS, 0);
    }

    #[test]
    fn erasure_reports_outlive_inverse_in_certificate() {
        // the gate claim aggregates residual garbage and its Landauer
        // floor so `certify` can carry the thermodynamic bound. the clean
        // adder carries no carries, so the bound is exactly zero.
        let ast = coyote::parser::parse(
            r#"
            rev host fn f(st: i64, k: i64) -> i64 {
                var v = st;
                v += k;
                return v;
            }
            "#,
        )
        .expect("parse");
        let (held, claim) = gate_claim(&ast);
        assert!(held);
        assert_eq!(claim["erasure"]["garbage_bits"], json!(0));
        assert_eq!(claim["erasure"]["landauer_floor_joules"], json!(0.0));
        assert_eq!(claim["erasure"]["temperature_k"], json!(300.0));
    }

    #[test]
    fn lowers_tensor_rev_fn_to_cnots_with_zero_garbage() {
        // a tensor `rev fn` whose body is a sequence of `v ^= <ctx alias>`
        // lowers to one CNOT column per lane per xor block. 32 bits per
        // element (the evaluator stores f32), no ancillas, 0 garbage, 0 J,
        // and the reversed gate list restores every wire.
        let ast = coyote::parser::parse(
            r#"
            rev fn keystream(st: f16[8], k: f16[8], n: f16[8]) -> f16[8] {
                var v = st;
                let a = k;
                let b = n;
                v ^= a;
                v ^= b;
                v ^= a;
                v
            }
            host fn main() -> i64 {
                let x = zeros(8);
                let k = onehot(0, 8);
                let n = onehot(1, 8);
                let y = keystream(x, k, n);
                let r = keystream_inv(y, k, n);
                return argmax(r);
            }
            "#,
        )
        .expect("parse");
        let ck = coyote::typeck::check_all(&ast).expect("typecheck");
        let (held, claim) = gate_claim_with(&ast, Some(&ck));
        assert!(held, "tensor gate roundtrip should hold");
        assert_eq!(claim["held"], json!(true));
        let fns = claim["functions"].as_array().expect("functions");
        let f = fns
            .iter()
            .find(|f| f["name"] == json!("keystream"))
            .expect("keystream lowered");
        assert_eq!(f["supported"], json!(true));
        assert_eq!(f["verified"], json!(true));
        // 8 lanes × 32 bits × 3 xor blocks = 768 CNOTs, zero ancillas.
        assert_eq!(f["gates"], json!(8 * 32 * 3));
        assert_eq!(f["garbage_bits"], json!(0));
        assert_eq!(f["landauer_floor_joules"], json!(0.0));
        assert_eq!(claim["erasure"]["garbage_bits"], json!(0));
        assert_eq!(claim["erasure"]["landauer_floor_joules"], json!(0.0));
        // the derived inverse must NOT appear as its own netlist entry.
        assert!(
            fns.iter().all(|g| g["name"] != json!("keystream_inv")),
            "inverse should be the reversed gate list, not a separate function"
        );
    }

    #[test]
    fn rejects_tensor_rev_fn_that_is_not_xor_only() {
        // `v += ...` needs an adder and cannot be lowered to CNOTs; the
        // pass must surface it as unsupported instead of certifying it.
        let ast = coyote::parser::parse(
            r#"
            rev fn bad(st: f16[8], k: f16[8]) -> f16[8] {
                var v = st;
                v += k;
                v
            }
            host fn main() -> i64 {
                return 0;
            }
            "#,
        )
        .expect("parse");
        let ck = match coyote::typeck::check_all(&ast) {
            Ok(ck) => ck,
            // if revck already rejects the discipline, that is also a
            // refusal to lower — either way it must not certify.
            Err(_) => return,
        };
        let (held, claim) = gate_claim_with(&ast, Some(&ck));
        let fns = claim["functions"].as_array().expect("functions");
        if let Some(f) = fns.iter().find(|f| f["name"] == json!("bad")) {
            assert!(!held);
            assert_eq!(f["supported"], json!(false));
            assert_eq!(f["verified"], json!(false));
        }
    }
}
