# MEGAPLAN 14B — The 14B Brain Across ANE + Metal GPU, Simultaneously

**Run a 14B model on your own silicon stack, in `.cy`, across both chips at once — and prove every token.**

Status: Phase 0 grounded · n983 unblocked · 0x12 recovery in `ensure()` · 2026-12-15
Built with: `coyote-apple` (`.cy`) only. Zero Python, zero MLX, zero
CoreML wrappers, zero external runtimes. `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first; `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
Companions: `docs/SPEC14B.md` (measured blockers/evidence),
`docs/MEGAPLAN-14B-SPLIT.md` (the Bad Apple split-brain oracle shape —
retired as target by this plan; kept as reference measurements).

---

## 0. Executive summary

A 14B decoder (`gen_qwen14` → `.cy` organism, per-layer `shardize`d
under the measured 3,284-op ANE ceiling) executing **resident on the
ANE through the graph scheduler** (`compile_graph` → own-emitter HWX →
`GraphRuntime`), with:

- **simultaneous ANE+Metal execution** (Phase 2): both ranks resident
  and live at the same time — ANE `fn` owns the O(1)-intensity linear
  projections, Metal `gpu fn` owns quadratic long-context attention,
  overlapped over `ranknode`/`fleet`/`serve` (simultaneity = prefill
  pipelining + draft/verify overlap + batched sequences; the
  intra-token dependency chain itself stays sequential, §5 Phase 2);
- **batched speculative decoding** (Phase 3): a vocabulary-matched 4B
  `.cy` draft proposes `K` tokens, the 14B target verifies all `K+1`
  positions in **one** T-batched pass — lossless by construction;
- **sub-4 GB footprint at 8K context** (Phase 4): NVMe layer paging
  overlapped with compute (FlexGen block schedule) + reversible KV
  residual recomputation (`rev fn`): store residuals, recompute K/V
  on demand — KV rollback is a compiler-derived inverse, not a copy;
- **on-chip ANE training** (Phase 5): block-coordinate / zeroth-order
  fine-tuning on the same resident substrate (mutable weight surfaces,
  in-place update), gated against the QLoRA baseline.

Every phase ships a fail-closed harness pinning measured numbers
(tok/s, peak RSS, acceptance α, PPL, token equality). A phase whose
gate fails does not proceed; it gets fixed or the plan records why.

---

## 1. The claim

> **The `.cy` organism executed on ANE+Metal is token-identical to the
> CPU f32 reference of the same graph — and every claim re-derives offline.**

Formally, for greedy decode:

```
tokens:   argmax_substrate(x_≤t) = argmax_cpu(x_≤t)   for ≥99% of 256 tokens (P1 gate)
specdec:  output distribution ≡ target distribution  (lossless, rejection sampling)
rewind:   KV_rollback(rev) ∘ KV_extend = KV        (max|Δ| = 0, revcheck)
paging:   tokens(RSS≤4GB, 8K ctx) = tokens(resident) (bit-identical greedy)
training: |PPL_substrate − PPL_QLoRA| / PPL_QLoRA ≤ 2%, bench Δ ≤ 1 pt
```

The certificate binds: source `.cy` hash, checkpoint hash, shard
manifests (ops/shard, hashes), seam/parity metrics, token tape,
specdec rounds (α, K, accept/reject decisions), peak-RSS trace,
training-vs-baseline deltas, and the offline re-derivation recipe.

---

## 2. Language & substrate rules (non-negotiable)

1. **100% `.cy` implementation** on native strata:
   - `fn` — ANE-resident compute (linear projections, norms, FFN).
   - `gpu fn` — Metal compute (long-context attention).
   - `host fn` — organism control (scheduling, paging, tape).
   - `rev fn` / `rev host fn` — exact reversible KV rollback and
     residual-recompute kernels (compiler-derived inverses, Anastasis).
   - `mesh fn` / `ranknode` / `serve` — multi-rank dispatch
     (Phase 2 split, Phase 3 draft→verify choreography).
