//! Bounded nested equilibrium solve and exact coupled extent projection.
//!
//! At fixed reforming extent x, the shift residual is strictly increasing
//! in y. Eliminating y leaves the Schur complement of the ideal-mixture Gibbs
//! Hessian, also positive. Safeguarded Newton steps therefore retain two
//! physical brackets; neither an unconstrained step nor a negative species
//! enters a logarithm. All iterations share one evaluation allowance.

use super::{Inlet, SmrError, SmrSolve};
use forl_qty::det;

pub(super) struct Solution {
    pub extents_umol: [f64; 2],
    pub residual: [f64; 2],
    pub evaluations: u32,
}

fn total(inlet: &Inlet) -> Result<i128, SmrError> {
    inlet
        .nmol
        .into_iter()
        .try_fold(inlet.inert_nmol, |sum, value| {
            sum.checked_add(value).ok_or(SmrError::Overflow)
        })
}

fn residual(
    amounts: [f64; 5],
    inert: f64,
    log_k: [f64; 2],
    log_pressure: f64,
) -> Result<[f64; 2], SmrError> {
    if !amounts.into_iter().all(|n| n.is_finite() && n > 0.0) {
        return Err(SmrError::NumericalResolution);
    }
    let ntotal = amounts.into_iter().sum::<f64>() + inert;
    if !ntotal.is_finite() || ntotal <= 0.0 {
        return Err(SmrError::NumericalResolution);
    }
    let ln = amounts.map(det::ln);
    // numbers: exact
    let result = [
        ln[2] + 3.0 * ln[4] - ln[0] - ln[1] - 2.0 * det::ln(ntotal) + 2.0 * log_pressure - log_k[0],
        ln[3] + ln[4] - ln[2] - ln[1] - log_k[1],
    ];
    if result.into_iter().all(f64::is_finite) {
        Ok(result)
    } else {
        Err(SmrError::NumericalResolution)
    }
}

fn state(feed: [f64; 5], x: f64, y: f64) -> [f64; 5] {
    [
        feed[0] - x,
        feed[1] - x - y,
        feed[2] + x - y,
        feed[3] + y,
        feed[4] + 3.0 * x + y, // numbers: exact
    ]
}

fn next_point(lo: f64, hi: f64, point: f64, value: f64, derivative: f64) -> Result<f64, SmrError> {
    let width = hi - lo;
    let newton = point - value / derivative;
    // An accepted Newton step still removes at least 1/16 of the live
    // bracket. Unreliable or nearly cancelling curvature falls back to bisect.
    // numbers: solver
    let candidate = if derivative.is_finite()
        && derivative > 0.0
        && newton.is_finite()
        && newton > lo + width / 16.0
        && newton < hi - width / 16.0
    {
        newton
    } else {
        lo + width / 2.0
    };
    if candidate <= lo || candidate >= hi || candidate == point {
        Err(SmrError::NumericalResolution)
    } else {
        Ok(candidate)
    }
}

struct SolveState {
    feed: [f64; 5],
    inert: f64,
    log_k: [f64; 2],
    log_pressure: f64,
    settings: SmrSolve,
    evaluations: u32,
}

impl SolveState {
    fn evaluate(&mut self, x: f64, y: f64) -> Result<([f64; 5], [f64; 2]), SmrError> {
        if self.evaluations >= self.settings.max_evaluations {
            return Err(SmrError::BudgetExceeded {
                evaluations: self.evaluations,
            });
        }
        self.evaluations += 1;
        let amounts = state(self.feed, x, y);
        Ok((
            amounts,
            residual(amounts, self.inert, self.log_k, self.log_pressure)?,
        ))
    }

    fn shift(&mut self, x: f64) -> Result<(f64, [f64; 5], [f64; 2]), SmrError> {
        let mut lo = (-self.feed[3]).max(-self.feed[4] - 3.0 * x); // numbers: exact
        let mut hi = (self.feed[1] - x).min(self.feed[2] + x);
        let mut y = lo + (hi - lo) / 2.0;
        if lo >= hi || y <= lo || y >= hi {
            return Err(SmrError::NumericalResolution);
        }
        loop {
            let (n, r) = self.evaluate(x, y)?;
            // numbers: solver
            if r[1].abs() <= self.settings.log_equilibrium_tolerance / 8.0 {
                return Ok((y, n, r));
            }
            if r[1] < 0.0 {
                lo = y;
            } else {
                hi = y;
            }
            let slope = 1.0 / n[1] + 1.0 / n[2] + 1.0 / n[3] + 1.0 / n[4];
            y = next_point(lo, hi, y, r[1], slope)?;
        }
    }
}

