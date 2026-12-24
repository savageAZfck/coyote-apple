# 14B SPLIT-BRAIN — Mega-Plan

**Split the model at the seam, and prove every token across it.**

Status: Phase 0 in flight · 2026-12-15
Built with: `coyote-apple` only (Bad Apple rank binaries are the verified oracle
this build is gated against, phase by phase — see §5). ANE execution uses
`mil_infer`'s `EspressoProgram` runtime; `EspressoProgram::eval_inner` tries the public IOKit/IOSurface DirectPath client in `mil_infer/src/ane_direct.rs` first, `_ANEClient` remains strictly for model loading on the normal eval path, and `ane_pipeline`/`e5rt` ranknode routing still uses the prior path.
Companion plan: `docs/SPEC14B.md` (phases 0–5 of the 14B programme; this plan
supersedes its P1 target shape — see §2).

---

## 0. Executive summary

**A full 14B cannot resident-fit on the ANE. The split can — and already has,
verified end-to-end on this Mac.**

The ANE plan-builder has a measured hard ceiling (3,164–3,284 ops, error
−14; `ANE_WHITEPAPER` §5.2). A monolithic 40-layer 14B graph cannot
plan-build on `cpuAndNeuralEngine` at any shard count that keeps it one
program, and per-layer re-emit streaming (compile → step → delete, ×40
layers ×every token, prefix-replayed) is dispatch-bound and grows
superlinearly with position. Both shapes were measured; neither is a
resident decode.

The working shape is the **seam split**, proven in Bad Apple
(`AGENTS.md` §"ANE 14B split-brain", verified end-to-end: daemon query →
GPU rank 0 → ANE tail → coherent tokens):

- **Rank 0 (GPU/MLX):** embedding + layers 0–20. Owns the tokenizer,
  prompt ingest, prefix KV, and drives the mesh.
- **Rank 1 (ANE):** layers 20–40 relabeled 0–20, 20 int8 shards
  (~330 MB each, plan-builds 20+ clean), vocab head. Resident.
- **The seam:** one fp16 hidden row per position crosses the wire.
  That row is the entire interface.

This plan rebuilds that shape **natively in `coyote-apple`** — prefix
slicer, tail emitter, rank servers, wire — gated at every phase by
equivalence against the verified Bad Apple oracle artifacts, under the
same discipline Anastasis applies to simulation: deterministic
construction, exact seam accounting, hash-chained evidence, offline
re-derivation. A phase is not done until its Accept line passes.

---

## 1. The claim

> **The tokens the split produces are the tokens the monolith produces.**

Formally, for greedy decode with monolith `M` (MLX 4-bit, GPU) and split
`S = T_ANE ∘ P_GPU` joined at layer 20:

```
seam:      h20_split(x) ≈ h20_mono(x)            (corr ≥ 0.9999, logged per run)
tokens:    argmax S(x_≤t) = argmax M(x_≤t)        for ≥99% of 256 greedy tokens
rewind:    S(prompt ++ suffix) ≡ S(prompt) → S(suffix)   (KV delta reuse, §3.2)
build:     slice(source) is a pure function — same source ⇒ same shard hashes
```

The certificate binds:

1. the source checkpoint hash (MLX 4-bit safetensors set),
2. the prefix shard manifest + per-file hashes,
3. the tail shard manifest (relabeled 0–20) + per-shard hashes,
4. the seam metrics on the probe prompt set (hidden corr, per-token log),
5. the greedy token tape + agreement count vs the monolith baseline,
6. the plan-build evidence (ops/shard ≤ 3,284, no −14),
7. an offline re-derivation recipe (`verify` rebuilds hashes from source).

---

## 2. Why this is impossible elsewhere — and why the alternatives fail here

