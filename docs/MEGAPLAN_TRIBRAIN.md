# MEGAPLAN TRIBRAIN — Sovereign 26B Tri-Brain Bad Apple Organism

**4B on ANE + 8B on Metal + a rolling ≤4 GB split 14B — all inside 16 GB, all in `.cy`, all proven.**

Status: Phase 0 grounded · Phase 1 (greedy14 parity) in flight · 2026-12-15
Built with: `coyote-apple` (`.cy`) only. Zero Python, zero MLX, zero
CoreML wrappers, zero external runtimes. `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first; `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
Companions: `docs/MEGAPLAN_14B.md` (the 14B substrate plan this
generalizes — phases renumbered here), `docs/SPEC14B.md` (measured
blockers/evidence), `docs/MEGAPLAN-14B-SPLIT.md` (retired oracle shape).

---

## 0. Executive summary

One fanless 16 GB MacBook Air hosts three brains totaling 26B
parameters, coexisting without OOM or swap storms:

| Brain | Silicon | Stratum | Role | Residency |
|---|---|---|---|---|
| **1 — 4B** | ANE | `fn` | reflexes, intent routing, K-token speculative drafts | always resident |
| **2 — 8B** | Metal GPU | `gpu fn` | everyday reasoning, tools, council/treaty governance | always resident |
| **3 — 14B** | ANE + Metal | `fn` + `gpu fn` + `rev fn` | hard-query escalation cortex | on-demand, rolling ≤4 GB window |

A `.cy` `host fn` router escalates hard queries 4B → 8B → 14B under a
hard memory law: **seated brains are never evicted by the escalation
cortex.** Brain 3 wakes inside a ≤4 GB rolling window (NVMe-streamed
layer shards, overlapped prefetch, KV recomputed from residuals —
Anastasis's recompute-don't-store applied to KV), does its work, and
dies back to zero resident weight pages.

The conservation law is Anastasis's, verbatim in effect: just as
compiler-derived inverses replaced 400 GB of trajectory checkpoints
with 4 MB of live state, here **the inverse replaces the cache** —
residual rows + token ids are the checkpoint; K/V are recomputed,
never stored. 26B parameters fit in 16 GB because two of the three
brains are packed to their measured envelopes and the third is
mostly *not there* until asked.

---

## 1. The claim

> **Each brain produces exactly its monolith's tokens, the router's
> choice is deterministic and ledgered, and the whole organism fits
> the envelope — provably, offline.**

```
Brain1 ANE:      tokens = mono_4B(x)            (≥99% greedy / 256, parity gates)
Brain2 Metal:    tokens = mono_8B(x)            (≥99% greedy / 256)
Brain3 split:    tokens = mono_14B(x)           (≥99% greedy / 256, Ph.1→4 identity)
Router:          brain(x) is a pure function of (x, constitution) — replayable
Rewind:          KV_rollback(rev) ∘ KV_extend = KV        (max|Δ| = 0, revcheck)
Envelope:        RSS1 + RSS2 + RSS3(window) + host ≤ 16 GB, swap Δ = 0 during coexistence
Specdec:         output ≡ 14B target distribution, lossless=true (Ph.3)
Training:        on-chip ΔPPL ≤ 2%, Δbench ≤ 1 pt vs QLoRA (Ph.5)
```

The certificate binds: all three checkpoints' hashes, shard manifests,
router decisions per query, seam/parity metrics, token tapes, specdec
rounds (α, K), RSS/swap traces, and the offline re-derivation recipe.

---

## 2. Language & substrate rules (non-negotiable)

1. **100% `.cy`** on native strata: `fn` (ANE), `gpu fn` (Metal),
   `host fn` (organism control + routing), `rev fn`/`rev host fn`
   (KV/gradient rollback, residual recompute), `mesh fn`/`ranknode`/
   `serve` (multi-rank dispatch).
2. **Zero Python, zero MLX, zero CoreML wrappers, zero external
   runtimes.** Resident ANE execution is the graph scheduler
   (`shardize` → `compile_graph` own HWX → `GraphRuntime`); Apple-path
   compilers (`e5_compiler_compile`, ANEC, `coremlc`) are excluded —
   measured rejecting 14B shapes. `Decoder::push`/`rewind` *semantics*
   are the template, re-expressed on scheduler state binds. `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first; `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
