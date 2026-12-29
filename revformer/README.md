# RevFormer

**A trained exact-integer reversible transformer-style language model (24,666 parameters) whose backward pass stores zero layer activations, whose `.cy` block lowers to a 0-garbage NOT/CNOT/Toffoli netlist, and whose inverse recovers the exact last token.**

RevFormer builds past the one-line residual toy (`coyote-apple/examples/revlayer.cy`) to a full trained model: byte-token embeddings, three causal token-mixing layers with additive coupling MLPs, a trained readout with a previous-token table, and a quantized integer kernel emitted as `.cy` shift-add statements. Everything here is pure Rust (std only), `.cy`, and bash — no Python, no external libraries.

## Model

Fixed shapes: `T = 12` token positions, `D = 2` hidden lanes per token, `V = 144` byte vocabulary (143 corpus bytes + `<unk>` id 143), `L = 3` layers, Q8 fixed point (`S = 256`).

For a window of tokens `x0..x11`:

```
init:      h[t][d] = E[x_t][d] + P[t][d]                 (Q8, nonnegative)
per layer l = 0..2:
  causal:  h[t] += Wmix[l] @ h[t-1]   for t = 1..11      (in place, causal)
  coupling:
    h[t][0] += alpha[l] * h[t][1] + nl(h[t][1])
    h[t][1] += beta[l]  * h[t][0] + nl(h[t][0])          (t = 0..11)
    nl(x) = (x & 1023) >> 6
readout:   logits[v] = bias[v] + G[x_11][v] + sum_{t,d} R[v,t,d] * h[t][d]
```

Parameters: 24,666. The reversible block holds 330 weights (embeddings 288, positions 24, causal mixing 12, coupling 6). The readout is outside the reversible block: readout 3,456, bias 144, and a trained previous-token table `G` of 20,736 entries (144×144). The causal mixer is a learned token coupling; the pointwise coupling is a monotone additive coupling (RevNet family). This is a transformer-style reversible block, not a standard softmax-attention transformer — see [LIMITS.md](LIMITS.md). Details in [MODEL.md](MODEL.md).

## Training (real, measured)

Corpus: `data/corpus.txt` — concatenation of 12 coyote-apple repository documentation files, 201,987 bytes, SHA-256 `65c62405a680091b092b480d39fe2673992494a2b65993f78ba0216f4a3a952a` (provenance in `data/SOURCE.md`). Windows of `T+1 = 13` bytes, stride 1: 201,975 total. First 85% = 171,678 train windows; contiguous last 15% = 30,297 held-out windows. Tokenizer: 143 most frequent bytes sorted by count descending then byte value; every other byte maps to `<unk>` (id 143).

Training is Adam in f64 on a differentiable twin of the same graph (3 epochs, lr 0.02, batch 64, deterministic seed `0x5eed20261228`, gradient check max abs error `8.42e-11`), followed by quantization to exact Q8 integers (fixed-point weight scale on the readout/bias/table weights). Losses are cross-entropy in nats, measured by the same tokenizer:

| Metric (held-out, 30,297 windows) | CE (nats) | Perplexity | Top-1 acc |
| --- | ---: | ---: | ---: |
| Unigram baseline (+1 smoothed) | 3.455164 | 31.66 | 15.67% |
| Bigram baseline (trained `G` + bias) | 2.863498 | 17.52 | 22.46% |
| f64 twin | 2.879980 | 17.81 | 24.62% |
| **Exact-integer model (emitted kernel)** | **2.878971** | **17.80** | **24.56%** |

Exact-integer train CE is 2.620160 (acc 27.11%). Held-out CE falls 0.576 nats (16.7%) below unigram and 0.001 nats below the f64 twin (quantization does not raise held-out loss here). Reproduce: `build/revformer train data/corpus.txt artifacts` (2.765 s wall, 60,778 train windows/s, deterministic; rerun byte-identical over 7 files). `build/revformer bench data/corpus.txt artifacts --samples 500`: 2,846,975 forward examples/s, 1,748,502 forward+inverse examples/s, 0 mismatches.

## Reversibility receipts

`src/revformer.cy` is generated from the trained Q8 weights; every block weight is decomposed into shift-add statements (one `+=` per set bit), so no multiplication/division circuit is emitted. `main` runs forward on a real initial state, then `uncall block`.

