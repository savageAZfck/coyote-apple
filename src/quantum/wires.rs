//! Flat reversible wire circuits for full-width prime-field ECC arithmetic.
//!
//! Every circuit uses only `X`, `CX`, `CCX` and `Swap` primitive gates from
//! `executor.rs`. Inputs and outputs occupy a fixed state-wire prefix. All
//! remaining wires are clean ancillas and return to zero because each circuit
//! computes its result into workspace bits, copies those bits into the output
//! wires with CNOT, and then applies the inverse of the whole computation.
//!
//! Layouts (LSB first):
//! * modular add/sub: `a[0..n]`, `b[n..2n]`, `out[2n..3n]`, optional `ctrl[3n]`
//! * modular multiply: `a[0..n]`, `b[n..2n]`, `out[2n..3n]`
//! * modular inverse: `a[0..n]`, `out[n..2n]`
//! * affine point add: `x1[0..n]`, `y1[n..2n]`, `x2[2n..3n]`, `y2[3n..4n]`,
//!   `inf1[4n]`, `inf2[4n+1]`, `x3[4n+2..5n+2]`, `y3[5n+2..6n+2]`,
//!   `inf3[6n+2]`
//! * scalar multiply: `k[0..n]`, `x[n..2n]`, `y[2n..3n]`,
//!   `out_x[3n..4n]`, `out_y[4n..5n]`, `out_inf[5n]`

use super::bigint::BigNat;
use super::executor::{PrimitiveGate, WireCircuit};

type Bit = usize;
type Bits = Vec<Bit>;

struct Ctx {
    n_wires: usize,
    gates: Vec<PrimitiveGate>,
    /// Modulus bits of the field this circuit works over (set by `p_bits_checked`).
    mod_bits: Vec<bool>,
    /// `R^2 mod p` constant wires for Montgomery multiplication.
    r2_bits: Bits,
}

impl Ctx {
    fn new(state_wires: usize) -> Self {
        Ctx {
            n_wires: state_wires,
            gates: Vec::new(),
            mod_bits: Vec::new(),
            r2_bits: Vec::new(),
        }
    }

    fn fresh(&mut self) -> Bit {
        let w = self.n_wires;
        self.n_wires += 1;
        w
    }

    fn cx(&mut self, c: Bit, t: Bit) {
        self.gates.push(PrimitiveGate::Cx(c, t));
    }

    fn ccx(&mut self, a: Bit, b: Bit, t: Bit) {
        self.gates.push(PrimitiveGate::Ccx(a, b, t));
    }

    fn x(&mut self, t: Bit) {
        self.gates.push(PrimitiveGate::X(t));
    }

    fn const_bit(&mut self, v: bool) -> Bit {
        let w = self.fresh();
        if v {
            self.x(w);
        }
        w
    }

    fn zeros(&mut self, n: usize) -> Bits {
        (0..n).map(|_| self.fresh()).collect()
    }

    fn not(&mut self, a: Bit) -> Bit {
        let out = self.const_bit(true);
        self.cx(a, out);
        out
    }

    fn xor2(&mut self, a: Bit, b: Bit) -> Bit {
        let out = self.fresh();
        self.cx(a, out);
        self.cx(b, out);
        out
    }

    fn and2(&mut self, a: Bit, b: Bit) -> Bit {
        let out = self.fresh();
        self.ccx(a, b, out);
        out
    }

    fn or2(&mut self, a: Bit, b: Bit) -> Bit {
        let out = self.fresh();
        self.cx(a, out);
        self.cx(b, out);
        self.ccx(a, b, out);
        out
    }

    /// `sel ? when1 : when0`, with `out` freshly allocated.
    fn mux(&mut self, sel: Bit, when0: Bit, when1: Bit) -> Bit {
        let diff = self.xor2(when0, when1);
        let out = self.fresh();
        self.cx(when0, out);
        self.ccx(sel, diff, out);
        out
    }

    fn mux_vec(&mut self, sel: Bit, when0: &[Bit], when1: &[Bit]) -> Bits {
        when0
            .iter()
            .zip(when1.iter())
            .map(|(&a, &b)| self.mux(sel, a, b))
            .collect()
    }

    fn or_reduce(&mut self, bits: &[Bit]) -> Bit {
        assert!(!bits.is_empty());
        let mut acc = bits[0];
        for &b in &bits[1..] {
            acc = self.or2(acc, b);
        }
        acc
    }

    fn is_zero(&mut self, bits: &[Bit]) -> Bit {
        let any = self.or_reduce(bits);
        self.not(any)
    }

    fn is_one(&mut self, bits: &[Bit]) -> Bit {
        assert!(!bits.is_empty());
        let mut acc = bits[0];
        for &b in &bits[1..] {
            let nb = self.not(b);
            acc = self.and2(acc, nb);
        }
        acc
    }

    fn eq_bits(&mut self, a: &[Bit], b: &[Bit]) -> Bit {
        let ne: Vec<Bit> = a
            .iter()
            .zip(b.iter())
            .map(|(&x, &y)| self.xor2(x, y))
            .collect();
        let any = self.or_reduce(&ne);
        self.not(any)
    }

    /// a > b for n-bit unsigned integers.
    fn gt_bits(&mut self, a: &[Bit], b: &[Bit]) -> Bit {
        let mut gt = self.const_bit(false);
        let mut eq = self.const_bit(true);
        for i in (0..a.len()).rev() {
            let nb = self.not(b[i]);
            let a_gt = self.and2(a[i], nb);
            let term = self.and2(eq, a_gt);
            gt = self.or2(gt, term);
            let diff = self.xor2(a[i], b[i]);
            let same = self.not(diff);
            eq = self.and2(eq, same);
        }
        gt
    }

