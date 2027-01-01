//! The C0 material inventory of a process stream or a unit holdup (§13.3, §14.4).
#![forbid(unsafe_code)]

pub mod blend;
mod inventory;
mod molecules;
pub mod origin;
pub use inventory::StreamInventory;
pub use molecules::MoleculeError;
mod quality;
pub use quality::{
    ElementMassFractionCheck, ElementMassFractionLimit, ElementQualityReport, ElementQualitySpec,
    QualityError,
};
mod rows;
pub use rows::{StreamRows, StreamRowsIter};
mod structure;
pub use structure::{StructureError, acid_umol};
mod tbp;
pub use tbp::{TbpProjection, TbpProjectionError};
mod transfer;
pub use transfer::{SplitError, StreamSplit};

use forl_basis::cut::ElementWeights;
pub use forl_basis::{
    ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, RecipientWeight,
};
use forl_types::{Digest32, DigestEncoder, Encoder, Fields};
use std::collections::BTreeMap;

/// Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium, in that order.
pub const BULK_ELEMENTS: [u8; 7] = [6, 1, 16, 7, 8, 28, 23];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialAmount {
    /// Defined species, in whole µmol with a signed sub-µmol remainder.
    Species { umol: i64, carry_nmol: i16 },
    /// Pseudocomponent, attributed lump or unresolved material.
    Attributed { bulk_umol: [i64; 7], ash_ug: i64 },
}

/// Trace and salt amounts are counted in nmol of the specified formula.
#[derive(Clone, Copy, Debug, Ord, PartialOrd, Eq, PartialEq)]
pub enum TraceAccount {
    OrganicChlorine(ComponentIx),
    HydrogenChloride,
    Mercury,
    Arsenic,
    Silicon,
    Sodium,
    Iron,
    SodiumChloride,
    MagnesiumChloride,
    CalciumChloride,
    SodiumHydroxide,
    MagnesiumHydroxide,
    CalciumHydroxide,
    AmmoniumChloride,
}

impl TraceAccount {
    fn identity_fields(self) -> Encoder {
        let mut trace = Encoder::new();
        if let Self::OrganicChlorine(ix) = self {
            trace.field(&ix.0.to_le_bytes());
        } else {
            trace.field(&[]);
        }
        for &(z, count) in self.formula() {
            trace.field(&[z]);
            trace.field(&count.to_le_bytes());
        }
        trace
    }

    fn formula(self) -> &'static [(u8, u16)] {
        match self {
            Self::OrganicChlorine(_) => &[(17, 1)],
            Self::HydrogenChloride => &[(1, 1), (17, 1)],
            Self::Mercury => &[(80, 1)],
            Self::Arsenic => &[(33, 1)],
            Self::Silicon => &[(14, 1)],
            Self::Sodium => &[(11, 1)],
            Self::Iron => &[(26, 1)],
            Self::SodiumChloride => &[(11, 1), (17, 1)],
            Self::MagnesiumChloride => &[(12, 1), (17, 2)],
            Self::CalciumChloride => &[(20, 1), (17, 2)],
            Self::SodiumHydroxide => &[(11, 1), (8, 1), (1, 1)],
            Self::MagnesiumHydroxide => &[(12, 1), (8, 2), (1, 2)],
            Self::CalciumHydroxide => &[(20, 1), (8, 2), (1, 2)],
            Self::AmmoniumChloride => &[(7, 1), (1, 4), (17, 1)],
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum InventoryError {
    LayoutMismatch,
    UnknownComponent(ComponentIx),
    ComponentKind(ComponentIx),
    DuplicateComponent(ComponentIx),
    InvalidAmount(ComponentIx),
    InvalidTrace(TraceAccount),
    MissingWeight(u8),
    InvalidWeight(u8),
    Overflow,
}

impl InventoryError {
    /// An amount that leaves its range is never cut off: 102 `element_closure`. The others are mistakes of the caller.
    pub fn refusal_code(&self) -> Option<u16> {
        matches!(self, Self::Overflow).then_some(102)
    }
}

/// All present chemical elements are counted in nmol of atoms. Ash remains in µg.
/// Species identities and phase are deliberately absent from this conserved projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ElementInventory {
    pub atoms_nmol: [i128; 119],
    pub ash_ug: i128,
}

impl Default for ElementInventory {
    fn default() -> Self {
        Self {
            atoms_nmol: [0; 119],
            ash_ug: 0,
        }
    }
}

impl ElementInventory {
    fn add_row(
        &mut self,
        layout: &ComponentLayout,
        ix: ComponentIx,
        amount: MaterialAmount,
    ) -> Result<(), InventoryError> {
        match amount {
            MaterialAmount::Species { umol, carry_nmol } => {
                let ComponentKind::DefinedSpecies { atoms, .. } = slot(layout, ix)? else {
                    return Err(InventoryError::ComponentKind(ix));
                };
                let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                for &(z, count) in atoms.iter() {
                    self.atoms_nmol[usize::from(z)] += nmol * i128::from(count);
                }
            }
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                for (z, value) in BULK_ELEMENTS.into_iter().zip(bulk_umol) {
                    self.atoms_nmol[usize::from(z)] += i128::from(value) * 1000;
                }
                self.ash_ug += i128::from(ash_ug);
            }
        }
        Ok(())
    }
}

