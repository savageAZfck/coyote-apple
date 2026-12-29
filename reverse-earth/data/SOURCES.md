# Source data — Reverse-Time Earth 2

## Real initial fields used by the 10x10 run

- Source: Open-Meteo Historical Weather API (ERA5 reanalysis archive).
- Endpoint: `https://archive-api.open-meteo.com/v1/archive`
- Request grid: 10 latitudes `30, 32, ..., 48` N by 10 longitudes
  `-45, -40, ..., 0` E (100 locations, row-major order), queried for
  `start_date=2024-01-01&end_date=2024-01-01&timezone=UTC` with
  `hourly=pressure_msl,wind_speed_10m,wind_direction_10m`.
- Variables: hourly `pressure_msl` (hPa), `wind_speed_10m` (km/h), and
  `wind_direction_10m` (degrees).
- Time slice used: `2024-01-01T00:00` UTC (the first value of every
  24-hour array).
- Local file: `data/era5_10x10_2024-01-01.json`
- SHA-256: `a8881e25e87bec9e59f37af2c4157e3f2f5af3e882f55a71d2cb1476a887ea98`
- Size: 120,175 bytes (100 location objects, 24 hourly values each).
  The archive returns each location's nearest grid-cell coordinate and
  elevation with the requested point's hourly series.

## Integer conversion (no floating point)

Each decimal value is parsed as an exact integer in centi-units (hundredths,
half-up rounding past two decimals).

- Height: `h0[r,c] = pressure_msl[r,c] - mean(pressure_msl)` in centi-hPa.
  Measured range: -3131 .. +869 centi-hPa (pressure 98220..102220).
- Wind: `wind_direction_10m` is converted to integer degrees with
  `deg = (value + 50) / 100`; eastward/northward components use the fixed
  `SIN100K`/`COS100K` table in `tools/wind_table.rs` (meteorological
  direction: wind FROM `deg`), with integer division by 100000. The grid
  mean is removed: `u0 = u - mean(u)`, `v0 = v - mean(v)`.
  Measured: wind speed up to 7440 centi-km/h, direction 16..357 degrees,
  `u` anomaly -4821..5082, `v` anomaly -2318..3346.

All 600 stored fields are `value + BIAS` with
`BIAS = 2^50 = 1125899906842624`.

## Model and scope

The kernel solves the linear rotating shallow-water equations on a 10x10
periodic torus with leapfrog time stepping and doubled state `(cur, prev)`:

```
du/dt =  f v - dh/dx
dv/dt = -f u - dh/dy
dh/dt = -(du/dx + dv/dy)
```

Dimensionless scaling: `2*dt*f = 1`, `dt/dx = 1/2`, central differences.
Stored values are `x + BIAS`, so the Coyote logical shift `shr(x,1)` on
nonnegative stored fields is exact floor division by two. The bias is
removed analytically in every update; no floating point is used anywhere in
the model, scores, hashes, or adjoint checks.

This is a coarse reduced linear barotropic/rotating shallow-water core, not
an operational weather model and not a claim about observed forecast
accuracy. See `docs/MODEL.md` and `docs/LIMITS.md`.
