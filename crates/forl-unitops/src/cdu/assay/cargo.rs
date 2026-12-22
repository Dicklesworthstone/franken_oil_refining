//! Derive a cargo on the measured composition of a representative sample.
use super::AssayedCharge;
use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, RecipientWeight};
use forl_qty::Rational;
use forl_stream::{AtomicWeights, InventoryError, SplitError, StreamInventory};
use forl_types::{Digest32, Encoder};
use std::num::NonZeroU128;

#[derive(Debug, Eq, PartialEq)]
pub enum CargoError {
    NonpositiveTarget(i128),
    EmptySample,
    EmptyRealization,
    /// Reduced mass ratio exceeds the native allocator's u64 weight domain.
    FractionOutOfRange,
    OutsideTolerance {
        requested_fg: i128,
        realized_fg: i128,
        tolerance_fg: u128,
    },
    Inventory(InventoryError),
    Split(SplitError<ApportionmentError>),
}

/// Auditable projection of a representative sample onto a declared lot.
#[derive(Debug)]
pub struct CargoProjection<'a> {
    charge: AssayedCharge<'a>,
    sample_fg: i128,
    requested_fg: i128,
    realized_fg: i128,
    tolerance_fg: u128,
}

impl<'a> CargoProjection<'a> {
    pub fn charge(&self) -> &AssayedCharge<'a> {
        &self.charge
    }
    pub fn into_charge(self) -> AssayedCharge<'a> {
        self.charge
    }
    pub fn sample_mass_fg(&self) -> i128 {
        self.sample_fg
    }
    pub fn requested_mass_fg(&self) -> i128 {
        self.requested_fg
    }
    pub fn realized_mass_fg(&self) -> i128 {
        self.realized_fg
    }
    pub fn tolerance_fg(&self) -> u128 {
        self.tolerance_fg
    }
    pub fn digest(&self) -> Digest32 {
        self.charge.projection_digest()
    }
}

impl<'a> AssayedCharge<'a> {
    /// Project this complete sample onto a cargo represented by `lot_evidence`.
    /// The caller supplies the evidence linking the sample to that specific lot.
    /// The native apportioner resolves a half-grain tie in favor of the cargo.
    /// Every material account uses its native grain, including bound chlorine and
    /// the signed molecular carry. Absolute tolerance applies to the reweighed
    /// result. A positive request must yield positive physical stock.
    pub fn scale_to_cargo(
        &self,
        lot_evidence: Digest32,
        weights: &AtomicWeights,
        requested_mass_fg: i128,
        tolerance_fg: u128,
    ) -> Result<CargoProjection<'a>, CargoError> {
        if requested_mass_fg <= 0 {
            return Err(CargoError::NonpositiveTarget(requested_mass_fg));
        }
        let mass = |inventory: &StreamInventory| -> Result<i128, CargoError> {
            let elements = inventory
                .elements(self.layout)
                .map_err(CargoError::Inventory)?;
            weights.mass_fg(&elements).map_err(CargoError::Inventory)
        };
        let sample_fg = mass(&self.inventory)?;
        let denominator =
            NonZeroU128::new(sample_fg.unsigned_abs()).ok_or(CargoError::EmptySample)?;
        let mut copies = requested_mass_fg / sample_fg;
        let remainder = requested_mass_fg % sample_fg;

        let mut witness = Encoder::new();
        witness.field(lot_evidence.as_bytes());
        witness.field(self.revision.as_bytes());
        witness.field(self.projection.as_bytes());
        witness.field(self.inventory.digest().as_bytes());
        witness.field(weights.digest().as_bytes());
        witness.field(&sample_fg.to_le_bytes());
        witness.field(&requested_mass_fg.to_le_bytes());
        witness.field(&tolerance_fg.to_le_bytes());

        let mut inventory = if remainder == 0 {
            witness.field(&0_u64.to_le_bytes());
            StreamInventory::new(self.layout, [], []).map_err(CargoError::Inventory)?
        } else {
            let fraction = Rational::new(remainder, denominator);
            let total =
                u64::try_from(fraction.den().get()).map_err(|_| CargoError::FractionOutOfRange)?;
            let take = u64::try_from(fraction.num()).map_err(|_| CargoError::FractionOutOfRange)?;
            let allocation = self
                .inventory
                .split(
                    &IntegerApportioner,
                    &[
                        RecipientWeight {
                            component: ComponentIx(0),
                            weight: take,
                        },
                        RecipientWeight {
                            component: ComponentIx(1),
                            weight: total - take,
                        },
                    ],
                )
                .map_err(CargoError::Split)?;
            witness.field(&(allocation.receipts.len() as u64).to_le_bytes());
            for receipt in allocation.receipts {
                witness.field(receipt.digest().as_bytes());
            }
            allocation
                .children
                .into_iter()
                .next()
                .expect("two declared recipients")
                .1
        };
        // Binary doubling keeps the working set bounded even for a tanker cargo.
        let mut block = self.inventory.clone();
        while copies > 0 {
            if copies % 2 == 1 {
                inventory = StreamInventory::mix(self.layout, &[inventory, block.clone()])
                    .map_err(CargoError::Inventory)?;
            }
            copies /= 2;
            if copies > 0 {
                block = StreamInventory::mix(self.layout, &[block.clone(), block])
                    .map_err(CargoError::Inventory)?;
            }
        }
        let realized_fg = mass(&inventory)?;
        if realized_fg == 0 {
            return Err(CargoError::EmptyRealization);
        }
        if requested_mass_fg.abs_diff(realized_fg) > tolerance_fg {
            return Err(CargoError::OutsideTolerance {
                requested_fg: requested_mass_fg,
                realized_fg,
                tolerance_fg,
            });
        }
        witness.field(&realized_fg.to_le_bytes());
        witness.field(inventory.digest().as_bytes());
        let projection = Digest32::of(
            "forl.unitops.representative-assay-cargo.provisional.v1",
            &witness.into_bytes(),
        );
        let charge = AssayedCharge {
            layout: self.layout,
            inventory,
            revision: self.revision,
            projection,
            base_layout: self.base_layout,
            lane: self.lane,
            as_of: self.as_of,
            endpoint_c: self.endpoint_c,
            residue: self.residue,
        };
        Ok(CargoProjection {
            charge,
            sample_fg,
            requested_fg: requested_mass_fg,
            realized_fg,
            tolerance_fg,
        })
    }
}