    /// n-bit ripple-carry sum, returning n result bits and one carry bit.
    fn add_bits(&mut self, a: &[Bit], b: &[Bit]) -> (Bits, Bit) {
        let n = a.len();
        assert_eq!(b.len(), n);
        let mut out = Vec::with_capacity(n);
        let mut carry: Option<Bit> = None;
        for i in 0..n {
            let s = self.fresh();
            self.cx(a[i], s);
            self.cx(b[i], s);
            if let Some(c) = carry {
                self.cx(c, s);
            }
            let ab = self.and2(a[i], b[i]);
            let next = match carry {
                None => ab,
                Some(c) => {
                    let x = self.xor2(a[i], b[i]);
                    let u = self.and2(x, c);
                    self.xor2(ab, u)
                }
            };
            out.push(s);
            carry = Some(next);
        }
        (out, carry.unwrap())
    }

    /// n-bit subtraction a - b, returning n difference bits and final borrow.
    fn sub_bits(&mut self, a: &[Bit], b: &[Bit]) -> (Bits, Bit) {
        let n = a.len();
        assert_eq!(b.len(), n);
        let mut out = Vec::with_capacity(n);
        let mut borrow = self.const_bit(false);
        for i in 0..n {
            let d = self.fresh();
            self.cx(a[i], d);
            self.cx(b[i], d);
            self.cx(borrow, d);
            let na = self.not(a[i]);
            let t1 = self.and2(na, b[i]);
            let x = self.xor2(a[i], b[i]);
            let nx = self.not(x);
            let t2 = self.and2(nx, borrow);
            let bout = self.or2(t1, t2);
            out.push(d);
            borrow = bout;
        }
        (out, borrow)
    }

    fn shift_right(&mut self, a: &[Bit]) -> Bits {
        let mut out = a[1..].to_vec();
        out.push(self.const_bit(false));
        out
    }

    /// (a + b) mod p, with 0 <= a,b < p and p < 2^n.
    fn mod_add_bits(&mut self, a: &[Bit], b: &[Bit], p: &[Bit]) -> Bits {
        let n = a.len();
        let (sum, carry) = self.add_bits(a, b);
        let mut p_ext = p.to_vec();
        p_ext.push(self.const_bit(false));
        let mut sum_ext = sum.clone();
        sum_ext.push(carry);
        let (diff, borrow) = self.sub_bits(&sum_ext, &p_ext);
        // If borrow=1 then sum < p, keep sum; else keep diff = sum-p.
        (0..n)
            .map(|i| self.mux(borrow, diff[i], sum[i]))
            .collect()
    }

    /// (a - b) mod p, with 0 <= a,b < p.
    fn mod_sub_bits(&mut self, a: &[Bit], b: &[Bit], p: &[Bit]) -> Bits {
        let n = a.len();
        let (diff, borrow) = self.sub_bits(a, b);
        let (added, _) = self.add_bits(&diff, p);
        // borrow=1 means a<b, add p modulo 2^n; else keep diff.
        (0..n)
            .map(|i| self.mux(borrow, diff[i], added[i]))
            .collect()
    }

    /// x/2 mod p for odd p: x even -> x>>1, x odd -> (x+p)>>1.
    fn half_mod_bits(&mut self, x: &[Bit], p: &[Bit]) -> Bits {
        let n = x.len();
        let (sum, carry) = self.add_bits(x, p);
        let mut odd_choice = sum[1..].to_vec();
        odd_choice.push(carry);
        let even_choice = self.shift_right(x);
        (0..n)
            .map(|i| self.mux(x[0], even_choice[i], odd_choice[i]))
            .collect()
    }

    /// One Montgomery product `a * b * R^-1 mod p`, R = 2^n, 0 <= a,b < p.
    /// Bit-serial CIOS schedule with a fixed n-step loop and an odd modulus.
    fn mont_mul_bits(&mut self, a: &[Bit], b: &[Bit], p: &[Bit]) -> Bits {
        let n = a.len();
        assert_eq!(b.len(), n);
        assert_eq!(p.len(), n);
        assert!(!self.mod_bits.is_empty() && self.mod_bits.len() == n);
        let m = n + 2;
        let zero = self.const_bit(false);
        let p_ext: Vec<Bit> = (0..m)
            .map(|i| if i < n { p[i] } else { zero })
            .collect();
        let mod_bits = self.mod_bits.clone();
        let mut t = self.zeros(m);
        for i in 0..n {
            // t += a_i * b
            let sel = a[i];
            let addend: Vec<Bit> = (0..m)
                .map(|j| if j < n { self.and2(sel, b[j]) } else { zero })
                .collect();
            let (sum, _carry) = self.add_bits(&t, &addend);
            // If sum is odd, add the odd modulus p to make it even.
            let selp = sum[0];
            let padd: Vec<Bit> = (0..m)
                .map(|j| {
                    if j < n && mod_bits[j] {
                        selp
                    } else {
                        zero
                    }
                })
                .collect();
            let (sum2, _carry2) = self.add_bits(&sum, &padd);
            // Exact divide by two: bit 0 is zero by construction.
            let mut next: Vec<Bit> = sum2[1..m].to_vec();
            next.push(zero);
            t = next;
        }
        // Final conditional subtraction when t >= p.
        let (diff, borrow) = self.sub_bits(&t, &p_ext);
        (0..n)
            .map(|j| self.mux(borrow, diff[j], t[j]))
            .collect()
    }

    /// (a * b) mod p via Montgomery multiplication.
    /// Two Montgomery products convert back from the R domain:
    /// MontMul(MontMul(a, b), R^2 mod p) = a * b mod p.
    fn mod_mul_bits(&mut self, a: &[Bit], b: &[Bit], p: &[Bit]) -> Bits {
        let n = a.len();
        assert_eq!(b.len(), n);
        assert!(!self.r2_bits.is_empty() && self.r2_bits.len() == n);
        let r2 = self.r2_bits.clone();
        let t = self.mont_mul_bits(a, b, p);
        self.mont_mul_bits(&t, &r2, p)
    }

