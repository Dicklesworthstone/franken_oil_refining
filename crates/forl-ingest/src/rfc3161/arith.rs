//! The arithmetic of the two kinds of signature that the archived authorities use: RSA, and ECDSA over P-384. It only checks public
//! signatures. No secret passes through here, so nothing here hides how long it takes.

/// Limbs of 64 bits, the least first.
type Number = Vec<u64>;

/// A big-endian number in `limbs` limbs. None if it does not fit.
fn number(bytes: &[u8], limbs: usize) -> Option<Number> {
    let from = bytes.iter().position(|b| *b != 0).unwrap_or(bytes.len());
    let bytes = &bytes[from..];
    if bytes.len() > 8 * limbs {
        return None;
    }
    let limb = |part: &[u8]| part.iter().fold(0, |sum, b| (sum << 8) | u64::from(*b));
    let mut out: Number = bytes.rchunks(8).map(limb).collect();
    out.resize(limbs, 0);
    Some(out)
}

fn less(a: &[u64], b: &[u64]) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

/// `a - b` modulo the size of the numbers, and whether it went below zero.
fn minus(a: &[u64], b: &[u64]) -> (Number, bool) {
    let mut borrow = false;
    let limb = |(a, b): (&u64, &u64)| {
        let (first, one) = a.overflowing_sub(*b);
        let (rest, two) = first.overflowing_sub(u64::from(borrow));
        borrow = one || two;
        rest
    };
    let out = a.iter().zip(b).map(limb).collect();
    (out, borrow)
}

fn wide(low: u64, a: u64, b: u64, carry: u64) -> (u64, u64) {
    let sum = u128::from(a) * u128::from(b) + u128::from(low) + u128::from(carry);
    (sum as u64, (sum >> 64) as u64)
}

/// Calculating modulo an odd number, in Montgomery's form: `a` stands as `a·2^(64·limbs)`.
struct Ring {
    modulus: Number,
    /// Minus the inverse of the modulus, modulo 2^64.
    inverse: u64,
    one: Number,
    square: Number,
}

impl Ring {
    fn new(modulus: Number) -> Option<Self> {
        let [low, .., high] = modulus[..] else {
            return None;
        };
        if low.is_multiple_of(2) || high == 0 {
            return None;
        }
        // Each step doubles the number of bits that are right.
        let mut inverse = 1_u64;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2_u64.wrapping_sub(low.wrapping_mul(inverse)));
        }
        let mut ring = Self {
            inverse: inverse.wrapping_neg(),
            one: Vec::new(),
            square: Vec::new(),
            modulus,
        };
        // The highest power of two below the modulus, doubled until it is that of all limbs.
        let limbs = ring.modulus.len();
        let mut one = vec![0; limbs];
        one[limbs - 1] = 1 << (63 - high.leading_zeros());
        for _ in 0..=high.leading_zeros() {
            one = ring.plus(&one, &one);
        }
        let two = ring.plus(&one, &one);
        ring.one = one;
        ring.square = ring.power(&two, &[64 * limbs as u64]);
        Some(ring)
    }

    fn enter(&self, value: &[u64]) -> Number {
        self.times(value, &self.square)
    }

    fn leave(&self, value: &[u64]) -> Number {
        let mut one = vec![0; value.len()];
        one[0] = 1;
        self.times(value, &one)
    }

    fn plus(&self, a: &[u64], b: &[u64]) -> Number {
        let mut carry = false;
        let limb = |(a, b): (&u64, &u64)| {
            let (first, one) = a.overflowing_add(*b);
            let (sum, two) = first.overflowing_add(u64::from(carry));
            carry = one || two;
            sum
        };
        let sum: Number = a.iter().zip(b).map(limb).collect();
        self.once(sum, carry)
    }

    fn minus(&self, a: &[u64], b: &[u64]) -> Number {
        let (rest, below) = minus(a, b);
        if below {
            // Adding the modulus goes over the top again, and that carry is the borrow.
            let up = minus(&vec![0; rest.len()], &self.modulus).0;
            return minus(&rest, &up).0;
        }
        rest
    }

    /// Take the modulus off if the value, with `over` above its limbs, is not below it.
    fn once(&self, value: Number, over: bool) -> Number {
        let (rest, below) = minus(&value, &self.modulus);
        if over || !below { rest } else { value }
    }

    fn times(&self, a: &[u64], b: &[u64]) -> Number {
        let limbs = self.modulus.len();
        let mut sum = vec![0; limbs + 2];
        for b in b {
            let mut carry = 0;
            for (at, a) in a.iter().enumerate() {
                (sum[at], carry) = wide(sum[at], *a, *b, carry);
            }
            let (top, over) = sum[limbs].overflowing_add(carry);
            sum[limbs] = top;
            sum[limbs + 1] = u64::from(over);

            let by = sum[0].wrapping_mul(self.inverse);
            let (_, mut carry) = wide(sum[0], by, self.modulus[0], 0);
            for at in 1..limbs {
                (sum[at - 1], carry) = wide(sum[at], by, self.modulus[at], carry);
            }
            let (top, over) = sum[limbs].overflowing_add(carry);
            sum[limbs - 1] = top;
            sum[limbs] = sum[limbs + 1] + u64::from(over);
        }
        let over = sum[limbs] != 0;
        sum.truncate(limbs);
        self.once(sum, over)
    }

    /// `base` in Montgomery's form, `exponent` as it is.
    fn power(&self, base: &[u64], exponent: &[u64]) -> Number {
        let bits = |limb: &u64| {
            let limb = *limb;
            (0..64).rev().map(move |bit| limb >> bit & 1 == 1)
        };
        let bits = exponent.iter().rev().flat_map(bits);
        let mut out = self.one.clone();
        for bit in bits.skip_while(|bit| !bit) {
            out = self.times(&out, &out);
            if bit {
                out = self.times(&out, base);
            }
        }
        out
    }

    /// Modulo a prime, by Fermat.
    fn inverse_of(&self, value: &[u64]) -> Number {
        let mut two = vec![0; value.len()];
        two[0] = 2;
        self.power(value, &minus(&self.modulus, &two).0)
    }
}