| Check | Result |
| --- | --- |
| `check` | pass (`src/revformer.cy`, `src/revformer_core.cy`) |
| `run` (`--cpu`) | forward `49 24 144 26 36 39 25 96 13 30 32 33 13 43 23 74 140 38 47 79 18 100 0 30`, initial == recovered, `xor_diff_fields = 0`, `roundtrip ok = 1`; VM forward equals Rust exact forward |
| `revcheck` | `inv∘f = id on every rev pair`, `max|Δ| 0.000000` |
| `rev_emit --json` | **278,514 gates**, 63,488 wires, 22,465,462-byte netlist, `garbage_bits_max: 0`, `landauer_floor_joules: 0.0` |
| `therm` | pass, 278,514 gates, 0 garbage bits, Landauer 0.000e0 J |
| `revtrain --steps 8` | host block ↔ block_inv chain 8, recovered bit-exact, 278,514 gates, 0 garbage |
| `certify` / `certify --check` | CERTIFIED, all 17 claims held (incl. `gate_reversible`, `reversible`, `reversible_training`, `thermodynamic_budget`) |
| `adiabatic --json` | 278,514 gates; recovery **9.82× @ 1 µs**, 9.50× @ 100 ns, 7.16× @ 10 ns, 2.07× @ 1 ns (model output) |

`src/revformer_core.cy` is the reduced-size proof target: the single-token coupling core of layer 0 with the trained `alpha`/`beta` baked in.

| Check | Result |
| --- | --- |
| `check` / `run` / `revcheck` | pass, `core roundtrip ok = 1`, `max|Δ| 0.000000` |
| `rev_emit --json` | 3,981 gates, 1,152 wires, 290,504-byte netlist, 0 garbage bits, Landauer 0.0 |
| `prove --fn core` | machine-checked for all `2^128` inputs: miter 4,224 vars, 14,813 clauses, 3,388 lemmas, 301,403 propagations; `equiv_forward` and `reversing_restores_every_wire`; log says under 15 s (observed 1 s) |
| C11 checker `tools/verify_proof_c11` | `PASS verify_proof: core · src/revformer_core.cy` (3,981 valid involutions, 1,152 wires) |
| `xlate` (VM vs netlist) | 48 cases, 96 leaves, 3,981 gates — pass (also with stored netlist) |
| `enc_rev` | 1,152 wires, 3,981 gates, 45,528 table entries, 128 labels; `faithful=true inverse_labels=true`, 0 wrong-key collisions |
| `certify` / `certify --check` | CERTIFIED, all 17 claims held incl. `gate_proof` and `translation_validation` |
| `adiabatic` | 5.08× @ 1 µs, 5.06× @ 100 ns, 4.89× @ 10 ns, 3.65× @ 1 ns |

Negative tamper controls (all fail closed in `make prove`): one flipped bit of the final hidden state makes the inverse land on a wrong initial state (`tamper_detected = 1`, `tamper_equal = 0`); a tampered netlist digest fails `xlate` (exit 1, "artifact digest does not match"); a tampered proof literal (out of range) fails the C11 checker (exit 1); a tampered certificate claim fails `certify --check` (exit 1, "certificate claims broken"); a parity mismatch against the Rust exact state fails the harness.

## Zero-stored-activation backward pass (measured)

The exact-integer model is the source of truth. To run the backward pass through the three layers, the reversible path holds **only the current state** and recovers each layer input with the derived inverse; the baseline stores every layer activation. Instrumented over all 30,297 held-out windows:

- Baseline stored inter-layer activation bytes: **17,451,072 B** (576 B/example = 3 layers × 12 tokens × 2 lanes × 8 B).
- Reversible-path stored layer activation bytes: **0 B** (working state kept as the loop variable: 192 B/example).
- Recovered forward activations equal baseline activations for every layer/example: **0 mismatches**.
- SHA-256 of forward activation bytes `524c037805c809fe441f4ce1e801044b6341166940e7c830b4ef97c15ed75270` equals SHA-256 of the recomputed activation bytes; initial-state digests match (`924ea91d…d8fbe4ef`).
- Tampering with one bit of the final state gives a recovered initial state that differs from the true initial state (`tamper_detected = 1`, `tamper_equal = 0`).

See `artifacts/reversible.json`.

## Un-generate the last token