    /// Binary extended-Euclidean inverse with a fixed 2n+2 iteration schedule.
    /// Returns 0 for input 0. Valid for prime odd p.
    fn mod_inv_bits(&mut self, a: &[Bit], p: &[Bit]) -> Bits {
        let n = a.len();
        let mut u = a.to_vec();
        let mut v = p.to_vec();
        let mut x1 = self.zeros(n);
        let one = self.const_bit(true);
        self.cx(one, x1[0]);
        let mut x2 = self.zeros(n);
        let rounds = 2 * n + 2;
        for _ in 0..rounds {
            let u_one = self.is_one(&u);
            let v_one = self.is_one(&v);
            let u_zero = self.is_zero(&u);
            let uv_done = self.or2(u_one, v_one);
            let done = self.or2(uv_done, u_zero);
            let active = self.not(done);
            let u_even = self.not(u[0]);
            let v_even = self.not(v[0]);
            let u_gt_v = self.gt_bits(&u, &v);

            let c1 = self.and2(active, u_even);
            let u_odd = u[0];
            let active_odd = self.and2(active, u_odd);
            let c2 = self.and2(active_odd, v_even);
            let u_and_v_odd = self.and2(u_odd, v[0]);
            let both_odd = self.and2(active, u_and_v_odd);
            let c3 = self.and2(both_odd, u_gt_v);
            let not_gt = self.not(u_gt_v);
            let c4 = self.and2(both_odd, not_gt);

            // Branch 1: u even.
            let u1 = self.shift_right(&u);
            let x1_1 = self.half_mod_bits(&x1, p);
            // Branch 2: v even.
            let v1 = self.shift_right(&v);
            let x2_1 = self.half_mod_bits(&x2, p);
            // Branch 3: u > v.
            let (uv_diff, _) = self.sub_bits(&u, &v);
            let u1_3 = self.shift_right(&uv_diff);
            let x1_sub = self.mod_sub_bits(&x1, &x2, p);
            let x1_3 = self.half_mod_bits(&x1_sub, p);
            // Branch 4: v >= u.
            let (vu_diff, _) = self.sub_bits(&v, &u);
            let v1_4 = self.shift_right(&vu_diff);
            let x2_sub = self.mod_sub_bits(&x2, &x1, p);
            let x2_4 = self.half_mod_bits(&x2_sub, p);

            let old_u = u.clone();
            let old_v = v.clone();
            let old_x1 = x1.clone();
            let old_x2 = x2.clone();

            let mut nu = old_u.clone();
            let mut nv = old_v.clone();
            let mut nx1 = old_x1.clone();
            let mut nx2 = old_x2.clone();
            nu = self.mux_vec(c1, &nu, &u1);
            nx1 = self.mux_vec(c1, &nx1, &x1_1);
            nv = self.mux_vec(c2, &nv, &v1);
            nx2 = self.mux_vec(c2, &nx2, &x2_1);
            nu = self.mux_vec(c3, &nu, &u1_3);
            nx1 = self.mux_vec(c3, &nx1, &x1_3);
            nv = self.mux_vec(c4, &nv, &v1_4);
            nx2 = self.mux_vec(c4, &nx2, &x2_4);
            u = nu;
            v = nv;
            x1 = nx1;
            x2 = nx2;
        }
        let u_one = self.is_one(&u);
        self.mux_vec(u_one, &x2, &x1)
    }
}

fn p_bits_checked(ctx: &mut Ctx, bits: u16, p: &BigNat) -> Result<Bits, String> {
    if bits == 0 {
        return Err("wire arithmetic needs at least one bit".into());
    }
    let n = bits as usize;
    if p.bits() > n {
        return Err(format!("modulus has {} bits but width is {n}", p.bits()));
    }
    if !p.is_odd() || p.is_zero() {
        return Err("modulus must be odd and non-zero".into());
    }
    ctx.mod_bits = (0..n).map(|i| p.bit(i)).collect();
    let r2_nat = BigNat::from_u64(1).shl_bits(2 * n).rem(p);
    ctx.r2_bits = (0..n).map(|i| ctx.const_bit(r2_nat.bit(i))).collect();
    Ok((0..n).map(|i| ctx.const_bit(p.bit(i))).collect())
}

fn finish(
    ctx: Ctx,
    state_wires: usize,
    result: &[Bit],
    output_offset: usize,
) -> WireCircuit {
    let out_start = state_wires;
    let mut gates = ctx.gates;
    let forward_len = gates.len();
    for (k, &r) in result.iter().enumerate() {
        gates.push(PrimitiveGate::Cx(r, output_offset + k));
    }
    for i in (0..forward_len).rev() {
        let g = gates[i];
        gates.push(g);
    }
    WireCircuit {
        n_wires: ctx.n_wires.max(out_start),
        state_wires,
        gates,
    }
}

pub fn mod_add_state_wires(bits: u16, controlled: bool) -> usize {
    bits as usize * 3 + usize::from(controlled)
}

pub fn mod_mul_state_wires(bits: u16) -> usize {
    bits as usize * 3
}

pub fn mod_inv_state_wires(bits: u16) -> usize {
    bits as usize * 2
}

pub fn point_add_state_wires(bits: u16) -> usize {
    bits as usize * 6 + 3
}

pub fn scalar_mul_state_wires(bits: u16) -> usize {
    bits as usize * 5 + 1
}

/// Wire layout for the hierarchical, lazy scalar-multiply executor.
/// The point-add circuit is reused one call at a time; accumulator and
/// per-step double/add result banks are compact O(n^2) bit registers and
/// the point-add ancilla workspace is reused across all steps.
pub fn scalar_mul_lazy_total_wires(
    bits: u16,
    point_add: &WireCircuit,
) -> Result<(usize, usize), String> {
    let n = bits as usize;
    if n == 0 {
        return Err("scalar_mul needs at least one bit".into());
    }
    let expected_state = point_add_state_wires(bits);
    if point_add.state_wires != expected_state {
        return Err(format!(
            "point-add circuit has state width {}, expected {}",
            point_add.state_wires, expected_state
        ));
    }
    if point_add.n_wires < expected_state {
        return Err("point-add circuit wire count is below its state width".into());
    }
    let state = scalar_mul_state_wires(bits);
    let acc_banks = (n + 1) * (2 * n + 1);
    let de_banks = n * (4 * n + 2);
    let temp = 1usize;
    let scratch_base = state
        .checked_add(acc_banks)
        .and_then(|v| v.checked_add(de_banks))
        .and_then(|v| v.checked_add(temp))
        .ok_or_else(|| "scalar_mul wire layout overflow".to_string())?;
    let pa_ancillas = point_add.n_wires - expected_state;
    let total = scratch_base
        .checked_add(pa_ancillas)
        .ok_or_else(|| "scalar_mul wire layout overflow".to_string())?;
    Ok((total, state))
}

