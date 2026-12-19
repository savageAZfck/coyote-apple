# PROOF — machine-checked gate equivalence

`coyote-apple prove <file.cy> [--fn NAME]` proves properties of a lowered
reversible gate netlist for **all inputs**, with a proof object checked by a
small independent kernel. Without `--fn`, it proves every supported
`rev host fn` in the file. It is the first proof layer in the toolchain:
static CNF miter + RUP refutation + tiny checker, rather than sampled tests.

## What is proved

For a `rev host fn` whose netlist `rev_emit` marks supported:

1. **`equiv_forward`** — for every assignment of the input bits, the
   NOT/CNOT/Toffoli netlist's outputs equal the results of an independent
   bit-vector lowering of the checked source function (64-bit two's
   complement arithmetic, structure-of-`i64` state, pure bitwise natives).
2. **`reversing_restores_every_wire`** — for every input assignment,
   running the gate list forward and then the reversed gate list restores
   every wire, ancillas included, to its initial value.

`equiv_forward` is encoded as a CNF miter (an assertion that some output
bit differs). The solver produces RUP refutations at operation and guarded
branch cut points; the kernel checks every lifted lemma, and the final empty
clause refutes the miter assertion. `reversing_restores_every_wire` is
checked by a small kernel rule: every gate is a valid involution
(NOT, CNOT, or Toffoli with distinct controls and target), so the reverse
gate list is the inverse of the forward list and restores every wire,
including ancillas, for every input.

## Cut-point composition

A whole ARX function is hard for plain CDCL. The proof instead cuts the
netlist at the emitter's operation boundaries. `rev_emit` records the
gate index and state wire blocks after each source statement (including
statements inside inlined `call`/`uncall` callees and statements inside
`RevIf` branch arms). The reference lowering records the matching
reference state values.

For a `RevIf` branch, the trace records the branch condition wire. The
reference lowering records the matching guard literal in `__guardN`
snapshots. The prover checks a guard-equality cut point first. Each state
cut point inside the branch arm is guarded: the branch condition literal
is an assumption of the local proof, and every lifted lemma carries the
negated guard literals (for nested branches, the whole guard path). A
guarded equality is emitted as a conditional clause, valid only when its
guard path is true. A cut point is used as a frontier for later cone
pruning only when it is unconditional; guarded arm equalities stay in
the global clause set and are used under their guards.

For each cut point, the prover assumes one mismatch literal, solves the
local equivalence problem over the base circuit clauses plus the already
proved cut-point equality clauses, and lifts the local RUP proof by
adding the negation of every assumption to every lemma. The lifted
clauses are RUP in the global CNF, and the last lemma implies equality of
the cut-point bits. Direct binary equality clauses then let later cones
stop at the cut-point operands. The final equalities falsify the miter
assertion clause; the empty clause then passes RUP too. The CDCL solver
remains untrusted; the kernel checks the whole lifted sequence against
the original CNF.

This closes `revtrain/sgd_step`, `arx_mv/arx`, `seal/seal` (about 3 s),
`arx/arx8` (about 3 s), `rev_if_nested/nest` (about 10 s, guarded nested
branches), `rev_if/branchmix`, `rev_compose/round_fn`,
`rev_compose/ladder`, and `hp3d_anneal/apply`.

## Verified results

```
$ coyote-apple prove examples/seal.cy --fn seal
prove — examples/seal.cy · function seal
  netlist 16492 gates · 4288 wires · 192 input bits
  miter 23139 vars · 83862 clauses
  solver: cutpoints 33 · 27982 local conflicts (untrusted)
  ✓ rup kernel: proof checked (31615 lemmas, 7497901 propagations)
  ✓ theorem equiv_forward: netlist equals source semantics for all 2^192 inputs
  ✓ theorem reversing_restores_every_wire: kernel rule checked — all 16492 gates are involutions, reverse restores all 4288 wires
  ✓ pass — machine-checked for all inputs

$ coyote-apple prove examples/arx.cy --fn arx8
prove — examples/arx.cy · function arx8
  netlist 16876 gates · 4352 wires · 192 input bits
  miter 23820 vars · 86353 clauses
  solver: cutpoints 32 · 36485 local conflicts (untrusted)
  ✓ rup kernel: proof checked (40454 lemmas, 11242128 propagations)
  ✓ theorem equiv_forward: netlist equals source semantics for all 2^192 inputs
  ✓ theorem reversing_restores_every_wire: kernel rule checked — all 16876 gates are involutions, reverse restores all 4352 wires
  ✓ pass — machine-checked for all inputs

$ coyote-apple prove examples/rev_if_nested.cy --fn nest
prove — examples/rev_if_nested.cy · function nest
  netlist 63788 gates · 26226 wires · 256 input bits
  miter 64951 vars · 221017 clauses
  solver: cutpoints 20 · 14592 local conflicts (untrusted)
  ✓ rup kernel: proof checked (15533 lemmas, 262801061 propagations)
  ✓ theorem equiv_forward: netlist equals source semantics for all 2^256 inputs
  ✓ theorem reversing_restores_every_wire: kernel rule checked — all 63788 gates are involutions, reverse restores all 26226 wires
  ✓ pass — machine-checked for all inputs
```

Each stored proof re-checks without the solver under the same 15 s
ceiling:

```
$ coyote-apple prove examples/rev_if_nested.cy --fn nest -o /tmp/nest.proof.json
$ coyote-apple prove examples/rev_if_nested.cy --fn nest --check /tmp/nest.proof.json
  solver: skipped — checking the stored proof
  ✓ rup kernel: proof checked (15533 lemmas, 262801061 propagations)
  ✓ pass — machine-checked for all inputs
```

A truncated proof or a non-RUP lemma fails with exit code 1.

## Trusted base

Only these parts are trusted:

- `src/rup.rs` — the RUP proof kernel. It takes a CNF and a sequence of
  clauses ending in the empty clause, assumes each clause's negation, and
  requires unit propagation to derive a conflict. It also holds the small
  reversal rule `check_reversing`: a list of valid NOT/CNOT/Toffoli
  involutions has the reversed list as its inverse.
- The CNF encodings in `src/gateproof.rs`: Tseitin gate clauses for
  NOT/CNOT/Toffoli, the independent bit-vector reference lowering from
  the checked AST, the cut-point assignments from the emitter trace, and
  the miter wiring.
- The parser/typechecker that produces the AST and the netlist JSON read
  from `rev_emit` as the artifact under test.

**Untrusted:** the CDCL solver (its proof is re-checked), and the
`rev_emit` emitter itself (its output is compared to the independent
reference, not trusted). A bug in the solver cannot make a bad proof
pass; a bug in the encoders would change the theorem, so they are kept
small and documented.

## Scope

The reference lowering covers the rev host subset: `let`, `+=`, `-=`,
`^=`, `<=>`, `return`, `i64` and struct-of-`i64` args, `RevIf` with
boolean/comparison predicates, pure bitwise natives (`bitand`, `bitor`,
`bitxor`, `shl`, `shr`, `rotl`, `ror` with constant amount), forward
composition calls `x = g(x, ctx)`, and `uncall g(...)` via
`rev_lower::inverse_hfn`. Nested composition is lowered recursively and
its statement boundaries are included in the cut-point trace.

Tests: `tests/gateproof.sh` proves `sgd_step`, `arx_mv`, `seal`,
`arx8`, and `nest` for all inputs under a strict `< 15 s` ceiling per
run, then re-checks each stored proof under the same ceiling with the
solver skipped; `cargo test --release --offline` covers the RUP kernel
and solver.
