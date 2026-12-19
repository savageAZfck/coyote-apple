# REV_SPEC — the reversible stratum of Coyote-Apple

Status: landed through Phase 3c + multi-var struct state + Phase 7 gate
lowering — syntax, AST, `revck`, inverse derivation, bidirectional eval,
`rev host fn`, `uncall`, `RevIf`, `<=>`, `^=`, `revcheck`, `certify`'s
`reversible` claim, and `rev_emit` (`NOT`/`CNOT`/`Toffoli` netlists +
gate-level roundtrip + `gate_reversible` claim) are all live and verified
on `examples/`. `RevIf` lowers, and reversible composition
(`x = g(x, ctx)` / `x = uncall g(x, ctx)`) lowers by inlining the
callee's gates with wire remapping — `uncall` inlines the
compiler-derived inverse forward. Open: tensor multi-var state,
`revlib`, struct-state composition, and tensor bodies in gate lowering.
Parent plan: `REVERSIBLE.md`.

Reversibility is a **compile-time property**: a `rev fn` is bijective by
construction, carries a compiler-derived inverse, and every call is
oracle-verified `inv∘f = id`. This is the same shape as `hostck` — a
checker that makes irreversible programs unrepresentable.

## 1. Strata

`rev` is a **Target**, orthogonal to **Site** — exactly like `gpu`/`enc`:

```cy
rev fn f(...)                 // local reversible program
mesh rev fn g(...)            // reversible program on treaty-verified peers
pcc  rev fn h(...)            // reversible program on attested remote hw
```

Site dispatch (`mesh`/`pcc`) is unchanged; the reversible semantics are
the payload, the site is the wire.

## 2. Declarations

```cy
rev fn step(st: i32[8], inp: i32[8]) -> i32[8] inv step_inv {
    ...
}
```

- `rev fn` — declares a bijective tensor program.
- `inv name` — optional clause naming a hand-written inverse. When
  absent, the compiler **derives** the inverse by reversing the body and
  inverting each operation. When present, the named function is checked
  against the derived semantics by the oracle: `inv∘f = id` must hold on
  the declared domain or the program does not certify.

## 3. Statements

| Form | Semantics | Inverse |
|---|---|---|
| `let x = e;` | bind once, never rebind | unchanged (SSA discipline) |
| `var x = e;` then `x op= e;` | mutable cell | `op` restricted to reversible set |
| `x += e;` | `x := x + e` | `x -= e;` |
| `x -= e;` | `x := x - e` | `x += e;` |
| `x ^= e;` | `x := x ⊕ e` | `x ^= e;` (self-inverse) |
| `x <=> y;` | exchange two values | itself |
| `if t {S} else {T} fi a;` | dual-branch conditional | swaps entry/exit predicates |
| `uncall f(args);` | run derived inverse of `f` | `call f(args)` |
| `while`/`for` | reversible loops only | requires decreasing measure |

**Irreversible forms are rejected at compile time** (`revck`, Phase 2):

- `x = e;` overwrite (`Set`) — destroys information
- `x *= e;`, `x /= e;` — not invertible in the value domain
- `x` occurring in `e` of `x op= e` — update must be bijective in `x`
  for fixed `e` (Janus rule; `+=`/`^=` satisfy it, arbitrary `e(x)` does not)
- implicit fanout/duplication of non-reproducible values
- `stoch`, `param` mutation, `StateUpdate`, `ParamUpdate`, `AdamUpdate`
- `return` mid-body (reversible fns are single-exit)

## 4. Dual-branch `if`

Janus semantics, hardened:

```cy
if x < k { A } else { B } fi x >= 0;
```

Janus semantics (verified against the Janus/RL papers):

- `x < k` is the **entry test** — selects the branch.
- `x >= 0` is the **exit assertion** — its value on exit must **match
  the branch taken**: true after the then-branch, false after the
  else-branch. Mismatch = undefined (abnormal stop). The assertion is
  what makes the conditional backward-deterministic: in reverse it
  becomes the test that identifies which branch ran.
- Forward: evaluate test, run branch, assert exit condition.
- Inverse: assertion becomes the entry test, test becomes the exit
  assertion, branches execute inverted.

