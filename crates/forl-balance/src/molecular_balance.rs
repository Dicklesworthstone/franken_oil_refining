//! Replay the molecular balance independently of a unit's product calculation (§13.3).
use crate::attributed_reaction::{AttributedReactionCard, AttributedReactionError};
use crate::closure::{AuditError, MaterialClosure, StepMaterials, audit_material_step};
use crate::trace::{TraceReaction, TraceReactionError};
use crate::{ReactionError, ReactionExtent, StoichMatrix};
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::{AtomicWeights, BULK_ELEMENTS, MaterialAmount, TraceAccount};
use forl_types::{Digest32, DigestEncoder, SimTimeNs, UnitCardRef, UnitId};
use std::collections::BTreeMap;

/// Declare the whole-µmol and trace-nmol extents governing this unit step.
pub enum MolecularModel<'a> {
    /// Every C0 account retains its identity across the complete unit boundary.
    Transfer,
    AttributedReactions {
        card: &'a AttributedReactionCard,
        extents: &'a [(u32, ReactionExtent)],
    },
    Reactions {
        matrix: &'a StoichMatrix,
        extents: &'a [(u32, ReactionExtent)],
    },
    TraceReactions {
        extents_nmol: &'a [(TraceReaction, i64)],
    },
    CoupledReactions {
        matrix: &'a StoichMatrix,
        extents: &'a [(u32, ReactionExtent)],
        trace_extents_nmol: &'a [(TraceReaction, i64)],
    },
}

#[derive(Debug, Eq, PartialEq)]
pub enum MolecularAuditError {
    Material(AuditError),
    Reaction(ReactionError),
    Attributed(AttributedReactionError),
    Trace(TraceReactionError),
    CardMismatch,
    Overflow,
    /// Measured net production minus the card's predicted production.
    SpeciesResidual {
        component: ComponentIx,
        nmol: i128,
    },
    /// An attributed element moved between component accounts without an
    /// admitted attributed reaction. Global element closure cannot detect this.
    AttributedElementResidual {
        component: ComponentIx,
        atomic_number: u8,
        umol: i128,
    },
    AttributedAshResidual {
        component: ComponentIx,
        micrograms: i128,
    },
    TraceResidual {
        account: TraceAccount,
        nmol: i128,
    },
}

impl MolecularAuditError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Material(error) => error.refusal_code(),
            Self::Reaction(error) => error.refusal_code(),
            Self::Attributed(error) => error.refusal_code(),
            Self::Trace(error) => error.refusal_code(),
            Self::SpeciesResidual { .. }
            | Self::AttributedElementResidual { .. }
            | Self::TraceResidual { .. }
            | Self::Overflow => Some(102),
            Self::AttributedAshResidual { .. } => Some(101),
            Self::CardMismatch => None,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct MolecularClosure {
    pub material: MaterialClosure,
    pub digest: Digest32,
}

fn add<K: Ord>(
    net: &mut BTreeMap<K, i128>,
    key: K,
    amount: i128,
) -> Result<(), MolecularAuditError> {
    let quantity = net.entry(key).or_default();
    *quantity = quantity
        .checked_add(amount)
        .ok_or(MolecularAuditError::Overflow)?;
    Ok(())
}