/// What an RSA key makes of a signature, as wide as its modulus. None for a key below 2,048 or above 8,192 bits, for an exponent that is
/// even, one or longer than 64 bits, and for a signature that is not a number below the modulus in the width of the modulus.
pub(super) fn rsa(modulus: &[u8], exponent: &[u8], signature: &[u8]) -> Option<Vec<u8>> {
    let first = *modulus.first()?;
    let bits = 8 * modulus.len() - first.leading_zeros() as usize;
    if first == 0 || !(2_048..=8_192).contains(&bits) || signature.len() != modulus.len() {
        return None;
    }
    let exponent = number(exponent, 1)?;
    if exponent[0] < 3 || exponent[0].is_multiple_of(2) {
        return None;
    }
    let limbs = modulus.len().div_ceil(8);
    let ring = Ring::new(number(modulus, limbs)?)?;
    let signature = number(signature, limbs)?;
    if !less(&signature, &ring.modulus) {
        return None;
    }
    let out = ring.leave(&ring.power(&ring.enter(&signature), &exponent));
    let out: Vec<u8> = out
        .iter()
        .rev()
        .flat_map(|limb| limb.to_be_bytes())
        .collect();
    Some(out[out.len() - modulus.len()..].to_vec())
}

const LIMBS: usize = 6;
const PRIME: [u64; LIMBS] = [
    0x0000_0000_ffff_ffff,
    0xffff_ffff_0000_0000,
    0xffff_ffff_ffff_fffe,
    0xffff_ffff_ffff_ffff,
    0xffff_ffff_ffff_ffff,
    0xffff_ffff_ffff_ffff,
];
const ORDER: [u64; LIMBS] = [
    0xecec_196a_ccc5_2973,
    0x581a_0db2_48b0_a77a,
    0xc763_4d81_f437_2ddf,
    0xffff_ffff_ffff_ffff,
    0xffff_ffff_ffff_ffff,
    0xffff_ffff_ffff_ffff,
];
const B: [u64; LIMBS] = [
    0x2a85_c8ed_d3ec_2aef,
    0xc656_398d_8a2e_d19d,
    0x0314_088f_5013_875a,
    0x181d_9c6e_fe81_4112,
    0x988e_056b_e3f8_2d19,
    0xb331_2fa7_e23e_e7e4,
];
const BASE: [[u64; LIMBS]; 2] = [
    [
        0x3a54_5e38_7276_0ab7,
        0x5502_f25d_bf55_296c,
        0x59f7_41e0_8254_2a38,
        0x6e1d_3b62_8ba7_9b98,
        0x8eb1_c71e_f320_ad74,
        0xaa87_ca22_be8b_0537,
    ],
    [
        0x7a43_1d7c_90ea_0e5f,
        0x0a60_b1ce_1d7e_819d,
        0xe9da_3113_b5f0_b8c0,
        0xf8f4_1dbd_289a_147c,
        0x5d9e_98bf_9292_dc29,
        0x3617_de4a_9626_2c6f,
    ],
];

