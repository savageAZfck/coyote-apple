# HANDOFF-14B — session transfer (read this first)

State as of 2026-12-15. Solo voice. Facts measured, not projected.

## Objective

Make a 14B-class model (Qwen3-14B) run fast on Bad Apple / coyote-apple
with the user's own ANE/HWX stack — reversible/streaming physics,
phases 0–5 in `docs/SPEC14B.md` (read that first; it is the plan).

## Hard constraints (user-set, non-negotiable)

- **Own stack only.** No Apple compiler (`e5_compiler_compile`, ANEC,
  coremlc), no CoreML frontend, no MLX runtime. Own HWX emitters +
  e5rt/Espresso runtime (`mil_infer`) only. `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first; `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
  Apple's compiler rejects 14B graphs (`e5_compiler_compile → 11`, reproduced in <1 s).
- **Repo boundaries.** Coyote core (`~/coyote`, branch `rev-core`)
  goes to the private repo `savageAZfck/coyote-rev` only — never the
  MIT `coyote.git` origin. `coyote-apple` (proprietary-licensed) is
  pushable as before. `mil_spec` work stays local until the user
  decides (its `main` diverges from origin: ahead 4 / behind 8).
- No Python in simulation/harness trees (test-only /tmp scripts
  tolerated). No stubs presented as done. No tuning of
  `tools/ff.rs` / `tools/gen_prod.rs` (P12 hash lock, anastasis repo).
- Bad Apple must stay **offline**: user agents disabled, root daemons
  (`com.badapple.mlx/supervisor/gatekeeper`) disabled via osascript
  admin prompt. Verified 2026-12-15: zero Bad Apple processes. The
  supervisor relaunches the engine on kill — stop supervisor first.
  Screen-recording prompts come from the engine's capture attempts.

## Machine / disk

- M4, 16 GiB unified, 228 GB disk. **~9 GB free — tight.**
- `~/cy4b` is 83 GB across seven regenerable checkpoint/shard
  generations (the real hog). Deleted this session (all regenerable
  from `~/cy4b/qwen14b_q8.safetensors` / `d14b_q8.safetensors` via
  gen+shardize): `models/qwen14_shards` (15 GB, approved),
  `models/qwen3-14b-4bit-mlx` (7.8 GB, source packed into q8),
  duplicate `d14b_model_v3_q8.safetensors`, `work/base_shards`,
  `d14b_cy_shards`, `qwen4b.cy.shards`.
- APFS delayed-free lag: under write/delete churn, `df` free space
  lags reality by GBs and `ENOSPC` fires spuriously at 5–6 GB shown
  free. Mitigations that work: pacing sleeps between layers, retry
  loops, `MIL_EMIT_MIN_FREE_BYTES=536870912` (emit-guard floor env).

## Repos & commits

| tree | state |
|---|---|
| `~/coyote` (private) | `rev-core` @ `a537b5f`, pushed to coyote-rev, clean |
| `~/coyote-apple` | `main` @ `f320150` pushed; `docs/SPEC14B.md` local edit uncommitted |
| `~/mil_spec` | local commit `6afdc02` (**not pushed**; ahead 4 / behind 8 vs origin — resolving divergence is a user decision) |
| anastasis | `main` @ `c6cb89d` pushed; prove8–18 all green (see below) |

Pre-existing dirty files in mil_spec not from this work:
`MIL_SPEC_WHITEPAPER.md`, `examples/compile_one.rs`,
`examples/cy4b_decode.rs` (modified), `ANE_WHITEPAPER.md` + several
probe examples (untracked). Leave them alone.

## What was built (mil_spec, in `6afdc02`)

`crates/mil_infer/src/graph.rs` (+437 lines, local commit):
- `read_state`/`write_state` routes: state params = persistent
  external binds in `GraphRuntime`; reads alias the bind, writes copy
  back host-side (`HostOp::WriteState`).
- Coyote expanded-RMS collapse (`mul→reduce_mean→add→rsqrt→mul`)
  onto the verified `__rsqrt_bcast` + mul expansion (pre-pass).
- Untransposed matmul spellings: KV outer, `q·K^T` scores
  (`emit_avw`), attn·V (`emit_attn_v`); packed-add `[1,1,T,D]`.
- Host softmax (n=512) and host sigmoid (n>1024): no HWX skeleton
  at those extents; same precedent as rsqrt/recip host ops.
- **`stage_tensor` axis-role fix** (the big bug): staging mapped dst
  tuple indices onto src directly, scrambling tensors whose element
  axis sits on different descriptor roles. Now maps by logical
  row-major index through each descriptor's own dims.
- `ensure()`: treat ANE load error `0x17` as resource exhaustion
  (evict + retry) — macOS reports it with a string the old matcher
  missed.
- `Pipeline::open_bundles`/`Decoder::open_dir_bundles` exist from an
  earlier off-plan attempt (e5 composite bundles) — **dead route**:
  `emit_from_mil` covers skeleton families only and mil_infer cannot
  write `.e5` composite manifests. Do not pursue.

