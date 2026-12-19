//! `coyote-apple revcheck <file.cy> [--tol X] [--json]`
//!
//! The reversibility gate: for every `rev fn` — derived inverse or
//! `inv`-declared — synthesize deterministic inputs, run the forward
//! program through the reference evaluator, feed the output plus ctx
//! args into the inverse, and demand the original state comes back.
//! `inv∘f = id`, executed and measured — the first rung of the
//! rev-verified ladder (oracle → certify → referee).
//!
//! Inputs are small integers: exact in f32, safe for both xor chains
//! (bitwise bijection) and +=/-= chains (no rounding below 2²⁴).

use std::collections::HashMap;
use std::path::Path;

use coyote::ast::{Decl, IoDir, Target};
use coyote::eval::Evaluator;
use coyote::hostck::{HProgram, RTy};
use coyote::typeck::{CTy, TProgram};
use coyote::vm::{Val, Vm};

/// deterministic synthetic tensor — small ints, exact in f32, varied
/// per port so ctx args don't alias the state thread.
fn synth(ty: &CTy, salt: usize) -> Vec<f32> {
    let n = ty.numel().max(1) as usize;
    (0..n)
        .map(|i| (((i * 7 + salt * 13 + 3) % 17) as f32) - 8.0)
        .collect()
}

fn in_ports(tp: &TProgram) -> Vec<(&String, &CTy)> {
    tp.ios
        .iter()
        .filter(|(_, d, _)| matches!(d, IoDir::In))
        .map(|(n, _, t)| (n, t))
        .collect()
}

/// every concrete `rev fn` paired with its inverse program name —
/// `inv` clause target or derived `{name}_inv`. Shared with certify.
pub(crate) fn rev_pairs(ast: &coyote::ast::Program) -> Vec<(String, String)> {
    ast.decls
        .iter()
        .filter_map(|d| match d {
            Decl::Fn(f)
                if f.v.target == Target::Rev && f.v.dims.is_empty() =>
            {
                let inv = f
                    .v
                    .inv
                    .as_ref()
                    .map(|i| i.v.clone())
                    .unwrap_or_else(|| format!("{}_inv", f.v.name));
                Some((f.v.name.clone(), inv))
            }
            _ => None,
        })
        .collect()
}

/// run one rev pair: forward on synth inputs, inverse on
/// (output, ctx...), compare recovered state vs original state input.
/// Returns (max_abs_diff, recovered_len, expected_len).
pub(crate) fn roundtrip(
    fwd: &TProgram,
    inv: &TProgram,
    salt: usize,
) -> Result<(f64, usize, usize), String> {
    let fins = in_ports(fwd);
    let iins = in_ports(inv);
    if iins.len() != fins.len() {
        return Err(format!(
            "inverse arity {} != forward {} — `inv` clause signature mismatch",
            iins.len(),
            fins.len()
        ));
    }
    // forward inputs, positional
    let mut inputs: HashMap<String, Vec<f32>> = HashMap::new();
    let mut fwd_vals: Vec<Vec<f32>> = Vec::with_capacity(fins.len());
    for (i, (port, ty)) in fins.iter().enumerate() {
        let v = synth(ty, salt + i);
        inputs.insert((*port).clone(), v.clone());
        fwd_vals.push(v);
    }
    let mut fev = Evaluator::new(fwd);
    let out = fev
        .run(&inputs)
        .map_err(|d| format!("forward eval: {d}"))?;

    // inverse inputs: port[0] ← forward output; ports[1..] ← forward
    // ctx values positionally (derived inverses keep arg names; a
    // hand-written `inv` may rename them — position is the contract).
    let mut iinputs: HashMap<String, Vec<f32>> = HashMap::new();
    for (i, (port, _)) in iins.iter().enumerate() {
        let v = if i == 0 {
            out.clone()
        } else {
            fwd_vals[i].clone()
        };
        iinputs.insert((*port).clone(), v);
    }
    let mut iev = Evaluator::new(inv);
    let back = iev
        .run(&iinputs)
        .map_err(|d| format!("inverse eval: {d}"))?;

    // compare recovered state (inverse output) vs forward state input
    let expect = &fwd_vals[0];
    let n = expect.len().min(back.len());
    let mut maxd = 0f64;
    for i in 0..n {
        maxd = maxd.max((back[i] - expect[i]).abs() as f64);
    }
    if back.len() != expect.len() {
        maxd = f64::INFINITY;
    }
    Ok((maxd, back.len(), expect.len()))
}

