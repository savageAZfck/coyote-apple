# Threat Model

## Parties and assets

- **Server (model owner):** holds the model source and the Ed25519 signing
  key. Asset: model internals and signing key.
- **Client (input owner):** holds the private 24-bit input. Asset: input bits.
- **Public:** model source (`src/model.cy`), netlist, session type, protocol
  code, and the Server's public key (trust anchor).

## Security goals in scope

1. **Input privacy from a semi-honest Server.** The Server sees `hello`,
   `ot_req` (24 Ristretto points), `ack` (client nonce + digest) and message
   metadata. Under the OT and hash assumptions it learns nothing about the
   input bits beyond what the public outcome implies. The Server logs no input
   bits or score; `tests/prove_sealed.sh` asserts `input`/`score` never appear
   in Server logs or `server.json`.
2. **Model privacy from a semi-honest Client.** The Server sends garbled
   tables, not plaintext weights. Under Yao garbled-circuit privacy (hash
   oracle), a Client that follows the protocol learns only the decoded score
   and decision, not the weights.
3. **Result integrity / transcript binding.** The Server signs a canonical
   body binding protocol version, model hash, netlist hash, table hash, OT
   round count (24), both nonces, ack digest and transcript hash. The Client
   verifies the signature against its trust anchor and checks local values.
   Replay of an old certificate against a fresh nonce fails; tampered
   signature, tampered body version, wrong pubkey and wrong nonce all fail.
4. **Garbling correctness and ciphertext reversibility.** The Client requires
   the decoded score to equal the public reference and all 33,408 backward
   labels to match the initial labels. Any mismatch fails closed with no
   report written.
5. **Framing hardening.** Magic, version, tag and length are checked before
   payload allocation (`MAX_MSG_BYTES = 128 MiB`). Malformed frames produce a
   session error; the server accept loop continues.

## Assumptions

- **Semi-honest Server and Client.** Neither party deviates from the protocol.
  There is no cut-and-choose, no consistency check on the garbled circuit
  against a malicious garbler, and no formal security proof for the protocol
  implementation.
- **Hash and OT assumptions.** SHA-256 behaves as a random oracle for tables,
  ack, labels and transcript hashes; Ristretto255 and Chou-Orlandi OT hide
  the receiver's choice bit. The OT check is statistical/functional, not a
  proof.
- **Trust anchor.** The Client gets the Server public key out of band. In
  this repo each `make prove` run generates a fresh disposable key in
  `artifacts/server.key`; a deployment needs a persistent key and an external
  trust anchor.
- **Loopback transport.** Sessions run on `127.0.0.1` with no TLS. There is
  no transport encryption, peer authentication or network-level access
  control.

## What each side actually learns in this demo

- **Client:** the decoded exact-integer score (e.g. 17 or 51), the threshold
  decision, the Server's public key and commitments, table digest, nonces and
  timing. The model is public in the repo anyway, and the Client's
  `score_reference` check compares the decoded score against the public
  formula as a test-only backstop. A private-weight deployment would omit
  that check (or use a committed public reference).
- **Server:** message sizes and hashes, timings, the OT first messages, and
  the ack digest. It does not receive the score or decision in the live
  protocol.
- **Observer on loopback:** sees all frames, including the tables message
  (24,561,400 bytes per session). Table rows are keyed by labels derived from
  fresh randomness, so an observer without labels sees random-looking rows.

## Out of scope / known gaps

- **Public weights.** `src/model.cy` contains the model parameters in the
  audited source. The protocol hides the weights on the wire, but a Client
  that also holds the repo can read them. Hiding weights from the Client would
  require a non-public model artifact (`model prove` is the Coyote hook).
- **Malicious Server.** A malicious Server can send a wrongly garbled circuit
  that makes the Client decode a chosen score; the test-only reference check
  detects this in the demo, but a private-weight deployment has no
  cut-and-choose or authenticated garbling. The certificate only binds what
  the Server claims.
- **Malicious Client / DoS.** The Server is single-threaded and accepts
  connections from any local peer. Length caps and framing checks reject
  malformed frames, but there is no authentication, rate limit or resource
  quota; a local peer can consume CPU and table-generation time. Default idle
  timeout is 60 s; the harness uses 20 s for the probe stage.
- **Non-malleability of ack.** The ack digest is not secret and not signed
  separately; it is bound into the Server-signed certificate.
- **Side channels.** Timings and message sizes are visible; the tables
  message size is fixed by the public netlist (24,561,400 bytes), and timings
  are not constant-time. No side-channel resistance is claimed.
- **Key handling.** `artifacts/server.key` is a disposable test key written
  with mode 600; there is no HSM, key rotation or revocation story.

## Limits summary

The formal all-input proof and C11 re-check cover the reversible kernel
`model_step` (132,164 gates, all `2^2624` inputs). The protocol binaries are
covered by functional tests and negative controls, not a formal proof. See
[LIMITS.md](LIMITS.md) for scale and determinism limits.
