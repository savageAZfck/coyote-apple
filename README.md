# coyote-apple

**The Apple edition of Coyote: one `.cy` language, five execution strata,
every site they can run — and a verification stack that proves what it ran.**

`coyote-apple` is the engine and toolchain distribution for
[Coyote](https://github.com/savageAZfck/coyote) on Apple silicon. The same
source compiles/runs on CPU, Metal/GPU, the Apple Neural Engine, in
ciphertext, and as **reversible programs with compiler-derived inverses** —
and dispatches across sites (local, treaty'd mesh peer, attested remote
node, multi-rank fleet) over an authenticated wire with signed results and
one hash-chained witness log.

This distribution carries the first-party engines and org surface
(oracle, audit, witness chains, package signing, universal dissection).
Source-available proprietary — read, audit, build freely; commercial use
requires consent. The public Coyote language stays MIT and clean-room.

---

## What it does

**Strata** — the same function, five substrates:

| stratum | runs as | notes |
|---|---|---|
| `fn` | ANE via MIL/Espresso | resident-pipeline shards, one `execute_sync` per token |
| `gpu fn` | Metal programs | per-layer GPU execution |
| `host fn` / `reflex` | CPU organism VM | deterministic replay (`det`/`stoch` constitution) |
| `enc fn` | LWE/CKKS ciphertext | encrypted evaluation; `enc_rev` garbles reversible circuits with a ciphertext-space inverse |
| `rev fn` / `rev host fn` | compiler-derived inverse | `uncall f` executes the inverse; `revcheck` proves `inv∘f = id`; `rev_emit` lowers to NOT/CNOT/Toffoli with measured zero garbage |

**Sites** — `mesh fn` (treaty'd peer), `pcc fn` (attested remote),
`pcc enc fn` (ciphertext on that node), ranknodes + `serve` + `fleet`
(multi-rank ANE-resident serving with KV lanes, failover, journal).

Measured, shipped headlines:

- **Resident ANE decode:** Qwen3-0.6B reference, fanless MacBook Air —
  CPU ~4,300 ms/tok · GPU ~140 ms/tok · per-op ANE ~48,000 ms/tok ·
  **resident ANE 31 ms/tok (32 tok/s), token-identical to the CPU
  reference.** Verified by `coyote-apple oracle --resident`.
- **CY4B:** the ~4B decoder this toolchain grew — 36 layers, d=2560,
  distilled from a Qwen3-14B-4bit teacher, exported and seated as resident
  ANE shards (`d14b_cy_shards`, `d14b_ane_v3`). Training, export, and ANE
  conversion are the same language (`gpu fn` phases + `shardize`).
- **Reversible corpus:** `rev_emit` proves gate-level roundtrip with
  measured `garbage = 0` (Landauer floor 0 J) — e.g. `arx` 16,876 gates,
  `revtrain` step 2,167 gates; `revtrain` chains recover bit-exact
  (`inv^N ∘ f^N = id` — exact unlearning over the chain).
- **ANASTASIS runtime:** `examples/prod_md.cy` mirrors the production
  reversible-MD engine — blind fold at **2.258 Å** on Trp-cage, all phases
  rewound exact. See [anastasis](https://github.com/savageAZfck/anastasis).
- **Adiabatic pricing:** `coyote-apple adiabatic` simulates power-clock
  energy over real emitted netlists (recovery factors up to ~15.7× at
  1 µs on shipped circuits; model in [ADIABATIC.md](ADIABATIC.md)).

---

## Verbs

Core execution:

```
coyote-apple run <file.cy> [--cpu]            organism decode (witness chain)
coyote-apple shardize <f.cy> -o <dir>         resident-ANE shard directory
coyote-apple oracle <f.cy> --resident <dir>   CPU-vs-resident parity gate
diffprobe <file.cy> <shard_dir> [steps]       tensor-level CPU-vs-ANE diff
anepush <shard_dir> <tok,ids> [n]             resident decode smoke
```

Verification stack (each binds into `certify`; `--check` re-derives):

```
coyote-apple revcheck <f.cy> [--tol X]        inv∘f = id on every rev pair
coyote-apple rev_emit <f.cy> [-o netlist.json] gate lowering + roundtrip proof
coyote-apple revtrain <f.cy> [--steps N]      reversible training chains
coyote-apple therm <f.cy>                     garbage bits + Landauer bound (@budget-checked)
coyote-apple adiabatic <f.cy>                 power-clock energy-recovery simulation
coyote-apple enc_rev <f.cy>                   garbled labels; inverse in ciphertext space
coyote-apple specdec --draft D --target T --ids "1,2,.."
                                               speculative decoding: draft proposes, target verifies
                                               (KV-rewind rollback), tape-logged, lossless-checked in-process
coyote-apple certify <f.cy> [--check c.json]  proof-carrying certificate (15 claims)
coyote-apple flow <f.cy>                      noninterference: secrets never reach Low
coyote-apple dp <f.cy>                        graded differential-privacy contracts
coyote-apple sessions <global.mps>            multiparty session types over traces
coyote-apple model prove|verify|inspect       proof-carrying model artifacts
coyote-apple xlate <f.cy>                     VM-vs-bitnetlist semantic validation
coyote-apple lineage <f.cy>                   lineage-carrying values + contracts
coyote-apple conform <f.cy> --spec s.cyproto  session conformance over witness chain
coyote-apple caps <f.cy> [--deny|--allow|--pure]  capability policy gate
coyote-apple referee <f.cy> [--replay]        RDoC bisection over the witness chain
```

Federation & serving:

```
coyote-apple meshnode  --listen h:p           serve bound programs (mesh site)
coyote-apple pccnode   --listen h:p           attested node (signed exec, enc×pcc)
coyote-apple peernode  --listen h:p --treaty t.json
coyote-apple shardize <f.cy> -o d --world N   per-rank dirs + world.json
coyote-apple fleet up|down|status|check       fleet lifecycle + conformance
coyote-apple serve --ranks h1,h2 --listen h:p serving tier (KV lanes, failover)
coyote-apple ranknode --shard <dir> --listen h:p   ANE-resident rank serving
coyote-apple ask "prompt" --to h:p            serving-tier client (streaming)
```

Product surface: `fmt` (canonical formatter) · `pkg` (registry) · `lsp`
(language server) · `new doc test spec watch gold weights genmask audit
diff bench prof package verify unpack inspect emit replay mind port`.
Full surface: [APPLE.md](APPLE.md). `demo/five_strata.sh` runs three nodes,
one organism, five substrate×site strata, one witness chain — live.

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

Constitutions are compile-time: `sealed` weights are physically unnameable
in host code; `cap` permissions are checked across the call graph;
`det`/`stoch` separates deterministic replay from sampling; `revck`
rejects irreversible statements in `rev` bodies before they compile.
Grammar upstream (MIT): [LANGUAGE.md](LANGUAGE.md). Reversible stratum:
[REV_SPEC.md](REV_SPEC.md), status in [REVERSIBLE.md](REVERSIBLE.md).

---

## Build

This profile builds against a sibling `coyote` checkout that must carry the
reversible grammar/checker/i64 support — the private `coyote-rev` tree,
branch `rev-core`. (Building against public MIT `coyote` alone currently
fails on rev references; that split is intended — MIT release stays
rev-free, rev work lives in the dirty tree and this profile.)

```bash
git clone https://github.com/savageAZfck/coyote-rev.git ../coyote
git -C ../coyote checkout rev-core
cargo build --release
```

## Repository map

```
Application extern layers do not live here. Set `COYOTE_PLUGIN_SRC` to a
Rust file at build time; it must expose `bind_all(vm, source)` and may
expose `cli(cmd, args)`. Both are dispatched on every path. The default
build has no plugin.

src/        engines + verbs (adiabatic, certify, enc_rev, fleet, flow, dp,
            lineage, lsp, mesh, modelproof, oracle, pcc, peer, ranknode,
            referee, rev_emit/revcheck/revtrain, sessions, therm, …)
examples/   69 .cy programs: rev demos (arx, seal, revtrain, enc_rev),
            prod_md mirror, ballistic_gas, revmind, models (qwen*, cy4b)
demo/       five_strata.sh live stack, films and renderers
lib/std     standard library ports
*.md        APPLE, LANGUAGE, REVERSIBLE/REV_SPEC, ADIABATIC, BRAIN,
            BALLISTIC, REVMIND, FORGETTING, BACKWARD_UNIVERSE,
            NONINTERFERENCE, DIFFERENTIAL_PRIVACY, SESSIONS,
            ENCRYPTED_REVERSIBLE, MODEL_PROOF, TRANSLATION_VALIDATION,
            LINEAGE
```

## License

Source-available, proprietary — see [LICENSE](LICENSE). Personal,
educational, research, audit, and security-review use granted to everyone;
commercial use requires the Owner's written consent. The public `coyote`
language remains MIT.
