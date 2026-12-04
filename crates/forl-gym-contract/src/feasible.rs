//! Exact satisfiability of a guard over declared channel domains (§35.4, §35.10; P3R R2-08).
//!
//! A guard is a conjunction of at most 8 linear comparisons. Admission decides whether it can ever fire by exact
//! rational Fourier–Motzkin elimination over the comparisons plus each channel's declared bounds. Every arithmetic step
//! is checked: an overflow, or a system that grows past [`MAX_ROWS`], is `Undecidable`, which admission treats as an
//! absent trigger (fail-closed, never present).
//!
//! On continuous channels the check asks for a feasible set with non-empty interior, so a guard that can fire only on a
//! measure-zero set (`x ≥ 100` on `[0, 100]`, `x ≥ 100 ∧ x ≤ 100`) is also absent (BD-140's guidance, not a plan
//! requirement). Integer-valued channels are exempt from that rule and decided by rounding their bounds, which is
//! exact when no comparison names an integer channel together with another channel; such a guard is `Undecidable`
//! unless its rational relaxation is already infeasible.

use forl_qty::Rational;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::num::NonZeroU128;

/// The largest system elimination may build before it gives up (`Undecidable`).
pub const MAX_ROWS: usize = 4096;

/// `Σ coef·x ≤ rhs`, or `< rhs` when strict. Coefficients are non-zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub coefs: BTreeMap<usize, Rational>,
    pub rhs: Rational,
    pub strict: bool,
}

/// Why a check could not decide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Undecidable(pub &'static str);

pub(crate) fn neg(r: Rational) -> Result<Rational, Undecidable> {
    r.num()
        .checked_neg()
        .map(|n| Rational::new(n, r.den()))
        .ok_or(Undecidable("overflow negating a rational"))
}

fn recip(r: Rational) -> Result<Rational, Undecidable> {
    let n = r.num();
    let d = i128::try_from(r.den().get()).map_err(|_| Undecidable("denominator exceeds i128"))?;
    let den = NonZeroU128::new(n.unsigned_abs()).ok_or(Undecidable("reciprocal of zero"))?;
    let num = if n < 0 {
        d.checked_neg()
            .ok_or(Undecidable("overflow in reciprocal"))?
    } else {
        d
    };
    Ok(Rational::new(num, den))
}

pub(crate) fn mul(a: Rational, b: Rational) -> Result<Rational, Undecidable> {
    a.checked_mul(b)
        .map_err(|_| Undecidable("overflow multiplying rationals"))
}

pub(crate) fn add(a: Rational, b: Rational) -> Result<Rational, Undecidable> {
    a.checked_add(b)
        .map_err(|_| Undecidable("overflow adding rationals"))
}

/// Exact order of two rationals.
pub fn cmp(a: Rational, b: Rational) -> Option<Ordering> {
    a.checked_sub(b).ok().map(|d| d.num().cmp(&0))
}

impl Row {
    fn scaled(&self, k: Rational) -> Result<Row, Undecidable> {
        let mut coefs = BTreeMap::new();
        for (&v, &c) in &self.coefs {
            coefs.insert(v, mul(c, k)?);
        }
        Ok(Row {
            coefs,
            rhs: mul(self.rhs, k)?,
            strict: self.strict,
        })
    }

    fn plus(&self, other: &Row) -> Result<Row, Undecidable> {
        let mut coefs = self.coefs.clone();
        for (&v, &c) in &other.coefs {
            let sum = match coefs.get(&v) {
                Some(&a) => add(a, c)?,
                None => c,
            };
            if sum.num() == 0 {
                coefs.remove(&v);
            } else {
                coefs.insert(v, sum);
            }
        }
        Ok(Row {
            coefs,
            rhs: add(self.rhs, other.rhs)?,
            strict: self.strict || other.strict,
        })
    }

    /// A row with no variables is a fact about its constant: `0 ≤ rhs` or `0 < rhs`.
    fn constant_holds(&self) -> bool {
        match self.rhs.num().cmp(&0) {
            Ordering::Greater => true,
            Ordering::Equal => !self.strict,
            Ordering::Less => false,
        }
    }
}