pub(super) fn equilibrate(
    inlet: &Inlet,
    log_k: [f64; 2],
    log_pressure: f64,
    settings: SmrSolve,
) -> Result<Option<Solution>, SmrError> {
    let ntotal = total(inlet)?;
    if ntotal == 0 {
        return Ok(None);
    }
    let [a, b, c, d, e] = inlet.nmol;
    // Four times the continuous feasible x interval. This exact check must
    // precede binary64 conversion: loss of a narrow bracket is a numerical
    // refusal, never a false declaration that the chemistry cannot react.
    let lower_four = (-4 * (c + d)).max(-2 * (b + e)).max(-(c + e));
    let upper_four = 4 * a.min(b + d);
    if lower_four == upper_four {
        return Ok(None);
    }
    if lower_four > upper_four {
        return Err(SmrError::NumericalResolution);
    }
    let scale = ntotal as f64;
    let mut lo = lower_four as f64 / (4.0 * scale); // numbers: exact
    let mut hi = upper_four as f64 / (4.0 * scale); // numbers: exact
    let mut x = lo + (hi - lo) / 2.0;
    if lo >= hi || x <= lo || x >= hi {
        return Err(SmrError::NumericalResolution);
    }
    let mut solver = SolveState {
        feed: inlet.nmol.map(|amount| amount as f64 / scale),
        inert: inlet.inert_nmol as f64 / scale,
        log_k,
        log_pressure,
        settings,
        evaluations: 0,
    };
    loop {
        let (y, n, r) = solver.shift(x)?;
        if r.into_iter()
            .all(|value| value.abs() <= settings.log_equilibrium_tolerance)
        {
            let extents_umol = [x * scale / 1000.0, y * scale / 1000.0];
            if !extents_umol.into_iter().all(f64::is_finite) {
                return Err(SmrError::NumericalResolution);
            }
            return Ok(Some(Solution {
                extents_umol,
                residual: r,
                evaluations: solver.evaluations,
            }));
        }
        if r[0] < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
        let ntotal = n.into_iter().sum::<f64>() + solver.inert;
        let h11 = 1.0 / n[0] + 1.0 / n[1] + 1.0 / n[2] + 9.0 / n[4] - 4.0 / ntotal; // numbers: exact
        let h12 = 1.0 / n[1] - 1.0 / n[2] + 3.0 / n[4]; // numbers: exact
        let h22 = 1.0 / n[1] + 1.0 / n[2] + 1.0 / n[3] + 1.0 / n[4];
        x = next_point(lo, hi, x, r[0], h11 - h12 * (h12 / h22))?;
    }
}

pub(super) fn actual_residual(
    inlet: &Inlet,
    log_k: [f64; 2],
    log_pressure: f64,
) -> Result<[f64; 2], SmrError> {
    let ntotal = total(inlet)?;
    if ntotal <= 0 {
        return Err(SmrError::QuantizationInfeasible);
    }
    let scale = ntotal as f64;
    residual(
        inlet.nmol.map(|n| n as f64 / scale),
        inlet.inert_nmol as f64 / scale,
        log_k,
        log_pressure,
    )
}

#[derive(Clone, Copy)]
struct Line {
    constant: i128,
    slope: i128,
}

impl Line {
    fn at(self, x: i128) -> i128 {
        self.constant + self.slope * x
    }
}

