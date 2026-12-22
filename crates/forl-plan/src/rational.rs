//! Exact coefficients for the planning model and its witnesses (§26.6).
//! A reduced result must fit a signed i128 numerator and a strictly positive
//! i128 denominator. Comparisons remain total over the entire domain.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Arithmetic {
    Overflow,
    DivisionByZero,
}

use Arithmetic::{DivisionByZero, Overflow};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Q {
    num: i128,
    den: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// A cross product fits in 255 bits. Even two like-signed products fit
// together. Keep their magnitudes until all common factors are removed.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Wide(u128, u128);

impl Wide {
    fn product(a: u128, b: u128) -> Self {
        if let Some(n) = a.checked_mul(b) {
            return Self(0, n);
        }
        const MASK: u128 = u64::MAX as u128;
        let (ah, al) = (a >> 64, a & MASK);
        let (bh, bl) = (b >> 64, b & MASK);
        let (lo, ab, ba) = (al * bl, ah * bl, al * bh);
        let middle = (lo >> 64) + (ab & MASK) + (ba & MASK);
        let hi = ah * bh + (ab >> 64) + (ba >> 64) + (middle >> 64);
        Self(hi, (middle << 64) | (lo & MASK))
    }

    fn sum(self, other: Self) -> Self {
        let (lo, carry) = self.1.overflowing_add(other.1);
        Self(self.0 + other.0 + u128::from(carry), lo)
    }

    fn difference(self, other: Self) -> Self {
        debug_assert!(self >= other);
        let (lo, borrow) = self.1.overflowing_sub(other.1);
        Self(self.0 - other.0 - u128::from(borrow), lo)
    }

    // The common denominator factor d is in [1, i128::MAX]. The running
    // remainder stays below d, so doubling it fits. A quotient that needs
    // more than 128 bits cannot fit even if the whole factor cancels.
    fn div_rem(self, d: u128) -> Result<(u128, u128), Arithmetic> {
        if self.0 == 0 {
            return Ok((self.1 / d, self.1 % d));
        }
        if self.0 >= d {
            return Err(Overflow);
        }
        let (mut q, mut r) = (0u128, self.0);
        for i in (0..128).rev() {
            r = (r << 1) | ((self.1 >> i) & 1);
            if r >= d {
                r -= d;
                q |= 1u128 << i;
            }
        }
        Ok((q, r))
    }
}

#[allow(
    clippy::should_implement_trait,
    reason = "these return a Result: the operator traits cannot refuse an overflow"
)]
impl Q {
    pub const ZERO: Self = Self::integer(0);
    pub const ONE: Self = Self::integer(1);

    pub const fn integer(num: i128) -> Self {
        Self { num, den: 1 }
    }
    pub const fn num(self) -> i128 {
        self.num
    }
    pub const fn den(self) -> i128 {
        self.den
    }

    pub fn new(num: i128, den: i128) -> Result<Self, Arithmetic> {
        if den == 0 {
            return Err(DivisionByZero);
        }
        let (a, b) = (num.unsigned_abs(), den.unsigned_abs());
        let g = gcd(a, b);
        Self::reduced(a / g, b / g, (num < 0) != (den < 0))
    }

    fn reduced(magnitude: u128, denominator: u128, negative: bool) -> Result<Self, Arithmetic> {
        let den = i128::try_from(denominator).map_err(|_| Overflow)?;
        let num = if negative && magnitude == i128::MIN.unsigned_abs() {
            i128::MIN
        } else {
            let n = i128::try_from(magnitude).map_err(|_| Overflow)?;
            if negative { -n } else { n }
        };
        Ok(Self { num, den })
    }

    pub fn neg(self) -> Result<Self, Arithmetic> {
        Ok(Self {
            num: self.num.checked_neg().ok_or(Overflow)?,
            ..self
        })
    }

    pub fn add(self, rhs: Self) -> Result<Self, Arithmetic> {
        self.combine(rhs, false)
    }

