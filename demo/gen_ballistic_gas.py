#!/usr/bin/env python3
"""Generate ballistic_gas.cy v2 — in-place swap-network lattice gas.

State: one i64 row-bitmask per (channel,row): NE(+1,+1) NW(+1,-1)
SE(-1,+1) SW(-1,-1) on a 24x24 torus, plus workspace bits w1,w2.
Generation = Collide then Move, both in-place permutations:
  Collide: per site, nested reversible conditional (fi):
    if only NE+SW present: swap bits (NE<->NW),(SE<->SW)  [rotate 90deg]
    elif only NW+SE present: same swaps                    [rotate back]
    assertions are the opposite pattern, per Janus discipline.
  Move: per channel, rotate contents along diagonal cycles via
    anchor swaps swap(v0,vk) — a bit permutation, in place.
Bit swaps use workspace bits w1,w2 (extract, clear, place, clear):
every update is Janus-legal and w1/w2 return to zero after each swap.
Ball count is conserved exactly (permutations only).
"""
import sys

R = 24
OUT = sys.argv[1] if len(sys.argv) > 1 else "ballistic_gas.cy"
CH = ["ne", "nw", "se", "sw"]
FIELDS = [f"{c}{r}" for c in CH for r in range(R)]

def bit(f, c):
    return f"bitand(shr({f}, {c}), 1)"

def bit_not(f, c):
    return f"bitxor({bit(f, c)}, 1)"

def h1_expr(r, c):
    return (f"bitand(bitand(bitand({bit('ne'+str(r), c)}, {bit_not('nw'+str(r), c)}), "
            f"{bit_not('se'+str(r), c)}), {bit('sw'+str(r), c)}) == 1")

def h2_expr(r, c):
    return (f"bitand(bitand(bitand({bit_not('ne'+str(r), c)}, {bit('nw'+str(r), c)}), "
            f"{bit('se'+str(r), c)}), {bit_not('sw'+str(r), c)}) == 1")

def swap_bits(fx, ix, fy, iy):
    """Workspace-free cross-field bit swap (3-XOR trick). fx != fy always
    in this program (collisions: across channels; moves: across rows).
    Each RHS reads only the other field, so Janus holds and the swap is
    a bijection on the FULL i64 domain (revcheck-safe, no workspace
    invariant): X.ix ^= Y.iy ; Y.iy ^= X.ix(now a^b) ; X.ix ^= Y.iy(now a)."""
    assert fx != fy
    return [
        f"    {fx} ^= shl(bitand(shr({fy}, {iy}), 1), {ix});",
        f"    {fy} ^= shl(bitand(shr({fx}, {ix}), 1), {iy});",
        f"    {fx} ^= shl(bitand(shr({fy}, {iy}), 1), {ix});",
    ]

L = []
L.append("// ballistic_gas — Fredkin-Toffoli conservative logic, running.")
L.append("//")
L.append("// A reversible lattice gas on a 24x24 torus: balls with velocities")
L.append("// NE/NW/SE/SW. Collisions are the conservative-logic primitive:")
L.append("// a head-on NE+SW pair rotates to NW+SE and back — the collision")
L.append("// geometry of the Fredkin gate in Fredkin & Toffoli's billiard-ball")
L.append("// computer (MIT LCS TM-197, 1982), whose gate basis (NOT/CNOT/Toffoli)")
L.append("// is exactly the basis `rev_emit` lowers this program to.")
L.append("//")
L.append("// One generation is a `rev host fn` bijection, in place:")
L.append("//   Collide: per site, a nested reversible conditional swaps the")
L.append("//     velocity bits (NE<->NW, SE<->SW) iff exactly a head-on pair")
L.append("//     is present; assertions are the opposite pattern (Janus).")
L.append("//   Move: per channel, contents rotate along diagonal cycles via")
L.append("//     anchor bit-swaps (a transposition decomposition).")
L.append("// Bit swaps are workspace-free 3-XOR exchanges between fields")
L.append("// (each RHS reads only the other field), so the step is a")
L.append("// bijection on the full i64 domain. Only permutations act, so")
L.append("// ball count is conserved exactly. The compiler derives the")
L.append("// inverse; `uncall step_gas` runs the gas backward to the seed.")
L.append("")
L.append("struct Gas { " + ", ".join(f"{f}: i64" for f in FIELDS) + " }")
L.append("")
L.append("rev host fn step_gas(st: Gas) -> Gas {")
for f in FIELDS:
    L.append(f"    var {f} = st.{f};")