/// Audit every species, attributed element/ash account and trace across ports,
/// holdup and declared sinks. Only the explicit attributed-reaction model may
/// change attributed component accounts; species and trace matrices cannot.
/// Signed molecular carries enter at nmol grain alongside whole-species and trace extents.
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
    let material =
        audit_material_step(unit, step, card, layout, weights, materials).map_err(Material)?;
    let mut net = BTreeMap::new();
    let mut traces = BTreeMap::new();
    // Of each cut the seven bulk elements in their fixed order, then the ash.
    let mut attributed = BTreeMap::<ComponentIx, [i128; 8]>::new();
    // Its independent replay below already checks every actual account against
    // the admitted coordinates. Other models declare no attributed changes.
    let preserve_attributed = !matches!(&model, MolecularModel::AttributedReactions { .. });
    for (streams, sign) in [
        (materials.inflows, -1),
        (materials.outflows, 1),
        (materials.holdup_before, -1),
        (materials.holdup_after, 1),
        (materials.sinks, 1),
    ] {
        for stream in streams {
            for (&account, &nmol) in stream.traces() {
                add(&mut traces, account, sign * i128::from(nmol))?;
            }
            for (&component, amount) in stream.rows() {
                match amount {
                    MaterialAmount::Species { umol, carry_nmol } => {
                        let nmol = 1000 * i128::from(*umol) + i128::from(*carry_nmol);
                        add(&mut net, component, sign * nmol)?;
                    }
                    MaterialAmount::Attributed { bulk_umol, ash_ug } if preserve_attributed => {
                        let accounts = attributed.entry(component).or_default();
                        for (account, &amount) in
                            accounts.iter_mut().zip(bulk_umol.iter().chain([ash_ug]))
                        {
                            *account = account
                                .checked_add(sign * i128::from(amount))
                                .ok_or(Overflow)?;
                        }
                    }
                    MaterialAmount::Attributed { .. } => {}
                }
            }
        }
    }
    let mut receipt = DigestEncoder::new("forl.molecular-closure.provisional.v2");
    receipt.field(material.digest.as_bytes());
    let (whole_reactions, trace_extents): (_, &[(TraceReaction, i64)]) = match model {
        MolecularModel::Transfer => (None, &[]),
        MolecularModel::AttributedReactions {
            card: attributed,
            extents,
        } => {
            if attributed.card() != card {
                return Err(CardMismatch);
            }
            let replay = attributed
                .audit_materials(layout, materials, extents)
                .map_err(Attributed)?;
            receipt.field(b"attributed-reactions-v1");
            receipt.field(replay.digest().as_bytes());
            return Ok(MolecularClosure {
                material,
                digest: receipt.digest(),
            });
        }
        MolecularModel::Reactions { matrix, extents } => (Some((matrix, extents)), &[]),
        MolecularModel::TraceReactions { extents_nmol } => (None, extents_nmol),
        MolecularModel::CoupledReactions {
            matrix,
            extents,
            trace_extents_nmol,
        } => (Some((matrix, extents)), trace_extents_nmol),
    };
    if let Some((matrix, extents)) = whole_reactions {
        if matrix.layout_digest() != Some(layout.digest()) {
            return Err(Reaction(ReactionError::LayoutMismatch));
        }
        if matrix.card() != card {
            return Err(CardMismatch);
        }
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
    } else {
        receipt.field(b"transfer");
    }
    receipt.field(b"trace-stoichiometry-v1");
    receipt.field(&(trace_extents.len() as u64).to_le_bytes());
    for &(reaction, extent) in trace_extents {
        if extent < 0 {
            return Err(Trace(TraceReactionError::NegativeExtent));
        }
        let column = reaction.column(layout).map_err(Trace)?;
        receipt.field(column.tag);
        receipt.field(&extent.to_le_bytes());
        if let Some((component, coeff)) = column.bulk {
            receipt.field(&component.0.to_le_bytes());
            add(&mut net, component, -i128::from(coeff) * i128::from(extent))?;
        }
        for &(account, coeff) in column.traces {
            add(
                &mut traces,
                account,
                -i128::from(coeff) * i128::from(extent),
            )?;
        }
    }
    if let Some((component, nmol)) = net.into_iter().find(|(_, n)| *n != 0) {
        return Err(SpeciesResidual { component, nmol });
    }
    if let Some((account, nmol)) = traces.into_iter().find(|(_, n)| *n != 0) {
        return Err(TraceResidual { account, nmol });
    }
    for (&component, accounts) in &attributed {
        let moved = BULK_ELEMENTS.into_iter().zip(accounts);
        // Of several elements the refusal names the lightest.
        if let Some((atomic_number, &umol)) = moved.filter(|(_, n)| **n != 0).min() {
            return Err(AttributedElementResidual {
                component,
                atomic_number,
                umol,
            });
        }
    }
    if let Some((component, accounts)) = attributed.into_iter().find(|(_, n)| n[7] != 0) {
        return Err(AttributedAshResidual {
            component,
            micrograms: accounts[7],
        });
    }
    Ok(MolecularClosure {
        material,
        digest: receipt.digest(),
    })
}