/// Project the two extents together. Integer bounds preserve the original
/// signed carries and the i64 species range. For an active equilibrium every
/// participating species must remain positive, or its log quotient is undefined.
/// A fixed neighboring candidate set is chosen by the actual log residual;
/// no rounded species amount or element-balancing correction is written.
pub(super) fn quantize(
    inlet: &Inlet,
    solution: &Solution,
    log_k: [f64; 2],
    log_pressure: f64,
) -> Result<([i64; 2], [f64; 2]), SmrError> {
    let q = inlet.whole.map(i128::from);
    let minimum = inlet.carries.map(|carry| i128::from(carry <= 0));
    let free: [i128; 5] = std::array::from_fn(|i| q[i] - minimum[i]);
    let max = i128::from(i64::MAX);
    let min = i128::from(i64::MIN);
    let lower = [
        Line {
            constant: -free[3],
            slope: 0,
        },
        Line {
            constant: -free[4],
            slope: -3,
        },
        Line {
            constant: q[1] - max,
            slope: -1,
        },
        Line {
            constant: q[2] - max,
            slope: 1,
        },
        Line {
            constant: min,
            slope: 0,
        },
    ];
    let upper = [
        Line {
            constant: free[1],
            slope: -1,
        },
        Line {
            constant: free[2],
            slope: 1,
        },
        Line {
            constant: max - q[3],
            slope: 0,
        },
        Line {
            constant: max - q[4],
            slope: -3,
        },
        Line {
            constant: max,
            slope: 0,
        },
    ];
    let mut xmin = (q[0] - max).max(min);
    let mut xmax = free[0].min(max);
    // Every lower-y line must be <= every upper-y line. Pairwise elimination
    // gives the exact feasible integer x interval, including coupled H2 and
    // steam bounds and all five output representation limits.
    for low in lower {
        for high in upper {
            let coefficient = low.slope - high.slope;
            let right = high.constant - low.constant;
            if coefficient > 0 {
                xmax = xmax.min(right.div_euclid(coefficient));
            } else if coefficient < 0 {
                // coefficient*x <= right -> x >= ceil(-right/-coefficient).
                xmin = xmin.max(-(right.div_euclid(-coefficient)));
            } else if right < 0 {
                return Err(SmrError::QuantizationInfeasible);
            }
        }
    }
    if xmin > xmax {
        return Err(SmrError::QuantizationInfeasible);
    }
    let target = solution.extents_umol;
    let xf = target[0].floor() as i128;
    let yf = target[1].floor() as i128;
    let mut best: Option<([i64; 2], [f64; 2], f64, f64)> = None;
    // The adjacent pair plus one neighbor on either side covers a coupled
    // grain adjustment without an inventory-sized search. Final tolerance is
    // still mandatory; this is not a promise of a globally best lattice fit.
    for raw_x in [xf - 1, xf, xf + 1, xf + 2] {
        let x = raw_x.clamp(xmin, xmax);
        let ymin = lower
            .into_iter()
            .map(|line| line.at(x))
            .max()
            .expect("nonempty bounds");
        let ymax = upper
            .into_iter()
            .map(|line| line.at(x))
            .min()
            .expect("nonempty bounds");
        if ymin > ymax {
            continue;
        }
        for raw_y in [yf, yf + 1] {
            let y = raw_y.clamp(ymin, ymax);
            let amounts = [
                q[0] - x,
                q[1] - x - y,
                q[2] + x - y,
                q[3] + y,
                q[4] + 3 * x + y,
            ];
            if amounts
                .iter()
                .enumerate()
                .any(|(i, &n)| n < minimum[i] || n > max)
            {
                return Err(SmrError::QuantizationInfeasible);
            }
            let projected = Inlet {
                nmol: std::array::from_fn(|i| amounts[i] * 1000 + i128::from(inlet.carries[i])),
                whole: amounts.map(|amount| amount as i64),
                carries: inlet.carries,
                inert_nmol: inlet.inert_nmol,
            };
            let r = actual_residual(&projected, log_k, log_pressure)?;
            let score = r[0].abs().max(r[1].abs());
            let distance = (x as f64 - target[0]).abs() + (y as f64 - target[1]).abs();
            let extents = [x as i64, y as i64];
            let replace = match &best {
                None => true,
                Some((previous, _, old_score, old_distance)) => {
                    score < *old_score
                        || (score == *old_score
                            && (distance < *old_distance
                                || (distance == *old_distance && extents < *previous)))
                }
            };
            if replace {
                best = Some((extents, r, score, distance));
            }
        }
    }
    best.map(|(extents, residual, _, _)| (extents, residual))
        .ok_or(SmrError::QuantizationInfeasible)
}
