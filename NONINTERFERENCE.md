# Noninterference for organism internals

An organism has internals it must not leak: sealed weights, sealed keys,
confidential state, and function arguments the source marks secret. It
also has an observable surface: stdout, the witness chain, files and
checkpoints, `die`/`migrate`, and the return value of a sink. The
language checks that the second cannot reveal the first.

This is not taint tracking. Taint tracking follows *values*. The
interesting leak is a secret that never appears in a value at all — it
only decides which public value is produced:

```cy
// @secret arg:leak.k
host fn leak(k: i64) -> i64 {
    var o = 0;
    if k == 0 { o = 1; }   // k is not in `o`; it chooses `o`
    return o;
}
```

A value-taint pass misses that. The flow checker does not.

## The lattice

```
        Secret        High — sealed params, @secret internals
          |
        Public        Low  — everything observable
```

Join is `max`. Sealed params (`param x: sealed ...`) are `Secret` by
default; so are anything declared with `// @secret param:NAME`,
`// @secret state:NAME` (whole block or `block.field`), and
`// @secret arg:FN.NAME` (a host-function argument).

The observable channels are a fixed builtin set — `print`, `witness`,
`write_file`, `ckpt`, `migrate`, `die`, `cortex_ask` — plus the return
value of `main` and of any function named by `// @sink FN`. Everything
else is internal and may carry secrets freely.

## The rules

For each host function the checker maintains a label environment
(`name → L`), a program-counter label `pc` (initially Public), and a
return label.

| form | rule |
| --- | --- |
| `let x = e` | `x := label(e) ⊔ pc` |
| `x = e` | require `label(e) ⊔ pc ⊑ label(x)` |
| `t[i] = e` | require `label(e) ⊔ pc ⊔ label(i) ⊑ label(t)` |
| `if c { A } else { B }` | check `A`, `B` under `pc ⊔ label(c)` |
| `while c { A }` / `for … { A }` | same, with the guard/bounds |
| `match e { … }` | arms under `pc ⊔ label(e)`; pattern binds inherit `label(e)` |
| `return e` | `ret := ret ⊔ label(e) ⊔ pc`; if sink, require Public |
| `f(a)` | require `label(a) ⊔ pc ⊑ label(param)`; result `⊑ ret(f)` |
| `sink(a)` | require `label(a) ⊔ pc` Public |

The `pc` join is the whole point. Inside `if k == 0 { o = 1 }`, `pc` is
Secret, so *any* write in the branch — including `o = 1`, a constant —
is a secret write to a public variable.

## Interprocedural summaries

A callee can hide a secret. Summaries are computed to a fixed point over
the call graph: each host function has `(return label, reads_secret)`.
`reads_secret` is true if the body names a secret internal, or calls a
function whose summary reads one. A call's result label is the callee's
return label joined with the arguments' label; a call site additionally
checks that a secret argument cannot enter a parameter the callee treats
as public. Recursion and mutual recursion converge because labels only
rise along the two-point lattice.

Tensor `fn`s are summarised statically: if the body mentions a secret
param or state field, calling it returns `Secret`. (The upstream lowerer
already refuses a genuinely `sealed` value at the `io` boundary; the flow
checker is the end-to-end property across the host/tensor seam and the
implicit-flow rule the lowerer does not have.)

## Declassification is explicit and audited

A model's output is supposed to depend on its weights. Blanket
noninterference would be false. The escape hatch is a named release:

```cy
// @declassify infer
```

This endorses `infer`'s **return value** as Public at the call boundary.
It does not silence the function's own body — a `print` of a secret
inside a declassified function is still a violation, because that is a
different channel. Every declassification that is actually used is
recorded in the claim under `releases`, with the call line, so a
reviewer sees exactly which internals were deliberately exposed and
where. A directive that names a function never called is inert; a used
one is visible.

## Running it

```
$ coyote-apple flow examples/noninterference.cy
flow — examples/noninterference.cy
  lattice public ⊑ secret · default sink main
  ✓ no secret crosses the observable boundary
  releases: infer
  ✓ main               return:public reads_secret:false
  ✓ report             return:public reads_secret:false
✓ pass — internals are noninterfering with the observable boundary
```

```
$ coyote-apple flow examples/noninterference_bad.cy
flow — examples/noninterference_bad.cy
  ✗ [assign]    line 24 — secret value written to public variable `o`
  ✗ [assign]    line 17 — secret value written to public variable `o`
  ✗ [sink_call] line 29 — `print` writes secret data to an observable channel
  ...
✗ fail — secret data reaches a public channel
```

`--json` emits the full claim: `secrets`, `sinks`, per-function
`return`/`reads_secret`/`held`, `releases`, and `violations`.

## In the certificate

`certify` binds the result as the `noninterference` claim and requires
it for a `CERTIFIED` verdict. `certify --check` re-reads the source,
re-parses the directives, re-runs the analysis, and compares the
violation and release counts with the recorded claim, so a hand-edited
certificate does not pass.

## Limits, stated plainly

- The analysis is conservative: it rejects some safe programs. A public
  variable that transiently holds a secret and is never observed is
  still a violation. This is the standard soundness/precision trade.
- Declassification is per-function, not per-value. A finer surface
  (release a single local at a named sink) is future work; the coarse
  release is the auditable one.
- Labels are two-point. A richer lattice (per-secret compartments,
  integrity as well as confidentiality) is a straight extension of the
  same checker but is not claimed here.
- Tensor bodies are classified by syntactic mention of a secret, not by
  a full tensor-level flow analysis. That is an over-approximation, and
  the upstream `sealed`-to-`io` taint already covers the direct case.

The guarantee that *is* claimed: on the host stratum, with the declared
policy, no secret reaches an observable channel without an audited
release — explicit or implicit, direct or through a call.
