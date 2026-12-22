# Quantum ECC / Shor research dossier for coyote-apple

This file collects the papers, specifications, code repositories, and
resource numbers needed to turn the current reversible stratum into a
pipeline that can express and emit a Shor ECDLP circuit, plus the honest
hardware limit.

## 0. Bottom line

- The logical target is now **under 1,200 qubits and 90 million Toffoli
  gates** for 256-bit ECC (Babbush et al., PRX Quantum 2026), down from
  **2,330 logical qubits and 1.26e11 Toffoli** in Roetteler et al. 2017.
- Those are logical, error-free circuit counts. Physical fault-tolerant
  runs still need roughly **10^5 to 10^7 physical qubits**, depending on
  architecture and assumptions.
- coyote-apple can own pieces 1-3 in software:
  1. reversible modular arithmetic and point-addition circuits,
  2. a quantum gate / linear-wire IR,
  3. OpenQASM 3 / QIR emitters with resource accounting.
- Piece 4 (actual polynomial-time Shor speedup) requires fault-tolerant
  quantum hardware. A classical VM cannot provide the speedup. A compiler
  should emit a portable circuit, report logical resources, and refuse to
  claim a run without a real quantum backend.

---

## 1. Reversible modular arithmetic and ECC point addition

### Key papers

- **Roetteler, Naehrig, Svore, Lauter (2017), "Quantum Resource Estimates
  for Computing Elliptic Curve Discrete Logarithms"**
  - arXiv: https://arxiv.org/abs/1706.06752
  - PDF: https://eprint.iacr.org/2017/598.pdf
  - Gives reversible modular addition, multiplication, inversion, and
    affine Weierstrass point addition.
  - P-256: **2,330 logical qubits**, **1.26e11 Toffoli gates**,
    Toffoli depth 1.16e11.
  - P-192: 1,754 qubits / 5.30e10 Toffoli.
  - P-224: 2,042 qubits / 8.43e10 Toffoli.
  - P-384: 3,484 qubits / 4.52e11 Toffoli.
  - P-521: 4,719 qubits / 1.14e12 Toffoli.
  - General bound: `9n + 2*ceil(log2(n)) + 10` logical qubits and
    `448 n^3 log2(n) + 4090 n^3` Toffoli gates.
  - Modular inversion uses a reversible **Montgomery inverse /
    Kaliski binary extended Euclidean algorithm**. Affine coordinates
    are used, not projective/Jacobian, because projective representations
    are not unique and normalization costs come back.

- **Proos and Zalka (2003), "Shor's discrete logarithm quantum algorithm
  for elliptic curves"**
  - arXiv: https://arxiv.org/abs/quant-ph/0301141
  - Early construction; discusses reversible Euclidean inversion and the
    data-dependent-running-time problem.

- **Häner, Jaques, Naehrig, Roetteler, Soeken (2020), "Improved quantum
  circuits for elliptic curve discrete logarithms"**
  - arXiv: https://arxiv.org/abs/2001.09580
  - ePrint: https://eprint.iacr.org/2020/077
  - P-256: **2,124 logical qubits** (low-width) or **2,871 qubits** in a
    depth-optimized trade-off.
  - T-count reduced **119x**, T-depth reduced **54x** vs RNSL.
  - Uses windowing, adaptive uncomputation, and a reformulated binary
    Euclidean inversion circuit.
  - Public Q# implementation (MIT):
    https://github.com/microsoft/QuantumEllipticCurves

- **Gidney (2019), "Windowed quantum arithmetic"**
  - arXiv: https://arxiv.org/abs/1905.07682
  - Lookup-table windowing for arithmetic and scalar multiplication.

- **Cuccaro, Draper, Kutin, Moulton (2004), "A new quantum
  ripple-carry addition circuit"**
  - arXiv: https://arxiv.org/abs/quant-ph/0410184
  - CDKM adder: one ancilla, linear depth. Often cited as
    `2n+O(1)` Toffolis, `5n+O(1)` CNOTs, depth `2n+O(1)`.
  - Modular addition = reversible add/sub plus conditional correction;
    the bare adder is not modular by itself.