/// `out = ctrl ? (sub ? a-b : a+b) : b`, all modulo p.
pub fn mod_add_wires(
    bits: u16,
    p: &BigNat,
    sub: bool,
    controlled: bool,
) -> Result<WireCircuit, String> {
    let n = bits as usize;
    let state = mod_add_state_wires(bits, controlled);
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let a: Bits = (0..n).collect();
    let b: Bits = (n..2 * n).collect();
    let res = if sub {
        ctx.mod_sub_bits(&a, &b, &p_vec)
    } else {
        ctx.mod_add_bits(&a, &b, &p_vec)
    };
    let result = if controlled {
        let ctrl = 3 * n;
        ctx.mux_vec(ctrl, &b, &res)
    } else {
        res
    };
    Ok(finish(ctx, state, &result, 2 * n))
}

/// `out = (2*a) mod p`, layout `a[0..n]`, `out[n..2n]`.
pub fn mod_double_wires(bits: u16, p: &BigNat) -> Result<WireCircuit, String> {
    let n = bits as usize;
    let state = 2 * n;
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let a: Bits = (0..n).collect();
    let res = ctx.mod_add_bits(&a, &a, &p_vec);
    Ok(finish(ctx, state, &res, n))
}

/// `out = (a * b) mod p`.
pub fn mod_mul_wires(bits: u16, p: &BigNat) -> Result<WireCircuit, String> {
    let n = bits as usize;
    let state = mod_mul_state_wires(bits);
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let a: Bits = (0..n).collect();
    let b: Bits = (n..2 * n).collect();
    let res = ctx.mod_mul_bits(&a, &b, &p_vec);
    Ok(finish(ctx, state, &res, 2 * n))
}

/// `out = a^{-1} mod p`, with `0^{-1}` represented as 0.
pub fn mod_inv_wires(bits: u16, p: &BigNat) -> Result<WireCircuit, String> {
    let n = bits as usize;
    let state = mod_inv_state_wires(bits);
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let a: Bits = (0..n).collect();
    let res = ctx.mod_inv_bits(&a, &p_vec);
    Ok(finish(ctx, state, &res, n))
}

fn const_from_nat(ctx: &mut Ctx, x: &BigNat, n: usize) -> Bits {
    (0..n).map(|i| ctx.const_bit(x.bit(i))).collect()
}

/// Coherent affine Weierstrass addition for `y^2 = x^3 + a*x + b mod p`.
/// Handles infinity, inverse points, doubling and general addition.
pub fn point_add_wires(bits: u16, p: &BigNat, curve_a: &BigNat) -> Result<WireCircuit, String> {
    let n = bits as usize;
    let state = point_add_state_wires(bits);
    let output_offset = 4 * n + 2;
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let curve_a_vec = const_from_nat(&mut ctx, curve_a, n);
    let x1: Bits = (0..n).collect();
    let y1: Bits = (n..2 * n).collect();
    let x2: Bits = (2 * n..3 * n).collect();
    let y2: Bits = (3 * n..4 * n).collect();
    let inf1 = 4 * n;
    let inf2 = 4 * n + 1;

    let x_eq = ctx.eq_bits(&x1, &x2);
    let y_sum = ctx.mod_add_bits(&y1, &y2, &p_vec);
    let y_sum_zero = ctx.is_zero(&y_sum);

    // General addition: lambda = (y2-y1)/(x2-x1).
    let num_add = ctx.mod_sub_bits(&y2, &y1, &p_vec);
    let den_add = ctx.mod_sub_bits(&x2, &x1, &p_vec);
    let inv_add = ctx.mod_inv_bits(&den_add, &p_vec);
    let lam_add = ctx.mod_mul_bits(&num_add, &inv_add, &p_vec);
    let lam2_add = ctx.mod_mul_bits(&lam_add, &lam_add, &p_vec);
    let x1_plus_x2 = ctx.mod_add_bits(&x1, &x2, &p_vec);
    let x3_add = ctx.mod_sub_bits(&lam2_add, &x1_plus_x2, &p_vec);
    let x1_minus_x3_add = ctx.mod_sub_bits(&x1, &x3_add, &p_vec);
    let lam_x_add = ctx.mod_mul_bits(&lam_add, &x1_minus_x3_add, &p_vec);
    let y3_add = ctx.mod_sub_bits(&lam_x_add, &y1, &p_vec);

    // Doubling: lambda = (3*x1^2 + a)/(2*y1).
    let x1_sq = ctx.mod_mul_bits(&x1, &x1, &p_vec);
    let x1_sq_twice = ctx.mod_add_bits(&x1_sq, &x1_sq, &p_vec);
    let three_x1_sq = ctx.mod_add_bits(&x1_sq_twice, &x1_sq, &p_vec);
    let num_dbl = ctx.mod_add_bits(&three_x1_sq, &curve_a_vec, &p_vec);
    let den_dbl = ctx.mod_add_bits(&y1, &y1, &p_vec);
    let inv_dbl = ctx.mod_inv_bits(&den_dbl, &p_vec);
    let lam_dbl = ctx.mod_mul_bits(&num_dbl, &inv_dbl, &p_vec);
    let lam2_dbl = ctx.mod_mul_bits(&lam_dbl, &lam_dbl, &p_vec);
    let x1_plus_x1 = ctx.mod_add_bits(&x1, &x1, &p_vec);
    let x3_dbl = ctx.mod_sub_bits(&lam2_dbl, &x1_plus_x1, &p_vec);
    let x1_minus_x3_dbl = ctx.mod_sub_bits(&x1, &x3_dbl, &p_vec);
    let lam_x_dbl = ctx.mod_mul_bits(&lam_dbl, &x1_minus_x3_dbl, &p_vec);
    let y3_dbl = ctx.mod_sub_bits(&lam_x_dbl, &y1, &p_vec);

    let nif1 = ctx.not(inf1);
    let nif2 = ctx.not(inf2);
    let both_inf = ctx.and2(inf1, inf2);
    let only1 = ctx.and2(inf1, nif2);
    let only2 = ctx.and2(nif1, inf2);
    let both_finite = ctx.and2(nif1, nif2);
    let inverse_case = ctx.and2(x_eq, y_sum_zero);
    let ny_sum_zero = ctx.not(y_sum_zero);
    let dbl_case = ctx.and2(x_eq, ny_sum_zero);
    let add_case = ctx.not(x_eq);
    let inv_finite = ctx.and2(both_finite, inverse_case);
    let dbl_finite = ctx.and2(both_finite, dbl_case);
    let add_finite = ctx.and2(both_finite, add_case);
    let zero_vec = ctx.zeros(n);

    let mut x3 = ctx.mux_vec(only1, &x3_add, &x2);
    let mut y3 = ctx.mux_vec(only1, &y3_add, &y2);
    x3 = ctx.mux_vec(only2, &x3, &x1);
    y3 = ctx.mux_vec(only2, &y3, &y1);
    x3 = ctx.mux_vec(dbl_finite, &x3, &x3_dbl);
    y3 = ctx.mux_vec(dbl_finite, &y3, &y3_dbl);
    x3 = ctx.mux_vec(add_finite, &x3, &x3_add);
    y3 = ctx.mux_vec(add_finite, &y3, &y3_add);
    x3 = ctx.mux_vec(both_inf, &x3, &zero_vec);
    y3 = ctx.mux_vec(both_inf, &y3, &zero_vec);
    x3 = ctx.mux_vec(inv_finite, &x3, &zero_vec);
    y3 = ctx.mux_vec(inv_finite, &y3, &zero_vec);

    let only_inf = ctx.or2(both_inf, inv_finite);
    let mut result = Vec::with_capacity(2 * n + 1);
    result.extend(x3);
    result.extend(y3);
    result.push(only_inf);
    Ok(finish(ctx, state, &result, output_offset))
}

