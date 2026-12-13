# FORGETTING — video: a mind that unlearns bit-for-bit

~29s runtime. Ship files: `demo/perfect_forgetting.mp4` (primary) and
`demo/perfect_forgetting.gif`.

**Hook:** "Exact unlearning is an open problem in machine learning. Here
it is a language primitive: this mind trained for 10,000 steps, then
unlearned every step back to its birth weights, bit for bit. No backup
of the starting weights was ever kept."

## Beats

| t | screen | voice-over (suggested) |
|---|--------|------------------------|
| 0:00–0:02 | Title — PERFECT FORGETTING | "Once a model trains on your data, making it forget is an open research problem. Approximate at best." |
| 0:02–0:11 | Cyan loss curve plunges 581,632 → 2 over 10,000 steps, weights converge to (-128, 255, 257) | "This mind trains for ten thousand steps. The inverse of its update rule was derived by the compiler and machine-verified — before it ever ran." |
| 0:11–0:13 | Hold: "No copy of the starting weights was kept. Now unlearn." | "No checkpoint. No snapshot tape. Now: unlearn." |
| 0:13–0:22 | Amber curve retraces the descent backward, step counter 9,999 → 249 | "Every step reversed by `uncall`. The loss climbs back along the exact path it fell." |
| 0:22–0:24 | STEP 0 — BIRTH STATE, BIT-IDENTICAL · xor_diff = 0 | "Generation zero. Birth weights, bit for bit. Perfect forgetting." |
| 0:24–0:27 | Card: poke one weight mid-unlearn → tamper_diff = 1 | "Poke one weight during unlearning and it lands nowhere near birth. It is really inverting — not replaying recordings." |
| 0:27–0:29 | End card | "coyote-apple. Reversible programs, verified inversion." |

## The program

`examples/forget_mind.cy`:

- The mind is a Q8 fixed-point quadratic regressor
  `y ~ w1*x + w2*x^2/256 + b` over 8 samples (true weights
  `(-128, 256, 256)`; trained result `(-128, 255, 257)`, MSE 2).
- One optimizer step is `rev host fn learn_step(st: Mind, g: Grad)`:
  per-weight SGD plus a cross-coupled shear `b += fl*(w2/64)` with
  alternating sign. The compiler derives `learn_step_inv`; `revcheck`
  proves the pair (`max|Δ| = 0`).
- `main` trains 10,000 steps (error-feedback gradients so integer
  truncation cannot stall learning), storing only the gradient tape
  (one `Grad` per step — the same tape discipline as `revtrain.cy`).
- Unlearning is `uncall learn_step` down the tape: lands on the exact
  birth state (`xor_diff = 0`). Retraining from birth lands on
  identical trained weights (`retrain_matches = 1`). Poking one weight
  mid-unlearn breaks the landing (`tamper_diff = 1`,
  `tamper_detected = 1`) — genuine inversion, not replay.

Honest scope: exactness holds because the mind is integer fixed-point
and the step is a bijection for fixed gradients. That is precisely the
point — on the reversible stratum, exact unlearning costs nothing
extra; on floats with stored activations it is not available at all.

## Reproduce

```
coyote-apple run examples/forget_mind.cy > /tmp/forget.out
coyote-apple revcheck examples/forget_mind.cy
python3 demo/render_forgetting.py /tmp/forget.out
```

Renderer needs Pillow, numpy, imageio + imageio-ffmpeg.
