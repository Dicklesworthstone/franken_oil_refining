//! Exact two-phase primal simplex for small reference cases. All operations
//! preserve original column order, including Bland's anti-cycling ties.
//! The checker consumes only original-unit vectors and the original problem.

use crate::check;
use forl_plan::{Arithmetic, Digest32, Problem, Q, Sense, Solve, Stop, WorkMeter, WorkUnits};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SolveError {
    Arithmetic(Arithmetic),
    Check(check::CheckError),
    Stopped(Stop),
    SizeLimit,
    InvalidBasis,
}

impl From<Arithmetic> for SolveError {
    fn from(e: Arithmetic) -> Self {
        Self::Arithmetic(e)
    }
}

impl From<check::CheckError> for SolveError {
    fn from(e: check::CheckError) -> Self {
        Self::Check(e)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    Optimal(check::Certificate),
    Infeasible {
        problem: Digest32,
        dual: Vec<Q>,
    },
    Unbounded {
        problem: Digest32,
        point: Vec<Q>,
        ray: Vec<Q>,
    },
}

/// Development reference for small fixed planning models (§26.10).
/// Not a production backend admission or a performance claim.
#[derive(Clone, Copy, Debug)]
pub struct Reference;

/// The largest dense table that `Reference` will build.
pub const MAX_CELLS: usize = 2_000_000;

/// Rows, columns and cells of the dense table for a problem.
pub fn table(p: &Problem) -> (usize, usize, Option<usize>) {
    let boxed = p.variables().iter().filter(|v| v.upper.is_some()).count();
    let limits = p.rows().iter().filter(|r| r.sense == Sense::AtMost).count();
    let height = p.rows().len() + boxed;
    let width = p.variables().len() + limits + boxed + p.rows().len() + 1;
    (height, width, width.checked_mul(height + 1))
}

struct Tableau {
    data: Vec<Vec<Q>>,
    basis: Vec<usize>,
    // For each original row, the corresponding initial unit column and
    // the sign change applied to make its shifted RHS nonnegative.
    markers: Vec<(usize, bool)>,
    artificial: usize,
    rhs: usize,
}

fn work(meter: &mut dyn WorkMeter) -> Result<(), SolveError> {
    meter.charge(WorkUnits(1)).map_err(SolveError::Stopped)
}

impl Tableau {
    fn new(p: &Problem) -> Result<Self, SolveError> {
        let n = p.variables().len();
        let boxed = p.variables().iter().filter(|v| v.upper.is_some()).count();
        let limits = p.rows().iter().filter(|r| r.sense == Sense::AtMost).count();
        // Bound dense allocation before constructing or expanding any rows.
        let (height, width, cells) = table(p);
        if cells.is_none_or(|cells| cells > MAX_CELLS) {
            return Err(SolveError::SizeLimit);
        }
        let mut slack = n;
        let artificial = n + limits + boxed;
        let mut next = artificial;
        let rhs = width - 1;
        let mut data = vec![vec![Q::ZERO; width]; height];
        let mut basis = Vec::with_capacity(height);
        let mut markers = Vec::with_capacity(p.rows().len());
        for (row, a) in p.rows().iter().zip(&mut data) {
            let mut b = row.rhs;
            for &(j, coefficient) in &row.terms {
                a[j] = coefficient;
                b = b.sub(coefficient.mul(p.variables()[j].lower)?)?;
            }
            let flip = b < Q::ZERO;
            if flip {
                b = b.neg()?;
                for &(j, _) in &row.terms {
                    a[j] = a[j].neg()?;
                }
            }
            a[rhs] = b;
            let marker = if row.sense == Sense::Equal || flip {
                next += 1;
                next - 1
            } else {
                slack
            };
            if row.sense == Sense::AtMost {
                a[slack] = Q::integer(if flip { -1 } else { 1 });
                slack += 1;
            }
            a[marker] = Q::ONE;
            markers.push((marker, flip));
            basis.push(marker);
        }
        for (j, v) in p.variables().iter().enumerate() {
            if let Some(upper) = v.upper {
                let a = &mut data[basis.len()];
                a[j] = Q::ONE;
                a[slack] = Q::ONE;
                a[rhs] = upper.sub(v.lower)?;
                basis.push(slack);
                slack += 1;
            }
        }
        Ok(Self {
            data,
            basis,
            markers,
            artificial,
            rhs,
        })
    }