/// every `rev host fn` paired with its derived `{name}_inv`.
pub(crate) fn host_rev_pairs(ast: &coyote::ast::Program) -> Vec<(String, String)> {
    ast.decls
        .iter()
        .filter_map(|d| match d {
            Decl::HostFn(f) if f.v.rev => {
                Some((f.v.name.clone(), format!("{}_inv", f.v.name)))
            }
            _ => None,
        })
        .collect()
}

/// deterministic host value for revcheck — small ints, varied per
/// position so ctx args don't alias the state thread. Structs synth
/// field-wise so multi-var state threads get real coverage.
fn synth_val(
    ty: &RTy,
    salt: usize,
    structs: &[(String, Vec<(String, RTy)>)],
    vm: &mut Vm,
) -> Result<Val, String> {
    let n = (salt * 37 + 11) as i64;
    Ok(match ty {
        RTy::I64 => Val::I(n % 1000 - 500),
        RTy::F64 => Val::F((n % 200 - 100) as f64 / 4.0),
        RTy::Bool => Val::B(salt % 2 == 0),
        RTy::Str => Val::S(std::rc::Rc::from(format!("s{salt}"))),
        RTy::Tensor(cty) => {
            let count = cty.numel().max(1) as usize;
            let lanes: Vec<f32> = (0..count)
                .map(|i| (((i * 7 + salt * 13 + 3) % 17) as i64 - 8) as f32)
                .collect();
            vm.alloc_tensor_dt(cty.clone(), lanes)
        }
        RTy::Struct(si) => {
            let Some((_, fields)) = structs.get(*si as usize) else {
                return Err(format!("revcheck: unknown struct index {si}"));
            };
            let mut vals: Vec<Val> = Vec::with_capacity(fields.len());
            for (i, (_, fty)) in fields.iter().enumerate() {
                vals.push(synth_val(fty, salt + i + 1, structs, vm)?);
            }
            Val::St(
                *si,
                std::rc::Rc::new(std::cell::RefCell::new(vals)),
            )
        }
        other => {
            return Err(format!(
                "revcheck: unsupported host type for synthesis ({other:?})"
            ))
        }
    })
}

#[allow(dead_code)]
fn val_diff(a: &Val, b: &Val, vm: &Vm) -> f64 {
    match (a, b) {
        (Val::I(x), Val::I(y)) => (*x - *y).unsigned_abs() as f64,
        (Val::F(x), Val::F(y)) => (x - y).abs(),
        (Val::B(x), Val::B(y)) => {
            if x == y {
                0.0
            } else {
                f64::INFINITY
            }
        }
        (Val::S(x), Val::S(y)) => {
            if x == y {
                0.0
            } else {
                f64::INFINITY
            }
        }
        (Val::St(_, xa), Val::St(_, xb)) => {
            let (xa, xb) = (xa.borrow(), xb.borrow());
            if xa.len() != xb.len() {
                return f64::INFINITY;
            }
            xa.iter()
                .zip(xb.iter())
                .map(|(u, v)| val_diff(u, v, vm))
                .fold(0.0, f64::max)
        }
        (Val::T(ta), Val::T(tb)) => {
            let (Some(tya), Some(tyb)) = (vm.tensor_ty(*ta), vm.tensor_ty(*tb)) else {
                return f64::INFINITY;
            };
            let (Some(da), Some(db)) = (vm.tensor_slice(*ta), vm.tensor_slice(*tb)) else {
                return f64::INFINITY;
            };
            if tya != tyb || da.len() != db.len() {
                return f64::INFINITY;
            }
            da.iter()
                .zip(db.iter())
                .map(|(x, y)| (*x - *y).abs() as f64)
                .fold(0.0, f64::max)
        }
        _ => f64::INFINITY,
    }
}