/// The caller provides the weights for its pinned edition, in femtograms per nmol.
/// They carry their digest, so nobody can change them later:
///
/// ```compile_fail,E0616
/// fn relabel(weights: &mut forl_stream::AtomicWeights, other: forl_types::Digest32) {
///     weights.revision = other;
/// }
/// ```
pub struct AtomicWeights {
    revision: Digest32,
    weights: [i64; 119],
    /// Made with the value. Nothing can change what it covers.
    digest: Digest32,
}

impl AtomicWeights {
    pub fn new(revision: Digest32, values: &[(u8, i64)]) -> Result<Self, InventoryError> {
        let mut weights = [0; 119];
        for &(z, weight) in values {
            if !(1..=118).contains(&z) || weight <= 0 || weights[usize::from(z)] != 0 {
                return Err(InventoryError::InvalidWeight(z));
            }
            weights[usize::from(z)] = weight;
        }
        let mut record = Encoder::new();
        record.field(revision.as_bytes());
        for weight in weights {
            record.field(&weight.to_le_bytes());
        }
        Ok(Self {
            revision,
            weights,
            digest: Digest32::of("forl.atomic-weights.provisional.v1", &record.into_bytes()),
        })
    }

    /// The edition that the weights were taken from.
    pub fn revision(&self) -> Digest32 {
        self.revision
    }

    /// Binds the edition and its actual weights, including omitted entries.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// The weights of the elements that a cut is made of.
    fn of_a_cut(&self) -> Result<ElementWeights, InventoryError> {
        let mut weights = [0; 7];
        for (weight, z) in weights.iter_mut().zip(BULK_ELEMENTS) {
            *weight = self.weights[usize::from(z)];
            if *weight == 0 {
                return Err(InventoryError::MissingWeight(z));
            }
        }
        Ok(ElementWeights(weights))
    }

    pub fn mass_fg(&self, elements: &ElementInventory) -> Result<i128, InventoryError> {
        self.mass_of(
            elements.ash_ug,
            (0..).zip(elements.atoms_nmol.iter().copied()),
        )
    }

    /// The mass of ash and of these atoms in nmol. They come in the order of their atomic numbers: if several of them have
    /// no weight, the refusal names the first.
    fn mass_of(
        &self,
        ash_ug: i128,
        atoms_nmol: impl IntoIterator<Item = (u8, i128)>,
    ) -> Result<i128, InventoryError> {
        let mut mass = ash_ug
            .checked_mul(1_000_000_000)
            .ok_or(InventoryError::Overflow)?;
        for (z, amount) in atoms_nmol {
            if amount == 0 {
                continue;
            }
            let weight = self.weights[usize::from(z)];
            if weight == 0 {
                return Err(InventoryError::MissingWeight(z));
            }
            let term = amount
                .checked_mul(i128::from(weight))
                .ok_or(InventoryError::Overflow)?;
            mass = mass.checked_add(term).ok_or(InventoryError::Overflow)?;
        }
        Ok(mass)
    }
}

fn slot(layout: &ComponentLayout, ix: ComponentIx) -> Result<&ComponentKind, InventoryError> {
    layout
        .slots()
        .binary_search_by_key(&ix, |(i, _)| *i)
        .map(|i| &layout.slots()[i].1)
        .map_err(|_| InventoryError::UnknownComponent(ix))
}

pub mod energy;
