# proof.json format (`cygateproof/0.1`)

`coyote-apple prove <file.cy> --fn NAME -o proof.json` writes a
self-contained proof artifact. Anyone can re-check it with
`tools/verify_proof.c` (C11, libc only, no code shared with `src/rup.rs`)
or with `coyote-apple prove ... --check proof.json`.

Build the independent checker with:

```bash
cc -O2 -std=c11 tools/verify_proof.c -o /tmp/verify-proof
/tmp/verify-proof proof.json
```

## Fields

| Field | Type | Meaning |
|---|---|---|
| `spec` | string | `"cygateproof/0.1"` |
| `file` | string | source path shown in the report |
| `function` | string | proved `rev host fn` name |
| `netlist_sha256` | string | hex SHA-256 of the gate list (`gates_ir`) |
| `nvars` | int | CNF variable count; literals are in `1..=nvars` |
| `cnf_clauses` | int | number of clauses in `cnf` |
| `input_bits` | int | total input bits of the netlist |
| `gates` | int | number of gates in `netlist_gates` |
| `wires` | int | number of wires in the netlist |
| `lemmas` | int | number of clauses in `proof` |
| `cutpoints` | int | number of cut-point equivalence obligations |
| `theorems` | array | `["equiv_forward", "reversing_restores_every_wire", "compiler_inverse_exact"]` |
| `proof` | array of clauses | RUP refutation, each clause a list of DIMACS literals; ends with `[]` |
| `cnf` | array of clauses | miter CNF; the first `cnf_clauses` clauses of the formula |
| `netlist_gates` | array | `[kind, a, b, t]` per gate: `0` NOT(`t`); `1` CNOT(`a`,`b`) with fourth field `0`; `2` Toffoli(`a`,`b`,`t`) |

## What the independent checker validates

1. The field schema is exact: every required field is present, unknown or
   duplicate fields fail, `cnf_clauses`, `gates`, `lemmas`, and `cutpoints`
   match the embedded data, and `wires` and `input_bits` are in range.
2. Every literal in `cnf` and `proof` is in range `1..=nvars`; `proof`
   ends with the empty clause.
3. Each lemma in `proof` is RUP (reverse unit propagation) against `cnf`
   plus the lemmas before it.
4. Every gate in `netlist_gates` is a valid NOT/CNOT/Toffoli involution
   over `0..wires`; the reversed gate list therefore restores every wire.
5. `netlist_sha256` matches the SHA-256 that the checker recomputes over the
   gate list (`gates_ir`).
6. Gate-to-CNF link: each gate is replayed with the same symbolic Tseitin
   encoding as the miter encoder, and every derived NOT/CNOT/Toffoli
   transition clause must appear verbatim (up to literal order) as one
   contiguous block in `cnf`.
7. `compiler_inverse_exact` holds for the compiler-derived inverse
   netlist: its gate sequence is the forward update gate list in reverse
   order, excluding the state-seed copies. The kernel reversal rule
   certifies that every gate is an involution, so the reverse list
   restores every wire, including ancillas, for every input.

The checker trusts the CNF encoding as the statement of the theorem. The
CDCL solver is untrusted. `src/rup.rs` remains the small trusted kernel;
`tools/verify_proof.c` is an independent second implementation for
cross-checking.

## DRAT export

`coyote-apple prove <file.cy> --fn NAME --drat proof.drat --cnf miter.cnf`
writes the miter CNF in DIMACS format and the RUP sequence as a DRAT
proof (additions only, ending with `0`). External checkers such as
`drat-trim miter.cnf proof.drat` can check unsatisfiability without any
coyote code.
