use super::{
    AttributedReactionCard, AttributedReactionError, AttributedReactionReceipt, ReactionCoordinate,
};
use crate::ReactionExtent;
use crate::closure::StepMaterials;
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::{BULK_ELEMENTS, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{Digest32, Encoder};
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
        let mut net = BTreeMap::new();
        let mut atoms = [0i128; 119];
        let mut record = Encoder::new();
        record.field(self.digest.as_bytes());
        for (&coordinate, &change) in self.coordinates.iter().zip(&changes) {
            let grain = if matches!(coordinate, ReactionCoordinate::Species(_)) {
                1000
            } else {
                1
            };
            let expected = change.checked_mul(grain).ok_or(Overflow)?;
            add(
                &mut net,
                Account::Coordinate(coordinate),
                expected.checked_neg().ok_or(Overflow)?,
            )?;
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
                accumulate_accounts(&mut net, stream, sign)?;
                let projection = stream.elements(layout).map_err(Inventory)?;
                for (sum, value) in atoms.iter_mut().zip(projection.atoms_nmol) {
                    *sum = sum.checked_add(sign * value).ok_or(Overflow)?;
                }
                record.field(stream.digest().as_bytes());
            }
        }
        for (account, amount) in net {
            if amount == 0 {
                continue;
            }
            return Err(match account {
                Account::Coordinate(coordinate) => CoordinateResidual { coordinate, amount },
                Account::Ash(component) => AshResidual {
                    component,
                    micrograms: amount,
                },
                Account::Trace(account) => TraceResidual {
                    account,
                    nmol: amount,
                },
            });
        }
        if let Some(z) = atoms.iter().position(|&n| n != 0) {
            return Err(ElementResidual {
                atomic_number: z as u8,
                nmol: atoms[z],
            });
        }
        Ok(AttributedReactionReceipt {
            digest: Digest32::of(
                "forl.attributed-reaction-replay.provisional.v1",
                &record.into_bytes(),
            ),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Account {
    Coordinate(ReactionCoordinate),
    Ash(ComponentIx),
    Trace(TraceAccount),
}

fn add(
    net: &mut BTreeMap<Account, i128>,
    account: Account,
    value: i128,
) -> Result<(), AttributedReactionError> {
    let sum = net.entry(account).or_default();
    *sum = sum
        .checked_add(value)
        .ok_or(AttributedReactionError::Overflow)?;
    Ok(())
}

fn accumulate_accounts(
    net: &mut BTreeMap<Account, i128>,
    stream: &StreamInventory,
    sign: i128,
) -> Result<(), AttributedReactionError> {
    for (&component, &row) in stream.rows() {
        match row {
            MaterialAmount::Species { umol, carry_nmol } => {
                let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                add(
                    net,
                    Account::Coordinate(ReactionCoordinate::Species(component)),
                    sign * nmol,
                )?;
            }
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                for (atomic_number, amount) in BULK_ELEMENTS.into_iter().zip(bulk_umol) {
                    add(
                        net,
                        Account::Coordinate(ReactionCoordinate::AttributedElement {
                            component,
                            atomic_number,
                        }),
                        sign * i128::from(amount),
                    )?;
                }
                add(net, Account::Ash(component), sign * i128::from(ash_ug))?;
            }
        }
    }
    for (&trace, &amount) in stream.traces() {
        add(net, Account::Trace(trace), sign * i128::from(amount))?;
    }
    Ok(())
}