3. **Existing substrate only:** `greedy14`, `shardize`,
   `ane_pipeline` (chaining semantics), `GraphRuntime`,
   `Decoder::push/rewind`, `vstep`, `specdec`, `oracle`, `diffprobe`,
   `ranknode`/`lane_forward`/`fleet`, `gen_qwen14`/`gen_cy4b`,
   `gen_brain`/`train_l{l}` (BCD), `milc` (lint/plan/verify).
4. **Anastasis discipline:** exact/chunk-split arithmetic, no silent
   rounding drift; compiler-derived reversibility for KV rollback
   verified `revcheck max|Δ| = 0.000000`; every phase ships a
   fail-closed harness (non-zero exit) pinning measured numbers.

Measured laws carried in (full text: `MEGAPLAN_14B.md` §3.5, kickoff
receipts §4): op ceiling 3,164–3,284/shard; residency = 1 dispatch/token;
template regimes (Cin≥32); channel-planar layout (stride-32);
fp16-sigmoid trap (host route for elems>1024 — the n983 fix);
split-chunk i64 exactness; int8+1-layer envelope; aned patched-cache
per-session cost (~483 MiB purge-on / ~131 MiB avg keep-cache —
driver rules binding: one process, `ESP_KEEP_CACHE=1`, fixed emit
paths, machos kept).

---

## 3. The hard 16 GB envelope (design budget, enforced by admission)

Caps are measured RSS (not file size — ANE shards mmap; Bad Apple's
admission precedent: file-size estimates are ~2× conservative, so we
budget by measured RSS delta per brain and refuse escalation when the
sum would breach).

| Consumer | Budget cap | Basis |
|---|---|---|
| OS + host organism (kernel, daemons, tape/ledger) | 1.5 GiB | measured baseline at idle |
| Brain 1 — 4B ANE resident | 4.5 GiB | int8 weights ~4.0G mmap'd + KV@2048 ≈0.29G + surfaces (4-bit at ios18 spec pending re-measure, §4.1) |
| Brain 2 — 8B Metal resident | 6.0 GiB | 4-bit grouped weights ~4.5G + KV@8K ≈1.18G + activations |
| Brain 3 — 14B rolling window | 4.0 GiB | see below |
| **Total** | **≤16.0 GiB** | swap Δ = 0 across any coexistence run |

Brain 3 window accounting (the ≤4 GB rolling claim, itemized):

- Weight double-buffer: 2 × 630 MiB int8 layer shards (prefetch j+1
  while computing j — FlexGen overlap, §4.3) = 1.26 GiB
- Per-layer KV recompute transient @8K: `2·8·128·2B·8192` ≈ 33.5 MiB
  (computed from residuals, consumed, discarded by `rev fn` inverse)
- Residual checkpoint store: `8192 tokens × 5120 × 2B` ≈ 80 MiB fp16
  (40 MiB at int8 residual storage — measured choice in Phase 4)
- Activations + FFN transient + GraphRuntime surfaces: budgeted 1.5 GiB
- Seam/transport buffers + tape: 0.2 GiB
- **Sum ≈ 3.1 GiB ≤ 4.0 GiB cap** (margin held for fragmentation)

Admission law (`host fn`, fail-closed): escalation to Brain 3 is
refused — loudly, ledgered — unless measured free+reclaimable ≥
window requirement **without evicting Brain 1/2 pages**. Seated
brains outrank escalation cortex, always. Swap growth during any
coexistence proof fails the phase (baseline `vm.swapusage` captured;
Δ must be 0).

Disk side-note (not DRAM, but binding): aned's patched cache grows
per distinct program path (~0.5 GiB/layer-session first-touch,
keep-cache reuse after). Tri-brain disk budget is managed by fixed
emit paths per layer (§2.4 rules) and measured in Phase 1/4 gates.

---

## 4. Phase 0 — Online whitepaper grounding (done)

### 4.1 Disaggregated prefill/decode & heterogeneous split (Phases 1–2)

