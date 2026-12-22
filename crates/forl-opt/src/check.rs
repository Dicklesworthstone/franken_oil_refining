//! Independent maximization checks in the submitted problem's original units
//! (§26.6). Only the sparse rows and the proposed vectors enter these checks.
//! No transformed rows, solver objective, basis or solver status are trusted.

use forl_plan::{Arithmetic, Digest32, Problem, Q, Sense};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckError {
    Arithmetic(Arithmetic),
    WrongLength {
        vector: &'static str,
        expected: usize,
        actual: usize,
    },
    InvalidTolerance,
    OutsideBox {
        column: usize,
    },
    RowViolation {
        row: usize,
        slack: Q,
    },
    Contradiction {
        lower: Q,
        upper: Q,
    },
    DualUnproved,
    GapExceeded {
        actual: Q,
        maximum: Q,
    },
    InvalidFarkas,
    InvalidRay,
}

impl From<Arithmetic> for CheckError {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

impl CheckError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::DualUnproved | Self::GapExceeded { .. } => Some(211),
            Self::OutsideBox { .. } | Self::RowViolation { .. } => Some(933),
            _ => None,
        }
    }
}

/// A feasible lower witness and the independently recomputed upper bound,
/// when finite. Covers the given LP only. A fractional solution may still
/// require execution projection onto discrete physical lots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    problem: Digest32,
    primal: Vec<Q>,
    dual: Vec<Q>,
    slack: Vec<Q>,
    reduced: Vec<Q>,
    lower: Q,
    upper: Option<Q>,
    gap: Option<Q>,
}

impl Certificate {
    pub fn problem(&self) -> Digest32 {
        self.problem
    }
    pub fn primal(&self) -> &[Q] {
        &self.primal
    }
    /// Actual multipliers used, including any inequality sign clamps.
    pub fn dual(&self) -> &[Q] {
        &self.dual
    }
    /// Right-hand side minus row activity in original units.
    pub fn slack(&self) -> &[Q] {
        &self.slack
    }
    pub fn reduced_costs(&self) -> &[Q] {
        &self.reduced
    }
    pub fn lower(&self) -> Q {
        self.lower
    }
    pub fn upper(&self) -> Option<Q> {
        self.upper
    }
    pub fn gap(&self) -> Option<Q> {
        self.gap
    }
    pub fn optimal(&self) -> bool {
        self.gap == Some(Q::ZERO)
    }

    /// For objectives denominated in minor units, round the full sum once.
    /// Display rounding is never used in a bound or gap.
    pub fn money(&self) -> i128 {
        self.lower.round_even()
    }

    /// Demand an absolute gap in the objective's native units.
    pub fn require_gap(&self, maximum: Q) -> Result<(), CheckError> {
        if maximum < Q::ZERO {
            return Err(CheckError::InvalidTolerance);
        }
        let actual = self.gap.ok_or(CheckError::DualUnproved)?;
        if actual > maximum {
            return Err(CheckError::GapExceeded { actual, maximum });
        }
        Ok(())
    }
}

fn length(vector: &'static str, expected: usize, actual: usize) -> Result<(), CheckError> {
    if actual != expected {
        return Err(CheckError::WrongLength {
            vector,
            expected,
            actual,
        });
    }
    Ok(())
}

fn dot(terms: &[(usize, Q)], values: &[Q]) -> Result<Q, Arithmetic> {
    // Problem construction validates column indices. The caller checks
    // the input vector length before walking any sparse row.
    let mut sum = Q::ZERO;
    for &(j, coefficient) in terms {
        sum = sum.add(coefficient.mul(values[j])?)?;
    }
    Ok(sum)
}

fn objective(problem: &Problem, values: &[Q]) -> Result<Q, Arithmetic> {
    let mut total = Q::ZERO;
    for (variable, &value) in problem.variables().iter().zip(values) {
        total = total.add(variable.profit.mul(value)?)?;
    }
    Ok(total)
}

/// Physical residuals under absolute per-row tolerances. Inequalities and
/// variable bounds are always exact. A diagnostic cannot stand in for a
/// feasible lower witness, even when all residuals fit the tolerances.
pub fn inspect(
    problem: &Problem,
    primal: &[Q],
    abs_tolerances: &[Q],
) -> Result<Vec<Q>, CheckError> {
    length("abs_tolerances", problem.rows().len(), abs_tolerances.len())?;
    check_rows(problem, primal, Some(abs_tolerances))
}

fn check_rows(
    problem: &Problem,
    primal: &[Q],
    tolerances: Option<&[Q]>,
) -> Result<Vec<Q>, CheckError> {
    length("primal", problem.variables().len(), primal.len())?;
    for (column, (variable, &x)) in problem.variables().iter().zip(primal).enumerate() {
        if x < variable.lower || variable.upper.is_some_and(|u| x > u) {
            return Err(CheckError::OutsideBox { column });
        }
    }
    let mut residuals = Vec::with_capacity(problem.rows().len());
    for (i, row) in problem.rows().iter().enumerate() {
        let limit = tolerances.map_or(Q::ZERO, |limits| limits[i]);
        if limit < Q::ZERO || (row.sense == Sense::AtMost && limit != Q::ZERO) {
            return Err(CheckError::InvalidTolerance);
        }
        let slack = row.rhs.sub(dot(&row.terms, primal)?)?;
        let violated = match row.sense {
            Sense::AtMost => slack < Q::ZERO,
            Sense::Equal => slack > limit || slack < limit.neg()?,
        };
        if violated {
            return Err(CheckError::RowViolation { row: i, slack });
        }
        residuals.push(slack);
    }
    Ok(residuals)
}