    pub fn sub(self, rhs: Self) -> Result<Self, Arithmetic> {
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, Arithmetic> {
        if rhs.num == 0 {
            return Ok(self);
        }
        if self.num == 0 {
            return if subtract { rhs.neg() } else { Ok(rhs) };
        }
        if self.den == 1 && rhs.den == 1 {
            let sum = if subtract {
                self.num.checked_sub(rhs.num)
            } else {
                self.num.checked_add(rhs.num)
            };
            return sum.map(Self::integer).ok_or(Overflow);
        }
        // Write the denominators as b*g and d*g with coprime b,d.
        // Only factors of g can divide the numerator of the result.
        let (left, right) = (self.den as u128, rhs.den as u128);
        let g = gcd(left, right);
        let (b, d) = (left / g, right / g);
        let x = Wide::product(self.num.unsigned_abs(), d);
        let y = Wide::product(rhs.num.unsigned_abs(), b);
        let (sx, sy) = (self.num < 0, (rhs.num < 0) != subtract);
        let (n, negative) = if sx == sy {
            (x.sum(y), sx)
        } else if x >= y {
            (x.difference(y), sx)
        } else {
            (y.difference(x), sy)
        };
        let (q, r) = n.div_rem(g)?;
        let cancel = gcd(r, g);
        // n / cancel = q * (g / cancel) + r / cancel.
        let mag = q
            .checked_mul(g / cancel)
            .and_then(|v| v.checked_add(r / cancel))
            .ok_or(Overflow)?;
        let den = b.checked_mul(right / cancel).ok_or(Overflow)?;
        Self::reduced(mag, den, negative)
    }

    pub fn mul(self, rhs: Self) -> Result<Self, Arithmetic> {
        if self.num == 0 || rhs.num == 0 {
            return Ok(Self::ZERO);
        }
        if rhs == Self::ONE {
            return Ok(self);
        }
        if self == Self::ONE {
            return Ok(rhs);
        }
        self.product(rhs.num.unsigned_abs(), rhs.den as u128, rhs.num < 0)
    }

    pub fn div(self, rhs: Self) -> Result<Self, Arithmetic> {
        if rhs.num == 0 {
            return Err(DivisionByZero);
        }
        if self.num == 0 || rhs == Self::ONE {
            return Ok(self);
        }
        self.product(rhs.den as u128, rhs.num.unsigned_abs(), rhs.num < 0)
    }

    fn product(self, c: u128, d: u128, negative: bool) -> Result<Self, Arithmetic> {
        let (a, b) = (self.num.unsigned_abs(), self.den as u128);
        let (g, h) = (gcd(a, d), gcd(c, b));
        let num = (a / g).checked_mul(c / h).ok_or(Overflow)?;
        let den = (b / h).checked_mul(d / g).ok_or(Overflow)?;
        Self::reduced(num, den, (self.num < 0) != negative)
    }

    pub fn floor(self) -> i128 {
        self.num.div_euclid(self.den)
    }

    pub fn ceil(self) -> i128 {
        self.floor() + i128::from(self.num % self.den != 0)
    }

    /// Round the combined monetary amount once, including negative ties.
    pub fn round_even(self) -> i128 {
        let low = self.floor();
        let r = self.num.rem_euclid(self.den);
        let up = self.den - r;
        low + i128::from(r > up || (r == up && low % 2 != 0))
    }
}

impl Ord for Q {
    fn cmp(&self, rhs: &Self) -> Ordering {
        if self.den == rhs.den || self.num.signum() != rhs.num.signum() {
            return self.num.cmp(&rhs.num);
        }
        let left = Wide::product(self.num.unsigned_abs(), rhs.den as u128);
        let right = Wide::product(rhs.num.unsigned_abs(), self.den as u128);
        if self.num < 0 {
            right.cmp(&left)
        } else {
            left.cmp(&right)
        }
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const MAX: i128 = i128::MAX;
    const MIN: i128 = i128::MIN;

    fn q(n: i128, d: i128) -> Q {
        Q::new(n, d).unwrap()
    }

    #[test]
    fn sign_and_reduction_include_the_asymmetric_endpoint() {
        assert_eq!(q(0, MIN), Q::ZERO);
        assert_eq!(q(MIN, MIN), Q::ONE);
        assert_eq!(q(MIN, -2), Q::integer(1i128 << 126));
        assert_eq!(q(2, MIN), q(-1, 1i128 << 126));
        assert_eq!(Q::new(1, MIN), Err(Overflow));
        assert_eq!(Q::new(MIN, -1), Err(Overflow));
        assert_eq!(Q::new(0, 0), Err(DivisionByZero));
        let min = Q::integer(MIN);
        assert_eq!(min.neg(), Err(Overflow));
        assert_eq!(min.sub(min), Ok(Q::ZERO));
        assert_eq!(min.div(min), Ok(Q::ONE));
        assert_eq!(Q::ZERO.div(min), Ok(Q::ZERO));
        assert_eq!(Q::ZERO.div(Q::ZERO), Err(DivisionByZero));
        assert_eq!(min.div(Q::integer(-1)), Err(Overflow));
        assert_eq!(min.sub(Q::ONE), Err(Overflow));
        assert_eq!(Q::integer(-1).sub(min), Ok(Q::integer(MAX)));
    }

    #[test]
    fn wide_terms_cancel_before_the_result_is_checked() {
        let g = (1i128 << 125) - 1;
        // The intermediate numerator 13*g exceeds u128.
        let a = q(2 * g + 1, 2 * g);
        let b = q(3 * g + (g - 3) / 2, 3 * g);
        assert_eq!(a.add(b), Ok(q(13, 6)));
        assert_eq!(q(MAX, 2).sub(q(MAX, 3)), Ok(q(MAX, 6)));
        assert_eq!(q(MAX, 2).add(q(MAX, 2)), Ok(Q::integer(MAX)));
        let near = q(MAX - 1, MAX);
        let below = q(MAX - 2, MAX - 1);
        assert!(below < near && near < Q::ONE);
        assert!(below.neg().unwrap() > near.neg().unwrap());
        assert_eq!(near.mul(q(MAX, MAX - 1)), Ok(Q::ONE));
        assert_eq!(near.div(near), Ok(Q::ONE));
        assert_eq!(near.sub(below), Err(Overflow));
        assert_eq!(near.mul(near), Err(Overflow));
    }

    #[test]
    fn exact_rounding_is_symmetric_and_applied_after_summing() {
        for (n, expected) in [
            (-7, -4),
            (-5, -2),
            (-3, -2),
            (-1, 0),
            (1, 0),
            (3, 2),
            (5, 2),
            (7, 4),
        ] {
            assert_eq!(q(n, 2).round_even(), expected);
        }
        assert_eq!(q(1, 2).add(q(1, 2)).unwrap().round_even(), 1);
        assert_eq!(q(-1, 3).floor(), -1);
        assert_eq!(q(-1, 3).ceil(), 0);
        assert_eq!(q(MAX - 1, MAX).round_even(), 1);
        assert_eq!(Q::integer(MIN).round_even(), MIN);
        assert_eq!(Q::integer(MAX).ceil(), MAX);
    }

    #[test]
    fn small_inputs_match_direct_integer_cross_products() {
        let values = (-7i128..=7).flat_map(|a| (1i128..=5).map(move |b| (a, b)));
        for (a, b) in values.clone() {
            for (c, d) in values.clone() {
                let (x, y) = (q(a, b), q(c, d));
                assert_eq!(x.cmp(&y), (a * d).cmp(&(b * c)));
                assert_eq!(x.add(y), Ok(q(a * d + b * c, b * d)));
                assert_eq!(x.sub(y), Ok(q(a * d - b * c, b * d)));
                assert_eq!(x.mul(y), Ok(q(a * c, b * d)));
                if c != 0 {
                    assert_eq!(x.div(y), Ok(q(a * d, b * c)));
                }
            }
        }
    }
}
