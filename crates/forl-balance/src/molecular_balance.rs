//! Replay the molecular balance independently of a unit's product calculation (§13.3).
use crate::closure::{audit_material_step, AuditError, MaterialClosure, StepMaterials};
use crate::{ReactionError, ReactionExtent, StoichMatrix};
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::{AtomicWeights, MaterialAmount};
use forl_types::{Digest32, Encoder, SimTimeNs, UnitCardRef, UnitId};
use std::collections::BTreeMap;

/// Use this model for transfers or unit cards whose molecular changes come from
/// whole-µmol stoichiometric extents. Trace chemistry has its own nmol extents.
pub enum MolecularModel<'a> {
    Transfer,
    Reactions { matrix: &'a StoichMatrix, extents: &'a [(u32, ReactionExtent)] },
}

#[derive(Debug, Eq, PartialEq)]
pub enum MolecularAuditError {
    Material(AuditError),
    Reaction(ReactionError),
    CardMismatch,
    Overflow,
    /// Measured net production minus the card's predicted production.
    SpeciesResidual { component: ComponentIx, nmol: i128 },
}

#[derive(Debug, Eq, PartialEq)]
pub struct MolecularClosure {
    pub material: MaterialClosure,
    pub digest: Digest32,
}

fn add(
    net: &mut BTreeMap<ComponentIx, i128>, component: ComponentIx, nmol: i128,
) -> Result<(), MolecularAuditError> {
    let quantity = net.entry(component).or_default();
    *quantity = quantity.checked_add(nmol).ok_or(MolecularAuditError::Overflow)?;
    Ok(())
}

/// Check every defined species across ports, holdup and declared sinks. Atom
/// closure alone would accept an undeclared isomerization or a phase-slot swap.
pub fn audit_molecular_step(
    unit: &UnitId,
    step: SimTimeNs,
    card: &UnitCardRef,
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    materials: &StepMaterials<'_>,
    model: MolecularModel<'_>,
) -> Result<MolecularClosure, MolecularAuditError> {
    use MolecularAuditError::*;
    let material = audit_material_step(unit, step, card, layout, weights, materials).map_err(Material)?;
    let mut net = BTreeMap::new();
    for (streams, sign) in [
        (materials.inflows, -1), (materials.outflows, 1), (materials.holdup_before, -1),
        (materials.holdup_after, 1), (materials.sinks, 1),
    ] {
        for stream in streams {
            for (&component, amount) in stream.rows() {
                if let MaterialAmount::Species { umol, carry_nmol } = amount {
                    let nmol = 1000 * i128::from(*umol) + i128::from(*carry_nmol);
                    add(&mut net, component, sign * nmol)?;
                }
            }
        }
    }
    let mut receipt = Encoder::new();
    receipt.field(material.digest.as_bytes());
    match model {
        MolecularModel::Transfer => receipt.field(b"transfer"),
        MolecularModel::Reactions { matrix, extents } => {
            if matrix.layout_digest() != Some(layout.digest()) { return Err(Reaction(ReactionError::LayoutMismatch)); }
            if matrix.card() != card { return Err(CardMismatch); }
            matrix.validate_extents(extents).map_err(Reaction)?;
            receipt.field(b"reactions");
            receipt.field(&(matrix.species().len() as u64).to_le_bytes());
            for formula in matrix.species() {
                receipt.field(&formula.component.0.to_le_bytes());
            }
            for (column, &(index, ReactionExtent(extent))) in matrix.reactions().iter().zip(extents) {
                receipt.field(&index.to_le_bytes());
                receipt.field(&extent.to_le_bytes());
                for (formula, &coefficient) in matrix.species().iter().zip(&column.coefficients) {
                    receipt.field(&coefficient.to_le_bytes());
                    let change_nmol = i128::from(coefficient) * i128::from(extent) * 1000;
                    add(&mut net, formula.component, -change_nmol)?;
                }
            }
        }
    }
    if let Some((component, nmol)) = net.into_iter().find(|(_, n)| *n != 0) {
        return Err(SpeciesResidual { component, nmol });
    }
    Ok(MolecularClosure {
        material, digest: Digest32::of("forl.molecular-closure.provisional.v1", &receipt.into_bytes()),
    })
}
