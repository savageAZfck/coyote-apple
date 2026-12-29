# Sealed-Inference Protocol v2

This document describes the implemented protocol in
`tools/protocol/src/lib.rs` and its binaries. The session type is
`src/inference.mps`.

## Constants

- Protocol name: `sealed-inference-v2`; wire version byte: `PROTOCOL_VERSION = 2`.
- Frame magic: `SI`; frame header: 8 bytes
  `[magic 2][version u8][tag u8][len u32 big-endian]` followed by `len` payload
  bytes. `len` is capped at `MAX_MSG_BYTES = 128 MiB` and checked before
  allocation.
- Message tags: `hello=1`, `ot_req=2`, `ot_rep=3`, `tables=4`, `ack=5`,
  `cert=6`. Unknown tags, wrong magic and wrong version are rejected.
- Labels: 128 bits (16 bytes). One colour bit per label (`label[0] & 1`);
  the two labels of a wire pair have opposite colour bits (point-and-permute).
- Model: 24 private bits, 8 hidden threshold units, bias 6, public score
  threshold 32 (`src/model_params.txt`). Kernel: 132,164 gates, 33,408 wires,
  1,501,544 table rows.

## Message flow

1. **hello (Server -> Client).** Version byte, 16-byte fresh server nonce,
   SHA-256 of `src/model.cy`, netlist SHA-256, and the 32-byte Ed25519 server
   public key. The Client checks version, both commitments against its own
   files, and the public key against its trust anchor.
2. **ot_req (Client -> Server).** 16-byte fresh client nonce followed by 24
   OT first messages (32 bytes each): a compressed Ristretto255 point
   `A = aG - cG` for each private input bit `c`.
3. **ot_rep (Server -> Client).** For each of the 24 private input wires:
   32-byte `B = bG` plus two 16-byte encrypted labels (32 bytes) = 64 bytes
   per wire (1,536 bytes total). Pad for choice `i` is derived from
   `b * (A + iG)`; the Server learns nothing about `c`.
4. **tables (Server -> Client).** Header: wire count 33,408, output wire
   index, output bits 64, private-wire count 24, table-blob length u64, and 24
   private-wire indices. Then 33,408 initial labels (L0 for every non-private
   wire, zeros for private wires), 64 decoder label pairs, and the table
   blob. The table blob has 1,501,544 rows of 16 bytes = 24,024,704 bytes;
   the full message is 24,561,400 bytes:
   - 750,772 forward rows: per gate, keyed by the colour bits of the inputs
     (controls + old target), value
     `outLabel XOR SHA256("cyenc-gate-v1" || gate_id_u32le || dir_u8 || labels)`.
   - 750,772 backward rows: per gate, keyed by control colours + new-target
     colour, value old target label under the same oracle with `dir=1`.
   The full `tables` message measured 24,561,400 bytes in live sessions
   (120-byte header + 534,528 bytes initial labels + 2,048 bytes decoders +
   24,024,704-byte table blob).
5. **ack (Client -> Server).** Client nonce (16 bytes) plus a 32-byte ack
   digest: `SHA256("sealed-ack-v1" || client_nonce || server_nonce ||
   table_sha256 || output_label_hash)`.
6. **cert (Server -> Client).** JSON with `body`, `pubkey`, `signature`.
   `body` is the canonical string:
   `sealed-inference-v2|model=<hex>|netlist=<hex>|tables=<hex>|ot=24|server_nonce=<hex>|client_nonce=<hex>|ack=<hex>|transcript=<hex>`
   signed with Ed25519. Measured certificate message: 708 bytes.

## Client evaluation and backward pass

The Client takes the public initial labels and its 24 OT-obtained private
input labels, then:

1. Evaluates all 132,164 gates forward using forward table rows.
2. Decodes the 64-bit score output and compares it with the public reference
   formula (`score_reference(input)`); a mismatch fails closed. Decodes the
   decision (`score >= 32`).
3. Walks the gates backward using backward rows, recovering the old target
   label at each gate, and requires all 33,408 restored labels to hash to the
   initial-label digest (`labels_hash`, domain `sealed-labels-v1`). A mismatch
   fails closed.
4. Computes the ack digest and sends `ack`.
5. Verifies the certificate offline: body starts with `sealed-inference-v2|`,
   pubkey matches the trust anchor, signature is valid, and (when given)
   server nonce / table hash / client nonce match local values. The transcript
   hash covers `hello`, `ot_req`, `ot_rep`, `tables`, `ack` payloads under
   domain `sealed-transcript-v1`; the cert itself is excluded.

The Client writes `trace.jsonl` with all six message labels, and
`coyote-apple sessions src/inference.mps --trace trace.jsonl` checks it
against the session type.

## Server behavior

- `serve` handles up to `--max-sessions N` sequential sessions (default 1);
  each session uses fresh OS-random labels, a fresh server nonce and fresh
  tables. `--idle-ms` bounds accept waiting (default 60,000 ms).
- `--key` loads a 32-byte Ed25519 seed; `--ephemeral-key` generates a fresh
  signing key.
- Malformed frames (bad magic, bad version, bad tag, oversized length,
  truncated payload) return a session error before allocation; the accept
  loop continues to the next connection without stopping.
- `--tamper-table` flips one table row and `--tamper-ot` corrupts the first
  private-wire OT labels; both are for negative tests.
- The Server logs only message sizes and SHA-256 digests, counts and timings.
  It never logs input bits or the score. In live runs the Server receives only
  the ack digest, not the decoded score.

## OT details

1-of-2 Chou-Orlandi OT over Ristretto255: receiver picks `a`, sends
`A = aG - cG`; sender picks `b`, sends `B = bG` and encrypts message `i` with
a pad derived from `b * (A + iG)`. Receiver decrypts the chosen message with
`aB = abG`; the other message decryption does not recover the chosen label.
The self-test checks 64 pairs: 64/64 chosen labels recovered, 64/64
wrong-choice extractions rejected.

## Batch and probes

`sealed-client run-batch --count N [--input-seed HEX]` runs `N` sequential
sessions against a server started with `--max-sessions N`. Inputs are derived
deterministically from the seed (`SHA256("sealed-batch-input-v1" || seed ||
index)` masked to the 24-bit range). The batch report records per-session
scores, table hashes, latency percentiles and unique table/nonce/transcript
counts.

`sealed-client probe --mode magic|version|tag|len|trunc` sends one malformed
frame after reading the Server hello, for server-hardening tests.