- **Draper et al. (2004), "A logarithmic-depth quantum carry-lookahead
  adder"**
  - arXiv: https://arxiv.org/abs/quant-ph/0406142

- **Rines and Chuang (2018), "High Performance Quantum Modular
  Multipliers"**
  - arXiv: https://arxiv.org/abs/1801.01081
  - Reversible modular multipliers from exact division, Montgomery
    reduction, and Barrett reduction.
  - Table notes in-place modular multipliers around `3n` to `5n`
    qubits and `4n^2` to `20n^2` gates for ripple/prefix variants.

- **Van Meter et al. / constant-optimized modular multiplication and
  exponentiation**
  - Rinton PDF: https://www.rintonpress.com/xxqic12/qic-12-56/0361-0394.pdf

- **Litinski (2023), "How to compute a 256-bit elliptic curve private
  key with only 50 million Toffoli gates"**
  - arXiv: https://arxiv.org/abs/2306.08585
  - Baseline single instance: 3,000 logical memory qubits + workspace
    (about 6,000 total logical qubits), 109 million Toffolis per key.
  - With parallel instances / amortization: about `(44 + 65/k)`
    million Toffolis per key, reaching 50 million.
  - Active-volume photonic architecture: 6,000 modules x 1,152 physical
    qubits = about 6.9 million physical qubits, one key every 10 minutes
    at 10 microsecond code cycle and 10% of threshold.
  - Strict 2D-local baseline needs more qubits and about 38 hours per key.

- **Babbush, Zalcman, Gidney, Broughton, Khattar, Neven, Bergamaschi,
  Drake, Boneh (2026), "Securing Elliptic Curve Cryptocurrencies against
  Quantum Vulnerabilities: Resource Estimates and Mitigations"**
  - PRX Quantum 7, 031001 (2026):
    https://journals.aps.org/prxquantum/abstract/10.1103/j3xf-bw18
  - arXiv: https://arxiv.org/abs/2603.28846
  - ePrint: https://eprint.iacr.org/2026/625
  - secp256k1: **<=1,200 logical qubits + <=90 million Toffoli** or
    **<=1,450 logical qubits + <=70 million Toffoli**.
  - With 0.1% physical error rate and planar connectivity: minutes on
    **fewer than 500,000 physical qubits**.
  - Google summary:
    https://research.google/blog/safeguarding-cryptocurrency-by-disclosing-quantum-vulnerabilities-responsibly

- **2026 follow-up circuits**
  - "New Quantum Circuits for ECDLP: Breaking Prime ECC in Minutes",
    ePrint 2026/106: https://eprint.iacr.org/2026/106
  - "Optimized Point Addition Circuits for Elliptic Curve Discrete
    Logarithms", arXiv: https://arxiv.org/abs/2606.02235
    implementation: https://gitlab.inria.fr/capsule/qarton-projects/ec-point-addition
  - "Validation of Quantum Elliptic Curve Point Addition Circuits"
    (Qualtran validation, fixes Litinski circuit ancilla issues):
    https://arxiv.org/abs/2506.03318
  - "ECDSA.Fail: Open Autoresearch for Optimizing Elliptic-Curve Point
    Addition in Shor's Algorithm":
    https://arxiv.org/abs/2609.09582
  - "Computing 256-bit elliptic curve discrete logarithms in 26 days on
    a fault-tolerant trapped-ion quantum computer with 20,000 qubits":
    https://eprint.iacr.org/2026/1916
  - "Shor's algorithm is possible with as few as 10,000 reconfigurable
    atomic qubits": https://arxiv.org/abs/2603.28627
  - Cat-qubit estimate: 126,133 cat qubits, 9 hours:
    https://link.aps.org/doi/10.1103/PhysRevLett.131.040602

