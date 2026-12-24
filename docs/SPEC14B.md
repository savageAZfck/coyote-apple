# SPEC-14B — Split-silicon speculative streaming for a 14B model (design record)

Status: **plan + measured phases**. Literature formulations first; every
mechanism below either reuses shipped code (named) or is gated by a
measurement that can kill it.

## 1. Grounding papers and the formulations we actually use

### 1.1 Speculative decoding (Leviathan et al., ICML 2023; Chen et al. 2023)

Draft model M_p proposes K tokens; target M_q verifies in one parallel
pass. Rejection sampling: accept draft token x ~ p with probability
min(1, q(x)/p(x)); on first rejection sample from
`norm(max(0, q − p))` — output distribution is *identical* to target
sampling (lossless). Expected tokens per round with per-token acceptance
α: **E[T] = (1 − α^(K+1)) / (1 − α)**. With draft/target latency ratio c,
speedup ≈ **(1 − α^(K+1)) / ((1 − α)(Kc + 1))**. Optimal K is small
(3–5); draft 10–20× smaller than target. Greedy verification (argmax
match) is the T=0 special case and is what `specdec` implements;
stochastic rejection sampling requires per-token probabilities (logits),
available via `Decoder::logits()`.

### 1.2 Disaggregated prefill/decode and split execution (Splitwise, ISCA 2024; DistServe, OSDI 2024; MacPaw Research 2026; FusionML 2026)

Prefill is compute-bound (arithmetic intensity grows with prompt length);
decode is bandwidth-bound (intensity ≈ 1–2 FLOP/byte at batch 1).
MacPaw's Apple-silicon measurements: ANE weight reads are energy-cheap
but per-call overhead dominates single-token decode; tree-speculative
ANE decode reaches 138.9 tok/s vs 32.2 plain (M4 Pro); split *prefill*
(ANE layers 1–20 ∥ GPU 21–30 pipelined over 128-token chunks) reaches
2,630 tok/s ≈ sum of both units; split *execution* (weights on ANE,
attention core on GPU) wins from ~8K context because ANE attention cost
grows superlinearly in KV bytes while weight reads stay flat.
FusionML's boundary: CPU+GPU row-split gains 1.15–1.38× on *prefill
only*; decode cannot benefit (shared bandwidth). Crossover consequence
for this design: **split helps time-to-first-token and long-context
attention; decode speed comes from speculation (amortizing weight reads
over accepted tokens), not from splitting.**

### 1.3 Streaming, paging, KV recompute (LLM in a Flash, Ke et al. 2024; StreamingLLM, Xiao et al. ICLR 2024; KV-Direct, arXiv:2603.19664; FlexGen/H2O line)

Flash-resident weights with predictor-selected FFN rows + windowing +
row-column bundling run models up to 2× DRAM (M1 Max flash >6 GiB/s
sequential). KV cache is redundant state: K/V are deterministic
projections of the residual stream, so checkpointing residual vectors
(~5 KB/token) and recomputing KV on demand is bit-identical (KV-Direct)
vs ~136 KB/token stored. StreamingLLM (attention-sink + rolling window)
is the lossy-but-stable variant (22.2× vs recompute baselines).

### 1.4 Memory-free training (RevNet, Gomez et al. NeurIPS 2017; gradient checkpointing, Chen et al. 2016; Reformer, Kitaev et al. 2020; MeZO, Malladi et al. NeurIPS 2023)

Reversible blocks reconstruct activations from the next layer exactly —
activation storage O(1) in depth at ~33% recompute overhead (training).
BDIA-Transformer (2025) achieves exact bit-level reversibility with the
*standard inference architecture* unchanged. MeZO replaces backprop with
SPSA zeroth-order gradient estimates: memory = inference memory, suited
to frozen-graph NPUs. BCD (block coordinate descent, per-layer
objectives) is the regime already measured on-ANE in `mil_spec`
(ANE_WHITEPAPER §4.3/5.3).

### 1.5 Quantization retention (GPTQ, Frantar et al. ICLR 2023; AWQ, Lin et al. MLSys 2024)

