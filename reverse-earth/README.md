# Reverse-Time Earth 2

Exact-reversible, all-integer fixed-point rotating shallow-water core with an
exact integer adjoint. Pure Rust + `.cy` + bash; no Python, no floating point
in the model, scores, hashes, or adjoint checks.

## What is measured (all numbers reproduced by `make prove`)

- **Real initial fields.** 10x10 grid of ERA5 reanalysis from the Open-Meteo
  archive for `2024-01-01T00:00` UTC over 30..48°N, -45..0°E (100 locations):
  mean sea level pressure, 10 m wind speed, and 10 m wind direction. Data
  SHA-256 `a8881e25e87bec9e59f37af2c4157e3f2f5af3e882f55a71d2cb1476a887ea98`,
  120,175 bytes. Integer ranges: pressure 98220..102220 centi-hPa, wind speed
  up to 7440 centi-km/h, direction 16..357°, height anomaly -3131..+869
  centi-hPa, `u` anomaly -4821..5082, `v` anomaly -2318..3346. Details and the
  exact query are in `data/SOURCES.md`.
- **Model.** Linear rotating shallow-water leapfrog on a 10x10 periodic torus,
  doubled state `(cur, prev)`, **600 i64 fields** (100 cells) stored as
  `x + BIAS` (`BIAS = 2^50 = 1125899906842624`) so the logical `shr(x, 1)` in
  `.cy` is exact floor division by two on nonnegative stored values. Scaling
  `2*dt*f = 1`, `dt/dx = 1/2`; central differences. Wind is converted with a
  fixed integer sin/cos lookup table (`tools/wind_table.rs`).
- **Forward + exact rewind.** **10,000 steps forward, then 10,000 `uncall`
  steps** in both the VM and the independent Rust reference: `xor_diff = 0`,
  `rewind_max_delta = 0`, `recovered 1`. Initial digest == rewound digest
  `-7469945262035820451`; forward digest `-5987369560349206378` matches the
  VM bit-for-bit. **48,000,000 checkpoint bytes avoided** (no saved time
  levels; `10,000 × 600 fields × 8 B`).
- **Sanity invariants.** Area-mean height is conserved exactly
  (`sum_h_initial = sum_h_forward = 112589990684262420`,
  `area_mean_conserved 1`). The anomaly stays bounded (max abs over the run
  `9853`; final range `-6168..5368`). Plain L2 energy is reported as bounded,
  not constant (leapfrog preserves a modified invariant): initial
  `720786013`, forward `1013594502`, min `593802545`, max `1523938801`.
  All stored values stayed in `1125899906832771..1125899906852465`
  (`all_stored_positive 1`).
- **Exact integer adjoint (600 dimensions).** One step has coefficient 1/2 on
  neighbor differences; scaling the tangent state by 2 gives an integer
  linear map `A`.
  - Adjoint identity for 16 steps: `<A^16 v, w> = <v, (A^T)^16 w> = 1212223`,
    residual `0` (nontrivial).
  - Exact finite difference: for perturbations `d` that are multiples of
    `2^6 = 64`, `2^6 * (Q^6(x+d) - Q^6(x)) = A^6 d`, residual `0` over all
    600 tangent components.
  - Exact gradient of a final-state linear objective via `(A^T)^6` matches
    `2^6 * (J(x+d) - J(x))` with residual `0` (`lhs = rhs = 155648`).
- **Benchmark (`--steps 100000`).** 100,000 forward + 100,000 inverse steps:
  47 ms forward, 50 ms inverse, 97 ms total,   **206,185,567 cell-steps/s**
  (Rust reference on the development host), `rewind_xor_diff 0`,
  `checkpoint_bytes_avoided 480000000`, `bench_ok 1`.

## Proofs and receipts

- **10x10 kernel (`src/shallow_water.cy`).** `check`; VM `run --cpu`
  deterministic across two runs; `revcheck` `max|Δ| 0.000000`; `rev_emit`
  **2,093,600 gates / 537,600 wires**, `garbage_bits_max 0`, Landauer floor
  `0.0 J`; `therm` passes declared bounds; `revtrain --steps 8` recovers
  bit-exact with 0 garbage; `adiabatic` recovery **7.380155720659819×** at
  1 µs power-clock period (7.31× @ 100 ns, 6.71× @ 10 ns, 3.67× @ 1 ns;
  circuit-level model). The emitted netlist JSON is 432,348,289 bytes raw
  (SHA-256 `bf3a3b73…c8687d0`); the pinned artifact is gzip (`-n -9`),
  **22,429,059 bytes**, SHA-256 `4709a8aa19b5035eec93fea4d9b609d2b23416fb96fdd762351631bea1557f50`,
  roundtrip digest is asserted in the harness.