### Reference implementations to port or test against

- **Microsoft QuantumEllipticCurves (Q#, MIT)** —
  https://github.com/microsoft/QuantumEllipticCurves
  Contains the arXiv:2001.09580 circuits: modular arithmetic, modular
  inversion, affine Weierstrass point addition, resource estimation.
- **Qualtran ECC bloqs** —
  https://github.com/quantumlib/Qualtran
  `bloqs/cryptography/ecc`; see validation paper and PRs 1489 / 1666.
- **Qiskit arithmetic library** —
  https://github.com/Qiskit/qiskit/tree/main/qiskit/circuit/library/arithmetic
  QFT, ripple-carry/Draper adders. Note: Qiskit's `ModularAdderGate` is
  modulo `2^n`, not a general prime modulus.
- **Quipper arithmetic/QFT libraries** —
  https://www.mathstat.dal.ca/~selinger/quipper/doc
- **Qrisp modular arithmetic** (Montgomery) —
  https://www.qrisp.eu/reference/Quantum%20Types/QuantumModulus.html

### Implementation notes for coyote-apple

1. **Width support.** Current `rev host fn` supports `i64`, `u32`,
   `u128`, `i128`. P-256 needs 256-bit limbs. Add a fixed-width limb
   type or use four `u64`/`i64` state fields in a struct with explicit
   carry handling.
2. **Reversible modular addition.** Build on CDKM/Cuccaro:
   - compute `a + b`,
   - compare with `p` and conditionally subtract `p`,
   - uncompute comparison ancilla.
   - Model as a composed rev function and check with `revcheck`,
     `rev_emit`, `therm`, and `prove`.
3. **Modular multiplication.** Choose one:
   - double-and-add with controlled adds (more qubits, fewer lookup
     structures),
   - Montgomery or Barrett reduction (fewer gates with more ancillas),
   - windowed lookup (Gidney/Häner) for the final low-Toffoli circuit.
4. **Modular inversion.** Options:
   - fixed-round reversible binary extended GCD / Kaliski Montgomery
     inverse (what RNSL and Häner analyze),
   - Fermat `a^(p-2) mod p` via an addition chain, built from repeated
     reversible modular multiplications/squarings.
   - Model the input-independent fixed-round version; data-dependent
     loops cannot be uncomputed coherently.
5. **Point addition.** Prefer affine Weierstrass formulas for final
   resource count, matching RNSL/Häner. Projective/Jacobian coordinates
   may reduce inversions but representations are non-unique and
   normalization/uncomputation can erase the win. Prove both paths if
   explored.
6. **Garbage / ancilla discipline.** Every ancilla must uncompute
   coherently before measurement. `rev_emit` already tracks
   `garbage_bits` and Landauer floor; enforce `garbage_bits = 0` for
   ECC kernels and fail `therm` otherwise.
7. **Verification ladder.** Existing `revcheck`, `rev_emit`, `prove`,
   `xlate`, `certify`, `therm` are the right gates. Use the Q#
   QuantumEllipticCurves vectors and Qualtran bloqs as independent test
   oracles.

---

## 2. Non-classical quantum gates and linear wire rules

### Specs and papers

- **OpenQASM 3** —
  - Paper: Cross et al., "OpenQASM 3: A Broader and Deeper Quantum
    Assembly Language", ACM TQC 3(3), 2022, arXiv:2104.14722,
    https://arxiv.org/abs/2104.14722
  - Spec 3.1: https://openqasm.com/
  - Repo/spec: https://github.com/openqasm/openqasm
  - Standard gates: https://openqasm.com/language/standard_library.html
  - Gate semantics: `H`, `S` (`diag(1,i)`), `T` (`diag(1,e^{i pi/4})`),
    `Rz(theta) = exp(-i theta Z/2)`, Z-basis `measure` into a classical
    bit.

- **QIR** —
  - Repo/spec: https://github.com/qir-alliance/qir-spec
  - Overview: https://github.com/qir-alliance/qir-spec/blob/main/specification/README.md
  - QIR 1.0 added Base and Adaptive profiles and Ordered/Labeled output
    schemas. QIR is LLVM-based and does not mandate one gate set.

- **Quantum language type systems / no-cloning** —
  - Silq (PLDI 2020), linear type system for no-cloning and safe
    uncomputation: https://files.sri.inf.ethz.ch/website/papers/pldi20-silq.pdf
    DOI: 10.1145/3385412.3386007
  - QWIRE (POPL 2017), core language for quantum circuits:
    https://dl.acm.org/doi/10.1145/3009837.3009894
  - Selinger and Valiron, quantum lambda calculus with classical
    control: https://arxiv.org/abs/cs/0404056
  - Linear dependent type theory for quantum programming:
    https://arxiv.org/abs/2004.13472
  - Q# memory management (`use` clean qubits, `borrow` dirty qubits,
    scoped allocation): https://github.com/microsoft/qsharp-language/blob/main/Specifications/Language/2_Statements/QuantumMemoryManagement.md
    and Q# language paper arXiv:2206.03532. Important: Q# does **not**
    enforce linear typing; it uses scoped resource rules. Silq is the
    explicit linear/uncomputation type-system reference.

