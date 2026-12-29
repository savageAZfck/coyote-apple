# Sealed Inference

**Proof-carrying private inference.** A model owner (Server) and an input owner
(Client) run an exact-integer model on a private input through a real two-party
Yao garbled-circuit protocol. The Server never learns the input. The Client
never receives the weights in plaintext. The Client evaluates the emitted
NOT/CNOT/Toffoli netlist from 128-bit labels, and the **backward tables**
uncompute the circuit in ciphertext space, restoring every initial label
bit-for-bit. The Server signs a certificate that the Client verifies offline.

Pure Rust and `.cy` kernels, plus a bash proof harness. Zero Python. No
external crypto service. Crates: `curve25519-dalek` (Ristretto255 OT),
`ed25519-dalek` (certificate signatures), `sha2` (hash oracle and
commitments), built offline from the local cargo cache.

## Model (v2, 24 private bits)

`src/model_params.txt` defines the committed model; `tools/gen_model.rs`
generates `src/model.cy` from it (`--check` fails if the file is stale).

- **Input:** 24 private bits `b0..b23` (exact integer input `0..16777215`).
- **Hidden layer:** 8 threshold units. Each unit `h_j = sum w*b - thr_j` and
  activation `a_j = 1 - (h_j >>> 63)` (1 when the weighted sum reaches
  `thr_j`).
- **Score:** `s = 6 + sum_j out_j * a_j + residual(b)`; public decision
  threshold is 32.
- **Kernel:** `src/model.cy` is a reversible `+=` / `-=` circuit over i64
  fields, 41 struct fields (24 bits + 8 hidden + 8 activations + score), 2,624
  input bits, zero garbage. File SHA-256
  `c48132e3c8382bbcc05291b1d1c186b25de18edd38d14ffc632698a98bd0db00`
  (4,404 bytes); netlist SHA-256
  `858f7cc5f9bbf4c8ae8885f975f793239e4e6edba408385c4a31e09aa34f4bee`.
- `main` tests input `0x123456` -> `score = 7`, `roundtrip = 1`.
  Input 173 -> score 17, decision 0. Input 16777215 (all ones) -> score 51,
  decision 1.

## What is proved / checked

| Claim | Where it is checked |
| --- | --- |
| Kernel is reversible (`inv∘f = id`, `max|Δ| 0.000000`) | `coyote-apple revcheck src/model.cy` |
| Kernel lowers to 132,164 gates / 33,408 wires / 0 garbage bits | `coyote-apple rev_emit --json`, `therm` |
| Netlist equals source for all `2^2624` inputs | `coyote-apple prove`, re-checked by independent `tools/verify_proof_c11` |
| VM-vs-netlist translation holds on 360 cases / 14,760 leaves | `coyote-apple xlate` |
| Netlist not changed between source and machine proof | `coyote-apple certify` (17 claims held, incl. `encrypted_reversible`, `translation_validation`, `thermodynamic_budget`, `gate_proof`, `gate_reversible`, `reversible`) |
| Raw score cannot reach `main`'s return; only the threshold bit is declassified | `coyote-apple flow src/policy.cy` (`releases: release`, 17 claims held incl. `noninterference`) |
| Garbling is faithful; ciphertext backward pass restores all 33,408 wire labels | `build/sealed-selftest garble`, live sessions |
| Every one of the 1,501,544 table rows rejects a wrong key (0 collisions) | `build/sealed-selftest garble` and `coyote-apple enc_rev` cross-check |
| Real 1-of-2 OT: chosen label recovered, wrong choice rejected | `build/sealed-selftest ot --pairs 64` (64/64 both) |
| Two live sessions with fresh OS-random labels; certificates verify offline | `tests/prove_sealed.sh` runs 1 and 2 |
| 3-session batch: 3 unique tables, nonces, transcripts; all certs verified | `tests/prove_sealed.sh` batch stage |
| Malformed frames rejected before allocation; server stays up | `tests/prove_sealed.sh` probes stage (magic, version, tag, len, trunc) |
| Wire order matches the session type `src/inference.mps` (6 messages) | `coyote-apple sessions src/inference.mps --trace ...` |
| Tampered tables, tampered OT, tampered cert, replayed cert, wrong nonce, wrong pubkey, bad trace all fail closed | `tests/prove_sealed.sh` negative controls |

## Measured receipts

From `make prove` on this machine (exit 0). Live artifacts are under
`artifacts/`, with `artifacts/receipts.json`; `make verify` checks the 87
files pinned in `artifacts/SHA256SUMS` (all OK).

- **Model kernel:** 132,164 gates (56,604 Toffoli, 73,410 CNOT, 2,150 NOT),
  33,408 wires, 28,160 ancilla bits, 2,624 input bits, **0 garbage bits**,
  Landauer floor **0.0 J**.
