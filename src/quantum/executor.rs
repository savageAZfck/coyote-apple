//! Gate-level basis-state executor for hierarchical ECC circuit DAGs.
//!
//! Qubits are packed into `u64` limbs. Every primitive gate mutates the
//! packed limbs one gate at a time. This module does not call host arithmetic
//! or curve code; it executes only the emitted gate stream.

use super::dag::{CircuitDag, DagId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedBits {
    n_bits: usize,
    limbs: Vec<u64>,
}

impl PackedBits {
    pub fn new(n_bits: usize) -> Self {
        PackedBits {
            n_bits,
            limbs: vec![0u64; n_bits.div_ceil(64)],
        }
    }

    pub fn from_limbs(n_bits: usize, limbs: Vec<u64>) -> Result<Self, String> {
        let expected = n_bits.div_ceil(64);
        if limbs.len() != expected {
            return Err(format!(
                "packed state has {} limbs, expected {} for {} bits",
                limbs.len(),
                expected,
                n_bits
            ));
        }
        let rem = n_bits % 64;
        if rem != 0 {
            if let Some(last) = limbs.last() {
                let high = last >> rem;
                if high != 0 {
                    return Err(format!(
                        "packed state has non-zero bits above declared width {}",
                        n_bits
                    ));
                }
            }
        }
        Ok(PackedBits { n_bits, limbs })
    }

    pub fn from_set_bits(n_bits: usize, bits: &[usize]) -> Result<Self, String> {
        let mut state = Self::new(n_bits);
        for &b in bits {
            state.set(b, true)?;
        }
        Ok(state)
    }

    pub fn n_bits(&self) -> usize {
        self.n_bits
    }

    pub fn limbs(&self) -> &[u64] {
        &self.limbs
    }

    pub fn get(&self, i: usize) -> Result<bool, String> {
        if i >= self.n_bits {
            return Err(format!(
                "qubit index {} out of range for {} qubits",
                i, self.n_bits
            ));
        }
        Ok(self.get_unchecked(i))
    }

    pub fn set(&mut self, i: usize, value: bool) -> Result<(), String> {
        let cur = self.get(i)?;
        if cur != value {
            self.flip_unchecked(i);
        }
        Ok(())
    }

    pub fn flip(&mut self, i: usize) -> Result<(), String> {
        if i >= self.n_bits {
            return Err(format!(
                "qubit index {} out of range for {} qubits",
                i, self.n_bits
            ));
        }
        self.flip_unchecked(i);
        Ok(())
    }

    pub fn exact_equals(&self, other: &Self) -> bool {
        self.n_bits == other.n_bits && self.limbs == other.limbs
    }

    pub fn first_set_from(&self, start: usize) -> Option<usize> {
        let mut pos = start;
        while pos < self.n_bits {
            let word = pos / 64;
            let offset = pos % 64;
            let masked = self.limbs[word] & (!0u64 << offset);
            if masked != 0 {
                let idx = word * 64 + masked.trailing_zeros() as usize;
                if idx < self.n_bits {
                    return Some(idx);
                }
            }
            pos = (word + 1) * 64;
        }
        None
    }

    fn get_unchecked(&self, i: usize) -> bool {
        (self.limbs[i / 64] >> (i % 64)) & 1 != 0
    }

    fn flip_unchecked(&mut self, i: usize) {
        self.limbs[i / 64] ^= 1u64 << (i % 64);
    }

    fn swap_unchecked(&mut self, a: usize, b: usize) {
        let av = self.get_unchecked(a);
        let bv = self.get_unchecked(b);
        if av != bv {
            self.flip_unchecked(a);
            self.flip_unchecked(b);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveGate {
    X(usize),
    Cx(usize, usize),
    Ccx(usize, usize, usize),
    Swap(usize, usize),
    Measure(usize),
    Reset(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisExecution {
    pub state: PackedBits,
    pub measurements: Vec<bool>,
    pub gates_applied: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReversibilityReport {
    pub forward_state: PackedBits,
    pub forward_changed: bool,
    pub restored_exact: bool,
    pub gates: usize,
}

fn ensure_qubit(state: &PackedBits, q: usize) -> Result<(), String> {
    if q >= state.n_bits() {
        return Err(format!(
            "gate references qubit {} but state has {} qubits",
            q,
            state.n_bits()
        ));
    }
    Ok(())
}

impl PrimitiveGate {
    pub fn apply(&self, state: &mut PackedBits) -> Result<(), String> {
        match *self {
            PrimitiveGate::X(q) => {
                ensure_qubit(state, q)?;
                state.flip_unchecked(q);
            }
            PrimitiveGate::Cx(c, t) => {
                ensure_qubit(state, c)?;
                ensure_qubit(state, t)?;
                if state.get_unchecked(c) {
                    state.flip_unchecked(t);
                }
            }
            PrimitiveGate::Ccx(a, b, t) => {
                ensure_qubit(state, a)?;
                ensure_qubit(state, b)?;
                ensure_qubit(state, t)?;
                if state.get_unchecked(a) && state.get_unchecked(b) {
                    state.flip_unchecked(t);
                }
            }
            PrimitiveGate::Swap(a, b) => {
                ensure_qubit(state, a)?;
                ensure_qubit(state, b)?;
                state.swap_unchecked(a, b);
            }
            PrimitiveGate::Reset(q) => {
                ensure_qubit(state, q)?;
                state.set(q, false)?;
            }
            PrimitiveGate::Measure(_) => {
                if let PrimitiveGate::Measure(q) = *self {
                    ensure_qubit(state, q)?;
                }
            }
        }
        Ok(())
    }

    pub fn inverse(&self) -> Result<PrimitiveGate, String> {
        match *self {
            PrimitiveGate::X(_)
            | PrimitiveGate::Cx(_, _)
            | PrimitiveGate::Ccx(_, _, _)
            | PrimitiveGate::Swap(_, _) => Ok(*self),
            PrimitiveGate::Measure(q) => Err(format!(
                "gate Measure({q}) is not reversible and has no inverse"
            )),
            PrimitiveGate::Reset(q) => Err(format!(
                "gate Reset({q}) is not reversible and has no inverse"
            )),
        }
    }
}

struct Machine {
    state: PackedBits,
    measurements: Vec<bool>,
    gates_applied: u128,
}

impl Machine {
    fn apply(&mut self, gate: PrimitiveGate) -> Result<(), String> {
        if let PrimitiveGate::Measure(q) = gate {
            let value = self.state.get(q)?;
            self.measurements.push(value);
        } else {
            gate.apply(&mut self.state)?;
        }
        self.gates_applied = self
            .gates_applied
            .checked_add(1)
            .ok_or_else(|| "gate count overflow".to_string())?;
        Ok(())
    }
}

fn stream_primitive_gates<F>(
    dag: &CircuitDag,
    id: DagId,
    qmap: &[usize],
    out: &mut F,
) -> Result<(), String>
where
    F: FnMut(PrimitiveGate) -> Result<(), String>,
{
    let n = &dag.nodes[id];
    let nw = n.wires.max(1) as usize;
    if qmap.len() < nw {
        return Err(format!(
            "node {} needs {} qubits but call supplies {}",
            id,
            nw,
            qmap.len()
        ));
    }
    if n.lazy_scalar.is_some() {
        return stream_lazy_scalar(dag, id, qmap, out);
    }
    let op_family = n.key.op.split(':').next().unwrap_or(&n.key.op);
    let arithmetic = matches!(
        op_family,
        "CuccaroAdd"
            | "CuccaroCadd"
            | "ModAdd"
            | "ModSub"
            | "ModDouble"
            | "ModMul"
            | "ModInv"
            | "PointAdd"
            | "ScalarMul"
    );
    if arithmetic && n.wire.is_none() {
        return Err(format!(
            "arithmetic node {} ({}) has no real gate-level wire circuit; structural fallback is removed",
            id, n.key.op
        ));
    }
    if let Some(circuit) = &n.wire {
        if qmap.len() < circuit.n_wires {
            return Err(format!(
                "wire circuit on node {} needs {} qubits but call supplies {}",
                id, circuit.n_wires, qmap.len()
            ));
        }
        let map = |q: usize| -> Result<usize, String> {
            qmap.get(q).copied().ok_or_else(|| {
                format!("wire circuit on node {id} references unmapped local qubit {q}")
            })
        };
        for gate in &circuit.gates {
            let mapped = match *gate {
                PrimitiveGate::X(q) => PrimitiveGate::X(map(q)?),
                PrimitiveGate::Cx(c, t) => PrimitiveGate::Cx(map(c)?, map(t)?),
                PrimitiveGate::Ccx(a, b, t) => PrimitiveGate::Ccx(map(a)?, map(b)?, map(t)?),
                PrimitiveGate::Swap(a, b) => PrimitiveGate::Swap(map(a)?, map(b)?),
                PrimitiveGate::Measure(q) => PrimitiveGate::Measure(map(q)?),
                PrimitiveGate::Reset(q) => PrimitiveGate::Reset(map(q)?),
            };
            out(mapped)?;
        }
        return Ok(());
    }
    if n.children.is_empty() {
        let op = n.key.op.strip_prefix("atom:").unwrap_or(&n.key.op);
        let q = |idx: usize| -> Result<usize, String> {
            qmap.get(idx).copied().ok_or_else(|| {
                format!(
                    "gate {op} on node {} needs operand {} but only {} mapped",
                    id,
                    idx,
                    qmap.len()
                )
            })
        };
        match op {
            "X" => out(PrimitiveGate::X(q(0)?))?,
            "Cx" => out(PrimitiveGate::Cx(q(0)?, q(1)?))?,
            "Ccx" | "And" => out(PrimitiveGate::Ccx(q(0)?, q(1)?, q(2)?))?,
            "Swap" => out(PrimitiveGate::Swap(q(0)?, q(1)?))?,
            "UncomputeAnd" => out(PrimitiveGate::Measure(q(2)?))?,
            "Measure" => out(PrimitiveGate::Measure(q(0)?))?,
            "Reset" => out(PrimitiveGate::Reset(q(0)?))?,
            "H" | "S" | "Sdg" | "T" | "Tdg" => {
                return Err(format!(
                    "gate {op} on node {} creates superposition and is outside the basis-state executor",
                    id
                ));
            }
            other if other.starts_with("Rz(") => {
                return Err(format!(
                    "gate {other} on node {} creates superposition and is outside the basis-state executor",
                    id
                ));
            }
            other => {
                return Err(format!(
                    "unsupported primitive gate {other} on node {}",
                    id
                ));
            }
        }
        return Ok(());
    }

    let is_par = n.key.op.starts_with("Par:");
    if is_par {
        let mut offset = 0usize;
        for &(cid, mult) in &n.children {
            let cw = dag.nodes[cid].wires.max(1) as usize;
            for _ in 0..mult {
                if offset + cw > nw {
                    break;
                }
                stream_primitive_gates(dag, cid, &qmap[offset..offset + cw], out)?;
                offset += cw;
            }
        }
    } else {
        for &(cid, mult) in &n.children {
            let cw = dag.nodes[cid].wires.min(n.wires).max(1) as usize;
            for _ in 0..mult {
                stream_primitive_gates(dag, cid, &qmap[..cw], out)?;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct PaMapping {
    n: usize,
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
    inf1: usize,
    inf2: usize,
    out: usize,
    scratch: usize,
    pa_state: usize,
}

impl PaMapping {
    fn map(&self, q: usize) -> Result<usize, String> {
        let n = self.n;
        let local = if q < n {
            self.x1 + q
        } else if q < 2 * n {
            self.y1 + (q - n)
        } else if q < 3 * n {
            self.x2 + (q - 2 * n)
        } else if q < 4 * n {
            self.y2 + (q - 3 * n)
        } else if q == 4 * n {
            self.inf1
        } else if q == 4 * n + 1 {
            self.inf2
        } else if q < self.pa_state {
            self.out
                .checked_add(q - (4 * n + 2))
                .ok_or_else(|| "scalar_mul point-add output mapping overflow".to_string())?
        } else {
            self.scratch
                .checked_add(q - self.pa_state)
                .ok_or_else(|| "scalar_mul point-add scratch mapping overflow".to_string())?
        };
        Ok(local)
    }
}

fn emit_mapped_gate<F>(
    gate: PrimitiveGate,
    map: impl Fn(usize) -> Result<usize, String>,
    out: &mut F,
) -> Result<(), String>
where
    F: FnMut(PrimitiveGate) -> Result<(), String>,
{
    let mapped = match gate {
        PrimitiveGate::X(q) => PrimitiveGate::X(map(q)?),
        PrimitiveGate::Cx(c, t) => PrimitiveGate::Cx(map(c)?, map(t)?),
        PrimitiveGate::Ccx(a, b, t) => PrimitiveGate::Ccx(map(a)?, map(b)?, map(t)?),
        PrimitiveGate::Swap(a, b) => PrimitiveGate::Swap(map(a)?, map(b)?),
        PrimitiveGate::Measure(q) => PrimitiveGate::Measure(map(q)?),
        PrimitiveGate::Reset(q) => PrimitiveGate::Reset(map(q)?),
    };
    out(mapped)
}

fn apply_point_add<F>(
    circuit: &WireCircuit,
    mapping: PaMapping,
    qmap: &[usize],
    out: &mut F,
) -> Result<(), String>
where
    F: FnMut(PrimitiveGate) -> Result<(), String>,
{
    let map_outer = |q: usize| -> Result<usize, String> {
        let local_scalar = mapping.map(q)?;
        qmap.get(local_scalar).copied().ok_or_else(|| {
            format!("scalar_mul point-add references unmapped scalar wire {local_scalar}")
        })
    };
    if circuit.n_wires != mapping.pa_state + (circuit.n_wires - mapping.pa_state) {
        return Err("invalid point-add circuit width".into());
    }
    for &gate in &circuit.gates {
        emit_mapped_gate(gate, map_outer, out)?;
    }
    Ok(())
}

fn stream_lazy_scalar<F>(
    dag: &CircuitDag,
    id: DagId,
    qmap: &[usize],
    out: &mut F,
) -> Result<(), String>
where
    F: FnMut(PrimitiveGate) -> Result<(), String>,
{
    let node = &dag.nodes[id];
    let spec = node
        .lazy_scalar
        .as_ref()
        .ok_or_else(|| format!("node {id} is missing lazy scalar specification"))?;
    if spec.bits == 0 {
        return Err("scalar_mul needs at least one bit".into());
    }
    let n = spec.bits as usize;
    let pa_node = &dag.nodes[spec.point_add_node];
    let pa = pa_node.wire.as_ref().ok_or_else(|| {
        format!(
            "scalar_mul node {id} needs materialized point_add node {}",
            spec.point_add_node
        )
    })?;
    let expected_state = super::wires::point_add_state_wires(spec.bits);
    if pa.state_wires != expected_state {
        return Err(format!(
            "scalar_mul point_add state width {} does not match expected {}",
            pa.state_wires, expected_state
        ));
    }
    let state = super::wires::scalar_mul_state_wires(spec.bits);
    let acc_base = state;
    let bank = 2 * n + 1;
    let acc = |idx: usize| acc_base + idx * bank;
    let de_base = acc_base + (n + 1) * bank;
    let de_step = 2 * bank;
    let d_bank = |step: usize| de_base + step * de_step;
    let e_bank = |step: usize| d_bank(step) + bank;
    let temp = de_base + n * de_step;
    let scratch = temp + 1;
    let pa_scratch = pa.n_wires - pa.state_wires;
    let total = scratch + pa_scratch;
    if total > node.wires as usize || total > qmap.len() {
        return Err(format!(
            "scalar_mul layout needs {total} qubits but node has {} and call supplies {}",
            node.wires,
            qmap.len()
        ));
    }
    let map_bit = |q: usize| -> Result<usize, String> {
        qmap.get(q)
            .copied()
            .ok_or_else(|| format!("scalar_mul references unmapped local wire {q}"))
    };
    let pa_map = |out_base: usize,
                  x1: usize,
                  y1: usize,
                  inf1: usize,
                  x2: usize,
                  y2: usize,
                  inf2: usize| PaMapping {
        n,
        x1,
        y1,
        x2,
        y2,
        inf1,
        inf2,
        out: out_base,
        scratch,
        pa_state: pa.state_wires,
    };
    // A_0 = infinity: x = 0, y = 0, inf = 1.
    out(PrimitiveGate::X(map_bit(acc(0) + 2 * n)?))?;
    let k_base = 0usize;
    let px_base = n;
    let py_base = 2 * n;
    let out_xy = 3 * n;
    let out_inf = 5 * n;
    // Forward double-and-add into compact per-step result banks.
    for step in 0..n {
        let bit_i = n - 1 - step;
        let a_s = acc(step);
        let d_s = d_bank(step);
        let e_s = e_bank(step);
        let dbl = pa_map(d_s, a_s, a_s + n, a_s + 2 * n, a_s, a_s + n, a_s + 2 * n);
        apply_point_add(pa, dbl, qmap, out)?;
        let add = pa_map(e_s, d_s, d_s + n, d_s + 2 * n, px_base, py_base, temp);
        apply_point_add(pa, add, qmap, out)?;
        let target = acc(step + 1);
        let k_bit = map_bit(k_base + bit_i)?;
        let tmp = map_bit(temp)?;
        for b in 0..bank {
            let d = map_bit(d_s + b)?;
            let e = map_bit(e_s + b)?;
            let t = map_bit(target + b)?;
            // target ^= d ^ (k & (d ^ e)), with temp restored to zero.
            out(PrimitiveGate::Cx(d, tmp))?;
            out(PrimitiveGate::Cx(e, tmp))?;
            out(PrimitiveGate::Cx(d, t))?;
            out(PrimitiveGate::Ccx(k_bit, tmp, t))?;
            out(PrimitiveGate::Cx(e, tmp))?;
            out(PrimitiveGate::Cx(d, tmp))?;
        }
    }
    // Copy final accumulator into the state output wires.
    let final_acc = acc(n);
    for b in 0..2 * n {
        out(PrimitiveGate::Cx(
            map_bit(final_acc + b)?,
            map_bit(out_xy + b)?,
        ))?;
    }
    out(PrimitiveGate::Cx(
        map_bit(final_acc + 2 * n)?,
        map_bit(out_inf)?,
    ))?;
    // Uncompute every step in reverse, clearing all accumulator and result banks.
    for step in (0..n).rev() {
        let bit_i = n - 1 - step;
        let a_s = acc(step);
        let d_s = d_bank(step);
        let e_s = e_bank(step);
        let target = acc(step + 1);
        let k_bit = map_bit(k_base + bit_i)?;
        let tmp = map_bit(temp)?;
        for b in 0..bank {
            let d = map_bit(d_s + b)?;
            let e = map_bit(e_s + b)?;
            let t = map_bit(target + b)?;
            out(PrimitiveGate::Cx(d, tmp))?;
            out(PrimitiveGate::Cx(e, tmp))?;
            out(PrimitiveGate::Cx(d, t))?;
            out(PrimitiveGate::Ccx(k_bit, tmp, t))?;
            out(PrimitiveGate::Cx(e, tmp))?;
            out(PrimitiveGate::Cx(d, tmp))?;
        }
        let add = pa_map(e_s, d_s, d_s + n, d_s + 2 * n, px_base, py_base, temp);
        apply_point_add(pa, add, qmap, out)?;
        let dbl = pa_map(d_s, a_s, a_s + n, a_s + 2 * n, a_s, a_s + n, a_s + 2 * n);
        apply_point_add(pa, dbl, qmap, out)?;
    }
    // Clear A_0's infinity bit after all uses are uncomputed.
    out(PrimitiveGate::X(map_bit(acc(0) + 2 * n)?))?;
    Ok(())
}

/// Execute a circuit DAG on a computational basis state, one primitive gate at a time.
pub fn execute_dag_basis(
    dag: &CircuitDag,
    root: DagId,
    initial: &PackedBits,
) -> Result<BasisExecution, String> {
    let required = dag.nodes[root].wires.max(1) as usize;
    if initial.n_bits() != required {
        return Err(format!(
            "initial state has {} qubits but circuit root needs {}",
            initial.n_bits(),
            required
        ));
    }
    let qmap: Vec<usize> = (0..required).collect();
    let mut machine = Machine {
        state: initial.clone(),
        measurements: Vec::new(),
        gates_applied: 0,
    };
    stream_primitive_gates(dag, root, &qmap, &mut |gate| machine.apply(gate))?;
    Ok(BasisExecution {
        state: machine.state,
        measurements: machine.measurements,
        gates_applied: machine.gates_applied,
    })
}

/// Check exact packed-limbs equality of two basis states.
pub fn check_exact_basis_state(actual: &PackedBits, expected: &PackedBits) -> Result<(), String> {
    if actual.n_bits() != expected.n_bits() {
        return Err(format!(
            "basis state width mismatch: {} vs {}",
            actual.n_bits(),
            expected.n_bits()
        ));
    }
    if actual.limbs() != expected.limbs() {
        let first = (0..actual.n_bits()).find(|&i| {
            actual.get(i).unwrap_or(false) != expected.get(i).unwrap_or(false)
        });
        return Err(format!(
            "basis state mismatch in packed limbs, first differing qubit {:?}",
            first
        ));
    }
    Ok(())
}

/// Check that all qubits from `state_wires` through the top are zero on exit.
pub fn check_zero_ancilla_exit(state: &PackedBits, state_wires: usize) -> Result<(), String> {
    if state_wires > state.n_bits() {
        return Err(format!(
            "state_wires {} exceeds total qubits {}",
            state_wires,
            state.n_bits()
        ));
    }
    if let Some(q) = state.first_set_from(state_wires) {
        return Err(format!(
            "ancilla leak: qubit {} exited as 1 (ancilla range {}..{})",
            q,
            state_wires,
            state.n_bits()
        ));
    }
    Ok(())
}

/// A flat bit-indexed reversible circuit built from primitive gates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireCircuit {
    pub n_wires: usize,
    pub state_wires: usize,
    pub gates: Vec<PrimitiveGate>,
}

impl WireCircuit {
    /// Full-width Cuccaro ripple-carry adder: b <- (a + b) mod 2^bits.
    /// Qubits 0..bits are a, bits..2*bits are b, and the final qubit is the
    /// single carry ancilla, which returns to zero.
    pub fn cuccaro_add(bits: u16) -> Result<Self, String> {
        if bits == 0 {
            return Err("cuccaro_add needs at least one bit".into());
        }
        let n = bits as usize;
        let carry = 2 * n;
        let mut gates = Vec::new();
        let maj = |gates: &mut Vec<PrimitiveGate>, prev: usize, b: usize, a: usize| {
            gates.push(PrimitiveGate::Cx(a, b));
            gates.push(PrimitiveGate::Cx(a, prev));
            gates.push(PrimitiveGate::Ccx(prev, b, a));
        };
        let uma = |gates: &mut Vec<PrimitiveGate>, prev: usize, b: usize, a: usize| {
            gates.push(PrimitiveGate::Ccx(prev, b, a));
            gates.push(PrimitiveGate::Cx(a, prev));
            gates.push(PrimitiveGate::Cx(prev, b));
        };
        for i in 0..n {
            let prev = if i == 0 { carry } else { i - 1 };
            maj(&mut gates, prev, n + i, i);
        }
        for i in (0..n).rev() {
            let prev = if i == 0 { carry } else { i - 1 };
            uma(&mut gates, prev, n + i, i);
        }
        Ok(WireCircuit {
            n_wires: 2 * n + 1,
            state_wires: 2 * n,
            gates,
        })
    }

    /// Controlled full-width Cuccaro adder: b <- (b + ctrl*a) mod 2^bits.
    /// Qubits 0..bits are a, bits..2*bits are b, qubit 2*bits is ctrl.
    /// The remaining n+1 qubits are clean ancillas and return to zero.
    pub fn cuccaro_cadd(bits: u16) -> Result<Self, String> {
        if bits == 0 {
            return Err("cuccaro_cadd needs at least one bit".into());
        }
        let n = bits as usize;
        let ctrl = 2 * n;
        let eff_base = 2 * n + 1;
        let carry = eff_base + n;
        let mut gates = Vec::new();
        let maj = |gates: &mut Vec<PrimitiveGate>, prev: usize, b: usize, a: usize| {
            gates.push(PrimitiveGate::Cx(a, b));
            gates.push(PrimitiveGate::Cx(a, prev));
            gates.push(PrimitiveGate::Ccx(prev, b, a));
        };
        let uma = |gates: &mut Vec<PrimitiveGate>, prev: usize, b: usize, a: usize| {
            gates.push(PrimitiveGate::Ccx(prev, b, a));
            gates.push(PrimitiveGate::Cx(a, prev));
            gates.push(PrimitiveGate::Cx(prev, b));
        };
        // a_eff[i] = ctrl & a[i].
        for i in 0..n {
            gates.push(PrimitiveGate::Ccx(ctrl, i, eff_base + i));
        }
        for i in 0..n {
            let prev = if i == 0 { carry } else { eff_base + i - 1 };
            maj(&mut gates, prev, n + i, eff_base + i);
        }
        for i in (0..n).rev() {
            let prev = if i == 0 { carry } else { eff_base + i - 1 };
            uma(&mut gates, prev, n + i, eff_base + i);
        }
        // Uncompute a_eff; a_eff still holds ctrl & a.
        for i in 0..n {
            gates.push(PrimitiveGate::Ccx(ctrl, i, eff_base + i));
        }
        Ok(WireCircuit {
            n_wires: 3 * n + 2,
            state_wires: 2 * n + 1,
            gates,
        })
    }
}

/// Execute a flat wire circuit on a computational basis state, one gate at a time.
pub fn execute_wire_basis(
    circuit: &WireCircuit,
    initial: &PackedBits,
) -> Result<BasisExecution, String> {
    if initial.n_bits() != circuit.n_wires {
        return Err(format!(
            "initial state has {} qubits but circuit has {}",
            initial.n_bits(),
            circuit.n_wires
        ));
    }
    let mut machine = Machine {
        state: initial.clone(),
        measurements: Vec::new(),
        gates_applied: 0,
    };
    for &gate in &circuit.gates {
        machine.apply(gate)?;
    }
    Ok(BasisExecution {
        state: machine.state,
        measurements: machine.measurements,
        gates_applied: machine.gates_applied,
    })
}

/// Check forward/inverse exact state restoration for a flat wire circuit.
pub fn check_wire_reversibility(
    circuit: &WireCircuit,
    initial: &PackedBits,
) -> Result<ReversibilityReport, String> {
    if initial.n_bits() != circuit.n_wires {
        return Err(format!(
            "initial state has {} qubits but circuit has {}",
            initial.n_bits(),
            circuit.n_wires
        ));
    }
    let mut state = initial.clone();
    for &gate in &circuit.gates {
        gate.inverse()?;
        gate.apply(&mut state)?;
    }
    let forward_state = state.clone();
    let forward_changed = !forward_state.exact_equals(initial);
    for &gate in circuit.gates.iter().rev() {
        gate.inverse()?.apply(&mut state)?;
    }
    let restored_exact = state.exact_equals(initial);
    if !restored_exact {
        return Err("wire circuit inverse did not restore exact basis state".into());
    }
    Ok(ReversibilityReport {
        forward_state,
        forward_changed,
        restored_exact,
        gates: circuit.gates.len(),
    })
}

/// Execute a reversible basis circuit forward, then apply its inverse gate
/// stream, and require exact state restoration.
pub fn check_reversibility(
    dag: &CircuitDag,
    root: DagId,
    initial: &PackedBits,
) -> Result<ReversibilityReport, String> {
    let required = dag.nodes[root].wires.max(1) as usize;
    if initial.n_bits() != required {
        return Err(format!(
            "initial state has {} qubits but circuit root needs {}",
            initial.n_bits(),
            required
        ));
    }
    let qmap: Vec<usize> = (0..required).collect();
    let mut gates = Vec::new();
    stream_primitive_gates(dag, root, &qmap, &mut |gate| {
        gate.inverse()?;
        gates.push(gate);
        Ok(())
    })?;
    let mut state = initial.clone();
    for &gate in &gates {
        if let PrimitiveGate::Measure(q) = gate {
            let _ = state.get(q)?;
        } else {
            gate.apply(&mut state)?;
        }
    }
    let forward_state = state.clone();
    let forward_changed = !forward_state.exact_equals(initial);
    for &gate in gates.iter().rev() {
        let inv = gate.inverse()?;
        inv.apply(&mut state)?;
    }
    let restored_exact = state.exact_equals(initial);
    if !restored_exact {
        return Err("reversibility check failed: inverse circuit did not restore exact basis state".into());
    }
    Ok(ReversibilityReport {
        forward_state,
        forward_changed,
        restored_exact,
        gates: gates.len(),
    })
}
