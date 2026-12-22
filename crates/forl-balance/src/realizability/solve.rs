//! Deterministic witness generation, separately checked by the oracle.
use super::*;
use forl_basis::realizability::RealizabilityWitness;

#[derive(Debug, Eq, PartialEq)]
pub enum MolecularCertificate {
    Separation {
        elements: Vec<(u8, i64)>,
        bounds: Vec<i64>,
    },
    Lattice {
        elements: Vec<(u8, i64)>,
        modulus: i64,
    },
    Enumeration(Vec<FailedConstraint>),
}

impl MolecularCertificate {
    pub fn witness(&self) -> RealizabilityWitness<'_> {
        match self {
            Self::Separation { elements, bounds } => {
                RealizabilityWitness::Separation { elements, bounds }
            }
            Self::Lattice { elements, modulus } => RealizabilityWitness::Lattice {
                elements,
                modulus: *modulus,
            },
            Self::Enumeration(rows) => RealizabilityWitness::Enumeration(rows),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum MolecularSolution {
    Composition(Vec<i64>),
    Impossible(MolecularCertificate),
    /// Exhausted the point budget before covering the atom-bounded box.
    /// No conclusion about feasibility follows from this outcome.
    SearchLimit {
        points_tested: usize,
    },
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn failure(
    formulas: &[FormulaColumn],
    atoms: &[i64; ELEMENTS],
    target: &MolecularTarget<'_>,
    values: &[i64],
) -> Result<Option<FailedConstraint>, WitnessError> {
    let mut totals = [0i128; ELEMENTS];
    for (f, &v) in formulas.iter().zip(values) {
        for &(z, n) in &f.atoms {
            totals[usize::from(z)] += i128::from(n) * i128::from(v);
        }
    }
    if let Some(z) = (1..ELEMENTS).find(|&z| totals[z] != i128::from(atoms[z])) {
        return Ok(Some(FailedConstraint::Element(z as u8)));
    }
    for (i, b) in target.bounds.iter().enumerate() {
        if dot(b.coefficients.iter().zip(values))? > i128::from(b.maximum) {
            return Ok(Some(FailedConstraint::Bound(i)));
        }
    }
    Ok(None)
}

fn sparse(pair: [i64; 2], z: [u8; 2]) -> Vec<(u8, i64)> {
    z.into_iter().zip(pair).filter(|(_, v)| *v != 0).collect()
}

// The first nonzero element row and an independent second row give a
// complete two-unknown system. Cramer's rule yields either a composition,
// a separating row, or a divisibility certificate, without scanning amounts.
fn independent_pair(
    rows: &[[i64; 2]; ELEMENTS],
    z: [u8; 2],
    atoms: &[i64; ELEMENTS],
    target: &MolecularTarget<'_>,
) -> Option<MolecularSolution> {
    use MolecularCertificate::*;
    use MolecularSolution::*;
    let [u, v] = z.map(usize::from);
    let [a, b] = rows[u];
    let [c, d] = rows[v];
    let det = a * d - b * c;
    let sign = det.signum();
    let denominator = det.abs();
    let dual = [[sign * d, -sign * b], [-sign * c, sign * a]];
    let numerator = dual
        .map(|[p, q]| i128::from(p) * i128::from(atoms[u]) + i128::from(q) * i128::from(atoms[v]));
    let zeros = || vec![0; target.bounds.len()];
    for (i, &n) in numerator.iter().enumerate() {
        if n < 0 {
            return Some(Impossible(Separation {
                elements: sparse(dual[i], z),
                bounds: zeros(),
            }));
        }
        if n % i128::from(denominator) != 0 {
            return Some(Impossible(Lattice {
                elements: sparse(dual[i], z),
                modulus: denominator,
            }));
        }
    }
    let x = i64::try_from(numerator[0] / i128::from(denominator)).ok()?;
    let y = i64::try_from(numerator[1] / i128::from(denominator)).ok()?;
    for (k, &[g, h]) in rows.iter().enumerate().skip(1) {
        let difference =
            i128::from(atoms[k]) - i128::from(g) * i128::from(x) - i128::from(h) * i128::from(y);
        if difference != 0 {
            // det*row_k - g*dual_x - h*dual_y annihilates both species.
            let mut weights = [0i64; ELEMENTS];
            weights[k] = denominator;
            for (j, pos) in [u, v].into_iter().enumerate() {
                weights[pos] -= g * dual[0][j] + h * dual[1][j];
            }
            let orient = if difference > 0 { -1 } else { 1 };
            let elements = weights
                .into_iter()
                .enumerate()
                .filter(|(_, w)| *w != 0)
                .map(|(k, w)| (k as u8, w * orient))
                .collect();
            return Some(Impossible(Separation {
                elements,
                bounds: zeros(),
            }));
        }
    }
    for (i, bound) in target.bounds.iter().enumerate() {
        let p = i128::from(bound.coefficients[0]);
        let q = i128::from(bound.coefficients[1]);
        if p * i128::from(x) + q * i128::from(y) > i128::from(bound.maximum) {
            let coefficient = |j: usize| {
                i64::try_from(-p * i128::from(dual[0][j]) - q * i128::from(dual[1][j])).ok()
            };
            let mut bounds = zeros();
            bounds[i] = denominator;
            return Some(Impossible(Separation {
                elements: sparse([coefficient(0)?, coefficient(1)?], z),
                bounds,
            }));
        }
    }
    Some(Composition(vec![x, y]))
}

// For proportional formulas solve a*x+b*y=t. Generate the full lattice
// x=x0+(b/g)k, y=y0-(a/g)k and intersect each subaccount half-space.
fn proportional_pair(a: i64, b: i64, t: i64, target: &MolecularTarget<'_>) -> Option<Vec<i64>> {
    let (mut r, mut next) = (a, b);
    let (mut inverse, mut s) = (1i64, 0i64);
    while next != 0 {
        let q = r / next;
        (r, next) = (next, r % next);
        (inverse, s) = (s, inverse - q * s);
    }
    if t % r != 0 {
        return None;
    }
    let dx = i128::from(b / r);
    let dy = i128::from(a / r);
    let x = (i128::from(t / r) * i128::from(inverse)).rem_euclid(dx);
    let y = (i128::from(t) - i128::from(a) * x) / i128::from(b);
    if y < 0 {
        return None;
    }
    let (mut lower, mut upper) = (0i128, y / dy);
    for bound in target.bounds {
        let p = i128::from(bound.coefficients[0]);
        let q = i128::from(bound.coefficients[1]);
        let room = i128::from(bound.maximum) - (p * x + q * y);
        let slope = p * dx - q * dy;
        if slope > 0 {
            upper = upper.min(room.div_euclid(slope));
        } else if slope < 0 {
            lower = lower.max(-room.div_euclid(-slope));
        } else if room < 0 {
            return None;
        }
    }
    if lower > upper {
        return None;
    }
    Some(vec![
        i64::try_from(x + lower * dx).ok()?,
        i64::try_from(y - lower * dy).ok()?,
    ])
}

impl RealizabilityCheck {
    /// Reconstruct integer species amounts in the target's candidate order.
    /// At most `max_points` box points are searched after algebraic checks.
    /// Every returned conclusion is checked by the public witness verifier.
    pub fn solve(
        &self,
        layout: &ComponentLayout,
        target: &MolecularTarget<'_>,
        max_points: usize,
    ) -> Result<MolecularSolution, WitnessError> {
        use MolecularSolution::*;
        let (atoms, formulas) = checked_target(layout, target)?;
        let checked = |solution: MolecularSolution| -> Result<MolecularSolution, WitnessError> {
            match &solution {
                Composition(v) => {
                    self.verify(layout, target, RealizabilityWitness::Composition(v))?;
                }
                Impossible(c) => {
                    self.verify(layout, target, c.witness())?;
                }
                SearchLimit { .. } => {}
            }
            Ok(solution)
        };
        let mut divisors = [0i64; ELEMENTS];
        for formula in &formulas {
            for &(z, n) in &formula.atoms {
                let d = &mut divisors[usize::from(z)];
                *d = gcd(*d, i64::from(n));
            }
        }
        for (z, &d) in divisors.iter().enumerate().skip(1) {
            if d == 0 && atoms[z] != 0 {
                return checked(Impossible(MolecularCertificate::Separation {
                    elements: vec![(z as u8, -1)],
                    bounds: vec![0; target.bounds.len()],
                }));
            }
            if d > 1 && atoms[z] % d != 0 {
                return checked(Impossible(MolecularCertificate::Lattice {
                    elements: vec![(z as u8, 1)],
                    modulus: d,
                }));
            }
        }

        // One admitted species has exactly one possible nonnegative amount.
        // Prove infeasibility algebraically instead of enumerating an enormous
        // box (or returning SearchLimit when max_points is zero).
        if formulas.len() == 1 {
            let formula = &formulas[0];
            let (pivot, count) = formula.atoms[0];
            let pivot_ix = usize::from(pivot);
            let amount = atoms[pivot_ix] / i64::from(count);
            for z in 1..ELEMENTS {
                if z == pivot_ix {
                    continue;
                }
                let observed = i128::from(atoms[z]);
                let required = i128::from(atom_count(formula, z as u8)) * i128::from(amount);
                if observed != required {
                    // Both columns annihilate the sole species. Orient the
                    // separator so its dot product with the target is negative.
                    let sign = if observed > required { -1 } else { 1 };
                    let mut weights = [0i64; ELEMENTS];
                    weights[z] = sign * i64::from(count);
                    weights[pivot_ix] = -sign * i64::from(atom_count(formula, z as u8));
                    let elements = weights
                        .into_iter()
                        .enumerate()
                        .filter(|(_, n)| *n != 0)
                        .map(|(z, n)| (z as u8, n))
                        .collect();
                    return checked(Impossible(MolecularCertificate::Separation {
                        elements,
                        bounds: vec![0; target.bounds.len()],
                    }));
                }
            }
            for (i, bound) in target.bounds.iter().enumerate() {
                let coefficient = bound.coefficients[0];
                if i128::from(coefficient) * i128::from(amount) > i128::from(bound.maximum)
                    && let Some(negated) = coefficient.checked_neg()
                {
                    let mut bounds = vec![0; target.bounds.len()];
                    bounds[i] = i64::from(count);
                    return checked(Impossible(MolecularCertificate::Separation {
                        elements: vec![(pivot, negated)],
                        bounds,
                    }));
                }
            }
            if failure(&formulas, &atoms, target, &[amount])?.is_none() {
                return checked(Composition(vec![amount]));
            }
        }

        let limits = amount_limits(&formulas, &atoms);
        if formulas.len() <= 1 && failure(&formulas, &atoms, target, &limits)?.is_none() {
            return checked(Composition(limits));
        }
        if formulas.len() == 2 {
            let rows = std::array::from_fn(|z| {
                [
                    i64::from(atom_count(&formulas[0], z as u8)),
                    i64::from(atom_count(&formulas[1], z as u8)),
                ]
            });
            let u = rows
                .iter()
                .position(|row| *row != [0, 0])
                .expect("nonempty admitted formula");
            let [a, b] = rows[u];
            if let Some(v) = (u + 1..ELEMENTS).find(|&v| a * rows[v][1] != b * rows[v][0]) {
                if let Some(solution) = independent_pair(&rows, [u as u8, v as u8], &atoms, target)
                {
                    return checked(solution);
                }
            } else if let Some(n) = proportional_pair(a, b, atoms[u], target)
                && failure(&formulas, &atoms, target, &n)?.is_none()
            {
                return checked(Composition(n));
            }
        }

        let mut values = vec![0; formulas.len()];
        // A partial box can never certify impossibility. Keep memory independent
        // of the point budget unless a complete exclusion record is possible.
        let record = limits
            .iter()
            .try_fold(1u128, |size, &limit| size.checked_mul(limit as u128 + 1))
            .is_some_and(|size| size <= max_points as u128);
        let mut failures = Vec::new();
        for _ in 0..max_points {
            match failure(&formulas, &atoms, target, &values)? {
                None => return checked(Composition(values)),
                Some(row) if record => failures.push(row),
                Some(_) => {}
            }
            if !advance(&mut values, &limits) {
                return checked(Impossible(MolecularCertificate::Enumeration(failures)));
            }
        }
        Ok(SearchLimit {
            points_tested: max_points,
        })
    }
}
