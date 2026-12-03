//! The C0 material inventory of a process stream or a unit holdup (§13.3, §14.4).
#![forbid(unsafe_code)]

pub mod blend;
pub mod origin;
mod quality;
pub use quality::{
    ElementMassFractionCheck, ElementMassFractionLimit, ElementQualityReport, ElementQualitySpec,
    QualityError,
};
mod tbp;
pub use tbp::{TbpProjection, TbpProjectionError};
mod transfer;
pub use transfer::{SplitError, StreamSplit};

pub use forl_basis::{
    ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, RecipientWeight,
};
use forl_types::{Digest32, Encoder};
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
pub struct AtomicWeights {
    pub revision: Digest32,
    weights: [i64; 119],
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
        Ok(Self { revision, weights })
    }

    /// Bind the edition and its actual weights, including omitted entries.
    pub fn digest(&self) -> Digest32 {
        let mut record = Encoder::new();
        record.field(self.revision.as_bytes());
        for weight in self.weights {
            record.field(&weight.to_le_bytes());
        }
        Digest32::of("forl.atomic-weights.provisional.v1", &record.into_bytes())
    }

    pub fn mass_fg(&self, elements: &ElementInventory) -> Result<i128, InventoryError> {
        let mut mass = elements
            .ash_ug
            .checked_mul(1_000_000_000)
            .ok_or(InventoryError::Overflow)?;
        for (z, (&amount, &weight)) in elements.atoms_nmol.iter().zip(&self.weights).enumerate() {
            if amount == 0 {
                continue;
            }
            if weight == 0 {
                return Err(InventoryError::MissingWeight(z as u8));
            }
            let term = amount
                .checked_mul(i128::from(weight))
                .ok_or(InventoryError::Overflow)?;
            mass = mass.checked_add(term).ok_or(InventoryError::Overflow)?;
        }
        Ok(mass)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamInventory {
    layout: Digest32,
    rows: BTreeMap<ComponentIx, MaterialAmount>,
    traces: BTreeMap<TraceAccount, i64>,
}

fn slot(layout: &ComponentLayout, ix: ComponentIx) -> Result<&ComponentKind, InventoryError> {
    layout
        .slots()
        .binary_search_by_key(&ix, |(i, _)| *i)
        .map(|i| &layout.slots()[i].1)
        .map_err(|_| InventoryError::UnknownComponent(ix))
}

impl StreamInventory {
    /// Admit a sparse material inventory. Absent components have zero inventory.
    pub fn new(
        layout: &ComponentLayout,
        rows: impl IntoIterator<Item = (ComponentIx, MaterialAmount)>,
        traces: impl IntoIterator<Item = (TraceAccount, i64)>,
    ) -> Result<Self, InventoryError> {
        let mut result = Self {
            layout: layout.digest(),
            rows: BTreeMap::new(),
            traces: BTreeMap::new(),
        };
        for (ix, amount) in rows {
            let kind = slot(layout, ix)?;
            match (kind, amount) {
                (
                    ComponentKind::DefinedSpecies { .. },
                    MaterialAmount::Species { umol, carry_nmol },
                ) => {
                    if umol < 0
                        || carry_nmol.unsigned_abs() >= 1000
                        || (umol == 0 && carry_nmol < 0)
                    {
                        return Err(InventoryError::InvalidAmount(ix));
                    }
                }
                (ComponentKind::DefinedSpecies { .. }, _) | (_, MaterialAmount::Species { .. }) => {
                    return Err(InventoryError::ComponentKind(ix));
                }
                (_, MaterialAmount::Attributed { bulk_umol, ash_ug }) => {
                    if ash_ug < 0 || bulk_umol.iter().any(|&x| x < 0) {
                        return Err(InventoryError::InvalidAmount(ix));
                    }
                }
            }
            if result.rows.insert(ix, amount).is_some() {
                return Err(InventoryError::DuplicateComponent(ix));
            }
        }
        for (account, amount) in traces {
            if let TraceAccount::OrganicChlorine(ix) = account
                && !matches!(slot(layout, ix)?, ComponentKind::Pseudocomponent { .. })
            {
                return Err(InventoryError::InvalidTrace(account));
            }
            if amount < 0 || result.traces.insert(account, amount).is_some() {
                return Err(InventoryError::InvalidTrace(account));
            }
        }
        result.traces.retain(|_, v| *v != 0);
        result.rows.retain(|_, row| match row {
            MaterialAmount::Species { umol, carry_nmol } => *umol != 0 || *carry_nmol != 0,
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                *ash_ug != 0 || bulk_umol.iter().any(|&n| n != 0)
            }
        });
        Ok(result)
    }

    pub fn digest(&self) -> Digest32 {
        let mut e = Encoder::new();
        e.field(self.layout.as_bytes());
        e.field(&(self.rows.len() as u64).to_le_bytes());
        for (&ix, row) in &self.rows {
            e.field(&ix.0.to_le_bytes());
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    e.field(&[0]);
                    e.field(&umol.to_le_bytes());
                    e.field(&carry_nmol.to_le_bytes());
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    e.field(&[1]);
                    for n in bulk_umol {
                        e.field(&n.to_le_bytes());
                    }
                    e.field(&ash_ug.to_le_bytes());
                }
            }
        }
        for (&account, &nmol) in &self.traces {
            let mut trace = account.identity_fields();
            trace.field(&nmol.to_le_bytes());
            e.field(&trace.into_bytes());
        }
        Digest32::of("forl.stream-inventory.provisional.v1", &e.into_bytes())
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }
    pub fn rows(&self) -> &BTreeMap<ComponentIx, MaterialAmount> {
        &self.rows
    }
    pub fn traces(&self) -> &BTreeMap<TraceAccount, i64> {
        &self.traces
    }

    /// Material on each component's cut-rate basis, in femtograms. Include
    /// the organic chlorine carried by a component even when that trace is its
    /// only stock. Free salts and whole-stream traces have separate routings.
    pub fn cut_masses_fg(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
    ) -> Result<BTreeMap<ComponentIx, i128>, InventoryError> {
        if self.layout != layout.digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let trace_only = self.traces.keys().filter_map(|account| match account {
            TraceAccount::OrganicChlorine(ix) if !self.rows.contains_key(ix) => Some(*ix),
            _ => None,
        });
        self.rows
            .keys()
            .copied()
            .chain(trace_only)
            .map(|ix| Ok((ix, self.cut_mass_fg(layout, weights, ix)?)))
            .collect()
    }

    /// Mass of one material slot and its bound chlorine at this layout edition.
    /// A known empty slot contributes zero.
    pub fn cut_mass_fg(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        ix: ComponentIx,
    ) -> Result<i128, InventoryError> {
        if self.layout != layout.digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let mut elements = ElementInventory::default();
        if let Some(&row) = self.rows.get(&ix) {
            elements.add_row(layout, ix, row)?;
        } else {
            slot(layout, ix)?;
        }
        let trace = TraceAccount::OrganicChlorine(ix);
        if let Some(&nmol) = self.traces.get(&trace) {
            for &(z, count) in trace.formula() {
                elements.atoms_nmol[usize::from(z)] += i128::from(nmol) * i128::from(count);
            }
        }
        weights.mass_fg(&elements)
    }

    /// Derive atoms independently of a unit kernel's asserted totals.
    pub fn elements(&self, layout: &ComponentLayout) -> Result<ElementInventory, InventoryError> {
        if layout.digest() != self.layout {
            return Err(InventoryError::LayoutMismatch);
        }
        let mut totals = ElementInventory::default();
        // There are at most 2^32 distinct component indices. Even summing i64::MAX
        // µmol × 1000 × u16::MAX over all of them uses fewer than 122 signed bits.
        for (&ix, &amount) in &self.rows {
            totals.add_row(layout, ix, amount)?;
        }
        for (&account, &nmol) in &self.traces {
            for &(z, count) in account.formula() {
                totals.atoms_nmol[usize::from(z)] += i128::from(nmol) * i128::from(count);
            }
        }
        Ok(totals)
    }
}

pub mod energy;
