# RevMachine

A production-hardened reversible computer stack in pure Rust, `.cy`, and bash.
One 80-word machine state, one assembler with macros/labels/data, one reference
oracle, and a compiler-derived inverse for the whole run: boot from all zeros,
run a real program, then `uncall` the kernel to un-boot to the exact power-on
image (`unboot diff = 0`). Schema `revmachine.v1`.

No Python. No floats in the machine. No snapshots: the inverse is derived by
`coyote-apple` from the forward program.

## Machine model

- **State** — 16 general i64 registers (`r0..r15`) + 64 i64 memory cells
  (`m0..m63`): **80 fields, 5,120 state bits**. User code has 15 registers
  (`r0..r14`); **`r15` is reserved** as the zero scratch for the `data`
  pseudo-op and is rejected anywhere else in user source.
- **ISA** — every instruction is a bijection on the full 80-word state:

  | asm | effect | inverse / why reversible |
  | --- | --- | --- |
  | `add rd, rs` | `rd += rs` (wrapping, `rd != rs`) | `sub` |
  | `sub rd, rs` | `rd -= rs` | `add` |
  | `xor rd, rs` | `rd ^= rs` | self-inverse |
  | `addi rd, imm` | `rd += imm` | `-= imm` |
  | `xori rd, imm` | `rd ^= imm` | self-inverse |
  | `swap rd, rs` | `rd <=> rs` | self-inverse |
  | `loadx rd, mK` | `rd ^= mK` | self-inverse |
  | `storex rd, mK` | `mK ^= rd` | self-inverse |
  | `tand rd, rs, rt` | `rd ^= rs & rt` | self-inverse (Toffoli-XOR) |
  | `txor rd, rs, rt` | `rd ^= rs ^ rt` | self-inverse (three-way XOR) |
  | `xshl rd, rs, imm` | `rd ^= rs << imm` (logical) | self-inverse; `imm` 0..=63 |
  | `xshr rd, rs, imm` | `rd ^= rs >> imm` (logical) | self-inverse; `imm` 0..=63 |
  | `xrotl rd, rs, imm` | `rd ^= rotl(rs, imm)` | self-inverse; `imm` 0..=63 |
  | `xrotr rd, rs, imm` | `rd ^= ror(rs, imm)` | self-inverse; `imm` 0..=63 |
  | `cswap ra, rb, rc` | if `bit0(rc)` then `ra <=> rb` | self-inverse; control distinct from targets |

  `cswap` lowers to a guarded conditional: `if bitand(rc, 1) == 1 { ra <=> rb }
  else { ra ^= 0 } fi (bitand(rc, 1) == 1)`. The assembler rejects
  non-bijective forms (`add r1, r1`, `xor r3, r3`, `xrotl r1, r1, 3`,
  self-swap), shared cswap controls, reserved `r15`, out-of-range shift counts,
  bad labels/macros, unknown ops, and unbalanced repeats with nonzero exit.
- **Assembler features** — `name`, `out`, `label name` or `name:` section
  markers (disassembler output), `macro NAME p1 .. p9 ... endmacro` with
  positional `$1..$9` expansion, `repeat N ... endrepeat` (constant-trip,
  expanded by the assembler; total expanded cap 20,000 instructions), and
  `data mK, imm` = `xori r15, imm; storex r15, mK; xori r15, imm` (net
  `mK ^= imm` from the zero boot state, scratch restored). Nesting: macros up
  to depth 8, repeat blocks up to depth 32; labels are top-level only.

## Scale and measured programs

Seven real programs, **3,450 instructions and 2,363,534 gates** in total.
Every program boots from zero, runs on the Coyote VM, matches the Rust
reference interpreter line-for-line, and un-boots all 80 fields to zero.

