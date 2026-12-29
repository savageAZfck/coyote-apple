# Rev-Hypervisor — Architecture

## Machine state

`struct Host` in `src/hv_ticks.cy` has 52 `i64` fields (416 B, 3,328 bits):

| Fields per tenant | Count | Meaning |
|---|---:|---|
| `a0..a3` (and `b`, `c`, `d`) | 4 | registers |
| `am0..am7` | 8 | memory cells; `m7` is the protected cell |
| `ga` | 1 | isolation guard, initial value `1515870810` |

Tenants: A = 0, B = 1, C = 2, D = 3.

## Tape and context

`tools/gen_hypervisor.rs` builds a 512-tick base tape with a round-robin
scheduler (`tick % 4`). Each tenant runs one workload in rotation:

- A: checksum (add/xor across registers and memory)
- B: counter (adds and xors, memory adds)
- C: mixer (register mix, immediate xors, memory xors)
- D: permutation (immediate xors, memory xors, register ops)

Every tick is encoded as a tape row with 5 context words:
`[guest, opcode, dst_index, src_index, imm]`. The per-scenario tape is the
base tape with 1 or 2 rows replaced by a fault row. The base tape and the
four scenario tapes are written to `artifacts/tape.{json,tsv}` and
`artifacts/scenarios/<name>/tape.{json,tsv}`; `artifacts/scenarios/index.json`
and `index.tsv` list the scenarios.

## Kernels

- `src/hv_ticks.cy` contains 512 `rev host fn tick_NNN(st: Host) -> Host`
  kernels (one instruction each) and 5
  `rev host fn fault_<name>(st: Host, imm: i64) -> Host` kernels.
- Opcodes: `xor_reg`, `add_reg`, `sub_reg`, `xor_imm`, `add_imm`, `sub_imm`,
  `xor_mem_reg`, `add_mem_reg`, `sub_mem_reg`, `xor_reg_mem`, `add_reg_mem`,
  `xor_imm_mem`, `add_imm_mem`, `fault_xor` (dst and guard both `^= imm`),
  `fault_add_xor` (dst `+= imm`, guard `^= imm`).
- Fault kernels:

| Kernel | Acting guest | Target | Operation | Imm |
|---|---:|---:|---|---:|
| `fault_mem_flip_137` | B | A | `am7 ^= imm`, `ga ^= imm` | 1 |
| `fault_reg_tamper_224` | C | B | `b1 += imm`, `gb ^= imm` | 17 |
| `fault_guard_flip_331` | D | C | `cm7 ^= imm`, `gc ^= imm` | 5 |
| `fault_double_fault_097` | A | B | `bm7 ^= imm`, `gb ^= imm` | 3 |
| `fault_double_fault_401` | B | C | `cm7 ^= imm`, `gc ^= imm` | 7 |

Each kernel is a bijection on all inputs; the compiler derives its inverse
and `uncall` applies it.

## Scenario programs

For each scenario `<name>` with first fault tick `bad`:

- `scenario_<name>_run.cy`: initial state → 512 forward ticks → 512 `uncall`
  ticks → print `S` lines and `roundtrip ok = 1` if the state equals the
  initial state.
- `scenario_<name>_prefix.cy`: forward ticks `0..bad-1`, print the pre-fault
  state and guards.
- `scenario_<name>_rewind.cy`: 512 forward ticks (through all faults), print
  post guards, then `uncall` ticks `511..bad`, print the state, guards and
  `rewind ticks = 512 - bad`.

The four scenarios:

| Scenario | Bad tick | Fault ticks | Rewind `uncall` ticks |
|---|---:|---|---:|
| `mem_flip` | 137 | 137 | 375 |
| `reg_tamper` | 224 | 224 | 288 |
| `guard_flip` | 331 | 331 | 181 |
| `double_fault` | 97 | 97, 401 | 415 |

## Host oracle (`tools/hv_shell.rs`)

`hv_shell` is std-only Rust. It has six subcommands:

- `run`: for each scenario, runs the three `.cy` programs through `coyote`,
  parses the canonical `S` state lines, re-simulates the same tape in Rust
  with its own `apply_forward` / `apply_inverse`, and checks 16 invariants:
  oracle first violation equals expected bad tick, guards intact before the
  fault, guards corrupted after the fault, pre-fault state matches the
  oracle, rewind state equals the independent prefix run, rewind guards
  restored, roundtrip returns to initial, and hash equalities. Writes
  `receipts.json` and `timings.json`.
