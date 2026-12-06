# Graded differential privacy on serving

A serving path answers queries about private internals. Each answer
spends privacy. The language makes that spend a **checked contract**:
the mechanism is declared, its calibration is recomputed from the source,
the serving schedule is derived from the call graph, and the composed
privacy loss must fit a declared budget.

```
        declared mechanism ──calibration──┐
        serving call graph ──schedule─────┼── compose ── ≤ budget ?
        budget (ε, δ) ────────────────────┘
```

Nothing here is a paper claim: `dp` exits non-zero on a violation,
`certify` binds the result, and `certify --check` re-derives it.

## Directives

```cy
// @dp budget epsilon=2.0 delta=1e-9
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
// @dp schedule rr=3          (optional; required for loops/recursion)
// @serve serve               (optional entry point; main is the default)
```

Supported mechanisms:

| mechanism | required | calibration |
| --- | --- | --- |
| `randomized_response` | `flip=` | `flip = 1/(e^ε + 1)`, `sensitivity = 1` |
| `laplace` | `scale=` | `scale ≥ sensitivity/ε` |
| `gaussian` | `sigma=`, `delta>0` | `σ ≥ sensitivity·√(2 ln(1.25/δ))/ε` |

Every release body must call `rand()`, and must contain the declared
noise scale as a literal. A declaration cannot point at a deterministic
function, and a flipped constant cannot drift away from the code.

## Why randomized response

It is a real, runnable ε-DP mechanism that needs only a uniform sample
and a comparison — no transcendental functions in the runtime. For a
binary query `q`:

```cy
host fn rr(q: i64) -> i64 {
    let u = rand();
    if u < 0.3775406687981454 {   // 1/(e^0.5 + 1)
        if q == 1 { return 0; }
        return 1;
    }
    return q;
}
```

The ratio of output probabilities on adjacent inputs is `(1-p)/p = e^ε`,
so the mechanism is ε-DP. The checker recomputes `p` from ε and demands
the literal matches.

Laplace and Gaussian are supported for declaration and calibration; the
sample itself may be bound from the host runtime. The privacy accounting
is independent of how the competent noise is drawn.

## Scheduling

The checker builds the host call graph from `main` (and every `@serve`
entry), counts executions by propagating multiplicities along call
sites, and marks a release **unbounded** if any call to it sits inside a
`while`/`for` or on a recursive cycle. Unbounded releases are rejected
unless an explicit `@dp schedule fn=N` caps them — and the cap is
recorded in the claim. A declared release that is never reachable is
also a violation: a mechanism that does not run cannot be counted.

## Composition

For a schedule with `k_i` executions of mechanism `i`:

- **Sequential** — `ε = Σ k_i ε_i`, `δ = Σ k_i δ_i`.
- **Advanced** (Dwork–Rothblum–Vadhan) — spend the delta slack `δ' =
  budget.δ − Σ k_i δ_i` and use

  ```
  ε = √(2 ln(1/δ') · Σ k_i ε_i²) + Σ k_i ε_i (e^{ε_i} − 1)
  δ = Σ k_i δ_i + δ'
  ```

The checker evaluates both, keeps the one with the smaller valid `ε`,
and reports which basis was chosen. Advanced composition wins when there
are many small-ε queries; sequential wins when there are a few larger
ones. This is an accountant, not a heuristic.

## Running it

```
$ coyote-apple dp examples/dp_serve.cy
dp — examples/dp_serve.cy
  ✓ calibration and composition hold
  ✓ rr           randomized_response ε=0.5    δ=0          scale=0.377541
  composed ε=1.500000 δ=0.000e0 via sequential · budget ε=2 δ=0.000000001
✓ pass — the serving schedule is within the declared privacy budget
```

```
$ coyote-apple dp examples/dp_over.cy
  ✗ [budget] serving — composed privacy loss exceeds the declared serving budget
  composed ε=1.500000 δ=0.000e0 via sequential · budget ε=1 δ=0.000000001
✗ fail
```

`--json` emits the full claim: budget, releases with `verified`, the
computed `schedule`, both composition bounds, the chosen basis, and
violations.

## In the certificate

`certify` binds the result as `differential_privacy` and requires it for
`CERTIFIED`. `certify --check` re-reads the directives, re-runs the
calibration and composition, and compares the verdict, the composed ε,
and the violation count with the recorded claim. A program with no
`@dp` directive passes vacuously with `{"note": "no @dp declared"}`.

## Limits, stated plainly

- The guarantee is over the **declared** mechanism and schedule. The
  checker verifies calibration against the declared parameters and that
  the source uses the declared noise scale; it does not prove the
  sampler's distribution equals the ideal mechanism. The randomized
  response path is executable and exact; Laplace/Gaussian sampling is
  the host runtime's responsibility, and only its calibration is checked.
- Call counting is static. Conditional calls are counted as always
  taken (safe over-approximation); loops and recursion require an
  explicit schedule.
- Only sequential and advanced composition are implemented. RDP and
  zCDP accountants are natural extensions of the same report shape.
- Concurrent releases and per-user budgets are not modelled; the budget
  is per program/serving epoch, as declared.

The property that *is* claimed: given the declared mechanisms, budget,
and schedule, the composed `(ε, δ)` is computed correctly and the
program cannot certify while it exceeds the budget or while a mechanism
is mis-calibrated or deterministic.
