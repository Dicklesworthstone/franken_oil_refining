//! Physical emissions from final external inventories (BD-121, §19.6).
//!
//! Internal routes establish ownership; only their final air outlets are counted.
//! Pollutant amounts retain signed molecular carries and masses use the stream
//! ledger's actual atomic-weight table. Every other atom remains in the source's
//! explicitly unreported inventory. This is a provisional physical projection,
//! not a regulatory method, a permit verdict or a durable C0 schema.
#![forbid(unsafe_code)]

mod period;
mod physical;
mod routes;
mod window;

pub use period::{EmissionInterval, EmissionPeriod, PeriodError};
pub use physical::{EmissionRecord, PhysicalEmissions, SourceEmissions};
pub use routes::{AttributionPlan, OutletDestination, OutletId, OutletRoute};
pub use window::EmissionWindow;

pub use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementInventory, InventoryError,
    MaterialAmount, StreamInventory,
};
pub use forl_types::{Digest32, ReferenceKind, SimTimeNs, UnitId};

use forl_types::Encoder;

/// Individually defined molecules supported by this physical projection.
/// Aggregate classes such as VOC, NOx and PM require their own qualified methods.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Pollutant {
    Co2,
    Co,
    Ch4,
    So2,
    H2s,
}

impl Pollutant {
    pub const ALL: [Self; 5] = [Self::Co2, Self::Co, Self::Ch4, Self::So2, Self::H2s];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Co2 => "CO2",
            Self::Co => "CO",
            Self::Ch4 => "CH4",
            Self::So2 => "SO2",
            Self::H2s => "H2S",
        }
    }

    // Each small formula uniquely names its pollutant. Match actual defined
    // species formulas, never tokens or attributed lumps.
    fn from_formula(atoms: &[(u8, u16)]) -> Option<Self> {
        match atoms {
            [(6, 1), (8, 2)] => Some(Self::Co2),
            [(6, 1), (8, 1)] => Some(Self::Co),
            [(1, 4), (6, 1)] => Some(Self::Ch4),
            [(8, 2), (16, 1)] => Some(Self::So2),
            [(1, 2), (16, 1)] => Some(Self::H2s),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SourceClass {
    StationaryCombustion,
    FccRegenerator,
    FluidCoker,
    ReformerRegen,
    SmrProcess,
    SruTailGas,
    Flare,
    AsphaltBlowing,
    CokerDecoking,
    ProcessVent,
    StorageTank,
    EquipmentLeak,
    Loading,
    Wastewater,
    CoolingTower,
}

impl SourceClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StationaryCombustion => "stationary-combustion",
            Self::FccRegenerator => "fcc-regenerator",
            Self::FluidCoker => "fluid-coker",
            Self::ReformerRegen => "reformer-regen",
            Self::SmrProcess => "smr-process",
            Self::SruTailGas => "sru-tail-gas",
            Self::Flare => "flare",
            Self::AsphaltBlowing => "asphalt-blowing",
            Self::CokerDecoking => "coker-decoking",
            Self::ProcessVent => "process-vent",
            Self::StorageTank => "storage-tank",
            Self::EquipmentLeak => "equipment-leak",
            Self::Loading => "loading",
            Self::Wastewater => "wastewater",
            Self::CoolingTower => "cooling-tower",
        }
    }
}

/// The owner of a final external air outlet, including its optional stack key.
/// Stack keys use S0's validated opaque token until the dedicated id lands.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SourceRef {
    pub unit: UnitId,
    pub class: SourceClass,
    pub stack: Option<ReferenceKind>,
}

impl SourceRef {
    fn encode_into(&self, encoded: &mut Encoder) {
        encoded.field(self.unit.as_str().as_bytes());
        encoded.field(self.class.as_str().as_bytes());
        match &self.stack {
            Some(stack) => {
                encoded.field(&[1]);
                encoded.field(stack.as_str().as_bytes());
            }
            None => encoded.field(&[0]),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum EmissionError {
    DuplicateOutlet(OutletId),
    MissingRoute(OutletId),
    RouteCycle(Vec<OutletId>),
    SourceOwnerMismatch {
        outlet: OutletId,
        source: SourceRef,
    },
    StackOwnerConflict {
        stack: ReferenceKind,
        first: SourceRef,
        second: SourceRef,
    },
    MissingAirOutlet(OutletId),
    /// Includes an internal transfer incorrectly supplied as a second emission.
    UnexpectedAirOutlet(OutletId),
    Inventory {
        outlet: OutletId,
        source: InventoryError,
    },
    InvalidWindow {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    DuplicateStep(SimTimeNs),
    /// Partition a query when graph, routes, layout or actual weights change.
    WindowContextMismatch(SimTimeNs),
    ArithmeticOverflow,
}

pub(crate) fn add_elements(
    target: &mut ElementInventory,
    source: &ElementInventory,
) -> Result<(), EmissionError> {
    for (sum, amount) in target.atoms_nmol.iter_mut().zip(&source.atoms_nmol) {
        *sum = sum
            .checked_add(*amount)
            .ok_or(EmissionError::ArithmeticOverflow)?;
    }
    target.ash_ug = target
        .ash_ug
        .checked_add(source.ash_ug)
        .ok_or(EmissionError::ArithmeticOverflow)?;
    Ok(())
}

pub(crate) fn encode_elements(elements: &ElementInventory, encoded: &mut Encoder) {
    for amount in elements.atoms_nmol {
        encoded.field(&amount.to_le_bytes());
    }
    encoded.field(&elements.ash_ug.to_le_bytes());
}

/// Nearest whole gram, ties to even. Call after aggregation; fg is exact.
pub(crate) fn rounded_grams(mass_fg: i128) -> i128 {
    const FG_PER_G: i128 = 1_000_000_000_000_000;
    // Public callers hold nonnegative physical masses. Division first avoids
    // overflow from adding half a gram to a near-limit i128.
    let grams = mass_fg / FG_PER_G;
    let remainder = mass_fg % FG_PER_G;
    grams + i128::from(remainder > FG_PER_G / 2 || (remainder == FG_PER_G / 2 && grams % 2 != 0))
}