# --- Collide phase ---
for r in range(R):
    for c in range(R):
        rot = swap_bits(f"ne{r}", c, f"nw{r}", c) + swap_bits(f"se{r}", c, f"sw{r}", c)
        L.append(f"    if {h1_expr(r, c)} {{")
        L.extend("    " + s.strip() if False else s for s in rot)
        L.append("    } else {")
        L.append(f"        if {h2_expr(r, c)} {{")
        L.extend("    " + s for s in rot)
        L.append("        } else {")
        L.append(f"            ne{r} ^= 0;")
        L.append(f"        }} fi ({h1_expr(r, c)});")
        L.append(f"    }} fi ({h2_expr(r, c)});")
# --- Move phase ---
def cycle_swaps(channel, nodes):
    """nodes: list of (row,col) in motion order. Rotate contents forward."""
    out = []
    r0, c0 = nodes[0]
    for (r, c) in nodes[1:]:
        out += swap_bits(f"{channel}{r0}", c0, f"{channel}{r}", c)
    return out

# NE (+1,+1): diagonals r-c const
for d in range(R):
    nodes = [(k, (k - d) % R) for k in range(R)]
    L.extend(cycle_swaps("ne", nodes))
# NW (+1,-1): diagonals r+c const, motion order (+1,-1)
for d in range(R):
    nodes = [(k, (d - k) % R) for k in range(R)]
    L.extend(cycle_swaps("nw", nodes))
# SE (-1,+1): same diagonals, motion order (-1,+1)
for d in range(R):
    nodes = [((-k) % R, (d + k) % R) for k in range(R)]
    L.extend(cycle_swaps("se", nodes))
# SW (-1,-1): r-c const, motion order (-1,-1)
for d in range(R):
    nodes = [((-k) % R, (d - k) % R) for k in range(R)]
    L.extend(cycle_swaps("sw", nodes))

pack = ", ".join(f"{f}: {f}" for f in FIELDS)
L.append(f"    return Gas {{ {pack} }};")
L.append("}")
L.append("")

seed = {c: [0] * R for c in CH}
def put(ch, r, c):
    seed[ch][r % R] |= (1 << (c % R))
for i in range(10):
    put("ne", 2 + i, 2 + i)
    put("nw", 2 + i, 21 - i)
put("ne", 10, 10)
put("sw", 12, 12)
for i in range(4):
    put("se", 20 - i, 3 + i)
    put("sw", 21 - i, 20 - i)

def sgn(v):
    return v - (1 << 64) if v >= (1 << 63) else v

seed_lits = []
for c in CH:
    for r in range(R):
        seed_lits.append(f"{c}{r}: {sgn(seed[c][r])}")
L.append("host fn snap(st: Gas, tag: i64, gen: i64) -> i64 {")
for c in CH:
    for r in range(R):
        L.append(f'    print("S", tag, gen, "{c}", {r}, st.{c}{r});')
L.append("    return gen;")
L.append("}")
L.append("")
L.append("host fn main() -> i64 {")
L.append(f"    var st = Gas {{ {', '.join(seed_lits)} }};")
L.append("    var sink = snap(st, 0, 0);")
L.append("    var gen = 0;")
L.append("    while gen < 600 {")
L.append("        st = step_gas(st);")
L.append("        gen += 1;")
L.append("        if gen % 10 == 0 { sink = snap(st, 0, gen); } else {")
L.append("            if gen < 30 { sink = snap(st, 0, gen); }")
L.append("        }")
L.append("    }")
L.append('    print("FWD_DONE", gen);')
L.append("    while gen > 0 {")
L.append("        st = uncall step_gas(st);")
L.append("        gen -= 1;")
L.append("        if gen % 10 == 0 { sink = snap(st, 1, gen); } else {")
L.append("            if gen < 30 { sink = snap(st, 1, gen); }")
L.append("        }")
L.append("    }")
L.append("    var diff = 0;")
for c in CH:
    for r in range(R):
        L.append(f"    diff = bitxor(diff, bitxor(st.{c}{r}, {sgn(seed[c][r])}));")
L.append('    print("xor_diff =", diff);')
L.append("    var ok = 0;")
L.append("    if diff == 0 { ok = 1; }")
L.append('    print("roundtrip =", ok);')
L.append("    return ok;")
L.append("}")

with open(OUT, "w") as fh:
    fh.write("\n".join(L) + "\n")
balls = sum(bin(v).count("1") for c in CH for v in seed[c])
print(f"wrote {OUT}: {R}x{R} x4ch, seed balls={balls}, lines={len(L)}")
