# fold — 48-round folded checksum over a 24-word boot-forged memory table.
name fold
out r0 r1 r2 r3 r4 m0 m1 m23
data m0, 0x9e3779b97f4a7c15
data m1, 0xbf58476d1ce4e5b9
data m2, 0x94d049bb133111eb
data m3, 0x6a09e667f3bcc908
data m4, 0xbb67ae8584caa73b
data m5, 0x3c6ef372fe94f82b
data m6, 0xa54ff53a5f1d36f1
data m7, 0x510e527fade682d1
data m8, 0x9b05688c2b3e6c1f
data m9, 0x1f83d9abfb41bd6b
data m10, 0x5be0cd19137e2179
data m11, 0x428a2f98d728ae22
data m12, 0x7137449123ef65cd
data m13, 0xb5c0fbcfec4d3b2f
data m14, 0xe9b5dba58189dbbc
data m15, 0x3956c25bf348b538
data m16, 0x59f111f1b605d019
data m17, 0x923f82a4af194f9b
data m18, 0xab1c5ed5da6d8118
data m19, 0xd807aa98a3030242
data m20, 0x12835b0145706fbe
data m21, 0x243185be4ee4b28c
data m22, 0x550c7dc3d5ffb4e2
data m23, 0x72be5d74f27b896f
macro fold_round
  loadx r0, m0
  add r1, r0
  xrotl r2, r1, 7
  storex r2, m0
  loadx r3, m1
  xor r3, r2
  xshr r4, r3, 5
  tand r1, r2, r4
  xrotr r3, r1, 9
  storex r3, m1
  swap r0, r3
  xrotl r4, r0, 11
endmacro
repeat 48
  fold_round
endrepeat
loadx r0, m23
storex r0, m0
add r1, r2
