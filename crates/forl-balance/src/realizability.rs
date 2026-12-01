//! Independent integer checks for molecular feasibility witnesses (§14.13).
use forl_basis::{
    ComponentLayout, FormulaColumn, LayoutError,
    realizability::{
        FailedConstraint, MolecularTarget, Realizability, RealizabilityOracle, RealizabilityWitness,
    },
};

#[derive(Clone, Copy, Debug, Default)]
pub struct RealizabilityCheck;

#[derive(Debug)]
pub enum WitnessError {
    Layout(LayoutError),
    InvalidTarget,
    InvalidWitness,
    ArithmeticOverflow,
}

const ELEMENTS: usize = 119;

mod solve;
pub use solve::{MolecularCertificate, MolecularSolution};

fn element_vector(sparse: &[(u8, i64)]) -> Option<[i64; ELEMENTS]> {
    let mut vector = [0; ELEMENTS];
    let mut previous = 0;
    for &(z, value) in sparse {
        if z <= previous || usize::from(z) >= ELEMENTS {
            return None;
        }
        vector[usize::from(z)] = value;
        previous = z;
    }
    Some(vector)
}

// A single product of two i64 values always fits. Sums of signed products
// (especially bound certificates) need not fit. Overflow cannot prove a claim.
fn dot<'a>(pairs: impl Iterator<Item = (&'a i64, &'a i64)>) -> Result<i128, WitnessError> {
    pairs
        .map(|(&a, &b)| i128::from(a) * i128::from(b))
        .try_fold(0i128, |s, v| {
            s.checked_add(v).ok_or(WitnessError::ArithmeticOverflow)
        })
}

fn formula_weight(formula: &FormulaColumn, weights: &[i64; ELEMENTS]) -> i128 {
    // At most 118 distinct atomic numbers, each with a u16 count.
    formula
        .atoms
        .iter()
        .map(|&(z, count)| i128::from(count) * i128::from(weights[usize::from(z)]))
        .sum()
}

fn checked_target(
    layout: &ComponentLayout,
    target: &MolecularTarget<'_>,
) -> Result<([i64; ELEMENTS], Vec<FormulaColumn>), WitnessError> {
    use WitnessError::*;
    let atoms = element_vector(target.atoms).ok_or(InvalidTarget)?;
    if atoms.iter().any(|&x| x < 0)
        || target.candidates.windows(2).any(|p| p[0] >= p[1])
        || target
            .bounds
            .iter()
            .any(|b| b.coefficients.len() != target.candidates.len())
    {
        return Err(InvalidTarget);
    }
    let formulas = target
        .candidates
        .iter()
        .map(|&ix| layout.bind_species(ix))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Layout)?;
    Ok((atoms, formulas))
}

impl RealizabilityOracle for RealizabilityCheck {
    type Error = WitnessError;

