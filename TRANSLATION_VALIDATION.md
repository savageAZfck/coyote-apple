# Semantic translation validation between strata

A coyote program crosses several semantic strata on its way to metal.
The one this tool checks is the sharpest: the **host VM** executes
word-level `i64`, while `rev_emit` lowers the same function to a
**bit-level NOT/CNOT/Toffoli netlist**. Two implementations, one source.

`xlate` treats the VM as the trusted *source oracle* and the gate list
as the *artifact*, then checks that the artifact refines the source.

```
    source ──host VM (word i64)──► expected return leaves
                                            ║  refinement
    artifact ──bit gates──────────► decoded return leaves
```

```cy
// @xlate xlate_mix
rev host fn xlate_mix(st: Pair, key: i64) -> Pair { … }
```

```
$ coyote-apple xlate examples/xlate.cy
xlate — examples/xlate.cy
  ✓ xlate_mix · 56 cases · 112 leaves · 6556 gates
✓ pass — artifact refines source on every checked case
```

## Why this is not the emitter checking itself

`rev_emit` already verifies its netlist against an interpreter it
carries. That is a valuable local check, but the interpreter and the
emitter share code, data structures, and assumptions. `xlate` uses a
different oracle entirely: the mature host VM in `coyote`, which
compiles and runs host functions for the whole language. The bit-level
evaluator in `src/xlate.rs` is a second, deliberately simple
implementation: it knows only three gate shapes and `bool` wires, and it
touches no word arithmetic.

The failure modes are disjoint: a word-level overflow/carry bug in the
VM, a gate-lowering bug in `rev_emit`, and a decode bug in `xlate` would
have to agree to produce a false pass.

## Supply-chain mode

The strongest form validates a netlist you did **not** just emit:

```
$ coyote-apple rev_emit examples/enc_rev.cy --json > enc.net.json
$ coyote-apple xlate examples/enc_rev.cy --netlist enc.net.json
  ✓ enc_mix · 56 cases · 112 leaves · 6364 gates
```

In this mode the tool:

1. recomputes the artifact's `netlist_sha256` over its own `gates_ir`;
2. refuses the artifact if the recorded digest does not cover the gate
   list (`digest_ok: false`);
3. runs the artifact's gates — not a freshly emitted copy — against the
   VM oracle.

Tampering with one gate produces both a digest failure and concrete
counterexamples:

```
$ python3 - <<'EOF'
import json; d=json.load(open("enc.net.json"))
d["functions"][0]["gates_ir"][0] = ["n", 0]
json.dump(d, open("enc.bad.json", "w"))
EOF
$ coyote-apple xlate examples/enc_rev.cy --netlist enc.bad.json
  ✗ enc_mix · artifact digest does not match its gate list
✗ fail — artifact and source semantics disagree
```

`certify --check` re-runs the same deterministic comparison, so a
certificate is bound to a specific corpus and netlist digest.

## Coverage, stated exactly

- **Default corpus** — 24 deterministic vectors seeded from the
  function name and netlist digest, plus 8 all-leaf boundary vectors
  (`0`, `±1`, `i64::MIN`, `i64::MAX`, two alternating-bit patterns,
  `2`), plus each leaf isolated at each boundary. For a 3-leaf function
  that is 56 cases; every returned leaf is compared on every case.
- **Bounded exhaustive** — `--bits K` enumerates all `2^(K·leaves)`
  assignments of the low `K` bits of every leaf, with high bits zero,
  when `K·leaves ≤ 20`. A three-leaf function at `--bits 5` is 32,768
  cases × 6,556 gates, checked in ~30 s (debug build):

  ```
  ✓ xlate_mix · 32768 cases · 65536 leaves · bounded 5-bit exhaustive
  ```

  This is a **bounded** proof: it covers the whole slice it names, not
  all `2^64` inputs.

The claim does not say “equivalent for all inputs.” It says: on this
corpus and, when asked, on this exhaustive slice, the artifact and the
source agree on every observable return leaf, and the artifact digest
matches its gate list. That is differential refinement with stated
coverage, not a decision-procedure proof of equivalence.

## In the certificate

`// @xlate NAME[, NAME]` opts functions in. `certify` records
`translation_validation`; `certify --check` re-parses, re-emits the
netlist, re-runs the VM corpus, and compares the verdict, each
function's `cases`, `netlist_sha256`, and mismatch count. No directive
is a vacuous pass with `{"note": "no @xlate declared"}`.

## Limits, stated plainly

- **Corpus, not theorem.** The default mode is a deterministic
  differential test. Boundary vectors catch carry/overflow edges the
  random corpus misses, but a bug reachable only by a specific 64-bit
  pattern can survive. `--bits K` closes the low-`K` slice exactly and
  nothing more.
- **Return leaves only.** The VM exposes the call result, not the
  function's local variables, so the comparison is on `ret` and
  `ret.<field>`. `rev_emit`'s own `state` mapping is covered by its
  erasure and roundtrip checks, not by this oracle.
- **`i64`/struct-of-`i64`.** `xlate` validates the reversible host
  subset the netlist supports; tensor, float, string, and enum returns
  are rejected rather than approximated.
- **Time is cubic in the obvious places.** Cost is
  `cases × gates × wires/word`; the exhaustive mode is capped at
  `2^20` cases and takes seconds to tens of seconds in a debug build.
- **Not a proof of the compiler.** It validates one translation for one
  function. It does not prove that every program the compiler accepts
  lowers correctly.