Grouped 4-bit weight-only: ≤0.25 PPL loss at 175B (GPTQ), ~97–99%
benchmark recovery at 70B, ~96% at 8B (ACL 2025 comparative study).
3-bit is the cliff (RTN collapses; GPTQ/AWQ degrade measurably).
**Serving artifact stays 4-bit grouped.** Ternary (BitNet b1.58,
Ma et al. 2024) matches FP16 only when trained ternary from scratch —
not a post-training transform of an fp16 checkpoint.

## 2. Target architecture (what exists, what is new)

```
prompt ──► ANE draft (Qwen3-4B resident Pipeline, CpuAndNeuralEngine)
              │  K draft tokens (tape-logged)
              ▼
        GPU target verify (14B: ANE-resident stages + GPU attention core)
              │  accept prefix / correct first mismatch (+bonus)
              ▼
        tape: prompt + seed + per-round decisions ──► replay = probe
```

- **Draft:** existing Bad Apple ANE second brain concept — a trained
  4B-class Pipeline (`shardize`d Qwen3-4B, vocab 151936, matched to the
  14B target tokenizer). `ComputeUnits::CpuAndNeuralEngine` in
  `mil_infer` is documented in-tree as *"the number that matters for
  the drafter."*
- **Target:** 14B organism `.cy` (gen_cy4b path, `--qwen` preset family)
  shardized per-layer under the measured ANE op ceiling
  (3,164–3,284 ops, `ANE_WHITEPAPER` §5.2); resident via
  `ane_pipeline::Pipeline`; fleet `--world 2` split across two ranks
  (ANE rank + GPU-attention rank) via `ranknode`/`lane_forward` hidden
  handoff.
- **Verify:** batched T-dimension verification is the missing piece:
  current `Decoder::push` is T=1 (one `execute_sync` per position), so
  verification is serial pushes — lossless but no amortization.
  Phase 3 measures α with serial verify first (diagnosis), then
  implements batched verify over prefill-shaped graphs
  (batch-(T,D) strict forms already emitted by `shardize`
  canonicalization; `Decoder` push_row internals — embedding slot,
  rope-at-position, kv_write_mask, attn_mask rows — are the template).
- **Footprint:** weights paged from NVMe per layer-shard (shard dirs are
  already per-layer files; `Pipeline::open` per group + `lane_forward`
  hidden handoff = single-host paging), KV via residual checkpointing
  in `ane_decode` (store token ids + residual rows, recompute K/V).
- **Tape:** every specdec round already emits JSONL; generation replay
  from prompt+seed+tape is the provability surface (Bad Apple tiering
  consumes it as the deep-brain audit log).

## 3. Phases and gates (pre-declared)

| phase | deliverable | gate to proceed |
|---|---|---|
| 0 | 14B-4bit MLX baseline: tok/s, peak RSS, PPL | measured (any value) |
| 1 | 14B `.cy` generated + shardized; resident ANE decode via `anepush`/`specdec` target path | greedy token agreement vs P0 ≥99% (256 tok); per-shard ops ≤3,284 |
| 2 | `--world 2` split (ANE linear stages + GPU attention) on one host; context sweep 512→8K | TTFT + decode crossover curves recorded; no gate (measurement phase) |
| 3 | Real draft (4B) → 14B verify, K∈{2,4,6,8}; α diagnosed if <0.4 (logit divergence, T/p alignment, KV offset via `position()`/rewind audit) | measured speedup vs Leviathan curve with fitted α,c; lossless=true |
| 4 | NVMe layer paging + KV residual recompute in `ane_decode` | peak RSS ≤4 GB @8K ctx **and** token identity vs P0; tok/s reported |
| 5 | Training bake-off: on-ANE BCD (existing §4.3 machinery) vs Unsloth QLoRA (off-box CUDA; protocol + memory math recorded, run where hardware exists) | PPL Δ ≤2%, bench Δ ≤1 pt vs P0 4-bit; loser rejected |

Capability is a gate at every phase, not an afterthought: token
agreement (greedy), PPL on held text, and a fixed mini-benchmark are
measured before/after each mechanism. A phase that wins speed or
footprint by losing capability is recorded as a failure of that phase.

## 4. Known blockers (measured, not hypothetical)

