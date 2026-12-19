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
    /// The growing formula: original CNF plus accepted lemmas.
    clauses: Vec<Vec<i32>>,
    /// Occurrence lists keyed by literal index.
    occ: Vec<Vec<usize>>,
    units: Vec<i32>,
    has_empty: bool,
    /// Epoch-marked assignment arrays: 0 = unassigned, 1 = true, -1 = false.
    val: Vec<i8>,
    epoch: Vec<u32>,
    cur: u32,
    propagations: usize,
}

impl State {
    fn assign(&mut self, l: i32, queue: &mut Vec<i32>) -> Result<(), ()> {
        let v = l.unsigned_abs() as usize;
        let want: i8 = if l > 0 { 1 } else { -1 };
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
        if self.epoch[v] == self.cur {
            self.val[v]
        } else {
            0
        }
    }

    /// Unit propagation from `queue`. Returns true on conflict.
    fn propagate(&mut self, queue: &mut Vec<i32>) -> bool {
        let mut head = 0usize;
        while head < queue.len() {
            let p = queue[head];
            head += 1;
            self.propagations += 1;
            // Clauses that contain the literal now known to be false.
            let false_idx = lit_index(-p);
            let n = self.occ[false_idx].len();
            for k in 0..n {
                let ci = self.occ[false_idx][k];
                let cl = &self.clauses[ci];
                let mut sat = false;
                let mut unassigned: i32 = 0;
                let mut count = 0usize;
                for &q in cl {
                    let v = q.unsigned_abs() as usize;
                    let a = self.value(v);
                    if a == 0 {
                        unassigned = q;
                        count += 1;
                        if count > 1 {
                            break;
                        }
                    } else {
                        let lit_true = (a == 1) == (q > 0);
                        if lit_true {
                            sat = true;
                            break;
                        }
                    }
                }
                if sat {
                    continue;
                }
                if count == 0 {
                    return true;
                }
                if count == 1 && self.assign(unassigned, queue).is_err() {
                    return true;
                }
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

    let n_occ = 2 * nvars;
    let mut st = State {
        clauses: Vec::with_capacity(cnf.len() + proof.len()),
        occ: vec![Vec::new(); n_occ],
        units: Vec::new(),
        has_empty: false,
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
            st.units.push(cl[0]);
        }
        for &l in cl {
            st.occ[lit_index(l)].push(ci);
        }
        st.clauses.push(cl.clone());
    };
    for cl in cnf {
        add(cl, &mut st, true);
    }

    let mut queue: Vec<i32> = Vec::with_capacity(nvars + 16);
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
            let units = st.units.clone();
            for u in units {
                if st.assign(u, &mut queue).is_err() {
                    conflict = true;
                    break;
                }
            }
        }
        if !conflict {
            conflict = st.propagate(&mut queue);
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
