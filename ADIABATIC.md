# ADIABATIC — power-clock energy simulation over reversible netlists

```
coyote-apple adiabatic <file.cy> [--tensor] [--json] [--rounds N]
    [--periods 1e-6,1e-7,1e-8,1e-9] [--vdd V] [--r-ohm R] [--c-fF F] [--q Q]
```

Vaire's Ice River (22nm CMOS, 2025) demonstrated net energy recovery
in silicon: a resonant power clock recycles most of the energy
sloshing through gate capacitances (measured recovery 1.77x on a
capacitor array, 1.41x on a shift register; see EE Times, Sept 2025,
and CACM, Jan 2026, "The Future Is Reversible"). Hardware without a
software model can measure test structures; it cannot tell you what
*your circuit* will dissipate. This verb is that model: it takes a
real `rev_emit` gate netlist, simulates it gate-by-gate on
deterministic random inputs, counts every wire transition, and prices
those transitions under both conventional square-wave drive and
adiabatic sinusoidal power clocking.

## Model (all assumptions printed by the verb, `--json` for machine form)

- Load per wire: `C_w = C_unit * (1 + fanout(w))`, C_unit = 1 fF default.
- Conventional heat per transition event: `1/2 * C_w * V^2`
  (charge or discharge half-cycle; CV^2 per full cycle).
- Adiabatic (sinusoidal ramp, rise time Tr = period/4): heat per
  transition `min(pi^2/8 * (R*C_w/Tr), 1/2) * C_w * V^2`,
  R = 1 kOhm per node default. The cap is the fast-clock limit where
  adiabatic advantage vanishes.
- Resonator loss per cycle: `(2*pi/Q) * sum_{switching w} 1/2*C_w*V^2`,
  Q = 20 default. This term is period-independent, so net energy is
  U-shaped in clock period: too fast and ramp dissipation dominates,
  too slow and resonator circulation dominates.
- Landauer floor: `garbage_bits_max * kT ln2` (0 on every certified
  reversible netlist — uncomputation is free) plus one boundary
  erasure per live-in input bit reloaded per cycle, at 300 K.

Recovery factor = conventional heat / adiabatic net heat at equal
throughput. This predicts *circuit-level dissipation* for a logical
netlist under the stated clock/resonator model. It is not Vaire's
number: theirs is resonator recovery on physical test structures at
their operating point (1.77x/1.41x, Sept 2025). Ours answers the
prior question a tapeout needs: for this circuit, at this clock,
what does adiabatic clocking buy, and where is the optimum?

## Measured on shipped netlists (128 rounds, defaults above)

| circuit | gates | transitions/cycle | conventional | recovery @1µs | @100ns | @10ns | @1ns |
|---|---|---|---|---|---|---|---|
| revmind `train_step` | 50,326 | 16,349 | 5.01e-11 J | 6.93x | 3.08x | 2.55x | 2.06x |
| hp3d_anneal `apply` | 4,664 | 2,597 | 8.69e-12 J | 15.68x | 15.14x | 11.26x | 4.18x |
| cipher `coupling` (tensor) | 6,144 | 3,068 | 9.82e-13 J | 4.77x | 4.77x | 4.75x | 4.55x |
| ballistic `step_gas` | 181,943,520 | 79,345,645 | 7.03e-7 J | 10.10x | 1.46x | 1.16x | 1.13x |

The ballistic step is gate-enormous (its swap network lowers
gate-by-gate) and still recovers 10.1x at 1µs — recovery is a
per-transition property, not a circuit-size property. Resonator loss
(2*pi/Q of circulated stored energy) sets the slow-clock ceiling for
every row; ramp dissipation sets the fast-clock falloff.

Run it:

```
coyote-apple adiabatic examples/revmind.cy
coyote-apple adiabatic src/hp3d.cy
coyote-apple adiabatic src/cipher.cy --tensor --json
```

## Why reversible netlists specifically

Adiabatic clocking recovers energy from capacitance; it does not by
itself avoid erasure heat. A logically reversible netlist with zero
garbage bits erases nothing internally — ancillas are uncomputed, so
the Landauer term is exactly the boundary reload cost, printed by the
verb. Pairing the two is the whole point: charge recovery handles the
capacitive energy, reversibility removes the erasure floor. That
composition is what "adiabatic" alone (EE Times' critique of Ice
River coverage) does not give you, and it is what these netlists
already have.