| Shape | Verdict (measured) |
|---|---|
| Monolithic 40-layer ANE program | plan-build −14 past ~3,284 ops (`ANE_WHITEPAPER` §5.2) |
| fp16 layer shards, 1/graph | cumulative −14 past ~17 loads (Bad Apple `AGENTS.md`) |
| Per-layer re-emit streaming (compile→step→delete ×40 ×tokens, prefix replay) | executes a single-token chain (corr 0.999999) but dispatch- and recompile-bound; 4-token greedy = 160 emits and grows with position (`SPEC14B` §5) |
| Apple-compiler resident shards at 14B shapes | `e5_compiler_compile → 11` (`SPEC14B` §5) |
| **Seam split: GPU prefix + ANE int8 tail** | **verified end-to-end; int8 shards plan 20+ clean; ~1.5 tok/s without swap thrash (`AGENTS.md`)** |

The seam is not a workaround; it is the programming model the hardware
imposes. The plan-builder ceiling is a *shape law* (Anastasis Phase 12–15
found the same class of law for HWX templates): you do not route around
it, you compose within it — residency where residency fits, streaming
where it doesn't, and proof at the boundary between them.

`SPEC14B` P1 originally targeted full-resident ANE decode via
`anepush`/`specdec`. That target is replaced by this plan: the tail is
the resident part, the prefix is the streaming part, and the gate
(token agreement ≥99% / 256 tokens, ops ≤3,284/shard) is unchanged.

---

## 3. The physics

### 3.1 The seam model

A transformer is a chain of residual-stream blocks. Splitting at layer
20 introduces exactly one new object: the boundary hidden row
`h20 ∈ fp16^5120` per position. Everything upstream (embedding, layers
0–19, prefix KV, RoPE state) is rank 0's; everything downstream
(layers 20–39, final norm, vocab head) is rank 1's. The split is
*lossless by construction* iff the row crosses unquantized — the seam
carries no scale, no packing, no approximation budget. Garbage at the
seam is zero bits by design; any measured divergence is attributable
to exactly two named sources (tail int8 weights, prefix 4-bit weights),
never to the crossing itself.

### 3.2 Reversibility at the seam: rewind

Anastasis derives `f⁻¹` at compile time; the mesh derives the cache
inverse at runtime. The prefix rank keeps `prefilledIds`; a new prompt
is diffed against them, a `rewind` severs KV to the shared prefix
(≥64 tokens), and only the delta prefill crosses. Measured on the
oracle: ~4,000-row prefills collapse to ~50 rows on repeat turns
(`AGENTS.md` §Mesh hardening). The KV cache step is therefore
invertible in the same sense as the Anastasis kernel: recorded
decisions (token ids) drive both directions, and `rewind ∘ extend`
reproduces the cache bit-for-bit (Accept, Phase 5).

### 3.3 Fixed-point discipline: exact rescale, integer control state

- **Weights:** int8 per-output-channel with an *exact* prescale on the
  known overflow path — `down_proj` input pre-scaled by 1/α, output by
  α (α=64). The rescale is algebra, not approximation: cos 0.99997 vs
  CPU FP16 over 12 layers (`AGENTS.md`).
- **Control state:** positions, masks, and token ids are integers.
  The one-hot `kv_write_mask` and causal `attn_mask` rows are exact
  by construction; a mask bug is a correctness bug, never drift.
- **Seam:** fp16 row, bit-exact transport (sealed frames, hash per
  crossing). No requant at the boundary — the Anastasis split-chunk
  rule ("exactness preserved by decomposition, recombined in i64")
  applied to residency instead of precision: decompose the *model*,
  recombine the *result*, lose nothing at the join.

### 3.4 Recorded, not consumed

Every crossing leaves evidence on both ledgers (`departed`/`arrived`,
txid-paired transfers, signed ghost on origin). The decision bit
pattern is Anastasis's `mv = (delta << 1) | accept`: the trajectory —
tourist tokens included — is replayable from the tape alone. A run
that cannot be replayed bit-identically from its tape is not done,
whatever its tokens look like.

### 3.5 Whitepaper physics: measured laws that shape the build