- **QFT** —
  - Standard circuit = Hadamards + controlled phase rotations (+ swaps).
  - Qiskit QFT reference:
    https://quantum.cloud.ibm.com/docs/en/api/qiskit/qiskit.circuit.library.QFT
  - IBM phase-estimation lesson:
    https://quantum.cloud.ibm.com/learning/courses/fundamentals-of-quantum-algorithms/phase-estimation-and-factoring/phase-estimation-procedure

- **Clifford+T / resource metrics** —
  - XAG synthesis into Clifford+T:
    https://www.nature.com/articles/s41534-021-00514-y
  - T-count lower bounds / definitions:
    https://arxiv.org/abs/1308.4134

### Implementation notes for coyote-apple

- Keep the existing classical reversible netlist (NOT/CNOT/Toffoli) for
  `rev_emit`. Add a **quantum IR** layer whose gate enum includes:
  `X`, `Z`, `H`, `S`, `Sdg`, `T`, `Tdg`, `Rz(theta)`, `CNOT`,
  `CZ`, `CCX`, `Swap`, `Measure`.
- Type every qubit as a linear token:
  - no `clone`/`copy`,
  - one value per wire,
  - CNOT duplicates information only through an allowed gate, not through
    expression reuse,
  - measurement consumes a quantum wire and yields a classical bit,
  - a wire cannot be reused after measurement.
- Track ancilla lifetime and entanglement ownership in the IR. Require
  explicit uncompute scope before measurement, or reject the circuit.
- Separate **classical reversible lowering** from **quantum lowering**.
  The current `rev_emit` produces a permutation netlist; Shor needs
  superposition, so do not pretend the classical VM gives a speedup.

---

## 3. Quantum circuit emitter backend

### Candidate formats and tools

- **OpenQASM 3.1**: emit source with qubits, classical bits, gates,
  barriers, measurements. Rust parser candidate:
  https://github.com/Qiskit/openqasm3_parser (Apache-2.0, Rust 1.79+).
- **QIR**: emit LLVM IR using `__quantum__qis__*` and
  `__quantum__rt__*` calls. Python helper: https://github.com/qir-alliance/pyqir.
- **Qiskit / Qiskit Runtime**: target-ISA circuit with native gates,
  coupling map, measurement. Runtime does not accept arbitrary logical
  Clifford+T directly; transpilation/layout is required.
- **Tket / tket2**: hardware-agnostic compiler passes; tket2 is Rust:
  https://github.com/Quantinuum/tket2 and https://docs.rs/tket/latest/tket
  (Apache-2.0).
- **Caterpillar**: XAG to Clifford+T, C++:
  https://github.com/gmeuli/caterpillar (MIT).
