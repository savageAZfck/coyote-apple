# permnet — controlled-swap permutation network over 12 data registers with
# three control registers (r12=1 odd, r13=0 even, r14=3 odd), followed by
# arithmetic mixing. Uses labels for section offsets and a macro layer.
name permnet
out r0 r1 r2 r3 r4 r5 r6 r7 r8 r9 r10 r11 m0
label seed
xori r0, 0x9e3779b97f4a7c15
xori r1, 0xbf58476d1ce4e5b9
xori r2, 0x94d049bb133111eb
xori r3, 0x6a09e667f3bcc908
xori r4, 0xbb67ae8584caa73b
xori r5, 0x3c6ef372fe94f82b
xori r6, 0xa54ff53a5f1d36f1
xori r7, 0x510e527fade682d1
xori r8, 0x9b05688c2b3e6c1f
xori r9, 0x1f83d9abfb41bd6b
xori r10, 0x5be0cd19137e2179
xori r11, 0x428a2f98d728ae22
xori r12, 1
xori r13, 0
xori r14, 3
label network
macro layer
  cswap r0, r1, r12
  cswap r2, r3, r13
  cswap r4, r5, r14
  cswap r6, r7, r12
  cswap r8, r9, r13
  cswap r10, r11, r14
  add r0, r2
  xor r3, r1
  xrotl r4, r5, 7
  tand r6, r7, r8
  swap r9, r10
  xshr r11, r2, 4
endmacro
repeat 42
  layer
endrepeat
label finish
storex r0, m0
xrotl r1, r11, 15
