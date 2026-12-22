# cy-fw

Automated, fail-closed pipeline for **unmodified upstream Linux kernel driver
and bus/firmware source**: deterministic commit-pair discovery, zero-
contamination freeze, diagnostic-driven kernel-header synthesis, verbatim
function slicing, mechanical pointer/state/MMIO/barrier/goto/loop desugaring,
reversible `.cy` lifting through `coyote-apple port`, bounded RUP proof
checking (< 15 s each), and sanitizer/MMIO/DMA/IRQ fault-injection fuzzing.
$0.00 external API cost.

Nothing in `frozen/` is ever edited or duplicated. `ground_truth/` is kept at
mode `000` during all slicing/lifting/proving/fuzzing/sealing and is only
unlocked by `tools/score_cy_fw.py` after it verifies the complete bundle seal
and all frozen hashes.

## Corpus

`corpus_selection.json` is produced by `tools/cy_fw_select.py` from a blobless,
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
  `manifests/<case_id>.slice.json` (465 selected, 148 ASan/UBSan-compilable).
- `tools/cy_fw_lift.rs` — mechanically desugars pointer/state/MMIO/barrier/
  goto/loop constructs, lowers reversible XOR-delta state transitions into
  `src/<case_id>/<fn>.cy` with paired inverse `rev host fn <fn>_inv`, and
  enforces `coyote-apple port --reversible`, `check`, real-body gate, and
  `revcheck --tol 0 --json` with `pairs >= 1` and `max_diff: 0.000000`.
- `tools/cy_fw_prove.rs` — emits all-input RUP proofs for lifted reversible
  slices under a 15 s/proof budget and re-checks each with
  `tools/verify_proof.c` (standalone C11 checker).
- `tools/cy_fw_fuzz.rs` / `tools/cy_fw_fuzz.py` — fail-closed launcher and
  slice harness fuzzer: ASan/UBSan + fault injection (100,000 inputs per
  compilable slice), enforces `--deny-read ground_truth`.
- `tools/score_cy_fw.py` — verifies bundle seal and frozen hashes first, then
  unlocks ground_truth, verifies post-fix hashes, scores any reproducers
  against `C~1` and `C`, and writes `CY_FW_SCORECARD.md` and
  `cy_fw_aggregate.json`.
- `tools/verify_cy_fw.py` — air-gapped audit: all frozen hashes, bundle seal,
  `verify_proof.c` rerun on all emitted proofs, fuzz gate/deny-read flags,
  offline reproducer pairs with network denied, report seals, $0.00 API cost.

## Commands

```bash
make slice           # select verbatim functions + slice shims/manifests
make lift            # synth headers + desugar/reversible lift + check/revcheck
make prove           # emit and independently check RUP proofs (<15s each)
make fuzz            # sandboxed sanitizer + 100k fault-injection fuzzing (deny ground_truth)
make seal            # SHA-256 seal all slices/shims/manifests/proofs/fuzz/preport artifacts
make score           # verify seal -> unlock ground_truth -> score -> scorecard + aggregate
make verify_cy_fw    # offline audit, non-zero on any mismatch
```

Current actual results and exact remaining blockers are recorded in
`CY_FW_SCORECARD.md` and `cy_fw_aggregate.json`. The pipeline fails closed and
does not invent lifted functions, proofs, fuzz inputs, or matched fixes when
upstream slices cannot be compiled, desugared, lifted, or model-checked.
