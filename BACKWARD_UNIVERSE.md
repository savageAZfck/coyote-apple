# BACKWARD_UNIVERSE — video: a universe that runs backward

~44s runtime. Ship files: `demo/backward_universe.mp4` (832×936 primary)
and `demo/backward_universe.gif` (480px, README/X embed).

**Hook:** "I ran the universe forward 10,000 generations. Now I'm running
it backward."

## Beats

| t | screen | voice-over (suggested) |
|---|--------|------------------------|
| 0:00–0:02 | Title card — THE BACKWARD UNIVERSE | "Every program you've ever run throws its past away. This one doesn't." |
| 0:02–0:20 | Cyan 64×64 grid evolving, counter 0 → 10,000 (snapshot every 50 gens) | "Ten thousand generations of a Life-like universe, forward. Nothing is being recorded — no tape, no replay buffer." |
| 0:20–0:21 | Hold on gen 10,000: "10,000 generations. Nothing recorded. Now run it backward." | "Now: backward. Watch the counter." |
| 0:21–0:39 | Amber grid, counter 10,000 → 0, "uncall life_step (derived inverse)" | "The compiler derived the inverse of the update rule. The decryption was never written — same trick as the cipher demo, running a whole universe." |
| 0:39–0:41 | Generation 0, cyan again: "BIT-IDENTICAL · xor_diff = 0" | "Generation zero. Bit-identical. Not approximately — exactly." |
| 0:41–0:44 | End card: "No tape. No replay buffer. The inverse was never written." | "coyote-apple. `rev host fn` — inversion as a language primitive." |

## The program

`examples/life_rev.cy`:

- One generation is a single `rev host fn life_step(st: Grid) -> Grid` —
  a bijection on a doubled state: `cur` + `prev` row bitmasks (64×64
  toroidal grid, rows are i64 masks).
- Per row: `prev ^= LifeRule(cur)` — `cur` is read-only during the sweep,
  so every update is Janus-legal — then `cur <=> prev` for all rows.
  Rule masks (birth on 3, survival on 2–3) are SWAR full-adder sums over
  the 8 neighbor planes, applied then Bennett-uncomputed to zero.
- `main` loops `life_step` 10,000× (snapshots every 50 gens), then
  `uncall life_step` 10,000×, then XOR-compares against the seed:
  `xor_diff = 0`, `roundtrip = 1`.

Honest dynamics note: this is the standard doubled-state embedding —
`cur_{t+1} = prev_t ⊕ LifeRule(cur_t)`. Generation 1 is exactly a Conway
step; thereafter the universe follows second-order reversible Life-like
dynamics. That doubled state is the price of reversibility, and the
compiler's derived inverse pays it in both directions.

## Reproduce

```
coyote-apple run examples/life_rev.cy > /tmp/life_full.out
coyote-apple revcheck examples/life_rev.cy
```

Verified numbers from the shipped run: 20,000 generation steps in 5.8s;
`xor_diff = 0`; `revcheck` max|Δ| = 0; all 200 backward snapshots
bit-equal to their forward counterparts; the rule cross-checked
generation-for-generation against an independent reference model.
