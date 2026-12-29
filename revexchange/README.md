# RevExchange

**A reversible clearing house.** Every order-book adjustment, every crossing
fill and every cash/share settlement in a multi-session trading tape is a
bijection, written as `rev host fn` kernels in Coyote (`coyote-apple`). The
compiler derives every inverse; `uncall` runs the day backwards to the exact
opening state, with no state snapshots. The same reversal finds the first trade
that breaches a maintenance threshold in three stress scenarios (reverse
stress) and recovers the exact pre-event state from three certified attack
scenarios (after-hack recovery).

Pure Rust host (std only), `.cy` kernels, bash proof harness. Zero Python,
zero external crates, zero floating point in the clearing math.

## Real data anchor

`data/spy_1y_yahoo.json` is real SPY daily OHLCV (251 sessions, about one
year) from the Yahoo Finance chart API, fetched 2026-12-28. SHA-256:
`63354d3ef98612377f855dc6daf4e008d5697763d76dca92db0745893291bf0a`
(27,979 bytes).

The scenario uses the five widest-range complete sessions in the pinned year,
in chronological order:

| index | date | timestamp | open | high | low | close | range | volume |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 2026-06-09 | 1781011800 | 74,363 | 74,690 | 72,259 | 73,705 | 2,431 | 87,683,500 |
| 1 | 2026-11-05 | 1793889000 | 76,547 | 76,597 | 73,271 | 73,300 | 3,326 | 125,892,800 |
| 2 | 2026-11-19 | 1795098600 | 73,746 | 73,990 | 71,565 | 71,587 | 2,425 | 76,702,600 |
| 3 | 2026-11-20 | 1795185000 | 71,356 | 71,829 | 68,675 | 68,981 | 3,154 | 151,413,300 |
| 4 | 2026-11-25 | 1795617000 | 70,320 | 71,843 | 69,545 | 71,670 | 2,298 | 73,112,800 |

Prices are cents. The **price paths and session endpoints are real**. The
intraday limit orders, cancellations and fills are a deterministic simulation
anchored to those five real sessions' open/high/low/close paths and ranges.
They are **not** historical order-book data.

## What runs

- `tools/revexchange_v2.rs` — reference limit-order book, matching engine,
  tape generator, CLI and verifier (pure Rust). It checks non-negative
  cash/shares, reserve limits on buys and sells, total cash/share
  conservation, book-slot consistency and opening/closing invariants at every
  event, then replays the whole tape through an exact mirror of the kernel
  semantics and asserts equality at every event boundary. Subcommands: `gen`,
  `verify`, `replay`, `stress`, `recover`, `report`, `bench`, `check-tape`,
  `fuzz`, `stats`.
- State `Market` is 52 `i64` fields (416 bytes): 6 bid slots `(price, qty,
  owner)`, 6 ask slots `(price, qty, owner)`, 8 cash accounts, 8 share
  accounts.
- Kernel family in `src/exchange.cy`:
  - 12 `adj_b*/adj_a*` kernels — signed slot adjustment (submit, cancel,
    clearing an emptied slot).
  - 36 `fill_i_j` kernels — crossing fill guarded by
    `if bid_price[i] >= ask_price[j]`, debit both quantities; dual-branch
    `fi` exit assertion; zero garbage.
  - 1 `settle` kernel — branch-free signed cash/share deltas for all 8
    accounts from the clearing tape.
- 49 reversible kernels = 49 compiler-derived inverse pairs.
- `src/exchange.cy` — 10,000 order events across 5 sessions plus one close
  event per session, forward + `uncall` rewind to the opening state.
- `src/stress_1_before.cy`, `src/stress_1_at.cy`,
  `src/stress_2_before.cy`, `src/stress_2_at.cy`,
  `src/stress_3_before.cy`, `src/stress_3_at.cy` — exact prefixes at events
  `k-1` and `k` for each stress scenario, each forward + rewind.