- `status`: prints a receipt summary and checks all four scenarios are present
  and `all_ok` is true.
- `verify`: re-simulates the tapes, recomputes hashes, and checks the receipt
  JSON contains the matching `pre_fault`, `rewind_pre_fault`,
  `after_roundtrip` and `first_violation_tick` values.
- `rpc`: binds `127.0.0.1` on an ephemeral port, starts four guest threads,
  runs the `HELLO role` handshake, sends `launch <nonce> <state_sha>` to each
  guest, reads `report <nonce> <state_sha>`, sends `rewind <nonce> plan=all:4`,
  reads `ack <nonce>`, and writes the 12-message trace and `logs/rpc.log`.
- `fuzz`: deterministic xorshift64 case generator. Each case builds a 64-tick
  legitimate tape, injects one cross-tenant fault, and checks monitor
  detection, roundtrip, rewind and a tamper probe; writes `fuzz.json`.
- `bench`: times 200 passes of forward+rewind over the first scenario's
  512-tick tape in the Rust oracle; writes `bench.json`.

## Verification ladder (`tests/prove_hypervisor.sh`)

`make prove` runs, in order, with fail-closed `set -euo pipefail`:

1. Build tools and run unit tests (5 generator + 5 `hv_shell` tests).
2. Run the generator twice and compare SHA-256 of all generated sources and
   tapes; pin `hv_ticks.cy` and base tape hashes; check scenario index/tape
   row counts (512 each).
3. `coyote check` all 15 `.cy` sources; run core, guard, prefix and rewind
   programs and check their printed assertions.
4. `revcheck` core (3 pairs) and ticks (517 pairs).
5. `rev_emit` + `therm`: core 3 netlists / 8,771 gates; ticks 517 netlists /
   2,072,501 gates (streamed, pinned by sha256 in a summary); garbage 0 and
   Landauer 0 on all functions.
6. `prove` + `prove --check` + C11 checker for `op_core` and `op_handoff`;
   truncated proof rejected.
7. `xlate` source and netlist mode for 3 functions × 56 cases; tampered
   netlist rejected.
8. `enc_rev` `enc_guest`: 18,824 entries, 0 wrong-key collisions.
9. `revtrain` 32-step core chain and 256-step `tick_005` chain.
10. `adiabatic` recovery factors for core and tick netlists.
11. `hv_shell rpc`: live loopback four-guest exchange, 12-message trace
    pinned by sha256; `src/` and `artifacts/` traces must match.
12. `sessions`: trace consumed 12/12 by Host and 3/3 per guest; truncated
    trace rejected.
13. `flow`: secret tenant key stays internal; release `tenant_ok`.
14. `certify` + `--check` for `hv_core` and `hv_guard` (17/17 claims held).
15. `hv_shell run` (twice, receipts byte-identical), `status`, `verify`;
    tampered tape rejected.
16. Tampered tick kernel negative test: edit tick 12 in a build copy and
    confirm the rewind state differs from the prefix state.
17. `hv_shell fuzz` twice (24 cases, deterministic `fuzz.json`).
18. `hv_shell bench` (200 passes, structural checks, positive throughput).
19. Build `artifacts/SHA256SUMS` over deterministic files (excluding
    `timings.json`, `bench.json`, `logs/bench.log`, `logs/sha256_check.log`)
    and verify it.

## Data flow

```text
gen_hypervisor.rs
  -> src/hv_ticks.cy, src/scenario_*.cy
  -> artifacts/tape.{json,tsv}, artifacts/scenarios/**

coyote-apple
  -> check / run / revcheck / rev_emit / therm / prove / xlate / enc_rev
  -> revtrain / adiabatic / sessions / flow / certify

hv_shell.rs
  -> runs scenario programs through coyote, independent Rust oracle
  -> artifacts/receipts.json, timings.json, guest_rpc_trace.jsonl,
     logs/rpc.log, fuzz.json, bench.json

tests/prove_hypervisor.sh
  -> runs all of the above, writes logs + certs + proofs + netlists
  -> artifacts/SHA256SUMS (92 files)
```