/// run one `rev host fn` pair through the VM: forward on synthetic
/// args, inverse on (output, ctx...), demand the state comes back.
/// `fns` is the compiled HProgram's fn table (name → HFnT).
pub(crate) fn host_roundtrip(
    vm: &mut Vm,
    fns: &[(String, coyote::hostck::HFnT)],
    structs: &[(String, Vec<(String, RTy)>)],
    fwd_name: &str,
    inv_name: &str,
    salt: usize,
) -> Result<(f64, usize, usize), String> {
    let find = |n: &str| fns.iter().find(|(name, _)| name == n).map(|(_, f)| f);
    let (Some(fwd), Some(inv)) = (find(fwd_name), find(inv_name)) else {
        return Err(format!("host rev pair incomplete: `{fwd_name}` ↔ `{inv_name}`"));
    };
    if fwd.args.len() != inv.args.len() {
        return Err(format!(
            "host inverse arity {} != forward {}",
            inv.args.len(),
            fwd.args.len()
        ));
    }
    // forward args, positional — arg[0] is the state thread
    let mut fwd_args = Vec::with_capacity(fwd.args.len());
    for (i, (_, ty)) in fwd.args.iter().enumerate() {
        fwd_args.push(synth_val(ty, salt + i, structs, vm)?);
    }
    let expected_snap = snap_val(&fwd_args[0], vm);
    let out = vm
        .call_fn(fwd_name, fwd_args.clone())
        .map_err(|d| format!("forward host call: {d}"))?;

    // inverse args: [0] ← forward output; [1..] ← forward ctx values
    let mut inv_args = Vec::with_capacity(inv.args.len());
    for (i, (_, ty)) in inv.args.iter().enumerate() {
        inv_args.push(if i == 0 {
            out.clone()
        } else {
            fwd_args[i].clone()
        });
        let _ = ty;
    }
    let back = vm
        .call_fn(inv_name, inv_args)
        .map_err(|d| format!("inverse host call: {d}"))?;

    let d = snap_diff(&snap_val(&back, vm), &expected_snap);
    Ok((d, 1, 1))
}

/// deep-copy a host value — struct state is `Rc<RefCell<..>>`, so a
/// shallow clone aliases the cell. Training chains keep every
/// intermediate state, so the proof must own its snapshots.
fn deep_val(v: &Val, vm: &mut Vm) -> Val {
    match v {
        Val::St(si, fields) => {
            let copied: Vec<Val> = fields.borrow().iter().map(|f| deep_val(f, vm)).collect();
            Val::St(
                *si,
                std::rc::Rc::new(std::cell::RefCell::new(copied)),
            )
        }
        Val::T(h) => {
            let ty = vm
                .tensor_ty(*h)
                .expect("deep_val: bad tensor handle")
                .clone();
            let data = vm.tensor_slice(*h).map(|d| d.to_vec()).unwrap_or_default();
            vm.alloc_tensor_dt(ty, data)
        }
        other => other.clone(),
    }
}

/// Value snapshot of a host Val, captured by lanes *before* any VM
/// call truncates the tensor store. Comparing handles after calls
/// would alias rehoused slots (a vacuous pass) — snapshots compare
/// numbers, never handles.
#[derive(Clone)]
enum Snap {
    I(i64),
    F(f64),
    B(bool),
    S(String),
    T(Vec<f32>),
    St(Vec<Snap>),
    Bad,
}

fn snap_val(v: &Val, vm: &Vm) -> Snap {
    match v {
        Val::I(x) => Snap::I(*x),
        Val::F(x) => Snap::F(*x),
        Val::B(x) => Snap::B(*x),
        Val::S(x) => Snap::S(x.to_string()),
        Val::T(h) => Snap::T(
            vm.tensor_slice(*h)
                .map(|d| d.to_vec())
                .unwrap_or_default(),
        ),
        Val::St(_, fields) => {
            Snap::St(fields.borrow().iter().map(|f| snap_val(f, vm)).collect())
        }
        _ => Snap::Bad,
    }
}

