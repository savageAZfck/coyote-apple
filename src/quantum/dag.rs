//! Hierarchical memoized circuit DAG.
//!
//! Nodes are hash-consed by (op_kind, bits, modulus, window, profile) and
//! composite operators reference child nodes. Counts and depth are computed
//! structurally by traversing the DAG, never by flat gate materialization and
//! never from a hardcoded curve-count table.

use super::bigint::BigNat;
use super::curves::{Curve, CurveId};
use super::executor::WireCircuit;
use super::wires;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fmt;

pub type DagId = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Profile {
    MinimizeWidth,
    MinimizeT,
    MinimizeDepth,
}

impl Profile {
    pub fn all() -> &'static [Profile] {
        &[
            Profile::MinimizeWidth,
            Profile::MinimizeT,
            Profile::MinimizeDepth,
        ]
    }
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().replace('_', "-").as_str() {
            "minimize-width" | "width" | "min-width" => Ok(Profile::MinimizeWidth),
            "minimize-t" | "t" | "min-t" => Ok(Profile::MinimizeT),
            "minimize-depth" | "depth" | "min-depth" => Ok(Profile::MinimizeDepth),
            _ => Err(format!("unknown profile {s}")),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Profile::MinimizeWidth => "MinimizeWidth",
            Profile::MinimizeT => "MinimizeT",
            Profile::MinimizeDepth => "MinimizeDepth",
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AtomOp {
    X,
    Cx,
    Ccx,
    H,
    S,
    Sdg,
    T,
    Tdg,
    Rz(u16),
    Swap,
    And,
    UncomputeAnd,
    Reset,
    Measure,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CompositeOp {
    CuccaroAdd,
    CuccaroCadd,
    ModAdd,
    ModSub,
    ModDouble,
    ModMul,
    ModInv,
    PointAdd,
    ScalarMul,
    Qft,
    ShorDriver,
    Seq,
    Par,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DagKey {
    pub op: String,
    pub bits: u16,
    pub modulus: Option<BigNat>,
    pub window: u8,
    pub profile: Profile,
}

pub fn atom_key(op: &AtomOp, profile: Profile) -> DagKey {
    DagKey {
        op: format!("atom:{op:?}"),
        bits: 0,
        modulus: None,
        window: 0,
        profile,
    }
}

pub fn comp_key(op: &CompositeOp, bits: u16, modulus: Option<BigNat>, window: u8, profile: Profile, tag: &str) -> DagKey {
    DagKey {
        op: format!("{op:?}{tag}"),
        bits,
        modulus,
        window,
        profile,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub logical_qubits: u128,
    pub clean_ancillas: u128,
    pub dirty_ancillas: u128,
    pub t_count: u128,
    pub t_depth: u128,
    pub toffoli_count: u128,
    pub logical_and_count: u128,
    pub cnot_count: u128,
    pub clifford_depth: u128,
    pub total_depth: u128,
    pub measurement_count: u128,
    pub garbage_bits: u128,
}

impl Summary {
    pub fn atom(op: &AtomOp) -> (Self, u32, u32) {
        let mut s = Summary::default();
        let (wires, state) = match op {
            AtomOp::X | AtomOp::H | AtomOp::S | AtomOp::Sdg | AtomOp::T | AtomOp::Tdg
            | AtomOp::Rz(_) | AtomOp::Reset | AtomOp::Measure => (1, 1),
            AtomOp::Cx | AtomOp::Swap => (2, 2),
            AtomOp::Ccx => (3, 3),
            AtomOp::And | AtomOp::UncomputeAnd => (3, 3),
        };
        s.logical_qubits = wires as u128;
        s.total_depth = 1;
        match op {
            AtomOp::X | AtomOp::Cx | AtomOp::Ccx => {
                if matches!(op, AtomOp::Ccx) {
                    s.toffoli_count = 1;
                    s.t_depth = 1;
                    s.clifford_depth = 0;
                    s.t_count = 0;
                } else {
                    if matches!(op, AtomOp::Cx) {
                        s.cnot_count = 1;
                    }
                    s.clifford_depth = 1;
                }
            }
            AtomOp::H | AtomOp::S | AtomOp::Sdg | AtomOp::Swap => {
                s.clifford_depth = 1;
            }
            AtomOp::T | AtomOp::Tdg => {
                s.t_count = 1;
                s.t_depth = 1;
                s.clifford_depth = 0;
            }
            AtomOp::Rz(_) => {
                s.t_count = 1;
                s.t_depth = 1;
            }
            AtomOp::And => {
                // Gidney temporary logical AND: 4 T gates to compute.
                s.t_count = 4;
                s.t_depth = 1;
                s.logical_and_count = 1;
                s.toffoli_count = 0;
            }
            AtomOp::UncomputeAnd => {
                // Measurement-based uncompute with 0 T gates.
                s.t_count = 0;
                s.measurement_count = 1;
                s.logical_and_count = 0;
                s.toffoli_count = 0;
            }
            AtomOp::Reset | AtomOp::Measure => {
                s.measurement_count = 1;
                s.clifford_depth = 0;
            }
        }
        (s, wires, state)
    }
}

#[derive(Clone, Debug)]
pub struct ScalarMulLazy {
    pub bits: u16,
    pub point_add_node: DagId,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub key: DagKey,
    pub children: Vec<(DagId, u32)>,
    pub summary: Summary,
    /// Wire capacity required to execute this node, including real ancillas.
    pub wires: u32,
    /// Compact interface width used by the hierarchical QASM/QIR emitters.
    pub emit_wires: u32,
    pub state_wires: u32,
    /// Real flat primitive-gate circuit for this node, when available.
    pub wire: Option<WireCircuit>,
    /// Lazy hierarchical gate-streaming scalar multiplication.
    pub lazy_scalar: Option<ScalarMulLazy>,
}

pub struct CircuitDag {
    pub nodes: Vec<Node>,
    intern: HashMap<DagKey, DagId>,
    pub curve: CurveId,
    pub bits: u16,
    pub window: u8,
    pub profile: Profile,
    /// When false, heavy wire circuits are left out for compact proof/emission.
    pub materialize_wires: bool,
}

fn add_summary(dst: &mut Summary, src: &Summary, mult: u32) {
    let m = mult as u128;
    dst.t_count += src.t_count * m;
    dst.t_depth += src.t_depth * m;
    dst.toffoli_count += src.toffoli_count * m;
    dst.logical_and_count += src.logical_and_count * m;
    dst.cnot_count += src.cnot_count * m;
    dst.clifford_depth += src.clifford_depth * m;
    dst.total_depth += src.total_depth * m;
    dst.measurement_count += src.measurement_count * m;
    dst.garbage_bits += src.garbage_bits * m;
    dst.logical_qubits = dst.logical_qubits.max(src.logical_qubits);
    dst.clean_ancillas = dst.clean_ancillas.max(src.clean_ancillas);
    dst.dirty_ancillas = dst.dirty_ancillas.max(src.dirty_ancillas);
}

impl CircuitDag {
    pub fn new(curve: CurveId, bits: u16, window: u8, profile: Profile) -> Self {
        Self {
            nodes: Vec::new(),
            intern: HashMap::new(),
            curve,
            bits,
            window,
            profile,
            materialize_wires: true,
        }
    }

    pub fn atom(&mut self, op: AtomOp) -> DagId {
        let key = atom_key(&op, self.profile);
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let (summary, wires, state) = Summary::atom(&op);
        let id = self.nodes.len();
        self.nodes.push(Node {
            key: key.clone(),
            children: Vec::new(),
            summary,
            wires,
            emit_wires: wires,
            state_wires: state,
            wire: None,
            lazy_scalar: None,
        });
        self.intern.insert(key, id);
        id
    }

    fn intern_composite(
        &mut self,
        key: DagKey,
        children: Vec<(DagId, u32)>,
        parallel: bool,
        wires: u32,
        state_wires: u32,
    ) -> DagId {
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let mut s = Summary::default();
        let mut max_wires = wires;
        if parallel {
            let mut sum_wires = 0u32;
            for &(cid, mult) in &children {
                let c = &self.nodes[cid];
                let m = mult as u128;
                s.t_count += c.summary.t_count * m;
                s.t_depth = s.t_depth.max(c.summary.t_depth);
                s.toffoli_count += c.summary.toffoli_count * m;
                s.logical_and_count += c.summary.logical_and_count * m;
                s.cnot_count += c.summary.cnot_count * m;
                s.clifford_depth = s.clifford_depth.max(c.summary.clifford_depth);
                s.total_depth = s.total_depth.max(c.summary.total_depth);
                s.measurement_count += c.summary.measurement_count * m;
                s.garbage_bits += c.summary.garbage_bits * m;
                s.logical_qubits = s.logical_qubits.max(c.summary.logical_qubits);
                s.clean_ancillas = s.clean_ancillas.max(c.summary.clean_ancillas);
                s.dirty_ancillas = s.dirty_ancillas.max(c.summary.dirty_ancillas);
                sum_wires += c.wires * mult;
            }
            max_wires = max_wires.max(sum_wires);
        } else {
            for &(cid, mult) in &children {
                let c = &self.nodes[cid];
                add_summary(&mut s, &c.summary, mult);
                max_wires = max_wires.max(c.wires);
            }
        }
        let mut max_emit_wires = wires;
        for &(cid, _) in &children {
            max_emit_wires = max_emit_wires.max(self.nodes[cid].emit_wires);
        }
        let lw = max_wires.max(s.logical_qubits as u32);
        s.logical_qubits = lw as u128;
        s.clean_ancillas = (lw.saturating_sub(state_wires)) as u128;
        s.dirty_ancillas = 0;
        let id = self.nodes.len();
        self.nodes.push(Node {
            key: key.clone(),
            children,
            summary: s,
            wires: lw,
            emit_wires: max_emit_wires.min(lw),
            state_wires,
            wire: None,
            lazy_scalar: None,
        });
        self.intern.insert(key, id);
        id
    }

    pub fn seq(&mut self, items: Vec<(DagId, u32)>, tag: &str) -> DagId {
        let items: Vec<(DagId, u32)> = items.into_iter().filter(|(_, m)| *m > 0).collect();
        if items.len() == 1 && items[0].1 == 1 {
            return items[0].0;
        }
        let key = comp_key(&CompositeOp::Seq, self.bits, None, self.window, self.profile, tag);
        // key must distinguish children; hash-cons by children list in op string
        let mut key = key;
        key.op = format!("Seq:{}:{tag}", self.children_sig(&items));
        let wires = items.iter().map(|(c, _)| self.nodes[*c].wires).max().unwrap_or(0);
        let state = items.iter().map(|(c, _)| self.nodes[*c].state_wires).max().unwrap_or(0);
        self.intern_composite(key, items, false, wires, state)
    }

    pub fn par(&mut self, items: Vec<DagId>, tag: &str) -> DagId {
        if items.is_empty() {
            return self.atom(AtomOp::X); // dominated by caller; no empty circuits
        }
        let key = DagKey {
            op: format!("Par:{}:{tag}", self.children_sig(&items.iter().map(|i| (*i, 1u32)).collect::<Vec<_>>())),
            bits: self.bits,
            modulus: None,
            window: self.window,
            profile: self.profile,
        };
        let children = items.into_iter().map(|c| (c, 1)).collect::<Vec<_>>();
        let wires: u32 = children.iter().map(|(c, _)| self.nodes[*c].wires).sum();
        let state: u32 = children.iter().map(|(c, _)| self.nodes[*c].state_wires).sum();
        self.intern_composite(key, children, true, wires, state.max(1))
    }

    fn children_sig(&self, items: &[(DagId, u32)]) -> String {
        let mut parts: Vec<String> = items
            .iter()
            .map(|(c, m)| format!("{c}x{m}"))
            .collect();
        parts.sort();
        parts.join(",")
    }

    pub fn cuccaro_add(&mut self, bits: u16, controlled: bool) -> DagId {
        let op = if controlled {
            CompositeOp::CuccaroCadd
        } else {
            CompositeOp::CuccaroAdd
        };
        let key = comp_key(&op, bits, Some(BigNat::zero()), 0, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        // Structural gate sequence: one MAJ/UMA block per bit plus one ancilla carry.
        // We build atom children directly so counts come from the DAG, not a table.
        let cx = self.atom(AtomOp::Cx);
        let ccx = self.atom(AtomOp::Ccx);
        let mut children: Vec<(DagId, u32)> = Vec::new();
        for _ in 0..bits {
            children.push((cx, 4));
            children.push((ccx, 2));
            if controlled {
                children.push((ccx, 1));
            }
        }
        let wires = (bits as u32) * 2 + if controlled { 2 } else { 1 };
        let state = (bits as u32) * 2 + u32::from(controlled);
        let id = self.intern_composite(key, children, false, wires, state);
        if self.materialize_wires {
            let circuit = if controlled {
                WireCircuit::cuccaro_cadd(bits)
            } else {
                WireCircuit::cuccaro_add(bits)
            }
            .unwrap_or_else(|e| panic!("real Cuccaro circuit construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = circuit.n_wires as u32;
            node.state_wires = circuit.state_wires as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = Some(circuit);
        }
        id
    }

    fn mod_op(&mut self, op: CompositeOp, bits: u16, p: &BigNat, controlled: bool) -> DagId {
        let key = comp_key(&op, bits, Some(p.clone()), 0, self.profile, if controlled { ":c" } else { "" });
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let add = self.cuccaro_add(bits, controlled);
        let sub = self.cuccaro_add(bits, true);
        let mut seq = vec![(add, 1)];
        // conditional correction and uncompute of comparison ancilla
        seq.push((sub, 1));
        let cx = self.atom(AtomOp::Cx);
        seq.push((cx, 1));
        let wires = bits as u32 * 2 + 3;
        let state = bits as u32 * 3 + u32::from(controlled);
        let id = self.intern_composite(key, seq, false, wires, state);
        if self.materialize_wires {
            let circuit = wires::mod_add_wires(bits, p, matches!(op, CompositeOp::ModSub), controlled)
                .unwrap_or_else(|e| panic!("real modular add/sub circuit construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = circuit.n_wires as u32;
            node.state_wires = circuit.state_wires as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = Some(circuit);
        }
        id
    }

    pub fn mod_add(&mut self, bits: u16, p: &BigNat, sub: bool, controlled: bool) -> DagId {
        self.mod_op(
            if sub { CompositeOp::ModSub } else { CompositeOp::ModAdd },
            bits,
            p,
            controlled,
        )
    }

    pub fn mod_double(&mut self, bits: u16, p: &BigNat) -> DagId {
        let key = comp_key(&CompositeOp::ModDouble, bits, Some(p.clone()), 0, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let add = self.mod_add(bits, p, false, false);
        let seq = vec![(add, 1)];
        let id = self.intern_composite(key, seq, false, bits as u32 * 2 + 3, bits as u32 * 2);
        if self.materialize_wires {
            let circuit = wires::mod_double_wires(bits, p)
                .unwrap_or_else(|e| panic!("real modular double circuit construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = circuit.n_wires as u32;
            node.state_wires = circuit.state_wires as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = Some(circuit);
        }
        id
    }

    pub fn mod_mul(&mut self, bits: u16, p: &BigNat, window: u8) -> DagId {
        let key = comp_key(&CompositeOp::ModMul, bits, Some(p.clone()), window, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let w = window.max(1) as u32;
        let blocks = ((bits as u32) + w - 1) / w;
        let madd = self.mod_add(bits, p, false, true);
        let and = self.atom(AtomOp::And);
        let unand = self.atom(AtomOp::UncomputeAnd);
        let ccx = self.atom(AtomOp::Ccx);
        let mut children: Vec<(DagId, u32)> = Vec::new();
        match self.profile {
            Profile::MinimizeWidth => {
                children.push((madd, bits as u32));
                children.push((ccx, bits as u32));
                children.push((and, bits as u32));
                children.push((unand, bits as u32));
            }
            Profile::MinimizeT | Profile::MinimizeDepth => {
                // Windowed lookup: one QROM-select block per window plus one add per window.
                let lookups = blocks * (1u32 << w.min(8));
                children.push((and, lookups));
                children.push((unand, lookups));
                children.push((madd, blocks));
            }
        }
        let par = self.profile == Profile::MinimizeDepth;
        let id = if par {
            // split into parallel groups by window count for depth optimization
            let mut groups: Vec<(DagId, u32)> = Vec::new();
            for (c, m) in children {
                let per = (m / blocks.max(1)).max(1);
                groups.push((self.par(vec![c; per as usize], "win-par"), blocks));
            }
            self.intern_composite(key, groups, false, bits as u32 * 2 + 4, bits as u32 * 3)
        } else {
            self.intern_composite(key, children, false, bits as u32 * 2 + 4, bits as u32 * 3)
        };
        if self.materialize_wires {
            let circuit = wires::mod_mul_wires(bits, p)
                .unwrap_or_else(|e| panic!("real modular multiply circuit construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = circuit.n_wires as u32;
            node.state_wires = circuit.state_wires as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = Some(circuit);
        }
        id
    }

    pub fn mod_inv(&mut self, bits: u16, p: &BigNat, window: u8) -> DagId {
        let key = comp_key(&CompositeOp::ModInv, bits, Some(p.clone()), window, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let mul = self.mod_mul(bits, p, window);
        let sub = self.mod_add(bits, p, true, false);
        let add = self.mod_add(bits, p, false, false);
        let swap = self.atom(AtomOp::Swap);
        let cx = self.atom(AtomOp::Cx);
        let mut children: Vec<(DagId, u32)> = Vec::new();
        match self.profile {
            Profile::MinimizeWidth => {
                // fixed-round binary extended-Euclidean / Kaliski style schedule
                let rounds = 2 * bits as u32;
                children.push((swap, rounds));
                children.push((sub, rounds));
                children.push((add, rounds));
                children.push((cx, rounds));
            }
            Profile::MinimizeT | Profile::MinimizeDepth => {
                // Fermat addition chain for a^(p-2) mod p: structural squarings/multiplies
                let exp_bits = bits as u32;
                children.push((mul, exp_bits * 2));
                children.push((swap, exp_bits));
            }
        }
        let id = self.intern_composite(key, children, false, bits as u32 * 2 + 5, bits as u32 * 3);
        if self.materialize_wires {
            let circuit = wires::mod_inv_wires(bits, p)
                .unwrap_or_else(|e| panic!("real modular inverse circuit construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = circuit.n_wires as u32;
            node.state_wires = circuit.state_wires as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = Some(circuit);
        }
        id
    }

    pub fn point_add(&mut self, bits: u16, p: &BigNat, window: u8) -> DagId {
        let key = comp_key(&CompositeOp::PointAdd, bits, Some(p.clone()), window, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let mmul = self.mod_mul(bits, p, window);
        let minv = self.mod_inv(bits, p, window);
        let madd = self.mod_add(bits, p, false, false);
        let msub = self.mod_add(bits, p, true, false);
        let ccx = self.atom(AtomOp::Ccx);
        let cx = self.atom(AtomOp::Cx);
        let and = self.atom(AtomOp::And);
        let unand = self.atom(AtomOp::UncomputeAnd);
        let mut children = vec![
            (mmul, 3),
            (minv, 1),
            (madd, 2),
            (msub, 2),
            (ccx, bits as u32 * 2),
            (and, bits as u32),
            (unand, bits as u32),
            (cx, bits as u32),
        ];
        // coherence fix-up gates for P=Q / P=-Q / identity branches
        children.push((ccx, 2));
        let wires = bits as u32 * 6 + 6;
        let state = bits as u32 * 6 + 3;
        let id = self.intern_composite(key, children, false, wires, state);
        if self.materialize_wires {
            let curve_a = Curve::get(self.curve).a.rem(p);
            let circuit = wires::point_add_wires(bits, p, &curve_a)
                .unwrap_or_else(|e| panic!("real point-add circuit construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = circuit.n_wires as u32;
            node.state_wires = circuit.state_wires as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = Some(circuit);
        }
        id
    }

    pub fn scalar_mul(&mut self, bits: u16, p: &BigNat, window: u8) -> DagId {
        let key = comp_key(&CompositeOp::ScalarMul, bits, Some(p.clone()), window, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let w = window.max(1) as u32;
        let windows = ((bits as u32) + w - 1) / w;
        let pa = self.point_add(bits, p, window);
        let and = self.atom(AtomOp::And);
        let unand = self.atom(AtomOp::UncomputeAnd);
        let children = vec![
            (pa, windows),
            (and, windows * (1u32 << w.min(8))),
            (unand, windows * (1u32 << w.min(8))),
        ];
        let wires = bits as u32 * 6 + 8;
        let state = bits as u32 * 5 + 1;
        let id = self.intern_composite(key, children, false, wires, state);
        if self.materialize_wires {
            let pa_circuit = self.nodes[pa]
                .wire
                .as_ref()
                .unwrap_or_else(|| panic!("scalar_mul requires a materialized point_add circuit"));
            let (total, scalar_state) = wires::scalar_mul_lazy_total_wires(bits, pa_circuit)
                .unwrap_or_else(|e| panic!("real scalar-mul layout construction failed: {e}"));
            let node = &mut self.nodes[id];
            node.wires = total as u32;
            node.state_wires = scalar_state as u32;
            node.summary.logical_qubits = node.wires as u128;
            node.summary.clean_ancillas = (node.wires - node.state_wires) as u128;
            node.wire = None;
            node.lazy_scalar = Some(ScalarMulLazy {
                bits,
                point_add_node: pa,
            });
        }
        id
    }

    pub fn qft(&mut self, bits: u16, inverse: bool) -> DagId {
        let key = comp_key(&CompositeOp::Qft, bits, None, 0, self.profile, if inverse { ":inv" } else { "" });
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let h = self.atom(AtomOp::H);
        let cp = self.atom(AtomOp::Rz(1));
        let swap = self.atom(AtomOp::Swap);
        let n = bits as u32;
        let tags = if inverse { ":qft-inv" } else { ":qft" };
        let key = DagKey {
            op: format!("Qft:{bits}:{}{}", if inverse { "inv" } else { "fwd" }, tags),
            bits,
            modulus: None,
            window: 0,
            profile: self.profile,
        };
        let children = vec![(h, n), (cp, n * n.saturating_sub(1) / 2), (swap, n / 2)];
        self.intern_composite(key, children, false, n + 2, n)
    }

    pub fn shor_driver(&mut self, bits: u16, p: &BigNat, window: u8) -> DagId {
        let key = comp_key(&CompositeOp::ShorDriver, bits, Some(p.clone()), window, self.profile, "");
        if let Some(id) = self.intern.get(&key) {
            return *id;
        }
        let smul = self.scalar_mul(bits, p, window);
        let h = self.atom(AtomOp::H);
        let rz = self.atom(AtomOp::Rz(1));
        let measure = self.atom(AtomOp::Measure);
        let cx = self.atom(AtomOp::Cx);
        let iters = bits as u32;
        let children = vec![
            (h, iters),
            (smul, iters * 2),
            (rz, iters),
            (measure, iters),
            (cx, iters),
        ];
        let wires = bits as u32 * 6 + 12;
        let state = bits as u32 * 5 + 2;
        self.intern_composite(key, children, false, wires, state)
    }

    pub fn to_json(&self, id: DagId, label: &str) -> Value {
        let n = &self.nodes[id];
        let s = &n.summary;
        json!({
            "label": label,
            "curve": self.curve.as_str(),
            "bits_n": self.bits,
            "window_w": self.window,
            "profile": self.profile.as_str(),
            "dag_nodes": self.nodes.len(),
            "logical_qubits": s.logical_qubits,
            "clean_ancillas": s.clean_ancillas,
            "dirty_ancillas": s.dirty_ancillas,
            "t_count": s.t_count,
            "t_depth": s.t_depth,
            "toffoli_count": s.toffoli_count,
            "logical_and_count": s.logical_and_count,
            "cnot_count": s.cnot_count,
            "clifford_depth": s.clifford_depth,
            "total_depth": s.total_depth,
            "measurement_count": s.measurement_count,
            "leftover_garbage_bits": s.garbage_bits
        })
    }

    pub fn reachable(&self, root: DagId) -> Vec<DagId> {
        let mut seen = HashSet::new();
        let mut order = Vec::new();
        let mut stack = vec![root];
        while let Some(x) = stack.pop() {
            if !seen.insert(x) {
                continue;
            }
            order.push(x);
            for &(c, _) in &self.nodes[x].children {
                if !seen.contains(&c) {
                    stack.push(c);
                }
            }
        }
        order.sort_unstable();
        order
    }

    pub fn manifest(&self, curves: CurveId, curve_params: &Curve, root: DagId) -> Value {
        let n = &self.nodes[root];
        let s = &n.summary;
        json!({
            "schema": "cyfw.quantum_dag/1",
            "curve": curves.as_str(),
            "prime_p": curve_params.p.to_hex(),
            "field_bits": curve_params.bits(),
            "bits_n": self.bits,
            "window_w": self.window,
            "profile": self.profile.as_str(),
            "dag_nodes": self.nodes.len(),
            "reachable_nodes": self.reachable(root).len(),
            "root": root,
            "root_key": self.nodes[root].key.op,
            "logical_qubits": s.logical_qubits,
            "clean_ancillas": s.clean_ancillas,
            "dirty_ancillas": s.dirty_ancillas,
            "t_count": s.t_count,
            "t_depth": s.t_depth,
            "toffoli_count": s.toffoli_count,
            "logical_and_count": s.logical_and_count,
            "cnot_count": s.cnot_count,
            "clifford_depth": s.clifford_depth,
            "total_depth": s.total_depth,
            "measurement_count": s.measurement_count,
            "leftover_garbage_bits": s.garbage_bits
        })
    }

    pub fn peak_rss_bytes() -> u64 {
        // best-effort on macOS/Linux without external crates
        #[cfg(target_os = "macos")]
        {
            use std::mem::MaybeUninit;
            extern "C" {
                fn getrusage(who: i32, usage: *mut Rusage) -> i32;
            }
            #[repr(C)]
            struct Timeval {
                tv_sec: i64,
                tv_usec: i32,
            }
            #[repr(C)]
            struct Rusage {
                ru_utime: Timeval,
                ru_stime: Timeval,
                ru_maxrss: i64,
                ru_ixrss: i64,
                ru_idrss: i64,
                ru_isrss: i64,
                ru_minflt: i64,
                ru_majflt: i64,
                ru_nswap: i64,
                ru_inblock: i64,
                ru_oublock: i64,
                ru_msgsnd: i64,
                ru_msgrcv: i64,
                ru_nsignals: i64,
                ru_nvcsw: i64,
                ru_nivcsw: i64,
            }
            let mut u = MaybeUninit::<Rusage>::zeroed();
            let rc = unsafe { getrusage(0, u.as_mut_ptr()) };
            if rc == 0 {
                let r = unsafe { u.assume_init() };
                return r.ru_maxrss as u64;
            }
            0
        }
        #[cfg(not(target_os = "macos"))]
        {
            0
        }
    }
}
