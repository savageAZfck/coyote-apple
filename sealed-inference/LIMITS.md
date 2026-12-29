# Honest Limits

- **Tiny model scale.** The committed model is a 24-bit input, 8-hidden-unit
  threshold network with bias 6 and threshold 32 (41 i64 fields, 2,624 input
  bits, 132,164 gates). It is a real exact-integer model with a real garbled
  evaluation, not an LLM or general neural network. The protocol works for
  any netlist `rev_emit` supports, but larger circuits grow the garbled tables
  linearly (this circuit already sends 24,561,400 bytes per session).
- **Weights are public in the repo.** `src/model.cy` and
  `src/model_params.txt` contain the weights. The wire protocol never sends
  plaintext weights, but a Client that also has the source can read them.
  Hiding weights from the Client needs a non-public model artifact.
- **Semi-honest security only.** Yao garbling with fresh labels and
  point-and-permute protects the input from a semi-honest Server and the
  tables hide internals from a semi-honest Client. There is no
  cut-and-choose, no authenticated garbling against a malicious Server, and
  no formal security proof of the protocol code. OT is Chou-Orlandi over
  Ristretto255 with a hash-derived pad; the self-test verifies functional
  behavior on 64 pairs, not a proof.
- **Test-only reference check.** `sealed-client` checks the decoded score
  against the public `score_reference` formula so tampering fails closed in
  this demo. A private-weight deployment would not have that reference and
  would rely on decoding plus the signed transcript.
- **Kernel proof vs protocol proof.** `prove` and the independent
  `tools/verify_proof_c11` machine-check `model_step` for all `2^2624` inputs
  (132,164 gates, 33,408 wires, 0 garbage bits) and `certify` binds 17 claims.
  The network protocol, garbling and certificate code are tested by the
  harness and negative controls; they are not formally verified. `xlate` is a
  finite-corpus check (360 cases, 14,760 leaves).
- **Loopback only.** Sessions use `127.0.0.1` with plaintext TCP, no TLS, no
  peer authentication other than the Ed25519 certificate, and a fresh
  disposable server key each `make prove` run. A deployment needs a persistent
  key and an out-of-band trust anchor.
- **Single-threaded server, table cost dominates.** One session sends
  24,561,400 bytes and measured ~0.9 s end to end on this machine (garbling
  ~0.67 s). The 3-session batch measured 1.078 sessions/s (min 918 ms, p50
  925 ms, p95 925 ms, max 939 ms). Timings are machine-dependent and vary
  between runs. There is no batching of circuits, no multi-threading and no
  streaming.
- **Determinism.** Live sessions intentionally use OS randomness, so labels,
  tables, nonces, hashes and timings differ every run. Only the seeded
  self-test is reproducible, and the harness compares canonical JSON with all
  timing fields removed.
- **No FHE claim.** This is a garbled-circuit protocol with real OT, not
  leveled CKKS/FHE. `enc_rev`'s deterministic test key is used only to
  cross-check table counts and the inverse property.
- **DoS and framing.** Frame magic, version, tag and length (cap 128 MiB) are
  checked before allocation; five malformed probe modes are rejected and the
  server keeps serving. There is no authentication or rate limit, so a local
  peer can still consume CPU, memory and table-generation time.
- **No side-channel claims.** Timings and table sizes are visible (table size
  is fixed by the public netlist). The code is not constant-time.
- **Artifact sizes.** `artifacts/model.proof.json` (30 MB) and
  `artifacts/model.net.json` (11 MB) are the large deliverables; the repo
  total is about 104 MB including the cargo build cache.