fn snap_diff(a: &Snap, b: &Snap) -> f64 {
    match (a, b) {
        (Snap::I(x), Snap::I(y)) => (*x - *y).unsigned_abs() as f64,
        (Snap::F(x), Snap::F(y)) => (x - y).abs(),
        (Snap::B(x), Snap::B(y)) => {
            if x == y {
                0.0
            } else {
                f64::INFINITY
            }
        }
        (Snap::S(x), Snap::S(y)) => {
            if x == y {
                0.0
            } else {
                f64::INFINITY
            }
        }
        (Snap::T(x), Snap::T(y)) => {
            if x.len() != y.len() {
                return f64::INFINITY;
            }
            x.iter()
                .zip(y.iter())
                .map(|(u, v)| (*u - *v).abs() as f64)
                .fold(0.0, f64::max)
        }
        (Snap::St(x), Snap::St(y)) => {
            if x.len() != y.len() {
                return f64::INFINITY;
            }
            x.iter()
                .zip(y.iter())
                .map(|(u, v)| snap_diff(u, v))
                .fold(0.0, f64::max)
        }
        _ => f64::INFINITY,
    }
}

/// A multi-step reversible training proof: run a `rev host fn`
/// forward `steps` times, then its derived inverse backward over the
/// stored context tape, and demand every intermediate state returns
/// bit-exact. This is `inv^k ∘ f^k = id` — exact unlearning.
pub(crate) struct ChainProof {
    pub fwd: String,
    pub inv: String,
    pub steps: usize,
    pub recovered: bool,
    pub max_diff: f64,
    /// context values stored per step (the gradient tape width)
    pub ctx_per_step: usize,
}

/// Execute a reversible training chain through the VM.
pub(crate) fn host_chain(
    vm: &mut Vm,
    fns: &[(String, coyote::hostck::HFnT)],
    structs: &[(String, Vec<(String, RTy)>)],
    fwd_name: &str,
    inv_name: &str,
    steps: usize,
    salt: usize,
) -> Result<ChainProof, String> {
    let find = |n: &str| fns.iter().find(|(name, _)| name == n).map(|(_, f)| f);
    let (Some(fwd), Some(inv)) = (find(fwd_name), find(inv_name)) else {
        return Err(format!("host rev pair incomplete: `{fwd_name}` ↔ `{inv_name}`"));
    };
    if fwd.args.len() != inv.args.len() {
        return Err(format!(
            "host inverse arity {} != forward {}",
            inv.args.len(),
            fwd.args.len()
        ));
    }
    if steps == 0 {
        return Err("revtrain: --steps must be >= 1".into());
    }
    let ctx_per_step = fwd.args.len().saturating_sub(1);
    let mut state = synth_val(&fwd.args[0].1, salt, structs, vm)?;
    let mut states: Vec<Snap> = vec![snap_val(&state, vm)];
    let mut ctxs: Vec<Vec<Val>> = Vec::with_capacity(steps);

    for step in 0..steps {
        // vary the context per step so the chain is not a repeated
        // identical call — a real training run has a new gradient
        // every step.
        let ctx: Vec<Val> = fwd.args[1..]
            .iter()
            .enumerate()
            .map(|(i, (_, ty))| synth_val(ty, salt + step * 97 + i + 1, structs, vm))
            .collect::<Result<_, _>>()?;
        let mut args = Vec::with_capacity(fwd.args.len());
        args.push(deep_val(&state, vm));
        args.extend(ctx.iter().cloned());
        let out = vm
            .call_fn(fwd_name, args)
            .map_err(|d| format!("forward host call: {d}"))?;
        states.push(snap_val(&out, vm));
        ctxs.push(ctx);
        state = out;
    }

    let mut cur = state.clone();
    let mut max_diff = 0f64;
    for step in (0..steps).rev() {
        let mut args = Vec::with_capacity(inv.args.len());
        args.push(deep_val(&cur, vm));
        args.extend(ctxs[step].iter().cloned());
        let back = vm
            .call_fn(inv_name, args)
            .map_err(|d| format!("inverse host call: {d}"))?;
        max_diff = max_diff.max(snap_diff(&snap_val(&back, vm), &states[step]));
        cur = back;
    }

    Ok(ChainProof {
        fwd: fwd_name.to_string(),
        inv: inv_name.to_string(),
        steps,
        recovered: max_diff == 0.0,
        max_diff,
        ctx_per_step,
    })
}