- **RevKit**: reversible synthesis/optimization/equivalence:
  https://msoeken.github.io/revkit.html
- **RevLib**: reversible benchmarks:
  https://www.revlib.org/
- **LIGHTER-R**: 4x4 S-box reversible optimization:
  https://github.com/vdasu/lighter-r
- **Stim**: stabilizer/QEC simulator and `.stim`/`.dem` formats:
  https://github.com/quantumlib/Stim (not a general QPU runtime).
- **Qiskit Aer** and **qsim** for state-vector simulation at small
  widths.

### Hardware targets and their requirements

- **Amazon Braket**: OpenQASM 3 or SDK circuit; device native gates and
  verbatim boxes; 5 MB task limit; results are shots or result types.
  https://docs.aws.amazon.com/braket/latest/developerguide/braket-openqasm-supported-features.html
- **IBM Qiskit Runtime**: ISA circuit in a primitive PUB (Sampler /
  Estimator); needs native basis gates, coupling map, layout.
  https://quantum.cloud.ibm.com/docs/guides/get-started-with-sampler
- **Quantinuum Helios**: accepts QIR bitcode or HUGR/Guppy; Adaptive QIR
  supported; server transpiles to native gates.
  https://docs.quantinuum.com/nexus/trainings/notebooks/basics/qir/index.html
- **IonQ**: QIS JSON or native JSON (`gpi`, `gpi2`, `ms`/`zz`), or
  OpenQASM 3 job type `ionq.qasm3.v1`.
  https://docs.ionq.com/api-reference/v0.4/openqasm3
- **Google Willow / Cirq**: static Cirq circuit via Quantum Engine;
  access restricted; early access disallowed adaptive mid-circuit
  feedback circuits.
  https://quantumai.google/cirq/google/engine

### Implementation notes for coyote-apple

