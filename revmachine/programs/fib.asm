# fib — iterative Fibonacci on the reversible machine, no temp registers.
# State step (a, b) -> (b, a + b) is a bijection (determinant -1):
#   add r0, r1 ; swap r0, r1
# After N steps, (r0, r1) = (F_N, F_{N+1}). N = 60 fits signed i64.
# Boots from the all-zero machine: r1 ^= 1 seeds the pair.
name fib
out r0 r1 m0 m1
xori r1, 1
repeat 60
  add r0, r1
  swap r0, r1
endrepeat
storex r0, m0
storex r1, m1