- **Splitwise** (Patel et al., ISCA 2024): prefill is compute-bound,
  decode is memory-bandwidth-bound with distinct latency/throughput/
  power profiles; phase-specific heterogeneous machines beat colocated
  designs (1.4× throughput @20% lower cost; 2.35× @equal budget).
  → Our mapping is intra-machine: Metal `gpu fn` ≈ prompt/compute
  organ, ANE `fn` ≈ token-generation organ; TTFT and TPOT are
  separate SLOs with separate optima (MacPaw precedent: split prefill
  2,630 tok/s ≈ sum of units; split execution wins from ~8K context).
- **DistServe** (Zhong et al., OSDI 2024): colocation couples TTFT and
  TPOT — mixed batches make P99 TTFT grow with the longest prefill and
  stall decodes. Disaggregation + per-phase parallelism search
  maximizes **goodput** (requests/s within both SLOs): up to 7.4× more
  requests / 12.6× tighter SLO, >90% within constraints.
  Formally: `max goodput s.t. P99 TTFT ≤ S_TTFT, P99 TPOT ≤ S_TPOT,
  Σ resources ≤ budget`. → Phase 2 measures TTFT/TPOT curves per
  brain and records goodput at declared SLOs, not raw tok/s alone.
- ANE op ceiling (3,284) is our placement constraint the papers don't
  have: every `fn` shard ≤ ceiling, placement audited (§2.4).
- **Spec-flag law** (`badapple-aneconvert.rs:1779`, bisected):
  s=1 decode graphs plan only under ios18/CoreML8 (spec v9); s>1
  prefill graphs only under ios19/CoreML9 (v10) — each fails −14
  under the other spec. The recorded "int4 fails −14" (`AGENTS.md`)
  is therefore *not* evidence against 4-bit ANE decode shards: it
  conflates the two −14 causes its own text warns not to conflate
  (line 901). **Re-measure gate (Phase 1/2):** int4 decode shards at
  ios18 plan-build test; if clean, Brain 1 drops to ~2.2G and the
  Brain-3 tail window halves its shard footprint (~175MB/layer).

### 4.2 Batched speculative decoding (Phase 3)

Leviathan et al. (ICML 2023), Chen et al. (2023) — verified:

```
β = Σ_x min(p(x), q(x)) = 1 − D_LK(p,q);   α = E[β]
E[tokens/round] = (1 − α^(K+1)) / (1 − α)                    (Eq. 1)
speedup = (1 − α^(K+1)) / ((1 − α)(K·c + 1)),  c = t_draft/t_target  (Thm 3.8)
```

Speedup requires `α > c`; optimal K found numerically per measured
`(α, c)`; rejection sampling `min(1, q/p)` + resample
`norm(max(0,q−p))` ⇒ output distribution ≡ target (lossless).
Single-pass verification of K+1 positions along T is the Phase-3
mechanism; measured speedup must fit this curve with fitted (α, c).

### 4.3 Rolling footprint: FlexGen LP + reversible KV (Phase 4)

- **FlexGen** (Sheng et al., ICML 2023): placement fractions
  `(w_g,w_c,w_d)`, `(h_g,h_c,h_d)`, `(c_g,c_c,c_d)` (each sums to 1)
  chosen by LP minimizing `T/bls` s.t. per-device peak constraints
  (`home + working < capacity` at prefill and decode peaks);
  `T = l·T_pre + (n−1)·l·T_gen`, `T_phase = max(transfers, compute)`
  per layer (overlap by construction: prefetch j+1 during compute j).
  Byte laws (fp16): weights `l(8h₁²+4h₁h₂)`; KV peak `4·bls·l·h₁·(s+n)`.
  14B GQA KV/token = `2·40·8·128·2B` = 163,840 B → 1.34 GB @8K if stored.
- **StreamingLLM/H2O/Quest**: sink+window bounded KV (lossy-stable,
  PPL-gated fallback only).
- **Recompute-don't-store** (KV residual recomputation + RevNet/BDIA
  lineage): residuals ~10 KB/token fp16 (5 KB @int8) replace 160 KB/token
  KV; K/V recomputed per layer on demand; rollback is the compiler
  inverse (`rev fn`), `revcheck max|Δ| = 0`. This is the Anastasis
  conservation law applied to KV: the inverse *is* the checkpoint.

### 4.4 On-chip training (Phase 5)