- **4-cell 1D wave core (`src/sw_core.cy`).** 28,240 gates / 7,168 wires,
  garbage 0. All-input `prove` is machine-checked for all **2^512** inputs in
  **1 s** (under the 15 s ceiling; miter 42,579 vars / 152,194 clauses) and
  re-checked PASS by the standalone C11 checker `tools/verify_proof_c11`;
  `xlate` passes 96 cases / 768 leaves on source and stored netlist;
  `enc_rev` is faithful with inverse labels, **306,784 table entries** and
  **0** wrong-key collisions; `certify` verdict `CERTIFIED` with all 17 claim
  groups held and `certify --check` re-verifies; `adiabatic` recovery
  **7.216575628151359×** at 1 µs. Proof SHA-256
  `b5dc79571c3a994af27b320eeb5157586dd96fe49348e73be74c65c841c85619`,
  certificate SHA-256 `cf8b1daf4ac5544c877c822612954bee49c8a775d6c4ca30708f4ddc96aa3f7f`.
- **Fail-closed negative controls.** Tampering one gate in the core netlist
  makes `xlate` fail; truncating the proof makes the C11 checker fail;
  changing a claim in the certificate makes `certify --check` fail
  (`certificate claims broken`); changing the source after certification
  voids it (`source changed since certification`); a tampered data byte is
  caught by the SHA-256 pin; tampering one SHA-256SUMS line makes
  `shasum -c` fail. Truncated, bad-token, and missing data files are
  rejected. All are asserted by `tests/prove_earth.sh`.
- **Determinism.** `emit`, `rev_emit`, the VM run, and the Rust reference are
  all re-run and byte-compared in the harness.

## Reproduce

```sh
make prove        # builds, regenerates, runs every gate and negative control (~90 s)
make verify       # re-checks SHA256SUMS and key artifact receipts
```

Expected tail: `== prove_earth PASS ==` (exit 0). Key artifacts:
`artifacts/SUMMARY.txt`, `artifacts/report.json`, `SHA256SUMS`,
`artifacts/certs/sw_core.cert.json`, `artifacts/proofs/wave_core_step.proof.json`,
`artifacts/sw_core.enc.json`, `artifacts/sw_core.net.json`,
`artifacts/shallow_water.net.json.gz`, `artifacts/shallow_water.adi.json`,
`artifacts/bench.json`, and logs under `artifacts/logs/`. The repo keeps the
large 10x10 netlist only gzipped and removes the temporary raw JSON from
`build/` after each run.

Tools:

- `build/reverse_earth emit` — regenerate `src/shallow_water.cy` and
  `src/sw_core.cy` from the pinned data file.
- `build/reverse_earth run [--steps N]` — Rust reference: forward + inverse
  steps, digests, invariants, rewind checks (default 10,000).
- `build/reverse_earth adjoint` — exact adjoint identity, finite-difference
  and gradient checks.
- `build/reverse_earth verify-data` — parse and validate the pinned ERA5 grid.
- `build/reverse_earth bench --steps N` — timings and throughput JSON
  (schema `reverse-earth/bench/2`).
- `build/reverse_earth tamper in out` — flip one numeric gate token for the
  negative control.

## Honest limits

See `docs/LIMITS.md` for the full list. Short form:

- Coarse **linear** barotropic/rotating shallow-water core on a 10x10
  periodic torus, not a nonlinear primitive-equation or operational NWP model,
  and not compared against observed forecasts. "Sanity" means exact parity
  with an independent reference, exact area-mean conservation, and bounded
  evolution from real reanalysis fields.
- Real ERA5 fields are reduced to integer anomalies on the 10x10 torus; wind
  conversion uses a fixed integer table. Plain L2 energy is bounded, not
  conserved.
- `certify` and the all-input `prove` cover the 4-cell core, not the
  2,093,600-gate 10x10 kernel. The 10x10 kernel is covered by `revcheck`,
  `rev_emit`, `therm`, `revtrain`, `adiabatic`, and VM-vs-Rust parity.
- Fixed-point `shr` arithmetic is a discrete scheme. The finite-difference
  identity requires perturbations that are multiples of `2^6` for 6 steps.
- `checkpoint_bytes_avoided` is an accounting figure. Bench throughput is one
  host measurement. Adiabatic recovery is a circuit-level model, not silicon.
- The C11 checker is the pinned prebuilt binary copied from the Coyote-Apple
  toolchain's `fisher-bijection-vs-degeneracy` trusted base.

## License

Source-available proprietary; see `LICENSE`.
