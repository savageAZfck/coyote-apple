# RevMachine limits

These are the boundaries of the current measured build. None of them is hidden
by the harness; each is stated in README.md or enforced by an assertion.

## Platform and scope

- **Software-only.** RevMachine is a model on the Coyote host stratum. It emits
  `.cy` kernels and NOT/CNOT/Toffoli netlists through `coyote-apple`. Nothing
  here has been fabricated, timed on silicon, or physical-layout checked.
- **Fixed program image.** A program is expanded at assembly time. There is no
  runtime branch, self-modifying code, interrupt, scheduler, multi-core state,
  or persistent disk. `cswap` gives data-dependent swaps inside a fixed
  instruction stream; it is not a branch. Calling this a "machine" means the
  ISA, assembler, full 80-word state, and compiler-derived inversion are real.
- **Not a general-purpose OS.** There is no loader, process table, syscall
  layer, network stack, or filesystem.
- **Machine state.** 16 i64 registers and 64 i64 memory cells = 80 fields
  (5,120 state bits). `r15` is reserved as the zero scratch for `data`;
  user instructions may use `r0..r14` and `m0..m63`.

## Proof coverage

- **All-input SAT proofs** cover `src/core.cy::op_mix` and
  `src/isa_core.cy::op_new` (192 input bits each, 8,473 and 7,013 gates).
  They prove forward equivalence to the reference lowering and full-wire
  reversal for every input. Both are independently re-checked by the pinned
  C11 checker.
- **Generated programs** are covered by `coyote-apple check`, `revcheck`
  (`inv∘f = id`, `max|Δ| 0.000000`), `rev_emit` gate roundtrip (zero garbage,
  zero Landauer floor), `therm`, VM↔Rust reference parity, and exact
  boot/un-boot state checks. They are **not** SAT-proven; their 5,120-bit state
  is outside the practical proof budget.
- **Translation validation** (`xlate`) covers the two cores (56 cases / 112
  leaves each), not the seven generated programs.
- **Toolchain note.** On this coyote-apple build, `prove --check` rejects the
  same stored `op_mix` proof that `prove` accepts (`lemma 3551 is not RUP`),
  while the in-run RUP kernel and the independent C11 checker accept it. The
  harness uses C11 and fresh `prove` runs, not `prove --check`.
- **Solver output stability.** Proof JSON can renumber solver variables between
  runs. The harness verifies a fresh proof with C11 and compares stable metadata
  (file, function, input bits, gate/lemma counts, netlist SHA-256, spec) rather
  than raw proof bytes.

## Limits and resource bounds

- **Assembler bounds.** Expanded programs are capped at 20,000 instructions;
  `repeat` counts are 1..=65,536; repeat nesting is capped at depth 32; macro
  recursion is capped at depth 8 and at most 9 parameters; labels are
  top-level only and forbidden inside macros/repeats.
- **Fuzz scope.** 200 deterministic random programs (9,895 operations) check
  inverse round trips from random and zero states plus each instruction's
  inverse. It is a sampled property test, not an all-input proof of the
  parser or assembler.
- **Performance numbers.** `bench.json` timings are single-host reference
  interpreter measurements at 20 iterations per program and vary with load.
- **Adiabatic numbers.** `recovery_1us` values are `coyote-apple adiabatic`
  model predictions under default capacitance/resistance/resonator assumptions,
  not physical hardware measurements.
- **Artifact determinism.** Certificate JSON contains a `built` epoch and
  bench JSON contains timing fields, so those files can differ between runs;
  gzipped netlists are produced with `gzip -n`, summaries and receipts are
  deterministic, and the manifest is regenerated and verified on every run.
  The proof JSON core files are pinned in the manifest of the run that created
  them (solver variable numbering may vary between runs).

## What this build does not claim

- It does not claim operational silicon, timing closure, or an energy
  measurement on hardware.
- It does not claim a general-purpose processor or OS.
- It does not claim that the Rust parser/assembler or the harness itself is
  formally verified; the fail-closed tests and 11 negatives bound its observed
  behavior.
