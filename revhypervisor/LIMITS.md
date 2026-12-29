# Rev-Hypervisor — Limits

- **Software machine, not hardware virtualization.** Four-tenant state machine
  on the Coyote host stratum. It does not run macOS or Linux guests and does
  not replace KVM, Xen or Apple Virtualization.
- **Fixed schedule.** 512 ticks, 4 tenants, 52 `i64` fields, 5 context words
  per tick. Operands are compiled into `.cy` kernels by the generator from the
  same tape that is recorded. No data-dependent control flow. The claim is
  "no state snapshots" (20,480 B tape per scenario vs 212,992 B for full
  phase snapshots), not "no context".
- **Modeled faults only.** Four scenarios and five cross-tenant fault kernels
  (single and double faults) are scripted. They are not discovered hardware
  bugs. Detection is a guard comparison, not a general security monitor.
- **Layered proof coverage.** `prove` gives all-input theorems (2^192 inputs)
  for `op_core` (3,496 gates / 1,152 wires, 6,568 RUP lemmas) and
  `op_handoff` (3,492 gates / 1,152 wires, 6,301 RUP lemmas), re-checked by
  the C11 checker. The 512 tick kernels and 5 fault kernels (2,072,501 gates
  total, largest 5,431) are covered by `revcheck` (deterministic domain),
  `rev_emit` (gate-level lowering, zero garbage), `therm`, and the `hv_shell`
  Rust oracle over the recorded tapes — not by an individual all-input SAT
  proof each. `xlate` checks 56 cases per core function, not all inputs.
  `enc_rev` uses the toolchain's deterministic test-key mode.
- **Rewind needs the tape.** Reversing a tick requires that tick's context.
  Corrupting the tape or a tick kernel makes rewind land on a different state;
  tests show this and the harness fails closed on a hash mismatch rather than
  accepting a wrong state.
- **Loopback RPC only.** The live RPC binds `127.0.0.1` on an ephemeral port,
  uses a fixed nonce and role hello, and has no authentication, encryption or
  network hardening. The 12-message trace and session check are test
  properties, not a proof of the whole machine.
- **Static flow check.** `flow` covers only the small `hv_guard.cy` boundary.
  It is not a proof of hardware memory isolation.
- **Energy is modeled.** Adiabatic recovery numbers (for example `op_core`
  4.96× at 1 µs down to 3.67× at 1 ns; tick kernels 1.60×–3.54× across the
  four periods) are gate-transition model outputs, not silicon measurements.
- **Timing is CLI wall time.** About 1.99 s for 4,096 tick calls including
  process startup (about 0.49 ms per tick call including startup). No claim is
  made about steady-state per-tick VM speed.
- **Bench measures the oracle.** The 200-pass bench (426,666,666.7 ticks/s,
  2.344 ns/tick in the recorded prove run; repeat runs ranged from
  258,178,380.1 to 426,666,666.7 ticks/s) times Rust forward+rewind simulation
  of the tape, not `.cy` VM execution or hardware. It varies with machine
  load. `bench.json` and `timings.json` are excluded from SHA-256 pins.
- **Full tick netlist is not stored.** `rev_emit` of `hv_ticks.cy` is
  400,488,684 B (sha256 `64079cfa…`). The harness streams it to `build/`,
  pins the digest and gate summary in
  `artifacts/netlists/hv_ticks.summary.json`, and deletes the file to keep the
  repo at about 8 MB. The full bytes can be regenerated.
- **Fuzz is 24 fixed cases.** Seeded `1592594996`, 64 ticks per case, with
  monitor/roundtrip/rewind/tamper checks. It is deterministic regression
  evidence, not an exhaustive fuzzing campaign.
- **Territory.** Only 4 tenants, 4 registers, 8 memory cells per tenant, and
  one protected cell (`m7`) per tenant are modeled.