/// Multi-step tensor chain: forward a `rev fn` layer N times, then
/// its derived inverse backward over the stored context tape. A
/// reversible layer is an invertible checkpoint — the inverse
/// recovers the input activations from the output, so a training
/// stack can recompute instead of store.
pub(crate) fn tensor_chain(
    fwd: &TProgram,
    inv: &TProgram,
    fwd_name: &str,
    inv_name: &str,
    steps: usize,
    salt: usize,
) -> Result<ChainProof, String> {
    let fins = in_ports(fwd);
    let iins = in_ports(inv);
    if fins.len() != iins.len() {
        return Err(format!(
            "inverse arity {} != forward {} — `inv` clause signature mismatch",
            iins.len(),
            fins.len()
        ));
    }
    if fins.is_empty() {
        return Err("revtrain: tensor rev fn has no ports".into());
    }
    if steps == 0 {
        return Err("revtrain: --steps must be >= 1".into());
    }
    let ctx_per_step = fins.len() - 1;
    let mut state = synth(fins[0].1, salt);
    let mut states: Vec<Vec<f32>> = vec![state.clone()];
    let mut ctxs: Vec<Vec<Vec<f32>>> = Vec::with_capacity(steps);

    for step in 0..steps {
        let ctx: Vec<Vec<f32>> = fins[1..]
            .iter()
            .enumerate()
            .map(|(i, (_, ty))| synth(ty, salt + step * 97 + i + 1))
            .collect();
        let mut inputs: HashMap<String, Vec<f32>> = HashMap::new();
        inputs.insert(fins[0].0.clone(), state.clone());
        for (i, (port, _)) in fins[1..].iter().enumerate() {
            inputs.insert((*port).clone(), ctx[i].clone());
        }
        let mut ev = Evaluator::new(fwd);
        let out = ev
            .run(&inputs)
            .map_err(|d| format!("forward eval: {d}"))?;
        states.push(out.clone());
        ctxs.push(ctx);
        state = out;
    }

    let mut cur = states[steps].clone();
    let mut max_diff = 0f64;
    for step in (0..steps).rev() {
        let mut inputs: HashMap<String, Vec<f32>> = HashMap::new();
        inputs.insert(iins[0].0.clone(), cur.clone());
        for (i, (port, _)) in iins[1..].iter().enumerate() {
            inputs.insert((*port).clone(), ctxs[step][i].clone());
        }
        let mut ev = Evaluator::new(inv);
        let back = ev
            .run(&inputs)
            .map_err(|d| format!("inverse eval: {d}"))?;
        let expect = &states[step];
        let n = expect.len().min(back.len());
        for i in 0..n {
            max_diff = max_diff.max((back[i] - expect[i]).abs() as f64);
        }
        if back.len() != expect.len() {
            max_diff = f64::INFINITY;
        }
        cur = back;
    }

    Ok(ChainProof {
        fwd: fwd_name.to_string(),
        inv: inv_name.to_string(),
        steps,
        recovered: max_diff == 0.0,
        max_diff,
        ctx_per_step,
    })
}

