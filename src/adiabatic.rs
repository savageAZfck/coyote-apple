//! adiabatic — power-clock energy simulation over `rev_emit` netlists.
//!
//! Vaire's Ice River (22nm, 2025) proved energy *recovery* in silicon:
//! a resonant power clock recycles most of the energy sloshing through
//! gate capacitances instead of dumping it to ground (1.77x measured
//! recovery on a capacitor array, 1.41x on a shift register). What the
//! hardware side does not have is a software model: given a gate
//! netlist, how much energy does one evaluation actually dissipate
//! under adiabatic clocking, and how does that compare with
//! conventional square-wave drive? This verb answers that for real
//! `rev_emit` netlists (hp3d: 4,664 gates; cipher tensor layer: 20,480).
//!
//! Method (exact gate simulation, stated model — no hidden constants):
//!   * The netlist is executed gate by gate on `--rounds` deterministic
//!     random input vectors. Every target-wire toggle is a transition
//!     event on that wire's load capacitance C_w = C_unit * (1 + fanout).
//!   * Conventional drive: each transition dissipates 1/2 * C_w * V^2
//!     of heat (charge or discharge half-cycle; CV^2 per full cycle).
//!   * Adiabatic sinusoidal power clock, ramp time Tr = period/4:
//!     dissipation per transition is
//!         E = (pi^2/8) * (R*C_w/Tr) * C_w * V^2,
//!     capped at the conventional 1/2 * C_w * V^2 (fast-clock limit).
//!     R is the per-node driver resistance (--r-ohm, default 1 kOhm).
//!   * Resonator loss: the clock network circulates the switching
//!     nodes' stored energy once per cycle and loses a 2*pi/Q fraction
//!     of it: E_res = (2*pi/Q) * sum_{switching w} 1/2 * C_w * V^2
//!     (--q, default 20). This term sets the optimum clock period.
//!   * Landauer floor: garbage_bits_max from the netlist erasure stats
//!     (0 on every shipped reversible netlist — uncomputation is free)
//!     plus one boundary erasure per input bit reloaded per cycle,
//!     priced at k_B * T * ln 2 (T = 300 K).
//!
//! Recovery factor = conventional heat / adiabatic net heat at the
//! same throughput. This is a circuit-level dissipation model for the
//! *logical* netlist; it complements (does not reproduce) Vaire's
//! test-structure measurements, which are resonator recovery factors
//! on physical test structures at their operating point.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::{json, Value};

use crate::rev_emit;

const KB: f64 = 1.380649e-23;
const TEMP_K: f64 = 300.0;
const VDD_DEFAULT: f64 = 0.8;
const R_DEFAULT: f64 = 1000.0;
const C_UNIT_DEFAULT_FF: f64 = 1.0;
const Q_DEFAULT: f64 = 20.0;
const ROUNDS_DEFAULT: usize = 128;
const PERIODS_DEFAULT: &[f64] = &[1e-6, 1e-7, 1e-8, 1e-9];

#[derive(Clone, Copy, Debug, PartialEq)]
enum GateKind {
    Not,
    Cnot,
    Toffoli,
}

#[derive(Clone, Debug)]
struct Gate {
    kind: GateKind,
    inputs: Vec<usize>,
    target: usize,
}

#[derive(Clone, Copy)]
struct Params {
    vdd: f64,
    r_ohm: f64,
    c_unit_f: f64,
    q: f64,
    rounds: usize,
    periods: [f64; 8],
    n_periods: usize,
}

impl Default for Params {
    fn default() -> Self {
        let mut periods = [0.0; 8];
        periods[..PERIODS_DEFAULT.len()].copy_from_slice(PERIODS_DEFAULT);
        Self {
            vdd: VDD_DEFAULT,
            r_ohm: R_DEFAULT,
            c_unit_f: C_UNIT_DEFAULT_FF * 1e-15,
            q: Q_DEFAULT,
            rounds: ROUNDS_DEFAULT,
            periods,
            n_periods: PERIODS_DEFAULT.len(),
        }
    }
}

/// Parse one function's `gates_ir` into typed gates. Unknown gate kinds
/// fail closed (None) — the caller reports the function as skipped.
fn parse_gates(f: &Value) -> Option<Vec<Gate>> {
    let arr = f.get("gates_ir")?.as_array()?;
    let mut gates = Vec::with_capacity(arr.len());
    for e in arr {
        let row = e.as_array()?;
        let kind_s = row.first()?.as_str()?;
        let wires: Vec<usize> = row[1..]
            .iter()
            .map(|v| v.as_u64().map(|x| x as usize))
            .collect::<Option<Vec<_>>>()?;
        let g = match kind_s {
            "n" if wires.len() == 1 => Gate {
                kind: GateKind::Not,
                inputs: vec![],
                target: wires[0],
            },
            "c" if wires.len() == 2 => Gate {
                kind: GateKind::Cnot,
                inputs: vec![wires[0]],
                target: wires[1],
            },
            "t" if wires.len() == 3 => Gate {
                kind: GateKind::Toffoli,
                inputs: vec![wires[0], wires[1]],
                target: wires[2],
            },
            _ => return None,
        };
        gates.push(g);
    }
    Some(gates)
}

