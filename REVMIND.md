# REVMIND — a mind you can run backwards

~29s runtime. Ship files: `demo/reversible_mind.mp4` + `.gif`.

**Hook:** "Exact unlearning is an open problem: once a model trains,
removing that training is approximate at best. This mind trains for
10,000 steps — then unlearns the entire episode bit-for-bit,
including passing exactly through its best-ever weights. No snapshot
of any weights was ever stored."

## Beats

| t | screen | voice-over (suggested) |
|---|--------|------------------------|
| 0:00–0:02 | Title — THE REVERSIBLE MIND | "REVERSIBLE.md named the capstone in 2026: a mind you can run backwards. Here it is, running." |
| 0:02–0:11 | Cyan loss curve plunges to 0 by step ~1,250; a0 converges to the teacher's 160 | "A coupling-block mind distills a teacher mind's transition. Ten thousand SGD steps, each one a reversible function." |
| 0:11–0:13 | Hold: trained weights vs teacher gains | "Trained to the teacher, gain for gain. No copy of the starting weights was kept. Now unlearn." |
| 0:13–0:22 | Amber retrace; counter counts down; loss climbs back to 23,521 | "Uncall down the gradient tape — the compiler-derived inverse of every optimizer step, shear included. The mind passes through its best weights at step 1,250 exactly, then keeps going back." |
| 0:22–0:24 | STEP 0 — BIRTH STATE, BIT-IDENTICAL | "Birth weights. Zero. The episode happened, and is now provably unhappened." |
| 0:24–0:27 | Tamper card | "Poke one gain mid-unlearn and it lands nowhere near birth: tamper_detected = 1. Real inversion, not replayed tapes." |
| 0:27–0:29 | End card: 50,326 gates | "coyote-apple · rev host fn train_step · uncall." |

## The program

`examples/revmind.cy`:

- The mind: one coupling transition over 8 Q8 lanes (even lanes gain
  from odd lanes, then odd from even — triangular, bijective for any
  gains). Gains `a0..a3, b0..b3` are the weights.
- Training distills a teacher transition (gains
  `(160,-96,64,224,-128,80,192,-64)`) on 4 seed states. Gradients are
  exact integer backprop through the coupling layers with
  error-feedback accumulation; the optimizer step is
  `rev host fn train_step` (per-gain SGD plus a cross-coupled shear
  expressed as a reversible conditional on an arithmetic shift —
  gate-lowerable form).
- Measured: loss → 0 (integer MSE) by step 1,250; final gains
  `(159,-96,64,224,-130,80,192,-64)` (shear offsets a0/b0 by 1–2);
  `rewind_to_best = 1` at step 1,250; `xor_diff = 0` at birth;
  retrain reproduces trained weights; tamper detected by field
  comparison. `revcheck` max|Δ| = 0 on random states;
  `rev_emit`: **50,326 gates, 0 garbage**, Landauer 0 J.
- The same shear rewrite was applied to `examples/forget_mind.cy`
  (39,491 gates, trajectories unchanged) so both capstones lower to
  gate netlists.

## Reproduce

```
coyote-apple run examples/revmind.cy
coyote-apple revcheck examples/revmind.cy
coyote-apple rev_emit examples/revmind.cy 2>/dev/null | grep -E '"gates":|garbage_bits_max'
python3 demo/render_revmind.py /tmp/revmind.out
```

Renderer needs Pillow, numpy, imageio + imageio-ffmpeg.
