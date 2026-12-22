//! Arbitrary-precision unsigned limbs for full-width prime-field arithmetic.
//! Little-endian u64 limbs, normalized (no trailing zero limbs).

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct BigNat {
    limbs: Vec<u64>,
}

impl BigNat {
    pub fn zero() -> Self {
        Self { limbs: Vec::new() }
    }
    pub fn one() -> Self {
        Self { limbs: vec![1] }
    }
    pub fn from_u64(v: u64) -> Self {
        if v == 0 {
            Self::zero()
        } else {
            Self { limbs: vec![v] }
        }
    }
    pub fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }
    pub fn limbs(&self) -> &[u64] {
        &self.limbs
    }
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }
    pub fn is_one(&self) -> bool {
        self.limbs.len() == 1 && self.limbs[0] == 1
    }
    pub fn is_odd(&self) -> bool {
        self.limbs.first().map(|x| x & 1 == 1).unwrap_or(false)
    }
    pub fn bits(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&hi) => (self.limbs.len() - 1) * 64 + (64 - hi.leading_zeros() as usize),
        }
    }
    pub fn bit(&self, i: usize) -> bool {
        let idx = i / 64;
        if idx >= self.limbs.len() {
            false
        } else {
            (self.limbs[idx] >> (i % 64)) & 1 == 1
        }
    }
    pub fn set_bit(&mut self, i: usize) {
        let idx = i / 64;
        if idx >= self.limbs.len() {
            self.limbs.resize(idx + 1, 0);
        }
        self.limbs[idx] |= 1u64 << (i % 64);
    }
    pub fn shl1(&self) -> Self {
        let mut out = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry = 0u64;
        for &x in &self.limbs {
            out.push((x << 1) | carry);
            carry = x >> 63;
        }
        if carry != 0 {
            out.push(carry);
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
    pub fn shr1(&self) -> Self {
        let mut out = vec![0u64; self.limbs.len()];
        let mut carry = 0u64;
        for i in (0..self.limbs.len()).rev() {
            let x = self.limbs[i];
            out[i] = (x >> 1) | (carry << 63);
            carry = x & 1;
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
    pub fn from_hex(s: &str) -> Result<Self, String> {
        let s = s.trim().trim_start_matches("0x").trim_start_matches("0X");
        if s.is_empty() {
            return Err("empty hex".into());
        }
        let mut r = Self::zero();
        for ch in s.chars() {
            let d = ch
                .to_digit(16)
                .ok_or_else(|| format!("bad hex digit {ch:?}"))? as u64;
            r = r.shl_bits(4);
            r = r.add(&Self::from_u64(d));
        }
        Ok(r)
    }
    pub fn shl_bits(&self, bits: usize) -> Self {
        if self.is_zero() || bits == 0 {
            return self.clone();
        }
        let limb_shift = bits / 64;
        let bit_shift = bits % 64;
        let mut out = vec![0u64; self.limbs.len() + limb_shift + 1];
        if bit_shift == 0 {
            for (i, &x) in self.limbs.iter().enumerate() {
                out[i + limb_shift] = x;
            }
        } else {
            let mut carry = 0u64;
            for (i, &x) in self.limbs.iter().enumerate() {
                out[i + limb_shift] = (x << bit_shift) | carry;
                carry = x >> (64 - bit_shift);
            }
            out[self.limbs.len() + limb_shift] = carry;
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
    pub fn to_hex(&self) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let mut out = String::new();
        let top = *self.limbs.last().unwrap();
        out.push_str(&format!("{:x}", top));
        for &x in self.limbs[..self.limbs.len() - 1].iter().rev() {
            out.push_str(&format!("{:016x}", x));
        }
        out
    }
    pub fn cmp_nat(&self, other: &Self) -> Ordering {
        let a = self.limbs.len();
        let b = other.limbs.len();
        if a != b {
            return a.cmp(&b);
        }
        for i in (0..a).rev() {
            if self.limbs[i] != other.limbs[i] {
                return self.limbs[i].cmp(&other.limbs[i]);
            }
        }
        Ordering::Equal
    }
    pub fn add(&self, other: &Self) -> Self {
        let n = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u128;
        for i in 0..n {
            let a = self.limbs.get(i).copied().unwrap_or(0) as u128;
            let b = other.limbs.get(i).copied().unwrap_or(0) as u128;
            let s = a + b + carry;
            out.push(s as u64);
            carry = s >> 64;
        }
        if carry != 0 {
            out.push(carry as u64);
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
    /// self - other, requires self >= other.
    pub fn sub(&self, other: &Self) -> Self {
        debug_assert!(self.cmp_nat(other) != Ordering::Less);
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i128;
        for i in 0..self.limbs.len() {
            let a = self.limbs[i] as i128;
            let b = other.limbs.get(i).copied().unwrap_or(0) as i128;
            let mut d = a - b - borrow;
            if d < 0 {
                d += 1i128 << 64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u64);
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u64; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &b) in other.limbs.iter().enumerate() {
                let idx = i + j;
                let cur = out[idx] as u128;
                let prod = a as u128 * b as u128 + cur + carry;
                out[idx] = prod as u64;
                carry = prod >> 64;
            }
            if carry != 0 {
                out[i + other.limbs.len()] = carry as u64;
            }
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
    pub fn div_rem(&self, d: &Self) -> (Self, Self) {
        assert!(!d.is_zero(), "division by zero");
        if self.cmp_nat(d) == Ordering::Less {
            return (Self::zero(), self.clone());
        }
        let mut q = Self::zero();
        let mut r = Self::zero();
        let bits = self.bits();
        for i in (0..bits).rev() {
            r = r.shl1();
            if self.bit(i) {
                r = r.add(&Self::one());
            }
            if r.cmp_nat(d) != Ordering::Less {
                r = r.sub(d);
                q.set_bit(i);
            }
        }
        q.normalize();
        (q, r)
    }
    pub fn rem(&self, m: &Self) -> Self {
        self.div_rem(m).1
    }
    pub fn add_mod(&self, other: &Self, m: &Self) -> Self {
        let s = self.add(other);
        if s.cmp_nat(m) != Ordering::Less {
            s.sub(m)
        } else {
            s
        }
    }
    pub fn sub_mod(&self, other: &Self, m: &Self) -> Self {
        if self.cmp_nat(other) != Ordering::Less {
            self.sub(other)
        } else {
            m.sub(&other.sub(self))
        }
    }
    pub fn mul_mod(&self, other: &Self, m: &Self) -> Self {
        self.mul(other).rem(m)
    }
    pub fn pow_mod(&self, exp: &Self, m: &Self) -> Self {
        let mut result = Self::one();
        let mut base = self.rem(m);
        for i in 0..exp.bits() {
            if exp.bit(i) {
                result = result.mul_mod(&base, m);
            }
            base = base.mul_mod(&base, m);
        }
        result
    }
    /// Extended Euclidean inverse for prime fields.  Returns None if gcd != 1.
    pub fn inv_mod(&self, m: &Self) -> Option<Self> {
        let a = self.rem(m);
        if a.is_zero() {
            return None;
        }
        // Binary extended GCD variant keeping signed coefficients is complex;
        // use extended Euclidean with signed BigInt.
        let mut t = BigInt::zero();
        let mut newt = BigInt::one();
        let mut r = m.clone();
        let mut newr = a.clone();
        while !newr.is_zero() {
            let (q, rem) = r.div_rem(&newr);
            let q_i = BigInt::pos(q);
            let tmp_t = t.sub(&q_i.mul(&newt));
            t = newt;
            newt = tmp_t;
            let tmp_r = rem;
            r = newr;
            newr = tmp_r;
        }
        if !r.is_one() {
            return None;
        }
        let m_big = BigInt::pos(m.clone());
        let mut res = t.rem_signed(&m_big);
        if res.neg {
            res = res.add(&m_big);
        }
        Some(res.mag.rem(m))
    }
    pub fn mod_double(&self, m: &Self) -> Self {
        self.add_mod(self, m)
    }
    pub fn mod_pow2(&self, bits: usize) -> Self {
        if bits == 0 {
            return Self::zero();
        }
        let limbs = (bits + 63) / 64;
        let n = limbs.min(self.limbs.len());
        let mut out = vec![0u64; n];
        out.copy_from_slice(&self.limbs[..n]);
        if !out.is_empty() && bits % 64 != 0 {
            let last = out.len() - 1;
            out[last] &= (1u64 << (bits % 64)) - 1;
        }
        let mut r = Self { limbs: out };
        r.normalize();
        r
    }
}

impl fmt::Display for BigNat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

#[derive(Clone, Debug)]
struct BigInt {
    neg: bool,
    mag: BigNat,
}
impl BigInt {
    fn zero() -> Self {
        Self { neg: false, mag: BigNat::zero() }
    }
    fn one() -> Self {
        Self { neg: false, mag: BigNat::one() }
    }
    fn pos(mag: BigNat) -> Self {
        Self { neg: false, mag }
    }
    fn negated(&self) -> Self {
        Self {
            neg: !self.neg && !self.mag.is_zero(),
            mag: self.mag.clone(),
        }
    }
    fn sub(&self, other: &Self) -> Self {
        self.add(&other.negated())
    }
    fn add(&self, other: &Self) -> Self {
        if self.neg == other.neg {
            let m = self.mag.add(&other.mag);
            Self { neg: self.neg && !m.is_zero(), mag: m }
        } else {
            match self.mag.cmp_nat(&other.mag) {
                Ordering::Equal => Self::zero(),
                Ordering::Greater => {
                    let m = self.mag.sub(&other.mag);
                    Self { neg: self.neg && !m.is_zero(), mag: m }
                }
                Ordering::Less => {
                    let m = other.mag.sub(&self.mag);
                    Self { neg: other.neg && !m.is_zero(), mag: m }
                }
            }
        }
    }
    fn mul(&self, other: &Self) -> Self {
        let m = self.mag.mul(&other.mag);
        let neg = self.neg ^ other.neg;
        Self { neg: neg && !m.is_zero(), mag: m }
    }
    fn rem_signed(&self, m: &BigInt) -> BigInt {
        // self mod m, result sign follows self
        let (_, r) = self.mag.div_rem(&m.mag);
        BigInt { neg: self.neg && !r.is_zero(), mag: r }
    }
}