A single-branch `if` (no `else`) is illegal in `rev fn`: both directions
must be defined.

## 5. `uncall`

`uncall f(args)` executes the inverse of `f`. The compiler derives it;
the runtime **verifies** it:

```
uncall f(x)  ≡  { y = f(x); assert f⁻¹(y) == x; return f⁻¹(y) }
```

On CPU/reference eval this check is exact. On tensor backends it becomes
a witnessed parity claim (`rev-verified`) rather than a silent trust.

### 5.1 Composition

A `rev host fn` composes smaller bijections in place:

```
rev host fn ladder(st: Pair, k: i64) -> Pair {
    var x = st.x;
    var y = st.y;
    x = round_fn(x, k);          // forward: x ← g(x, k)
    y = uncall round_fn(y, k);   // inverse: y ← g⁻¹(y, k)
    ...
}
```

The callee's first argument is its scalar `i64` state thread; the call's
first argument must be the target variable itself, and the remaining
arguments are context. `revck` requires the callee to be a `rev host fn`
with scalar state. `rev_lower` derives the inverse by reversing the gate
slice. `rev_emit` inlines the callee's gate list with wire remapping —
`uncall` inlines `g_inv` forward, which is the same source-level inverse
`revcheck` already proves. Recursive composition is rejected.

## 6. Arithmetic domain

v1 restricts `rev fn` to **integer/fixed-point** tensors. Note the
tensor dtype set is `f16`, `f32`, `i32`, `q4` — `i64` is a *host* type
and cannot appear in tensor signatures:

- `i32[N]` — the integer tensor type; xor/add/sub exact in eval
- `f16`/`f32` elementwise `+`/`-` are accepted but **not certified
  invertible** (fp rounding is not a bijection) — revck warns and the
  oracle's `inv∘f = id` check is the gate that decides.
- `mul`/`div`/matmul in *update position* are rejected; inside pure
  expressions they are permitted (expressions never mutate state, so
  they cannot destroy information — the oracle still gates fp exactness).
- Caveat: eval stores tensor values as `f32`, so `i32` elements are
  exact only to 2²⁴ — Phase 3 must either widen the rev value
  representation or restrict certified `i32` rev programs to the
  ±2²⁴ domain. This is the fixed-point discipline `enc_ckks` already
  practices, applied to reversibility.

This mirrors `enc_ckks`'s fixed-point discipline: reversibility wants
exact arithmetic, and the type system is where that gets enforced.

## 6.1 Static ownership, shape, and index rules

`revck` also enforces these fail-closed rules:

- **Linear ownership.** In one reversible update, a state variable may
  occur at most once in the right-hand side. Duplicating it is fanout
  and is rejected.
- **Fixed tensor shapes.** Tensor `rev fn` arguments must use literal
  dimensions. Symbolic dimensions are rejected because the proof and
  gate lowering need a fixed lane count.
- **Static index bounds.** Indexing a known tensor shape accepts only
  constant integer indices and slices. Out-of-range indices, wrong
  index rank, and dynamic indices are rejected.

## 7. Verification ladder

1. **revck** (Phase 2) — static: SSA discipline, bijective updates,
   dual-branch shape, op whitelist, termination measures.
2. **oracle** — dynamic: `inv∘f = id` sampled over the declared domain;
   failure = compile error, not warning.
3. **rev_emit** (Phase 7) — gate level: lower the straight-line host ARX
   subset, the dual-branch `fi` conditional, and scalar-state composition
   to `NOT`/`CNOT`/`Toffoli`, simulate forward against the reference
   interpreter, then reverse the gate list and require every wire
   (ancillas included) to return to its initial value. The netlist hash is
   bound into `certify` as `gate_reversible`.
4. **prove** — all-input gate proof: build a CNF miter against an
   independent reference lowering, chain local RUP proofs at operation and
   guarded `RevIf` branch cut points, and check the lifted proof with the
   small `rup.rs` kernel. `equiv_forward` and `reversing_restores_every_wire`
   hold for every input; `--check` re-verifies a stored proof with the
   solver skipped. Details in `PROOF.md`.
