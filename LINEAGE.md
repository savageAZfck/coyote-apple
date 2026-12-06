# Lineage-carrying values

Noninterference asks a two-point question: can changing a secret change
a public observation? `lineage` asks the finer, value-level question:
**which source atoms was this value computed from?** Every result
carries a set, propagated through tensor and host arithmetic, and
contracts can demand containment or *non-dependence*.

```cy
provenance { dataset: "shard-a@2026-05-01", secret_seed: "s3cret" }

param w: frozen f16[4] lineage dataset
param b: frozen f16[4] lineage secret_seed

// @lineage fn mix: io:x, param:w, lineage:dataset
// @lineage fn mix ! param:b, lineage:secret_seed
fn mix(x: f16[4]) -> f16[4] { x * w }
```

```
   w(dataset) ─┐
               ├─ x * w ─► mix(x)  ← {io:x, param:w}
   x ──────────┘
   b(secret)  ── not in the support
```

## Atoms

| atom | provenance |
| --- | --- |
| `param:NAME` | a weight tensor |
| `io:NAME` | a tensor-stratum input |
| `state:KEY` | a state field |
| `table:NAME` | a host data table |
| `arg:NAME` | a host function argument |
| `nondet:rand`, `nondet:cortex_ask`, `nondet:self_token` | entropy / untracked external input |
| `extern` | an FFI call |
| `dyn` | a dynamic program call |

A `param … lineage <key>` clause cites a declared `provenance` key. The
manifest records both the concrete atom and its citation, and a
contract may write `lineage:dataset` instead of enumerating every weight
that cites the key. `lineage --atom lineage:dataset` prints the
expansion.

## Propagation

Support is a conservative may-dependence analysis:

- literals carry nothing;
- `Ident`, `Field`, `Transpose`, unary ops carry their operand;
- `+`, `-`, `*`, `/`, matmul, comparisons, and every other binary op
  union both operands;
- calls union all argument lineages (and the touched program's params
  when a host function calls a tensor program);
- `grad(loss, w)` unions the loss lineage with `w`'s lineage;
- `w = f(...)` and every compound assignment union into `w` — an
  update never discards prior provenance;
- branch arms and loop bodies union their environments; a loop
  condition's atoms are added to values written under that control;
- `rand`, `cortex_ask`, and `self_token` add a `nondet:` atom.

Because it over-approximates, a passing deny contract is meaningful:
the output really cannot depend on the named atom through any path the
analysis sees. A failure is a real (or conservatively admitted)
dependence.

## Contracts

```
@lineage fn NAME: atom, atom       -- support ⊆ declared set
@lineage fn NAME ! atom, atom      -- support ∩ declared set = ∅
```

Multiple contracts for one function accumulate. Unknown atoms and
unknown lineage keys are errors, not silent passes: a typo cannot make
a contract vacuous.

```
$ coyote-apple lineage examples/lineage.cy
lineage — examples/lineage.cy
  mix [tensor] ← io:x, param:w(dataset)
  stamp [host] ← arg:v
  ✓ mix · allow · 2
  ✓ mix · deny · 1
  ✓ stamp · allow · 1
  ✓ stamp · deny · 1
✓ pass — lineage contracts hold
```

A real dependence is rejected:

```
$ coyote-apple lineage examples/lineage_bad.cy
  leaky [tensor] ← io:x, param:b(secret_seed)
  ✗ leaky · deny · 1
      ✗ output depends on `param:b`, which was declared absent
✗ fail — lineage contract violated
```

### Why deny is the interesting direction

`fn mix ! lineage:secret_seed` proves the output is independent of every
weight that cites `secret_seed`. Two consequences connect this rung to
earlier ones:

- **Data deletion / exact unlearning.** If a training shard's weights
  are tagged `lineage:shard_42`, a deny contract on a serving path
  proves that path cannot have been influenced by the shard — no
  retraining needed for *that* consumer.
- **Model artifacts.** `param:w @ "file::tensor"` plus `@model` binds the
  atom to concrete bytes with a digest (rung 7). Together the manifest
  says: this output depends on *these* atoms, and each weight atom is
  *these* bytes.

## In the certificate

`// @lineage` opts a program in. `certify` records `lineage_carrying`
with:

- `root` — SHA-256 over the canonical per-function manifest;
- `contracts` — each declared allow/deny, its expansion, observed
  support, and violations;
- `functions` — per function, per observable output (`ret`, `io:NAME`),
  the atom list with lineage citations.

`certify --check` re-propagates provenance, re-derives the root, and
compares every contract's outcome and violation count. A program with no
`@lineage` passes vacuously with `{"note": "no @lineage declared"}`.

## Limits, stated plainly

- **May-dependence, not why-provenance polynomials.** The analysis
  records the *set* of atoms, not multiplicities, witnesses, or which
  combination of joins produced a tuple. Two outputs with the same
  support set are indistinguishable here.
- **Whole-tensor granularity.** A param is one atom; a model where some
  rows of a weight came from one shard and some from another needs the
  weights split into separate `param` declarations.
- **Control dependence is approximate.** Branch conditions do not
  automatically taint values produced in both arms (values are unioned
  across arms), and loop-carried taint is unioned. This can reject a
  legitimate non-dependence, never accept a forbidden one it can see.
- **Host dynamic calls are opaque.** `CallDyn` adds `dyn`, `CallExt`
  adds `extern`; the analysis does not look through function pointers or
  FFI. A contract that allows those atoms accepts the opacity.
- **Nondeterminism is abstract.** `rand` is one atom (`nondet:rand`),
  not a per-call or per-value token, so two independent draws are not
  distinguished.
- **The root commits, it does not sign.** Authenticity comes from
  signing the certificate; the root is the payload that signature would
  cover.
- **Names, not semantic identities.** Renaming a parameter changes the
  manifest. The guarantee is about the atoms the source names, not an
  external data catalogue.
