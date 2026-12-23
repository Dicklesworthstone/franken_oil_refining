//! Water and steam at saturation, from FrankenSim's IAPWS SR1-86(1992) equations.
//!
//! Enthalpies are zero for the liquid at the triple point. They must not be added to the formation enthalpies of [`crate::gas`].

use crate::gas::GasError;
use forl_qty::fs_boundary::{Pressure, Temperature};
use fs_thermochem::water::{
    CRITICAL_TEMPERATURE_K, SaturatedWaterState, TRIPLE_POINT_TEMPERATURE_K, WaterSaturationError,
    WaterSaturationSolve,
};

/// The solver's tolerance as a share of the pressure asked for, and its limit of steps.
const PRESSURE_TOLERANCE: f64 = 1e-10;
const STEPS: usize = 100;

/// Boiling water and the steam above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saturation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub liquid_kg_m3: f64,
    pub vapor_kg_m3: f64,
    pub liquid_j_kg: f64,
    pub vapor_j_kg: f64,
}

impl From<SaturatedWaterState> for Saturation {
    fn from(state: SaturatedWaterState) -> Self {
        Self {
            temperature_k: state.temperature().value(),
            pressure_pa: state.pressure().value(),
            liquid_kg_m3: state.liquid_density().value(),
            vapor_kg_m3: state.vapor_density().value(),
            liquid_j_kg: state.liquid_specific_enthalpy().value(),
            vapor_j_kg: state.vapor_specific_enthalpy().value(),
        }
    }
}

impl From<WaterSaturationError> for GasError {
    fn from(error: WaterSaturationError) -> Self {
        match error {
            WaterSaturationError::TemperatureOutOfRange { temperature_k } => Self::OutsideDomain {
                variable: "temperature_k",
                value: temperature_k,
                supported: [TRIPLE_POINT_TEMPERATURE_K, CRITICAL_TEMPERATURE_K],
            },
            WaterSaturationError::PressureOutOfRange {
                pressure_pa,
                minimum_pa,
                maximum_pa,
            } => Self::OutsideDomain {
                variable: "pressure_pa",
                value: pressure_pa,
                supported: [minimum_pa, maximum_pa],
            },
            WaterSaturationError::NotConverged { iterations, .. } => {
                Self::NoConvergence { iterations }
            }
            other => Self::Refused(other.to_string()),
        }
    }
}

impl Saturation {
    pub fn at_temperature(temperature_k: f64) -> Result<Self, GasError> {
        Ok(SaturatedWaterState::at_temperature(Temperature::new(temperature_k))?.into())
    }

    pub fn at_pressure(pressure_pa: f64) -> Result<Self, GasError> {
        let solve = WaterSaturationSolve {
            pressure_tolerance_pa: (PRESSURE_TOLERANCE * pressure_pa.abs()).max(f64::MIN_POSITIVE),
            maximum_iterations: STEPS,
        };
        let found = SaturatedWaterState::at_pressure(Pressure::new(pressure_pa), solve, || false)?;
        Ok(found.into_state().into())
    }

    pub fn latent_j_kg(&self) -> f64 {
        self.vapor_j_kg - self.liquid_j_kg
    }
}
