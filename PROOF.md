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

For oversized netlists (where controlled replay would exceed 300,000 gates),
`rev_emit` lowers nested `fi` branches directly under one active guard wire
per branch arm instead of replaying controlled gates. The materialized test
wire itself equals the reference then-guard (`parent & test`), and its
complement under the parent guard equals the else-guard (`parent & !test`),
so nested guards compose linearly rather than exponentially. Smaller
netlists keep the replay path unchanged.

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
`rev_compose/ladder`, and `hp3d_anneal/apply`. Bounded control flow is
also in the closed set: constant-trip `for` loops (`rev_bounded/loopmix`)
are unrolled with a cut point at every iteration boundary, and `switch`
becomes mutually exclusive guarded arm paths (`rev_bounded/swmix`).

## Self-contained proofs and the independent checker

`prove -o proof.json` embeds the miter CNF and the gate list next to the
RUP proof. `tools/verify_proof.c` is a second, zero-dependency checker
written in C with only libc and no shared code with `src/rup.rs`; it uses
fixed static storage with no heap allocation and no pointer tricks, and
re-checks the CNF range, every RUP lemma, and the gate involution rule. It
also rejects unknown or duplicate proof fields, recomputes `netlist_sha256`
over the gate list, and verifies the gate-to-CNF link: each gate is replayed
with the same symbolic Tseitin encoding as the miter encoder, and every
derived transition clause must appear verbatim in the embedded CNF.
Build it with `cc -O2 -std=c11 tools/verify_proof.c -o /tmp/verify-proof`. `--drat` and
`--cnf` export DIMACS CNF and DRAT for external tools such as
`drat-trim`. The format is documented in [PROOF_FORMAT.md](PROOF_FORMAT.md).

## Theoretical boundaries and honest guarantees

Each limit below is a mathematical or physical boundary, not a missing
feature. The toolchain works inside the boundary or fails closed.

1. **Halting problem and Rice's theorem.** Arbitrary data-dependent loops
   cannot be all-input proved. `prove` accepts only constant-trip `for`
   loops and bounded recursion; `while` and data-dependent loop bounds
   are rejected by `revck` with a bounded-termination diagnostic. This is
   what makes the fragment decidable.
2. **coNP-completeness of equivalence.** Combinational circuit
   equivalence is coNP-complete and SAT proof search is NP-hard. The
   sub-15-second runtimes hold for the structured cut-point circuits in
   `tests/gateproof.sh`, not for arbitrary unstructured boolean
   functions.
3. **No-cloning and no-deletion (Landauer/unitarity).** Reversible
   execution forbids duplicating or erasing unknown state. `revck`
   rejects irreversible updates; every gate is an involution; ancillas
   must uncompute. `rev_emit` reports residual garbage bits and the
   Landauer floor; the closed proofs emit 0 garbage bits.
4. **Cryptographic and homomorphic limits.** Reusable-key encryption
   leaks length and equality unless those are bounded; CKKS is
   approximate with a finite noise budget; arbitrary-depth FHE remains
   far slower than garbled or leveled execution.
5. **Differential privacy utility-privacy trade-off.** Exact answers on
   arbitrary queries violate differential privacy. `@dp` enforces
   conservative, fail-closed budgets and rejects non-finite or
   non-positive epsilon.
6. **FLP and CAP on the mesh.** Under a network partition, the mesh and
   fleet layers must choose between strong consistency and availability.
   They fail closed rather than claim both.
7. **Gödel's incompleteness and the trusted base.** No consistent formal
   system proves its own consistency. The tiny `src/rup.rs` kernel is
   the minimal trusted base. It is cross-checked by an independent
   implementation (`tools/verify_proof.c`) and by DRAT export, not
   eliminated.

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

The reference lowering covers the rev host subset: bounded integer
widths `u32` (32 bits), `i64`/`u64` (64 bits), `i128`/`u128` (128 bits),
struct fields of those widths, `let`, `+=`, `-=`, `^=`, `<=>`, `return`,
`RevIf` with boolean/comparison predicates, pure bitwise natives
(`bitand`, `bitor`, `bitxor`, `shl`, `shr`, `rotl`, `ror` with constant
amount), forward composition calls `x = g(x, ctx)`, and `uncall g(...)`.
Nested composition is lowered recursively and its statement boundaries
are included in the cut-point trace. The tensor stratum also accepts
fixed-shape tensor arguments such as `i64[4]`; dimensions are part of
the type and each element is flattened into a fixed-width lane block.
The kernel reversal rule certifies that every lowered gate is an involution:
the reversed forward update gate list (excluding state-seed copies) restores
every wire. The proof artifact no longer advertises a separate
`compiler_inverse_exact` theorem.

Tests: `tests/gateproof.sh` proves `sgd_step`, `arx_mv`, `seal`,
`arx8`, `nest`, `loopmix`, `swmix`, `ladder`, `w32`, and `w128u` for all
inputs under a strict `< 15 s` ceiling per run, checks the fixed-shape
tensor lowering, then re-checks each stored proof under the same ceiling
with the solver skipped; `cargo test --release --offline` covers the RUP
kernel and solver.