- **All-input proof:** miter 187,724 vars / 671,397 clauses, 95 cut points,
  203,781 RUP lemmas checked (150,284,067 propagations), theorem
  `equiv_forward` for all `2^2624` inputs and
  `reversing_restores_every_wire` over all 132,164 gates / 33,408 wires.
  C11 checker: `PASS verify_proof: model_step · src/model.cy`,
  `gates: 132164 valid involutions over 33408 wires`, 203,781 lemmas
  (217,745 propagations). `prove --check` re-check prints `solver: skipped`.
- **Translation validation (`xlate`):** 360 cases, 14,760 leaves,
  132,164 gates — pass.
- **Garbling self-test** (`artifacts/selftest.json`, input 173, score 17):
  750,772 forward rows + 750,772 backward rows = **1,501,544 table rows**,
  **24,024,704 table bytes**; 1,501,544 wrong-key probes, **0 collisions**;
  faithful, inverse in ciphertext space, backward checked on 33,408 wires;
  tampered table and tampered decode label both detected. Last measured
  timing: garbling 673 ms, evaluation 53 ms, total 818 ms, wrong-key probes
  32 ms (machine-dependent). `enc_rev` cross-check agrees: `held`, `faithful`,
  `inverse_labels`, 128-bit labels, 1,501,544 table entries,
  `wrong_key_probe: {checked: 1501544, valid_label_collisions: 0}`.
- **OT:** 64/64 chosen labels recovered; 64/64 wrong-choice extractions
  rejected. Each live session uses 24 OTs (one per private input bit).
- **Live session 1** (`input 173`, bits `101101010000000000000000`, score
  **17**, decision **0**): 24 OT rounds, tables message **24,561,400 bytes**
  (24,024,704-byte table blob + public labels, decoder and header),
  certificate verified, backward labels identical. Last run: table SHA-256
  `bf1f0069…35d2ded5`, client network 929 ms, total 929 ms; server garbling
  674 ms, session 877 ms.
- **Live session 2** (`input 16777215`, bits `111111111111111111111111`, score
  **51**, decision **1**): all checks pass, different table SHA-256
  `fdc0b1aa…01f0d014e1`, different nonces and transcript; fresh OS-random
  labels per session. Last run: total 936 ms; server garbling 684 ms, session
  883 ms.
- **Batch (3 sessions, seed `00112233445566778899aabbccddeeff`):** 3/3 matched
  reference, 3/3 certificates verified, 3/3 backward labels identical, 3
  unique tables, 3 unique client nonces, 3 unique transcripts, 73,684,200
  table bytes total. Last run: latency min 918 / p50 925 / p95 925 / max 939
  ms, total 2,783 ms, 1.078 sessions/s.
- **Malformed-frame probes:** 5 rejected sessions (`bad frame magic`,
  `protocol version mismatch`, `bad message tag`, `message too large`,
  `failed to fill whole buffer`); server reported
  `sessions_ok=1 sessions_error=5` and served a valid input-173 session after
  the probes.
- **Adiabatic energy model** (`artifacts/model.adiabatic.json`): 27,331
  switching nodes, conventional heat `1.65119e-10 J`, recovery factor
  **8.2960× @ 1 µs**, 8.1212× @ 100 ns, 6.7081× @ 10 ns, 2.4482× @ 1 ns;
  boundary Landauer term `1.219304732492934e-17 J`.
- **Deterministic seeded garble:** two runs with the same seed give identical
  canonical JSON with all timing fields removed.

Fresh tables, nonces, hashes and timings differ between runs by design; the
counts, sizes, scores and decisions above are fixed by the committed model.

## Protocol v2 (summary; details in [PROTOCOL.md](PROTOCOL.md))

The global session type (`src/inference.mps`) has six messages:

```
Server -> Client : hello(bytes);   # version, server nonce, model+netlist commitments, Ed25519 pubkey
Client -> Server : ot_req(bytes);  # client nonce + 24 Ristretto OT first messages
Server -> Client : ot_rep(bytes);  # 24 OT replies: B point + two encrypted labels
Server -> Client : tables(bytes);  # public L0 labels, decoder pairs, forward+backward rows
Client -> Server : ack(bytes);     # client nonce + ack digest
Server -> Client : cert(bytes);    # Ed25519-signed transcript commitment
```

Frames are `[magic "SI"][version 2][tag][len u32 BE][payload]` with a 128 MiB
cap checked before allocation. The Server binds the model and netlist hashes
in `hello`; the Client checks them against its own files and trust anchor. It
generates 24 OT first messages over Ristretto255, decrypts only its chosen
labels, evaluates all 132,164 gates by table lookup, decodes the 64-bit score,
checks it against the public reference, walks the gates backward and requires
all 33,408 restored labels to equal the initial labels, then sends an ack.
The Server signs a canonical body
`sealed-inference-v2|model=…|netlist=…|tables=…|ot=24|server_nonce=…|client_nonce=…|ack=…|transcript=…`
with Ed25519; the Client verifies signature, pubkey, body fields and nonce
offline. The Server logs only message sizes and SHA-256 digests; input bits
and score never appear in Server stdout, stderr or `server.json`.