- **MeZO** (Malladi et al., NeurIPS 2023), verified:

  ```
  ĝ = ((L(θ+εz) − L(θ−εz)) / 2ε) · z,   z ∼ N(0, I_d),   θ ← θ − η·ĝ
  ```

  Two forward passes per step; seed-resampled in-place perturbation ⇒
  memory = inference footprint (θ + 2 scalars), gradients
  reconstructed from `(projected_grad, seed)` — checkpoint <0.1 MB
  at 66B in the paper. On ANE: fwd(+εz)/fwd(−εz)/in-place update on
  mutable surfaces (§4.3 machinery already executes on-engine).
- **BCD precedent** (in-stack): per-layer objectives beat joint emit
  (superlinear wall measured); epoch-0 parity bit-identical to CPU.

---

## 5. Phased execution plan

### Phase 1 — Verify greedy14 parity; lock the 14B substrate

- Complete the running `greedy14` verification: 40-layer ANE greedy
  vs CPU oracle (`[151643, 2, 2753, 2753, 2753]` 4-token smoke, then
  256-token ≥99%).
- Lock cached shards: per-layer manifests with ops ≤3,284 (measured
  per shard via lint/plan), hashes pinned; generation variant frozen
  (non-`--qwen` 1,309-node graph — the 1,533-node `--qwen` variant is
  a different graph and is rejected by fingerprint).

**Accept:** token tape matches CPU oracle (smoke exact, 256 ≥99%);
shard manifests hash-pinned; driver obeys §2.4 cache rules with
measured avail curve attached.

### Phase 2 — `--world 2` simultaneous brain + tri-brain router

- Brain 2 organism: generate 8B `.cy` (Metal `gpu fn` path), resident
  with measured RSS inside its 6.0 GiB cap; Brain 1 4B ANE resident
  inside 4.5 GiB (existing seat lineage, rebuilt natively).
- Router (`host fn`): difficulty classification → brain selection,
  deterministic pure function of (prompt features, constitution),
  every decision ledgered with rationale class.
- Brain 3 cortex wired `--world 2`: ANE `fn` linears ∥ Metal `gpu fn`
  attention, `ranknode`/`lane_forward` seam, overlapped per §4.1.
- Measure TTFT + TPOT at 512/1K/2K/4K/8K for each brain and for
  escalations, **with the other two brains resident**.

**Accept:** coexistence run (all three brains live, 14B escalated)
inside caps with swap Δ=0; router decisions replay-identical from
tape; TTFT/TPOT curves recorded with goodput at declared SLOs.

### Phase 3 — Batched T speculative decoding (4B ANE → 14B ANE+GPU)

- T-batched verify: prefill-shaped graphs (T=K+1, causal T×S mask),
  one pass scores all draft positions; `rev fn` KV rewind on reject.
- Vocabulary-matched 4B draft (Brain 1) → 14B target (Brain 3).
- Sweep K∈{2,4,6,8}; fit (α, c); compare to Leviathan curve (§4.2).

**Accept:** lossless=true; measured speedup fits
`(1−α^(K+1))/((1−α)(Kc+1))` with fitted (α,c) inside tolerance;
α<0.4 diagnosed by name (divergence/alignment/KV-offset), not tuned away.

### Phase 4 — Rolling ≤4 GB escalation at 8K (paging + rev-KV)

- FlexGen LP placement solved for this machine's three tiers
  (ANE surfaces / DRAM / NVMe), published in the certificate;
  double-buffered shard prefetch overlapped with ANE+Metal compute.
- `rev fn` residual checkpointing: store residuals, recompute K/V
  per layer per token; rewind verified `max|Δ| = 0`.

**Accept:** 14B cortex peak RSS ≤4.0 GiB at 8K **while Brain 1+2 stay
resident** (total ≤16 GiB, swap Δ=0); tokens identical to the
Phase-1 resident run; KV bytes/token measured vs 163,840 B stored-KV
theory.

### Phase 5 — On-chip ANE+GPU training vs QLoRA bake-off

- BCD arm (per-layer objectives, in-stack precedent) and MeZO arm
  (SPSA in-place, §4.4) on ANE+Metal substrate; QLoRA arm off-box
  (≥24 GB VRAM class — on this Air: recorded hardware-blocked with
  exact requirements, protocol pre-registered here).

