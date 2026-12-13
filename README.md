# coyote-apple

**One language, five strata — and every site they can run.**
The same `.cy` source compiles to CPU, Metal/GPU, the Apple Neural
Engine, **ciphertext** (`enc fn`), and **reversible** programs
(`rev fn` / `rev host fn`) whose inverses are compiler-derived and
machine-verified — and executes across **sites**:
`mesh fn` dispatches to a treaty'd peer, `pcc fn` to an attested remote
node, `pcc enc fn` is ciphertext evaluation on that node — over the Bad
Apple mesh wire (HMAC mutual auth, AES-256-GCM sealed packets),
verify-before-secrets, signed results, and one hash-chained witness
log that spans every machine a computation touches.

This is the source-available Apple edition of
[Coyote](https://github.com/savageAZfck/coyote): the public language stays
MIT and clean-room, this distribution carries the first-party engines
(`gpu fn` → Metal, `fn` → MIL/Espresso, `enc fn` → LWE ciphertext) and
the org surface (oracle, audit, witness chains, package signing,
universal dissection). Licensed under the
[SOURCE-AVAILABLE LICENSE](LICENSE) — read, audit, and build freely;
commercial use requires consent.

## the organism: CY4B, trained on Apple silicon

The headline is not a benchmark. It is CY4B — the ~4B-class decoder
organism this toolchain grew: 36 layers, d=2560, 32 query / 8 KV heads,
head_dim 128, SwiGLU FFN 10240, vocab 3103, 512-token context. It
completed a Qwen3-14B-4bit teacher distillation — soft targets projected
across the 151936 → 3103 tokenizer gap — exported 6,194 tensors, and was
converted to resident ANE shards — `d14b_cy_shards` (36 layers + one
full-vocab head; 7.1 GiB f16, 3.8 GiB q8) and `d14b_ane_v3` (36 layers
and 4 vocab-split heads; 3.5 GiB). The three organs (`ane_brain`,
`ane_council`, `ane_sentinel`) all seat `d14b_cy_shards`. Training,
export, and ANE conversion are the same language: `gpu fn` phases under
host orchestration, then `shardize` to `.mlmodelc`.

## the toolchain benchmark: resident ANE decode

`coyote-apple shardize` emits a full transformer as resident-pipeline
shards — per-layer `state<>` ports, ping-pong hidden buffers, vocab-split
logit heads — that `mil_infer::ane_pipeline` executes as **one
`execute_sync` per token**. The whole 28-layer model, KV cache, and head
live on the engine; nothing crosses the dispatch boundary mid-decode.

Measured end-to-end on the Qwen3-0.6B reference model
(`examples/qwen28.cy`), four execution paths, on a fanless MacBook Air:

| backend | ms/token | tok/s | structure |
|---|---|---|---|
| CPU evaluator | ~4,300 | 0.23 | f32 reference |
| GPU — Metal | ~140 | ~7 | one Metal program per layer |
| ANE — per-op | ~48,000 | 0.02 | ~19k kernel dispatches per token |
| **ANE — resident** | **31** | **32** | one `execute_sync` per token |

The resident decode is **token-identical to the CPU reference**
(`14582, 271, 40, 1184, 311, 1855, 264, 13027` on both — coherent
English). Verified by `coyote-apple oracle --resident`.

## the bug worth reading

The first resident decode produced garbage while the same source ran
clean on CPU. A differential probe (`src/bin/diffprobe.rs`) bisected it
to a single op: `silu` on 3072-wide tensors. The shared lowerer lowers
`sigmoid`/`silu` on >1024-element tensors to a clamped degree-13 Horner
polynomial — whose last two coefficients (~4e-8, ~3e-10) exist only to
cancel the lower terms at the clamp boundary. In fp16 those coefficients
quantize to different values, the cancellation breaks, and `σ(6)`
evaluates to **−8.83** instead of 0.994. `silu(9.94)` came out as −87.8.

`shardize` now detects the chain and collapses it to a real `sigmoid`
op, which the e5 compiler accepts at these widths. Layer-level diff:
97.75 → 0.017.

## verbs

```
coyote-apple shardize <file.cy> -o <dir>       resident-ANE shard directory
coyote-apple oracle <f.cy> --resident <dir>    CPU-vs-resident parity gate
coyote-apple run <file.cy> [--cpu]             organism decode (witness chain)
diffprobe <file.cy> <shard_dir> [steps]        tensor-level CPU-vs-ANE diff
anepush <shard_dir> <tok,ids> [n]              resident decode smoke
```

the verification layer — the refereed-delegation stack as toolchain
verbs:

```
coyote-apple referee <f.cy> [--replay]         RDoC bisection over the
                                               committed witness chain
coyote-apple certify <f.cy> [-o cert.json]     proof-carrying certificate:
                                               compiles/parity/replay/
                                               reversible/gate_reversible
coyote-apple certify --check cert.json         re-verify a certificate
coyote-apple revcheck <f.cy> [--tol X] [--json]  the inversion gate:
                                               runs inv∘f = id on every
                                               rev pair, tensor + host
coyote-apple rev_emit <f.cy> [-o netlist.json]  gate lowering:
                                               NOT/CNOT/Toffoli netlist,
                                               gate-level roundtrip
coyote-apple adiabatic <f.cy> [--tensor] [--json]  power-clock pricing:
                                               energy-recovery simulation
                                               over the emitted netlist
coyote-apple revtrain <f.cy> [--steps N]       reversible training:
                                               inv^N ∘ f^N = id — exact
                                               unlearning over the chain
coyote-apple therm <f.cy> [--json]             @budget contract:
                                               garbage bits + Landauer bound
coyote-apple flow <f.cy> [--json]              noninterference:
                                               secret internals never reach
                                               a public channel undeclassified
coyote-apple dp <f.cy> [--json]                graded differential privacy:
                                               calibration + composition
                                               against a serving budget
coyote-apple sessions <global.mps> [--role R]  multiparty session types:
                [--trace t.jsonl] [--prefix]   project the global type and
                                               conform the fleet trace
coyote-apple enc_rev <f.cy> [--fn NAME]        encrypted reversible
                                               computation: garbled labels,
                                               inverse in ciphertext space
coyote-apple model    prove|verify|inspect     proof-carrying model artifacts:
                                               one root over every file and
                                               tensor, params must bind
coyote-apple xlate    <f.cy> [--netlist n.json] semantic translation validation:
                                               bit netlist vs the host VM
coyote-apple lineage  <f.cy> [--fn N]          lineage-carrying values:
coyote-apple port     <legacy.c> --oracle <bin> -o out.cy
                                              verified legacy C import: the
                                              legacy binary must agree
                                              bit-for-bit (max|Δ| = 0)
                                              before anything is written
                                               per-output provenance + contracts
coyote-apple conform <f.cy> --spec s.cyproto   session conformance over
                                               the witness chain
coyote-apple caps <f.cy> [--deny/--allow/--pure]  capability policy gate
```

the product surface — the parts that make it a language people use:

```
coyote-apple fmt <f.cy> [--check]              canonical formatter
coyote-apple pkg install|list|remove|search    the package registry
                                               (~/.coyote/pkg on CYO_PATH)
coyote-apple lsp                               full language server:
                                               diagnostics, completion,
                                               hover, go-to-def, semtoks
```

the federation surface — the five strata made literal:

```
coyote-apple meshnode --listen h:p          serve bound programs (mesh site)
coyote-apple pccnode --listen h:p           attested node (attest → bind →
                                            signed exec; enc×pcc Ct-quad eval)
coyote-apple peernode --listen h:p --treaty t.json [--programs dir]
                                            treaty exchange ∩, then `call
                                            <verb> <arg>` executes the bound
                                            .cy program of that name — host
                                            fns run in a staged Vm, program
                                            fns through the evaluator —
                                            every call re-checked against
                                            the intersection
coyote-apple shardize <f.cy> -o d --world N [--hosts a,b,...]
                                            per-rank dirs + shard.json
                                            (bad_apple ShardSpec) + world.json
coyote-apple fleet up --world world.json --serve h:p [--lanes N]
                                            the fleet as a unit: spawn every
                                            ranknode (deepest first, waiting
                                            for listeners) + the serving
                                            tier; pids in <dir>/fleet.pid
coyote-apple fleet down|status --world <dir>
                                            lifecycle on the pidfile
coyote-apple fleetcheck --world world.json
                                            conformance over the fleet:
                                            coverage contiguity, rank
                                            indices, auth — busy ranks
                                            report up (conn held), not down
coyote-apple serve --ranks h1[,h2...] --listen h:p [--lanes N]
                                            the serving tier: multi-client
                                            sessions pinned to KV lanes,
                                            lane-pool admission + LRU reap,
                                            rank-0 failover, hash-chained
                                            journal; waits for cold ranks
coyote-apple ranknode --shard <dir> --listen h:p [--lanes N] [--device ane]
                                            [--temp T] [--top-p P]
                                            a weight-carrying rank: the
                                            shardize rank dir resident on the
                                            ANE (layers+heads+KV), serving
                                            step/vstep/reset/rewind/generate
                                            (ids or text — tokenizer auto-
                                            discovered or --tokenizer)
                                            on the byte-exact mesh wire.
                                            generate streams token frames;
                                            prefix cache rewinds shared
                                            context; all lanes share one
                                            downstream conn (frame.lane
                                            selects the remote lane)
coyote-apple ask "prompt" --to h:p [--session s] [--max-tokens n]
                                            [--temp T] [--top-p P] | --ids "1,2,3"
                                            serving-tier client — text or ids,
                                            per-token streaming, per-request
                                            sampling carried on the frame
```

`demo/five_strata.sh` runs the whole stack live: three nodes, one
organism, five substrate×site strata, one witness chain.

`lib/badapple/` carries the Bad Apple organ layer — 30 `.cy` ports
(mesh wire, p2p, cert, ledger, protocol, config, scavenger, the
five-organ fusion `badapple_organs.cy`, `inspect.cy` dissection) —
importable as `import "badapple/x.cy"`, check-clean. The organism's
organs are library code now.

plus the full distribution surface — `new doc test spec watch gold
weights genmask oracle audit diff bench prof package verify unpack
inspect emit replay mind revcheck rev_emit adiabatic revtrain therm flow dp sessions
enc_rev model xlate lineage`
— documented in [APPLE.md](APPLE.md). Language guide: [LANGUAGE.md](LANGUAGE.md).
Reversible stratum: [REVERSIBLE.md](REVERSIBLE.md) (plan + status),
[REV_SPEC.md](REV_SPEC.md) (language spec).

## language

```cy
import "math.cy" as m            // namespaced modules — m::name()

fn act<D>(x: D[64]) -> D[64] {   // dtype generics — D binds per callsite
    x @ w * 0.125
}

enum R { Ok(i64), Err(str) }
host fn chain() -> R {
    let a = fallible()?;          // ? — Ok binds, Err propagates
    return R::Ok(a);
}
```

Four strata — `fn` → ANE, `gpu fn` → Metal, `enc fn` → ciphertext,
`host fn` → CPU — **× three sites** — `fn` local, `mesh fn` treaty'd
peer, `pcc fn` attested remote — with `reflex`, `det`/`stoch`,
`param`/`state`/`io`, `cap`/`invariant`/`provenance` constitutions,
`treaty` decls + `peer` handles (`cap treaty`-gated), and `witness`
committed journals that follow the computation across machines. `?`,
`import as`, and dtype generics are the semantics that make organs
composable.

The fifth stratum is different in kind: `rev fn` / `rev host fn`
declare **bijective** programs — `uncall f` runs the
compiler-derived inverse, `revcheck` proves `inv∘f = id` by
executing it, and `certify` binds the result into a certificate.
Safety is compile-time here too: `revck` rejects irreversible
statements before they compile. Spec: [REV_SPEC.md](REV_SPEC.md).

## how a shard directory works

- `layer_NN.mlmodelc/model.mil` — strict-shape MIL: packed coyote
  conventions redeclared as batch-(T,D) forms, `rms_norm` expanded to
  reduce_mean/rsqrt, one-hot KV scatters as additive `state + mask ⊗ row`
- `state<>` ports → private per-layer buffers; live inputs (`x`,
  `attn_mask`, `rope_cos/sin`, `kv_write_mask`) → shared buffers
- `head_NN.mlmodelc` — vocab-range slices of the lm_head (4×37984,
  Apple's own shard geometry), logits concatenated in order so index =
  token id
- `conversion_manifest.json` + `embedding.f16` → `ane_decode::Decoder`
  owns the token loop: embedding rows, RoPE tables, causal mask, KV
  one-hot, `push()` per position

## status

The organism seat is CY4B — 36 layers, d=2560, 14B-teacher distill,
seated on the ANE from `d14b_cy_shards` (36 layer shards + one head;
f16 and q8); the 4-way vocab-split `d14b_ane_v3` build is also on disk.
The resident decode path is separately benchmarked end-to-end on
Qwen3-0.6B (28 layers, GQA, RoPE, SwiGLU, 64-token resident context):
coherent decode, CPU parity, 32 tok/s.

**The fleet is live-verified:** a real 28-layer model `shardize`d across
two ANE-resident ranknodes (layers 0–14 embed-side, 14–28 head-side),
fronted by `serve`, driven by `fleet up`/`fleetcheck`/`fleet down`, asked
through `ask` — streamed text in, streamed text out, per-request
`--temp`/`--top-p` reaching the head rank over forwarded `vstep` frames,
sessions on isolated lanes with prefix-cache rewinds, every request and
rank execution hash-chained into one witness journal. Peer verbs dispatch
into real `.cy` programs under treaty (`double(21) = 42.0` over the wire,
denied verbs refused before eval).

**Context is a ring, not a wall.** Lanes run sliding-window attention:
`pos` is the absolute stream position (unbounded — verified: `pos90`
witness entries past a 64-slot window), `slot = pos % seq_len`, RoPE on
the slot. Streams never die to "context full"; the attention span stays
`seq_len` wide (Mistral-style SWA). The resident span itself is a
compile-time property of the shard's `state<>` dims — bigger windows
re-emit through the model generator; the 128k–1M+ tier is the
paged/sequence-parallel path (context sharded across lanes the way
weights shard across ranks — the same law twice). Known edges: fp16
only, single-stream, argmax-grade output under base weights without a
chat template, per-op path fragile at this scale (that's the point of
the resident path), GPU resident decode exceeds 8GB on this machine
(~18 programs).

**Reversible computing is live at two rungs:** `rev fn` (tensor) and
`rev host fn` (host scalars + multi-field struct state) compile to
compiler-derived inverses; `uncall` executes them; `revcheck` runs
`inv∘f = id` on every pair — it already caught a real non-bit-exact
bug (`max|Δ| = 8.0` on mixed f32 `^=`/`+=`). Then `rev_emit` lowers the
host ARX subset and the dual-branch `fi` conditional to a
**NOT/CNOT/Toffoli netlist** — Bennett `compute → copy → uncompute` for
compound RHS values, a garbage-free CDKM-style add/sub, wired shifts and
rotates — and proves it at the gate level: simulate forward, demand the
state matches the reference interpreter, then reverse the gate list and
demand every wire (ancillas included) returns to its initial value.
Reversible composition (`x = g(x, ctx)` / `x = uncall g(x, ctx)`) inlines
the callee's gates with wire remapping; `uncall` inlines the
compiler-derived inverse `g_inv` forward. Measured: `arx8` 16,876 gates,
`arx` 5,007, `seal` 16,492, `rev_ops` 6,091, `rev_if` 15,075,
`rev_if_nested` 63,788, `rev_compose` 14,697 + 45,051. The netlist SHA-256
is bound into the certificate as `gate_reversible`, and `certify --check`
re-derives it. Run `coyote-apple rev_emit examples/arx.cy -o arx.json`
(or add `--verilog`). `certify` binds both `reversible` and
`gate_reversible` alongside compiles/parity/replay. Honest scope:
straight-line host ARX, the dual-branch `fi` conditional, and
scalar- and struct-state composition of `rev host fn`s; tensor `rev fn`
gate lowering is the remaining rung. The algorithmic inverse
is already proven on conventional Apple silicon — the gate netlist is the
artifact a reversible chip consumes. Demos: `examples/seal.cy`,
`examples/arx.cy`, `examples/arx_mv.cy`, `examples/rev_ops.cy`,
`examples/rev_if.cy`, `examples/rev_if_nested.cy`,
`examples/rev_compose.cy`, `examples/revdemo.cy`.

**Reversible training is a language operation.** The same derived
inverse inverts a training run. `rev host fn sgd_step` is a bijection on
the model for a fixed gradient; `revtrain` runs it forward N times and
the derived inverse backward over the gradient tape, demanding every
intermediate model returns bit-exact — `inv^N ∘ f^N = id`. That is exact
unlearning: the pre-training weights are recoverable from the final
weights plus the tape, with no checkpoint. `examples/revtrain.cy` trains
a fixed-point (Q8) regressor (loss 12,845,056 → 784 over 8 steps), then
`uncall`s the run to recover the initial weight exactly; the step lowers
to 2,167 gates with zero garbage. The tensor form is the
activation-recompute primitive: `examples/revlayer.cy`'s `y = x + ctx`
layer recovers its input activation exactly from its output, so a
training stack can recompute instead of store. `certify` binds the proof
as `reversible_training` (`chains[]` with stratum, steps, tape width,
max|Δ|), and `certify --check` re-derives every chain. The remaining
rung is teaching `grad`'s tape to prefer the layer inverse over stored
activations; the inverse itself is already proved on both strata.

**Zero residual garbage on the emitted corpus.** `rev_emit` classifies
every wire as observable (input, state, return) or scratch, then reports
true ancilla space, residual garbage at forward exit, scratch churn
(0→1 births vs 1→0 uncomputes), and the Landauer floor for erasing the
worst-case garbage at 300 K (`garbage × k_B T ln 2`). The clean adder
reconstructs each original addend bit and uncomputes its carry chain; a
predicate that reads only values the branches do not write lowers `fi` by
applying both branches *controlled* on the test bit, so the unchosen
branch never runs and no state copies are made. Every demo now emits
`garbage = 0`, hence a Landauer floor of exactly zero; the identity
`ancilla_sets − ancilla_clears = garbage` holds round by round. The
certificate carries the bound as
`gate_reversible.erasure { garbage_bits, landauer_floor_joules,
temperature_k }`, and `certify --check` re-derives it. A predicate that
watches a value its branch mutates falls back to copy-and-select, which
is correct and reports its residual scratch honestly.
Details: [REVERSIBLE.md](REVERSIBLE.md).

**Thermodynamic budgets are checked, not reported.** A source-level
`// @budget garbage_bits 0` (plus `landauer_joules`, `temperature_k`,
and per-function `fn:name:garbage_bits`) turns the measurement into a
contract that travels with the program. `coyote-apple therm f.cy`
measures the netlist and fails on any violation; `rev_emit` enforces
the same contract; `certify` binds `thermodynamic_budget` and
`--check` re-derives it. A budget over a body that cannot be
gate-lowered is reported **unproven**, never passed. `examples/arx.cy`
and `examples/revtrain.cy` declare zero-garbage budgets and meet them;
the state-watching `fi` fallback measures 48 bits and 1.378e-19 J at
300 K, and correctly fails a zero budget.

**Noninterference is a checked property of organism internals.** The
High level is sealed weights (secret by default), `@secret param:` /
`state:` / `arg:` declarations. The Low level is everything that leaves
the organism: `print`, `witness`, file and checkpoint writes, `die`,
`migrate`, and the return value of a declared sink (`main` is implicit).
`coyote-apple flow f.cy` rejects any program where a secret reaches Low.
It tracks two things value-taint misses: **implicit flows** — a secret
that only *decides* a branch which writes a public value (a
program-counter label is joined into every assignment, store, call and
return under the branch) — and **interprocedural flow** — summaries
computed to a fixed point, so a callee that reads a secret returns one
and a secret argument may not enter a parameter the callee treats as
public. Release is explicit and audited: `// @declassify infer` names
the intended public channel, every used release is recorded, and
`certify` binds `noninterference`; `--check` re-derives it.
`examples/noninterference.cy` declassifies a model output and passes;
`examples/noninterference_bad.cy` demonstrates three leaks — explicit,
implicit and stdout — and fails all three. Details:
[NONINTERFERENCE.md](NONINTERFERENCE.md).

**Differential privacy is a graded serving contract.** A query over
private internals spends budget. `// @dp release rr
mechanism=randomized_response epsilon=0.5 sensitivity=1
flip=0.3775406687981454` declares the mechanism; `// @dp budget
epsilon=2.0 delta=1e-9` declares what the organism may spend.
`coyote-apple dp f.cy` recomputes the mechanism's calibration from the
declared `(ε, δ, sensitivity)` and demands the source uses exactly that
noise scale (and calls `rand()`), counts the release executions along the
serving call graph from `main`/`@serve`, treats a call in a loop or
recursive cycle as unbounded unless a `// @dp schedule fn=N` caps it,
and composes the schedule under both **sequential** and **advanced**
(Dwork–Rothblum–Vadhan) composition, keeping the tighter valid bound. It
fails if the composed `(ε, δ)` exceeds the budget. `certify` binds
`differential_privacy`; `--check` re-derives it. `examples/dp_serve.cy`
spends 3 × 0.5 = 1.5 of a 2.0 budget and passes; `examples/dp_over.cy`
spends 1.5 against 1.0 and is refused. Details:
[DIFFERENTIAL_PRIVACY.md](DIFFERENTIAL_PRIVACY.md).

**The fleet is a typed session, not a hope.** `coyote-apple sessions
fleet.mps --trace t.jsonl --prefix` reads a global type (a
choreography of which role sends which label to which role), validates
it, and **projects** it to a deterministic local type per rank
(Honda–Yoshida–Carbone). A choice whose branches a role cannot observe
is rejected as unprojectable; the surviving global type is
deadlock-free by the session-types theorem. A JSONL message trace is
then replayed against every role's local type, so the fleet's actual
communication is checked against the choreography, not the other way
round. `--role R` prints one projection; `--json` emits the full claim
with each role's monitor result. A `.cy` program binds its fleet with
`// @session global.mps [trace=events.jsonl] [prefix]`; `certify` then
binds `session_types` and `--check` re-derives it. `examples/fleet.mps`
is a four-rank inference pipeline (prefix trace) and
`examples/auth.mps` is a three-party choice that completes. Details:
[SESSIONS.md](SESSIONS.md).

**Reversible circuits run on labels, backward too.** `coyote-apple
enc_rev f.cy` lowers a `rev host fn` to NOT/CNOT/Toffoli, garbles every
gate into a table of one-time-pad encrypted output labels under 128-bit
wire labels, and evaluates by table lookup. The evaluator sees no
plaintext — and because each gate is self-inverse, a backward table per
gate lets the inverse uncompute **in ciphertext space**, recovering the
initial labels bit for bit. `faithful` (forward decodes to the plaintext
result) and `inverse_labels` (the backward pass restores every initial
label) are checked, not asserted, along with a wrong-key probe over
every table entry. `// @enc rev NAME` binds the claim into `certify` as
`encrypted_reversible`; `--check` re-garbles and re-derives it.
`examples/enc_rev.cy` is 6,364 gates / 69,152 table entries;
`examples/arx.cy`'s 8-round mixer is 16,876 gates. This is a garbled
circuit, not FHE; the docs draw the line. Details:
[ENCRYPTED_REVERSIBLE.md](ENCRYPTED_REVERSIBLE.md).

**The weights are part of the certificate.** `// @model DIR` binds a
program to a model artifact. `coyote-apple model prove DIR` hashes every
file and every safetensors tensor into one canonical root, checks that
tensor spans exactly cover the data section, and checks that layer
shards form a contiguous cover from 0. Each `param … @ "file::tensor"`
must resolve inside the artifact with a compatible dtype and shape.
`model verify proof.json --dir DIR` re-hashes the tree elsewhere and
reports every discrepancy, so a flipped weight byte, a missing shard,
or a smuggled file is caught. `certify` records `model_artifact` and
`--check` re-scans and re-derives it. `models/qwen3-0.6b` is 311 tensors
and 751,632,384 parameters. Details:
[MODEL_PROOF.md](MODEL_PROOF.md).

**Two semantics, one source.** The host VM runs `i64` word-level;
`rev_emit` lowers the same function to bits. `coyote-apple xlate f.cy`
uses the VM as the oracle and the gate list as the artifact, compares
every returned leaf over a deterministic corpus with boundary vectors,
and `--bits K` checks every low-`K` assignment exhaustively (up to
`2^20` cases). `--netlist proof.json` validates an artifact you did not
just emit: it recomputes the digest over that gate list and runs those
gates. `// @xlate NAME` binds `translation_validation` into `certify`;
`--check` re-runs the corpus. Details:
[TRANSLATION_VALIDATION.md](TRANSLATION_VALIDATION.md).

**Values carry their lineage.** `lineage` propagates the set of source
atoms — params, inputs, state, tables, host arguments — through tensor
and host arithmetic. Contracts prove containment (`fn mix: io:x,
lineage:dataset`) or **non-dependence** (`fn mix ! lineage:secret_seed`),
the fact exact deletion needs. A param's `lineage <key>` citation ties
it to declared provenance, and the per-output manifest is committed by
one root. `// @lineage` binds `lineage_carrying` into `certify`;
`--check` re-propagates and re-derives the root. Details:
[LINEAGE.md](LINEAGE.md).

The grammar — `enc fn`, `import "x" as m`, dtype generics (`fn f<D>`),
and the `?` propagate operator — lives upstream in public `coyote`
(MIT); the reversible grammar (`rev fn`, `rev host fn`, `uncall`,
`fi`, `<=>`, `^=`) lives in the sibling `coyote` core checkout this
repo builds against — not yet in the public MIT tree. This repo
carries the engines (Metal, MIL/Espresso, CKKS, the reversible
verification verbs) and the toolchain surface.
`import "name"` resolves installed packages
from `~/.coyote/pkg`. Build with a sibling `coyote` checkout:
`cargo build --release`.

**Build topology (important):** the sibling checkout must be the
**private dirty tree** (`coyote-rev`, branch `rev-core`) — it carries
the reversible grammar, `revck`/`rev_lower`, the i64 dtype/evaluator
support, and the native binary-emission builtins this profile's
engines compile against. Building against the public MIT `coyote`
alone currently fails with a census of rev-AST references
(`rev_lower`, `TStmt::Swap`, `DType::I64`, …) — that is the intended
split (MIT release stays rev-free; rev work lives in the dirty tree
and in this profile), not a broken checkout. Feature-gating the
profile so the public pair builds standalone is tracked roadmap work
in the ANASTASIS plan (MEGAPLAN Phase 16).

Bootstrap (full profile, one command sequence):

```bash
git clone https://github.com/savageAZfck/coyote-rev.git ../coyote
git -C ../coyote checkout rev-core
cargo build --release   # in this repo; path dependency resolves to ../coyote
```

The public MIT `coyote` is the clean-room language subset on purpose:
no rev grammar, no rev passes, no i64 tensor rung. Everything
reversible — grammar, checker, inverse derivation, gate lowering,
encryption — lives in the dirty tree and in this profile.

## license

Source-available, proprietary — see [LICENSE](LICENSE). Personal,
educational, research, audit, and security-review use is granted to
everyone; commercial use requires the Owner's written consent. The
public `coyote` language remains MIT.