/// Fourier–Motzkin over `rows`: whether some real point satisfies every row.
pub(crate) fn real_feasible(rows: Vec<Row>) -> Result<bool, Undecidable> {
    let mut sys = Vec::with_capacity(rows.len());
    for row in rows {
        if row.coefs.is_empty() {
            if !row.constant_holds() {
                return Ok(false);
            }
        } else {
            sys.push(row);
        }
    }
    while let Some(&var) = sys.iter().flat_map(|r| r.coefs.keys()).next() {
        let (mut upper, mut lower, mut next) = (Vec::new(), Vec::new(), Vec::new());
        for row in sys {
            match row.coefs.get(&var).map(|c| c.num().cmp(&0)) {
                Some(Ordering::Greater) => upper.push(row),
                Some(Ordering::Less) => lower.push(row),
                _ => next.push(row),
            }
        }
        for u in &upper {
            let u = u.scaled(recip(u.coefs[&var])?)?;
            for l in &lower {
                let l = l.scaled(recip(neg(l.coefs[&var])?)?)?;
                let combined = u.plus(&l)?;
                if combined.coefs.is_empty() {
                    if !combined.constant_holds() {
                        return Ok(false);
                    }
                } else {
                    next.push(combined);
                }
                if next.len() > MAX_ROWS {
                    return Err(Undecidable("elimination exceeded its row bound"));
                }
            }
        }
        sys = next;
    }
    Ok(true)
}

/// The tightest bound on one variable from single-variable rows: `(value, strict)`.
type Bound = Option<(Rational, bool)>;

fn tighter(current: Bound, candidate: (Rational, bool), upper: bool) -> Result<Bound, Undecidable> {
    let Some(cur) = current else {
        return Ok(Some(candidate));
    };
    let order = cmp(candidate.0, cur.0).ok_or(Undecidable("overflow comparing bounds"))?;
    let better = if upper {
        order == Ordering::Less
    } else {
        order == Ordering::Greater
    };
    Ok(Some(
        if better || (order == Ordering::Equal && candidate.1) {
            candidate
        } else {
            cur
        },
    ))
}

fn floor(r: Rational) -> Result<i128, Undecidable> {
    let d = i128::try_from(r.den().get()).map_err(|_| Undecidable("denominator exceeds i128"))?;
    Ok(r.num().div_euclid(d))
}

/// Integer feasibility of a system whose rows each name one variable: exact, by rounding each variable's bounds.
pub(crate) fn integer_feasible_single(rows: &[Row]) -> Result<bool, Undecidable> {
    let mut bounds: BTreeMap<usize, (Bound, Bound)> = BTreeMap::new();
    for row in rows {
        let mut terms = row.coefs.iter();
        let (Some((&v, &c)), None) = (terms.next(), terms.next()) else {
            if row.coefs.is_empty() {
                if !row.constant_holds() {
                    return Ok(false);
                }
                continue;
            }
            return Err(Undecidable(
                "a comparison over integer channels names several channels",
            ));
        };
        let value = mul(row.rhs, recip(c)?)?;
        let entry = bounds.entry(v).or_default();
        if c.num() > 0 {
            entry.1 = tighter(entry.1, (value, row.strict), true)?;
        } else {
            entry.0 = tighter(entry.0, (value, row.strict), false)?;
        }
    }
    for (lo, hi) in bounds.into_values() {
        // Smallest integer above `lo` (strictly when strict), largest below `hi`.
        let lo_int = match lo {
            None => None,
            Some((r, strict)) => {
                let f = floor(r)?;
                let exact = r.den().get() == 1;
                Some(if exact && !strict {
                    f
                } else {
                    f.checked_add(1).ok_or(Undecidable("overflow"))?
                })
            }
        };
        let hi_int = match hi {
            None => None,
            Some((r, strict)) => {
                let f = floor(r)?;
                let exact = r.den().get() == 1;
                Some(if exact && strict {
                    f.checked_sub(1).ok_or(Undecidable("overflow"))?
                } else {
                    f
                })
            }
        };
        if let (Some(l), Some(h)) = (lo_int, hi_int)
            && l > h
        {
            return Ok(false);
        }
    }
    Ok(true)
}