Held-out window 171,678 has input tokens `25 0 9 13 1 9 28 5 0 2 13 1` and target `0`. Running the trained block forward gives final state `49 24 144 26 36 39 25 96 13 30 32 33 13 43 23 74 140 38 47 79 18 100 0 30`. Applying the inverse to that state recovers the exact initial state (`recovered_initial_matches = 1`, SHA-256 `51de635fc62978c7628c1dd684f978caef2fd50cec604ceca763269c2cef75f4` both directions) and the last-token embedding `(0, 29)`, which matches exactly one row of the embedding table: **recovered token 1 = original token 1** (`last_token_exact = 1`). See `artifacts/ungenerate.json`.

This un-says the hidden state and the last token of the block; it does not revert trained weights, sample history, or a generated continuation, and token lookup relies on the embedding row being unique.

## Reproduce

Requirements: `rustc` and the `coyote-apple` binary (`COYOTE` overrides the default `$HOME/coyote-apple/target/release/coyote-apple`). The prebuilt C11 checker is `tools/verify_proof_c11` (copied from `fisher-bijection-vs-degeneracy/tools/`).

```sh
make build
make train      # retrain (deterministic) and regenerate src/*.cy + artifacts
make test       # 5 unit tests
make prove      # full fail-closed harness: 17 stages, exit 0 (about 2 min 07 s)
make verify     # SHA-256 check of 54 pinned files
```

`make prove` runs: training/gradient check, loss assertions, reversible/un-generate measurement, check/run parity, revcheck, rev_emit (garbage 0), therm, xlate (+tamper), prove + C11 recheck + prove --check (+tamper), certify + certify --check (+tamper), revtrain, adiabatic, enc_rev, deterministic rerun, and SHA-256SUMS verification.

## Layout

```
data/corpus.txt          real text corpus (12 coyote-apple docs, pinned by SHA-256)
data/SOURCE.md           provenance
tools/revformer.rs       trainer + Q8 quantizer + exact model + .cy emitter (std-only Rust)
tools/verify_proof_c11   pinned standalone C11 proof checker (prebuilt)
src/revformer.cy         generated reversible block kernel (278,514 gates) + forward/uncall main
src/revformer_core.cy    generated reduced coupling core (3,981 gates) for all-input proof
tests/prove_revformer.sh fail-closed proof harness
artifacts/               metrics, model_q, reversible/ungenerate JSON, netlists, proofs, certs, logs, SHA256SUMS
```

## Honest limits

Full detailed limits are in [LIMITS.md](LIMITS.md). Short form:

- **Tiny research scale.** 24,666 parameters (330 inside the block), 3 layers, 2 hidden lanes, 144-token byte vocabulary, 202 KB corpus of own repository docs. The held-out split is a contiguous tail of the same corpus; it is not a second domain.
- **Transformer-style, not standard attention.** Causal additive token coupling plus pointwise additive coupling MLP (RevNet/unitriangular family). No softmax attention, LayerNorm, or standard MLP in the reversible path. The readout is a linear classifier with a previous-token table outside the reversible block.
- **Positive shift-add weights.** All in-kernel weights are nonnegative Q8 integers emitted as shift-add terms, plus the nonlinearity `nl(x)`. The `.cy` kernel is a bijection on all `i64` states, but the intended numerical semantics require nonnegative running states.
- **Float twin vs exact integer.** Backprop is f64 on a differentiable twin (no `nl` term). The exact held-out CE is 0.00101 nats below the float twin on this run; no same-size non-reversible transformer baseline was built — the comparisons are unigram, bigram, and the float twin of the same graph.
- **Zero-stored-activation scope.** The measurement counts eliminated inter-layer hidden-state storage (17,451,072 B across held-out examples) vs 0 B, with the 192 B/example working state retained. It does not claim zero total training memory: gradients, optimizer moments, embeddings, and readout weights still exist.
- **Proof scope.** All-input `prove` covers the 3,981-gate single-token coupling core, not the full 278,514-gate block (covered by `revcheck`, `rev_emit` roundtrip, `revtrain`, `therm`, and Rust-vs-VM forward parity). `xlate` and `enc_rev` are run on the core; `enc_rev` uses the toolchain's deterministic test-key mode.
- **Adiabatic numbers** are the toolchain's circuit-level power-clock model over the emitted netlists, not measurements of silicon.
- **Un-generate** restores the block's exact input hidden state and the last token via exact embedding lookup; it does not undo training or regenerate a sequence.

## License

Source-available proprietary license — see `LICENSE` (same terms as the other `-rev` projects).