2. **Zero Python, zero MLX, zero CoreML wrappers, zero external
   runtimes** in any execution path. Apple-compiler routes
   (`e5_compiler_compile` via `Pipeline::open`/`Decoder::open_dir`,
   `coremlc`, ANEC) are **excluded** — measured rejecting 14B shapes
   (rc 11) and incompatible with rule 1. The resident path is the
   graph scheduler: `shardize` (MIL emit) → `compile_graph` (own HWX
   emitters) → `GraphRuntime` (`EspressoProgram::load_precompiled`).
   `Decoder::push`/`rewind` *semantics* (embedding slot, rope-at-pos,
   mask rows) are the template, re-expressed on `GraphRuntime` state
   binds — not imported as an e5 compile path. `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first; `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
3. **Existing substrate only:** `shardize`, `ane_pipeline` (chaining
   semantics), `GraphRuntime`, `specdec`, `oracle`, `diffprobe`,
   `ranknode`/`lane_forward`, `gen_qwen14`, `gen_brain`/`train_l{l}`.
   No new runtime is invented by this plan.

Hard lessons already measured (do not re-derive):

- ANE plan ceiling 3,164–3,284 ops/shard (`ANE_WHITEPAPER` §5.2);
  int8 + 1 layer/shard is the proven envelope.
- Residency is the speedup: one `execute_sync`/token = 31 ms/tok
  (0.6B resident) vs ~48 s/tok per-op dispatch (`ANE_WHITEPAPER` §5.1).
- Template regimes are shape laws: conv1x1-dynamic rejects Cin<32
  (`MIL_SPEC_WHITEPAPER` §9.1); pad contraction dims by construction.
- Layout is physics: channel-planar surfaces, stride-32 addressing;
  staging maps by logical row-major index (`stage_tensor` fix).
- The fp16 sigmoid trap: Horner-poly `silu` >1024 corrupts in fp16
  (σ(6)→−8.83); collapse to real `sigmoid` op (`ANE_WHITEPAPER` §5.4).
- Scheduler placement is measured, never assumed: CoreML places skinny
  graphs 100% on CPU (§9.3) — own-emitter HWX executes on ANE by
  construction; placement audits ship with every shard.

---

## 3. Phase 0 — Whitepaper & literature grounding (done)

Exact formulations extracted; each maps to a phase gate in §5.

### 3.1 Split execution (Phases 1–2)

- **Splitwise** (Patel et al., ISCA 2024): disaggregate prefill
  (compute-bound) from decode (bandwidth-bound); TTFT and TPOT are
  separate optimizations with separate hardware.
- **DistServe** (Zhong et al., OSDI 2024): disaggregated serving —
  prefill/decodeGoodput-optimal placement, SLO-aware routing.
- **MacPaw ANE+GPU measurements** (via `SPEC14B` §1.2): tree-speculative
  ANE decode 138.9 tok/s vs 32.2 plain (per-call overhead dominates
  T=1 decode); split prefill (ANE layers ∥ GPU) 2,630 tok/s ≈ sum of
  units; split *execution* (ANE linears + GPU attention) wins from
  ~8K context because ANE attention cost grows superlinearly in KV
  bytes while weight reads stay flat. → Phase 2 crossover experiment
  is measured, not assumed: sweep 512→8K, find our crossover.

### 3.2 Batched speculative decoding (Phase 3)

Leviathan et al. (ICML 2023), verified against the paper text:

- Acceptance per position `β = Σ_x min(p(x), q(x)) = 1 − D_LK(p,q)`;
  mean acceptance `α = E[β]` (model+task property, hardware-free).
- Expected tokens per round (draft length γ≡K):

  ```
  E[tokens] = (1 − α^(K+1)) / (1 − α)          (Eq. 1, capped geometric)
  ```

- Wall-clock speedup with draft-cost ratio `c` (Thm 3.8):

  ```
  speedup = (1 − α^(K+1)) / ((1 − α)(K·c + 1))
  ```

  Speedup requires `α > c`; optimal `K` is found numerically per
  measured `(α, c)` (flat near optimum; K∈{2,4,6,8} sweep in Phase 3
  must fit the Leviathan curve with fitted α, c — a worse fit than
  the formula is a bug report, not a result).
- Losslessness: rejection sampling `accept w.p. min(1, q(x)/p(x))`,
  else resample `norm(max(0, q−p))` — output ≡ target distribution.
  Greedy verify (argmax match) is the T=0 special case `specdec`
  implements; stochastic mode needs `Decoder::logits()`-equivalent
  per-token probabilities from the substrate.
