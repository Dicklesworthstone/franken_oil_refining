//! Water and steam at saturation, from FrankenSim's IAPWS SR1-86(1992) equations, and superheated steam from its IAPWS-IF97.
//!
//! Enthalpies are zero for the liquid at the triple point. They must not be added to the formation enthalpies of [`crate::gas`].

use crate::gas::GasError;
use crate::moist_air::within;
use forl_qty::fs_boundary::{Pressure, Temperature};
use fs_thermochem::water::if97::{
    If97Error, If97Region, If97State, MAXIMUM_PRESSURE_PA, boundary23_pressure, saturation_pressure,
};
use fs_thermochem::water::{
    CRITICAL_TEMPERATURE_K, SaturatedWaterState, TRIPLE_POINT_TEMPERATURE_K, WaterSaturationError,
    WaterSaturationSolve,
};

/// The solver's tolerance as a share of the pressure asked for, and its limit of steps.
const PRESSURE_TOLERANCE: f64 = 1e-10;
const STEPS: usize = 100;
/// Where IF97's equation for steam holds, in kelvin.
pub const STEAM_K: [f64; 2] = [273.16, 1_073.15];
/// Up to the first temperature steam ends where water boils, up to the second at a line that IF97 draws for itself.
const BOILS_UP_TO_K: f64 = 623.15;
const DENSE_UP_TO_K: f64 = 863.15;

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

/// Enthalpy of steam in J/kg, saturated or superheated. Zero is the liquid at the triple point, as in [`Saturation`].
///
/// A pressure at which there would be water, or the dense fluid near the critical point, is refused.
pub fn steam_j_kg(kelvin: f64, pascal: f64) -> Result<f64, GasError> {
    let refused = |error: If97Error| GasError::Refused(error.to_string());
    let temperature = Temperature::new(within("steam_temperature_k", kelvin, STEAM_K)?);
    let highest = if kelvin <= BOILS_UP_TO_K {
        saturation_pressure(temperature).map_err(refused)?.value()
    } else if kelvin <= DENSE_UP_TO_K {
        boundary23_pressure(temperature).map_err(refused)?.value()
    } else {
        MAXIMUM_PRESSURE_PA
    };
    let pressure = within("steam_pressure_pa", pascal, [f64::MIN_POSITIVE, highest])?;
    let state = If97State::at_pressure_temperature(
        Pressure::new(pressure),
        temperature,
        If97Region::Region2,
    );
    Ok(state.map_err(refused)?.specific_enthalpy().value())
}