- `src/recovery.cy` — full tape forward, then `uncall` down to the exact state
  before the flagged event, printing that state.
- `src/attack_1.cy`, `src/attack_2.cy`, `src/attack_3.cy` — apply an
  unauthorised operation at a real event boundary, run 32 tail tape ops
  forward, then invert the whole tail and the attack back to the exact
  pre-attack state.
- `src/core_ops.cy` — reduced 8-field semantic core (crossing fill +
  branch-free settle) for the all-input gate proof, translation validation,
  reversible training, thermodynamic budget and clearing session binding.
- `src/sealed_order.cy` — encrypted reversible order ticket (`enc_rev`).
- `src/published_stats.cy` — checked differential-privacy release.
- `src/public_ticket.cy` — noninterference for the private desk key.
- `protocol/clearing.mps` + `protocol/clearing_trace.jsonl` — clearing
  choreography as a multiparty session type and its observed trace.

## Measured tape (from `artifacts/receipts.json`, `artifacts/logs/gen_summary.txt`)

| metric | value |
| --- | --- |
| sessions / order events / total events | 5 / 10,000 / 10,005 |
| trade events / trades | 4,097 / 4,480 |
| cancels / submit-only events / skipped orders | 2,983 / 4,097 / 0 |
| cancel events / close events / close cancel ops | 1,806 / 5 / 31 |
| kernel operations, forward | 25,348 |
| kernel operations, forward + rewind | 50,696 |
| state-field updates, forward (3/2/16 per adj/fill/settle) | 129,804 |
| state-field updates, forward + rewind | 259,608 |
| tape | 25,348 ops, `artifacts/tape.tsv`, 1,329,729 bytes |
| state size | 52 x 8 = 416 bytes; 10,005 per-event snapshots would be 4,162,080 bytes; the run stores no state snapshots |
| opening state SHA-256 | `239d1a0c3b05081649fe0df8e608c5a6704c8dcffdc144b171c0ae86f81e5b09` |
| final state SHA-256 | `f57d8aca6917ed0fc3d8e1902aecc4faed6a9ad27f8678f58460aface516806f` |
| opening total cash / shares | 16,000,000,000 cents / 16,000 lots |
| invariants | all true, checked every event and after every tape op in the reference |
| `.cy` day forward + rewind | `rewind_ok 1`, `result ok`, about 0.34 s on this host |

The `.cy` day prints its full final state and `rewind_ok 1`; every line is
diffed byte-for-byte against the independently computed Rust reference
(`artifacts/expected_exchange.txt`). The six stress prefixes, `recovery.cy`
and the three attack files are diffed the same way.

## Reverse stress test (3 scenarios)

Opening cash is 2,000,000,000 cents and 2,000 shares per trader. Equity is
`cash + shares * mark`, where `mark` is the last trade price. Thresholds are
scenario policy constants chosen for this tape; they are not claims about
real SPY margin rules. Each scenario's first breach is a single event boundary
where the trader's equity went from at-or-above the threshold to below it.

| scenario | trader | threshold (cents) | first breach event | trade id | equity before -> at (cents) | mark before -> at | fills |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 2,132,000,000 | 7,869 | 3,503 | 2,132,066,605 -> 2,131,704,405 | 69,157 -> 69,057 | 1 |
| 2 | 5 | 2,140,000,000 | 7,531 | 3,345 | 2,140,046,042 -> 2,139,904,195 | 69,529 -> 69,446 | 1 |
| 3 | 7 | 2,139,500,000 | 7,631 | 3,393 | 2,139,683,035 -> 2,139,475,000 | 69,501 -> 69,386 | 3 |

Scenario 1 is the primary scenario. Its pre-breach state (event 7,868) is
printed with `prehack_ops_keep 19865` and SHA-256
`c0f3bdd6b58510095c52f5f8e61d4a5194b1b3bfc68bb1728b4a7565de95a842`.
Minimality is checked by exact forward + rewind of both prefixes: event
`k-1` is the last state at or above the threshold, event `k` is the first
state below it. All three scenarios pass `stress ok scenarios=3 minimal=true`.