These are not metaphors. Each law below was measured and published in
the `mil_spec` / Anastasis whitepapers (GitHub: `ANE_WHITEPAPER` §4–5,
`MIL_SPEC_WHITEPAPER` §5/§9, `ANASTASIS_WHITEPAPER` §6/§9); each one
changes a design decision or a gate in §6–7.

1. **Residency is the speedup** (`ANE_WHITEPAPER` §5.1: resident
   31 ms/tok, one `execute_sync` per token, vs ~48 s/tok per-op
   dispatch). → The tail is **one resident Pipeline stream** — 20
   shards chained on-die with ping-pong hidden buffers, KV resident
   as inouts. Never per-shard dispatch per token. Budget: ≤2 engine
   dispatches per token (prefix step + tail step) + 1 wire crossing.
2. **Dispatch count is the tok/s ceiling** (Bad Apple measured:
   ~40-dispatch chain ⇒ ~145 ms/tok floor). → Prefill is chunked
   (`--prefill-chunk` semantics) so prompt ingest amortizes crossings;
   the certificate counts crossings/token.
3. **Placement is measured, never assumed** (`MIL_SPEC_WHITEPAPER`
   §9.3: CoreML places skinny graphs 100% on CPU; `ane_core` audits
   the `MLComputePlan`). → Every tail shard ships a placement audit;
   silent CPU/GPU fallback is a failed gate (§6 `place`), not a
   performance footnote.
4. **Template regimes are shape laws** (`MIL_SPEC_WHITEPAPER` §9.1:
   conv1x1 dynamic template rejects Cin<32; real graphs pad
   contraction dims to template multiples). → The native emitter
   (Phase 7) pads to template regimes by construction; oracle shard
   shapes are never "fixed up" after the fact.
5. **Layout is physics** (channel-planar surfaces, element stride 32;
   the `stage_tensor` axis-role scramble, `SPEC14B` §5). → The seam
   row crosses as a TensorDesc-offset-mapped encoding, converted at
   the boundary and hash-verified — never flat-copied.
6. **The fp16 sigmoid trap** (`ANE_WHITEPAPER` §5.4: degree-13 Horner
   `silu` corrupts in fp16 at width >1024, σ(6)→−8.83; fix = collapse
   to a real `sigmoid` op). → Phase 7's emitter is incomplete without
   the poly-collapse pass + boundary-vector probe; without it the
   tail emits confident garbage.
7. **Split-chunk exactness** (`MIL_SPEC_WHITEPAPER` §9.3 /
   `ANASTASIS_WHITEPAPER` §6: operands chunked below the 2048
   exact-integer ceiling, recombined in i64 — bit-identical trajectory
   on-engine). → Any native-path op that deviates from the oracle
   graph (e.g. an HWX fallback where CoreML misplaces) must decompose
   and recombine exactly; approximation is not a tool in this repo.
8. **The shard envelope is int8 + 1 layer** (cumulative plan-build
   −14 is byte-driven: fp16 shards fail past ~17 loads, int8 plans
   20+ clean — `AGENTS.md`). → Phase 2's int8 tail is not a tuning
   choice; it is the measured envelope. fp16 tails are out of scope.

---

## 4. The product

A `coyote-apple` verb surface + a run certificate + an offline verifier.

```
coyote-apple mesh14 build   --source <mlx-dir>     # prefix slice + tail convert, hash-pinned
coyote-apple mesh14 up      --home <node-home>     # both ranks, loopback wire
coyote-apple mesh14 ask     --prompt "..." --max-tokens N
coyote-apple mesh14 verify  <run-cert.json>        # offline, no trust
coyote-apple mesh14 down
```

The customer is anyone who must defend an inference: the tape + seam
metrics + shard hashes are the receipt. Bad Apple remains the product
surface (daemon, personas, ledger UI); `coyote-apple` mesh14 is the
substrate that makes its 14B mode reproducible by construction.

---

## 5. Architecture