/// Aggregate the original rows directly. Equality multipliers are free.
fn aggregate(problem: &Problem, dual: &[Q]) -> Result<(Q, Vec<Q>), CheckError> {
    length("dual", problem.rows().len(), dual.len())?;
    let mut rhs = Q::ZERO;
    let mut coefficients = vec![Q::ZERO; problem.variables().len()];
    for (row, &price) in problem.rows().iter().zip(dual) {
        if price == Q::ZERO {
            continue;
        }
        rhs = rhs.add(row.rhs.mul(price)?)?;
        for &(j, value) in &row.terms {
            coefficients[j] = coefficients[j].add(value.mul(price)?)?;
        }
    }
    Ok((rhs, coefficients))
}

/// For any multipliers, a box supremum of the remaining objective terms
/// closes the weak-duality inequality. Exact zero contributes nothing even
/// on an unbounded column. A positive residual on that column leaves the
/// optimization gap open, without discarding the verified lower witness.
pub fn check(problem: &Problem, primal: &[Q], dual: &[Q]) -> Result<Certificate, CheckError> {
    length("dual", problem.rows().len(), dual.len())?;
    let slack = check_rows(problem, primal, None)?;
    let lower = objective(problem, primal)?;
    let dual: Vec<_> = problem
        .rows()
        .iter()
        .zip(dual)
        .map(|(row, &price)| {
            if row.sense == Sense::AtMost {
                price.max(Q::ZERO)
            } else {
                price
            }
        })
        .collect();
    let (rhs, mut reduced) = aggregate(problem, &dual)?;
    let mut finite = true;
    for (v, r) in problem.variables().iter().zip(&mut reduced) {
        *r = v.profit.sub(*r)?;
        if *r > Q::ZERO && v.upper.is_none() {
            finite = false;
        }
    }
    let (upper, gap) = if finite {
        let mut bound = rhs;
        for (v, &r) in problem.variables().iter().zip(&reduced) {
            if r == Q::ZERO {
                continue;
            }
            let extreme = if r > Q::ZERO {
                v.upper.ok_or(CheckError::DualUnproved)?
            } else {
                v.lower
            };
            bound = bound.add(r.mul(extreme)?)?;
        }
        if bound < lower {
            return Err(CheckError::Contradiction {
                lower,
                upper: bound,
            });
        }
        (Some(bound), Some(bound.sub(lower)?))
    } else {
        (None, None)
    };
    Ok(Certificate {
        problem: problem.digest(),
        primal: primal.to_vec(),
        dual,
        slack,
        reduced,
        lower,
        upper,
        gap,
    })
}

/// An infeasibility proof must produce a strict contradiction between the
/// weighted rows and the minimum of the same linear form over the box.
pub fn farkas(problem: &Problem, dual: &[Q]) -> Result<(), CheckError> {
    length("dual", problem.rows().len(), dual.len())?;
    if problem
        .rows()
        .iter()
        .zip(dual)
        .any(|(r, &z)| r.sense == Sense::AtMost && z < Q::ZERO)
    {
        return Err(CheckError::InvalidFarkas);
    }
    let (rhs, coefficients) = aggregate(problem, dual)?;
    let mut minimum = Q::ZERO;
    for (v, a) in problem.variables().iter().zip(coefficients) {
        if a == Q::ZERO {
            continue;
        }
        let endpoint = if a > Q::ZERO {
            v.lower
        } else {
            v.upper.ok_or(CheckError::InvalidFarkas)?
        };
        minimum = minimum.add(a.mul(endpoint)?)?;
    }
    if minimum <= rhs {
        return Err(CheckError::InvalidFarkas);
    }
    Ok(())
}

/// Verify a feasible origin and an improving direction for every t ≥ 0.
/// Every column in this model has a finite lower bound.
pub fn unbounded(problem: &Problem, point: &[Q], ray: &[Q]) -> Result<(), CheckError> {
    length("ray", problem.variables().len(), ray.len())?;
    check_rows(problem, point, None)?;
    for (v, &d) in problem.variables().iter().zip(ray) {
        if d < Q::ZERO || (d > Q::ZERO && v.upper.is_some()) {
            return Err(CheckError::InvalidRay);
        }
    }
    for row in problem.rows() {
        let drift = dot(&row.terms, ray)?;
        if drift > Q::ZERO || (row.sense == Sense::Equal && drift != Q::ZERO) {
            return Err(CheckError::InvalidRay);
        }
    }
    if objective(problem, ray)? <= Q::ZERO {
        return Err(CheckError::InvalidRay);
    }
    Ok(())
}