| program | instructions | gates | gzip netlist | representative output | un-boot diff |
| --- | ---: | ---: | ---: | --- | ---: |
| `fib` | 123 | 93,350 | 480 KB | `r0 = 1548008755920` (`F_60`), `r1 = 2504730781961` (`F_61`) | 0 |
| `checksum` | 76 | 59,855 | 305 KB | `r3 = -1686257656181457732`, `r5 = 4943283053238680412`, `m15 = r3` | 0 |
| `mulconst` | 39 | 51,356 | 269 KB | `r2 = m0 = 4567901193` (`123456789 * 37`, 36 additions) | 0 |
| `arx` | 966 | 333,748 | 1.8 MB | 64-round ARX mixer: `r0 = -1448379115013119443`, `r4 = 1979291076660587024`, `m1 = r0` | 0 |
| `mixer` | 1,074 | 381,908 | 2.0 MB | 64-round stream mixer: `r0 = 710867137105275051`, `m15 = 4131703408338449720` | 0 |
| `fold` | 651 | 207,587 | 1.1 MB | 48-round folded checksum: `r0 = 3357905912231096606`, `m23 = 8268148722764581231` | 0 |
| `permnet` | 521 | 1,235,730 | 5.8 MB | 42-layer controlled-swap network: `r0 = -3220770746325207972`, `r11 = 4794697086780616226`, `m0 = r0` | 0 |

Every program passes `check`, `revcheck` (`max|Δ| 0.000000`), `rev_emit`
(`garbage_bits_max = 0`, `landauer_floor_joules = 0.0`), and `therm`
(`garbage 0 bits`, `Landauer 0.000e0 J`). The full netlists are stored gzipped
with `gzip -n` and pinned by uncompressed SHA-256, gzip SHA-256, gate count, and
instruction count in `artifacts/nets/machine_*.summary.json`.

## Proved hardware specification kernels

Two small kernels are machine-checked for **all inputs** (2^192 each) and
independently re-checked by the pinned C11 proof checker:

| kernel | fn | gates / wires | all-input proof | C11 re-check | xlate | enc_rev |
| --- | --- | --- | --- | --- | --- | --- |
| `src/core.cy` | `op_mix` | 8,473 / 2,486 | 2^192 inputs; 5,466 lemmas; 3,153,413 propagations | PASS (5,466 lemmas, 6,351 propagations) | 56 cases / 112 leaves | 100,184 table entries, 100,184 wrong-key probes, 0 collisions |
| `src/isa_core.cy` | `op_new` | 7,013 / 1,666 | 2^192 inputs; 5,292 lemmas; 1,026,887 propagations | PASS (5,292 lemmas, 6,670 propagations) | 56 cases / 112 leaves | 75,296 table entries, 75,296 wrong-key probes, 0 collisions |

`op_new` exercises the extended instruction set: rotate/shift XOR, Toffoli XOR,
three-way XOR, add, and the guarded controlled swap. Both kernels certify
**CERTIFIED** (17/17 claims held) and re-certify with `certify --check`.
Tampered netlist digests and tampered gate lists are rejected by `xlate`;
truncated proof JSON is rejected by the C11 checker.

## Energy-recovery model receipts

`coyote-apple adiabatic --json` (default circuit model, not silicon):

| kernel | gates | recovery @1 µs |
| --- | ---: | ---: |
| `core` | 8,473 | 12.730317753264394× |
| `machine_fib` | 93,350 | 55.01510909039203× |
| `machine_arx` | 333,748 | 70.65519940202276× |

## Fuzz and benchmark receipts

- **Fuzz** — `revmachine fuzz --cases 200 --seed 1`: 200 random reversible
  programs, **9,895 operations**, 0 failures, byte-identical report on rerun.
  Unit tests add 7 Rust tests (`make test`), including per-instruction inverse
  and random-program round trips.
- **Benchmark** — `artifacts/bench.json` (reference interpreter, 20 iterations
  per program): 7 programs, 3,450 instructions, 2,363,534 gates; measured
  reference throughput 503–645 M ops/s per program (`arx` 568.2 M ops/s,
  `mixer` 577.3 M ops/s; timing varies with host load).

## CLI (`build/revmachine`)

| command | purpose |
| --- | --- |
| `gen <program.asm> <out.cy> [--json]` | assemble to `.cy` with atomic write; JSON receipt (schema `revmachine.v1`) |
| `eval <program.asm> [--json]` | Rust reference oracle: outputs, full 80-word states, un-boot check |
| `disasm <program.asm>` | expanded instruction listing with labels |
| `check <program.asm> [--json]` | parse/validate only; instruction and op-mix summary |
| `fuzz [--cases N] [--seed S] [--json <path>]` | deterministic random-program bijectivity and round-trip fuzzer |
| `bench [--nets DIR] [--iters N] [--json <path>] [program.asm ...]` | measured reference throughput + gate summaries |
| `--help` | usage; bad input exits nonzero (1 or 2) with a diagnostic |

