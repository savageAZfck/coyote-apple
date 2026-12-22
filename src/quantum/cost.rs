//! Parametric fault-tolerant architecture cost engine.
//! Fails closed when a target spec cannot hold the circuit or error budget.

use super::dag::Summary;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Routing {
    Planar2D,
    ActiveVolume,
}

impl Routing {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().replace('_', "-").as_str() {
            "planar" | "2d" | "planar-2d" => Ok(Routing::Planar2D),
            "active-volume" | "active" | "nonlocal" => Ok(Routing::ActiveVolume),
            _ => Err(format!("unknown routing {s}")),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Routing::Planar2D => "planar-2d",
            Routing::ActiveVolume => "active-volume",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ArchSpec {
    pub name: String,
    pub p_phys: f64,
    pub cycle_us: f64,
    pub distance: Option<u32>,
    pub max_logical_qubits: Option<u64>,
    pub max_physical_qubits: Option<u64>,
    pub routing: Routing,
    /// physical qubits per logical patch = 2*d^2 for rotated surface code.
    pub patch_qubits_factor: f64,
    /// logical patches consumed by one magic-state factory.
    pub factory_patches: u64,
    /// magic states produced per factory per logical cycle.
    pub factory_rate_per_cycle: f64,
    /// parallel worker copies (fast-clock / active-volume style).
    pub parallel_instances: u64,
    /// routing overhead multiplier.
    pub routing_overhead: f64,
}

impl Default for ArchSpec {
    fn default() -> Self {
        Self {
            name: "surface-planar".into(),
            p_phys: 1e-3,
            cycle_us: 1.0,
            distance: None,
            max_logical_qubits: None,
            max_physical_qubits: None,
            routing: Routing::Planar2D,
            patch_qubits_factor: 2.0,
            factory_patches: 11,
            factory_rate_per_cycle: 1.0 / 11.0,
            parallel_instances: 1,
            routing_overhead: 1.5,
        }
    }
}

#[derive(Clone, Debug)]
pub struct CostReport {
    pub arch: String,
    pub distance: u32,
    pub p_phys: f64,
    pub cycle_us: f64,
    pub logical_qubits: u128,
    pub physical_data_qubits: u128,
    pub factory_count: u128,
    pub physical_factory_qubits: u128,
    pub physical_total_qubits: u128,
    pub logical_cycles: u128,
    pub wall_seconds: f64,
    pub wall_hours: f64,
    pub error_budget: f64,
    pub logical_error_per_cycle: f64,
    pub routing: String,
    pub parallel_instances: u64,
    pub ok: bool,
    pub failures: Vec<String>,
}

fn logical_error(p: f64, d: u32) -> f64 {
    // Approximate rotated-surface-code per-cycle logical error.
    0.1 * d as f64 * (p / 0.01).powf((d as f64 + 1.0) / 2.0)
}

pub fn evaluate(
    summary: &Summary,
    spec: &ArchSpec,
    bits_n: u16,
) -> CostReport {
    let mut failures = Vec::new();
    if summary.garbage_bits != 0 {
        failures.push(format!(
            "leftover_garbage_bits = {} (must be 0)",
            summary.garbage_bits
        ));
    }
    if !(spec.p_phys > 0.0 && spec.p_phys < 0.01) {
        failures.push(format!(
            "physical error rate {} outside (0, 0.01)",
            spec.p_phys
        ));
    }
    if spec.cycle_us <= 0.0 {
        failures.push("cycle time must be positive".into());
    }
    if let Some(max) = spec.max_logical_qubits {
        if summary.logical_qubits > max as u128 {
            failures.push(format!(
                "logical_qubits {} exceeds target capacity {}",
                summary.logical_qubits, max
            ));
        }
    }
    let gate_count = summary.toffoli_count.max(1);
    let error_budget = 1.0 / gate_count as f64;
    let target = if error_budget.is_finite() && error_budget > 0.0 {
        error_budget
    } else {
        f64::MAX
    };
    let d = if let Some(d) = spec.distance {
        let le = logical_error(spec.p_phys, d.max(3));
        if le > target {
            failures.push(format!(
                "fixed distance {d} logical error {le:.3e} exceeds budget {target:.3e}"
            ));
        }
        d.max(3)
    } else {
        let mut d = 3u32;
        let max_d = if bits_n > 0 { 500 } else { 200 };
        while d <= max_d {
            let le = logical_error(spec.p_phys, d);
            if le <= target {
                break;
            }
            d += 2;
        }
        if d > max_d {
            failures.push(format!(
                "no surface-code distance <= {max_d} met error budget {target:.3e}"
            ));
        }
        d
    };
    let le = logical_error(spec.p_phys, d);
    if le > target {
        failures.push(format!(
            "logical error per cycle {le:.3e} exceeds budget {target:.3e}"
        ));
    }
    let patch = spec.patch_qubits_factor * (d as f64) * (d as f64);
    let logical = summary.logical_qubits.max(1);
    let physical_data = (logical as f64 * patch).ceil() as u128;

    // Factory sizing: enough parallel factories to sustain the T/AND rate
    // within the logical-cycle window, scaled by parallel instances.
    let cycles_base = summary.total_depth.max(1);
    let states_per_factory = (cycles_base as f64 * spec.factory_rate_per_cycle).max(1.0);
    let parallel = spec.parallel_instances.max(1) as f64;
    let needed_states = summary.t_count.max(summary.logical_and_count);
    let factories_f = ((needed_states as f64 / states_per_factory) / parallel).ceil();
    let factory_count = factories_f.max(1.0) as u128;
    let physical_factory =
        (factory_count as f64 * spec.factory_patches as f64 * patch).ceil() as u128;

    let raw_physical = physical_data + physical_factory;
    let physical_total = (raw_physical as f64 * spec.routing_overhead).ceil() as u128;
    if let Some(max) = spec.max_physical_qubits {
        if physical_total > max as u128 {
            failures.push(format!(
                "physical qubits {} exceeds target capacity {}",
                physical_total, max
            ));
        }
    }
    let logical_cycles = ((summary.total_depth as f64) * spec.routing_overhead
        / parallel)
        .ceil()
        .max(1.0) as u128;
    let wall_seconds = logical_cycles as f64 * spec.cycle_us * 1e-6;
    let wall_hours = wall_seconds / 3600.0;
    let ok = failures.is_empty();
    CostReport {
        arch: spec.name.clone(),
        distance: d,
        p_phys: spec.p_phys,
        cycle_us: spec.cycle_us,
        logical_qubits: summary.logical_qubits,
        physical_data_qubits: physical_data,
        factory_count,
        physical_factory_qubits: physical_factory,
        physical_total_qubits: physical_total,
        logical_cycles,
        wall_seconds,
        wall_hours,
        error_budget,
        logical_error_per_cycle: le,
        routing: spec.routing.as_str().into(),
        parallel_instances: spec.parallel_instances.max(1),
        ok,
        failures,
    }
}

impl CostReport {
    pub fn to_json(&self) -> Value {
        json!({
            "schema": "cyfw.quantum_cost/1",
            "architecture": self.arch,
            "distance_d": self.distance,
            "p_phys": self.p_phys,
            "cycle_us": self.cycle_us,
            "routing": self.routing,
            "parallel_instances": self.parallel_instances,
            "logical_qubits": self.logical_qubits,
            "physical_data_qubits": self.physical_data_qubits,
            "magic_state_factory_count": self.factory_count,
            "physical_factory_qubits": self.physical_factory_qubits,
            "physical_total_qubits": self.physical_total_qubits,
            "logical_cycles": self.logical_cycles,
            "estimated_wall_seconds": self.wall_seconds,
            "estimated_wall_hours": self.wall_hours,
            "error_budget_1_over_total_toffoli": self.error_budget,
            "logical_error_per_cycle": self.logical_error_per_cycle,
            "fail_closed_ok": self.ok,
            "failures": self.failures
        })
    }
    pub fn to_markdown(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("## Architecture `{}`\n\n", self.arch));
        s.push_str(&format!("- Routing: `{}`\n", self.routing));
        s.push_str(&format!("- Distance `d`: `{}`\n", self.distance));
        s.push_str(&format!("- Physical error rate: `{:.3e}`\n", self.p_phys));
        s.push_str(&format!("- Code cycle: `{} µs`\n", self.cycle_us));
        s.push_str(&format!("- Logical qubits: `{}`\n", self.logical_qubits));
        s.push_str(&format!(
            "- Physical data qubits: `{}`\n",
            self.physical_data_qubits
        ));
        s.push_str(&format!(
            "- Magic-state factories: `{}` (`{}` physical qubits)\n",
            self.factory_count, self.physical_factory_qubits
        ));
        s.push_str(&format!(
            "- Total physical qubits: `{}`\n",
            self.physical_total_qubits
        ));
        s.push_str(&format!(
            "- Estimated wall clock: `{:.3} s` (`{:.6} h`)\n",
            self.wall_seconds, self.wall_hours
        ));
        s.push_str(&format!(
            "- Error budget per gate: `{:.3e}`; actual per-cycle logical error: `{:.3e}`\n",
            self.error_budget, self.logical_error_per_cycle
        ));
        s.push_str(&format!("- Fail-closed check: `{}`\n", if self.ok { "PASS" } else { "FAIL" }));
        if !self.ok {
            for f in &self.failures {
                s.push_str(&format!("  - FAIL: {f}\n"));
            }
        }
        s.push('\n');
        s
    }
}