## After-hack recovery (3 attack scenarios)

Each attack injects one unauthorised operation at a real event boundary,
applies 32 following tape ops, then inverts the tail and the attack with the
compiler-derived inverses, and requires the recovered state to equal the
pre-attack state exactly.

| attack | kind | prefix event | prefix ops | tail ops | detection |
| ---: | --- | ---: | ---: | ---: | --- |
| 1 | `unauthorized_cash_transfer` | 3,333 | 8,390 | 32 | state hash differs from certified tape |
| 2 | `phantom_order` | 2,001 | 5,103 | 32 | invariant: trader 7 shares 1,936 below reserved 100,002 |
| 3 | `settlement_share_tamper` | 6,666 | 16,786 | 32 | state hash differs from certified tape |

All three report `attack_changed 1`, `recovered_ok 1`, `result ok` and
`recover ok attacks=3 exact=true`. The recovered states match the exact
pre-attack state hashes (see `artifacts/receipts.json` `attacks`).

The primary recovery (`src/recovery.cy`) runs the full certified tape
forward, then applies `uncall` back to op 19,865 (the start of event 7,869).
The resulting 52-field state prints exactly and matches the pre-hack reference
hash above; no intermediate state was stored.

## Proof and verification receipts

| check | result |
| --- | --- |
| `gen` / `verify` / deterministic rerun | `receipts.json`, `tape.tsv` and `src/exchange.cy` byte-identical on rerun |
| `check` | `src/exchange.cy` checked, exit 0 |
| `run` (`--cpu`) | 10 generated mains run; state lines diff exact; `rewind_ok 1` / `recovered_ok 1`; `result ok` |
| `revcheck` | 49 exchange pairs + core + sealed order, `max|Δ| 0.000000` |
| `rev_emit --json` | **49 kernels, 870,072 gates**, `garbage_bits_max: 0`, `landauer_floor_joules: 0.0` |
| `therm` | 870,072 gates, 0 garbage bits, Landauer 0.000e0 J (core: 42,955 gates, 0 garbage) |
| `prove` + C11 recheck | **51/51 kernels** machine-checked for all inputs (49 exchange + `fill_core` + `settle_core`); `PASS verify_proof` on every proof; example `fill_5_5`: 21,131 gates, 12,694 wires, 11,005 lemmas, 10,735,594 propagations, 2^3392 inputs |
| `xlate` | `fill_core`: 104 cases, 832 leaves, 35,695 gates; VM-vs-netlist and supply-chain netlist check pass |
| `revtrain` | `fill_core` 8-step chain recovered bit-exact, 42,955 gates, 0 garbage |
| `sessions` | clearing protocol well-formed, projected, trace-conforming (4 messages) |
| `dp` | 3 x epsilon 0.5 composed to 1.5 <= 2.0 budget |
| `flow` | desk key noninterfering; one audited release (`ticket_ack`) |
| `enc_rev` | 6,748 gates, 72,224 table entries, `faithful=true inverse_labels=true`, 0 wrong-key collisions |
| `certify` | `core_ops`, `exchange`, `published_stats`, `public_ticket`, `sealed_order` all `✓ certified` (incl. `reversible`, `gate_reversible`, `thermodynamic_budget`, `translation_validation`, `session_types`, `reversible_training`, `differential_privacy`, `noninterference`, `encrypted_reversible`) |
| `adiabatic --json` | `fill_5_5` recovery **4.98x @ 1 µs**; minimum over all 49 kernels **3.65x** |
| `fuzz` | 200 randomized cases, 8,025 ops, all 49 kernels, 0 roundtrip mismatches |
| `bench` | 25,348 ops: forward and rewind replay verified; ops/sec printed to `artifacts/bench.json` (host timing, not a portable benchmark) |