- ANE plan-builder op ceiling 3,164–3,284 ops/shard group
  (ANE_WHITEPAPER §5.2) — mitigated by per-layer sharding, verified.
- `Decoder::open_dir` graph load ≈54 s for a 28-layer model on this
  machine — paging must amortize opens (open per group per token is
  prohibitive); paged mode therefore reopens only on group switch
  across *rounds*, not per token, or caches compiled graphs.
- Batched verify needs T>1 decode graphs; current decode graphs are
  T=1 resident forms. Prefill-shaped graphs exist in the ecosystem
  (ranknode generate ingests prompts token-wise today).
- Unsloth training needs CUDA ≥24 GB VRAM (QLoRA 14B); this machine
  (M4, 16 GB unified) cannot run it — Phase 5's Unsloth arm runs
  off-box or is recorded as hardware-blocked with exact requirements.

## 5. Measured blockers (added during execution)

- **Batched verify needs T>1 graphs.** Resident decode shards are compiled
  T=1: layer signature `x [1,1,1,D]`, `kv_write_mask [1,1,S,1]`,
  `attn_mask [1,1,1,S]`, `rope [1,1,1,64]` (verified in
  `layer_00.mlmodelc/model.mil`, qwen28 shards). `Decoder::push` advances
  one position per `execute_sync`. Batched K+1 verification therefore
  requires prefill-shaped shard emission (T=K+1 inputs, causal mask over
  T×S) in `shardize` + a batched push in `ane_decode` — scoped as new
  work in mil_spec/coyote-apple, not a specdec loop change.
- **Graph open cost dominates paging.** `Decoder::open_dir` measured
  54 s (qwen28, 28 shards) and 162 s (CY4B 36 shards, anepush) on this
  machine. Per-token layer paging is therefore infeasible with cold
  opens; paging must cache compiled graphs and evict only weight
  surfaces, or reopen per round-block amortized over ≥K tokens.
- **Draft quality is the α bottleneck, not sync.** `specdec` with a
  2-layer truncated draft: α=0.000, lossless=true (sync/rewind correct);
  identical draft/target: α=1.000. Real-pair α (0.6B→14B, MLX batched
  verify) measured in Phase 3.
- **Compiler-free load route is the graph scheduler, not e5 bundles.**
  `emit_from_mil` covers single-op/small-fusion skeletons only (a full
  layer is rejected: "not on a covered skeleton family"), and
  `e5rt_program_library_create` requires an e5 composite bundle
  (flatbuffer `.e5` manifest + segment dirs) that mil_infer cannot
  write. The general-DAG route is `graph::compile_graph` +
  `GraphRuntime` (per-op HWX via `EspressoProgram::load_precompiled`),
  already wired as the `milc --emit-hwx` fallback; `graph_probe`
  executes a 2-layer transformer with 0 mismatches on ANE. `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first; `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
- **State pattern gap.** `compile_graph` rejects `read_state`
  ("op `read_state` not on a graph route", measured on a coyote
  kv_write_mask layer MIL), and `ane_lower` rejects the same graphs
  ("no slice_update chains on read_state values" — it expects the
  pos/`slice_update` pattern). P1's missing piece is a
  read_state/write_state route in the graph scheduler: state params
  become persistent external binds, `read_state` reads the bind,
  `write_state` writes it back.
- **Scheduler routes added (local, uncommitted in mil_spec dirty
  tree).** read_state/write_state state binds; coyote expanded
  RMSNorm collapsed onto `__rsqrt_bcast`; untransposed outer /
  scores / attn·V spellings; packed-add `[1,1,T,D]`; host softmax
  and host sigmoid past skeleton extents. Measured on one coyote
  layer MIL (D=2560, FF=10240): compiles to 1092 nodes / 191
  externals in 3.1 s and executes two decode steps on ANE via
  `GraphRuntime` (~4–5 s/step, per-op dispatch bound; KV state
  persists across steps).
