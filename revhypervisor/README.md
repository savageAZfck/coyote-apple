# Rev-Hypervisor

A reversible virtual-machine monitor in `coyote-apple`. Four guest tenants
(A, B, C, D) share one 52-field machine state. A scripted cross-tenant fault
corrupts an isolation guard and a protected cell. The monitor finds the first
bad tick, then `uncall` runs the compiler-derived inverse of every executed
tick and restores the **entire** machine state — all four guests, memory and
guards — to the exact state before the first fault. No state snapshots exist.
Only a 5-word context tape row per tick and hashes are kept.

Pure Rust + `.cy` + bash. No Python. Toolchain: `coyote-apple`
(`COYOTE=$HOME/coyote-apple/target/release/coyote-apple`).

## What is built

- **Reversible machine model** (`src/hv_ticks.cy`, generated): `struct Host`
  with 52 `i64` fields — each guest has 4 registers (`*0..*3`), 8 memory
  cells (`*m0..*m7`) and 1 isolation guard (`g*`). Each of the 512 ticks is a
  `rev host fn tick_NNN(st: Host) -> Host` covering xor/add/sub on registers,
  immediates and memory. Five extra `rev host fn fault_*` kernels model
  cross-tenant writes. Every kernel is a bijection.
- **Four fault scenarios** (generated per-scenario programs
  `src/scenario_<name>_{run,prefix,rewind}.cy`):
  `mem_flip` (guest B flips A's `am7` and guard `ga` at tick 137),
  `reg_tamper` (guest C adds 17 to B's `b1` and xors guard `gb` at tick 224),
  `guard_flip` (guest D flips C's `cm7` and guard `gc` at tick 331), and
  `double_fault` (guest A faults B at tick 97, guest B faults C at tick 401;
  the monitor must catch the first, tick 97). `run` does 512 forward ticks
  and 512 `uncall` ticks back to the initial state; `prefix` runs to the tick
  before the first fault; `rewind` runs all 512 ticks then `uncall` back to
  the first fault tick.
- **Proved cores** (`src/hv_core.cy`): `op_core` and `op_handoff` are
  machine-word coupling steps proved for all `2^192` inputs; `enc_guest` is
  an encrypted guest cell checked in ciphertext space by `enc_rev`.
- **Monitor boundary** (`src/hv_guard.cy`): the secret tenant key stays
  internal; the one audited release is `tenant_ok`. The RPC session type
  `src/guest_rpc.mps` has roles `Host, GuestA, GuestB, GuestC, GuestD` and a
  12-message trace produced by a live loopback TCP exchange.
- **Generator** (`tools/gen_hypervisor.rs`): deterministic emitter for the
  tick kernels, scenario programs, base tape and per-scenario tapes; writes
  `artifacts/tape.{json,tsv}` and `artifacts/scenarios/`.
- **Host oracle + receipts** (`tools/hv_shell.rs`, std-only Rust): `run`
  executes each scenario's `.cy` programs through `coyote`, re-simulates the
  tape in Rust as an independent oracle, checks 16 invariants per scenario,
  and writes `artifacts/receipts.json` and `artifacts/timings.json`;
  `status` and `verify` re-check receipts; `rpc` runs the four-guest loopback
  exchange; `fuzz` runs the deterministic model fuzzer; `bench` measures
  oracle throughput.
- **C11 proof checker** (`tools/verify_proof_c11`, source
  `tools/verify_proof.c`): re-checks proof JSON offline without the solver.

## Measured receipts (from `make prove`, exit 0)

| Item | Value |
|---|---|
| Tenant guests | 4 (A, B, C, D) |
| Scheduled ticks | 512 (ticks 0..511) |
| State fields / bits / bytes | 52 `i64` / 3,328 bits / 416 B |
| Context tape | 5 `i64` words per tick = 20,480 B per scenario |
| Full per-tick state snapshots would be | 512 × 416 B = 212,992 B (10.40× the tape) |
| Scenario checks | 4 scenarios × 16 = 64/64 pass |
| Initial / roundtrip state sha256 | `963b81440b1a10d3718a4f149836cf507365c2239b5468eb3832d087576b69bd` |

| Scenario | Fault tick(s) | First violation | Rewind `uncall` ticks | Pre-fault sha256 | Post guards `[ga,gb,gc,gd]` |
|---|---:|---:|---:|---|---|
| `mem_flip` | 137 | 137 | 375 | `4e6efe23f951fffa769dfbcbf2ef32b83364b7c214c36288e3c541593234a22b` | `[1515870811, 1515870810, 1515870810, 1515870810]` |
| `reg_tamper` | 224 | 224 | 288 | `9f4d49f8dea532e6e6207a357667096179d841f94a1e8c7110a6abeebed64d13` | `[1515870810, 1515870795, 1515870810, 1515870810]` |
| `guard_flip` | 331 | 331 | 181 | `47c14d43fa7d6821d425b2adbc778ec4331b3795bec57e7ee79399f5fed8d801` | `[1515870810, 1515870810, 1515870815, 1515870810]` |
| `double_fault` | 97, 401 | 97 | 415 | `afa46bf9f7d6992e3e50b126823a405852d631c252367689df616c3b905ef150` | `[1515870810, 1515870809, 1515870813, 1515870810]` |

In every scenario the rewind state equals the independent forward `prefix`
state (`rewind_state_equals_pre_fault_prefix`), all guards return to
`1515870810`, `rewind_pre_fault` hash equals `pre_fault` hash,
`after_roundtrip` equals `initial`, and `rewind_all` equals `after_all`.
A second `hv_shell run` produces a byte-identical `receipts.json`.

Proof and verification results:

- **check** — all 15 `.cy` sources check clean (core, guard, ticks, 12
  scenario programs).
- **revcheck** — `hv_core.cy` 3 pairs, `hv_ticks.cy` 517 pairs, every pair
  `max|Δ| 0.000000`, exit 0.
- **rev_emit** — `hv_core.cy`: 3 netlists, **8,771 gates** (largest 3,496);
  `hv_ticks.cy`: 517 netlists, **2,072,501 gates** (largest 5,431), full
  netlist 400,488,684 B, sha256 `64079cfab8a6dfae34b5f419ea7ec62094bc2880f947a0ebeb9d6ce63a93a7c4`.
  Because the full tick netlist is 400 MB it is streamed to `build/`,
  summarised in `artifacts/netlists/hv_ticks.summary.json`, and removed; the
  summary and digest are pinned. All 520 functions (3 + 517) have
  `garbage_bits_max = 0` and `landauer_floor_joules = 0.0`.
- **therm** — `hv_core.cy`: 8,771 gates, garbage 0 bits, Landauer 0.000e0 J;
  `hv_ticks.cy`: 2,072,501 gates, garbage 0 bits, Landauer 0.000e0 J. Both
  pass the declared `@budget` bounds.
- **prove + C11** — `op_core` proved for **all 2^192 inputs**: 3,496 gates,
  1,152 wires, miter 5,462 vars / 19,143 clauses, 6,568 RUP lemmas
  (414,245 propagations); `op_handoff` proved for **all 2^192 inputs**:
  3,492 gates, 1,152 wires, miter 5,422 vars / 18,999 clauses, 6,301 RUP
  lemmas (400,478 propagations). Both theorems `equiv_forward` and
  `reversing_restores_every_wire` pass; `--check` re-checks without the
  solver; the C11 checker prints `PASS verify_proof: op_core` (6,568 lemmas,
  7,455 propagations) and `PASS verify_proof: op_handoff` (6,301 lemmas,
  7,188 propagations). A truncated proof is rejected (`FAIL verify_proof`,
  exit 1).
- **xlate** — 3 functions × 56 cases / 112 leaves each, all `held: true`,
  `digest_ok: true`: `op_core` 3,496 gates / 1,152 wires, `op_handoff`
  3,492 gates / 1,152 wires, `enc_guest` 1,783 gates / 704 wires; netlist
  sha256 `f6d55e7d…`, `988ed274…`, `9cf12855…`. Supply-chain mode with the
  emitted netlist JSON is also `held: true`, `digest_ok: true`. A one-gate
  tampered netlist copy is rejected with `digest_ok: false`, `held: false`,
  exit 1.
- **enc_rev** — `enc_guest`: 1,783 gates, 18,824 table entries, 704 wires,
  128-bit labels; `faithful: true`, `inverse_labels: true`, 18,824 wrong-key
  probes, **0 collisions**. Netlist sha256 `9cf128552a9e8055…`; key
  commitment `aa9f97c7bb72de0b0e1c0c0dd924f17ff98d88b82b5561a6aeab10b845087317`.
- **revtrain** — `op_core` 32 steps: chain 32, tape 32 ctx, recovered
  bit-exact, 8,771 gates, garbage 0 bits. `tick_005` 256 steps: chain 256,
  tape 0 ctx, recovered bit-exact, 2,072,501 gates, garbage 0 bits.
- **adiabatic** — software power-clock model over the emitted netlists.
  `op_core` recovery at 1 µs = **4.96×** (4.95× at 100 ns, 4.80× at 10 ns,
  3.67× at 1 ns); `op_handoff` 4.96× / 4.94× / 4.79× / 3.67×; `enc_guest`
  4.71× / 4.70× / 4.57× / 3.58×. Tick and fault kernels report 1.60×–3.54×
  across the four modelled periods (`tick_000`: 2.76× at 1 µs). This is a
  gate-transition model, not a silicon measurement.
- **rpc** — live loopback TCP RPC on `127.0.0.1` (ephemeral port), 4 guest
  threads, 12 session messages, host state sha256 `963b8144…`, nonce
  `rh2-f8643d8f321f9d85`, 524 guest bytes. Trace sha256
  `399720bf8687e74534615b727adca44075fef2de2b47288842e1827ac92754cd`;
  `src/` and `artifacts/` traces are identical.
- **sessions** — `GuestRpc` is well-formed and projectable; the 12-message
  trace is consumed 12/12 by Host and 3/3 by each of the four guests. A
  truncated 11-message trace is rejected (exit 1).
- **flow** — no secret crosses the observable boundary; the audited release
  is `tenant_ok`; exit 0.
- **certify** — `hv_core.cy`: **17/17 claims held**, `CERTIFIED`, printed
  certificate id `1b684cf8289886be`; `--check` re-derives `CERTIFIED`.
  `hv_guard.cy`: 17/17 claims held, `CERTIFIED`, id `6b4d3fd0adbc1fb4`.
- **hypervisor shell** — `hv_shell run` reports 4 scenarios, 64/64 checks.
  Timings for the four scenarios (three CLI runs each, 4,096 tick calls
  total) are about **1.99 s** including process startup (about **0.49 ms**
  per tick call including startup; see `artifacts/timings.json`).
- **fuzz** — 24 deterministic cases seeded `1592594996`, 64-tick tapes per
  case: monitor 24/24, roundtrip 24/24, rewind 24/24, tamper 24/24;
  **0 failures**; digest sha256
  `f264f79597000ffd8dc6f0244fd9422d6e72b138b2414b8b387efd6d39fd3441`;
  two runs give identical `fuzz.json`.
- **bench** — 200 forward+rewind passes of the 512-tick tape (204,800 tick
  calls) measured **426,666,666.7 ticks/s** (2.344 ns/tick) in the recorded
  prove run. Repeat runs on the same build ranged from 258,178,380.1 to
  426,666,666.7 ticks/s (3.87 to 2.34 ns/tick), so the rate depends on machine
  load. This is Rust oracle simulation throughput; `bench.json` is excluded
  from SHA pins.
- **negative tamper** — changing tick 12 from `a2 += 4` to `a2 += 5` in a
  copy of `hv_ticks.cy` makes the rewind land on a different pre-fault hash
  (`20b80e6f…` instead of `787edee3…` for the raw state line). Changing one
  opcode in a copied tape makes `hv_shell verify` fail closed (`receipts
  missing`). Truncated proof, tampered netlist and truncated RPC trace are
  all rejected.
- **artifacts** — 92 deterministic files under `artifacts/` are pinned in
  `artifacts/SHA256SUMS` and re-checked with `shasum -a 256 -c`.
  `timings.json`, `bench.json`, `logs/bench.log` and `logs/sha256_check.log`
  are excluded from the pins because they record wall time or a
  load-dependent rate.

`make prove` runs the full ladder and ends with
`ALL REV-HYPERVISOR PROOFS PASSED` (about **1 m 36 s** on this host, exit 0).
`make verify` re-checks all 92 pins and replays the Rust oracle against the
recorded tapes (exit 0).

## Reproduce

```sh
make build        # rustc the generator and hv_shell
make test         # 5 generator unit tests + 5 hv_shell unit tests
make gen          # regenerate src/hv_ticks.cy + scenario programs + tapes
make prove        # full fail-closed ladder -> ALL REV-HYPERVISOR PROOFS PASSED
make verify       # SHA256SUMS check + hv_shell oracle verify against artifacts
make bench        # 200 passes -> artifacts/bench.json
make clean        # remove build/
```

Individual commands:

```sh
COYOTE=$HOME/coyote-apple/target/release/coyote-apple
$COYOTE revcheck src/hv_ticks.cy
$COYOTE rev_emit src/hv_core.cy --json > artifacts/netlists/hv_core.net.json
$COYOTE prove src/hv_core.cy --fn op_core -o artifacts/proofs/op_core.proof.json
$COYOTE prove src/hv_core.cy --fn op_handoff -o artifacts/proofs/op_handoff.proof.json
./tools/verify_proof_c11 artifacts/proofs/op_core.proof.json
$COYOTE enc_rev src/hv_core.cy --fn enc_guest --json
$COYOTE flow src/hv_guard.cy
$COYOTE certify src/hv_core.cy -o artifacts/certs/hv_core.cert.json
./build/hv_shell run --coyote "$COYOTE" --root . --out artifacts
./build/hv_shell rpc --root . --out artifacts
./build/hv_shell fuzz --out artifacts --cases 24
./build/hv_shell verify --out artifacts
$COYOTE sessions src/guest_rpc.mps --trace src/guest_rpc_trace.jsonl
```

## Honest limits

- **Software machine, not hardware virtualization.** Rev-Hypervisor is a
  four-tenant state machine on the Coyote host stratum. It is not a Type-1
  hypervisor, does not run macOS or Linux guests, and does not replace KVM,
  Xen or Apple Virtualization. It models the isolation/recovery layer with
  real reversible kernels and proofs.
- **Fixed instruction schedule.** The 512 ticks and their operands are
  compiled into the `.cy` kernels by the generator from the same tape that is
  recorded. Data-dependent control flow is not lowered; the tape is the
  context (5 `i64` words per tick), not state. The claim is "no state
  snapshots", not "no context".
- **Faults are modeled cross-tenant writes.** The four scenarios are
  scripted fault instructions (cross-tenant corruption of a protected cell or
  register plus the target tenant's guard). They are not discovered hardware
  bugs. Detection is a guard comparison, not a general security monitor.
- **Proof coverage is layered, and the layers differ.** `prove` gives
  all-input theorems for `op_core` and `op_handoff` (2^192 inputs each) and
  the C11 checker re-checks both proofs. The 512 tick kernels and 5 fault
  kernels are covered by `revcheck` on the deterministic domain, by
  `rev_emit` gate-level zero-garbage lowering, and by the `hv_shell` Rust
  oracle over the recorded tapes — not by an individual all-input SAT proof
  each. `xlate` checks 56-case differential corpora plus boundary vectors,
  not all inputs.
- **Rewind reuses the same tape.** Reversing a tick needs that tick's
  context. If the tape or a tick kernel is corrupted, rewind lands on a
  different state; the negative tests show this and the hash check fails
  closed. The pre-fault hash is checked against an independent forward
  prefix run and against the Rust oracle.
- **Encrypted guest is single-evaluation with a public test key.** `enc_rev`
  checks 128-bit labels, forward decoding, backward label recovery and
  wrong-key probes with a deterministic key for reproducibility. It is not a
  deployed two-party protocol and has no oblivious transfer.
- **RPC is loopback-only test transport.** The live RPC binds `127.0.0.1`
  with an ephemeral port and uses a fixed nonce and role hello; it has no
  authentication, encryption or network hardening. The session and flow
  checks are static/trace properties over the small model, not a proof of the
  whole machine or hardware memory isolation.
- **Energy numbers are a model.** Adiabatic recovery is priced from the
  emitted netlists under a stated clock/resonator model; it is not a
  measurement on silicon.
- **Timing and bench are host measurements.** CLI timing includes process
  startup. Bench measures the Rust oracle simulation of recorded tapes, not
  `.cy` VM execution or hardware, and varies with machine load; both are
  excluded from SHA pins.
- **The 400 MB tick netlist is not stored.** `make prove` streams it to
  `build/`, pins its sha256 and gate summary, and deletes it. The full bytes
  can be regenerated with `rev_emit`.

See `ARCHITECTURE.md`, `THREAT_MODEL.md` and `LIMITS.md` for details.

## Layout

```text
src/hv_core.cy          op_core + op_handoff (all-input proved) + enc_guest + main roundtrip
src/hv_guard.cy         noninterference boundary + @session directive
src/hv_ticks.cy         GENERATED 512 reversible tick kernels + 5 fault kernels (struct Host)
src/scenario_<name>_{run,prefix,rewind}.cy  GENERATED programs for the 4 scenarios
src/guest_rpc.mps       GuestRpc session type (Host + GuestA..GuestD)
src/guest_rpc_trace.jsonl   12-message conforming trace (regenerated by hv_shell rpc)
tools/gen_hypervisor.rs deterministic generator
tools/hv_shell.rs       host oracle, receipts, rpc, fuzz, bench, verify
tools/verify_proof_c11  pinned C11 proof checker binary
tools/verify_proof.c    C11 proof checker source
tests/prove_hypervisor.sh   fail-closed proof harness
artifacts/              tapes, scenario tapes, proofs, netlists, certs, logs, receipts, SHA256SUMS
Makefile                build / gen / test / prove / verify / bench / clean
LICENSE                 same terms as the sibling projects, renamed
```