/// Constant-scalar multiplication `out = k * (x, y)` for a fixed scalar.
/// Input layout matches `scalar_mul_state_wires`; the scalar input wires are
/// ignored because the scalar is fixed at build time.
pub fn scalar_mul_const_wires(
    bits: u16,
    p: &BigNat,
    curve_a: &BigNat,
    k: &BigNat,
) -> Result<WireCircuit, String> {
    let n = bits as usize;
    let state = scalar_mul_state_wires(bits);
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let curve_a_rem = curve_a.rem(p);
    let curve_a_vec = const_from_nat(&mut ctx, &curve_a_rem, n);
    let px: Bits = (n..2 * n).collect();
    let py: Bits = (2 * n..3 * n).collect();
    let inf0 = ctx.const_bit(false);
    let (mut ax, mut ay, mut ainf) = if k.is_zero() {
        (
            ctx.zeros(n),
            ctx.zeros(n),
            ctx.const_bit(true),
        )
    } else {
        let high = k.bits() - 1;
        let mut ax = px.clone();
        let mut ay = py.clone();
        let mut ainf = inf0;
        for i in (0..high).rev() {
            let dbl = point_add_bits(
                &mut ctx,
                &ax,
                &ay,
                ainf,
                &ax,
                &ay,
                ainf,
                &p_vec,
                &curve_a_vec,
            );
            if k.bit(i) {
                let add = point_add_bits(
                    &mut ctx,
                    &dbl.0,
                    &dbl.1,
                    dbl.2,
                    &px,
                    &py,
                    inf0,
                    &p_vec,
                    &curve_a_vec,
                );
                ax = add.0;
                ay = add.1;
                ainf = add.2;
            } else {
                ax = dbl.0;
                ay = dbl.1;
                ainf = dbl.2;
            }
        }
        (ax, ay, ainf)
    };
    let mut result = Vec::with_capacity(2 * n + 1);
    result.extend(ax.drain(..));
    result.extend(ay.drain(..));
    result.push(ainf);
    Ok(finish(ctx, state, &result, 3 * n))
}

/// Scalar multiplication `out = k * (x, y)` for a point on the curve.
/// The input point is treated as finite; `k = 0` gives the point at infinity.
pub fn scalar_mul_wires(
    bits: u16,
    p: &BigNat,
    curve_a: &BigNat,
) -> Result<WireCircuit, String> {
    scalar_mul_wires_scalar_bits(bits, p, curve_a, bits)
}

/// Scalar multiplication `out = k * (x, y)` where the scalar is read from the
/// low `scalar_bits` wires of the full-width scalar input register. This is
/// the same double-and-add circuit as [`scalar_mul_wires`], with the top
/// iteration lowered to a direct conditional load of the input point (the
/// first double of infinity is an identity) and with a caller-selected scalar
/// precision so lower-width arbitrary scalar inputs can be executed exactly.
pub fn scalar_mul_wires_scalar_bits(
    bits: u16,
    p: &BigNat,
    curve_a: &BigNat,
    scalar_bits: u16,
) -> Result<WireCircuit, String> {
    let n = bits as usize;
    if scalar_bits == 0 || scalar_bits > bits {
        return Err(format!(
            "scalar_bits {scalar_bits} must be in 1..={bits}"
        ));
    }
    let sb = scalar_bits as usize;
    let state = scalar_mul_state_wires(bits);
    let output_offset = 3 * n;
    let mut ctx = Ctx::new(state);
    let p_vec = p_bits_checked(&mut ctx, bits, p)?;
    let curve_a_vec = const_from_nat(&mut ctx, curve_a, n);
    let k: Bits = (0..sb).collect();
    let px: Bits = (n..2 * n).collect();
    let py: Bits = (2 * n..3 * n).collect();

    // First (most significant) scalar bit: k*(x,y) is either infinity or the
    // input point; avoid materializing a full point-add for this identity
    // step.
    let top = k[sb - 1];
    let zero_x = ctx.zeros(n);
    let zero_y = ctx.zeros(n);
    let mut ax = ctx.mux_vec(top, &zero_x, &px);
    let mut ay = ctx.mux_vec(top, &zero_y, &py);
    let mut ainf = ctx.not(top);
    for i in (0..sb - 1).rev() {
        let dbl = point_add_bits(
            &mut ctx,
            &ax,
            &ay,
            ainf,
            &ax,
            &ay,
            ainf,
            &p_vec,
            &curve_a_vec,
        );
        let pinf = ctx.const_bit(false);
        let add = point_add_bits(
            &mut ctx,
            &dbl.0,
            &dbl.1,
            dbl.2,
            &px,
            &py,
            pinf,
            &p_vec,
            &curve_a_vec,
        );
        ax = ctx.mux_vec(k[i], &dbl.0, &add.0);
        ay = ctx.mux_vec(k[i], &dbl.1, &add.1);
        ainf = ctx.mux(k[i], dbl.2, add.2);
    }
    let mut result = Vec::with_capacity(2 * n + 1);
    result.extend(ax);
    result.extend(ay);
    result.push(ainf);
    Ok(finish(ctx, state, &result, output_offset))
}

