# Multiparty session types for the fleet

A fleet of ranks is a protocol, not a bag of sockets. `coyote-apple
sessions` makes the choreography a checked artifact: a global type is
validated, **projected** to a deterministic local type for every role,
and the fleet's actual message trace is replayed against those local
types.

```
        global type ──validate──┐
             │                 ├── project ── local type per role
             │                 │
        message trace ─────────┴── monitor ── conforms?
```

The theory is Honda–Yoshida–Carbone multiparty session types. The
implementation is small enough to read and strict enough to fail.

## The global type

A `.mps` file declares one session:

```text
session InferencePipeline {
  roles Coord, Rank0, Rank1, Rank2;
  Coord -> Rank0 : tokens(f16[64]);
  rec Pipeline {
    Rank0 -> Rank1 : hidden(f16[64]);
    Rank1 -> Rank2 : hidden(f16[64]);
    Rank2 -> Coord : logits(f16[8]);
    Coord -> Rank0 : next(f16[64]);
    continue Pipeline;
  }
}
```

Grammar:

| form | meaning |
| --- | --- |
| `session Name { roles A, B, …; body }` | one choreography |
| `A -> B : label(type);` | A sends `label` to B |
| `A -> B : { l1 { … }, l2 { … } }` | A chooses a branch for B |
| `rec X { … }` | recursive session |
| `continue X` | re-enter `rec X` |
| `end` | close the session |

`#` and `//` start comments. Braces associated with a branch are
terminated by `end` or by `continue`; a semicolon after a message,
choice, or block is optional.

## Validation

Before projection, the global type must be well-formed:

- every role in a message or choice is in the `roles` list;
- choice labels are unique per choice;
- `continue X` is bound by an enclosing `rec X`;
- `rec X { … }` is **guarded**: its body contains at least one message,
  so the recursion can make progress.

Any failure is a `well_formed` violation and the session does not pass.

## Projection

Projection is the HYC construction, role by role:

- a message `A -> B : l` becomes `B!l` for `A`, `A?l` for `B`, and
  disappears for everyone else;
- a choice `A -> B : {l_i { G_i }}` becomes a **selection** `B⊕{l_i:
  G_i↓}` for `A`, a **branching** `A&{l_i: G_i↓}` for `B`, and for an
  uninvolved role `C`, each branch is projected and the results must be
  **structurally equal**.

That last rule is the point. If `C` cannot tell the branches apart, the
choice folds away in `C`'s local type. If the branches project
differently for `C`, the global type is **unprojectable** and `sessions`
rejects it — the choreography would ask `C` to behave differently
without telling it which branch was taken.

For roles inside a recursion, a `continue` becomes `continue X`; for
roles outside the recursion's role set, it becomes `end`.

The projected local types read like protocols:

```text
Coord   Rank0!tokens.rec Pipeline.Rank2?logits.Rank0!next.continue Pipeline
Rank0   Coord?tokens.rec Pipeline.Rank1!hidden.Coord?next.continue Pipeline
Rank1   rec Pipeline.Rank0?hidden.Rank2!hidden.continue Pipeline
Rank2   rec Pipeline.Rank1?hidden.Coord!logits.continue Pipeline
```

## Why this is deadlock-free

For a well-formed global type whose projections are deterministic
sequences of sends, receives, selections, and branchings, the
session-types theorem gives that a set of processes following their
local types cannot get stuck: at every step the next action of the
sender and receiver agree on both direction and label, and a selection
always matches exactly one branch of the receiver. Because the global
type is *synchronous* — one message at a time, no interleaving
ambiguity — the operational argument is even shorter than the general
asynchronous case: the ensemble executes the global type in order.

This is a guarantee about the **type**, not about an implementation that
ignores it. The trace monitor is what ties the guarantee to the fleet's
actual bytes.

## Trace conformance

A trace is JSONL, one message per line:

```json
{"from":"Coord","to":"Rank0","label":"tokens"}
{"from":"Rank0","to":"Rank1","label":"hidden"}
```

Each role sees the subsequence of messages it sends or receives and runs
it against its local type:

- `role!label` must be the next outgoing event;
- `role?label` must be the next incoming event;
- `role⊕{…}` must be matched by an outgoing label that selects one
  branch;
- `role&{…}` must be matched by an incoming label that selects one
  branch;
- `rec`/`continue` unroll on demand (the local type is a finite
  automaton with a recursion environment);
- a wrong label, wrong direction, or wrong peer is a hard error.

Two modes:

- **complete** (default) — the trace must consume every local type to
  `end`. A short trace fails ("trace ended before …"); a long one fails
  ("extra event after end").
- **prefix** (`--prefix`) — the trace may stop early at a point where
  the local type still expects events. This is how a long-lived serving
  loop is checked: the first *N* messages must follow the protocol, even
  though the session never ends. A wrong event is still a failure; only
  truncation is forgiven.

Every message must also name declared roles (`trace_role`), and a
conforming trace that drifts produces a `trace` violation.

## Running it

```text
$ coyote-apple sessions examples/fleet.mps \
      --trace examples/fleet_trace.jsonl --prefix
sessions — examples/fleet.mps
  session InferencePipeline · roles: Coord, Rank0, Rank1, Rank2
  Coord      Rank0!tokens.rec Pipeline.Rank2?logits.Rank0!next.continue Pipeline
  Rank0      Coord?tokens.rec Pipeline.Rank1!hidden.Coord?next.continue Pipeline
  Rank1      rec Pipeline.Rank0?hidden.Rank2!hidden.continue Pipeline
  Rank2      rec Pipeline.Rank1?hidden.Coord!logits.continue Pipeline
  trace 9 messages · prefix mode
  ✓ Coord      consumed 5/5
  ✓ Rank0      consumed 5/5
  ✓ Rank1      consumed 4/4
  ✓ Rank2      consumed 4/4
✓ pass — well-formed, projectable, and (if traced) conforming
```

```
$ coyote-apple sessions examples/auth.mps --role Auditor
Server?audit.Server?outcome.Server!ack.end
```

`--role R` prints one projection. `--json` emits the full claim:
session name, roles, `well_formed`, every projection with its action
count, the trace monitor result per role, and violations.

## In the certificate

A `.cy` program binds a session with a directive:

```cy
// @session fleet.mps trace=fleet_trace.jsonl prefix
```

Paths are resolved relative to the program. `certify` validates and
projects the global type, replays the trace if given, and binds the
result as `session_types`. `certify --check` re-reads the directive,
re-runs validation/projection/trace, and compares the verdict and every
role's local type with the recorded claim. A program with no `@session`
passes vacuously with `{"note": "no @session declared"}`.

```
$ coyote-apple certify examples/fleet_session.cy -o fleet.cert.json
  ...
  session_types: held
✓ certified → fleet.cert.json
```

## Limits, stated plainly

- The guarantee is over the declared global type and the observed trace.
  It does not prove that the runtime's sockets implement the protocol;
  it proves that the choreography is well-formed, projectable, and that
  the recorded message log follows it.
- Trace monitoring is sequential and deterministic: labels are observed,
  not chosen, so no backtracking is needed. Concurrent interleavings are
  checked in the order they appear in the log.
- Only synchronous global types are supported. Asynchronous subtyping,
  delegation, and explicit `end`-projection for roles outside a recursion
  are not modelled beyond the rule described above.
- `@session` binds one global type per program. A fleet with several
  independent protocols can certify by naming one, or by adding a
  companion `.mps` that composes them.