## Reproduce

```sh
make build    # rustc tool + regenerate src/machine_*.cy
make test     # 7 Rust unit tests
make prove    # fail-closed harness (~25 s on this host), writes artifacts/
make verify   # re-run the fail-closed proof
make bench    # reference benchmark + artifacts/bench.json
make clean    # remove build/ and artifacts/
```

Requirements: `rustc`, `bash`, `perl`, `gzip`, `shasum`, and the pinned
`coyote-apple` binary (`COYOTE=/path/to/coyote-apple` overrides the default
`$HOME/coyote-apple/target/release/coyote-apple`).

## Files

- `programs/*.asm` — 7 assembly sources (`fib`, `checksum`, `mulconst`, `arx`,
  `mixer`, `fold`, `permnet`).
- `src/machine_*.cy` — generated machine kernels (do not edit).
- `src/core.cy`, `src/isa_core.cy` — proved instruction cores with `@budget`,
  `@xlate`, `@enc` directives.
- `tools/revmachine.rs` — assembler, generator, reference interpreter,
  disassembler, fuzzer, benchmark (std only).
- `tools/verify_proof_c11` — pinned standalone C11 proof checker (prebuilt).
- `tests/prove_machine.sh` — fail-closed harness: exact-line asserts, SHA-256
  pins, deterministic re-emission, 11 assembler/CLI negatives, xlate tamper
  negatives, truncated-proof negative.
- `LIMITS.md`, `SECURITY.md` — scope boundaries and threat model.
- `artifacts/` — logs, gzipped netlists + summaries, raw proofs/certs for the
  two cores, `bench.json`, `fuzz.json`, `receipts.txt`, 106-file
  `SHA256SUMS` (14 MB total).

## Measured receipts (`artifacts/receipts.txt`)

```text
revmachine measured receipts (schema revmachine.v1)
isa registers=16 memory=64 fields=80 state_bits=5120
core gates=8473 proved_all_inputs=2^192 c11=PASS garbage_bits=0 recovery_1us=12.730317753264394
isa_core gates=7013 proved_all_inputs=2^192 c11=PASS garbage_bits=0
machine_fib instructions=123 gates=93350 garbage_bits=0 unboot_diff=0 "result r0 = 1548008755920"
machine_checksum instructions=76 gates=59855 garbage_bits=0 unboot_diff=0 "result r3 = -1686257656181457732"
machine_mulconst instructions=39 gates=51356 garbage_bits=0 unboot_diff=0 "result r0 = 123456789"
machine_arx instructions=966 gates=333748 garbage_bits=0 unboot_diff=0 "result r0 = -1448379115013119443"
machine_mixer instructions=1074 gates=381908 garbage_bits=0 unboot_diff=0 "result r0 = 710867137105275051"
machine_fold instructions=651 gates=207587 garbage_bits=0 unboot_diff=0 "result r0 = 3357905912231096606"
machine_permnet instructions=521 gates=1235730 garbage_bits=0 unboot_diff=0 "result r0 = -3220770746325207972"
totals programs=7 instructions=3450 gates=2363534
enc_rev core table_entries=100184 collisions=0 ; isa_core table_entries=75296 collisions=0
adiabatic recovery_1us core=12.730317753264394 fib=55.01510909039203 arx=70.65519940202276
fuzz cases=200 total_ops=9895 failures=0
```

## Honest limits

See [LIMITS.md](LIMITS.md) and [SECURITY.md](SECURITY.md). Short form: this is
a **software reversible machine on the Coyote host stratum**, not silicon. The
program image is fixed at assembly time (no runtime branch, no
self-modifying code, no interrupts, no scheduler, no disk). All-input SAT
proofs cover `op_mix` and `op_new` (2^192 inputs each), not the 5,120-bit
generated programs, which are covered by compiler-derived inversion
(`revcheck`), gate-level roundtrip (`rev_emit`), zero-garbage `therm`, and
VM↔Rust parity. Adiabatic recovery factors are model predictions, not
hardware measurements. The proof JSON's solver variable numbering can vary
between runs; the harness re-checks a fresh proof with C11 and compares stable
metadata instead of raw bytes.

## License

Source-available proprietary license — see [LICENSE](LICENSE). Same terms as
Coyote-Apple and Bad Apple; commercial use requires the Owner's written consent.