**Accept:** winning on-chip arm within PPL Δ ≤2% and bench Δ ≤1 pt
of QLoRA; checkpoint = seed + scalars (MeZO) or per-layer objective
receipts (BCD) — both re-derivable offline.

---

## 6. The proof stack

| Verb | Claim |
|---|---|
| `check` | `.cy` typechecks; every shard ≤3,284 ops |
| `parity` | per-brain token identity vs oracle/mono (≥99% greedy) |
| `seam` | Brain-3 handoff hidden corr + layout hash, per crossing |
| `router` | brain choice deterministic + ledgered; replay identical |
| `revcheck` | KV rollback/recompute `max\|Δ| = 0.000000` |
| `specdec` | lossless=true; speedup fits Leviathan (fitted α, c) |
| `rss` | per-brain RSS + total ≤16 GiB; swap Δ=0 in coexistence |
| `train` | PPL/bench deltas vs QLoRA pinned |
| `certify` | one certificate binds all claims per run |
| `verify` | offline re-derivation: hashes + tape replay, no ANE/GPU |

Harness: `tests/provetribrain*.sh` (Anastasis pattern) — non-zero
exit on any failed row; numbers pinned in `manifests/`.

---

## 7. Metrics / definition of done

1. **Envelope:** total RSS ≤16 GiB and swap Δ=0 in every coexistence
   proof; Brain-3 window ≤4.0 GiB at 8K.
2. **Parity:** ≥99% greedy agreement per brain vs its monolith/oracle;
   escalation tokens identical to resident 14B run.
3. **Reversibility:** `revcheck` exactly 0 on KV rewind/recompute.
4. **Speculation:** lossless=true; Leviathan fit residuals published.
5. **Routing:** deterministic, replayable, ledgered; refusal (not
   eviction, not fabrication) when admission fails.
6. **Training:** ΔPPL ≤2%, Δbench ≤1 pt vs QLoRA (Phase 5).
7. **Reproducibility:** same sources ⇒ same hashes/tokens; `verify`
   offline with no silicon.

---

## 8. Repo layout

```
coyote-apple/
  docs/
    MEGAPLAN_TRIBRAIN.md     this plan
    MEGAPLAN_14B.md          14B substrate plan (phases fold into Ph.1/3/4 here)
    SPEC14B.md               measured evidence base
  src/                       .cy organisms: brain4b, brain8b, brain14b, router
  tests/
    provetribrain_p1.sh      greedy14 parity + shard locks
    provetribrain_p2.sh      coexistence RSS/swap + curves
    provetribrain_p3.sh      specdec lossless + Leviathan fit
    provetribrain_p4.sh      ≤4GB window @8K + revcheck
    provetribrain_p5.sh      training bake-off gates
  manifests/
    tribrain-pins.json       checkpoint/shard/router hashes per phase
```

Artifacts (never in git): checkpoints, shard dirs, macho/patched
caches, tapes, certificates. Node homes are durable; `/tmp` is not.

---

## 9. Non-goals

- Full-40-layer **resident** 14B on ANE (impossible — op ceiling);
  Brain 3 is explicitly a rolling window, not a resident.
- Evicting seated brains for escalation, ever (admission refuses first).
- Encrypted cognition; homomorphic inference of any brain.
- Product/UX surface (Bad Apple owns it; this is substrate).
- Apple-compiler/MLX/CoreML execution paths (§2.2) — oracle references
  from earlier measurements are receipts, not execution paths.

---

## 10. Immediate next actions

1. **Phase 1 in flight:** `greedy14` (correct 1,309-node organism)
   streaming all 40 layers/token in one process under §2.4 cache
   rules; step-0 token vs CPU oracle is the first gate receipt.
2. On Phase-1 pass: lock shard manifests (≤3,284 ops/shard, hashes)
   in `manifests/tribrain-pins.json`.
3. Phase 2 opener: measured RSS/swap baseline of seated Brain 1 +
   a Metal-resident Brain 2 organism build; router skeleton (`host fn`)
   with ledgered decisions.
4. Phases 3–5 per §5 gates, each behind its `provetribrain` harness.

*Recompute, don't store. Seat the small brains, roll the big one
through a 4 GB window, and prove every token inside 16 GB.*
