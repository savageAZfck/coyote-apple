# Limits — Reverse-Time Earth 2

- **Coarse linear core, not a weather model.** This is a linear rotating
  shallow-water leapfrog on a periodic 10x10 torus with fixed dimensionless
  scaling (`2*dt*f = 1`, `dt/dx = 1/2`). It is not a nonlinear
  primitive-equation model, not an operational forecast model, and it is not
  compared against observed forecasts or reanalysis trajectories. "Sanity"
  means exact parity with the independent Rust reference, exact area-mean
  conservation, and bounded evolution.
- **Real but coarse initial data.** The 100-point ERA5 grid (pressure, 10 m
  wind speed and direction at one time slice) is real reanalysis data, but
  the fields are reduced to integer anomalies on a 10x10 periodic torus.
  Wind is converted with a fixed integer sin/cos table and integer division.
  The `h` field is a pressure-deviation proxy, not a calibrated free-surface
  height.
- **Fixed-point discrete scheme.** `shr` rounding is a discrete scheme, not
  exact real-number shallow-water dynamics. Exactness claims are about the
  integer kernel and its integer linearization. The finite-difference
  identity needs perturbations that are multiples of `2^6` for 6 steps.
  Plain L2 energy is bounded, not conserved (leapfrog conserves a modified
  quadratic invariant); the reported energy range is a measurement, not a
  conservation claim.
- **Proof/certificate scope.** The all-input proof (`2^512` inputs) and the
  certificate cover the 4-cell 1D core `src/sw_core.cy`, not the 2,093,600-gate
  10x10 kernel. The 10x10 kernel is covered by `revcheck`, `rev_emit`,
  `therm`, `revtrain`, and `adiabatic`, plus VM-vs-Rust parity on the
  measured run.
- **Checkpoint figure is accounting.** `checkpoint_bytes_avoided` is
  `steps * 600 fields * 8 B` (48,000,000 B for 10,000 steps; 480,000,000 B
  for the 100,000-step bench): it counts forward state that is not saved
  because the inverse recomputes it.
- **Benchmark is a host measurement.** Cell-step throughput (206,185,567
  cell-steps/s) and 47/50 ms wall times are one run on the development host
  (Rust reference, `--release`), not a portable performance claim.
- **Adiabatic recovery numbers** are a circuit-level power-clock model over
  the emitted logical netlist, not measurements of silicon.
- **Encrypted reversal** (`enc_rev`) uses the toolchain's deterministic
  test-key mode for reproducibility, not a network protocol.
- **Data snapshot.** The ERA5 values are a single 2024-01-01T00:00 UTC slice
  fetched from the Open-Meteo archive and pinned by SHA-256; the file is not
  fetched during `make prove`.
- **Trusted border.** The C11 proof checker is a pinned prebuilt binary
  (`tools/verify_proof_c11`) copied from the Coyote-Apple toolchain's
  `fisher-bijection-vs-degeneracy` trusted base.