/// A point of the curve as `x/z²` and `y/z³`. None is the one at infinity.
type Point = Option<[Number; 3]>;

/// y² = x³ − 3x + b modulo a prime of 384 bits.
struct Curve {
    field: Ring,
}

impl Curve {
    fn new() -> Self {
        Self {
            field: Ring::new(PRIME.to_vec()).expect("an odd prime"),
        }
    }

    /// The point with these coordinates, if the curve has it.
    fn point(&self, x: &[u64], y: &[u64]) -> Option<[Number; 3]> {
        let f = &self.field;
        if !less(x, &PRIME) || !less(y, &PRIME) {
            return None;
        }
        let (x, y) = (f.enter(x), f.enter(y));
        let three = f.plus(&f.plus(&f.one, &f.one), &f.one);
        let right = f.times(&f.minus(&f.times(&x, &x), &three), &x);
        let right = f.plus(&right, &f.enter(&B));
        (f.times(&y, &y) == right).then(|| [x, y, f.one.clone()])
    }

    fn twice(&self, point: &Point) -> Point {
        let f = &self.field;
        let [x, y, z] = point.as_ref()?;
        let double = |a: &[u64]| f.plus(a, a);
        let (delta, gamma) = (f.times(z, z), f.times(y, y));
        let beta = f.times(x, &gamma);
        let part = f.times(&f.minus(x, &delta), &f.plus(x, &delta));
        let alpha = f.plus(&double(&part), &part);
        let four = double(&double(&beta));
        let new_x = f.minus(&f.times(&alpha, &alpha), &double(&four));
        let sum = f.plus(y, z);
        let new_z = f.minus(&f.minus(&f.times(&sum, &sum), &gamma), &delta);
        let eight = double(&double(&double(&f.times(&gamma, &gamma))));
        let new_y = f.minus(&f.times(&alpha, &f.minus(&four, &new_x)), &eight);
        Some([new_x, new_y, new_z])
    }

    fn sum(&self, one: &Point, two: &Point) -> Point {
        let f = &self.field;
        let (Some([x1, y1, z1]), Some([x2, y2, z2])) = (one, two) else {
            return one.clone().or_else(|| two.clone());
        };
        let (zz1, zz2) = (f.times(z1, z1), f.times(z2, z2));
        let (u1, u2) = (f.times(x1, &zz2), f.times(x2, &zz1));
        let s1 = f.times(y1, &f.times(z2, &zz2));
        let s2 = f.times(y2, &f.times(z1, &zz1));
        let (h, r) = (f.minus(&u2, &u1), f.minus(&s2, &s1));
        if h.iter().all(|limb| *limb == 0) {
            return if s1 == s2 { self.twice(one) } else { None };
        }
        let hh = f.times(&h, &h);
        let (hhh, v) = (f.times(&h, &hh), f.times(&u1, &hh));
        let x = f.minus(&f.times(&r, &r), &hhh);
        let x = f.minus(&f.minus(&x, &v), &v);
        let y = f.times(&r, &f.minus(&v, &x));
        let y = f.minus(&y, &f.times(&s1, &hhh));
        let z = f.times(&h, &f.times(z1, z2));
        Some([x, y, z])
    }

    /// `a` times one point and `b` times the other.
    fn both(&self, a: &[u64], one: &Point, b: &[u64], two: &Point) -> Point {
        let together = self.sum(one, two);
        let mut out = None;
        for (a, b) in a.iter().zip(b).rev() {
            for bit in (0..64).rev() {
                out = self.twice(&out);
                out = match (a >> bit & 1, b >> bit & 1) {
                    (0, 0) => continue,
                    (_, 0) => self.sum(&out, one),
                    (0, _) => self.sum(&out, two),
                    _ => self.sum(&out, &together),
                };
            }
        }
        out
    }
}

/// Does (r, s) sign this digest under the key, an uncompressed point of P-384?
pub(super) fn p384(key: &[u8], digest: &[u8], r: &[u8], s: &[u8]) -> bool {
    signed(key, digest, r, s).unwrap_or(false)
}

