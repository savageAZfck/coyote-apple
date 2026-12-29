# RevFormer model sheet

## Shapes

| Constant | Value | Meaning |
| --- | ---: | --- |
| `T` | 12 | token positions per window |
| `D` | 2 | hidden lanes per token |
| `P` | 1 | coupling pairs per token (`D = 2P`) |
| `L` | 3 | reversible layers |
| `V` | 144 | vocabulary size (143 bytes + `<unk>` id 143) |
| `Q_BITS` / `Q` | 8 / 256 | fixed-point scale |
| `NL_MASK`, `NL_SHIFT` | 1023, 6 | nonlinearity `nl(x) = (x & 1023) >> 6` |
| seed | `0x5eed20261228` | training and initialization seed |
| epochs / lr / batch | 3 / 0.02 / 64 | Adam on the f64 twin |

## Parameters (24,666 total)

| Block | Count | Inside reversible block |
| --- | ---: | :---: |
| Embeddings `E[V][D]` | 288 | yes |
| Position table `P[T][D]` | 24 | yes |
| Causal mixers `Wmix[L][D][D]` | 12 | yes |
| Coupling `alpha[L][P]` | 3 | yes |
| Coupling `beta[L][P]` | 3 | yes |
| Readout `R[V][T][D]` | 3,456 | no |
| Readout bias `bias[V]` | 144 | no |
| Previous-token table `G[V][V]` | 20,736 | no |

The reversible block contains 330 weights. `R`, `bias` and `G` form a linear readout with a learned previous-token term and are not part of the bijection.

## Exact integer graph

Forward for one window `x0..x(T-1)`:

1. Init: `h[t][d] = E[x_t][d] + P[t][d]` (nonnegative Q8 values).
2. For each layer `l`:
   - Causal mixing, in place for `t = 1..T-1`: `h[t][d] += sum_e Wmix[l][d][e] * h[t-1][e]`.
   - Coupling per token: `a' = a + alpha[l]*b + nl(b)`, then `b' = b + beta[l]*a' + nl(a')`.
3. Readout: `logits[v] = (bias[v] + G[x_{T-1}][v]) / Q + sum_{t,d} R[v,t,d] * h[t][d] / Q^2`.

The inverse runs the statements in reverse with the same weights: subtract the coupling update `b -= beta*a' + nl(a')` then `a -= alpha*b + nl(b)`, then subtract the causal term from `t = T-1` down to `1`. Every emitted statement is a Janus update (left side not read on the right side), so `uncall` is the compiler-derived inverse.

## Quantization and emission

- Training runs in f64 on a twin without `nl`. Quantization rounds weights to Q8 integers with a fixed point scale; hidden-weight and activation signs are kept nonnegative by construction where the shift-add lowering needs it; readout, bias and `G` may be signed and are not lowered into the reversible block.
- `src/revformer.cy` contains only the reversible block: each block weight `w` is expanded into shift-add statements (one `+= shr(src, shift)` per set bit of `w`). No multiplication or division circuit is emitted.
- `src/revformer_core.cy` contains only the layer-0 single-token coupling with trained `alpha`/`beta` baked in; it is the reduced proof target.

## Training data

- Corpus: `data/corpus.txt`, 201,987 bytes, SHA-256 `65c62405a680091b092b480d39fe2673992494a2b65993f78ba0216f4a3a952a`.
- 12 coyote-apple documentation files joined with `\n\n---\n\n` (see `data/SOURCE.md`).
- Windows: stride-1 windows of `T+1 = 13` bytes, 201,975 total. 171,678 train (first 85%), 30,297 held-out (last contiguous 15%). No shuffling across the split.
- Vocab: 143 most frequent bytes, id 143 = `<unk>`; `artifacts/vocab.txt` records id, byte and count.

## Measured results

From `artifacts/metrics.json` (train 2.765 s wall; held-out 30,297 windows):

| Model | Held-out CE (nats) | Perplexity | Top-1 |
| --- | ---: | ---: | ---: |
| Unigram | 3.455164 | 31.66 | 15.67% |
| Bigram (`G` + bias) | 2.863498 | 17.52 | 22.46% |
| f64 twin | 2.879980 | 17.81 | 24.62% |
| Exact integer | 2.878971 | 17.80 | 24.56% |

Exact integer train CE 2.620160, train acc 27.11%; gradient check max abs error 8.42e-11; `model_sha256` `f30e1e5410912d27b508fcd4bf3a90e5bdb15b880989adf4b25c028005f4c848`.
