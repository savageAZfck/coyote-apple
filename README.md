# coyote-apple

**One `.cy` language, six execution strata, and a verification stack that proves what ran.**

`coyote-apple` is the Apple-silicon engine and toolchain distribution for
[Coyote](https://github.com/savageAZfck/coyote). Write one typed `.cy` program
and choose where it executes: the Metal GPU, a bare Apple Neural Engine,
leveled CKKS ciphertext, reversible structural netlists, fault-tolerant
quantum circuits, or the host CPU parity oracle. The same artifact can cross a
treaty'd mesh, an attested remote node, or a multi-rank ANE pipeline with
signed results and one hash-chained witness log.

`coyote-apple` emits and runs its own HWX/MIL artifacts. ANE execution uses
the public IOKit/IOSurface DirectPath client in
`mil_infer/src/ane_direct.rs`. Resident shard execution and token decode use
`mil_infer::ane_pipeline` and `mil_infer::ane_decode`. The build and runtime
require zero LLVM, clang, Xcode, MLX, or CoreML, and zero MPS or Accelerate.
Workloads run on the GPU and ANE; the CPU VM is strictly a parity oracle, not
a competing compute backend.

The public Coyote language stays MIT and clean-room; this distribution is
source-available under [LICENSE](LICENSE).

---

## Six execution strata from one `.cy` source

| Stratum | Runs on | What it gives you |
|---|---|---|
| `gpu fn` | Metal GPU | Direct MSL emitter and Metal runtime; native kernels and resident parameter buffers |
| `fn` | Bare Apple Neural Engine (HWX Mach-O) | Direct binary emission; resident-pipeline shards; one dispatch per token |
| `host fn` / `reflex` | Host CPU parity oracle | Bytecode VM with deterministic replay, witness chain, and snapshot/resume |
| `enc fn` | Leveled ring-LWE CKKS ciphertext | Slot arithmetic, ciphertext × ciphertext multiply with relinearization, rotations, rescaling; `enc_rev` garbled reversible circuits |
| `rev fn` / `rev host fn` | Reversible structural netlists and Verilog | Compiler-derived `uncall` inverses, `revcheck --tol 0`, guarded conditional lowering |
| `quantum` | Fault-tolerant quantum circuits | Linear `Qubit` / `QReg<N>` types, streaming OpenQASM 3.1 and QIR, packed-limb basis executor, full-width ECC curves |

### 1. Metal GPU (`gpu fn`)

The direct MSL emitter is 4,678 lines (`src/gpu_emit.rs`), with a 1,015-line
Metal runtime (`src/gpu_rt.rs`). It emits Metal Shading Language kernels and
runs them through public Metal APIs, with resident weights, fused elementwise
operations, and on-device `grad` / `adam` update kernels.

Measured on a fanless 16 GB M4 MacBook Air for a 512×512×512 matrix multiply:
30.98 ms emit and 0.422 ms device run (0.318 ms min, checksum 33524772.327).

### 2. Bare Apple Neural Engine (`fn`)

The ANE path emits HWX Mach-O directly in 13.02 ms, with no intermediate model
compiler. `fn` programs lower to resident-pipeline shards with one
`execute_sync` per token. ANE execution uses the public IOKit/IOSurface
DirectPath client in `mil_infer/src/ane_direct.rs`; resident shard execution
and token decode use `mil_infer::ane_pipeline` and `mil_infer::ane_decode`.
The build and runtime require zero LLVM, clang, Xcode, MLX, or CoreML, and
zero MPS or Accelerate.

### 3. Host CPU parity oracle (`host fn` / `reflex`)

The host VM is a 4,419-line bytecode VM with ~50 opcodes and deterministic
replay, a witness chain, and snapshot/resume. It is the reference oracle for
parity checks. Workloads run on the GPU and ANE; the CPU VM does not compete
with them as a compute backend.

### 4. Encrypted execution (`enc fn`)

The leveled ring-LWE CKKS engine provides slot arithmetic, ciphertext ×
ciphertext multiplication with relinearization, rotations, and rescaling
without plaintext. It is leveled only: there is no bootstrapping. `enc_rev`
garbles reversible circuits and evaluates both forward and inverse in
ciphertext space.

### 5. Reversible structural netlists and Verilog (`rev fn` / `rev host fn`)

The 5,587-line reversible gate compiler derives `uncall` inverses from the
source, lowers programs to zero-garbage NOT/CNOT/Toffoli netlists, and can
emit structural Verilog. `revcheck --tol 0` checks every reverse pair
(`max_diff: 0.000000`). Guarded conditionals lower through
`lower_rev_if_guarded`; controlled replay has a fallback limit of 300,000
gates.

### 6. Fault-tolerant quantum circuits (`quantum`)

Quantum programs use linear `Qubit` and `QReg<N>` types and lower to
`Checked.quantum` operations: `Alloc`, `X`, `H`, `Z`, `S`/`Sdg`, `T`/`Tdg`,
`Cx`, `Measure`, and inverse `Uncompute`. The compiler streams OpenQASM 3.1
(checked with `oq3_parser`) and QIR (pure-Rust call-graph checking of
`required_num_results`).

The isolated packed-limb basis executor is `src/quantum/executor.rs` and has
zero bigint or curves imports. Full-width curves cover P-192, P-224, P-256,
secp256k1, P-384, and P-521. P-521 two-product Montgomery `mod_mul` lowers to
20,718,721 gates; P-521 coherent affine `point_add` lowers to 552,285,671
gates; `scalar_mul_wires_scalar_bits` is tested at `k = 3`.

The compiler emits circuits, costs, and proof receipts. Real polynomial-time
Shor execution needs fault-tolerant quantum hardware; a classical VM cannot
provide that speedup.

**Sites** add location to the stratum: `mesh fn` runs on a treaty'd peer,
`pcc fn` on an attested remote node, `pcc enc fn` on ciphertext at that node,
and `ranknode` / `serve` / `fleet` run multi-rank ANE serving with KV lanes,
failover, and a witness journal. `demo/five_strata.sh` remains the live federation demo for mesh,
PCC, and multi-node sites.

---

## Stack constraints

- **Pure Rust across `coyote`, `coyote-apple`, and `cy_fw/tools`** with **0 `.py`
  files** across all three directories.
- **One standalone C file:** `tools/verify_proof.c` is a libc-only C11 proof
  receipt reader with no heap allocation, no pointer tricks, and a de Bruijn
  criterion check. It also checks the proof field schema, recomputes
  `netlist_sha256` over the gate list, and links every gate to the embedded
  CNF.
- **Native emitters; no external compiler/ML stack.** The build uses zero
  LLVM, clang, Xcode, MLX, CoreML, MPS, or Accelerate. ANE execution uses the
  public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs`;
  resident shard execution and token decode use `mil_infer::ane_pipeline` and
  `mil_infer::ane_decode`.
- **Licensing:** public `coyote` is MIT. `coyote-apple` is source-available
  under the proprietary [LICENSE](LICENSE); commercial use requires the Owner's
  written consent.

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
  referee bisection over hash-chained witness logs. See
  [MODEL_PROOF.md](MODEL_PROOF.md), [NONINTERFERENCE.md](NONINTERFERENCE.md),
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

### Unit test results

| Suite | Passed | Failed |
|---|---:|---:|
| `gateproof` | 5 | 0 |
| `rup` | 4 | 0 |
| `rev_emit` | 14 | 0 |
| `enc_ckks_fixes` | 16 | 0 |

---

## Showcase projects

Twenty standalone repositories built with `coyote-apple`: nineteen applied projects and the Fisher experiment. Each project has its own repo, its own fail-closed proof harness, and the same Coyote Apple license. `coyote-apple` does not vendor them.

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
| [rev-genesis](https://github.com/savageAZfck/rev-genesis) | Reversible cellular-protocol testbed and real-data Horvath epigenetic clock: 353 CpGs on public methylation data, exact-reversible clock and trajectory kernels, bare ANE/HWX parity |
| [revmachine](https://github.com/savageAZfck/revmachine) | Reversible computer stack: 16-register ISA and assembler; 7 programs (3,450 instructions, 2,363,534 gates) boot from zero and `uncall` back to the exact power-on state (`fib` `F_60 = 1548008755920`); `op_mix` (8,473 gates) and `op_new` (7,013 gates) proved for all `2^192` inputs; 0 garbage bits; adiabatic model 70.66x at 1 us on `machine_arx` |
| [revformer](https://github.com/savageAZfck/revformer) | Exact-integer reversible transformer-style model (24,666 parameters, held-out CE 2.879 vs unigram 3.455): backward pass saves **0 B of activations** vs 17,451,072 B baseline; emitted block 278,514 gates with 0 garbage; un-generating the last token recovers token 1/1; coupling core (3,981 gates) proved for all `2^128` inputs |
| [sealed-inference](https://github.com/savageAZfck/sealed-inference) | Proof-carrying two-party private inference: 24 private bits, 8 threshold hidden units, decision threshold 32; real Yao garbled circuit over loopback TCP with Ristretto255 OT and Ed25519-signed certificates; 132,164-gate kernel proved for all `2^2624` inputs; 1,506,544 wrong-key probes with 0 collisions; 3-session batch verifies |
| [reverse-earth](https://github.com/savageAZfck/reverse-earth) | Exact-reversible 10x10 rotating shallow-water kernel on ERA5 sea-level-pressure data (600 fields): 10,000 forward + 10,000 inverse steps bit-exact (`xor_diff = 0`), exact integer adjoint residual 0, 2,093,600 gates with 0 garbage; core proved for all `2^512` inputs; bench 206M cell-steps/s |
| [revhypervisor](https://github.com/savageAZfck/revhypervisor) | Reversible four-tenant VM monitor: 512 tick kernels, 52 fields, 4 scripted cross-tenant fault scenarios; `uncall` rewinds restore the exact pre-fault state hash; loopback guest RPC and 24-case fuzz with 0 failures; `op_core` and `op_handoff` proved for all `2^192` inputs; 17/17 certificate claims held |
| [revexchange](https://github.com/savageAZfck/revexchange) | Reversible clearing house on 5 real SPY daily sessions: 10,000 order events, 4,480 trades, byte-exact full-day rewind, reverse stress test over 3 scenarios, 3 attacks detected and recovered exact; 49 kernels (870,072 gates) and 2 cores proved for all inputs, C11 PASS, 0 garbage bits; 200-case fuzz 0 mismatches |
| [coyote-vla](https://github.com/savageAZfck/coyote-vla) | Bare-metal Apple Neural Engine vision-language-action and reversible swarm control: 96-in / 64-out `.cy` policy, 16 squads of 16 drones = 256 drones default and 16–65,520 drones supported, 1,024 live ticks at zero heap allocations, authenticated jamming mesh, geofence, bit-exact rollback, COYOTE-HW1 hardware link over UDP/serial, PX4 SITL smoke test |
| [csp](https://github.com/savageAZfck/csp) | Coyote Swarm Protocol: mesh OS plus SYNAPSE swarm core for disconnected drone, underwater-vehicle, and field-robot fleets; AES-256-GCM frames, per-node Ed25519 signed consensus, offline hash-chained ledger, reversible `.cy` potential-field step with instant `uncall` rollback, ANE/Metal parity over loopback UDP |
| [coyote-nomad](https://github.com/savageAZfck/coyote-nomad) | Decentralized jam-resistant mesh OS for disconnected fleets: standalone `nomad node` daemon, fail-closed identity provisioning, encrypted frames, signed consensus, persistent relay/replay state, reversible `.cy` kernels, offline proof certificates |
| [fisher-bijection-vs-degeneracy](https://github.com/savageAZfck/fisher-bijection-vs-degeneracy) | Fail-closed Fisher experiment with exact 120-bit dyadic interval arithmetic and proved reversible Arm A kernels: matched-depth and matched-gate controls do not clear `T1/T3 > 100` and show no positive `sqrt(L)` scaling |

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
CNF, derives direct equality clauses, and uses proven cut points as a frontier
for later local cones. Only unconditional equalities become a frontier;
guarded equalities stay conditional on their guard path.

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

Proof artifacts embed the CNF and gate list. Re-check one with the independent
C11 checker (`tools/verify_proof.c`, libc only, no heap allocation, no pointer
tricks, de Bruijn criterion, no shared code with `src/rup.rs`) or export
DIMACS/DRAT with `--cnf` / `--drat`. The checker rejects unknown or duplicate
JSON fields, requires the field counts to match the embedded data, recomputes
`netlist_sha256` over the gate list, and links every gate to the embedded CNF:
it replays each gate with the same symbolic Tseitin encoding as the miter and
requires every derived transition clause to appear verbatim in the CNF. Build
the checker with `cc -O2 -std=c11 tools/verify_proof.c -o /tmp/verify-proof`,
then run `/tmp/verify-proof proof.json`. Format:
[PROOF_FORMAT.md](PROOF_FORMAT.md). Limits and guarantees:
[PROOF.md § Theoretical boundaries](PROOF.md#theoretical-boundaries-and-honest-guarantees).

---

## Kernel driver pipeline (`cy_fw`)

The `cy_fw/` tree is the folded-in fail-closed pipeline for unmodified Linux
kernel driver and bus/firmware source: selection, freeze, header synthesis,
verbatim slicing, reversible `.cy` lifting through `coyote-apple port`, bounded
RUP proof checking, and sanitizer/fault fuzzing. Its tools are pure Rust except
the standalone C11 proof checker; no Python is used.

- **Proofs:** `cy_fw/manifests/proof_summary.json` reports `status: complete`,
  **424 emitted**, **424 verified**, **0 over budget**, and max wall
  **102.414 s** against a **180 s** budget. The C11
  `cy_fw/build/verify_proof` reports **424 PASS, 0 FAIL**.
- **v5 fuzz:** schema `cyfw.fuzz/5`, **40 cases**, **100,000 inputs per slice**:
  **1,911 compilable slices** (**1,658 pass**, **241 fail-reproduced**,
  **12 timeout**), **165,800,287 sequence executions**, **1,440 crash buckets**,
  and **1,440 witnesses**. All five fault classes are covered.
- **Ground truth remains locked:** its artifacts stay under `cy_fw/` and
  `cy_fw/ground_truth/` stays mode `d--------- 0` until scoring unlocks it.

```bash
make cy-fw-build     # rustc + cc tools into cy_fw/build
make cy-fw-verify    # offline audit: seals, proofs, reproducers, $0.00 API
make cy-fw-score     # verify seal -> unlock ground_truth -> score
```

See [cy_fw/README.md](cy_fw/README.md) for the full command list and
[CY_FW_SCORECARD.md](cy_fw/CY_FW_SCORECARD.md) for measured results.

---

## Quick start

This profile builds against a sibling `coyote` checkout on branch `rev-core`
with the reversible and quantum grammar and checker:

```bash
git clone https://github.com/savageAZfck/coyote-rev.git ../coyote
git -C ../coyote checkout rev-core
cargo build --release --offline
cargo test --release --offline
./tests/gateproof.sh
```

The pinned `mil_spec` crates are vendored under `vendor/mil_spec` and patched
in `Cargo.toml`. On macOS the real ANE and Metal modules build unchanged; on
other targets platform stubs compile, so Linux cross-builds work. The Metal GPU
stratum is macOS-only.

### Linux cross-build from macOS

`tools/linux_cross.sh` builds static musl binaries for
`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` from macOS. All
inputs are pinned by SHA-256: rust-std 1.88.0 and the Alpine 3.20 musl 1.2.5-r4
packages. It uses Apple clang in ELF mode and the toolchain's `rust-lld`.

```bash
make linux-check     # cargo check both musl targets
make linux-build     # release binaries + standalone verify_proof
make linux-verify    # run the Linux binaries and compare receipts with macOS
make linux-package   # stage tarballs under dist/linux + SHA256SUMS
```

`tools/linux_verify.sh` runs `revcheck --tol 0`, `rev_emit`, `prove`, and
`verify_proof` for `seal`, `arx`, and `rev_if_nested` on each Linux target. It
requires the netlist and proof SHA-256 to match the macOS host byte-for-byte,
and rejects a one-byte tampered proof. It needs a Linux user-mode runner
(`qemu-x86_64-static` / `qemu-aarch64-static`, or `LINUX_RUNNER`) and fails
closed when none exists. `tools/linux_vm_boot.swift` is a headless arm64 Linux
VM runner on Apple's Virtualization framework for the same checks; it is a
host-only helper and is not shipped. `tools/elf_ar.rs` is the deterministic ar
writer used by the cross-build (no BSD `ar`).

### Homebrew on Apple Silicon (arm64 macOS)

`Formula/coyote-apple.rb` installs the prebuilt arm64 tarball from the
`savageAZfck/coyote-apple` tap. It installs `coyote-apple`, `verify_proof`,
`LICENSE`, `README.md`, and `SHA256SUMS`. The binaries are ad-hoc signed
because this distribution has no Apple Developer ID. The prebuilt install and
tests need no Python, LLVM, Clang, or Xcode and make no phone-home connection.
The formula's test verifies both strict code signatures, fail-closed
capability denial (`--deny cap` and `--deny=cap`), `revcheck --tol 0` with
`max_diff: 0.000000`, and every `SHA256SUMS` entry bit-for-bit.

```bash
brew tap savageAZfck/coyote-apple
brew trust savageAZfck/coyote-apple
brew install --formula savageAZfck/coyote-apple/coyote-apple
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
coyote-apple quantum dag --curve P-256 --profile minimize-t --window 4 --json
coyote-apple quantum executor-check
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
inputs. Quantum programs use linear `Qubit` and `QReg<N>` types and lower to
`Checked.quantum` operations.

Constitutions are compile-time: `sealed` weights are physically unnameable in
host code; `cap` permissions are checked across the call graph; `det`/`stoch`
separates deterministic replay from sampling; `revck` rejects irreversible
statements in `rev` bodies before they compile. Grammar:
[LANGUAGE.md](LANGUAGE.md). Reversible stratum: [REV_SPEC.md](REV_SPEC.md),
status in [REVERSIBLE.md](REVERSIBLE.md), proofs in [PROOF.md](PROOF.md).
Quantum ECC dossier: [docs/QUANTUM_ECC.md](docs/QUANTUM_ECC.md).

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
                                          resident ANE shard directory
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

**Quantum circuits**

```text
coyote-apple quantum curves               list the six full-width curves
coyote-apple quantum check-curves         full-width host basis checks
coyote-apple quantum dag --curve P-256 [--profile minimize-width|minimize-t|minimize-depth]
                         [--window 4] [--json]
coyote-apple quantum emit --curve P-256 [--profile ...] [--window 4] --out DIR
                          streaming OpenQASM 3.1 + QIR emission
coyote-apple quantum cost --curve P-256 [--arch planar|active-volume] [--p-phys 1e-3]
                          [--cycle-us 1] [--distance D] [--max-logical N] [--max-physical N]
coyote-apple quantum prove --curve P-256[,P-384] [--profile ...] [--window 4] --out DIR
coyote-apple quantum executor-check       packed-limb basis executor checks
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
nodes, one organism, the substrate × site federation strata, and one witness
chain live.

---

## Repository map

```text
src/          engines and verbs: adiabatic, certify, enc_rev, fleet, flow, dp,
              lineage, lsp, mesh, modelproof, oracle, pcc, peer, plugins,
              ranknode, referee, rev_emit/revcheck/revscale/revtrain,
              gateproof/rup, serve, sessions, shardize, therm, quantum, ...
examples/     .cy corpus: reversible demos (arx, seal, rev_if_nested, revtrain,
              enc_rev), prod_md mirror, ballistic_gas, revmind
demo/         five_strata.sh live stack, films and renderers
cy_fw/        fail-closed Linux kernel driver/bus slice lift, proof, and fuzz
              pipeline; see cy_fw/README.md and run `make cy-fw-verify`
lib/std/      standard library ports
docs/         QUANTUM_ECC.md, MEGAPLAN-14B-SPLIT.md, MEGAPLAN_14B.md,
              MEGAPLAN_TRIBRAIN.md, HANDOFF-14B.md, SPEC14B.md
tests/        gateproof.sh and integration suites
tools/        verify_proof.c standalone C11 proof receipt checker, elf_ar.rs
              deterministic ar writer, linux_cross.sh / linux_verify.sh /
              linux_vm_boot.swift Linux cross-build and verification
vendor/       pinned mil_spec crates with platform stubs for non-macOS builds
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

### Language statistics (`.gitattributes`)

`cy_fw/**/*.c` and `cy_fw/**/*.h` are marked `linguist-vendored`; remaining
`*.c` and `*.h` files are marked `linguist-detectable=false`. The sealed
kernel corpus and standalone C11 checker stay in the repository, but GitHub
language statistics reflect the `.cy` and Rust implementation rather than the
vendored C corpus.

## Documentation

- [APPLE.md](APPLE.md) — full verb reference and distribution architecture
- [PROOF.md](PROOF.md) — all-input gate proof, cut-point composition, trusted base
- [REVERSIBLE.md](REVERSIBLE.md) — reversible stratum status, measured netlists
- [REV_SPEC.md](REV_SPEC.md) — reversible language specification
- [LANGUAGE.md](LANGUAGE.md) — language grammar and core semantics
- [ADIABATIC.md](ADIABATIC.md) — power-clock energy-recovery model
- [docs/QUANTUM_ECC.md](docs/QUANTUM_ECC.md) — quantum ECC / Shor circuit dossier
- [BRAIN.md](BRAIN.md), [REVMIND.md](REVMIND.md), [BALLISTIC.md](BALLISTIC.md) —
  model and organism experiments
- [cy_fw/README.md](cy_fw/README.md), [CY_FW_SCORECARD.md](cy_fw/CY_FW_SCORECARD.md) —
  kernel driver pipeline and measured results

## License

Source-available, proprietary — see [LICENSE](LICENSE). Personal, educational,
research, audit, and security-review use is granted to everyone; commercial
use requires the Owner's written consent. The public `coyote` language remains
MIT.