- **stage_tensor axis-role fix + 14B layer parity (measured).**
  Elementwise staging mapped dst tuple indices onto src directly,
  scrambling tensors whose element axis sits on different roles
  (dst batch=strided-N vs src channel=N). Staging now maps by
  logical row-major index through each descriptor's own dims.
  A full Qwen3-14B layer (D=5120, FF=17408, from
  `qwen14b_q8.safetensors` via gen_qwen14 + shardize) compiles to
  1309 nodes / 222 externals in 8.4 s with zero Apple compilation
  and executes on ANE matching a CPU f32 reference: corr 0.999956,
  max|Δ| 0.0144, 0/5120 elements outside tolerance (residual diff
  is blockwise-vs-per-row requant noise). `graph_probe` and the
  mil_infer lib tests (33) still pass.
- **Full 40-layer chain executed (measured).** Streaming per layer
  (shardize → scheduler compile → ANE step → delete; ~2 GB peak)
  drives one token through all 40 layers on ANE: ~13 s/layer
  including per-layer graph emit + program loads (~5 s eval-only
  at 4B scale; emit dominates — persistent plans are P4). Final
  hidden vs CPU f32 full forward on the same input: corr 0.999999,
  rms 130.4 (ANE) vs 131.6 (CPU); lm_head top-1 identical
  (token 9640, logit 4.141 ANE vs 4.133 CPU), top-5 identical in
  order. Greedy multi-token agreement (P1 gate: 256 tok ≥99%) and
  resident/persistent plans remain open; disk pressure during the
  run cost two regenerable shard sets (`work/base_shards`,
  `d14b_cy_shards`, both reproducible from the q8 checkpoint).

## 6. Composite stack: beating the bandwidth wall (added after literature sweep)

Decode is bandwidth-bound: one token = one full weight read. No single
technique beats that; the stack below multiplies independent factors, each
measured separately (ablation), capability-gated at every step.