- Chen et al. (2023): same acceptance structure, speculative *sampling*
  formulation; single-pass verification of all `K+1` positions.

### 3.3 Memory, paging, reversible KV (Phase 4)

- **FlexGen** (Sheng et al., ICML 2023): placement is a linear program —
  fractions `(w_g,w_c,w_d)`, `(h_g,h_c,h_d)`, `(c_g,c_c,c_d)` for
  weights/activations/KV over GPU/CPU/disk, each triple summing to 1,
  minimizing `T/bls` subject to per-device peak constraints
  (`home + working < capacity` at prefill and decode peaks).
  Timing model: `T = l·T_pre + (n−1)·l·T_gen`,
  `T_phase = max(CPU↔GPU, disk↔CPU, compute)` per layer — perfect
  overlap is the design goal (prefetch layer j+1 while computing j).
  Byte accounting (fp16): weights `l(8h₁² + 4h₁h₂)`; KV peak
  `4·bls·l·h₁·(s+n)`. For Qwen3-14B GQA (L=40, nkv=8, dh=128, fp16):
  KV/token = `2·L·nkv·dh·2B = 163,840 B` — at 8K context ≈ 1.34 GB
  for one sequence before weights. This is why Phase 4 exists.
- **StreamingLLM / H2O / Quest**: bounded-window attention (sink +
  rolling window) as lossy-but-stable fallback; quality-gated by PPL.
- **KV-Direct / residual recomputation**: K/V are deterministic
  functions of the residual stream — checkpoint residuals
  (~`d·2B`/token fp16 = 10 KB) and recompute K/V on demand
  bit-identically, vs ~160 KB/token stored. In `.cy` this is a
  `rev fn`: forward computes K/V from residual; inverse (rewind)
  restores cache state with `max|Δ| = 0` (`revcheck`), zero
  checkpoint bloat beyond the residual rows themselves.
- **RevNet / BDIA** (Gomez et al. 2017): reversible blocks reconstruct
  activations exactly — activation storage O(1) in depth; the training
  analogue used in Phase 5's memory accounting.

### 3.4 On-chip training without autograd bloat (Phase 5)

- **MeZO** (Malladi et al., NeurIPS 2023): zeroth-order fine-tuning —
  gradient estimate `ĝ = ((L(θ+εz) − L(θ−εz)) / 2ε) · z`, `z∼N(0,I)`;
  memory is θ plus two scalars (no activations, no backprop buffers),
  matching QLoRA-class PPL within ~1% on standard suites at full-FT
  quality for the tasks measured. On ANE: forward kernels + in-place
  update on mutable `SharedSurface` weights (the `mil_infer` §4.3
  machinery: fwd/bwd/update already execute on-engine).
- **BCD precedent** (in-stack, `ANE_WHITEPAPER` §5.3): per-layer
  objectives + head beat joint emit (superlinear wall measured);
  epoch-0 parity bit-identical to CPU.

### 3.5 Measured in-stack evidence (Phase 0 receipts)

| Receipt | Value |
|---|---|
| 14B layer parity (D=5120, FF=17408) | ANE corr 0.999956, max\|Δ\| 0.0144 (`SPEC14B` §5) |
| Full 40-layer single-token chain (streamed) | top-1 9640 ≡ CPU, hidden corr 0.999999 |
| 1,092-node layer (D=2560), 2 steps | **verified this plan's kickoff: rc=0, cold 975 loads/step0, warm 850** (§4) |
| Resident 0.6B decode token-identical | 31 ms/tok, one dispatch (`ANE_WHITEPAPER` §5.1) |
| Op ceiling | 3,164–3,284 ops/shard (bisected) |

---

## 4. Immediate unblock: n983_v836 / 0x12 (diagnosed & verified)

**Root cause.** Node 983 of the 1,092-node CY4B layer graph is the
FFN `sigmoid` (ext `v836`, `n=5120`). Before commit `6afdc02`, that
op lowered to an ANE LUT/skeleton program at extent 5120 — past the
skeleton extent (≤1024) — and `aned` rejected the load (0x12 family).
The fix is already in-tree: `graph.rs:766` routes `sigmoid` with
`elems > 1024` to `HostOp::Sigmoid` (virtual external, no ANE program
to load). This is the §5.4 fp16-sigmoid trap's sibling: extent, not
precision, is the killer.

