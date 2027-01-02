//! Conservative distillation, gas-plant and conversion material kernels.
#![forbid(unsafe_code)]

pub mod amine;
pub mod amine_regenerator;
pub mod cards;
pub mod cdu;
pub mod coker;
pub mod column;
pub mod combustion;
pub mod cooling_water;
pub mod crude;
pub mod desalter;
pub mod draw;
pub mod fcc;
pub mod flare;
pub mod fouling;
pub mod fuel_gas;
pub mod fug;
pub mod gas_plant;
pub mod heater;
pub mod hydrodenitrogenation;
pub mod hydrogen_header;
pub mod hydrotreater;
pub mod kind;
pub mod kremser;
pub mod l0;
pub mod network;
pub mod oxidation;
pub mod passport;
pub mod psa;
pub mod pumparound;
mod recovery;
pub mod reformer;
pub mod response;
pub mod separation;
pub mod slate;
pub mod smr;
pub mod sru;
pub mod sws;
pub mod tgtu;
pub mod thermal_flash;
pub mod vacuum;
pub mod wash;
pub mod wastewater;

use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_stream::{
    ComponentIx, ComponentLayout, InventoryError, RecipientWeight, SplitError, StreamInventory,
};

/// A characterized wash-oil rate and the corresponding exact fraction of
/// flash-zone residue entrained into heavy vacuum gas oil (HVGO).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WashPoint {
    pub wash_kg_per_hour: u64,
    pub entrained_parts: u64,
    pub total_parts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WashCardError {
    Empty,
    InvalidFraction,
    UnorderedRates,
    IncreasingEntrainment,
}

/// Exact operating points from a card. Rates between points require their
/// own evaluated weights. Floating-point estimates never enter the ledger.
#[derive(Debug)]
pub struct WashZoneCard(Box<[WashPoint]>);

#[derive(Debug, PartialEq, Eq)]
pub enum WashError {
    /// FORL-REF-106. Includes wash below the minimum of the card.
    OutsideCard {
        wash_kg_per_hour: u64,
    },
    /// A continuous-rate card requires a finite operating rate.
    InvalidWashRate,
    /// The rate is below the continuous wash card’s qualified range.
    BelowMinimum,
    Inventory(InventoryError),
    Split(SplitError<ApportionmentError>),
}

impl WashError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideCard { .. } | Self::BelowMinimum => Some(106),
            Self::Split(SplitError::Apportionment(_)) => Some(ApportionmentError::CODE),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct WashProducts<P = WashPoint> {
    pub hvgo: StreamInventory,
    pub vacuum_residue: StreamInventory,
    pub point: P,
    pub receipts: Vec<ApportionmentReceipt>,
}

impl WashZoneCard {
    /// Points must be supplied in strictly increasing wash-rate order.
    /// Increasing wash cannot increase entrainment under this card law.
    pub fn new(points: Vec<WashPoint>) -> Result<Self, WashCardError> {
        if points.is_empty() {
            return Err(WashCardError::Empty);
        }
        for point in &points {
            if point.total_parts == 0 || point.entrained_parts > point.total_parts {
                return Err(WashCardError::InvalidFraction);
            }
        }
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.wash_kg_per_hour >= b.wash_kg_per_hour {
                return Err(WashCardError::UnorderedRates);
            }
            if u128::from(a.entrained_parts) * u128::from(b.total_parts)
                < u128::from(b.entrained_parts) * u128::from(a.total_parts)
            {
                return Err(WashCardError::IncreasingEntrainment);
            }
        }
        Ok(Self(points.into_boxed_slice()))
    }

    /// Apply entrainment to one accounting interval. The clean distillate
    /// and all flash-zone liquid use the same material layout. Recipient 0
    /// is vacuum residue (wins exact ties); recipient 1 is carryover to HVGO.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        wash_kg_per_hour: u64,
        clean_hvgo: StreamInventory,
        flash_zone_liquid: &StreamInventory,
    ) -> Result<WashProducts, WashError> {
        let ix = self
            .0
            .binary_search_by_key(&wash_kg_per_hour, |p| p.wash_kg_per_hour)
            .map_err(|_| WashError::OutsideCard { wash_kg_per_hour })?;
        let point = self.0[ix];
        split_wash_liquid(
            layout,
            clean_hvgo,
            flash_zone_liquid,
            point.entrained_parts,
            point.total_parts,
            point,
        )
    }
}

// Tabulated and evaluated cards share one physical split. The returned point
// records the operating data for the specific card that generated the weights.
fn split_wash_liquid<P>(
    layout: &ComponentLayout,
    clean_hvgo: StreamInventory,
    flash_zone_liquid: &StreamInventory,
    entrained_parts: u64,
    total_parts: u64,
    point: P,
) -> Result<WashProducts<P>, WashError> {
    if layout.digest() != clean_hvgo.layout_digest()
        || layout.digest() != flash_zone_liquid.layout_digest()
    {
        return Err(WashError::Inventory(InventoryError::LayoutMismatch));
    }

    let recipients = [
        RecipientWeight {
            component: ComponentIx(0),
            weight: total_parts - entrained_parts,
        },
        RecipientWeight {
            component: ComponentIx(1),
            weight: entrained_parts,
        },
    ];
    let split = flash_zone_liquid
        .split(&IntegerApportioner, &recipients)
        .map_err(WashError::Split)?;
    let mut legs = split.children.into_iter();
    let (_, vacuum_residue) = legs.next().expect("one child per recipient");
    let (_, carryover) = legs.next().expect("one child per recipient");
    let hvgo =
        StreamInventory::mix(layout, &[clean_hvgo, carryover]).map_err(WashError::Inventory)?;
    Ok(WashProducts {
        hvgo,
        vacuum_residue,
        point,
        receipts: split.receipts,
    })
}
