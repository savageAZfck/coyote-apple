# RevFormer limits

Read these with the numbers in `README.md`. Every claim in the README is produced by `make prove` or `make verify`; anything not listed there is not claimed.

## Scale

- The model is small: 24,666 parameters total, of which only 330 are inside the reversible block (embeddings 288, positions 24, causal mixing 12, coupling 6). The readout (3,456), bias (144) and previous-token table (20,736) are outside the block.
- Shapes are fixed at `T = 12`, `D = 2`, `L = 3`, `V = 144` (143 corpus bytes + `<unk>`). They are compile-time constants in `tools/revformer.rs`.
- The corpus is 201,987 bytes of the author's own coyote-apple documentation. The held-out split is the contiguous last 15% (30,297 windows) of the same file with stride-1 overlapping windows. It is not a second domain, a second author, or a second language.
- Held-out loss (CE 2.878971, acc 24.56%) is close to the bigram baseline (CE 2.863498, acc 22.46%). The model does not show a large gain over a bigram table at this scale. It does clearly beat the unigram baseline (CE 3.455164, acc 15.67%).

## Architecture

- It is transformer-style, not a standard attention transformer. The reversible block is a causal additive token coupling plus pointwise additive coupling MLP (RevNet/unitriangular family). There is no softmax attention, no LayerNorm, and no standard MLP in the reversible path.
- The readout is a linear classifier on the final hidden state plus a previous-token table. It is trained jointly but is not reversible and not lowered into the `.cy` netlist.
- In-kernel weights are nonnegative Q8 integers emitted as shift-add terms, plus the fixed bitwise feature `nl(x) = (x & 1023) >> 6`. The `.cy` block is a bijection on all `i64` states, but the intended numerical semantics require nonnegative running states; negative states still invert exactly but do not match the trained model's arithmetic intent.

## Training and quantization

- Backprop is f64 on a differentiable twin that omits `nl` in the forward graph. Evaluation is the exact Q8 integer model. On this run the exact held-out CE (2.878971) is 0.00101 nats below the f64 twin (2.879980); that is a single-seed result, not a guarantee that quantization helps.
- No same-size non-reversible transformer baseline was built. The only learned comparisons are the float twin of the same graph and the bigram/unigram count baselines.
- Generated text is not a capability claim. The only sample in `artifacts/logs/train.log` is a repeated `the` sequence; the model is a loss and reversibility artifact, not a chat model.
- Deterministic rerun covers 7 files (`model_q.txt`, `vocab.txt`, `reversible.json`, `ungenerate.json`, `expected_forward.txt`, `src/revformer.cy`, `src/revformer_core.cy`). Timing fields in `metrics.json` and `bench.json` are excluded from that comparison.

## Zero-stored-activation measurement

- The measurement counts eliminated inter-layer hidden-state storage: 576 B/example baseline (3 layers × 12 tokens × 2 lanes × 8 B) over 30,297 held-out examples = 17,451,072 B, vs 0 B of stored layer activation on the reversible path.
- The reversible path still holds the working state (192 B/example = 12 tokens × 2 lanes × 8 B). It does not claim zero total training memory: gradients, optimizer moments, embeddings, readout weights and input windows still exist.
- Recovered forward activations equal baseline activations for every layer/example (0 mismatches), checked by SHA-256 of the serialized activation bytes.
- Tamper detection flips one bit of the final state and shows the recovered initial state differs; this is a detection check, not error correction.

## Proof and certificate scope

- All-input `prove` (`2^128`) covers `src/revformer_core.cy`: the 3,981-gate single-token coupling core of layer 0 with trained `alpha`/`beta`. It does not cover the full 278,514-gate block.
- The full block is covered by `revcheck`, `rev_emit` garbage/therm checks, `revtrain` 8-step bit-exact recovery, VM-vs-Rust forward parity, and `certify` claims from the toolchain. Those are checks over the given initial state and toolchain fixtures, not an all-input proof over the full block.
- `xlate` is run on the core (48 cases, 96 leaves). `enc_rev` is run on the core with the toolchain's deterministic test-key mode; it is not a network protocol or a security proof.
- `certify`'s 17 claim groups are toolchain checks over fixtures and artifacts. They record that the configured checks held; they are not an independent formal audit.
- Adiabatic recovery factors (9.82× @ 1 µs for the block; 5.08× @ 1 µs for the core) are the toolchain's circuit-level power-clock model over the emitted netlists, not measurements of silicon.
- Un-generate restores the block's exact input hidden state and the last token via exact embedding lookup (the recovered embedding row is unique in the table). It does not undo training, recover weights or history, or regenerate a sequence.

## Environment

- Pure Rust (std only) trainer/emitter, `.cy` sources, and bash harness. Requires `rustc` and the `coyote-apple` binary; C11 proof checking uses the pinned prebuilt `tools/verify_proof_c11`.
- Tested on the author's Apple-silicon macOS host only. Timings (train 2.765 s, bench 2.85M forward examples/s) are one host's numbers.
