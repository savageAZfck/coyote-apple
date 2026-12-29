# arx — 64-round ARX-style reversible mixer on four live registers plus a
# memory spill slot. Uses add, rotate-XOR, logical shift-XOR, Toffoli XOR
# (tand), three-way XOR (txor), swap, loadx/storex and immediate XOR.
name arx
out r0 r1 r2 r3 r4 m0 m1
xori r0, 0x9e3779b97f4a7c15
xori r1, 0xbf58476d1ce4e5b9
xori r2, 0x94d049bb133111eb
xori r3, 0x6a09e667f3bcc908
xori r4, 0xbb67ae8584caa73b
macro arx_round s
  add r0, r1
  xrotl r1, r0, $1
  xor r2, r1
  xrotr r3, r2, 17
  add r3, r0
  xrotl r0, r3, 5
  xshr r2, r3, 3
  tand r1, r2, r3
  swap r1, r2
  txor r4, r0, r3
  storex r0, m0
  loadx r3, m0
  xrotl r2, r3, 9
  xshl r1, r2, 11
  xori r4, 0x5a5a5a5a
endmacro
repeat 64
  arx_round 13
endrepeat
storex r0, m1
