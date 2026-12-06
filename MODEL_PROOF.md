# Proof-carrying model artifacts

A certified program is only as trustworthy as the weights it was
certified against. `modelproof` makes the weight directory a proof
obligation: the certificate binds a single root over every file and
every tensor, and every `param` declaration must resolve into that
artifact with a compatible dtype and shape.

```cy
// @model models/proof

param q0: frozen f32[4, 4] @ "models/proof/layers_0.safetensors::model.layers.0.q"
```

```
                 ┌──────────── tree walk ────────────┐
 files ──────────┤ sha256(file)                      │
                 │ sha256(tensor payload) × N        ├──► root
 safetensors ────┤ offset/shape/dtype invariants     │
                 │ layer-index contiguous cover      │
                 └───────────────────────────────────┘
                          │
        param "file::tensor" ──► resolve ──► dtype? shape? ──► held
```

## What is proved

`model prove <dir>` emits a portable `cymodel-proof/0.1` manifest:

- **Completeness** — every regular file under the directory, with its
  byte length and SHA-256. Symlinks are rejected, so the tree is what
  it claims to be.
- **Tensor digests** — for each safetensors tensor, the digest of its
  payload bytes (not just the file) plus dtype, shape, element count,
  and byte span.
- **One root** — `SHA-256` over a canonical, ordered listing of every
  file and tensor line. Any added, removed, resized, reordered, or
  rewritten artifact changes the root.
- **Structural validity** — the header length fits the file, the header
  is JSON, every tensor's `[start, end]` is in range, spans are ordered
  and disjoint, `product(shape) × dtype_size == span`, and the spans
  cover the data section exactly (no trailing bytes).
- **Layer totality** — tensor names carrying `layers.<N>.` are grouped
  by index, and the index set must be a contiguous cover `0..k`. A
  missing shard or an extra layer breaks it.

`certify` adds the **binding** layer: for every `param … @ "file::tensor"`
in the source, the file must resolve inside the declared artifact, the
tensor must exist, the safetensors dtype must be compatible with the
declared dtype (`f16` accepts `F16`/`BF16`, `q4` accepts `U8`/`Q4`, …),
and a literal shape must match the tensor shape (or, for a `[a:b]`
slice, the declared element count must match the tensor width). Results
land in the `model_artifact` claim as `bindings` and `violations`.

## Commands

```
coyote-apple model gen <dir> [--layers N]     deterministic tiny artifact
coyote-apple model inspect <dir>              file/tensor table + root
coyote-apple model prove <dir> [-o proof.json]
coyote-apple model verify <proof.json> [--dir D]
```

`model verify` re-scans the directory, re-derives the manifest, and
compares **every** entry — root, parameter count, total bytes, each
file digest, each tensor digest and shape, the dtype histogram, and the
layer cover. It prints each discrepancy and exits non-zero.

```
$ coyote-apple model gen models/proof --layers 2
$ coyote-apple model prove models/proof -o /tmp/mp.proof.json
  3 files · 4 tensors · 64 params
  layers: [0, 1] · 2 shards · cover ✓
  root: 9e0a2c437e3e572a22425b5b5a67e04ed3cfd956f3ab8ebd5c4084b2ad84c4b6
$ coyote-apple model verify /tmp/mp.proof.json --dir models/proof
✓ verified — every file and tensor matches the proof
```

Tampering:

```
$ touch models/proof/smuggled.bin
$ coyote-apple model verify /tmp/mp.proof.json --dir models/proof
  ✗ file count: proof 3 vs artifact 4
  ✗ smuggled.bin: missing from proof
✗ 3 mismatches
```

A single flipped byte in a weight shard breaks the root and the tensor
digest; `certify --check` on the bound program then reports
`model_artifact: BROKEN`.

## In the certificate

`// @model DIR` opts a program in. `certify` records the full manifest
under `model_artifact`; `certify --check` re-reads the directive,
re-scans the directory, and requires the same root, the same
`bindings`, the same `violations`, and the same file count. A program
with no `@model` passes vacuously with `{"note": "no @model declared"}`.

The certificate therefore binds three things together: the program
source digest, the toolchain, and the weight artifact root. Neither the
program nor the weights can move without breaking `--check`.

## Scale

`models/qwen3-0.6b` (1.4 GiB, 311 tensors, 751,632,384 parameters) scans
in about 1m45s in a debug build — the proof is linear in artifact bytes,
and every tensor payload is hashed independently so a consumer can
verify a single shard without the whole checkpoint.

## Limits, stated plainly

- **This is integrity, not training provenance.** The proof says the
  bytes are the bytes the certifier saw. It does not prove those bytes
  came from a particular dataset or training run; pair it with
  `provenance`, the audit chain, and the reversible-training claim for
  that.
- **The root is a commitment, not a signature.** Anyone can recompute
  it. Authenticity comes from signing the certificate (or the proof
  file) with a key the verifier trusts; the manifest is the payload
  that signature covers.
- **Safetensors only for tensor-level claims.** Other files are hashed
  as opaque blobs; only `.safetensors` gets the offset/shape/dtype
  checks.
- **Symbolic shapes are trusted.** A `param` whose dims are symbolic
  (`Dim::Name`) skips the literal shape comparison and is marked
  `shape_checked: false` rather than failing.
- **Slices are width-checked, not offset-checked.** A `[a:b]` read is
  compared against the tensor's rank-1 width; the tool does not prove
  the runtime slice lands where the author intended.
- **A directory, not a distribution format.** The manifest covers the
  files present; it does not model remote fetching, chunked downloads,
  or sharded indices beyond the name-based layer cover.