#[allow(clippy::too_many_arguments)]
fn point_add_bits(
    ctx: &mut Ctx,
    x1: &[Bit],
    y1: &[Bit],
    inf1: Bit,
    x2: &[Bit],
    y2: &[Bit],
    inf2: Bit,
    p: &[Bit],
    curve_a: &[Bit],
) -> (Bits, Bits, Bit) {
    let y_sum = ctx.mod_add_bits(y1, y2, p);
    let y_sum_zero = ctx.is_zero(&y_sum);
    let x_eq = ctx.eq_bits(x1, x2);

    // General addition.
    let num_add = ctx.mod_sub_bits(y2, y1, p);
    let den_add = ctx.mod_sub_bits(x2, x1, p);
    let inv_add = ctx.mod_inv_bits(&den_add, p);
    let lam_add = ctx.mod_mul_bits(&num_add, &inv_add, p);
    let lam2_add = ctx.mod_mul_bits(&lam_add, &lam_add, p);
    let x1_plus_x2 = ctx.mod_add_bits(x1, x2, p);
    let x3_add = ctx.mod_sub_bits(&lam2_add, &x1_plus_x2, p);
    let x1_minus_x3_add = ctx.mod_sub_bits(x1, &x3_add, p);
    let lam_x_add = ctx.mod_mul_bits(&lam_add, &x1_minus_x3_add, p);
    let y3_add = ctx.mod_sub_bits(&lam_x_add, y1, p);

    // Doubling.
    let n = x1.len();
    let x1_sq = ctx.mod_mul_bits(x1, x1, p);
    let x1_sq_twice = ctx.mod_add_bits(&x1_sq, &x1_sq, p);
    let three_x1_sq = ctx.mod_add_bits(&x1_sq_twice, &x1_sq, p);
    let num_dbl = ctx.mod_add_bits(&three_x1_sq, curve_a, p);
    let den_dbl = ctx.mod_add_bits(y1, y1, p);
    let inv_dbl = ctx.mod_inv_bits(&den_dbl, p);
    let lam_dbl = ctx.mod_mul_bits(&num_dbl, &inv_dbl, p);
    let lam2_dbl = ctx.mod_mul_bits(&lam_dbl, &lam_dbl, p);
    let x1_plus_x1 = ctx.mod_add_bits(x1, x1, p);
    let x3_dbl = ctx.mod_sub_bits(&lam2_dbl, &x1_plus_x1, p);
    let x1_minus_x3_dbl = ctx.mod_sub_bits(x1, &x3_dbl, p);
    let lam_x_dbl = ctx.mod_mul_bits(&lam_dbl, &x1_minus_x3_dbl, p);
    let y3_dbl = ctx.mod_sub_bits(&lam_x_dbl, y1, p);

    let nif1 = ctx.not(inf1);
    let nif2 = ctx.not(inf2);
    let both_inf = ctx.and2(inf1, inf2);
    let only1 = ctx.and2(inf1, nif2);
    let only2 = ctx.and2(nif1, inf2);
    let both_finite = ctx.and2(nif1, nif2);
    let inverse_case = ctx.and2(x_eq, y_sum_zero);
    let ny_sum_zero = ctx.not(y_sum_zero);
    let dbl_case = ctx.and2(x_eq, ny_sum_zero);
    let add_case = ctx.not(x_eq);
    let inv_finite = ctx.and2(both_finite, inverse_case);
    let dbl_finite = ctx.and2(both_finite, dbl_case);
    let add_finite = ctx.and2(both_finite, add_case);
    let zero_vec = ctx.zeros(n);

    let mut ox = ctx.mux_vec(only1, &x3_add, x2);
    let mut oy = ctx.mux_vec(only1, &y3_add, y2);
    ox = ctx.mux_vec(only2, &ox, x1);
    oy = ctx.mux_vec(only2, &oy, y1);
    ox = ctx.mux_vec(dbl_finite, &ox, &x3_dbl);
    oy = ctx.mux_vec(dbl_finite, &oy, &y3_dbl);
    ox = ctx.mux_vec(add_finite, &ox, &x3_add);
    oy = ctx.mux_vec(add_finite, &oy, &y3_add);
    ox = ctx.mux_vec(both_inf, &ox, &zero_vec);
    oy = ctx.mux_vec(both_inf, &oy, &zero_vec);
    ox = ctx.mux_vec(inv_finite, &ox, &zero_vec);
    oy = ctx.mux_vec(inv_finite, &oy, &zero_vec);
    let out_inf = ctx.or2(both_inf, inv_finite);
    (ox, oy, out_inf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantum::curves::{Curve, CurveId, Point};
    use crate::quantum::executor::{
        check_wire_reversibility, check_zero_ancilla_exit, execute_wire_basis,
        PackedBits, WireCircuit,
    };

    fn pack_inputs(bits: &[(usize, &BigNat)]) -> PackedBits {
        let n = bits.iter().map(|(w, v)| (*w, v)).collect::<Vec<_>>();
        let maxw = n
            .iter()
            .map(|(w, v)| *w + v.bits())
            .max()
            .unwrap_or(0);
        let _ = maxw;
        PackedBits::new(0)
    }

    fn set_nat(state: &mut PackedBits, offset: usize, bits: usize, value: &BigNat) {
        for i in 0..bits {
            if value.bit(i) {
                state.set(offset + i, true).unwrap();
            }
        }
    }

    fn get_nat(state: &PackedBits, offset: usize, bits: usize) -> BigNat {
        let mut v = BigNat::zero();
        for i in 0..bits {
            if state.get(offset + i).unwrap() {
                v.set_bit(i);
            }
        }
        v
    }

    fn run_and_check(
        circuit: &WireCircuit,
        initial: &PackedBits,
    ) -> PackedBits {
        let exec = execute_wire_basis(circuit, initial).unwrap();
        check_zero_ancilla_exit(&exec.state, circuit.state_wires).unwrap();
        let rev = check_wire_reversibility(circuit, initial).unwrap();
        assert!(rev.restored_exact);
        exec.state
    }

    #[test]
    fn mod_add_sub_mul_inv_small_prime() {
        let bits: u16 = 4;
        let p = BigNat::from_u64(13);
        let n = bits as usize;
        for a in 0..13u64 {
            for b in 0..13u64 {
                let av = BigNat::from_u64(a);
                let bv = BigNat::from_u64(b);

                let c = mod_add_wires(bits, &p, false, false).unwrap();
                let mut st = PackedBits::new(c.n_wires);
                set_nat(&mut st, 0, n, &av);
                set_nat(&mut st, n, n, &bv);
                let out = run_and_check(&c, &st);
                assert_eq!(
                    get_nat(&out, 2 * n, n),
                    av.add_mod(&bv, &p),
                    "mod_add {a}+{b}"
                );

                let csub = mod_add_wires(bits, &p, true, false).unwrap();
                let mut stsub = PackedBits::new(csub.n_wires);
                set_nat(&mut stsub, 0, n, &av);
                set_nat(&mut stsub, n, n, &bv);
                let out = run_and_check(&csub, &stsub);
                assert_eq!(
                    get_nat(&out, 2 * n, n),
                    av.sub_mod(&bv, &p),
                    "mod_sub {a}-{b}"
                );
            }
            let av = BigNat::from_u64(a);
            let b = BigNat::from_u64((a * 7 + 3) % 13);
            let c = mod_mul_wires(bits, &p).unwrap();
            let mut st = PackedBits::new(c.n_wires);
            set_nat(&mut st, 0, n, &av);
            set_nat(&mut st, n, n, &b);
            let out = run_and_check(&c, &st);
            assert_eq!(get_nat(&out, 2 * n, n), av.mul_mod(&b, &p), "mod_mul {a}");

            let ci = mod_inv_wires(bits, &p).unwrap();
            let mut si = PackedBits::new(ci.n_wires);
            set_nat(&mut si, 0, n, &av);
            let out = run_and_check(&ci, &si);
            let want = if a == 0 {
                BigNat::zero()
            } else {
                av.inv_mod(&p).unwrap()
            };
            assert_eq!(get_nat(&out, n, n), want, "mod_inv {a}");
        }
    }

    #[test]
    fn mod_mul_full_width_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF")
                .unwrap()
                .rem(&c.p);
            let circuit = mod_mul_wires(bits, &c.p).unwrap();
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &a);
            set_nat(&mut st, n, n, &b);
            let out = run_and_check(&circuit, &st);
            assert_eq!(
                get_nat(&out, 2 * n, n),
                a.mul_mod(&b, &c.p),
                "full-width mod_mul {}",
                id.as_str()
            );
        }
    }

    #[test]
    fn mod_inv_full_width_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let circuit = mod_inv_wires(bits, &c.p).unwrap();
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &a);
            let out = run_and_check(&circuit, &st);
            assert_eq!(
                get_nat(&out, n, n),
                a.inv_mod(&c.p).unwrap(),
                "full-width mod_inv {}",
                id.as_str()
            );
        }
    }

    #[test]
    fn point_add_full_width_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let g = Point::generator(&c);
            let p2 = g.add(&g, &c).unwrap();
            let want = g.add(&p2, &c).unwrap();
            let circuit = point_add_wires(bits, &c.p, &c.a).unwrap();
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &g.x);
            set_nat(&mut st, n, n, &g.y);
            set_nat(&mut st, 2 * n, n, &p2.x);
            set_nat(&mut st, 3 * n, n, &p2.y);
            let out = run_and_check(&circuit, &st);
            assert_eq!(out.get(6 * n + 2).unwrap(), want.inf);
            if !want.inf {
                assert_eq!(get_nat(&out, 4 * n + 2, n), want.x, "point add x {}", id.as_str());
                assert_eq!(get_nat(&out, 5 * n + 2, n), want.y, "point add y {}", id.as_str());
            }
        }
    }

    #[test]
    fn mod_add_full_width_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let a = BigNat::from_hex("123456789ABCDEF0123456789ABCDEF0FEDCBA9876543210")
                .unwrap()
                .rem(&c.p);
            let b = BigNat::from_hex("0FEDCBA98765432100123456789ABCDE123456789ABCDEF")
                .unwrap()
                .rem(&c.p);
            let circuit = mod_add_wires(bits, &c.p, false, false).unwrap();
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &a);
            set_nat(&mut st, n, n, &b);
            let out = run_and_check(&circuit, &st);
            assert_eq!(
                get_nat(&out, 2 * n, n),
                a.add_mod(&b, &c.p),
                "full-width mod_add {}",
                id.as_str()
            );
        }
    }

    #[test]
    fn point_add_matches_host_small() {
        let bits: u16 = 4;
        let n = bits as usize;
        let p = BigNat::from_u64(13);
        let curve_a = BigNat::from_u64(0);
        let cases = [(2u64, 5u64, 9u64, 7u64), (2, 5, 2, 5), (2, 5, 2, 8)];
        for (x1, y1, x2, y2) in cases {
            let p1 = Point::affine(BigNat::from_u64(x1), BigNat::from_u64(y1));
            let p2 = Point::affine(BigNat::from_u64(x2), BigNat::from_u64(y2));
            let c = Curve {
                id: CurveId::P192,
                p: p.clone(),
                a: curve_a.clone(),
                b: BigNat::zero(),
                gx: BigNat::zero(),
                gy: BigNat::zero(),
                n: BigNat::zero(),
            };
            let want = p1.add(&p2, &c).unwrap();
            let circuit = point_add_wires(bits, &p, &curve_a).unwrap();
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &p1.x);
            set_nat(&mut st, n, n, &p1.y);
            set_nat(&mut st, 2 * n, n, &p2.x);
            set_nat(&mut st, 3 * n, n, &p2.y);
            let out = run_and_check(&circuit, &st);
            let ox = get_nat(&out, 4 * n + 2, n);
            let oy = get_nat(&out, 5 * n + 2, n);
            let oinf = out.get(6 * n + 2).unwrap();
            assert_eq!(oinf, want.inf, "inf {x1},{y1}+{x2},{y2}");
            if !want.inf {
                assert_eq!(ox, want.x, "x {x1},{y1}+{x2},{y2}");
                assert_eq!(oy, want.y, "y {x1},{y1}+{x2},{y2}");
            }
        }
    }

    #[test]
    fn scalar_mul_const_full_width_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let g = Point::generator(&c);
            // Fixed-scalar full-width executions: 0*G = O, 1*G = G, 2*G = G+G.
            // k = 2 exercises the full-width point-add (doubling) circuit.
            for k_small in [0u64, 1, 2] {
                let k = BigNat::from_u64(k_small);
                let want = g.mul(&k, &c).unwrap();
                let circuit = scalar_mul_const_wires(bits, &c.p, &c.a, &k).unwrap();
                assert_eq!(circuit.state_wires, 5 * n + 1);
                let mut st = PackedBits::new(circuit.n_wires);
                set_nat(&mut st, n, n, &g.x);
                set_nat(&mut st, 2 * n, n, &g.y);
                let out = run_and_check(&circuit, &st);
                assert_eq!(
                    out.get(5 * n).unwrap(),
                    want.inf,
                    "const scalar {k_small} inf {}",
                    id.as_str()
                );
                if !want.inf {
                    assert_eq!(
                        get_nat(&out, 3 * n, n),
                        want.x,
                        "const scalar {k_small} x {}",
                        id.as_str()
                    );
                    assert_eq!(
                        get_nat(&out, 4 * n, n),
                        want.y,
                        "const scalar {k_small} y {}",
                        id.as_str()
                    );
                }
                check_zero_ancilla_exit(&out, circuit.state_wires).unwrap();
            }
        }
    }

    #[test]
    fn scalar_mul_arbitrary_scalar_full_width_all_curves() {
        for id in CurveId::all() {
            let c = Curve::get(*id);
            let bits = c.bits() as u16;
            let n = bits as usize;
            let g = Point::generator(&c);
            // Arbitrary non-power-of-two scalar taken from the scalar input
            // wires (not baked into the circuit): k = 3 exercises both the
            // doubling and general addition paths of full-width point_add.
            let k = BigNat::from_u64(3);
            let want = g.mul(&k, &c).unwrap();
            let circuit = scalar_mul_wires_scalar_bits(bits, &c.p, &c.a, 2).unwrap();
            assert_eq!(circuit.state_wires, 5 * n + 1);
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &k);
            set_nat(&mut st, n, n, &g.x);
            set_nat(&mut st, 2 * n, n, &g.y);
            let out = run_and_check(&circuit, &st);
            assert_eq!(out.get(5 * n).unwrap(), want.inf, "arbitrary scalar inf {}", id.as_str());
            if !want.inf {
                assert_eq!(get_nat(&out, 3 * n, n), want.x, "arbitrary scalar x {}", id.as_str());
                assert_eq!(get_nat(&out, 4 * n, n), want.y, "arbitrary scalar y {}", id.as_str());
            }
            check_zero_ancilla_exit(&out, circuit.state_wires).unwrap();
        }
    }

    #[test]
    fn scalar_mul_matches_host_small() {
        let bits: u16 = 5;
        let n = bits as usize;
        let c = Curve::get(CurveId::P192);
        // Use small width only for the gate-level circuit; choose a tiny curve.
        let p = BigNat::from_u64(17);
        let a = BigNat::from_u64(2);
        let b = BigNat::from_u64(2);
        let gx = BigNat::from_u64(5);
        let gy = BigNat::from_u64(1);
        let small = Curve {
            id: CurveId::P192,
            p: p.clone(),
            a: a.clone(),
            b: b.clone(),
            gx: gx.clone(),
            gy: gy.clone(),
            n: BigNat::zero(),
        };
        let g = Point::affine(gx.clone(), gy.clone());
        for k in 0..8u64 {
            let kv = BigNat::from_u64(k);
            let want = g.mul(&kv, &small).unwrap();
            let circuit = scalar_mul_wires(bits, &p, &a).unwrap();
            let mut st = PackedBits::new(circuit.n_wires);
            set_nat(&mut st, 0, n, &kv);
            set_nat(&mut st, n, n, &g.x);
            set_nat(&mut st, 2 * n, n, &g.y);
            let out = run_and_check(&circuit, &st);
            let ox = get_nat(&out, 3 * n, n);
            let oy = get_nat(&out, 4 * n, n);
            let oinf = out.get(5 * n).unwrap();
            assert_eq!(oinf, want.inf, "scalar {k} inf");
            if !want.inf {
                assert_eq!(ox, want.x, "scalar {k} x");
                assert_eq!(oy, want.y, "scalar {k} y");
            }
        }
        // Make sure the helper is not accidentally unused.
        let _ = (c, pack_inputs(&[]));
    }
}