/// Live-in input wires (read before being written) and total wire count.
fn live_inputs(gates: &[Gate]) -> (Vec<usize>, usize) {
    let mut written: HashSet<usize> = HashSet::new();
    let mut inputs: Vec<usize> = Vec::new();
    let mut max_w = 0usize;
    for g in gates {
        max_w = max_w.max(g.target);
        for &i in &g.inputs {
            max_w = max_w.max(i);
            if !written.contains(&i) && !inputs.contains(&i) {
                inputs.push(i);
            }
        }
        written.insert(g.target);
    }
    inputs.sort_unstable();
    (inputs, max_w + 1)
}

/// xorshift64* — the deterministic round generator (fixed seed: every
/// run of this verb on the same netlist reports identical numbers).
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn bit(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

/// Execute the netlist ROUNDS times on random inputs; count toggle
/// events per wire, averaged per cycle ("per evaluation").
fn simulate(gates: &[Gate], inputs: &[usize], n_wires: usize, rounds: usize) -> Vec<f64> {
    let mut trans = vec![0f64; n_wires];
    let mut wires = vec![false; n_wires];
    let mut rng = XorShift(0x9E3779B97F4A7C15);
    for _ in 0..rounds {
        wires.iter_mut().for_each(|w| *w = false);
        for &i in inputs {
            if i < n_wires {
                wires[i] = rng.bit();
            }
        }
        for g in gates {
            let fire = match g.kind {
                GateKind::Not => true,
                GateKind::Cnot => wires[g.inputs[0]],
                GateKind::Toffoli => wires[g.inputs[0]] && wires[g.inputs[1]],
            };
            if fire {
                wires[g.target] = !wires[g.target];
                trans[g.target] += 1.0;
            }
        }
    }
    let inv = 1.0 / rounds as f64;
    trans.iter().map(|t| t * inv).collect()
}

fn fanout(gates: &[Gate]) -> HashMap<usize, usize> {
    let mut fo: HashMap<usize, usize> = HashMap::new();
    for g in gates {
        for &i in &g.inputs {
            *fo.entry(i).or_insert(0) += 1;
        }
    }
    fo
}

/// Dissipation (Joules of heat) for one transition event on a node of
/// capacitance c under a sinusoidal power clock of the given period.
fn event_heat(c: f64, period: f64, p: &Params) -> f64 {
    let tr = period / 4.0;
    let tau = p.r_ohm * c;
    let frac = (std::f64::consts::PI.powi(2) / 8.0) * (tau / tr);
    let conventional = 0.5 * c * p.vdd * p.vdd;
    frac.min(0.5) * c * p.vdd * p.vdd
}

struct FnReport {
    name: String,
    gates: usize,
    transitions_per_cycle: f64,
    switching_nodes: usize,
    conventional_j: f64,
    landauer_j: f64,
    by_period: Vec<(f64, f64, f64, f64)>, // period, dissipation, resonator, recovery
}

fn analyze(name: &str, gates: &[Gate], garbage_bits: f64, p: &Params) -> FnReport {
    let (inputs, n_wires) = live_inputs(gates);
    let trans = simulate(gates, &inputs, n_wires, p.rounds);
    let fo = fanout(gates);
    let cap = |w: usize| p.c_unit_f * (1.0 + fo.get(&w).copied().unwrap_or(0) as f64);
    let total_trans: f64 = trans.iter().sum();
    let switching: Vec<usize> = (0..n_wires).filter(|&w| trans[w] > 0.0).collect();
    let conventional: f64 = trans
        .iter()
        .enumerate()
        .map(|(w, &t)| t * 0.5 * cap(w) * p.vdd * p.vdd)
        .sum();
    let stored: f64 = switching
        .iter()
        .map(|&w| 0.5 * cap(w) * p.vdd * p.vdd)
        .sum();
    let resonator = (2.0 * std::f64::consts::PI / p.q) * stored;
    let mut by_period = Vec::new();
    for &period in &p.periods[..p.n_periods] {
        let diss: f64 = trans
            .iter()
            .enumerate()
            .map(|(w, &t)| t * event_heat(cap(w), period, p))
            .sum();
        let net = diss + resonator;
        let recovery = if net > 0.0 { conventional / net } else { f64::INFINITY };
        by_period.push((period, diss, resonator, recovery));
    }
    let landauer_per_bit = KB * TEMP_K * std::f64::consts::LN_2;
    let landauer = (garbage_bits + inputs.len() as f64) * landauer_per_bit;
    FnReport {
        name: name.to_string(),
        gates: gates.len(),
        transitions_per_cycle: total_trans,
        switching_nodes: switching.len(),
        conventional_j: conventional,
        landauer_j: landauer,
        by_period,
    }
}

fn fmt_sci(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    let e = x.log10().floor() as i32;
    format!("{:.3}e{}", x / 10f64.powi(e), e)
}

fn fmt_period(s: f64) -> String {
    let trim = |v: f64| -> String {
        if (v - v.round()).abs() < 1e-6 {
            format!("{}", v.round() as i64)
        } else {
            format!("{:.1}", v)
        }
    };
    if s >= 1e-6 {
        format!("{}µs", trim(s / 1e-6))
    } else if s >= 1e-9 {
        format!("{}ns", trim(s / 1e-9))
    } else {
        format!("{}ps", trim(s / 1e-12))
    }
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple adiabatic <file.cy> [--tensor] [--json] [--rounds N] [--periods 1e-6,1e-7] [--vdd V] [--r-ohm R] [--c-fF F] [--q Q]");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let tensor = args.iter().any(|a| a == "--tensor");
    let mut p = Params::default();
    let flag_val = |flag: &str| -> Option<String> {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1).cloned())
    };
    if let Some(v) = flag_val("--rounds") {
        p.rounds = v.parse().unwrap_or(p.rounds).max(1);
    }
    if let Some(v) = flag_val("--vdd") {
        p.vdd = v.parse().unwrap_or(p.vdd);
    }
    if let Some(v) = flag_val("--r-ohm") {
        p.r_ohm = v.parse().unwrap_or(p.r_ohm);
    }
    if let Some(v) = flag_val("--c-fF") {
        p.c_unit_f = v.parse::<f64>().unwrap_or(C_UNIT_DEFAULT_FF) * 1e-15;
    }
    if let Some(v) = flag_val("--q") {
        p.q = v.parse().unwrap_or(p.q);
    }
    if let Some(v) = flag_val("--periods") {
        let mut n = 0;
        for a in v.split(',') {
            if n >= p.periods.len() {
                break;
            }
            if let Ok(x) = a.trim().parse::<f64>() {
                if x > 0.0 {
                    p.periods[n] = x;
                    n += 1;
                }
            }
        }
        if n > 0 {
            p.n_periods = n;
        }
    }

    let ast = match rev_emit::parse_file(Path::new(file)) {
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
    let (mut outs, _) = rev_emit::emit_all(&ast, Some(&ck));
    if tensor {
        let (touts, _) = rev_emit::tensor_emit_all(&ck);
        outs.extend(touts);
    }

    let mut reports: Vec<FnReport> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for o in &outs {
        if !o.supported {
            skipped.push(o.name.clone());
            continue;
        }
        let Some(gates) = parse_gates(&o.json) else {
            skipped.push(o.name.clone());
            continue;
        };
        if gates.is_empty() {
            continue;
        }
        let garbage = o
            .json
            .get("erasure")
            .and_then(|e| e.get("garbage_bits_max"))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        reports.push(analyze(&o.name, &gates, garbage, &p));
    }

    if reports.is_empty() {
        if json_out {
            println!(
                "{}",
                json!({"spec": "cyadiabatic/0.1", "file": file, "functions": [], "verdict": "no-netlists"})
            );
        } else {
            println!("adiabatic — {file}: no lowerable reversible netlists found");
        }
        return Ok(());
    }

    if json_out {
        let fns: Vec<Value> = reports
            .iter()
            .map(|r| {
                json!({
                    "name": r.name,
                    "gates": r.gates,
                    "transitions_per_cycle": r.transitions_per_cycle,
                    "switching_nodes": r.switching_nodes,
                    "conventional_heat_j": r.conventional_j,
                    "landauer_floor_j": r.landauer_j,
                    "by_period": r.by_period.iter().map(|(per, diss, res, rec)| json!({
                        "period_s": per,
                        "dissipation_j": diss,
                        "resonator_loss_j": res,
                        "recovery": rec,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let doc = json!({
            "spec": "cyadiabatic/0.1",
            "file": file,
            "mode": "adiabatic",
            "model": {
                "vdd": p.vdd,
                "r_ohm": p.r_ohm,
                "c_unit_f": p.c_unit_f,
                "fanout_model": "C_w = C_unit * (1 + fanout(w))",
                "ramp": "sinusoidal power clock, Tr = period/4",
                "event_heat": "min(pi^2/8 * (R*C/Tr), 1/2) * C * V^2",
                "conventional_heat_per_event": "1/2 * C * V^2",
                "resonator": "E_res = (2*pi/Q) * sum_switching 1/2*C*V^2",
                "q": p.q,
                "rounds": p.rounds,
                "note": "circuit-level dissipation model for logical netlists; complements (does not reproduce) Vaire test-structure resonator measurements",
            },
            "functions": fns,
            "skipped_unsupported": skipped,
            "verdict": "pass",
        });
        println!("{}", serde_json::to_string_pretty(&doc).unwrap());
        return Ok(());
    }

    println!("adiabatic — {file}  (rounds={}, Vdd={}V, R={}Ω, C_unit={}fF, Q={})",
             p.rounds, p.vdd, p.r_ohm, p.c_unit_f / 1e-15, p.q);
    for r in &reports {
        println!(
            "  {}: {} gates, {:.1} transitions/cycle, conventional heat {} J/cycle, Landauer floor {} J/cycle",
            r.name, r.gates, r.transitions_per_cycle, fmt_sci(r.conventional_j), fmt_sci(r.landauer_j)
        );
        for (per, diss, res, rec) in &r.by_period {
            println!(
                "    period {:>6}: dissipation {} J + resonator {} J -> recovery {:.2}x",
                fmt_period(*per), fmt_sci(*diss), fmt_sci(*res), rec
            );
        }
    }
    if !skipped.is_empty() {
        println!("  skipped (unsupported by rev_emit): {}", skipped.join(", "));
    }
    println!("✓ adiabatic simulation complete — recovery is conventional-heat / net-heat at equal throughput");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn not_gate() -> Vec<Gate> {
        vec![Gate { kind: GateKind::Not, inputs: vec![], target: 0 }]
    }

    #[test]
    fn not_gate_always_transitions() {
        let gates = not_gate();
        let (inputs, n) = live_inputs(&gates);
        // NOT on wire 0 with no prior writer: wire 0 is a live-in input,
        // the gate flips it every round -> exactly 1 transition/round.
        let trans = simulate(&gates, &inputs, n.max(1), 64);
        assert_eq!(trans[0], 1.0);
    }

    #[test]
    fn cnot_transitions_only_when_control_set() {
        // c:0 -> t:1 ; wire0 is live-in (random), wire1 starts 0.
        let gates = vec![Gate { kind: GateKind::Cnot, inputs: vec![0], target: 1 }];
        let (inputs, n) = live_inputs(&gates);
        assert_eq!(inputs, vec![0]);
        let trans = simulate(&gates, &inputs, n, 128);
        // flips exactly when ctrl bit set: count from the same PRNG stream
        let mut rng = XorShift(0x9E3779B97F4A7C15);
        let expected = (0..128).filter(|_| rng.bit()).count() as f64 / 128.0;
        assert!((trans[1] - expected).abs() < 1e-12, "{} vs {}", trans[1], expected);
        assert!(expected > 0.3 && expected < 0.7);
    }

    #[test]
    fn event_heat_decreases_with_longer_period_and_caps() {
        let p = Params::default();
        let c = 2e-15;
        let slow = event_heat(c, 1e-6, &p);
        let fast = event_heat(c, 1e-9, &p);
        assert!(slow < fast);
        let conventional = 0.5 * c * p.vdd * p.vdd;
        assert!(fast <= conventional * 1.0000001);
        assert!(slow > 0.0);
    }

    #[test]
    fn parse_rejects_unknown_gate() {
        let f = json!({"gates_ir": [["x", 0, 1]]});
        assert!(parse_gates(&f).is_none());
        let f2 = json!({"gates_ir": [["c", 0, 1], ["t", 1, 2, 3], ["n", 4]]});
        let g = parse_gates(&f2).unwrap();
        assert_eq!(g.len(), 3);
        assert_eq!(g[2].kind, GateKind::Not);
    }

    #[test]
    fn recovery_improves_then_resonator_dominates() {
        // One NOT gate, fanout 0: dissipation falls with period while
        // resonator loss is period-independent, so recovery rises and
        // saturates near the resonator bound — the U-shaped tradeoff.
        let gates = not_gate();
        let p = Params::default();
        let r = analyze("not", &gates, 0.0, &p);
        let recs: Vec<f64> = r.by_period.iter().map(|x| x.3).collect();
        assert!(recs[0] > recs[3], "slow clock must recover more: {recs:?}");
        assert!(recs[0] > 1.0);
    }
}