```
┌────────────────────────────────────────────────────────────────┐
│  source        mlx-community/Qwen3-14B-4bit (hash-pinned)      │
├────────────────────────────────────────────────────────────────┤
│  coyote-apple                                                   │
│   mesh14 slice   build_shard: layers 0-20, embed, index regen  │
│   mesh14 tail    int8 1-layer shards 20-40 relabeled, prescale │
│   ranknode       ANE tail rank (resident, lane_forward seam)   │
│   meshnode       GPU prefix rank + wire driver                 │
│   wire           sealed frames, nonce handshake, rewind op     │
│   tape           per-crossing ledger, txid-paired, replayable  │
├────────────────────────────────────────────────────────────────┤
│  oracle (reference only, gated against — not shipped)           │
│   badapple-aneconvert · badapple-ane-rank · badapple-engine    │
│   `tools/mesh14_up.sh` — the verified topology (AGENTS.md)     │
└────────────────────────────────────────────────────────────────┘
```

The oracle exists so every native component has a byte-level adversary:
prefix slices must hash-match the oracle's `build_shard` output, the
native tail must token-match the oracle tail under the same prefix,
the native wire must carry the same frames. Phases 6–7 retire the
oracle piece by piece; until then it is the spec.

---

## 6. The proof stack

Every phase must pass all of:

| Verb | Claim |
|---|---|
| `check` | shard specs + configs typecheck/shape-check |
| `build` | slice/convert is deterministic; manifest hashes reproduce |
| `seam` | `h20` vs monolith hidden: corr ≥ 0.9999 on the probe set, logged; channel-planar layout conversion hash-verified |
| `place` | ≥99% of ops on ANE per tail shard (`MLComputePlan` audit); silent CPU fallback fails |
| `tokens` | greedy agreement ≥99% over 256 tokens vs Phase-0 baseline |
| `plan` | every shard ≤3,284 ops, builds on `cpuAndNeuralEngine`, no −14 |
| `rewind` | KV delta reuse reproduces full-prefill tokens bit-identically |
| `restart` | kill/restart resumes token-identical; `--down` stops both ranks |
| `certify` | run certificate binds source/shard/seam/token claims |
| `verify` | certificate re-derives offline from source + tape |

A phase is not done until all applicable rows pass on a fresh build.

---

## 7. Mega-plan phases

Timeline assumes one engineer. Every phase ends with a measured gate
and a hash-pinned manifest; a gate that fails stops the plan, it does
not get argued around.

### Phase 0 — Foundations (in flight)

- Pinned commits: `bad_apple` oracle (`mesh_brain::build_shard`,
  `badapple-aneconvert`, `badapple-ane-rank`), `coyote-apple` HEAD.
- Source restored: `mlx-community/Qwen3-14B-4bit` into
  `~/models/qwen3-14b-4bit-mlx`, hash-pinned in the run manifest.
- Disk budget enforced: source (7.8G) + prefix (3.9G) + tail (6.6G) +
  builders; full-14B streaming artifacts deleted to fund it (28G free
  at plan start).
- Phase-0 baseline tape: monolith greedy tokens on the fixed prompt
  set (the agreement reference for every later phase).

**Accept:** a fresh clone rebuilds both manifests' hashes from source
and matches the pins; baseline tape committed.

### Phase 1 — Prefix shard: layers 0–20 in coyote-apple

- Port `build_shard` semantics natively: config rewrite
  (`num_hidden_layers=20`, `badapple_shard` rank spec), tensor slicing
  by key range, index regeneration, `mesh_brain_rank.json` runtime spec.
- Rank 0 carries embed (`--embed`); host/next-host wiring per spec.

**Accept:** native slice hash-matches the oracle `mesh_shard` output
byte-for-byte from the same source; regen is bit-identical.

### Phase 2 — ANE tail: layers 20–40 int8, resident

- 1-layer int8 shards (`--weight-bits 8` semantics: per-output-channel
  scale, `down_proj` prescale 1/α·α, fp16 activations/norms).
- Relabel 20–40 → 0–20 contiguous (rank validator contract); vocab
  head shards + seq-len 8192 manifest (persona prompts are ~4k tokens).

