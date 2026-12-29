# mulconst — multiply an immediate by 37 by 36 repeated reversible additions.
# r0 = a (seeded by xor from zero), r2 = copy of r0, then r2 += r0 36 times.
# 123456789 * 37 = 4567901193. No multiplication instruction exists: the ISA
# carries the product as repeated constant-trip addition.
name mulconst
out r0 r2 m0
xori r0, 123456789
xor r2, r0
repeat 36
  add r2, r0
endrepeat
storex r2, m0