- Add a `quantum` target/backend with two emitters:
  - `qasm3` (portable source),
  - `qir` (LLVM bitcode/source for Q# / Quantinuum / Microsoft stacks).
- Report for every emitted circuit:
  - logical qubit count,
  - classical bit count,
  - T-count, T-depth, Toffoli count, CNOT count,
  - total gate count and circuit depth,
  - ancilla count and garbage bits,
  - optional physical estimate for a named architecture.
- Validate small circuits with a built-in state-vector simulator and
  stabilizer tests. For ECC kernels, validate classical action on
  basis inputs first, then full quantum simulation at toy width.
- Keep the target backend capability-gated. If a backend is not
  registered, do not claim execution.

---

## 4. Fault-tolerant quantum hardware

### Numbers and papers

- **Surface code threshold and overhead**:
  - Circuit-level threshold around 0.7-1%.
  - Rotated surface code logical patch uses about `d^2` data qubits plus
    ancillas, roughly `2 d^2` total device qubits per patch.
  - Approximate model: `P_L(d) ~ 0.1 d (p/0.01)^((d+1)/2)`.
  - Google Willow: 105 physical qubits, distance-7 surface code with 101
    qubits, 0.143% logical error per cycle, suppression factor
    `Lambda = 2.14`, 1.1 microsecond cycle.
    https://www.nature.com/articles/s41586-024-08449-y

- **Magic-state distillation**:
  - 15-to-1 protocol: `p_out ~ 35 p_in^3`.
  - Litinski, "A Game of Surface Codes":
    https://arxiv.org/abs/1808.02892
  - Factories and storage can dominate the physical footprint.
  - PureMagic / factory studies:
    https://arxiv.org/abs/2512.06484

- **Physical ECC estimates**:
  - Roetteler et al. 2017: logical only (2,330 qubits, 1.26e11 Toffoli).
  - Litinski 2023: about 6.9 million physical qubits, 10 minutes per key
    in active-volume architecture, or strict 2D-local 38 hours/key.
  - Babbush et al. 2026: under 500,000 physical qubits, minutes, with
    0.1% error rate and planar superconducting connectivity.
  - Neutral atoms (2026): roughly 10k-26k physical qubits, days to
    months: https://arxiv.org/abs/2603.28627
  - Trapped ions (2026): about 19,397 physical qubits, 26 days per
    attempt: https://eprint.iacr.org/2026/1916
  - Cat qubits (2023): 126,133 cat qubits, 9 hours:
    https://link.aps.org/doi/10.1103/PhysRevLett.131.040602

- **Hardware status (2025-2026)**:
  - **Google Willow**: 105 qubits, below-threshold surface-code memory
    demonstrated; public access restricted through Quantum Engine.
  - **Quantinuum Helios**: launched Nov 2025, 98 physical Ba+ qubits,
    reported 48 error-corrected logical qubits and 50 error-detected
    logical qubits; roadmap Sol 2027, Apollo 2029.
    https://docs.quantinuum.com/systems/_static/assets/data_sheets/Quantinuum%20Helios%20Product%20Data%20Sheet.pdf
  - **IBM**: roadmap targets Starling 2029 with 200 logical qubits and
    100 million operations, Blue Jay 2033 with 2,000 logical qubits.
    Uses qLDPC codes.
    https://www.ibm.com/roadmaps/quantum
  - **IonQ**: roadmap targets 800 logical qubits 2027 and 1,600 logical
    qubits 2028. https://ionq.com/roadmap
  - **Microsoft**: Majorana 2 topological claims, disputed by outside
    critiques. Treat as research, not a current ECC substrate.

### What coyote-apple cannot do in software

- It cannot create coherent superposition or measurement on classical
  silicon.
- Simulating Shor at P-256 width needs an exponential state-vector
  (`2^2330` amplitudes), which is physically impossible.
- The only real path to polynomial-time Shor ECC is fault-tolerant
  quantum hardware. A compiler's job is to emit a correct, optimized
  logical circuit and target that hardware correctly.

---

## 5. Suggested build order for coyote-apple

### Milestone A — reversible ECC arithmetic in `rev` (no quantum yet)

1. Add 256-bit/multi-limb fixed-width support in the reversible stratum.
2. Implement and verify:
   - reversible modular addition mod p,
   - reversible modular multiplication (Montgomery or windowed),
   - reversible modular inversion (binary EEA/Kaliski fixed rounds),
   - controlled elliptic-curve point addition.
3. Require `revcheck --tol 0`, `rev_emit`, `prove`, `therm` with
   `garbage_bits = 0`, `certify --check`.
4. Use Microsoft QuantumEllipticCurves and Qualtran ECC as test oracles.

### Milestone B — quantum IR and linear types

1. Add `H`, `S`, `T`, `Rz`, `measure` and QFT decomposition.
2. Type qubits linearly (no clone; measurement consumes).
3. Track ancilla uncomputation and entanglement ownership.
4. Add a state-vector simulator for small circuits and a resource
   counter (qubits, T-count, T-depth, Toffoli count, depth).

### Milestone C — emitters and backend

1. `coyote-apple quantum emit --target qasm3` (OpenQASM 3.1).
2. `coyote-apple quantum emit --target qir` (LLVM/QIR).
3. Validate with Qiskit `openqasm3_parser`, tket2, or Qiskit Aer at toy
   width; validate ECC kernels against Q#/Qualtran vectors.
4. Add target adapters for Braket/IonQ/Quantinuum/Qiskit Runtime and a
   capability error if hardware is not configured.

### Milestone D — hardware run

1. Requires an actual fault-tolerant QPU provider.
2. Emit target-compatible circuit and run only then.
3. Keep the claim honest: logical estimate != executed break.

### Immediate next code target

Add a toy quantum Shor/ECDLP circuit path first (small curve/field),
verify against a state-vector simulator, then scale arithmetic width.
Do not claim P-256 break capability until Milestone A kernels pass
equivalence tests at full width and the quantum IR/emitter has a
validated circuit.