`~/coyote/src/weights.rs` (`a537b5f`, private): I8 per-row `.qscale`
dequant in `f32s`/`f32s_slice`/`f32s_box`.

`~/coyote-apple` (pushed): `gen_qwen14` (14B `.cy` generator),
shardize per-layer staging cleanup, shardize `--only` skips head
emit (cuts multi-GB transient), `--hwx` hook (dead route, harmless).

Probes (mil_spec examples, untracked in `6afdc02` as committed files):
`pack_q8` (4bit→q8 safetensors, pure Rust), `graph_layer_step`,
`graph_prefix_step`, `graph_cpu14`, `graph_cpu14_greedy`,
`graph_parity14`, `head_argmax`, `conv_big`, `ew_big`.

## Measured results (the evidence base)

- 14B layer parity (D=5120, FF=17408, one layer): ANE vs CPU f32 —
  corr 0.999956, max|Δ| 0.0144, 0/5120 outside tolerance.
- **Full 40-layer single-token chain executed on ANE** (streaming:
  shardize → scheduler compile → step → delete per layer):
  top-1 token **9640** (logit 4.141) matching CPU reference top-1
  (4.133), identical top-5 order, final-hidden corr 0.999999,
  rms 130.4 (ANE) vs 131.6 (CPU) on the synthetic probe input.
- CPU greedy reference (token 151643, 4 forwards):
  `[151643, 2, 2753, 2753, 2753]` (`/tmp/cpu_tokens.csv` may be gone).
- ANE greedy driver was mid-run at handoff: startup/shardize phase.
  `/tmp/shards14/` holds ~24 persistent layer shards (l00–l23);
  `/tmp/ane_greedy.sh` still exists post-restart — **relaunch it**
  (idempotent: skips existing shards, resumes tokens from
  `/tmp/ane_tokens_done.csv` if present, else restart tokens).
- Anchors from earlier phases: qwen28 0.6B resident ANE 31–53 ms/tok;
  CY4B 4B 235 ms/tok. 14B graph-scheduler step ≈13 s/layer all-in
  (graph emit dominates; eval-only much less but per-op dispatch over
  1309 programs/layer bounds tok/s hard). **No usable tok/s yet** —
  the fused baked-matmul path (qwen4b_decode-style) is NOT ported to
  14B int8; that is the real speed work (see Next).

## P1 gate status (SPEC14B §3)

Gate: greedy agreement vs baseline ≥99% on 256 tokens, per-shard
ops ≤3,284. **Not met**: 1-token agreement proven; multi-token ANE
greedy in progress via the driver above (expected ~2–3 h wall at
current dispatch cost; 256 tokens is infeasible without the fused
path — state this plainly, do not fake it).

## Next steps in order

1. Relaunch `bash /tmp/ane_greedy.sh` (env guard floor inside).
   Compare ANE tokens vs CPU `[151643, 2, 2753, 2753, 2753]`;
   compare final hidden vs `/tmp/cpu_last_hidden.f16` if present.
2. Persistent decode: one process, 40 layer runtimes, machos kept
   (disk: shard 25 GB + machos 52 GB won't fit — stream per layer
   but cache plans, or accept re-emit cost and measure eval-only
   tok/s honestly).
3. Fused baked-matmul 14B decoder (port `qwen4b_decode` substrate:
   `emit_matmul_ns` baked below budget + dynamic avw above it, int8
   surfaces) — the actual speed path. numpy-free, Apple-compiler-free.
4. P2 fleet `--world 2` split curves; P3 real 4B→14B α sweep +
   batched T-verify; P4 paging (≤4 GB @8K) + KV recompute;
   P5 on-ANE BCD/MeZO vs Unsloth off-box. Per SPEC14B §6–7 composite
   stack, each mechanism ablated + capability-gated.
5. Decide mil_spec push (resolve ahead/behind divergence with
   origin first — do not force-push). Commit `SPEC14B.md` edit.

## Gotchas

- `/tmp` may wipe on server restart; persistent state lives in
  `~/cy4b/qwen14b_q8.safetensors` and the repos. Driver script and
  shards14 were present at handoff.
- `graph_layer_step`/`graph_prefix_step` recompile the graph per
  invocation unless the plan cache in the layer dir survives
  (`graph_plan.json` + `n*.macho`); the greedy driver deletes machos
  per layer-step to bound disk.
- `compile_graph` on a 14B layer: 1309 nodes, 222 externals, ~12 s.
- Shardize transient ≈5 GB (fp16 staging + shard); keep ≥7 GB free
  or use the retry/pacing loop from the driver.
- ANE load wedge `0x17` under pressure: handled by ensure() eviction;
  signal-killed probes can leak ANE instances — kill wedged probes
  cleanly (SIGTERM handler pattern in qwen4b_decode) before retrying.
- `make all` (anastasis) needs
  `COYOTE=$HOME/coyote-apple/target/release/coyote-apple` exported.
  ANASTASIS prove chain is complete and green (`c6cb89d`); do not
  rerun it casually — doctor's blind_md cert alone takes ~11 min.
