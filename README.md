# coyote-apple

**One `.cy` language, five execution strata, and a verification stack that proves what ran.**

`coyote-apple` is the Apple-silicon engine and toolchain distribution for
[Coyote](https://github.com/savageAZfck/coyote). Write one typed program and
run it on the CPU, Metal GPU, Apple Neural Engine, leveled ring-LWE CKKS
ciphertext (with slots, rotations, and relinearization; no bootstrap), or as
a reversible program with a compiler-derived inverse. The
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
| `enc fn` | leveled ring-LWE CKKS ciphertext | slot arithmetic, ciphertext×ciphertext multiplication with relinearization, rotations, and rescaling without plaintext (leveled, no bootstrap); `enc_rev` also garbles reversible circuits with a ciphertext-space inverse |
| `rev fn` / `rev host fn` | compiler-derived inverse | `uncall f` runs the inverse; `revcheck` checks `inv ∘ f = id`; `rev_emit` lowers to NOT/CNOT/Toffoli; `prove` checks the netlist and reversal for **all inputs** with a small RUP kernel |

**Sites** add location to the stratum: `mesh fn` runs on a treaty'd peer,
`pcc fn` on an attested remote node, `pcc enc fn` on ciphertext at that node,
and `ranknode`/`serve`/`fleet` run multi-rank ANE serving with KV lanes,
failover, and a witness journal.

---

## Measured highlights

- **All-input gate proofs:** `prove` closes `seal` (~2.9 s), `arx8` (~3.1 s),
  and guarded nested `nest` (~10.4 s) under a strict 15 s ceiling. Stored
  proofs re-check without the solver. The closed set also includes `sgd_step`,
  `arx_mv`, `branchmix`, `round_fn`, `ladder`, and `apply`.
  Details: [PROOF.md](PROOF.md).
- **Reversible programs and exact unlearning:** `rev_emit` lowers programs to
  zero-garbage NOT/CNOT/Toffoli netlists with compiler-derived inverses.
  `revtrain` proves `inv^N ∘ f^N = id`. Reversible Mind (`revmind`) lowers to
  50,326 gates with zero garbage and returns bit-identically to its birth
  state after training; Perfect Forgetting trains for 10,000 steps and rewinds
  bit-exact (`xor_diff = 0`); Backward Universe runs 20,000 generations in
  5.8 s and matches all 200 backward snapshots to forward ones; Ballistic
  Computer conserves 29 balls across 600 generations. See
  [REVERSIBLE.md](REVERSIBLE.md), [REVMIND.md](REVMIND.md),
  [FORGETTING.md](FORGETTING.md), [BACKWARD_UNIVERSE.md](BACKWARD_UNIVERSE.md),
  and [BALLISTIC.md](BALLISTIC.md).
- **One verification stack across domains:** `certify` emits proof-carrying
  certificates (15 claims), and `--check` re-derives them. Separate gates cover
  model artifacts with file and tensor roots, noninterference with
  program-counter labels, graded differential-privacy contracts, multiparty
  session types, lineage, translation validation, capability policy, and RDoC
  referee bisection over hash-chained witness logs. See [MODEL_PROOF.md](MODEL_PROOF.md),
  [NONINTERFERENCE.md](NONINTERFERENCE.md),
  [DIFFERENTIAL_PRIVACY.md](DIFFERENTIAL_PRIVACY.md), [SESSIONS.md](SESSIONS.md),
  [LINEAGE.md](LINEAGE.md), [TRANSLATION_VALIDATION.md](TRANSLATION_VALIDATION.md),
  and [APPLE.md](APPLE.md).
- **Encrypted reversible circuits:** `enc_rev` garbles reversible netlists and
  evaluates forward and backward in ciphertext space. `arx8` becomes 16,876
  gates / 171,328 table entries / 4,352 wires and runs in about 5 s with
  171,328 wrong-key probes and 0 collisions; `enc_mix` is 6,364 gates and
  69,152 entries. See [ENCRYPTED_REVERSIBLE.md](ENCRYPTED_REVERSIBLE.md).
- **ANASTASIS reversible MD:** `examples/prod_md.cy` mirrors the production
  reversible molecular-dynamics engine: blind fold at **2.258 Å** on Trp-cage,
  all phases rewound exact. See
  [anastasis](https://github.com/savageAZfck/anastasis).
- **Adiabatic energy recovery:** the simulator prices power-clock recovery on
  real shipped netlists. At 1 µs, `hp3d_anneal.apply` recovers 15.68×,
  `ballistic step_gas` recovers 10.10× even at 181,943,520 gates,
  `revmind.train_step` recovers 6.93×, and `cipher.coupling` recovers 4.77×.
  Model: [ADIABATIC.md](ADIABATIC.md).
- **Federated execution and attested serving:** `demo/five_strata.sh` runs
  treaty'd mesh execution, attested remote nodes, treaty exchange, a witness
  chain shared across nodes, and ciphertext × remote evaluation live. The wire
  uses mutual HMAC authentication and AES-256-GCM. `pcc` verifies a
  nonce-bound manifest before secrets cross and signs each result. `shardize
  --world`, `ranknode`, `serve`, and `fleet` split ANE layers across ranks with
  KV lanes, admission control, failover, and a witness journal.

---

## Physics and aerospace projects

Nine exact-reversible projects built in Rust and `coyote-apple` `.cy` kernels,
with fail-closed proof harnesses and no Python, CoreML, or external scientific
libraries:

| Project | What it does |
|---|---|
| [anastasis](https://github.com/savageAZfck/anastasis) | Exact-reversible molecular dynamics: blind fold at **2.258 Å Kabsch / contact F1 0.676** on Trp-cage, 21/21 proof checks, zero garbage bits, encrypted pose screening |
| [tokamak-rev](https://github.com/savageAZfck/tokamak-rev) | Reversible tokamak disruption-control stack with bit-exact control kernels and shot-trace verification |
| [fission-rev](https://github.com/savageAZfck/fission-rev) | Exact-reversible 3D fission reactor kinetics, Xenon-135 transient control, and blind warhead treaty verification |
| [quantum-rev](https://github.com/savageAZfck/quantum-rev) | Exact-reversible QEC: sub-150 µs surface-code syndrome decoder, cosmic-ray phonon burst rewind, 4 MiB constant-memory noise calibrator, blind quantum-cloud protocol, 512-qubit dual-shard mesh |
| [hologram-rev](https://github.com/savageAZfck/hologram-rev) | Exact-reversible AdS/CFT bulk reconstruction, black-hole Page-curve unitarity, Hayden-Preskill scrambling, and 128-qubit boundary mesh; NASA-STD-7009A / NPR 7150.2D assurance mapping |
| [grid-rev](https://github.com/savageAZfck/grid-rev) | Reversible power-grid assurance: 9-bus 3-machine AC/DC flow and RK4 swing dynamics, TMR PLC Verilog with 192 SEU trials and 0 silent corruptions, zero-heap no_std DNP3/GOOSE SCADA, SIL-4 bundle |
| [reentry-rev](https://github.com/savageAZfck/reentry-rev) | Exact-reversible hypersonic reentry: zero-drift 3D entry dynamics, plasma-sheath blackout rewind, 4 MiB constant-memory TPS fitting, encrypted range-safety screening |
| [orbit-rev](https://github.com/savageAZfck/orbit-rev) | Real-time exact-reversible 3D orbital mechanics, adjoint orbital parameters, and Kessler-syndrome space-debris collision prediction and avoidance |
| [sonar-rev](https://github.com/savageAZfck/sonar-rev) | Real-time exact-reversible 3D acoustic and elastic wave propagation with full-waveform inversion and reverse-time migration |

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

`tests/gateproof.sh` proves `sgd_step`, `arx_mv`, `seal`, `arx8`, `nest`,
bounded `loopmix`, `swmix`, nested `ladder`, and the `w32`/`w128u` width
kernels, then re-checks each stored proof. It also checks fixed-shape tensor
argument lowering. Every prove and check must finish under a strict 15-second
limit.

Proof artifacts embed the CNF and gate list. Re-check one with the
independent C checker (`tools/verify_proof.c`, C11 with libc only, no heap
allocation, no pointer tricks, no shared code with `src/rup.rs`) or export
DIMACS/DRAT with `--cnf` / `--drat`. Build the checker with
`cc -O2 -std=c11 tools/verify_proof.c -o /tmp/verify-proof`, then run
`/tmp/verify-proof proof.json`. Format:
[PROOF_FORMAT.md](PROOF_FORMAT.md). Limits and guarantees:
[PROOF.md § Theoretical boundaries](PROOF.md#theoretical-boundaries-and-honest-guarantees).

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

### Homebrew on Apple Silicon (arm64 macOS)

`Formula/coyote-apple.rb` installs the prebuilt arm64 tarball from a custom
tap. It installs `coyote-apple`, `verify_proof`, `LICENSE`, `README.md`, and
`SHA256SUMS`. The binaries are ad-hoc signed because this distribution has no
Apple Developer ID. The install and tests use no Python, LLVM, Clang, or Xcode
and make no phone-home connection. The formula's test verifies both strict
code signatures, fail-closed capability denial (`--deny cap` and
`--deny=cap`), `revcheck --tol 0` with `max_diff: 0.000000`, and every
`SHA256SUMS` entry bit-for-bit.

```bash
# For a local test, point the tap at a small git repo that contains
# Formula/coyote-apple.rb. A published tap uses the same install command.
brew tap local/coyote-apple /path/to/tap-repo
brew install --formula local/coyote-apple/coyote-apple
brew test coyote-apple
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

## Kernel driver pipeline (`cy_fw`)

The `cy_fw/` tree is the folded-in fail-closed pipeline for unmodified Linux
kernel driver and bus/firmware source: selection, freeze, header synthesis,
verbatim slicing, reversible `.cy` lifting through `coyote-apple port`, bounded
RUP proof checking, and sanitizer/fault fuzzing. Its tools are pure Rust except
the standalone C11 proof checker; no Python is used. All 424 lifted functions
currently have emitted proofs that pass the independent C checker (0 over
budget), and the full v5 fuzz pass covers all 5 faults. Its artifacts stay under
`cy_fw/` and `cy_fw/ground_truth/` remains mode `000` until scoring unlocks it.

```bash
make cy-fw-build     # rustc + cc tools into cy_fw/build
make cy-fw-verify    # offline audit: seals, proofs, reproducers, $0.00 API
make cy-fw-score     # verify seal -> unlock ground_truth -> score
```

See [cy_fw/README.md](cy_fw/README.md) for the full command list and
[CY_FW_SCORECARD.md](cy_fw/CY_FW_SCORECARD.md) for measured results.

---

## Repository map

```text
src/          engines and verbs: adiabatic, certify, enc_rev, fleet, flow, dp,
              lineage, lsp, mesh, modelproof, oracle, pcc, peer, plugins,
              ranknode, referee, rev_emit/revcheck/revscale/revtrain,
              gateproof/rup, serve, sessions, shardize, therm, ...
examples/     .cy corpus: reversible demos (arx, seal, rev_if_nested, revtrain,
              enc_rev), prod_md mirror, ballistic_gas, revmind
demo/         five_strata.sh live stack, films and renderers
cy_fw/        fail-closed Linux kernel driver/bus slice lift, proof, and fuzz
              pipeline; see cy_fw/README.md and run `make cy-fw-verify`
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
