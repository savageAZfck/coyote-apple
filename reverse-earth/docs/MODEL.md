# Model — Reverse-Time Earth 2

## Domain and state

Linear rotating shallow-water equations on a periodic `10 x 10` torus
(`100` cells), leapfrog time stepping, doubled state `(cur, prev)`:

```
du/dt =  f v - dh/dx
dv/dt = -f u - dh/dy
dh/dt = -(du/dx + dv/dy)
```

Dimensionless scaling: `2*dt*f = 1`, `dt/dx = 1/2`, central differences.
The stored state has 6 fields per cell (`u, v, h` at the current and previous
time level) = **600 i64 fields**. Every value is stored as `x + BIAS` with
`BIAS = 2^50 = 1125899906842624`, so the `.cy` logical shift `shr(x, 1)` on
nonnegative stored values is exact floor division by two. The bias is
removed analytically in every update.

## Reversible step

The generated kernel `src/shallow_water.cy` writes each `prev` variable from
`cur` variables only, then swaps the `cur`/`prev` pairs. Every update is a
single reversible statement, so `sw_step` is a bijection on all stored
states. `rev_emit` lowers the kernel to NOT/CNOT/Toffoli with zero garbage.

The reduced `src/sw_core.cy` is a 4-cell 1D wave core used as the all-input
proof and certificate target (`wave_core_step`, 4 cells = 8 i64 inputs =
512 input bits).

## Initial fields from real data

`data/era5_10x10_2024-01-01.json` (120,175 bytes, SHA-256
`a8881e25e87bec9e59f37af2c4157e3f2f5af3e882f55a71d2cb1476a887ea98`) holds
ERA5 reanalysis values from the Open-Meteo archive for
`2024-01-01T00:00` UTC on a 10x10 request grid 30..48 N x -45..0 E
(100 locations, row-major):

- `pressure_msl` (hPa) -> height anomaly `h0 = p - mean(p)` in centi-hPa.
- `wind_speed_10m` (km/h) and `wind_direction_10m` (degrees) -> integer
  eastward/northward wind anomalies `(u, v)` using the fixed integer
  `SIN100K`/`COS100K` lookup table in `tools/wind_table.rs` and integer
  division; the mean is removed.

All parsing is pure integer (decimal strings rounded half-up to hundredths).
No floating point is used in the model, scores, hashes, or adjoint checks.
Measured input ranges: pressure 98220..102220 centi-hPa, wind speed up to
7440 centi-km/h, direction 16..357 degrees, height anomaly -3131..869,
u anomaly -4821..5082, v anomaly -2318..3346.

## Exact integer adjoint

One leapfrog step has coefficient `1/2` on neighbor differences, so scaling
the tangent state by `2` gives an integer linear map `A`. For a perturbation
`d` that is a multiple of `2^K`, the exact integer difference over `K` steps
satisfies `2^K * (Q^K(x+d) - Q^K(x)) = A^K d`. `reverse_earth adjoint`
checks:

- `<A^16 v, w> = <v, (A^T)^16 w>` (residual 0, nonzero value),
- finite-difference identity over 6 steps with scale 64 (residual 0),
- exact gradient of a final-state linear objective (residual 0).

## Proof and certificate scope

- `src/shallow_water.cy`: `revcheck`, `rev_emit`, `therm`, `revtrain`,
  `adiabatic` (2,093,600 gates, 537,600 wires, garbage 0).
- `src/sw_core.cy`: all-input `prove` for all `2^512` inputs, C11 re-check,
  `certify` / `certify --check`, `xlate` (source + stored netlist),
  `enc_rev`, `adiabatic` (28,240 gates, 7,168 wires, garbage 0).

No full all-input proof or certificate is claimed for the 10x10 kernel.
