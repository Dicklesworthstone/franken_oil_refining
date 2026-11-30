//! Admit and apply defined-species reaction cards (§13.3, FE-35).
//! Formula columns are supplied from a fixed-formula layout. Attributed
//! lumps and boiling-range bins do not furnish a defined-species formula.

use forl_basis::ComponentIx;
use forl_types::{SpeciesToken, UnitCardRef};
use std::collections::BTreeMap;

/// Fixed formula in strictly increasing atomic-number order. Each tuple is
/// (atomic number, positive count of atoms per molecule).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormulaColumn {
    pub component: ComponentIx,
    pub species: SpeciesToken,
    pub atoms: Box<[(u8, u16)]>,
}

/// Signed integer coefficients in the same order as the formula columns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionColumn {
    pub index: u32,
    pub coefficients: Box<[i32]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReactionExtent(pub i64);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReactionError {
    InvalidLayout,
    InvalidFormula(ComponentIx),
    ConflictingFormula { first: ComponentIx, conflicting: ComponentIx },
    InvalidReaction(u32),
    /// Refusal 102, reaction_matrix_not_conserving.
    NonConserving { reaction: u32, atomic_number: u8, residual: i128 },
    InventoryMismatch,
    ExtentMismatch,
    NegativeInventory(ComponentIx),
    AmountOutOfRange(ComponentIx),
}

impl ReactionError {
    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::NonConserving { .. } => Some("reaction_matrix_not_conserving"),
            _ => None,
        }
    }
}

/// An immutable admitted card. Construction verifies A·N independently
/// for each reaction. Execution checks the final coupled state atomically.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoichMatrix {
    card: UnitCardRef,
    species: Box<[FormulaColumn]>,
    reactions: Box<[ReactionColumn]>,
}

fn check_formulas(species: &[FormulaColumn]) -> Result<(), ReactionError> {
    let mut known_formulas = BTreeMap::new();
    for formula in species {
        if formula.atoms.is_empty()
            || formula.atoms.iter().any(|&(z, count)| !(1..=118).contains(&z) || count == 0)
            || formula.atoms.windows(2).any(|p| p[0].0 >= p[1].0)
        {
            return Err(ReactionError::InvalidFormula(formula.component));
        }
        // Multiple layout slots can carry the same species, for example
        // in different phases. Its molecular formula must agree everywhere.
        let (first, atoms) = known_formulas.entry(&formula.species)
            .or_insert((formula.component, formula.atoms.as_ref()));
        if *atoms != formula.atoms.as_ref() {
            return Err(ReactionError::ConflictingFormula {
                first: *first, conflicting: formula.component,
            });
        }
    }
    Ok(())
}

impl StoichMatrix {
    pub fn admit(
        card: UnitCardRef,
        species: Vec<FormulaColumn>,
        reactions: Vec<ReactionColumn>,
    ) -> Result<Self, ReactionError> {
        if species.is_empty() || reactions.is_empty()
            || species.windows(2).any(|p| p[0].component >= p[1].component)
            || reactions.windows(2).any(|p| p[0].index >= p[1].index)
        {
            return Err(ReactionError::InvalidLayout);
        }
        check_formulas(&species)?;
        for reaction in &reactions {
            if reaction.coefficients.len() != species.len()
                || reaction.coefficients.iter().all(|&c| c == 0)
            {
                return Err(ReactionError::InvalidReaction(reaction.index));
            }
            let mut residual = [0i128; 119];
            for (formula, &coefficient) in species.iter().zip(&reaction.coefficients) {
                for &(z, count) in &formula.atoms {
                    // Each atomic number occurs at most once per species, with
                    // at most 2^32 distinct ComponentIx. This sum fits i128.
                    residual[usize::from(z)] += i128::from(count) * i128::from(coefficient);
                }
            }
            if let Some(z) = residual.iter().position(|&v| v != 0) {
                return Err(ReactionError::NonConserving {
                    reaction: reaction.index, atomic_number: z as u8, residual: residual[z],
                });
            }
        }
        Ok(Self { card, species: species.into(), reactions: reactions.into() })
    }

    pub fn card(&self) -> &UnitCardRef {
        &self.card
    }

    pub fn species(&self) -> &[FormulaColumn] {
        &self.species
    }

    pub fn reactions(&self) -> &[ReactionColumn] {
        &self.reactions
    }

    /// Inventory and extent rows must match the admitted identifiers and order.
    /// Inputs and outputs are µmol. Extents have already been quantized by
    /// the unit model, which is responsible for its direction and kinetic bounds.
    pub fn apply(
        &self,
        feed: &[(ComponentIx, i64)],
        extents: &[(u32, ReactionExtent)],
    ) -> Result<Vec<(ComponentIx, i64)>, ReactionError> {
        if feed.len() != self.species.len()
            || feed.iter().zip(&self.species).any(|(row, s)| row.0 != s.component)
        {
            return Err(ReactionError::InventoryMismatch);
        }
        if extents.len() != self.reactions.len()
            || extents.iter().zip(&self.reactions).any(|(row, r)| row.0 != r.index)
        {
            return Err(ReactionError::ExtentMismatch);
        }
        let mut next = Vec::with_capacity(feed.len());
        for &(component, amount) in feed {
            if amount < 0 {
                return Err(ReactionError::NegativeInventory(component));
            }
            next.push(i128::from(amount));
        }
        for (reaction, &(_, ReactionExtent(extent))) in self.reactions.iter().zip(extents) {
            for (quantity, &coefficient) in next.iter_mut().zip(&reaction.coefficients) {
                // A product uses <= 95 bits. Distinct u32 reaction indices
                // bound the complete signed sum plus the original i64 feed.
                *quantity += i128::from(coefficient) * i128::from(extent);
            }
        }
        next.into_iter().zip(&self.species).map(|(quantity, species)| {
            if quantity < 0 {
                return Err(ReactionError::NegativeInventory(species.component));
            }
            let amount = i64::try_from(quantity)
                .map_err(|_| ReactionError::AmountOutOfRange(species.component))?;
            Ok((species.component, amount))
        }).collect()
    }
}