/// verify every `rev host fn` pair in `host` — builds a throwaway
/// VM (no tensor programs; host rev fns are call-free by revck).
pub(crate) fn host_pairs_check(
    host: &HProgram,
    pairs: &[(String, String)],
) -> Result<Vec<(String, f64, bool)>, String> {
    if pairs.is_empty() {
        return Ok(Vec::new());
    }
    let fns: Vec<(String, coyote::hostck::HFnT)> = host
        .fns
        .iter()
        .map(|f| (f.name.clone(), f.clone()))
        .collect();
    let mut vm = Vm::new(host, Vec::new(), "revcheck").map_err(|e| e)?;
    let mut rows = Vec::new();
    for (i, (f, v)) in pairs.iter().enumerate() {
        match host_roundtrip(&mut vm, &fns, &host.structs, f, v, i * 31 + 7) {
            Ok((d, _, _)) => rows.push((format!("{f} ↔ {v}"), d, d == 0.0)),
            Err(e) => {
                rows.push((format!("{f} ↔ {v}"), f64::INFINITY, false));
                eprintln!("  ✗ {f} ↔ {v}: {e}");
            }
        }
    }
    Ok(rows)
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple revcheck <file.cy> [--tol X] [--json]");
        return Err(2);
    };
    let json = args.iter().any(|a| a == "--json");
    let tol: f64 = args
        .windows(2)
        .find(|w| w[0] == "--tol")
        .and_then(|w| w[1].parse().ok())
        .unwrap_or(0.0);

    let r = (|| -> Result<(), String> {
        let (_src, ast) = coyote::parser::parse_file(Path::new(file))
            .map_err(|d| d.to_string())?;
        let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
        let progs: HashMap<&str, &TProgram> =
            ck.ane.iter().map(|(n, p)| (n.as_str(), p)).collect();

        let pairs = rev_pairs(&ast);
        let hpairs = host_rev_pairs(&ast);
        if pairs.is_empty() && hpairs.is_empty() {
            if json {
                println!("{{\"file\":{file:?},\"mode\":\"revcheck\",\"pairs\":0,\"verdict\":\"pass\"}}");
            } else {
                println!("revcheck — {file}: no `rev fn`s found");
            }
            return Ok(());
        }

        let mut rows: Vec<(String, f64, bool)> = Vec::new();
        let mut all_pass = true;
        for (i, (fwd_name, inv_name)) in pairs.iter().enumerate() {
            let (Some(fwd), Some(inv)) = (progs.get(fwd_name.as_str()), progs.get(inv_name.as_str()))
            else {
                return Err(format!(
                    "rev pair incomplete: `{fwd_name}` ↔ `{inv_name}` — inverse program missing"
                ));
            };
            match roundtrip(fwd, inv, i * 31 + 7) {
                Ok((maxd, bl, el)) => {
                    let pass = maxd <= tol;
                    all_pass &= pass;
                    rows.push((format!("{fwd_name} ↔ {inv_name}"), maxd, pass));
                    if bl != el {
                        all_pass = false;
                    }
                }
                Err(e) => {
                    all_pass = false;
                    rows.push((format!("{fwd_name} ↔ {inv_name}"), f64::INFINITY, false));
                    if json {
                        println!("{{\"pair\":{fwd_name:?},\"error\":{e:?}}}");
                    } else {
                        eprintln!("  ✗ {fwd_name} ↔ {inv_name}: {e}");
                    }
                }
            }
        }

        // host stratum: `rev host fn` pairs verify through the VM —
        // forward call, inverse call on (output, ctx...), exact match.
        let hrows = match &ck.host {
            Some(host) => host_pairs_check(host, &hpairs)
                .map_err(|e| format!("host revcheck: {e}"))?,
            None if !hpairs.is_empty() => {
                return Err("`rev host fn` present but no host program compiled".into());
            }
            None => Vec::new(),
        };
        for (n, d, p) in &hrows {
            all_pass &= p;
            rows.push((n.clone(), if *p { *d } else { f64::INFINITY }, *p));
        }

        if json {
            let inner: Vec<String> = rows
                .iter()
                .map(|(n, d, p)| {
                    format!(
                        "{{\"pair\":{n:?},\"max_diff\":{d:.6},\"pass\":{p}}}"
                    )
                })
                .collect();
            println!(
                "{{\"file\":{file:?},\"mode\":\"revcheck\",\"pairs\":[{}],\"tol\":{tol},\"verdict\":\"{}\"}}",
                inner.join(","),
                if all_pass { "pass" } else { "fail" }
            );
        } else {
            println!("revcheck — {file} ({} pairs, tol {tol})", rows.len());
            for (n, d, p) in &rows {
                println!(
                    "  {} {:<36} max|Δ| {:.6} {}",
                    if *p { "✓" } else { "✗" },
                    n,
                    if d.is_infinite() { f64::NAN } else { *d },
                    if *p { "" } else { "FAIL" }
                );
            }
            println!(
                "{}",
                if all_pass {
                    "✓ pass — inv∘f = id on every rev pair"
                } else {
                    "✗ fail — inverse diverges from identity"
                }
            );
        }
        if !all_pass {
            return Err("revcheck failed".into());
        }
        Ok(())
    })();
    r.map_err(|e| {
        eprintln!("✗ {e}");
        1
    })
}
