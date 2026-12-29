# mixer — 64-round stream mixer over a 16-word boot-forged memory table.
# Every round folds memory loads/stores, adds, rotate/shift XORs, Toffoli XOR
# and three-way XOR across r0..r5. r15 is reserved for the data pseudo-op.
name mixer
out r0 r1 r2 r3 m0 m1 m2 m3 m15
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
macro mix_round
  loadx r0, m0
  add r1, r0
  xrotl r2, r1, 7
  tand r3, r1, r2
  storex r3, m1
  loadx r4, m2
  xor r4, r2
  xshr r5, r4, 5
  txor r1, r4, r5
  xrotr r2, r1, 9
  storex r2, m3
  add r4, r0
  swap r4, r5
  xrotl r0, r4, 11
  xshl r5, r0, 13
  txor r0, r5, r1
endmacro
repeat 64
  mix_round
endrepeat
storex r1, m0
xrotl r2, r3, 21
