# cy-fw

Automated, fail-closed pipeline for **unmodified upstream Linux kernel driver
and bus/firmware source**: deterministic commit-pair discovery, zero-contamination freeze, diagnostic-driven kernel-header synthesis, verbatim
function slicing, mechanical pointer/state/MMIO/barrier/switch desugaring
(unsupported `goto`/`while`/`do` constructs fail closed), reversible `.cy`
lifting through `coyote-apple port`, bounded RUP proof checking (default
120 s each, overridable with `CY_FW_PROOF_BUDGET_SECS`; over-budget slices are
reported as partial/unproven), and sanitizer/MMIO/allocation/DMA/IRQ
fault-injection fuzzing (the implemented fault model is torn MMIO read, stuck
poll bit, allocation failure, DMA reorder, and dropped IRQ). All tools are
pure Rust except the standalone C11 proof checker `tools/verify_proof.c`; no
Python is used. $0.00 external API cost.

Nothing in `frozen/` is ever edited or duplicated. `ground_truth/` is kept at
mode `000` during all slicing/lifting/proving/fuzzing/sealing and is only
unlocked by `tools/score_cy_fw.rs` after it verifies the complete bundle seal
and all frozen hashes.

## Corpus

`corpus_selection.json` is produced by `tools/cy_fw_select.rs` from a blobless,
no-checkout staging clone of upstream Linux. It deterministically selects the
5 most recent non-merge fix-subject commits per subsystem in
`2023-01-01..2026-07-01` (40 commit pairs, 8 hardware classes):

1. `drivers/virtio/`
2. `drivers/nvme/host/`
3. `drivers/net/ethernet/`
4. `drivers/usb/host/`
5. `drivers/spi/` + `drivers/i2c/busses/`
6. `drivers/mmc/host/`
7. `drivers/dma/`
8. `drivers/firmware/`

For each commit `C`, exact unmodified `C~1` translation unit and local
subsystem headers are frozen under `frozen/<case_id>/` and SHA-256 sealed in
`manifests/<case_id>.sha256.json`. Commit `C`, its patch, commit message and
post-fix file are stored in `ground_truth/<case_id>/`. The staging clone is
deleted after extraction and free disk stays >= 10 GiB.

## Layout

- `shims/linux_kernel_shim.h` — minimal deterministic kernel shim (types,
  endianness, MMIO/DMA/IRQ/allocator hooks).
- `shims/generated/<case_id>/` — per-case synthesized stub headers, shim
  copy, fault hooks, and `synth_manifest.json`.
- `tools/cy_fw_synth_headers.rs` — iterative clang-diagnostic header/type
  synthesizer; logs every iteration and remaining blocker.
- `tools/cy_fw_slice.rs` — selects top verbatim functions per frozen TU,
  emits `slices/<case_id>/<fn>.c`, synthesized shims `shims/slices/`, and
  `manifests/<case_id>.slice.json` (2,378 selected, 1,911 ASan/UBSan-compilable,
  424 lifted).
- `tools/cy_fw_lift.rs` — mechanically desugars pointer/state/MMIO/barrier/
  switch constructs (unsupported goto/while/do fail closed), lowers reversible
  XOR-delta state transitions into `src/<case_id>/<fn>.cy` with paired inverse
  `rev host fn <fn>_inv`, and enforces `coyote-apple port --reversible`, `check`,
  real-body gate, and `revcheck --tol 0 --json` with `pairs >= 1` and
  `max_diff: 0.000000`.
- `tools/cy_fw_prove.rs` — emits all-input RUP proofs for lifted reversible
  slices under the per-proof budget (default 120 s, env-overridable), reports
  over-budget slices as partial/unproven, supports resume of verified
  artifacts, and re-checks each emitted proof with
  `tools/verify_proof.c` (standalone C11 checker). All 424 lifted proofs are
  currently emitted and verified with zero over budget.
- `tools/cy_fw_fuzz.rs` — slice harness fuzzer (schema `cyfw.fuzz/5`):
  ASan/UBSan + the 5-fault model (torn MMIO read, stuck poll bit, allocation
  failure, DMA reorder, dropped IRQ) over up to 100,000 inputs per compilable
  slice; failing runs stop at the first detected fault and report actual
  sequences executed. Enforces `--deny-read ground_truth`.
- `tools/seal_bundles.rs` — SHA-256 seals slices, shims, manifests, proofs,
  fuzz results, repros, witnesses, uncalled artifacts, tools, `build/preport`,
  `build/score_fixed`, and `build/verify_proof`.
- `tools/score_cy_fw.rs` — verifies bundle seal and frozen hashes first, then
  unlocks ground_truth, verifies post-fix hashes, scores any reproducers
  against `C~1` and `C`, writes `CY_FW_SCORECARD.md`, `cy_fw_aggregate.json`,
  and the `score_fixed` manifest, and re-seals the bundle before relocking
  ground_truth to mode `000`.
- `tools/verify_cy_fw.rs` — air-gapped audit: all frozen hashes, bundle seal,
  `score_fixed` manifest, fresh `verify_proof.c` rerun on all emitted proofs,
  fuzz schema/fault/gate/deny-read flags, offline reproducer pairs with network
  denied, report seals, $0.00 API cost.

## Commands

```bash
make slice           # select verbatim functions + slice shims/manifests
make lift            # synth headers + desugar/reversible lift + check/revcheck
make prove           # emit and independently check RUP proofs (default 120s budget)
make fuzz            # sandboxed sanitizer + 100k fault-injection fuzzing (deny ground_truth)
make seal            # SHA-256 seal all slices/shims/manifests/proofs/fuzz/preport artifacts
make score           # verify seal -> unlock ground_truth -> score -> scorecard + aggregate
make verify_cy_fw    # offline audit, non-zero on any mismatch
```

## Current verified results

- 40 cases, 2,378 slices selected, 1,911 compiled, 424 lifted.
- All 424 lifted functions have emitted RUP proofs; all 424 pass the
  standalone C11 checker `tools/verify_proof.c`; 0 over budget; max proof wall
  time 102.414 s (run with a 180 s budget override).
- Full v5 fuzz pass: 1,658 pass / 241 fail-reproduced / 12 timeout of 1,911
  slices; 165,800,287 sequence executions; 1,911 anti-frame specs; 1,440 crash
  buckets and 1,440 witnesses; all 40 cases use schema `cyfw.fuzz/5` with all
  5 faults.
- `make verify_cy_fw` passes end to end; `cy_fw/ground_truth` remains mode
  `000` (`d---------`).

Exact remaining blockers are recorded in `CY_FW_SCORECARD.md` and
`cy_fw_aggregate.json`. The pipeline fails closed and does not invent lifted
functions, proofs, fuzz inputs, or matched fixes when upstream slices cannot
be compiled, desugared, lifted, or model-checked.
