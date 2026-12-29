# RevMachine security model

## Scope

RevMachine is an assembler, generator, reference interpreter, and proof harness
for a software reversible machine built on `coyote-apple`. Security here means:
**every instruction accepted into a generated kernel is a bijection on the
full 80-word state**, the compiler-derived inverse restores the state, and the
emitted netlist and thermodynamic budgets check out. It is not a hardware
security boundary and makes no cryptographic or OS-isolation claim.

## Guarantees and how they are enforced

| Guarantee | Enforcement |
| --- | --- |
| Every assembled instruction is bijective | Per-op operand rules in `tools/revmachine.rs`; `revcheck` executes `inv∘f = id`; `rev_emit` simulates forward and reverses the full gate list |
| Reserved scratch cannot be corrupted | `r15` is rejected in every user instruction and in `out`; only the `data` expansion touches it and restores it |
| Non-bijective source fails closed | 11 assembler/CLI negatives in `tests/prove_machine.sh`, including `add r1, r1`, `xor r3, r3`, `cswap` with shared control, reserved `r15`, shift count 64, duplicate labels, wrong macro arity, unknown op |
| Machine pair matches source for all inputs | All-input `prove` on `core.cy::op_mix` and `isa_core.cy::op_new` (2^192 inputs), independent C11 checker PASS, full-wire reversal theorem |
| Netlists cannot drift silently | `rev_emit` emits zero-garbage netlists (`garbage_bits_max = 0`, `landauer_floor_joules = 0.0`); large netlists are gzipped and pinned by raw and gzip SHA-256; `arx` is re-emitted and compared; `xlate` rejects tampered netlist digests and tampered gate lists |
| Certificates re-derive | `core.cy` and `isa_core.cy` certify `CERTIFIED` (17/17 claims held) and `certify --check` re-derives the verdict |
| Encrypted reversible evaluation | `enc_rev` on both cores: `faithful=true`, `inverse_labels=true`, wrong-key probe count equals table entries, 0 collisions |
| Proof receipts are intact | Proof JSON is re-checked by the pinned standalone C11 checker; truncated proof JSON is rejected |
| Deterministic regeneration | Sources, netlists (`core` and `arx`), `enc_rev` JSON, adiabatic JSON, and the fuzz report are checked for byte-identical regeneration; proof metadata + C11 re-check handles solver variable numbering |

## Negatives tested

- Non-bijective register operations and self-swaps.
- Shared control/target in `cswap` and destination equal to source in shifts.
- Reserved `r15` as an operand or output.
- Out-of-range shift/rotate counts.
- Duplicate labels and labels inside repeat blocks/macros.
- Wrong macro arity and unterminated macro/repeat.
- Unknown op/directive and unknown CLI command; missing arguments.
- Truncated proof JSON rejected by the C11 checker.
- Tampered netlist digest and tampered gate list rejected by `xlate`.

## Out of scope / residual risks

- **Test-key encrypted mode.** `enc_rev` uses the toolchain's documented
  deterministic test key and single-evaluation garbling. It does not implement
  a real oblivious-transfer transport or fresh-label deployment; treat those
  numbers as proof of the mechanism, not a production privacy protocol.
- **Assembler and harness trust base.** `tools/revmachine.rs` and
  `tests/prove_machine.sh` are ordinary Rust/bash code, not formally verified.
  A bug in the parser could affect generated sources, though the subsequent
  `check`, `rev_emit`, `revcheck`, and C11 checks are independent gates.
- **Generated program proof coverage.** The all-input SAT proofs cover the two
  cores only. The seven generated programs rely on `revcheck`, gate roundtrip,
  zero-garbage `therm`, and VM↔Rust parity, not an all-input SAT proof.
- **No signatures.** `artifacts/SHA256SUMS` provides an integrity manifest for
  the run; it is not a digital signature. Signing is out of scope.
- **Not a sandbox or OS.** The machine model has no privilege levels,
  interrupts, memory protection, or concurrency.