**Accept:** all 20 shards plan-build on `cpuAndNeuralEngine` (no −14,
each ≤3,284 ops); placement audit ≥99% ops on ANE per shard (§3.5.3 —
silent fallback fails); tail-only step vs CPU f32 tail reference corr
≥0.9999 on probe hiddens.

### Phase 3 — The seam: hidden handoff over the wire

- `rank0 → step → tail` per position: sealed frame out, sealed hidden
  back, nonce handshake, `departed`/`arrived` ledgered on both ranks.
- Mesh timeout budgets count the prompt (`meshTimeout + rows*4`),
  per the oracle's measured hardening.

**Accept:** end-to-end prompt through the seam produces coherent
completion (the "Tokyo-class" probe); seam hidden + hash logged per
crossing and replayable from tape; seam encoding channel-planar
(TensorDesc offset-mapped, §3.5.5) hash-verified at the boundary;
crossings/token counted in the certificate (§3.5.1–2).

### Phase 4 — Greedy agreement (the gate)

- 256-token greedy, split vs Phase-0 monolith baseline.
- Smoke first: 4-token check from token 151643
  (CPU q8 reference `[151643, 2, 2753, 2753, 2753]` kept as secondary
  smoke only — quantizations differ, baseline is the MLX monolith).

**Accept:** agreement ≥99% over 256 tokens; per-shard ops ≤3,284;
tok/s and RSS recorded (measured, not gated). This is `SPEC14B` P1,
restated against the split topology.

### Phase 5 — Rewind and restart hygiene

- Prefix-continuity: prompt diff → `rewind` to shared prefix (≥64
  tokens) → delta prefill only.
- `--down` stops both ranks (the oracle's known gap: GPU rank survives
  its `--down` — native build must not inherit it).
- Restart re-verifies both chains before serving (dead mesh fails
  loud at load, never mid-token).

**Accept:** second-turn tokens bit-identical with/without reuse;
kill/restart mid-conversation resumes token-identical; no orphan rank
after `--down`.

### Phase 6 — Native tail rank (retire the oracle rank)

- `coyote-apple ranknode` serves the identical wire + shard dirs
  (`lane_forward` seam handoff in place of the Swift/CoreML bridge).
- Swap test: oracle prefix + native tail, and native prefix + oracle
  tail, both pass Phase 4 smoke.

**Accept:** token-identical prompts under either tail; oracle rank
binary no longer required to run the mesh.

### Phase 7 — Native tail emitter (retire the oracle converter)

- `coyote-apple` emits the tail shard set natively (Coyote MIL →
  `.mlmodelc` packages, int8 + prescale baked, manifest relabel) —
  the `badapple-aneconvert` mirror, built on this repo's emitters.
- Whitepaper physics mandatory in the emitter (§3.5): silu↔sigmoid
  poly-collapse with boundary-vector probe (§3.5.6), template-regime
  padding (§3.5.4), split-chunk i64 recombine for any HWX-fallback op
  (§3.5.7). An emitter without these does not pass this phase.
- Diff discipline: shard graphs compared by construction (op lists,
  shapes, scales), not just by tokens.

**Accept:** native-emitted tail passes the Phase 4 gate unchanged;
manifest hashes stable across rebuilds; oracle converter retired.

### Phase 8 — Scale-out (planned)

- `world ≥ 3` ranks (deeper seam splits), early-exit self-draft +
  batched verify (`SPEC14B` P3), weight paging (`SPEC14B` P4).
- Each new seam is a new §3.1 interface: same proof obligations,
  one more row in the certificate.

**Accept:** per-phase, as Phases 1–7.

---

## 8. Metrics / definition of done

1. **Seam exactness:** `h20` corr ≥0.9999 vs monolith, logged per run;
   transport bit-exact (hash per crossing).
2. **Token agreement:** ≥99% greedy over 256 tokens vs Phase-0 baseline.
3. **Plan-build:** every shard ≤3,284 ops; zero −14 on
   `cpuAndNeuralEngine`; int8 only (fp16 cumulative wall is measured fact).
