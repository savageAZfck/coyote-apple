#!/usr/bin/env python3
"""Generate backward_universe .cy: bijective Life-like step as rev host fn.

Construction (the doubled-state trick that makes Life reversible):
  state per row: cur = current generation bitmask, prev = previous generation.
  step: prev ^= LifeRule(cur); swap(cur, prev)   -- per row, then all swaps.
The rule application XORs into prev (cur untouched while reading), so every
cell update is Janus-legal; the swap is self-inverse; the whole generation
step is a bijection whose inverse the coyote compiler derives (uncall).
Rule masks are built with bitmask SWAR adders over the 8 neighbor planes
into workspace fields, applied, then uncomputed (Bennett) back to zero.
"""
import random, sys

ROWS = int(sys.argv[1]) if len(sys.argv) > 1 else 64
GENS = int(sys.argv[2]) if len(sys.argv) > 2 else 10000
SNAP = int(sys.argv[3]) if len(sys.argv) > 3 else 50
OUT = sys.argv[4] if len(sys.argv) > 4 else "examples/life_rev.cy"
MASK = (1 << 64) - 1

def signed(v):
    v &= MASK
    return v - (1 << 64) if v >= (1 << 63) else v

rng = random.Random(20261212)
seed_rows = []
for r in range(ROWS):
    row = 0
    for c in range(ROWS):
        if rng.random() < 0.22:
            row |= (1 << c)
    seed_rows.append(row)
# plant a glider top-left for the eye
def set_cell(r, c):
    seed_rows[r % ROWS] |= (1 << (c % ROWS))
for (r, c) in [(2,3),(3,4),(4,2),(4,3),(4,4)]:
    set_cell(r, c)

C = [f"c{r}" for r in range(ROWS)]
P = [f"p{r}" for r in range(ROWS)]
WS = [f"q{k}" for k in range(8)] + [f"a{k}" for k in range(8)] + \
     [f"b{k}" for k in range(8)] + ["ones", "twos", "fours", "rule"]
ALL = C + P + WS

L = []
L.append("// life_rev — the Backward Universe: a reversible Life-like automaton.")
L.append("//")
L.append("// One generation is a `rev host fn` bijection on a doubled state:")
L.append("// (cur, prev) row bitmasks. Per row: prev ^= LifeRule(cur) [cur is")
L.append("// read-only during the sweep], then cur <=> prev for every row.")
L.append("// The step is a permutation of the full state; the compiler derives")
L.append("// its inverse, so `uncall life_step` runs the universe backward.")
L.append("// No tape: nothing is recorded. The inverse was never written.")
L.append("//")
L.append("// Rule masks are SWAR full-adders over the 8 toroidal neighbor planes")
L.append("// into workspace fields, applied to prev, then uncomputed to zero")
L.append("// (Bennett) before the next row. Workspace ends every step at zero.")
L.append(f"// grid {ROWS}x{ROWS} toroidal, {GENS} generations there and back.")
L.append("")

L.append("struct Grid { " + ", ".join(f"{f}: i64" for f in ALL) + " }")
L.append("")
L.append("rev host fn life_step(st: Grid) -> Grid {")
for f in ALL:
    L.append(f"    var {f} = st.{f};")
for r in range(ROWS):
    up, mid, dn = C[(r - 1) % ROWS], C[r], C[(r + 1) % ROWS]
    planes = [f"rotl({up}, 1)", up, f"ror({up}, 1)",
              f"rotl({mid}, 1)", f"ror({mid}, 1)",
              f"rotl({dn}, 1)", dn, f"ror({dn}, 1)"]
    for k in range(8):
        L.append(f"    q{k} ^= {planes[k]};")
    for k in range(8):
        L.append(f"    a{k} ^= bitand(ones, q{k});")
        L.append(f"    ones ^= q{k};")
        L.append(f"    b{k} ^= bitand(twos, a{k});")
        L.append(f"    twos ^= a{k};")
        L.append(f"    fours ^= b{k};")
    eq3 = "bitand(bitand(ones, twos), bitxor(fours, -1))"
    eq2 = f"bitand({mid}, bitand(bitand(twos, bitxor(ones, -1)), bitxor(fours, -1)))"
    L.append(f"    rule ^= {eq3};")
    L.append(f"    rule ^= {eq2};")
    L.append(f"    p{r} ^= rule;")
    L.append(f"    rule ^= {eq2};")
    L.append(f"    rule ^= {eq3};")
    for k in reversed(range(8)):
        L.append(f"    fours ^= b{k};")
        L.append(f"    twos ^= a{k};")
        L.append(f"    b{k} ^= bitand(twos, a{k});")
        L.append(f"    ones ^= q{k};")
        L.append(f"    a{k} ^= bitand(ones, q{k});")
    for k in reversed(range(8)):
        L.append(f"    q{k} ^= {planes[k]};")
for r in range(ROWS):
    L.append(f"    {C[r]} <=> {P[r]};")
pack = ", ".join(f"{f}: {f}" for f in ALL)
L.append(f"    return Grid {{ {pack} }};")
L.append("}")
L.append("")

for name, tag in [("snapF", "F"), ("snapB", "B")]:
    L.append(f"host fn {name}(st: Grid, gen: i64) -> i64 {{")
    for r in range(ROWS):
        L.append(f'    print("{tag}", gen, {r}, st.c{r});')
    L.append("    return gen;")
    L.append("}")
    L.append("")

seed_lits = ", ".join(f"c{r}: {signed(seed_rows[r])}" for r in range(ROWS))
zero_lits = ", ".join(f"{f}: 0" for f in P + WS)
L.append("host fn main() -> i64 {")
L.append(f"    var st = Grid {{ {seed_lits}, {zero_lits} }};")
L.append("    var sink = snapF(st, 0);")
L.append("    var gen = 0;")
L.append(f"    while gen < {GENS} {{")
L.append("        st = life_step(st);")
L.append("        gen += 1;")
L.append(f"        if gen % {SNAP} == 0 {{ sink = snapF(st, gen); }}")
L.append("    }")
L.append('    print("FWD_DONE", gen);')
L.append("    while gen > 0 {")
L.append("        st = uncall life_step(st);")
L.append("        gen -= 1;")
L.append(f"        if gen % {SNAP} == 0 {{ sink = snapB(st, gen); }}")
L.append("    }")
L.append("    var diff = 0;")
for r in range(ROWS):
    L.append(f"    diff = bitxor(diff, bitxor(st.c{r}, {signed(seed_rows[r])}));")
L.append('    print("xor_diff =", diff);')
L.append("    var ok = 0;")
L.append("    if diff == 0 { ok = 1; }")
L.append('    print("roundtrip =", ok);')
L.append("    return ok;")
L.append("}")

with open(OUT, "w") as fh:
    fh.write("\n".join(L) + "\n")
print(f"wrote {OUT}: {ROWS}x{ROWS} grid, {GENS} gens, snap every {SNAP}, {len(L)} lines")
