//! Independent elemental closure for streams, unit holdup and declared sinks (§13.3).
use crate::{ReactionError, ReactionExtent, StoichMatrix};
use forl_basis::ComponentLayout;
use forl_stream::{
    AtomicWeights, ElementInventory, InventoryError, MaterialAmount, StreamInventory,
};
use forl_types::{Digest32, DigestEncoder, SimTimeNs, UnitCardRef, UnitId};

#[derive(Default)]
pub struct StepMaterials<'a> {
    pub inflows: &'a [StreamInventory],
    pub outflows: &'a [StreamInventory],
    pub holdup_before: &'a [StreamInventory],
    pub holdup_after: &'a [StreamInventory],
    pub sinks: &'a [StreamInventory],
}

#[derive(Debug, Eq, PartialEq)]
pub enum AuditError {
    Inventory(InventoryError),
    ElementResidual { atomic_number: u8, nmol: i128 },
    AshResidual { micrograms: i128 },
    Overflow,
}

impl AuditError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::ElementResidual { .. }
            | Self::Overflow
            | Self::Inventory(InventoryError::Overflow) => Some(102),
            // A table without a weight that a stream needs is as wrong as an ash column that does not close.
            Self::AshResidual { .. } | Self::Inventory(InventoryError::MissingWeight(_)) => {
                Some(101)
            }
            Self::Inventory(_) => None,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct MaterialClosure {
    /// Gross mass entering at ports, excluding the opening holdup.
    pub feed_mass_fg: i128,
    pub holdup_delta: ElementInventory,
    pub digest: Digest32,
}

fn accumulate(
    net: &mut ElementInventory,
    raw: &ElementInventory,
    sign: i128,
) -> Result<(), AuditError> {
    // Projected stream quantities are nonnegative. Both signed directions fit i128.
    for (total, &amount) in net.atoms_nmol.iter_mut().zip(&raw.atoms_nmol) {
        *total = total
            .checked_add(sign * amount)
            .ok_or(AuditError::Overflow)?;
    }
    net.ash_ug = net
        .ash_ug
        .checked_add(sign * raw.ash_ug)
        .ok_or(AuditError::Overflow)?;
    Ok(())
}

/// Recompute atoms from each physical stream and the layout's formula columns.
/// Only a closed step produces a receipt. Its digest binds each material to its role.
pub fn audit_material_step(
    unit: &UnitId,
    step: SimTimeNs,
    card: &UnitCardRef,
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    materials: &StepMaterials<'_>,
) -> Result<MaterialClosure, AuditError> {
    let mut net = ElementInventory::default();
    let mut holdup_delta = ElementInventory::default();
    let mut feed_mass_fg = 0i128;
    let mut record = DigestEncoder::new("forl.material-closure.provisional.v1");
    record.field(unit.as_str().as_bytes());
    record.field(&step.0.to_le_bytes());
    record.field(&card.encode());
    record.field(layout.digest().as_bytes());
    record.field(weights.digest().as_bytes());
    for (role, group, sign) in [
        (0u8, materials.inflows, 1),
        (1, materials.outflows, -1),
        (2, materials.holdup_before, 1),
        (3, materials.holdup_after, -1),
        (4, materials.sinks, -1),
    ] {
        record.field(&[role]);
        record.field(&(group.len() as u64).to_le_bytes());
        for inventory in group {
            let atoms = inventory.elements(layout).map_err(AuditError::Inventory)?;
            let mass = weights.mass_fg(&atoms).map_err(AuditError::Inventory)?;
            if role == 0 {
                feed_mass_fg = feed_mass_fg.checked_add(mass).ok_or(AuditError::Overflow)?;
            }
            if role == 2 || role == 3 {
                accumulate(&mut holdup_delta, &atoms, -sign)?;
            }
            accumulate(&mut net, &atoms, sign)?;
            record.field(inventory.digest().as_bytes());
        }
    }
    if let Some(z) = net.atoms_nmol.iter().position(|&n| n != 0) {
        return Err(AuditError::ElementResidual {
            atomic_number: z as u8,
            nmol: net.atoms_nmol[z],
        });
    }
    if net.ash_ug != 0 {
        return Err(AuditError::AshResidual {
            micrograms: net.ash_ug,
        });
    }
    Ok(MaterialClosure {
        feed_mass_fg,
        holdup_delta,
        digest: record.digest(),
    })
}

#[derive(Debug, Eq, PartialEq)]
pub enum StreamReactionError {
    Reaction(ReactionError),
    Inventory(InventoryError),
}

impl StoichMatrix {
    /// Preserve all unaffected material, including signed sub-µmol carries.
    pub fn apply_to_stream(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        extents: &[(u32, ReactionExtent)],
    ) -> Result<StreamInventory, StreamReactionError> {
        use StreamReactionError::*;
        if feed.layout_digest() != layout.digest() || self.layout_digest() != Some(layout.digest())
        {
            return Err(Reaction(ReactionError::LayoutMismatch));
        }
        let mut active = Vec::with_capacity(self.species().len());
        for species in self.species() {
            let ix = species.component;
            let whole = match feed.rows().get(&ix) {
                None => 0,
                Some(MaterialAmount::Species { umol, .. }) => *umol,
                _ => return Err(Inventory(InventoryError::ComponentKind(ix))),
            };
            active.push((ix, whole));
        }
        let product = self
            .apply_in_layout(layout, &active, extents)
            .map_err(Reaction)?;
        let mut rows = feed.rows().to_map();
        for (ix, umol) in product {
            let carry_nmol = match rows.get(&ix) {
                Some(MaterialAmount::Species { carry_nmol, .. }) => *carry_nmol,
                _ => 0,
            };
            rows.insert(ix, MaterialAmount::Species { umol, carry_nmol });
        }
        StreamInventory::new(layout, rows, feed.traces().iter().map(|(&k, &v)| (k, v)))
            .map_err(Inventory)
    }
}