**Verification (this kickoff, `milc ane run --emit-hwx --steps 2` on
shardized CY4B `l0`, D=2560):**

```
graph run: 1092 nodes, 975 loads, ensure 3.3s, eval 1.3s, total 4.7s (live_surf=388)
step 0: 4.67s
graph run: 1092 nodes, 850 loads, ensure 3.1s, eval 0.19s, total 3.28s (live_surf=422)
step 1: 3.28s        rc=0   (cold and warm-cache runs both pass)
```

Plan inspection confirms node 983 = `Host(Sigmoid{n:5120, ext:v836})`,
consumed by n984 `v837` — no macho is ever loaded for it.

**0x12 transient recovery (`load_node`/`ensure()`, fixed):** deep in
a ~1k-program load sequence, aned intermittently rejects loads with
code 0x12 under drain/quota pressure (same family as 0x17 "no
memory"). `ensure()` previously matched only
`no ANE resources`/`no memory`/`resource`/`0x17` as retryable, so a
0x12 died instantly at whichever node load hit the pressure (the
n983-class presentation). Fix applied in `graph.rs`: `0x12` joins the
resource matcher → LRU evict + retry, then the existing drain-backoff
(10 s, fail-closed `Err` after). Verified: 2-step stateful execution
cold + warm, rc=0, before and after.

**Residual risk recorded (driver design constraint, Phase 1):**
`aned` retains a patched copy of every precompiled program in a
SIP-locked Data-Vault cache (`espresso.rs` Drop comment;
`purgeCompiledModel:` observably weak). Measured this kickoff
(`diag14`, CY4B l0, 975 loads/session):

| Configuration | Avail loss |
|---|---|
| 1 session × 2 steps (milc, purge-on) | ~460 MiB |
| 2 sessions × 2 steps, one process (purge-on) | 966 MiB (~483/session) |
| 2 sessions, purge-before-unload order | 832 MiB (marginal gain) |
| 2 sessions, `ESP_KEEP_CACHE=1` | **263 MiB total** (cache hits on reuse) |
| `ESP_PERF_MASK=0` | entitlement reject `underlying=0x17` at first load — patcher mandatory, mask stays `0x7f` |
| `ESP_CLIENT=new` | `_ANEClient connection nil` — per-program client path currently broken, do not use |

Binding driver rules for Phase 1: **one long-lived process**;
`ESP_KEEP_CACHE=1`; fixed emit-dir paths per layer with machos kept
across tokens (warm plan + cache hits); never per-token re-emit into
fresh dirs. First-token cache write for 40 layers is the disk budget
to measure (4B scaling: ≤263 MiB/layer first-touch) — streamed
shardize keeps the *file* transient at one layer while the cache
accumulates monotonically. No 160-session design survives contact
with this table.

---

## 5. Phased execution plan

Every phase: deliverable in `.cy` (+ substrate calls), fail-closed
harness with measured numbers, Accept line. Non-zero exit = phase not
done.

### Phase 1 — 14B `.cy` organism & resident ANE sharding

- Generate the 14B organism natively (`gen_qwen14` path → `.cy`,
  dequantize-on-load integer/int8 surfaces), `shardize` per layer
  under the 3,284-op ceiling (1309-node 14B layers measured:
  compile ~12 s/layer, zero Apple compilation).
- Resident decode in **one process**: 40 layer `GraphRuntime`s
  streamed by `host fn` control — compile/cache plans per layer
  (warm plan reuse), KV state binds persistent across steps
  (`read_state`/`write_state` routes, `SPEC14B` §5), machos reused
  across tokens (no per-token re-emit; §4 cache constraint).
- Driver rules from §4 measurements: `ESP_KEEP_CACHE=1`, fixed
  emit-dir path per layer, machos kept for the whole run; first-token
  aned-cache growth measured per layer against the disk budget
  before tokens 2–4 proceed.
- First measure: per-session vs per-load avail loss (§4) → driver shape.

**Accept:** ≥99% greedy agreement vs CPU reference over 256 tokens
(first 4-token smoke from 151643 vs `[151643, 2, 2753, 2753, 2753]`);
per-shard ops ≤3,284; tok/s + peak RSS recorded. `revcheck` on KV
rewind: `max|Δ| = 0`.

### Phase 2 — `--world 2` simultaneous ANE + Metal GPU brain

- Two local ranks in `.cy`, **both resident and live simultaneously**:
  ANE rank owns linear projections (O(1) intensity: matvecs, FFN);
  Metal rank owns long-context attention (quadratic in KV bytes) —
  `ranknode`/`lane_forward` hidden handoff, `mesh fn` dispatch,
  `serve` choreography.
- Simultaneity, honestly scoped: intra-token layer order is a
  dependency chain and stays sequential; overlap lives between chunks
  (prefill: Metal attention on chunk k while ANE projections run
  chunk k+1), between draft and verify (Phase 3), and across batched
  sequences. The Phase-2 measurement proves overlap actually happens
  (rank timelines, not just totals).
- Sweep context 512→8K: TTFT (prefill, compute-bound — Splitwise
  disaggregation) and decode curves; locate *our* ANE↔Metal crossover
  (MacPaw precedent: ~8K on their stack — measure ours).

**Accept:** crossover curve recorded (no gate — measurement phase);
token identity vs Phase-1 resident path at every context length;
split beats resident-only TTFT above the measured crossover.

### Phase 3 — Batched T-dimension speculative decoding (ANE draft → 14B ANE+GPU verify)

- Upgrade `specdec`: prefill-shaped shard emission (`shardize`
  T-canonicalization: T=K+1 inputs, causal mask over T×S) + batched
  push in the decoder; one verification pass scores all K draft
  positions (Leviathan §3.2 single-pass verify).
- Pair vocabulary-matched draft (4B `.cy`, vocab 151936) → target
  (14B), deduped training on the same tokenizer.
- Sweep K∈{2,4,6,8}: fit α (measured acceptance), c (measured cost
  ratio); compare measured speedup to
  `(1−α^(K+1))/((1−α)(Kc+1))` — fit residuals reported, not hidden.

**Accept:** lossless=true (greedy argmax verify; stochastic mode via
per-token probabilities, distribution-identical by construction);
measured speedup within fitting tolerance of the Leviathan curve;
α diagnosed if <0.4 (logit divergence / T alignment / KV offset via
`position()`+rewind audit).

### Phase 4 — Sub-4 GB at 8K: NVMe paging + reversible KV recompute

- FlexGen placement LP over (ANE SRAM/surfaces, unified DRAM, NVMe):
  weights paged per layer-shard with double-buffer overlap —
  prefetch layer j+1 while layer j computes (FlexGen block schedule,
  §3.3 timing model `T_phase = max(transfer, compute)`).
- KV via `rev fn` residual checkpointing: store token ids + residual
  rows (~10 KB/token fp16), recompute K/V on demand; rewind =
  compiler-derived inverse (`revcheck max|Δ|=0`), zero bloat.
- StreamingLLM window as measured fallback (sink+window), PPL-gated.

**Accept:** peak RSS ≤4 GB at 8K context **and** token identity vs
Phase-1 resident run; tok/s reported; KV bytes/token measured vs the
163,840 B fp16 theoretical (§3.3).

### Phase 5 — On-chip ANE training vs QLoRA bake-off

- BCD arm: existing `gen_brain`/`train_l{l}` per-layer objectives on
  resident ANE graphs (epoch-0 parity bit-identical precedent).
- MeZO arm: SPSA zeroth-order on mutable surfaces — fwd(+εz)/fwd(−εz)/
  in-place update, memory = θ + scalars (no autograd graph).
- QLoRA arm: off-box CUDA baseline (≥24 GB VRAM class hardware);
  protocol + memory math recorded here, run where hardware exists.
  On this 16 GB Air the arm is recorded hardware-blocked with exact
  requirements — not faked.

**Accept:** PPL Δ ≤2% and mini-benchmark Δ ≤1 pt vs QLoRA baseline
for the winning on-chip arm; loser rejected with numbers attached.

---

## 6. The proof stack

Every phase must pass all applicable rows; harness exits non-zero
on any failure (`tests/prove14b*.sh`, Anastasis pattern):

| Verb | Claim |
|---|---|
| `check` | `.cy` typechecks; shard specs within op ceiling |
| `parity` | ANE/GPU vs CPU f32: corr + max\|Δ\| pinned (layer ≥0.9999 class) |
| `tokens` | greedy agreement ≥99% / 256 tokens (`oracle`/`diffprobe`) |
| `revcheck` | KV rewind/recompute: `max\|Δ| = 0.000000` |
| `specdec` | lossless=true; speedup fits Leviathan curve (α, c fitted) |
| `plan` | ops/shard ≤3,284; placement audited (no silent CPU fallback) |
| `rss` | peak DRAM ≤4 GB @8K (Phase 4), traced, not estimated |
| `train` | PPL/bench deltas vs QLoRA pinned (Phase 5) |
| `certify` | one run certificate binds all of the above |
| `verify` | certificate re-derives offline (hashes + tape replay) |

---

## 7. Metrics / definition of done

1. **Exactness:** parity corr/max|Δ| at declared bounds; `revcheck`
   exactly 0. No silent rounding drift anywhere in the path.
2. **Agreement:** ≥99% greedy / 256 tokens (Phase 1), lossless
   speculative output (Phase 3), token identity under paging (Phase 4).
3. **Ceiling discipline:** every ANE program ≤3,284 ops; every shard
   plan-builds on `cpuAndNeuralEngine` or is rejected loudly.
4. **Footprint:** ≤4 GB peak RSS @8K (Phase 4), measured by trace.
5. **Speed, fitted:** specdec speedup reported against the Leviathan
   prediction with fitted (α, c) — residuals published.
6. **Training parity:** PPL Δ ≤2%, bench Δ ≤1 pt vs QLoRA (Phase 5).
7. **Reproducibility:** same `.cy` + checkpoint ⇒ same shard hashes,
   same tokens, offline. `verify` needs no network and no ANE.

---

## 8. Repo layout

```
coyote-apple/
  docs/
    MEGAPLAN_14B.md          this plan
    SPEC14B.md               measured blockers & evidence base
    MEGAPLAN-14B-SPLIT.md    retired split-brain oracle plan (reference)
  models/ (or cy4b/)
    qwen14.cy                generated 14B organism (gen_qwen14)
    qwen4b_draft.cy          vocabulary-matched 4B draft (Phase 3)
  src/                       .cy organisms + host control (this plan's code)
  tests/
    prove14b_p1.sh           parity + agreement + ceiling gates
    prove14b_p3.sh           specdec lossless + Leviathan fit
    prove14b_p4.sh           RSS ≤4GB @8K + token identity
    prove14b_p5.sh           training bake-off gates
  manifests/
    megplan14b-pins.json     source/checkpoint/shard hashes per phase
```

Artifacts (never in git): checkpoints, shard dirs, macho caches,
run tapes/certificates. `/tmp` is not durable — node homes are.

---

## 9. Non-goals

- **Apple-compiler paths** (`e5_compiler_compile`, ANEC, `coremlc`,
  CoreML frontend) and **MLX runtime** — excluded by §2, permanently
  for this plan. (The Bad Apple split-brain remains a verified oracle
  measurement, not this plan's execution path.)
- **Per-token/per-layer re-emit serving** — kept only as parity probe.
- **Encrypted cognition** — not claimed; state queries only, if ever.
- **Product surface** — daemon/UX belongs to Bad Apple; this plan is
  substrate.

---

## 10. Immediate next actions

1. ✅ n983_v836 diagnosed (host-sigmoid route, §4); 2-step stateful
   `GraphRuntime` execution verified cold + warm (rc=0); `0x12` joins
   the `ensure()` retry matcher (transient recovery, fail-closed).
2. ✅ Per-session cache-loss experiment done (§4 table):
   `ESP_KEEP_CACHE=1` + fixed emit paths + machos kept is the Phase-1
   driver shape; first-token cache growth measured per layer.
3. Phase 1: regenerate 14B `.cy` + shardize all layers (streamed,
   delete-as-you-go under disk budget), resident single-process
   greedy: 4-token smoke ([151643, 2, 2753, 2753, 2753] target),
   then 256-token ≥99% gate.
4. Phase 2 crossover sweep; Phase 3 T-batched `specdec`; Phase 4
   paging+recompute; Phase 5 bake-off — each behind its harness.

*Decompose the model, recombine the result, lose nothing at the join —
and prove it, offline, every token.*
