//! Standard prime-field curves as full-width BigNat parameters.

use super::bigint::BigNat;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CurveId {
    P192,
    P224,
    P256,
    Secp256k1,
    P384,
    P521,
}

impl CurveId {
    pub fn all() -> &'static [CurveId] {
        &[
            CurveId::P192,
            CurveId::P224,
            CurveId::P256,
            CurveId::Secp256k1,
            CurveId::P384,
            CurveId::P521,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            CurveId::P192 => "P-192",
            CurveId::P224 => "P-224",
            CurveId::P256 => "P-256",
            CurveId::Secp256k1 => "secp256k1",
            CurveId::P384 => "P-384",
            CurveId::P521 => "P-521",
        }
    }
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().replace('_', "-").as_str() {
            "p-192" | "p192" => Ok(CurveId::P192),
            "p-224" | "p224" => Ok(CurveId::P224),
            "p-256" | "p256" => Ok(CurveId::P256),
            "secp256k1" | "k1" => Ok(CurveId::Secp256k1),
            "p-384" | "p384" => Ok(CurveId::P384),
            "p-521" | "p521" => Ok(CurveId::P521),
            _ => Err(format!("unknown curve {s}")),
        }
    }
}

impl fmt::Display for CurveId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Clone, Debug)]
pub struct Curve {
    pub id: CurveId,
    pub p: BigNat,
    pub a: BigNat,
    pub b: BigNat,
    pub gx: BigNat,
    pub gy: BigNat,
    pub n: BigNat,
}

fn h(s: &str) -> BigNat {
    BigNat::from_hex(s).unwrap_or_else(|e| panic!("bad curve constant {s}: {e}"))
}

fn p_minus_3(p: &BigNat) -> BigNat {
    let three = BigNat::from_u64(3);
    p.sub(&three)
}