4. **Determinism:** same source ⇒ byte-identical shard manifests;
   regen verified, not assumed.
5. **Rewind:** delta-prefill tokens ≡ full-prefill tokens, bit-identical.
6. **Honest failure:** unreachable rank / revoked treaty / manifest
   mismatch = loud refusal at the gate; never fabricated tokens,
   never silent fallback to a different model.
7. **Offline verification:** `verify` re-derives hashes + replays the
   tape with no network and no ANE.
8. **Performance recorded:** tok/s, RSS, boot time published per run
   (oracle precedent: ~1.5 tok/s end-to-end int8, ~30 s tail boot).

---

## 9. Repo layout

```
coyote-apple/
  docs/
    MEGAPLAN-14B-SPLIT.md     this plan
    SPEC14B.md                programme context (P1 gate restated here)
  src/
    mesh14.rs                 build/up/ask/verify/down verbs (§4)
    (ranknode, meshnode, lane_forward — existing substrate)
  tests/
    mesh14_prove.sh           fail-closed harness (Anastasis pattern)
  manifests/
    mesh14-source.json        pinned source + shard hashes per phase
```

Artifacts (never in git): source checkpoint under `~/models/`, prefix
rank dir under the HF cache root (daemon jail precedent), tail shards
under `ane_artifacts/`-equivalent node homes. `/tmp` is not durable —
artifacts were lost to a reboot once already (`AGENTS.md`); node homes
are.

---

## 10. The demo that sells it

One prompt, two ranks, one tape:

```
$ coyote-apple mesh14 up
$ coyote-apple mesh14 ask --prompt "The capital of Japan is" --max-tokens 16
  ... "Tokyo" ...            (through the seam, ledgered both ends)
$ coyote-apple mesh14 verify run.cert.json
  source ✓ prefix ✓ tail ✓ seam ✓ tokens 256/256 ✓ replay ✓
```

Then kill the tail rank mid-conversation, restart it, and ask again —
same tokens, because the tape, not the process, is the state that
matters.

---

## 11. Precision

| Quantity | Representation | Rule |
|---|---|---|
| Seam hidden | fp16 row, sealed | bit-exact transport; no requant at boundary |
| Seam layout | channel-planar (stride-32) TensorDesc | offset-mapped conversion at boundary, hash-verified (§3.5.5) |
| Tail weights | int8/output-channel, fp16 act | prescale is exact algebra (1/α, α) |
| Prefix weights | MLX 4-bit source, sliced verbatim | slicing copies bytes; never requantizes |
| Positions/masks/tokens | integers | control state exact by construction |
| Divergence budget | declared per phase | measured at seam + tokens; logged, never tuned away |

---

## 12. Non-goals

- **Full-40-layer ANE residency.** Impossible under the measured
  plan-build ceiling; explicitly not attempted again.
- **Per-layer re-emit streaming as a serving shape.** Kept only as a
  parity probe (it proved the own-emitter chain); not a decode path.
- **Encrypted cognition.** State queries may be sealed/attested; the
  mind's compute happens on its owner node. No homomorphic inference.
- **Product surface.** Daemon, personas, routing UX belong to Bad
  Apple. This plan builds substrate it can adopt.
- **Training.** `SPEC14B` P5 (BCD vs QLoRA) is a separate programme.

---

## 13. Immediate next actions

1. Finish Phase 0: binaries built, MLX source restored + hash-pinned,
   baseline tape recorded.
2. Phase 1: native prefix slice, hash-diffed against oracle
   `mesh_shard` output.
3. Phase 2: int8 tail convert (oracle first, native in Phase 7),
   plan-build evidence per shard.
4. Phase 3–4: seam bring-up → 4-token smoke → 256-token gate.
5. Commitment hygiene: pin every artifact hash in
   `manifests/mesh14-source.json` as phases land; a phase without a
   pin is not landed.

*The seam is the contract: decompose the model, recombine the result,
lose nothing at the join — and prove it, offline, every time.*
