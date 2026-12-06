# Encrypted reversible computation

`enc_rev` runs a reversible program on **garbled** data. The evaluator
is handed 128-bit labels, one per wire value, and executes the lowered
NOT/CNOT/Toffoli netlist by table lookup. It never sees a plaintext bit
on the way forward **or on the way back**: reversibility gives a
backward table per gate, so the inverse uncomputes in ciphertext space
and recovers the input labels bit for bit.

```cy
// @enc rev enc_mix
rev host fn enc_mix(st: Pair, key: i64) -> Pair { … }
```

```
        plaintext ──encode──► labels ──forward tables──► output labels ──decode──► result
                                 │                              │
                                 └── initial labels ◄──backward tables──┘
                                        (uncompute in ciphertext space)
```

This is Yao's garbled-circuit construction, not a leveled FHE scheme.
That distinction is deliberate and stated below.

## What is built

1. The function is lowered to a bit-level netlist by the same pass
   `rev_emit` uses: NOT, CNOT, Toffoli, with every wire version known.
2. Every wire version gets two labels `L0`, `L1`. Each label is 128 bits
   with a random **colour** bit in its low bit; the two colours differ.
   Colours choose table rows, not truth values, so the row layout leaks
   nothing about the wire's value.
3. For a gate with inputs `x₁…x_k` and output `y`, the forward table has
   `2^k` rows. Row `i` stores

   ```
   L_y[g(x)]  XOR  H(x₁ ‖ … ‖ x_k ‖ gate_id ‖ 0)
   ```

   indexed by the colour vector of the input labels. Evaluating a gate
   is one row select and one XOR with the same hash. The evaluator must
   hold the exact input labels; without them every row is a one-time
   pad.
4. Because NOT, CNOT, and Toffoli are self-inverse, each gate also gets
   a **backward table** mapping `(controls, t_out)` to `t_in`. Running
   the gate list in reverse with the backward tables restores every wire
   version, including ancillas.
5. Decoding compares an output label with the final version's label
   pair. The decoder is a separate step; the evaluator's trace is just
   labels.

## What is checked

For each selected function the claim records and the tool verifies:

| fact | meaning |
| --- | --- |
| `faithful` | decoding the forward labels equals the plaintext gate-list result |
| `inverse_labels` | the backward pass returns every **initial label** exactly, not merely a matching value |
| `label_bits` | 128 |
| `table_entries` | `Σ 2^arity` per gate, forward + backward |
| `wrong_key_probe` | every table entry, decrypted under a key the evaluator never holds, fails to land on any valid label |

`faithful` is checked against a plaintext run of the *same* gate list.
`rev_emit` already verifies that gate list against the language
interpreter, so the chain is: source ⇄ gates ⇄ plaintext bits ⇄
labels. `inverse_labels` is the reversible-specific claim: the backward
tables compose to the identity on the label vector, so uncompute leaks
no more than compute.

## Running it

```
$ coyote-apple enc_rev examples/enc_rev.cy
enc_rev — examples/enc_rev.cy
  ✓ enc_mix · 1728 wires · 6364 gates · 69152 table entries · 128 labels
    plaintext in  st.x=-8599502645856879302, st.y=-8314312373464278391, key=3803816879684376217
    decoded  out  ret.x=3016782654384189350, ret.y=7852619128454211593
    faithful=true inverse_labels=true wrong-key probes=69152 collisions=0
✓ pass — encrypted forward and backward evaluation hold
```

`--fn NAME` selects one function; without it every `rev host fn` is
garbled. `--json` emits the full claim.

A bigger circuit, the 8-round ARX mixer from `examples/arx.cy`:

```
16,876 gates · 171,328 table entries · 4,352 wires · ~5 s
faithful=true inverse_labels=true wrong-key probes=171,328 collisions=0
```

## In the certificate

`// @enc rev NAME[, NAME]` opts a program into the claim. `certify`
binds it as `encrypted_reversible`; `certify --check` re-reads the
directive, re-garbles from the same deterministic test key, and compares
the verdict, `faithful`, `inverse_labels`, and table count for every
named function. A program with no `@enc` passes vacuously with
`{"note": "no @enc declared"}`.

The key is derived from the netlist hash so certificates re-derive:

```
key_commitment = SHA-256("cyenc-rev-test-key" ‖ netlist_sha256 ‖ name)
```

That is a **test key**, and the docs say so in the claim. A deployment
derives labels from a secret seed with fresh randomness per garbling and
ships only the label tables plus the receiver's input labels (via
oblivious transfer, in the full two-party protocol).

## Limits, stated plainly

- **Not FHE.** This is a single-evaluation garbled/randomized encoding.
  It does not support unlimited composition of ciphertexts carrying
  state across requests, and it does not provide key-homomorphic
  evaluation. The `enc fn` stratum covers the linear CKKS-style path;
  `enc_rev` covers the bit-level reversible path.
- **One garbling per evaluation.** Garbled circuits are private for one
  evaluation. Reusing the same labels and output decoding for a second
  input is not modelled here and is not safe in general.
- **Hash-based security.** Gate hiding relies on SHA-256 as a random
  oracle (the standard correlation-robust-hash assumption). The tool
  checks the mechanical properties; it does not run a cryptanalytic
  reduction.
- **The test key is public.** Reproducibility for `certify --check`
  requires a deterministic seed. Secrecy in deployment comes from a
  secret seed and a real label-transfer protocol, which are outside the
  certificate.
- **Straight-line circuits.** The netlist must be gate-lowerable by
  `rev_emit`; loops, `uncall` of unsupported callees, and non-i64 fields
  are reported as unsupported rather than silently garbled.
- **Cost is linear in gates × table width.** `arx8` is ~171k entries and
  ~5 s. This is a demonstration of the mechanism at a real scale, not a
  production OT/transport stack.

The property that *is* claimed: given the netlist, the 128-bit labels,
and the label tables, the evaluator computes the function without
plaintext, and the backward tables recover the exact input labels. Both
are re-derived by `certify --check`.
