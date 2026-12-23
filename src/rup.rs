//! rup.rs — the small trusted proof kernel for `coyote-apple prove`.
//!
//! A proof is a sequence of clauses ending in the empty clause. Each clause
//! must be **RUP** (reverse unit propagation) with respect to the original
//! CNF plus the clauses accepted before it:
//!
//!   assume the negation of the clause; if unit propagation over the
//!   formula derives a conflict, the clause is a sound consequence.
//!
//! Only this file is trusted. The CNF encoder, the reference lowering, and
//! the CDCL solver live in `gateproof.rs`; a bug in any of them cannot make
//! a bad proof pass, because every lemma is re-checked here.
//!
//! This checker is deliberately small and dependency-free.

/// Result of checking a proof.
#[derive(Debug, Clone)]
pub struct Checked {
    pub proof_lemmas: usize,
    pub propagations: usize,
}

#[inline]
fn lit_index(l: i32) -> usize {
    let v = l.unsigned_abs() as usize;
    let sign = if l < 0 { 1 } else { 0 };
    2 * (v - 1) + sign
}

struct State {
    /// The growing formula: original CNF plus accepted lemmas. Literal order
    /// inside a clause changes as watched positions are swapped.
    clauses: Vec<Vec<i32>>,
    /// Two-watched-literal lists keyed by literal index.
    watches: Vec<Vec<usize>>,
    has_empty: bool,
    /// Root-level assignments implied by CNF unit clauses, computed once.
    base: Vec<i8>,
    /// Unit lemmas accepted so far (normally very few).
    derived_units: Vec<i32>,
    /// Epoch-marked lemma assignment arrays: 0 = unassigned, 1 = true, -1 = false.
    val: Vec<i8>,
    epoch: Vec<u32>,
    cur: u32,
    propagations: usize,
}

impl State {
    fn assign_base(&mut self, l: i32, queue: &mut Vec<i32>) -> Result<(), ()> {
        let v = l.unsigned_abs() as usize;
        let want: i8 = if l > 0 { 1 } else { -1 };
        if self.base[v] != 0 {
            return if self.base[v] == want { Ok(()) } else { Err(()) };
        }
        self.base[v] = want;
        queue.push(l);
        Ok(())
    }

    fn assign(&mut self, l: i32, queue: &mut Vec<i32>) -> Result<(), ()> {
        let v = l.unsigned_abs() as usize;
        let want: i8 = if l > 0 { 1 } else { -1 };
        if self.base[v] != 0 {
            return if self.base[v] == want { Ok(()) } else { Err(()) };
        }
        if self.epoch[v] == self.cur {
            if self.val[v] == want {
                return Ok(());
            }
            return Err(());
        }
        self.epoch[v] = self.cur;
        self.val[v] = want;
        queue.push(l);
        Ok(())
    }

    #[inline]
    fn value(&self, v: usize) -> i8 {
        if self.base[v] != 0 {
            self.base[v]
        } else if self.epoch[v] == self.cur {
            self.val[v]
        } else {
            0
        }
    }

    /// Unit propagation from `queue` using two watched literals. Returns
    /// true on conflict.
    fn propagate(&mut self, queue: &mut Vec<i32>, base_mode: bool) -> bool {
        let mut head = 0usize;
        while head < queue.len() {
            let p = queue[head];
            head += 1;
            self.propagations += 1;
            let false_lit = -p;
            let wi = lit_index(false_lit);
            let ws = std::mem::take(&mut self.watches[wi]);
            let mut keep: Vec<usize> = Vec::with_capacity(ws.len());
            let mut conflict = false;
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
                    keep.push(ci);
                    continue;
                };
                if self.value(other.unsigned_abs() as usize) == (if other > 0 { 1 } else { -1 }) {
                    keep.push(ci);
                    continue;
                }
                let mut repl: Option<usize> = None;
                for k in 2..clen {
                    let lit = self.clauses[ci][k];
                    let a = self.value(lit.unsigned_abs() as usize);
                    if a != (if lit > 0 { -1 } else { 1 }) {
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
                    self.watches[lit_index(new_lit)].push(ci);
                    continue;
                }
                keep.push(ci);
                let a_other = self.value(other.unsigned_abs() as usize);
                let other_false = a_other == (if other > 0 { -1 } else { 1 });
                let other_unassigned = a_other == 0;
                if other_false {
                    conflict = true;
                } else if other_unassigned
                    && if base_mode {
                        self.assign_base(other, queue).is_err()
                    } else {
                        self.assign(other, queue).is_err()
                    }
                {
                    conflict = true;
                }
                if conflict {
                    keep.extend_from_slice(&ws[i..]);
                    break;
                }
            }
            self.watches[wi] = keep;
            if conflict {
                return true;
            }
        }
        false
    }
}

