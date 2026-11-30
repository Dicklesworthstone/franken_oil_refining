//! Exact witnesses for reconstruction of an element target from defined species.
use crate::{ComponentIx, ComponentLayout};

/// A subaccount bound in candidate order: coefficients · composition <= maximum.
pub struct SubaccountBound<'a> {
    pub coefficients: &'a [i64],
    pub maximum: i64,
}

/// Element targets are in µmol, in strictly increasing atomic-number order.
/// Omitted elements have zero target. Candidates are in increasing layout order.
pub struct MolecularTarget<'a> {
    pub candidates: &'a [ComponentIx],
    pub atoms: &'a [(u8, i64)],
    pub bounds: &'a [SubaccountBound<'a>],
}

/// A failed constraint at a point in the finite candidate-amount box.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailedConstraint {
    Element(u8),
    Bound(usize),
}

pub enum RealizabilityWitness<'a> {
    /// Nonnegative integer species amounts in µmol, in candidate order.
    Composition(&'a [i64]),
    /// One failed constraint per integer point, candidate zero varying fastest.
    /// Each dimension runs from zero to the tightest individual atom bound.
    Enumeration(&'a [FailedConstraint]),
    /// Farkas separator. Signed element multipliers and nonnegative bound
    /// multipliers have a common denominator already cleared by the generator.
    Separation {
        elements: &'a [(u8, i64)],
        bounds: &'a [i64],
    },
    /// All candidate formula columns have zero weighted sum modulo the given
    /// modulus, while the target has nonzero weighted sum.
    Lattice {
        elements: &'a [(u8, i64)],
        modulus: i64,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Realizability {
    Realizable,
    NotRealizable,
}

pub trait RealizabilityOracle {
    type Error;
    /// Verify the supplied witness against exactly this layout, target and bounds.
    /// An invalid witness says nothing about feasibility.
    fn verify(
        &self,
        layout: &ComponentLayout,
        target: &MolecularTarget<'_>,
        witness: RealizabilityWitness<'_>,
    ) -> Result<Realizability, Self::Error>;
}
