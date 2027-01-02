//! The factorization under every reconciliation: L D Lᵀ of a dense symmetric matrix, in the order in which the matrix stands.
//!
//! It is written for FORL. The plan names `fsci-sparse` for this place, and its sparse factorizations do not say what their pivots were. Here the pivots matter more than the
//! solution: a covariance that is not positive definite, or two balances that say the same, have to be refused, and the sign of the pivots is the proof.
//! Nothing is pivoted, added to the diagonal or dropped, so the same matrix gives the same bits.

use crate::codes::{Refusal, RefusalCode};

/// The smallest pivot that counts as one, in parts of the largest entry. It is the bound of the factorization that the mining code used.
const LEAST_PIVOT: f64 = 256.0 * f64::EPSILON;

/// A positive definite matrix as L D Lᵀ.
pub(crate) struct Ldlt {
    n: usize,
    /// Row by row. Below the diagonal stands L, whose own diagonal is 1, and on the diagonal stands D.
    lower: Vec<f64>,
}

impl Ldlt {
    /// Nothing if the matrix is not positive definite, as far as the numbers can tell.
    pub(crate) fn of(matrix: &[f64], n: usize) -> Option<Self> {
        let largest = matrix.iter().fold(0.0_f64, |most, v| most.max(v.abs()));
        let mut lower = matrix.to_vec();
        // `scaled` holds the row of L D that is being made, before it is divided by D.
        let mut scaled = vec![0.0; n];
        for i in 0..n {
            for j in 0..i {
                let mut sum = lower[i * n + j];
                for (k, done) in scaled[..j].iter().enumerate() {
                    sum = lower[j * n + k].mul_add(-done, sum);
                }
                scaled[j] = sum;
            }
            let mut pivot = lower[i * n + i];
            for (j, done) in scaled[..i].iter().enumerate() {
                let entry = done / lower[j * n + j];
                lower[i * n + j] = entry;
                pivot = entry.mul_add(-done, pivot);
            }
            if !(pivot.is_finite() && pivot > LEAST_PIVOT * largest) {
                return None;
            }
            lower[i * n + i] = pivot;
        }
        Some(Self { n, lower })
    }

    pub(crate) fn solve(&self, rhs: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut x = rhs.to_vec();
        for i in 0..n {
            let (known, rest) = x.split_at_mut(i);
            let row = &self.lower[i * n..i * n + i];
            rest[0] = row
                .iter()
                .zip(known)
                .fold(rest[0], |sum, (l, v)| l.mul_add(-*v, sum));
        }
        for (i, value) in x.iter_mut().enumerate() {
            *value /= self.lower[i * n + i];
        }
        for i in (0..n).rev() {
            let value = x[i];
            let row = &self.lower[i * n..i * n + i];
            for (l, above) in row.iter().zip(&mut x[..i]) {
                *above = l.mul_add(-value, *above);
            }
        }
        x
    }
}

/// Solves a positive definite system of `n` equations, `a` row by row.
pub(crate) fn cholesky_solve(a: &[f64], b: &[f64], n: usize) -> Result<Vec<f64>, Refusal> {
    let refuse = |what: String| Refusal::new(RefusalCode::NumericalCertificateFailed207, what);
    if n == 0 || a.len() != n * n || b.len() != n {
        let found = format!("{n} equations with {} and {} numbers", a.len(), b.len());
        return Err(refuse(found));
    }
    let factor =
        Ldlt::of(a, n).ok_or_else(|| refuse("the matrix is not positive definite".into()))?;
    Ok(factor.solve(b))
}

#[cfg(test)]
mod tests {
    use super::{Ldlt, cholesky_solve};

    /// Three meters in a row with the variances 0.1, 0.1 and 0.2: the balance of each of the two units between them, and the one around both, which says nothing
    /// new. What rounding leaves of its pivot is 2⁻⁵³ and not 0.
    #[test]
    fn a_balance_that_says_nothing_new_has_no_pivot() {
        let around_both = 0.1 + 0.2;
        #[rustfmt::skip]
        let matrix = [
            0.2, -0.1, 0.1,
            -0.1, around_both, 0.2,
            0.1, 0.2, around_both,
        ];
        assert!(Ldlt::of(&matrix, 3).is_none());
        assert!(Ldlt::of(&[0.2, -0.1, -0.1, around_both], 2).is_some());
    }

    /// Two meters that err together almost always still are two: the second pivot is 1 - 0.9999², and that is small and no rounding.
    #[test]
    fn meters_that_err_together_are_still_two() {
        let together = 0.9999;
        let solution = cholesky_solve(&[1.0, together, together, 1.0], &[1.0, 0.0], 2).unwrap();
        let determinant = 1.0 - together * together;
        for (found, wanted) in solution.iter().zip([1.0, -together]) {
            let wanted = wanted / determinant;
            assert!(
                (found - wanted).abs() < 1e-9 * wanted.abs(),
                "{found} {wanted}"
            );
        }
    }
}