impl Curve {
    pub fn get(id: CurveId) -> Self {
        match id {
            CurveId::P192 => {
                let p = h("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFFFFFFFFFFFF");
                let a = p_minus_3(&p);
                Curve {
                    id,
                    p,
                    a,
                    b: h("64210519E59C80E70FA7E9AB72243049FEB8DEECC146B9B1"),
                    gx: h("188DA80EB03090F67CBF20EB43A18800F4FF0AFD82FF1012"),
                    gy: h("07192B95FFC8DA78631011ED6B24CDD573F977A11E794811"),
                    n: h("FFFFFFFFFFFFFFFFFFFFFFFF99DEF836146BC9B1B4D22831"),
                }
            }
            CurveId::P224 => {
                let p = h("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF000000000000000000000001");
                let a = p_minus_3(&p);
                Curve {
                    id,
                    p,
                    a,
                    b: h("B4050A850C04B3ABF54132565044B0B7D7BFD8BA270B39432355FFB4"),
                    gx: h("B70E0CBD6BB4BF7F321390B94A03C1D356C21122343280D6115C1D21"),
                    gy: h("BD376388B5F723FB4C22DFE6CD4375A05A07476444D5819985007E34"),
                    n: h("FFFFFFFFFFFFFFFFFFFFFFFFFFFF16A2E0B8F03E13DD29455C5C2A3D"),
                }
            }
            CurveId::P256 => {
                let p = h("FFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF");
                let a = p_minus_3(&p);
                Curve {
                    id,
                    p,
                    a,
                    b: h("5AC635D8AA3A93E7B3EBBD55769886BC651D06B0CC53B0F63BCE3C3E27D2604B"),
                    gx: h("6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296"),
                    gy: h("4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5"),
                    n: h("FFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551"),
                }
            }
            CurveId::Secp256k1 => Curve {
                id,
                p: h("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F"),
                a: BigNat::zero(),
                b: BigNat::from_u64(7),
                gx: h("79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798"),
                gy: h("483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8"),
                n: h("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141"),
            },
            CurveId::P384 => {
                let p = h("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFFFF0000000000000000FFFFFFFF");
                let a = p_minus_3(&p);
                Curve {
                    id,
                    p,
                    a,
                    b: h("B3312FA7E23EE7E4988E056BE3F82D19181D9C6EFE8141120314088F5013875AC656398D8A2ED19D2A85C8EDD3EC2AEF"),
                    gx: h("AA87CA22BE8B05378EB1C71EF320AD746E1D3B628BA79B9859F741E082542A385502F25DBF55296C3A545E3872760AB7"),
                    gy: h("3617DE4A96262C6F5D9E98BF9292DC29F8F41DBD289A147CE9DA3113B5F0B8C00A60B1CE1D7E819D7A431D7C90EA0E5F"),
                    n: h("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFC7634D81F4372DDF581A0DB248B0A77AECEC196ACCC52973"),
                }
            }
            CurveId::P521 => {
                let p = BigNat::from_u64(1).shl_bits(521).sub(&BigNat::one());
                let a = p_minus_3(&p);
                Curve {
                    id,
                    p,
                    a,
                    b: h("0051953EB9618E1C9A1F929A21A0B68540EEA2DA725B99B315F3B8B489918EF109E156193951EC7E937B1652C0BD3BB1BF073573DF883D2C34F1EF451FD46B503F00"),
                    gx: h("00C6858E06B70404E9CD9E3ECB662395B4429C648139053FB521F828AF606B4D3DBAA14B5E77EFE75928FE1DC127A2FFA8DE3348B3C1856A429BF97E7E31C2E5BD66"),
                    gy: h("011839296A789A3BC0045C8A5FB42C7D1BD998F54449579B446817AFBD17273E662C97EE72995EF42640C550B9013FAD0761353C7086A272C24088BE94769FD16650"),
                    n: h("01FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFA51868783BF2F966B7FCC0148F709A5D03BB5C9B8899C47AEBB6FB71E91386409"),
                }
            }
        }
    }
    pub fn bits(&self) -> usize {
        self.p.bits()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: BigNat,
    pub y: BigNat,
    pub inf: bool,
}

impl Point {
    pub fn inf() -> Self {
        Self { x: BigNat::zero(), y: BigNat::zero(), inf: true }
    }
    pub fn affine(x: BigNat, y: BigNat) -> Self {
        Self { x, y, inf: false }
    }
    pub fn on_curve(&self, c: &Curve) -> bool {
        if self.inf {
            return true;
        }
        let lhs = self.y.mul_mod(&self.y, &c.p);
        let x2 = self.x.mul_mod(&self.x, &c.p);
        let x3 = x2.mul_mod(&self.x, &c.p);
        let ax = c.a.mul_mod(&self.x, &c.p);
        let rhs = x3.add_mod(&ax, &c.p).add_mod(&c.b, &c.p);
        lhs == rhs
    }
    pub fn neg(&self, c: &Curve) -> Self {
        if self.inf {
            return Point::inf();
        }
        Point::affine(self.x.clone(), if self.y.is_zero() { BigNat::zero() } else { c.p.sub(&self.y) })
    }
    pub fn add(&self, q: &Point, c: &Curve) -> Result<Point, String> {
        if self.inf {
            return Ok(q.clone());
        }
        if q.inf {
            return Ok(self.clone());
        }
        let p = &c.p;
        if self.x == q.x {
            let ysum = self.y.add_mod(&q.y, p);
            if ysum.is_zero() {
                return Ok(Point::inf());
            }
            // P == Q; doubling
            let num = BigNat::from_u64(3)
                .mul_mod(&self.x.mul_mod(&self.x, p), p)
                .add_mod(&c.a, p);
            let den = BigNat::from_u64(2).mul_mod(&self.y, p);
            let inv = den
                .inv_mod(p)
                .ok_or_else(|| "point doubling inverse does not exist".to_string())?;
            let lam = num.mul_mod(&inv, p);
            let x3 = lam
                .mul_mod(&lam, p)
                .sub_mod(&self.x.add_mod(&self.x, p), p);
            let y3 = lam
                .mul_mod(&self.x.sub_mod(&x3, p), p)
                .sub_mod(&self.y, p);
            return Ok(Point::affine(x3, y3));
        }
        let num = q.y.sub_mod(&self.y, p);
        let den = q.x.sub_mod(&self.x, p);
        let inv = den
            .inv_mod(p)
            .ok_or_else(|| "point addition inverse does not exist".to_string())?;
        let lam = num.mul_mod(&inv, p);
        let x3 = lam
            .mul_mod(&lam, p)
            .sub_mod(&self.x.add_mod(&q.x, p), p);
        let y3 = lam
            .mul_mod(&self.x.sub_mod(&x3, p), p)
            .sub_mod(&self.y, p);
        Ok(Point::affine(x3, y3))
    }
    pub fn mul(&self, k: &BigNat, c: &Curve) -> Result<Point, String> {
        let bits = k.bits();
        if bits == 0 {
            return Ok(Point::inf());
        }
        let mut r = Point::inf();
        let mut base = self.clone();
        for i in 0..bits {
            if k.bit(i) {
                r = r.add(&base, c)?;
            }
            if i + 1 < bits {
                base = base.add(&base, c)?;
            }
        }
        Ok(r)
    }
    pub fn generator(c: &Curve) -> Self {
        Point::affine(c.gx.clone(), c.gy.clone())
    }
    pub fn hex(&self) -> String {
        if self.inf {
            "O".into()
        } else {
            format!("({},{})", self.x.to_hex(), self.y.to_hex())
        }
    }
}