5. **revtrain** — chain level: run a `rev` pair forward N times, then its
   derived inverse backward over the context tape, and require every
   intermediate state to return bit-exact (`inv^N ∘ f^N = id`). This is
   exact unlearning, and on the tensor stratum it is the activation-
   recompute primitive. Bound into `certify` as `reversible_training`.
6. **certify/replay** — the witness chain of a rev program replays
   backwards: `uncall` of the whole trace uncomputes it.
7. **referee/conform** — cross-stratum parity: CPU reference vs ANE/GPU
   vs `enc` vs `mesh`/`pcc` must agree bit-exact on the reversible
   fragment, or the claim is `parity-unproven`.

## 8. Erasure and Landauer accounting

`rev_emit` classifies every wire as *observable* (input, state var, or
return value) or *scratch* (true ancilla). Over the deterministic
128-round sample it records:

- `ancilla_bits` — true scratch wires;
- `garbage_bits_max` / `garbage_bits_avg` — scratch wires left set at
  forward exit (the only residual irreversibility);
- `ancilla_sets_avg` / `ancilla_clears_avg` — 0→1 scratch births and
  1→0 uncomputes. Because scratch starts at zero, the identity
  `sets − clears = garbage` holds every round;

Those numbers become a **checked contract** through source directives:
`// @budget garbage_bits 0`, `// @budget landauer_joules 0`,
`// @budget temperature_k 300`, and per-function
`// @budget fn:name:garbage_bits 0`. `coyote-apple therm` measures and
fails on violation, `rev_emit` enforces the same bound, and `certify`
binds `thermodynamic_budget`; `--check` re-derives it. A bound over a
body that cannot be lowered is reported `unproven`, never passed.
- `landauer_floor_joules` — `garbage_bits_max × k_B T ln 2` at
  `temperature_k = 300`.

The netlist is still a bijection on the full wire set: reversing the gate
list restores every wire, so *uncomputing is free*. The Landauer number is
the cost of the other choice — erasing the residual garbage to reuse the
wire set. `certify` carries it as
`gate_reversible.erasure { garbage_bits, landauer_floor_joules,
temperature_k }` and `--check` re-derives it.

Two constructions make the emitted corpus garbage-free:

- **Clean add/sub.** `a += b` builds the carry chain
  `c[i+1] = majority(a[i], b[i], c[i])` into fresh ancillas, folds
  `a[i] ^= b[i] ^ c[i]` into the sum, then walks the carries in
  descending order reconstructing each original bit from the sum and
  uncomputing `c[i+1]`. Every carry returns to zero. `a -= b` is
  `a += ~b` followed by `a += 1`, with the complement uncomputed.
- **Controlled-branch `fi`.** When the predicate reads only values the
  branches do not write, each branch is lowered to a self-cleaning gate
  list and re-emitted under the test bit as a control (NOT→CNOT,
  CNOT→Toffoli, Toffoli→3-control Toffoli folded through a clean
  ancilla). Exactly one branch runs, no state copies are made, and
  branch-local ancillas are born and uncomputed inside their own
  controlled block. A predicate that watches a value its branch mutates
  falls back to copy-and-select and reports its residual scratch.

All shipped demos therefore emit `garbage_bits = 0` and a Landauer floor
of exactly zero.

## 9. What this is NOT (yet)

- Not zero-energy computing — that's the hardware horizon (Vaire/Ice
  River class). This spec defines the *semantics* that hardware would
  implement natively.
- Not a garbage-free guarantee on physical memory — `uncall` proves
  intermediates are uncomputed *in the model*; DRAM remanence is a
  separate problem.
- Not a full gate compiler yet — `rev_emit` covers straight-line host ARX
  (`i64` / struct-of-`i64` state, `+=`/`-=`/`^=`, shifts, rotates,
  `bitand`/`bitor`/`bitxor`), the dual-branch `fi` conditional (controlled
  in place when the predicate is branch-invariant, copy-and-select
  otherwise), and scalar-state composition (`x = g(x, ctx)` /
  `x = uncall g(x, ctx)`, inlined with wire remapping). It does not yet
  cover struct-state composition, tensor `rev fn` bodies, or loops; those
  report `supported: false` rather than emit a netlist that would be
  wrong.
- Not YALM/Theseus — Coyote's tensor-first syntax, site orthogonality,
  and witness infrastructure are the differentiators.