Negative tamper controls (all fail closed in `make prove`): a tampered receipt
field fails `verify`; a settlement delta changed in the tape fails
`check-tape`; a truncated proof fails the C11 checker; a tampered core netlist
fails `xlate`; a one-line tamper of generated `src/exchange.cy` fails `verify`.

## Reproduce

Requirements: `rustc`, `bash`, `jq`, `shasum`, and the `coyote-apple` binary
(`COYOTE` overrides the default
`$HOME/coyote-apple/target/release/coyote-apple`). The prebuilt C11 checker is
`tools/verify_proof_c11`.

```sh
make build
make gen      # generate .cy sources + receipts/expected/tape artifacts
make prove    # full fail-closed harness, exit 0, ends ALL REVEXCHANGE PROOFS PASSED
make verify   # tool verification + SHA256SUMS check
```

Single commands:

```sh
./build/revexchange gen .
./build/revexchange verify .
./build/revexchange replay .
./build/revexchange stress .
./build/revexchange recover .
./build/revexchange report .
./build/revexchange bench .
./build/revexchange fuzz . 200
./build/revexchange check-tape . artifacts/tape.tsv
$HOME/coyote-apple/target/release/coyote-apple run src/exchange.cy --cpu
$HOME/coyote-apple/target/release/coyote-apple prove src/exchange.cy --fn fill_5_5
tools/verify_proof_c11 artifacts/proofs/fill_5_5.proof.json
```

## Honest limits

- This is a software clearing engine on a fixed-size book: 6 bid slots, 6 ask
  slots, 8 traders, 10,000 order events over 5 simulated sessions. It is not a
  production exchange, has no network or settlement integration, and holds no
  real money.
- The price paths and OHLCV are real SPY data; the order flow is a
  deterministic simulation, not real Nasdaq/NYSE order-book data. The three
  maintenance thresholds are scenario constants chosen for this tape.
- The event tape is the trusted input stream. The Rust matcher computes fills
  with price priority and reserve checks and the `.cy` kernels enforce the
  price-crossing guard and apply every state change as a bijection. The tape
  supplies matched quantities and signed settlement deltas; a malicious tape
  with a valid crossing price could still move funds in the simulation (a
  tape-level validity check is the Rust reference's job; the kernel does not
  implement cash/share reservation itself).
- The proofs cover the 49 exchange kernels (all inputs, all wires) plus the 2
  reduced core kernels, not the host `main` tape orchestration, not the Rust
  reference generator, and not the economic meaning of the scenario.
  `enc_rev` uses the documented deterministic test key, not a production
  OT/label-transfer deployment.
- Toolchain note: this repository relies on the pinned independent C11
  checker (`tools/verify_proof_c11`) for every proof artifact; the toolchain's
  internal `prove --check` path is not used as the primary check here. The
  full `make prove` run takes several minutes because it proves all 51 kernels.
- `adiabatic` is the circuit-level power-clock model shipped with
  `coyote-apple` (128 rounds, default fF/kOhm/Q assumptions), not a hardware
  measurement. `bench` numbers are single-host wall-clock timings of the Rust
  reference mirror, not the `.cy` VM or a portable benchmark.
- After-hack recovery means exact inversion of a certified tape, not a live
  security control or a claim that real exchanges can be rewound.
- `artifacts/proofs/` holds the 51 proof JSONs (about 111 MB); generated
  `src/*.cy` files are about 10 MB. `artifacts/netlists/` keeps only the small
  core netlist plus `exchange_adiabatic.json`; the large exchange netlist is
  emitted to a temporary file and dropped.
- No film, no demo video, and no external dependencies beyond the pinned
  `coyote-apple` binary, `jq`, and the C11 checker.

## License

Source-available proprietary license, same terms as the Coyote-Apple/Bad
Apple projects. See `LICENSE`. The C11 checker source (`tools/verify_proof.c`)
and pinned binary (`tools/verify_proof_c11`) are copied from the
Coyote-Apple distribution; see the unchanged notice in `LICENSE`.
