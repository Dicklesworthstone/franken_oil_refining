//! The units whose models were tested against a working plant, as kernels of the network.
//!
//! - [`reactors`]: the catalytic reformer's beds and the steam reformer's tubes.
//! - [`hydrotreater`]: a diesel hydrotreater's adiabatic bed.
//! - [`amine`]: an amine absorber and its regenerator.
//!
//! The models keep their own numbers, ranges and refusals; a kernel adds the exact ledger and the heat. None falls back on
//! another model when its own refuses. Streams carry amounts and enthalpy, so each kernel is told how long the accounting
//! interval lasts and refuses any other length.
//!
//! `forl-flowsheet/tests/published_units.rs` runs them in one network and compares each with its model solved alone.

pub mod amine;
pub mod hydrotreater;
pub mod reactors;

use super::{
    ComponentIx, Encoder, EnergyReferenceMismatch, NetworkKernelError, SimDurationNs, SimTimeNs,
};
use crate::amine::AmineError;
use crate::amine::equilibrium::AmineModelError;
use crate::hydrotreater::HydrotreaterError;
use crate::reformer::severity::ReformerError;
use forl_balance::closure::StreamReactionError;
use forl_stream::InventoryError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::CaloricError;
use forl_thermo_bridge::gas::GasError;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum ModelError {
    /// A size, a temperature or a list of species that no such unit can have.
    InvalidOperation,
    /// The layout's component has other atoms than the model's species.
    WrongFormula(ComponentIx),
    /// An inlet holds something that the model does not know.
    UncharacterizedComponent(ComponentIx),
    TraceInventory,
    /// The kernel was built for another length of the accounting interval.
    Interval {
        built_for: SimDurationNs,
        asked: Option<SimDurationNs>,
    },
    /// Outside the runs that the model was set on or tested against.
    OutsideRange {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    /// More than the unit itself bears. What is asked of it has to come down, and a better model does not help.
    BeyondEnvelope {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    /// The model's own flows differ from what the atoms and the card's reactions allow by this share of the feed.
    ModelLosesAtoms(f64),
    NoConvergence,
    Overflow,
    Reformer(ReformerError),
    Gas(GasError),
    Hydrotreater(HydrotreaterError),
    Amine(AmineModelError),
    Solvent(AmineError),
    Reaction(StreamReactionError),
    Inventory(InventoryError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
}

impl ModelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::WrongFormula(_) => Some(902),
            Self::UncharacterizedComponent(_)
            | Self::TraceInventory
            | Self::Interval { .. }
            | Self::OutsideRange { .. } => Some(106),
            Self::NoConvergence => Some(107),
            Self::BeyondEnvelope { .. } => Some(110),
            Self::ModelLosesAtoms(_) | Self::Overflow => Some(102),
            Self::Reformer(error) => error.refusal_code(),
            Self::Gas(error) => error.refusal_code(),
            Self::Hydrotreater(error) => error.refusal_code(),
            Self::Amine(error) => error.refusal_code(),
            Self::Solvent(error) => error.refusal_code(),
            Self::Reaction(StreamReactionError::Reaction(error)) => error.refusal_code(),
            Self::Reaction(StreamReactionError::Inventory(error)) | Self::Inventory(error) => {
                error.refusal_code()
            }
            Self::Caloric(error) => error.refusal_code(),
            Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Enthalpy(EnthalpyError::Reference(_)) | Self::Reference(_) => {
                Some(EnergyReferenceMismatch::CODE)
            }
            Self::Network(error) => error.refusal_code(),
        }
    }

    /// Of what a lower crate refused, in its own words. This type's own refusals have none.
    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Hydrotreater(error) => error.subcase(),
            Self::Solvent(error) => error.subcase(),
            Self::Reaction(StreamReactionError::Reaction(error)) => error.subcase(),
            Self::Caloric(
                CaloricError::Reference(_) | CaloricError::Enthalpy(EnthalpyError::Reference(_)),
            )
            | Self::Enthalpy(EnthalpyError::Reference(_))
            | Self::Reference(_) => Some(EnergyReferenceMismatch::SUBCASE),
            Self::Network(error) => error.subcase(),
            _ => None,
        }
    }
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideRange {
                variable,
                value,
                supported: [low, high],
            }
            | Self::BeyondEnvelope {
                variable,
                value,
                supported: [low, high],
            } => write!(f, "{variable} {value} outside [{low}, {high}]"),
            Self::Reformer(error) => write!(f, "{error}"),
            Self::Gas(error) => write!(f, "{error}"),
            Self::Amine(error) => write!(f, "{error}"),
            other => write!(f, "{other:?}"),
        }
    }
}

impl std::error::Error for ModelError {}

macro_rules! from {
    ($($error:ty => $variant:ident),* $(,)?) => {
        $(impl From<$error> for ModelError {
            fn from(error: $error) -> Self {
                Self::$variant(error)
            }
        })*
    };
}

from! {
    ReformerError => Reformer,
    GasError => Gas,
    HydrotreaterError => Hydrotreater,
    AmineModelError => Amine,
    AmineError => Solvent,
    StreamReactionError => Reaction,
    InventoryError => Inventory,
    CaloricError => Caloric,
    EnthalpyError => Enthalpy,
    EnergyReferenceMismatch => Reference,
    NetworkKernelError => Network,
}

fn within(variable: &'static str, value: f64, supported: [f64; 2]) -> Result<(), ModelError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(())
    } else {
        Err(ModelError::OutsideRange {
            variable,
            value,
            supported,
        })
    }
}

fn check_interval(
    built_for: SimDurationNs,
    start: SimTimeNs,
    end: SimTimeNs,
) -> Result<(), ModelError> {
    let asked = end.0.checked_sub(start.0).map(SimDurationNs);
    if asked == Some(built_for) {
        Ok(())
    } else {
        Err(ModelError::Interval { built_for, asked })
    }
}

fn put(record: &mut Encoder, numbers: impl IntoIterator<Item = f64>) {
    for number in numbers {
        record.field(&number.to_bits().to_le_bytes());
    }
}
