# BALLISTIC — Fredkin & Toffoli's computer, running and reversible

~27s runtime. Ship files: `demo/ballistic_computer.mp4` + `.gif`.

**Hook:** "In 1982 Fredkin and Toffoli proposed a computer made of
elastic billiard balls — computation with zero erasure, zero heat.
It never ran as a general machine. This is that machine's collision
physics, running in Coyote, rewinding exactly."

## Beats

| t | screen | voice-over (suggested) |
|---|--------|------------------------|
| 0:00–0:02 | Title — THE BALLISTIC COMPUTER | "Every computer you've used erases information and pays for it in heat. Fredkin and Toffoli asked: what if computation conserved everything?" |
| 0:02–0:14 | Colored balls (NE cyan, NW magenta, SE green, SW amber) stream, cross, and scatter elastically; generation counter climbs | "29 balls on a 24×24 torus. Head-on pairs rotate ninety degrees — the Fredkin gate's collision geometry. Balls are never created, never destroyed: 29 in, 29 out, every generation." |
| 0:14–0:16 | Card: "600 generations. 29 balls in, 29 balls out" | "Six hundred generations. Now run it backward." |
| 0:16–0:25 | Same traffic in reverse; every collision retraced | "The inverse was derived by the compiler from the forward program. No tape of positions exists — the gas recomputes its own past." |
| 0:25–0:27 | Card: "GEN 0 — BIT-IDENTICAL" | "Generation zero, bit for bit. The gate basis here — NOT, CNOT, Toffoli — is the same one `rev_emit` lowers to silicon netlists." |

## The program

`examples/ballistic_gas.cy`:

- One generation is a `rev host fn step_gas` bijection on 96 i64
  row-bitmask fields (4 velocity channels × 24 rows), in place.
- Collide: per site, a nested reversible conditional swaps the
  velocity bits (NE↔NW, SE↔SW) iff exactly a head-on pair is present;
  assertions are the opposite pattern (Janus dual-branch discipline).
- Move: per channel, contents rotate along diagonal cycles via
  anchor bit-swaps. Bit swaps are workspace-free 3-XOR exchanges, so
  the step is a bijection on the full i64 domain (`revcheck` proves it
  on random states, not just reachable ones).
- Only permutations act: ball count is conserved in every snapshot
  (verified across all 175 snapshots; the choreographed head-on pair
  NE+SW at (11,11) rotates to NW+SE at generation 2, exactly).
- `main` runs 600 generations, then `uncall step_gas` 600 times:
  `xor_diff = 0`, `roundtrip = 1`. Runtime ~2.6s.

Honest note: this is the collision physics of conservative logic on a
lattice gas, with the compiler-derived inverse — the programmable
core of the ballistic computer. Wiring arbitrary Fredkin-gate circuits
from ball streams (the 1982 paper's full construction) is the next
rung; the reversible substrate it requires is what exists here.

## Reproduce

```
coyote-apple run examples/ballistic_gas.cy > /tmp/ballistic.out
coyote-apple revcheck examples/ballistic_gas.cy
```
