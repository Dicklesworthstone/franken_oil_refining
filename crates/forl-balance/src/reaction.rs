//! Admit and apply defined-species reaction cards (§13.3, FE-35).
//! Formula columns are supplied from a fixed-formula layout. Attributed
//! lumps and boiling-range bins do not furnish a defined-species formula.

pub use forl_basis::FormulaColumn;
use forl_basis::{ComponentIx, ComponentLayout, LayoutError};
use forl_types::{Digest32, Encoder, UnitCardRef};

/// Signed integer coefficients in the same order as the formula columns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionColumn {
    pub index: u32,
    pub coefficients: Box<[i32]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReactionExtent(pub i64);

/// The elements that one turnover of a reaction makes or loses, by atomic number, and how many atoms of each. Every other
/// element balances.
pub type Residual = Box<[(u8, i128)]>;

/// A·N for one reaction, over all that takes part in it: molecules with their formulas, and the atoms of a cut, a lump or a
/// holdup one by one. Every reaction card is judged by this and by nothing that the card says of itself.
pub(crate) fn residual<'a>(parts: impl IntoIterator<Item = (&'a [(u8, u16)], i32)>) -> Residual {
    let mut made = [0i128; 119];
    for (atoms, coefficient) in parts {
        for &(z, count) in atoms {
            // Each term takes 48 bits, and there are at most 2^39 coordinates.
            made[usize::from(z)] += i128::from(count) * i128::from(coefficient);
        }
    }
    (0..).zip(made).filter(|(_, atoms)| *atoms != 0).collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReactionError {
    InvalidLayout,
    InvalidFormula(ComponentIx),
    ConflictingFormula {
        first: ComponentIx,
        conflicting: ComponentIx,
    },
    InvalidReaction(u32),
    /// Refusal 102, reaction_matrix_not_conserving.
    NonConserving {
        reaction: u32,
        residual: Residual,
    },
    LayoutBinding(LayoutError),
    LayoutRequired,
    LayoutMismatch,
    InventoryMismatch,
    ExtentMismatch,
    NegativeInventory(ComponentIx),
    AmountOutOfRange(ComponentIx),
}

impl ReactionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::NonConserving { .. } => Some(102),
            Self::NegativeInventory(_) => Some(105),
            Self::LayoutBinding(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::NonConserving { .. } => Some("reaction_matrix_not_conserving"),
            Self::NegativeInventory(_) => Some("extent_drives_species_negative"),
            Self::LayoutBinding(error) => error.subcase(),
            _ => None,
        }
    }
}

/// An immutable admitted card. Construction verifies A·N independently
/// for each reaction. Execution checks the final coupled state atomically.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoichMatrix {
    card: UnitCardRef,
    layout: Option<Digest32>,
    species: Box<[FormulaColumn]>,
    reactions: Box<[ReactionColumn]>,
}

impl From<LayoutError> for ReactionError {
    fn from(error: LayoutError) -> Self {
        match error {
            LayoutError::InvalidFormula(ix) => Self::InvalidFormula(ix),
            LayoutError::ConflictingFormula { first, conflicting } => {
                Self::ConflictingFormula { first, conflicting }
            }
            other => Self::LayoutBinding(other),
        }
    }
}

impl StoichMatrix {
    /// Admit a standalone fixed-formula card. This path asserts no identity
    /// or molecular binding for a named material layout.
    pub fn admit(
        card: UnitCardRef,
        species: Vec<FormulaColumn>,
        reactions: Vec<ReactionColumn>,
    ) -> Result<Self, ReactionError> {
        FormulaColumn::validate_all(&species)?;
        Self::admit_selected(card, None, species, reactions)
    }

    /// A layout-bound card receives only component indices. Its molecular
    /// identities and atom counts come exclusively from the admitted layout.
    pub fn admit_in_layout(
        card: UnitCardRef,
        layout: &ComponentLayout,
        components: &[ComponentIx],
        reactions: Vec<ReactionColumn>,
    ) -> Result<Self, ReactionError> {
        let species = components
            .iter()
            .map(|&ix| layout.bind_species(ix))
            .collect::<Result<Vec<_>, _>>()?;
        Self::admit_selected(card, Some(layout.digest()), species, reactions)
    }

