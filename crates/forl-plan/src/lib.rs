//! Sparse refinery planning problems in original physical units (§26).
//!
//! Maximize the sum of column profits times activity. Every variable has
//! a finite lower bound and an optional finite upper bound. Row ordering
//! is the external witness ABI. Equalities keep their signed coefficients.
#![forbid(unsafe_code)]

pub mod blend;
pub mod certificate;
pub mod gap;
pub mod horizon;
pub mod landing;
pub mod pool;
pub mod production;
mod rational;
pub mod scenario;
pub mod terminal;
pub use forl_unitops::network::{Digest32, Encoder, Stop, WorkMeter, WorkUnits};
pub use rational::{Arithmetic, Q};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Variable {
    pub name: String,
    pub lower: Q,
    pub upper: Option<Q>,
    pub profit: Q,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sense {
    Equal,
    AtMost,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
    pub name: String,
    pub sense: Sense,
    pub terms: Vec<(usize, Q)>,
    pub rhs: Q,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelError {
    EmptyVariables,
    InvalidName(String),
    DuplicateName(String),
    ReversedBounds(usize),
    UnknownColumn { row: usize, column: usize },
    PrimalLength { expected: usize, actual: usize },
    BoundViolation(usize),
    RowViolation(usize),
    Arithmetic(Arithmetic),
}

impl From<Arithmetic> for ModelError {
    fn from(err: Arithmetic) -> Self {
        Self::Arithmetic(err)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem {
    context: Digest32,
    variables: Vec<Variable>,
    rows: Vec<Row>,
    digest: Digest32,
}

/// A numerical backend supplies candidate witnesses. The result type can
/// require independent checks before any objective is published.
pub trait Solve {
    type Output;
    type Error;
    fn solve(
        &self,
        problem: &Problem,
        meter: &mut dyn WorkMeter,
    ) -> Result<Self::Output, Self::Error>;
}

fn unique(names: &mut BTreeSet<String>, name: &str) -> Result<(), ModelError> {
    if name.is_empty() || name.trim() != name || name.chars().any(char::is_control) {
        return Err(ModelError::InvalidName(name.into()));
    }
    if !names.insert(name.into()) {
        return Err(ModelError::DuplicateName(name.into()));
    }
    Ok(())
}

fn encode_q(e: &mut Encoder, v: Q) {
    e.field(&v.num().to_le_bytes());
    e.field(&v.den().to_le_bytes());
}

impl Problem {
    /// The context pins the caller's prices, physical units, scenario and
    /// assumptions. Equal net coefficients alone do not identify a model.
    pub fn new(
        context: Digest32,
        variables: Vec<Variable>,
        mut rows: Vec<Row>,
    ) -> Result<Self, ModelError> {
        if variables.is_empty() {
            return Err(ModelError::EmptyVariables);
        }
        let mut names = BTreeSet::new();
        let mut e = Encoder::new();
        e.field(context.as_bytes());
        e.field(&(variables.len() as u64).to_le_bytes());
        for (j, v) in variables.iter().enumerate() {
            unique(&mut names, &v.name)?;
            if v.upper.is_some_and(|u| u < v.lower) {
                return Err(ModelError::ReversedBounds(j));
            }
            e.field(v.name.as_bytes());
            encode_q(&mut e, v.profit);
            encode_q(&mut e, v.lower);
            e.field(&[u8::from(v.upper.is_some())]);
            if let Some(u) = v.upper {
                encode_q(&mut e, u);
            }
        }
        names.clear();
        e.field(&(rows.len() as u64).to_le_bytes());
        for (i, row) in rows.iter_mut().enumerate() {
            unique(&mut names, &row.name)?;
            e.field(row.name.as_bytes());
            e.field(&[u8::from(row.sense == Sense::Equal)]);
            encode_q(&mut e, row.rhs);
            let mut terms = BTreeMap::new();
            for (j, a) in row.terms.drain(..) {
                if j >= variables.len() {
                    return Err(ModelError::UnknownColumn { row: i, column: j });
                }
                let total = terms.entry(j).or_insert(Q::ZERO);
                *total = total.add(a)?;
            }
            row.terms
                .extend(terms.into_iter().filter(|(_, a)| *a != Q::ZERO));
            e.field(&(row.terms.len() as u64).to_le_bytes());
            for &(j, a) in &row.terms {
                e.field(&(j as u64).to_le_bytes());
                encode_q(&mut e, a);
            }
        }
        let digest = Digest32::of("forl.plan.sparse-max.v1", &e.into_bytes());
        Ok(Self {
            context,
            variables,
            rows,
            digest,
        })
    }

    pub fn context(&self) -> Digest32 {
        self.context
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn variables(&self) -> &[Variable] {
        &self.variables
    }
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Recheck the entire physical witness before using it in plan accounts.
    /// This establishes exact feasibility only. Independent optimality and
    /// dual-witness checks belong to the numerical checker.
    pub(crate) fn feasible_value(&self, primal: &[Q]) -> Result<Q, ModelError> {
        if primal.len() != self.variables.len() {
            return Err(ModelError::PrimalLength {
                expected: self.variables.len(),
                actual: primal.len(),
            });
        }
        for (j, (v, &x)) in self.variables.iter().zip(primal).enumerate() {
            if x < v.lower || v.upper.is_some_and(|u| x > u) {
                return Err(ModelError::BoundViolation(j));
            }
        }
        for (i, row) in self.rows.iter().enumerate() {
            let mut used = Q::ZERO;
            for &(j, coefficient) in &row.terms {
                used = used.add(coefficient.mul(primal[j])?)?;
            }
            if used > row.rhs || (row.sense == Sense::Equal && used != row.rhs) {
                return Err(ModelError::RowViolation(i));
            }
        }
        let mut value = Q::ZERO;
        for (v, &x) in self.variables.iter().zip(primal) {
            value = value.add(v.profit.mul(x)?)?;
        }
        Ok(value)
    }
}

/// Textbook two-crude planning model (§26.10). Margin is in fixture units
/// per unit of feed. The four product restrictions are sales ceilings.
pub fn orc14() -> Problem {
    let q = |n, d| Q::new(n, d).unwrap();
    let variables = [(28_000, 243), (15_000, 324)]
        .into_iter()
        .enumerate()
        .map(|(j, (u, m))| Variable {
            name: format!("crude-{}", j + 1),
            lower: Q::ZERO,
            upper: Some(Q::integer(u)),
            profit: q(m, 10),
        })
        .collect();
    let rows = [
        ("gasoline", 80, 44, 24_000),
        ("kerosene", 5, 10, 2_000),
        ("fuel-oil", 10, 36, 6_000),
        ("residual", 5, 10, 2_500),
    ]
    .into_iter()
    .map(|(product, a, b, cap)| Row {
        name: product.into(),
        sense: Sense::AtMost,
        rhs: Q::integer(cap),
        terms: vec![(0, q(a, 100)), (1, q(b, 100))],
    })
    .collect();
    Problem::new(
        Digest32::of("forl.plan.fixture", b"ORC-14"),
        variables,
        rows,
    )
    .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_terms_aggregate_but_physical_pins_and_bound_types_survive() {
        let p = orc14();
        let mut rows = p.rows.clone();
        rows[0].terms.reverse();
        rows[0].terms.extend([(0, Q::ONE), (0, Q::integer(-1))]);
        assert_eq!(
            Problem::new(p.context, p.variables.clone(), rows).unwrap(),
            p
        );
        let alternate = Digest32::of("forl.plan.fixture", b"other");
        assert_ne!(
            Problem::new(alternate, p.variables.clone(), p.rows.clone())
                .unwrap()
                .digest(),
            p.digest()
        );
        let mut columns = p.variables.clone();
        columns[0].upper = None;
        assert_ne!(
            Problem::new(p.context, columns, p.rows.clone())
                .unwrap()
                .digest(),
            p.digest()
        );
    }

    #[test]
    fn malformed_columns_and_unmapped_rows_refuse() {
        let p = orc14();
        let mut bad = p.variables.clone();
        bad[1] = bad[0].clone();
        assert!(matches!(
            Problem::new(p.context, bad, vec![]),
            Err(ModelError::DuplicateName(_))
        ));
        let mut row = p.rows[0].clone();
        row.terms.push((2, Q::ZERO));
        assert_eq!(
            Problem::new(p.context, p.variables, vec![row]),
            Err(ModelError::UnknownColumn { row: 0, column: 2 })
        );
    }
}