    fn verify(
        &self,
        layout: &ComponentLayout,
        target: &MolecularTarget<'_>,
        witness: RealizabilityWitness<'_>,
    ) -> Result<Realizability, Self::Error> {
        use WitnessError::*;
        let (atoms, formulas) = checked_target(layout, target)?;
        match witness {
            RealizabilityWitness::Enumeration(failures) => {
                let limits = amount_limits(&formulas, &atoms);
                let mut amounts = vec![0; formulas.len()];
                for (i, &failure) in failures.iter().enumerate() {
                    let contradicted = match failure {
                        FailedConstraint::Element(z) if (1..119).contains(&z) => {
                            let actual: i128 = formulas
                                .iter()
                                .zip(&amounts)
                                .map(|(f, &n)| i128::from(atom_count(f, z)) * i128::from(n))
                                .sum();
                            actual != i128::from(atoms[usize::from(z)])
                        }
                        FailedConstraint::Bound(j) => {
                            let bound = target.bounds.get(j).ok_or(InvalidWitness)?;
                            dot(bound.coefficients.iter().zip(&amounts))?
                                > i128::from(bound.maximum)
                        }
                        _ => false,
                    };
                    if !contradicted {
                        return Err(InvalidWitness);
                    }
                    if !advance(&mut amounts, &limits) {
                        return if i + 1 == failures.len() {
                            Ok(Realizability::NotRealizable)
                        } else {
                            Err(InvalidWitness)
                        };
                    }
                }
                Err(InvalidWitness)
            }
            RealizabilityWitness::Composition(amounts) => {
                if amounts.len() != formulas.len() || amounts.iter().any(|&x| x < 0) {
                    return Err(InvalidWitness);
                }
                let mut totals = [0i128; ELEMENTS];
                for (formula, &amount) in formulas.iter().zip(amounts) {
                    for &(z, count) in formula.atoms.iter() {
                        // At most 2^32 different component indices.
                        totals[usize::from(z)] += i128::from(amount) * i128::from(count);
                    }
                }
                if !totals.into_iter().eq(atoms.map(i128::from)) {
                    return Err(InvalidWitness);
                }
                for bound in target.bounds {
                    if dot(bound.coefficients.iter().zip(amounts))? > i128::from(bound.maximum) {
                        return Err(InvalidWitness);
                    }
                }
                Ok(Realizability::Realizable)
            }
            RealizabilityWitness::Separation { elements, bounds } => {
                let y = element_vector(elements).ok_or(InvalidWitness)?;
                if bounds.len() != target.bounds.len() || bounds.iter().any(|&z| z < 0) {
                    return Err(InvalidWitness);
                }
                // yA + zB >= 0 and y·target + z·maximum < 0 exclude n >= 0.
                for (i, formula) in formulas.iter().enumerate() {
                    let bound_weight = dot(bounds
                        .iter()
                        .zip(target.bounds.iter().map(|b| &b.coefficients[i])))?;
                    if formula_weight(formula, &y)
                        .checked_add(bound_weight)
                        .ok_or(ArithmeticOverflow)?
                        < 0
                    {
                        return Err(InvalidWitness);
                    }
                }
                let rhs = dot(bounds.iter().zip(target.bounds.iter().map(|b| &b.maximum)))?;
                if dot(y.iter().zip(&atoms))?
                    .checked_add(rhs)
                    .ok_or(ArithmeticOverflow)?
                    >= 0
                {
                    return Err(InvalidWitness);
                }
                Ok(Realizability::NotRealizable)
            }
            RealizabilityWitness::Lattice { elements, modulus } => {
                let y = element_vector(elements).ok_or(InvalidWitness)?;
                if modulus < 2 {
                    return Err(InvalidWitness);
                }
                let m = i128::from(modulus);
                if formulas.iter().any(|f| formula_weight(f, &y) % m != 0)
                    || dot(y.iter().zip(&atoms))? % m == 0
                {
                    return Err(InvalidWitness);
                }
                Ok(Realizability::NotRealizable)
            }
        }
    }
}

fn atom_count(formula: &FormulaColumn, z: u8) -> u16 {
    formula
        .atoms
        .binary_search_by_key(&z, |row| row.0)
        .map(|i| formula.atoms[i].1)
        .unwrap_or(0)
}

// Each species has at least one atom. These inclusive limits rule out every
// nonnegative integer point outside the box by an original atom constraint.
fn amount_limits(formulas: &[FormulaColumn], atoms: &[i64; ELEMENTS]) -> Vec<i64> {
    formulas
        .iter()
        .map(|formula| {
            formula
                .atoms
                .iter()
                .map(|&(z, count)| atoms[usize::from(z)] / i64::from(count))
                .min()
                .expect("admitted species has at least one atom")
        })
        .collect()
}

fn advance(amounts: &mut [i64], limits: &[i64]) -> bool {
    for (n, &max) in amounts.iter_mut().zip(limits) {
        if *n < max {
            *n += 1;
            return true;
        }
        *n = 0;
    }
    false
}
