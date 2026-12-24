use super::{
    AttributedReactionCard, AttributedReactionError, AttributedReactionReceipt, ReactionCoordinate,
    bulk_index,
};
use crate::ReactionExtent;
use crate::closure::StepMaterials;
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::{BULK_ELEMENTS, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::DigestEncoder;
use std::collections::BTreeMap;

impl AttributedReactionCard {
    /// Independently replay Nξ against actual port, holdup and sink inventories.
    /// Every undeclared species, attributed atom, ash and trace account must
    /// remain unchanged in aggregate. Atoms are projected again from the layout
    /// and checked independently of the coordinate replay.
    pub fn audit_materials(
        &self,
        layout: &ComponentLayout,
        materials: &StepMaterials<'_>,
        extents: &[(u32, ReactionExtent)],
    ) -> Result<AttributedReactionReceipt, AttributedReactionError> {
        use AttributedReactionError::*;
        if layout.digest() != self.layout {
            return Err(LayoutMismatch);
        }
        let changes = self.changes(extents)?;
        let mut net = Net::default();
        let mut atoms = [0i128; 119];
        let mut record = DigestEncoder::new("forl.attributed-reaction-replay.provisional.v1");
        record.field(self.digest.as_bytes());
        for (&coordinate, &change) in self.coordinates.iter().zip(&changes) {
            let grain = if matches!(coordinate, ReactionCoordinate::Species(_)) {
                1000
            } else {
                1
            };
            let expected = change.checked_mul(grain).ok_or(Overflow)?;
            let account = match coordinate {
                ReactionCoordinate::Species(ix) => net.species.entry(ix).or_default(),
                ReactionCoordinate::AttributedElement {
                    component,
                    atomic_number,
                } => {
                    let column = bulk_index(atomic_number).ok_or(UnsupportedElement(coordinate))?;
                    &mut net.attributed.entry(component).or_default()[column]
                }
            };
            add(account, expected.checked_neg().ok_or(Overflow)?)?;
        }
        for &(index, ReactionExtent(extent)) in extents {
            record.field(&index.to_le_bytes());
            record.field(&extent.to_le_bytes());
        }
        for (role, streams, sign) in [
            (0u8, materials.inflows, -1i128),
            (1, materials.outflows, 1),
            (2, materials.holdup_before, -1),
            (3, materials.holdup_after, 1),
            (4, materials.sinks, 1),
        ] {
            record.field(&[role]);
            record.field(&(streams.len() as u64).to_le_bytes());
            for stream in streams {
                if stream.layout_digest() != self.layout {
                    return Err(LayoutMismatch);
                }
                net.accumulate(stream, sign)?;
                let projection = stream.elements(layout).map_err(Inventory)?;
                for (sum, value) in atoms.iter_mut().zip(projection.atoms_nmol) {
                    *sum = sum.checked_add(sign * value).ok_or(Overflow)?;
                }
                record.field(stream.digest().as_bytes());
            }
        }
        if let Some(residual) = net.residual() {
            return Err(residual);
        }
        if let Some(z) = atoms.iter().position(|&n| n != 0) {
            return Err(ElementResidual {
                atomic_number: z as u8,
                nmol: atoms[z],
            });
        }
        Ok(AttributedReactionReceipt {
            digest: record.digest(),
        })
    }
}

/// What each account gained beyond the admitted reactions.
#[derive(Default)]
struct Net {
    species: BTreeMap<ComponentIx, i128>,
    /// Of each cut the seven bulk elements in their fixed order, then the ash.
    attributed: BTreeMap<ComponentIx, [i128; 8]>,
    traces: BTreeMap<TraceAccount, i128>,
}

fn add(account: &mut i128, value: i128) -> Result<(), AttributedReactionError> {
    *account = account
        .checked_add(value)
        .ok_or(AttributedReactionError::Overflow)?;
    Ok(())
}

impl Net {
    fn accumulate(
        &mut self,
        stream: &StreamInventory,
        sign: i128,
    ) -> Result<(), AttributedReactionError> {
        for (&component, &row) in stream.rows() {
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                    add(self.species.entry(component).or_default(), sign * nmol)?;
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    let accounts = self.attributed.entry(component).or_default();
                    for (account, amount) in accounts
                        .iter_mut()
                        .zip(bulk_umol.into_iter().chain([ash_ug]))
                    {
                        add(account, sign * i128::from(amount))?;
                    }
                }
            }
        }
        for (&trace, &amount) in stream.traces() {
            add(
                self.traces.entry(trace).or_default(),
                sign * i128::from(amount),
            )?;
        }
        Ok(())
    }

    /// The first account that does not close: of the species, then the lightest element of the first cut, then of the ash
    /// and then of the traces.
    fn residual(&self) -> Option<AttributedReactionError> {
        use AttributedReactionError::*;
        let species = self.species.iter().find(|(_, n)| **n != 0);
        if let Some((&ix, &amount)) = species {
            let coordinate = ReactionCoordinate::Species(ix);
            return Some(CoordinateResidual { coordinate, amount });
        }
        for (&component, accounts) in &self.attributed {
            let gained = BULK_ELEMENTS.into_iter().zip(accounts);
            if let Some((atomic_number, &amount)) = gained.filter(|(_, n)| **n != 0).min() {
                let coordinate = ReactionCoordinate::AttributedElement {
                    component,
                    atomic_number,
                };
                return Some(CoordinateResidual { coordinate, amount });
            }
        }
        if let Some((&component, accounts)) = self.attributed.iter().find(|(_, n)| n[7] != 0) {
            let micrograms = accounts[7];
            return Some(AshResidual {
                component,
                micrograms,
            });
        }
        let trace = self.traces.iter().find(|(_, n)| **n != 0);
        trace.map(|(&account, &nmol)| TraceResidual { account, nmol })
    }
}