## Why the release boundary is checked

`src/policy.cy` models the public output boundary of the model. The raw score
is a `@secret` internal; only a one-bit threshold decision is returned through
the single audited `@declassify release` function. `coyote-apple flow` proves
the secret score cannot flow to `main`'s return value, and `certify` binds it
as `noninterference: held`.

## Reproduce

Requirements on this Mac: `rustc`/`cargo` with the cached crates named above
(`--offline` build), `jq`, `perl`, `shasum`, and the pinned
`$HOME/coyote-apple/target/release/coyote-apple` binary (override with
`COYOTE=...`). No network access is needed.

```sh
make prove     # builds binaries, generates model.cy, checks it, runs every
               # kernel gate, proof, C11 check, self-tests, two live sessions,
               # probes, batch, negatives, and SHA256SUMS
make gen       # re-emit src/model.cy from src/model_params.txt
make verify    # shasum -a 256 -c artifacts/SHA256SUMS
```

Useful single commands:

```sh
build/gen_model --check
build/sealed-server keygen --key artifacts/server.key --pubkey artifacts/server.pub
build/sealed-server serve --listen 127.0.0.1:19441 --netlist artifacts/model.net.json \
    --model src/model.cy --key artifacts/server.key --outdir artifacts/runs/run1
build/sealed-client run --port 19441 --netlist artifacts/model.net.json \
    --model src/model.cy --pubkey artifacts/server.pub --input 173 --outdir artifacts/runs/run1
build/sealed-client run-batch --port 19441 --netlist artifacts/model.net.json \
    --model src/model.cy --pubkey artifacts/server.pub --outdir artifacts/runs/batch \
    --count 3 --input-seed 00112233445566778899aabbccddeeff
build/sealed-client verify-cert --cert artifacts/runs/run1/cert.json \
    --pubkey artifacts/server.pub --expect-nonce <client_nonce>
build/sealed-client probe --host 127.0.0.1 --port 19441 --mode magic
build/sealed-selftest params
build/sealed-selftest ot --pairs 64
build/sealed-selftest garble --netlist artifacts/model.net.json --input 173 \
    --out artifacts/selftest.json
```

## Negative controls in `make prove`

- tampered table rows (first gate) -> client fails closed; no report written.
- tampered OT ciphertext (first private wire) -> client fails closed.
- replayed certificate across session nonces -> rejected both directions.
- tampered Ed25519 signature, tampered certificate body, wrong nonce, wrong
  public key -> rejected.
- malformed frames (magic, version, tag, oversized length, truncated payload)
  -> 5 server session errors, server continues and serves a valid session.
- bad trace order and trace missing the cert message -> `coyote-apple
  sessions` rejects both.
- wrong-choice OT extraction -> 64/64 rejected.
- wrong-key decryption of every one of the 1,501,544 rows -> 0 collisions.
- deterministic seeded garbling: two runs with the same seed produce identical
  canonical JSON (all timing fields excluded).

## Layout

```
src/model_params.txt    committed model parameters (24 bits, 8 hidden units, threshold 32)
src/model.cy            generated reversible exact-integer scoring kernel + directives
src/policy.cy           secret-score / declassified-decision release boundary (flow check)
src/inference.mps       multiparty session type for protocol v2
tools/gen_model.rs      model generator/checker (std-only Rust)
tools/protocol/         Rust crate: library + sealed-server + sealed-client + sealed-selftest
tools/verify_proof.c    standalone C11 proof checker source (copied verbatim)
tools/verify_proof_c11  pinned prebuilt checker binary
tests/prove_sealed.sh   fail-closed proof harness
artifacts/              netlist, proof, certs, runs, logs, receipts.json, SHA256SUMS
build/                  built protocol binaries (sealed-server, sealed-client, sealed-selftest)
PROTOCOL.md             wire protocol, framing, garbling and certificate details
THREAT_MODEL.md         parties, assumptions, what each side learns, non-goals
LIMITS.md               honest limits and scope
```

## Honest limits

See [LIMITS.md](LIMITS.md) for the full list. Short form: this is a small
24-bit, 8-hidden-unit threshold network with public weights in the audited
source — a mechanism proof, not an LLM inference claim; the security model is
semi-honest with a disposable Ed25519 test key; and `make prove` checks the
kernel formally but tests the protocol code with negative controls, not a
formal proof. The client's reference-score comparison is a test-only backstop
for this demo.

## License

Source-available proprietary license; see [LICENSE](LICENSE). Same terms as
Coyote-Apple and Bad Apple. The standalone C11 proof checker is copied from
the Coyote-Apple tree with its license preserved in `LICENSE` references;
the public Coyote language remains MIT.
