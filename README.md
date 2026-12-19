# coyote-apple

**One `.cy` language, five execution strata, and a verification stack that proves what ran.**

`coyote-apple` is the Apple-silicon engine and toolchain distribution for
[Coyote](https://github.com/savageAZfck/coyote). Write one typed program and
run it on the CPU, Metal GPU, Apple Neural Engine, encrypted LWE/CKKS
ciphertext, or as a reversible program with a compiler-derived inverse. The
same artifact can also cross a treaty'd mesh, an attested remote node, or a
multi-rank ANE pipeline, with signed results and one hash-chained witness log.

This repository carries the first-party engines and organisation surface:
oracle, audit, witness chains, package signing, reversible lowering,
all-input gate proofs, and universal dissection. The public Coyote language
stays MIT and clean-room; this distribution is source-available under
[LICENSE](LICENSE).

---

## Five substrates for one program

| Stratum | Runs on | What it gives you |
|---|---|---|
| `fn` | ANE through MIL/Espresso | resident-pipeline shards, one `execute_sync` per token |
| `gpu fn` | Metal | fused kernels and resident parameter buffers |
| `host fn` / `reflex` | CPU organism VM | deterministic replay, witness chain, `det`/`stoch` constitution |
| `enc fn` | LWE/CKKS ciphertext | evaluation without plaintext; `enc_rev` also garbles reversible circuits with a ciphertext-space inverse |
| `rev fn` / `rev host fn` | compiler-derived inverse | `uncall f` runs the inverse; `revcheck` checks `inv ∘ f = id`; `rev_emit` lowers to NOT/CNOT/Toffoli; `prove` checks the netlist and reversal for **all inputs** with a small RUP kernel |

**Sites** add location to the stratum: `mesh fn` runs on a treaty'd peer,
`pcc fn` on an attested remote node, `pcc enc fn` on ciphertext at that node,
and `ranknode`/`serve`/`fleet` run multi-rank ANE serving with KV lanes,
failover, and a witness journal.

---

## Measured highlights

- **Resident ANE decode:** Qwen3-0.6B reference on a fanless MacBook Air —
  CPU ~4,300 ms/token · GPU ~140 ms/token · per-op ANE ~48,000 ms/token ·
  **resident ANE 31 ms/token (32 tok/s), token-identical to the CPU
  reference.** Measured with `coyote-apple oracle <file.cy> --resident <dir>`.
- **CY4B:** the ~4B decoder this toolchain grew — 36 layers, d=2560,
  distilled from a Qwen3-14B-4bit teacher, exported and seated as resident
  ANE shards (`d14b_cy_shards`, `d14b_ane_v3`). Training, export, and ANE
  conversion use the same language (`gpu fn` phases plus `shardize`).
- **Reversible corpus:** `rev_emit` produces zero-garbage netlists — for
  example `arx` 16,876 gates, `seal` 16,492 gates, `rev_if_nested` 63,788
  gates, and `revtrain` step 2,167 gates. `revtrain` chains recover bit-exact
  (`inv^N ∘ f^N = id`, exact unlearning over the chain).
- **All-input gate proofs:** `seal` closes in ~2.9 s, `arx8` in ~3.1 s, and
  guarded nested `nest` in ~10.4 s, all under the 15 s ceiling. Stored proofs
  re-check without the solver. Details and transcripts: [PROOF.md](PROOF.md).
- **ANASTASIS runtime:** `examples/prod_md.cy` mirrors the production
  reversible-MD engine — blind fold at **2.258 Å** on Trp-cage, all phases
  rewound exact. See [anastasis](https://github.com/savageAZfck/anastasis).
- **Adiabatic pricing:** `coyote-apple adiabatic` simulates power-clock
  energy over real emitted netlists (recovery factors up to ~15.7× at 1 µs;
  model in [ADIABATIC.md](ADIABATIC.md)).

---

## Machine-checked gate proofs

`coyote-apple prove <file.cy> --fn <name>` proves two properties for every
input bit assignment:

1. **`equiv_forward`** — the NOT/CNOT/Toffoli netlist equals an independent
   bit-vector lowering of the source function.
2. **`reversing_restores_every_wire`** — the reversed gate list restores every
   wire, ancillas included.

`rev_emit` records cut points after source operations, including statements
inside inlined calls and `RevIf` branch arms. Branch-arm cut points carry the
branch condition as a guard; nested branches carry the whole guard path. The
prover proves each local cut point, lifts the local RUP proof into the global
CNF, derives direct equality clauses, and uses proven cut points as a
frontier for later local cones. Only unconditional equalities become a
frontier; guarded equalities stay conditional on their guard path.

The CDCL solver and the emitter are **untrusted**. Only `src/rup.rs` and the
small CNF encoder are trusted. A stored proof re-checks with `--check`:

```bash
coyote-apple prove examples/seal.cy --fn seal -o /tmp/seal.proof.json
coyote-apple prove examples/seal.cy --fn seal --check /tmp/seal.proof.json
```

`tests/gateproof.sh` proves `sgd_step`, `arx_mv`, `seal`, `arx8`, and `nest`,
then re-checks each stored proof. Every prove and check must finish under a
strict 15-second limit.

---

## Quick start

This profile builds against a sibling `coyote` checkout on branch `rev-core`
with the reversible grammar and checker:

```bash
git clone https://github.com/savageAZfck/coyote-rev.git ../coyote
git -C ../coyote checkout rev-core
cargo build --release --offline
cargo test --release --offline
./tests/gateproof.sh
```

Main proof commands:

```bash
coyote-apple rev_emit examples/arx.cy -o /tmp/arx.json
coyote-apple prove examples/arx.cy --fn arx8
coyote-apple prove examples/rev_if_nested.cy --fn nest -o /tmp/nest.proof.json
coyote-apple prove examples/rev_if_nested.cy --fn nest --check /tmp/nest.proof.json
coyote-apple revtrain examples/revtrain.cy --fn sgd_step --steps 8
coyote-apple therm examples/seal.cy
```

---

## Language sketch

```cy
import "math.cy" as m            // namespaced modules — m::name()

fn act<D>(x: D[64]) -> D[64] {   // dtype generics bind per callsite
    x @ w * 0.125
}

enum R { Ok(i64), Err(str) }
host fn chain() -> R {
    let a = fallible()?;          // ? — Ok binds, Err propagates
    return R::Ok(a);
}
```

Reversible functions use the same syntax and types with `rev fn` or
`rev host fn`. The compiler derives the inverse, `uncall f(...)` runs it, and
`rev_emit` produces the gate-level netlist that `prove` verifies for all
inputs.

Constitutions are compile-time: `sealed` weights are physically unnameable in
host code; `cap` permissions are checked across the call graph; `det`/`stoch`
separates deterministic replay from sampling; `revck` rejects irreversible
statements in `rev` bodies before they compile. Grammar:
[LANGUAGE.md](LANGUAGE.md). Reversible stratum: [REV_SPEC.md](REV_SPEC.md),
status in [REVERSIBLE.md](REVERSIBLE.md), proofs in [PROOF.md](PROOF.md).

---

## Verbs

**Execution and authoring**

```text
coyote-apple new <name> [--program]       scaffold a project
coyote-apple run <file.cy> [--cpu]        organism decode with witness chain
coyote-apple test <file.cy> [--cpu]       host fn test_*() runner
coyote-apple fmt <file.cy> [--check]      canonical formatter
coyote-apple doc <file.cy> [-o md]        generated API markdown
coyote-apple lsp                          language server
coyote-apple pkg install|list|remove|search
coyote-apple shardize <f.cy> -o <dir> [--rope-base N] [--tmpl <shard.mlmodelc>] [--tied-embeddings]
                                          resident-ANE .mlmodelc shard directory
coyote-apple oracle <f.cy> [--resident <dir>] [--tol X] [--json]
                                          CPU-vs-spec/silicon parity gate
coyote-apple bench <file.cy> [--runs N]   end-to-end and dispatch timing
coyote-apple prof <file.cy> [--runs N]    per-dispatch device timing
```

**Verification**

```text
coyote-apple revcheck <f.cy> [--tol X]    inv ∘ f = id on every rev pair
coyote-apple rev_emit <f.cy> [-o netlist.json] [--verilog]
                                          gate lowering + roundtrip proof
coyote-apple prove <f.cy> [--fn NAME] [-o proof.json] [--check proof.json]
                                          all-input machine-checked gate proof
coyote-apple revtrain <f.cy> [--steps N] [--fn NAME]  reversible training chains
coyote-apple revscale <f.cy> [opts]       tensor-scale reversible rung
coyote-apple therm <f.cy>                 garbage bits + Landauer bound
coyote-apple adiabatic <f.cy>             power-clock energy-recovery simulation
coyote-apple enc_rev <f.cy>               garbled labels; inverse in ciphertext space
coyote-apple certify <f.cy> [--check c.json]  proof-carrying certificate (15 claims)
coyote-apple flow <f.cy>                  noninterference for secrets
coyote-apple dp <f.cy>                    graded differential-privacy contracts
coyote-apple sessions <global.mps>        multiparty session types over traces
coyote-apple model prove|verify|inspect   proof-carrying model artifacts
coyote-apple xlate <f.cy>                 VM-vs-bitnetlist semantic validation
coyote-apple lineage <f.cy>               lineage-carrying values + contracts
coyote-apple conform <f.cy> --spec s.cyproto  session conformance over witness chain
coyote-apple caps <f.cy> [--deny|--allow|--pure]  capability policy gate
coyote-apple referee <f.cy> [--replay]    RDoC bisection over the witness chain
```

**Federation and serving**

```text
coyote-apple meshnode  --listen h:p       treaty'd peer execution site
coyote-apple pccnode   --listen h:p       attested remote-compute site
coyote-apple peernode  --listen h:p --treaty t.json
coyote-apple shardize <f.cy> -o d --world N [--hosts h1,h2,...]
coyote-apple fleet up|down|status --world <w>
coyote-apple fleetcheck --world <w>
coyote-apple serve --world world.json [--listen h:p]
coyote-apple ranknode --shard <dir> --listen h:p
coyote-apple ask "prompt" --to h:p
```

Full verb reference: [APPLE.md](APPLE.md). `demo/five_strata.sh` runs three
nodes, one organism, five substrate × site strata, and one witness chain live.

---

## Repository map

```text
src/          engines and verbs: adiabatic, certify, enc_rev, fleet, flow, dp,
              lineage, lsp, mesh, modelproof, oracle, pcc, peer, plugins,
              ranknode, referee, rev_emit/revcheck/revscale/revtrain,
              gateproof/rup, serve, sessions, shardize, therm, ...
examples/     .cy corpus: reversible demos (arx, seal, rev_if_nested, revtrain,
              enc_rev), prod_md mirror, ballistic_gas, revmind, qwen*/cy4b models
demo/         five_strata.sh live stack, films and renderers
lib/std/      standard library ports
docs/         MEGAPLAN-14B-SPLIT.md, MEGAPLAN_14B.md, MEGAPLAN_TRIBRAIN.md,
              HANDOFF-14B.md, SPEC14B.md
tests/        gateproof.sh and integration suites
*.md          APPLE, LANGUAGE, REVERSIBLE, REV_SPEC, PROOF, ADIABATIC, BRAIN,
              BALLISTIC, REVMIND, FORGETTING, BACKWARD_UNIVERSE,
              NONINTERFERENCE, DIFFERENTIAL_PRIVACY, SESSIONS,
              ENCRYPTED_REVERSIBLE, MODEL_PROOF, TRANSLATION_VALIDATION, LINEAGE
```

Application extern layers do not live here. Set `COYOTE_PLUGIN_SRC` to a Rust
file at build time; it must expose `bind_all(vm, source)` and may expose
`cli(cmd, args)`. The CLI hook runs before built-in verbs, so application
commands such as the Bad Apple tribrain command live in their own repositories.
The default build has no plugin.

## Documentation

- [APPLE.md](APPLE.md) — full verb reference and distribution architecture
- [PROOF.md](PROOF.md) — all-input gate proof, cut-point composition, trusted base
- [REVERSIBLE.md](REVERSIBLE.md) — reversible stratum status, measured netlists
- [REV_SPEC.md](REV_SPEC.md) — reversible language specification
- [LANGUAGE.md](LANGUAGE.md) — language grammar and core semantics
- [ADIABATIC.md](ADIABATIC.md) — power-clock energy-recovery model
- [BRAIN.md](BRAIN.md), [REVMIND.md](REVMIND.md), [BALLISTIC.md](BALLISTIC.md) —
  model and organism experiments

## License

Source-available, proprietary — see [LICENSE](LICENSE). Personal, educational,
research, audit, and security-review use is granted to everyone; commercial
use requires the Owner's written consent. The public `coyote` language remains
MIT.