    fn admit_selected(
        card: UnitCardRef,
        layout: Option<Digest32>,
        species: Vec<FormulaColumn>,
        reactions: Vec<ReactionColumn>,
    ) -> Result<Self, ReactionError> {
        if species.is_empty()
            || reactions.is_empty()
            || species.windows(2).any(|p| p[0].component >= p[1].component)
            || reactions.windows(2).any(|p| p[0].index >= p[1].index)
        {
            return Err(ReactionError::InvalidLayout);
        }
        for reaction in &reactions {
            if reaction.coefficients.len() != species.len()
                || reaction.coefficients.iter().all(|&c| c == 0)
            {
                return Err(ReactionError::InvalidReaction(reaction.index));
            }
            let atoms = species.iter().map(|formula| &formula.atoms[..]);
            let residual = residual(atoms.zip(reaction.coefficients.iter().copied()));
            if !residual.is_empty() {
                let reaction = reaction.index;
                return Err(ReactionError::NonConserving { reaction, residual });
            }
        }
        Ok(Self {
            card,
            layout,
            species: species.into(),
            reactions: reactions.into(),
        })
    }

    pub fn layout_digest(&self) -> Option<Digest32> {
        self.layout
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

    /// The digest of the balance, worked out anew: the card, each molecule with its atoms, what a turnover of each reaction takes and makes, and the
    /// elements of which it leaves atoms over. Those are none, and whoever has the card and the formulas can find that again.
    pub fn proof(&self) -> Digest32 {
        let mut body = Encoder::new();
        body.field(&self.card.encode());
        body.field(&(self.species.len() as u64).to_le_bytes());
        for formula in &self.species {
            body.field(formula.species.as_str().as_bytes());
            body.field(&(formula.atoms.len() as u64).to_le_bytes());
            for (z, count) in &formula.atoms {
                body.field(&[*z]);
                body.field(&count.to_le_bytes());
            }
        }
        for reaction in &self.reactions {
            body.field(&reaction.index.to_le_bytes());
            for coefficient in &reaction.coefficients {
                body.field(&coefficient.to_le_bytes());
            }
            let atoms = self.species.iter().map(|formula| &formula.atoms[..]);
            let left = residual(atoms.zip(reaction.coefficients.iter().copied()));
            body.field(&(left.len() as u64).to_le_bytes());
        }
        Digest32::of("forl.conservation-proof.v1", &body.into_bytes())
    }

    /// Inventory and extent rows must match the admitted identifiers and order.
    /// Inputs and outputs are µmol. Extents have already been quantized by
    /// the unit model, which is responsible for its direction and kinetic bounds.
    pub fn apply(
        &self,
        feed: &[(ComponentIx, i64)],
        extents: &[(u32, ReactionExtent)],
    ) -> Result<Vec<(ComponentIx, i64)>, ReactionError> {
        if self.layout.is_some() {
            return Err(ReactionError::LayoutRequired);
        }
        self.apply_extents(feed, extents)
    }

    /// The supplied inventory layout must be the one the card admitted.
    pub fn apply_in_layout(
        &self,
        layout: &ComponentLayout,
        feed: &[(ComponentIx, i64)],
        extents: &[(u32, ReactionExtent)],
    ) -> Result<Vec<(ComponentIx, i64)>, ReactionError> {
        if self.layout != Some(layout.digest()) {
            return Err(ReactionError::LayoutMismatch);
        }
        self.apply_extents(feed, extents)
    }

    pub(crate) fn validate_extents(
        &self,
        extents: &[(u32, ReactionExtent)],
    ) -> Result<(), ReactionError> {
        if extents.len() != self.reactions.len()
            || extents
                .iter()
                .zip(&self.reactions)
                .any(|(row, r)| row.0 != r.index)
        {
            return Err(ReactionError::ExtentMismatch);
        }
        Ok(())
    }

    fn apply_extents(
        &self,
        feed: &[(ComponentIx, i64)],
        extents: &[(u32, ReactionExtent)],
    ) -> Result<Vec<(ComponentIx, i64)>, ReactionError> {
        if feed.len() != self.species.len()
            || feed
                .iter()
                .zip(&self.species)
                .any(|(row, s)| row.0 != s.component)
        {
            return Err(ReactionError::InventoryMismatch);
        }
        self.validate_extents(extents)?;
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
        next.into_iter()
            .zip(&self.species)
            .map(|(quantity, species)| {
                if quantity < 0 {
                    return Err(ReactionError::NegativeInventory(species.component));
                }
                let amount = i64::try_from(quantity)
                    .map_err(|_| ReactionError::AmountOutOfRange(species.component))?;
                Ok((species.component, amount))
            })
            .collect()
    }
}