    /// B⁻¹ pivots apply equally to the original identity columns. Keeping
    /// those columns lets us recover c_Bᵀ B⁻¹ without a floating inversion.
    /// Brings column `j` into the basis by row `i`, and gives that row as it stands then, without its zeros.
    fn pivot(&mut self, i: usize, j: usize) -> Result<Vec<(usize, Q)>, SolveError> {
        let a = &mut self.data[i];
        let divisor = a[j];
        if divisor == Q::ZERO {
            return Err(SolveError::InvalidBasis);
        }
        for x in a.iter_mut() {
            if *x != Q::ZERO {
                *x = x.div(divisor)?;
            }
        }
        let active: Vec<_> = a
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, v)| *v != Q::ZERO)
            .collect();
        for (k, row) in self.data.iter_mut().enumerate() {
            let factor = row[j];
            if k == i || factor == Q::ZERO {
                continue;
            }
            for &(column, v) in &active {
                row[column] = row[column].sub(v.mul(factor)?)?;
            }
            if row[self.rhs] < Q::ZERO {
                return Err(SolveError::InvalidBasis);
            }
        }
        self.basis[i] = j;
        Ok(active)
    }

    fn price(&self, costs: &[Q], j: usize) -> Result<Q, Arithmetic> {
        let mut value = Q::ZERO;
        for (&k, a) in self.basis.iter().zip(&self.data) {
            if costs[k] != Q::ZERO && a[j] != Q::ZERO {
                value = value.add(costs[k].mul(a[j])?)?;
            }
        }
        Ok(value)
    }

    fn dual(&self, costs: &[Q]) -> Result<Vec<Q>, Arithmetic> {
        self.markers
            .iter()
            .map(|&(j, flip)| {
                let price = self.price(costs, j)?;
                if flip { price.neg() } else { Ok(price) }
            })
            .collect()
    }

    /// Returns the entering column of an improving ray, if one exists.
    ///
    /// The first column whose price is below what it brings enters. A step moves every price by one multiple of the row that it pivots on, and in exact
    /// fractions that is the price that `price` finds from the whole basis. So a price is summed up only once, when somebody asks for it first, and again if
    /// its move did not fit into a fraction.
    fn maximize(
        &mut self,
        costs: &[Q],
        columns: usize,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<usize>, SolveError> {
        let mut prices: Vec<Option<Q>> = vec![None; columns];
        loop {
            work(meter)?;
            let mut entering = None;
            for (j, known) in prices.iter_mut().enumerate() {
                let price = match *known {
                    Some(price) => price,
                    None => *known.insert(self.price(costs, j)?),
                };
                if costs[j] > price {
                    entering = Some((j, price));
                    break;
                }
            }
            let Some((j, price)) = entering else {
                return Ok(None);
            };
            let mut leaving = None;
            for (i, a) in self.data.iter().enumerate() {
                if a[j] > Q::ZERO {
                    let candidate = (a[self.rhs].div(a[j])?, self.basis[i], i);
                    if leaving.is_none_or(|old| candidate < old) {
                        leaving = Some(candidate);
                    }
                }
            }
            let Some((_, _, i)) = leaving else {
                return Ok(Some(j));
            };
            let row = self.pivot(i, j)?;
            let gain = costs[j].sub(price);
            for (column, share) in row {
                if let Some(known) = prices.get_mut(column) {
                    let moved = |price: Q| price.add(gain.as_ref().ok()?.mul(share).ok()?).ok();
                    *known = known.and_then(moved);
                }
            }
        }
    }

    fn point(&self, p: &Problem) -> Result<Vec<Q>, Arithmetic> {
        let mut x: Vec<_> = p.variables().iter().map(|v| v.lower).collect();
        for (&j, row) in self.basis.iter().zip(&self.data) {
            if j < x.len() {
                x[j] = x[j].add(row[self.rhs])?;
            }
        }
        Ok(x)
    }

    fn ray(&self, n: usize, j: usize) -> Result<Vec<Q>, Arithmetic> {
        let mut d = vec![Q::ZERO; n];
        if j < n {
            d[j] = Q::ONE;
        }
        for (&k, row) in self.basis.iter().zip(&self.data) {
            if k < n {
                d[k] = row[j].neg()?;
            }
        }
        Ok(d)
    }
}

impl Solve for Reference {
    type Output = Outcome;
    type Error = SolveError;

    fn solve(&self, p: &Problem, meter: &mut dyn WorkMeter) -> Result<Outcome, SolveError> {
        work(meter)?;
        let problem = p.digest();
        let mut t = Tableau::new(p)?;
        let mut costs = vec![Q::ZERO; t.rhs];
        if t.basis.iter().any(|&j| j >= t.artificial) {
            // Phase I minimizes the sum of artificial variables. Unused
            // artificial columns are zero and cannot enter the basis.
            costs[t.artificial..].fill(Q::integer(-1));
            if t.maximize(&costs, t.rhs, meter)?.is_some() {
                return Err(SolveError::InvalidBasis);
            }
            if t.basis
                .iter()
                .enumerate()
                .any(|(i, &j)| j >= t.artificial && t.data[i][t.rhs] != Q::ZERO)
            {
                let dual = t.dual(&costs)?;
                check::farkas(p, &dual)?;
                return Ok(Outcome::Infeasible { problem, dual });
            }
            // Pivot out artificial basics at zero. A row with no genuine
            // coefficients left is redundant. It stays identically zero.
            for i in 0..t.data.len() {
                if t.basis[i] < t.artificial {
                    continue;
                }
                if let Some(j) = (0..t.artificial).find(|&j| t.data[i][j] != Q::ZERO) {
                    work(meter)?;
                    t.pivot(i, j)?;
                }
            }
            costs.fill(Q::ZERO);
        }
        for (c, v) in costs.iter_mut().zip(p.variables()) {
            *c = v.profit;
        }
        let entering = t.maximize(&costs, t.artificial, meter)?;
        let point = t.point(p)?;
        if let Some(j) = entering {
            let ray = t.ray(point.len(), j)?;
            check::unbounded(p, &point, &ray)?;
            return Ok(Outcome::Unbounded {
                problem,
                point,
                ray,
            });
        }
        let certificate = check::check(p, &point, &t.dual(&costs)?)?;
        certificate.require_gap(Q::ZERO)?;
        Ok(Outcome::Optimal(certificate))
    }
}