/// Check a RUP refutation `proof` of `cnf`.
///
/// `nvars` is the number of variables; literals are DIMACS signed integers
/// in `1..=nvars`. Returns `Ok` only if every lemma passes RUP and the
/// proof ends with the empty clause.
pub fn check(nvars: usize, cnf: &[Vec<i32>], proof: &[Vec<i32>]) -> Result<Checked, String> {
    if nvars == 0 {
        return Err("rup: zero variables".into());
    }
    if proof.is_empty() {
        return Err("rup: empty proof".into());
    }
    for (name, cls) in [("cnf", cnf), ("proof", proof)] {
        for (i, cl) in cls.iter().enumerate() {
            for &l in cl {
                let v = l.unsigned_abs() as usize;
                if l == 0 || v == 0 || v > nvars {
                    return Err(format!(
                        "rup: {name} clause {i} has literal {l} outside 1..={nvars}"
                    ));
                }
            }
        }
    }
    if proof.last().map(|c| c.is_empty()) != Some(true) {
        return Err("rup: proof does not end with the empty clause".into());
    }

    let n_watch = 2 * nvars;
    let mut st = State {
        clauses: Vec::with_capacity(cnf.len() + proof.len()),
        watches: vec![Vec::new(); n_watch],
        has_empty: false,
        base: vec![0; nvars + 1],
        derived_units: Vec::new(),
        val: vec![0; nvars + 1],
        epoch: vec![0; nvars + 1],
        cur: 0,
        propagations: 0,
    };
    let add = |cl: &Vec<i32>, st: &mut State, track_unit: bool| {
        let ci = st.clauses.len();
        if cl.is_empty() {
            st.has_empty = true;
        }
        if track_unit && cl.len() == 1 {
            st.derived_units.push(cl[0]);
        }
        if cl.len() >= 2 {
            st.watches[lit_index(cl[0])].push(ci);
            st.watches[lit_index(cl[1])].push(ci);
        }
        st.clauses.push(cl.clone());
    };
    let mut queue: Vec<i32> = Vec::with_capacity(nvars + 16);
    for cl in cnf {
        add(cl, &mut st, false);
    }
    // Compute root unit propagation once. Its assignments are valid premises
    // for every lemma; re-scanning thousands of unit clauses per lemma made
    // checking large proofs unnecessarily quadratic.
    for cl in cnf {
        if cl.len() == 1 && !st.has_empty {
            if st.assign_base(cl[0], &mut queue).is_err() {
                st.has_empty = true;
            }
        }
    }
    if !st.has_empty && st.propagate(&mut queue, true) {
        st.has_empty = true;
    }

    let derived_units = st.derived_units.len();
    let _ = derived_units;
    for (pi, lemma) in proof.iter().enumerate() {
        st.cur = st.cur.wrapping_add(1);
        if st.cur == 0 {
            st.epoch.fill(0);
            st.cur = 1;
        }
        queue.clear();
        // Assumptions: the negation of every literal in the lemma.
        let mut conflict = st.has_empty;
        if !conflict {
            for &l in lemma {
                if st.assign(-l, &mut queue).is_err() {
                    conflict = true;
                    break;
                }
            }
        }
        if !conflict {
            let nu = st.derived_units.len();
            for ui in 0..nu {
                let u = st.derived_units[ui];
                if st.assign(u, &mut queue).is_err() {
                    conflict = true;
                    break;
                }
            }
        }
        if !conflict {
            conflict = st.propagate(&mut queue, false);
        }
        if !conflict {
            return Err(format!(
                "rup: lemma {pi} is not RUP ({} literals, no conflict)",
                lemma.len()
            ));
        }
        add(lemma, &mut st, true);
    }

    Ok(Checked {
        proof_lemmas: proof.len(),
        propagations: st.propagations,
    })
}

/// Kernel rule for the reversal theorem. A gate from the NOT/CNOT/Toffoli
/// set is an involution on any wire state (its target toggle uses only
/// controls and not the target). Therefore for any list G of such gates,
/// running G forward and then G in reverse order restores every wire.
/// This function checks that the cited gates are in range and each gate is
/// a valid involution; the proof generator's reverse pass is the reverse of
/// this exact list. This is a trusted rule, kept small and explicit.
pub fn check_reversing(
    n_wires: usize,
    gates: &[(u8, usize, usize, usize)],
) -> Result<usize, String> {
    for (i, &(kind, a, b, t)) in gates.iter().enumerate() {
        let ok = match kind {
            0 => t < n_wires,
            1 => a < n_wires && b < n_wires && a != b,
            2 => a < n_wires && b < n_wires && t < n_wires && a != b && a != t && b != t,
            _ => false,
        };
        if !ok {
            return Err(format!("rup: gate {i} is not a valid involution"));
        }
    }
    Ok(gates.len())
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn accepts_contradictory_units() {
        let cnf = vec![vec![1], vec![-1]];
        let p = check(1, &cnf, &[vec![]]).unwrap();
        assert_eq!(p.proof_lemmas, 1);
    }

    #[test]
    fn rejects_non_rup() {
        let cnf = vec![vec![1, 2]];
        let e = check(2, &cnf, &[vec![1], vec![]]).unwrap_err();
        assert!(e.contains("not RUP"), "{e}");
    }

    #[test]
    fn accepts_a_resolution_proof() {
        // (x∨y) ∧ (¬x∨y) ∧ (x∨¬y) ∧ (¬x∨¬y) is UNSAT.
        let cnf = vec![
            vec![1, 2],
            vec![-1, 2],
            vec![1, -2],
            vec![-1, -2],
        ];
        // Resolve to y, then refute with the empty clause.
        let ok = check(2, &cnf, &[vec![2], vec![]]).unwrap();
        assert_eq!(ok.proof_lemmas, 2);
        // ¬y is not implied by (x∨y) ∧ (¬x∨y).
        let bad = check(2, &[vec![1, 2], vec![-1, 2]], &[vec![-2], vec![]]);
        assert!(bad.is_err());
    }
}