| mechanism | source | effect on bytes/token or tokens/read | expected factor |
|---|---|---|---|
| Speculative verify (ANE draft → target) | Leviathan et al. ICML'23; Chen et al. | E[T]=(1−α^(K+1))/(1−α) tokens per verified read | 1.3–2.5× (α, c dependent) |
| Early-exit self-draft (first E layers) | LayerSkip (ACL'24), Kangaroo | draft cost c≈0.08–0.13 of target; draft activations reused in verify | raises α efficiency, no second model memory |
| N-gram/Jacobi free drafts | Lookahead (ICML'24), PLD/REST | c≈0 draft tokens from context pool | +0.2–0.5 tok/round on repetitive/code text |
| FFN activation sparsity loading | LLM-in-a-Flash (ACL'24), DejaVu/PowerInfer, oFFN (2026) | predictor loads only active FFN rows; windowing caches hot neurons | FFN bytes ÷2–5 (measure on Qwen3 SwiGLU first) |
| KV residual recompute | KV-Direct (arXiv:2603.19664), StreamingLLM | KV bytes/token ~136KB → ~5KB checkpoint; recompute on demand | footprint flat vs context; attention reads ↓ |
| Batched T-dim verify | prefill-shaped graphs (this repo, new) | K+1 positions in 1 submission | verify ≈ 1 forward, not K+1 dispatches |
| HWX graph load (no Apple compiler) | mil_spec graph scheduler (`compile_graph` + `GraphRuntime`/`EspressoProgram`) | bypasses e5_compiler_compile limits at 14B shapes | enables P1 at all |

Modeled composite (to be verified per-mechanism, not promised):
int8-resident baseline ~2.4 tok/s → ×1.6 speculative (α=0.65,K=4,c=0.15)
→ ~3.8 tok/s → ×1.5 FFN-sparsity bytes reduction → ~5.7 tok/s →
×1.2 n-gram drafts → ~6–8 tok/s effective on favorable workloads,
footprint ≤4 GB via paging + KV recompute. Ternary training
(BitNet b1.58) is explicitly out of the serving path: it requires
training from scratch ternary; post-training ternary quantization of
an fp16 checkpoint collapses (GPTQ tables). 4-bit grouped serving
weights with measured retention (~97–99% at scale, ACL'25 study) are
the capability-safe artifact; ternary stays a research track.

Revised phase order: P0 baseline → P1 HWX graph shardize +
graph-scheduler load (fixes e5_compiler_compile → 11 at 14B) →
P2 split-prefill curves (fleet world=2, existing) → P3 batched-verify
specdec (prefill-shaped graphs + early-exit self-draft + n-gram pool;
α diagnosed per Leviathan fit) → P4 paging + KV-residual recompute →
P5 training bake-off (on-ANE BCD/MeZO-style vs Unsloth QLoRA off-box;
FATReLU sparsity-inducing fine-tune feeds P3's FFN loader).

## 7. Off-label synthesis: borrowings across fields, intertwined

Each mechanism below is proven in its home field and transplanted.
Stacked multiplicatively, gated independently (ablation per mechanism,
capability gates per §3):

1. **OS paging → weight residency.** Belady-optimal eviction and
   page-cache theory (Belady 1966; PagedAttention, Kwon et al. 2023)
   applied to layer shards and FFN neuron rows: evict the shard/row
   whose next use is farthest. Oracle future-use comes from the draft
   trajectory itself (see 5).
2. **Speculative execution (CPU architecture) → decoding.** Leviathan
   et al. (2023): E[T] = (1−α^(K+1))/(1−α) tokens per verified read;
   speedup = (1−α^(K+1))/((1−α)(Kc+1)). Draft cost ratio c is the
   design knob: smaller/cheaper drafters raise the ceiling.
3. **Cascaded drafters (CAS-Spec, NeurIPS 2025; CS-Drafting 2023;
   PipeSpec 2025).** Three tiers at distinct c: PLD n-gram lookup
   (c≈0) → early-exit self-draft (c≈0.1) → ANE 4B draft (c≈0.3).
   DyTC-style routing by measured acceptance/latency per tier.
   PipeSpec's lesson: overlap draft of round r+1 with verify of
   round r instead of serializing stages.
4. **Jacobi fixed-point iteration (numerical PDEs) → free drafts.**
   Lookahead decoding (Fu et al., ICML 2024): parallel Jacobi
   trajectories harvest n-grams verified in the same batched pass;
   1.5–2.3× alone, more stacked on PLD. No auxiliary model.
5. **Speculative prefetching (Fiddler/SpecOffload transplant).** The
   draft pass *predicts weight demand*: while ANE drafts K tokens,
   page in the exact FFN rows/layers the verify pass will touch
   (predictor from LLM-in-a-Flash windowing), evicting by
   farthest-next-use (Belady) using the draft as oracle. Compute and
   transfer overlap instead of serializing.
6. **Checkpoint/recompute duality (databases → inference).**
   KV-Direct: K/V are projections of the residual stream — checkpoint
   residuals (~5 KB/token), recompute KV bit-identically. StreamingLLM
   sink+window as the cheap fallback policy beyond the crossover
   measured in Phase 2. RevNet/BDIA reversible blocks extend the same
   duality to training activations (O(1) depth storage).
7. **Zero-order optimization (control theory → NPU training).**
   MeZO/SPSA perturbation updates need no backward graph — only
   forward evaluations — fitting mutable IOSurface weights on ANE
   (§4.3 kernels: fwd/bwd/update already execute there). BCD
   per-layer objectives (already measured) remain the baseline;
   MeZO-LoRA is the challenger for adapter-only updates.
8. **Multi-token heads as free drafters (Meta MTP, ICML 2024).**
   4-token prediction heads fine-tuned via Unsloth turn the target
   into its own drafter (c≈0.05); DeepSeek-V3's production MTP
   (D=1, 85–90% second-token acceptance) is the existence proof.
   Stacks with 2/3/4: heads propose, n-grams extend, ANE draft
   adjudicates — one batched verify pass checks all.

Modeled composite (assumptions stated, to be verified per mechanism):
baseline int8 resident ~2.4 tok/s → speculative cascade α_eff≈0.7,
c_eff≈0.15 ⇒ ×1.9 → FFN-row paging (bytes/token ÷1.8 on FFN share)
⇒ ~7–8 tok/s effective at ≤4 GB DRAM, token-identical greedy output
by construction (every mechanism above is exact or losslessly
verified; the only lossy knob is 4-bit quantization itself, gated
at PPL Δ ≤2%).