fn signed(key: &[u8], digest: &[u8], r: &[u8], s: &[u8]) -> Option<bool> {
    let curve = Curve::new();
    let width = 8 * LIMBS;
    let (x, y) = key.strip_prefix(&[4])?.split_at_checked(width)?;
    if y.len() != width {
        return None;
    }
    let key = curve.point(&number(x, LIMBS)?, &number(y, LIMBS)?)?;
    let order = Ring::new(ORDER.to_vec())?;
    let (r, s) = (number(r, LIMBS)?, number(s, LIMBS)?);
    let within = |n: &[u64]| less(n, &ORDER) && n.iter().any(|limb| *limb != 0);
    if !within(&r) || !within(&s) {
        return None;
    }
    // The first 384 bits of the digest. Both this and an x below may lie over the order, and never by more than once.
    let digest = number(&digest[..digest.len().min(width)], LIMBS)?;
    let digest = order.once(digest, false);
    let by = order.inverse_of(&order.enter(&s));
    let a = order.times(&digest, &by);
    let b = order.times(&r, &by);
    let base = curve.point(&BASE[0], &BASE[1]);
    let [x, _, z] = curve.both(&a, &base, &b, &Some(key))?;
    let f = &curve.field;
    let x = f.leave(&f.times(&x, &f.inverse_of(&f.times(&z, &z))));
    Some(order.once(x, false) == r)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Modulo 2^2048 − 1, where every power of one and of minus one is known.
    #[test]
    fn a_key_and_its_signature_have_their_size() {
        let (modulus, one, less) = ([0xff; 256], [&[0; 255][..], &[1]].concat(), {
            let mut less = [0xff; 256];
            less[255] = 0xfe;
            less
        });
        assert_eq!(rsa(&modulus, &[3], &one), Some(one.clone()));
        assert_eq!(rsa(&modulus, &[1, 0, 1], &less), Some(less.to_vec()));
        assert_eq!(rsa(&modulus, &[3], &modulus), None);
        assert_eq!(rsa(&modulus, &[3], &one[1..]), None);
        for exponent in [&[][..], &[1], &[4], &[1; 9]] {
            assert_eq!(rsa(&modulus, exponent, &one), None, "{exponent:?}");
        }
        let (small, large) = ([0xff; 255], [0xff; 1_025]);
        assert_eq!(rsa(&small, &[3], &one[1..]), None);
        assert_eq!(rsa(&large, &[3], &[0; 1_025]), None);
    }

    /// A wrong constant or a wrong formula does not bring a point back to itself after as many steps as the curve has.
    #[test]
    fn the_curve_closes_after_its_order() {
        let curve = Curve::new();
        let base = curve.point(&BASE[0], &BASE[1]);
        assert!(base.is_some());
        let zero = vec![0; LIMBS];
        assert_eq!(curve.both(&ORDER, &base, &zero, &base), None);
        let mut before = ORDER.to_vec();
        before[0] -= 1;
        let last = curve.both(&before, &base, &zero, &base);
        assert!(last.is_some() && curve.sum(&last, &base).is_none());
        // The last one is the base turned over, and its double is that of the one before.
        let two = vec![2, 0, 0, 0, 0, 0];
        let double = curve.both(&two, &last, &zero, &base);
        assert!(curve.sum(&double, &curve.twice(&base)).is_none());
        assert!(curve.sum(&double, &curve.sum(&base, &base)).is_none());
        assert!(curve.point(&BASE[1], &BASE[0]).is_none());
    }

    #[test]
    fn a_ring_calculates_as_whole_numbers_do() {
        let big = |n: u128| vec![n as u64, (n >> 64) as u64];
        for modulus in [(1_u128 << 127) - 1, u128::MAX, (1 << 64) + 13] {
            let ring = Ring::new(big(modulus)).unwrap();
            let values = [0, 1, 2, 3, 1 << 63, modulus / 3, modulus - 2, modulus - 1];
            for a in values {
                assert_eq!(ring.leave(&ring.enter(&big(a))), big(a), "{a} of {modulus}");
                for b in values {
                    // The product by doubling and adding, which needs no number wider than the modulus.
                    let plus = |x: u128, y: u128| {
                        if x >= modulus - y {
                            x - (modulus - y)
                        } else {
                            x + y
                        }
                    };
                    let mut product = 0;
                    for bit in (0..128).rev() {
                        product = plus(product, product);
                        if a >> bit & 1 == 1 {
                            product = plus(product, b);
                        }
                    }
                    let ours = ring.times(&ring.enter(&big(a)), &ring.enter(&big(b)));
                    assert_eq!(ring.leave(&ours), big(product), "{a} · {b} of {modulus}");
                    assert_eq!(ring.plus(&big(a), &big(b)), big(plus(a, b)));
                    assert_eq!(ring.plus(&ring.minus(&big(a), &big(b)), &big(b)), big(a));
                }
            }
        }
        for wrong in [&[4, 1][..], &[7, 0], &[7], &[]] {
            assert!(Ring::new(wrong.to_vec()).is_none(), "{wrong:?}");
        }
    }
}
