# Rev-Hypervisor — Threat Model

## Assets

- Each tenant's four registers and eight memory cells, with memory cell
  `m7` marked protected.
- The four isolation guards `ga`, `gb`, `gc`, `gd` (initial value
  `1515870810`). A guard change signals a cross-tenant violation.
- The exact pre-fault machine state (all 52 fields) that rewind must restore.
- The monitor verdict and the secret tenant key in `hv_guard.cy`.

## Adversary capabilities modeled

- A guest can act only under its own tenant identity for normal ticks, but
  can issue a cross-tenant fault instruction on a shared write path. The
  modeled fault changes a target tenant's protected cell or register and the
  target tenant's guard.
- A guest can attempt a second fault later in the schedule (double fault) to
  confuse the monitor. The monitor must report the **first** violation tick.
- A guest or storage attacker can corrupt a tick kernel or a tape row. The
  harness models this by tampering a copy of `hv_ticks.cy` and a copy of
  `tape.tsv`; both must fail closed or produce a different state hash.
- An attacker can tamper a proof file, a netlist artifact, or an RPC trace.
  The harness feeds truncated or edited copies to the checkers and expects
  rejection.
- RPC messages can be malformed or reordered. The session type and the
  recorded trace are checked against each other; a truncated trace fails.

## Properties checked

- **Fault detection.** The Rust oracle and the `.cy` run find the first
  violation at the expected tick in all four scenarios (137, 224, 331, 97).
  Guards are intact before the fault and corrupted after it.
- **Exact rewind.** Rewinding all ticks from the end to the first fault tick
  restores the exact pre-fault state (`rewind_pre_fault` hash equals
  `pre_fault` hash and equals an independent forward `prefix` run). All
  guards return to `1515870810`. A full 512 + 512 tick roundtrip returns to
  the initial state (`initial` = `after_roundtrip` hash).
- **No state snapshots.** Only 5 `i64` words per tick are kept as context
  (20,480 B per scenario), against 212,992 B for full per-tick state
  snapshots (10.40×).
- **Independent oracle.** The Rust oracle re-simulates the tape without
  executing the `.cy` programs; receipts must match both implementations.
- **Fail-closed tamper checks.** A tampered tick kernel gives a wrong rewind
  hash; a tampered tape makes `hv_shell verify` fail; a truncated proof is
  rejected by the C11 checker; a tampered netlist is rejected by `xlate`; a
  truncated RPC trace is rejected by `sessions`.
- **Proof and translation.** `op_core` and `op_handoff` have all-input
  proofs for `2^192` inputs re-checked by the standalone C11 checker. Three
  core functions pass 56-case differential `xlate` (source and netlist mode).
- **Zero garbage and zero Landauer floor.** All 520 emitted functions have
  `garbage_bits_max = 0` and `landauer_floor_joules = 0.0` under the declared
  `@budget`.
- **Noninterference.** In `hv_guard.cy`, no secret crosses the observable
  boundary; the only audited release is `tenant_ok`.
- **Encrypted guest.** `enc_guest` is faithful in ciphertext space and
  recovers every input label; 18,824 wrong-key probes give 0 collisions.
- **Fuzzing.** 24 deterministic cases seeded `1592594996` pass monitor,
  roundtrip, rewind and tamper checks with 0 failures.

## Trust assumptions

- The `coyote-apple` toolchain and the pinned C11 proof checker are trusted.
  Solver conflicts are untrusted; the proof is re-checked by the C11 checker
  and by `prove --check`.
- The generator is deterministic and its output hashes are pinned in the
  harness. The Rust oracle is an independent implementation of the same tape
  semantics, not a separate hardware model.
- The loopback RPC uses `127.0.0.1` and a fixed nonce; local processes are
  trusted for the test exchange. It is test transport, not a production
  protocol.
- `enc_rev` uses a deterministic public test key for reproducibility.
- Certificates are produced and re-checked by the local toolchain; they are
  evidence artifacts, not a substitute for an external audit.

## Out of scope

- Hardware memory protection, MMU/IOMMU isolation, real guest operating
  systems, and hardware fault injection.
- Timing, power and cache side channels.
- Network RPC security, authentication, encryption, denial of service, and
  multi-host deployment.
- Malicious generator, malicious Rust compiler, or compromised host OS.
- Data-dependent control flow and arbitrary instruction sets; the schedule is
  a fixed 512-tick tape with 5 modeled fault kernels.
- General discovery of unknown hardware bugs; the faults are scripted.
- Security of the cached 400 MB netlist digest beyond SHA-256 pinning, and
  of the local artifact directory beyond the harness's checksum pass.
