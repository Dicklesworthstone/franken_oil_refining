//! Water and steam at saturation, from FrankenSim's IAPWS SR1-86(1992) equations, and superheated steam and its ideal fall in a turbine from its IAPWS-IF97.
//!
//! Enthalpies are zero for the liquid at the triple point. They must not be added to the formation enthalpies of [`crate::gas`].

use crate::gas::GasError;
use crate::moist_air::within;
use forl_qty::fs_boundary::{Pressure, Temperature};
use fs_thermochem::water::if97::{
    If97Error, If97Region, If97SaturationPair, If97State, MAXIMUM_PRESSURE_PA, boundary23_pressure,
    saturation_pressure,
};
use fs_thermochem::water::{
    CRITICAL_TEMPERATURE_K, SaturatedWaterState, TRIPLE_POINT_TEMPERATURE_K, WaterSaturationError,
    WaterSaturationSolve,
};

/// The solver's tolerance as a share of the pressure asked for, and its limit of steps.
const PRESSURE_TOLERANCE: f64 = 1e-10;
const STEPS: usize = 100;
/// Two steps closer than this, in kelvin, end the search for dry steam.
const STILL_K: f64 = 1e-9;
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

fn refused(error: If97Error) -> GasError {
    GasError::Refused(error.to_string())
}

/// Steam, saturated or superheated. A pressure at which there would be water, or the dense fluid near the critical point, is refused.
fn dry_steam(kelvin: f64, pascal: f64) -> Result<If97State, GasError> {
    let temperature = Temperature::new(within("steam_temperature_k", kelvin, STEAM_K)?);
    let highest = if kelvin <= BOILS_UP_TO_K {
        saturation_pressure(temperature).map_err(refused)?.value()
    } else if kelvin <= DENSE_UP_TO_K {
        boundary23_pressure(temperature).map_err(refused)?.value()
    } else {
        MAXIMUM_PRESSURE_PA
    };
    let pressure = within("steam_pressure_pa", pascal, [f64::MIN_POSITIVE, highest])?;
    If97State::at_pressure_temperature(Pressure::new(pressure), temperature, If97Region::Region2)
        .map_err(refused)
}

/// Enthalpy of steam in J/kg, saturated or superheated. Zero is the liquid at the triple point, as in [`Saturation`].
pub fn steam_j_kg(kelvin: f64, pascal: f64) -> Result<f64, GasError> {
    Ok(dry_steam(kelvin, pascal)?.specific_enthalpy().value())
}

/// Steam in a pipe, dry or with water in it. The water stands at its boiling point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steam {
    pub pascal: f64,
    pub kelvin: f64,
    /// Zero is the liquid at the triple point, for the entropy too.
    pub j_kg: f64,
    pub j_kg_k: f64,
    /// The share that is not water.
    pub dry: f64,
}

type Property = fn(&If97State) -> f64;
const HEAT: Property = |state| state.specific_enthalpy().value();
const ENTROPY: Property = |state| state.specific_entropy().value();

impl Steam {
    fn dry(state: &If97State) -> Self {
        Self {
            pascal: state.pressure().value(),
            kelvin: state.temperature().value(),
            j_kg: HEAT(state),
            j_kg_k: ENTROPY(state),
            dry: 1.0,
        }
    }

    pub fn at(kelvin: f64, pascal: f64) -> Result<Self, GasError> {
        Ok(Self::dry(&dry_steam(kelvin, pascal)?))
    }

    pub fn with_heat(j_kg: f64, pascal: f64) -> Result<Self, GasError> {
        Self::found(pascal, j_kg, HEAT, |state| state.cp().value())
    }

    pub fn with_entropy(j_kg_k: f64, pascal: f64) -> Result<Self, GasError> {
        Self::found(pascal, j_kg_k, ENTROPY, |state| {
            state.cp().value() / state.temperature().value()
        })
    }

    /// What it becomes when it falls to a lower pressure without friction and without losing heat: its entropy stays.
    pub fn falls_to(&self, pascal: f64) -> Result<Self, GasError> {
        let lower = [f64::MIN_POSITIVE, self.pascal];
        Self::with_entropy(
            self.j_kg_k,
            within("pressure_behind_a_turbine_pa", pascal, lower)?,
        )
    }

    /// Steam of this pressure whose `property` has this value. `slope` is how fast it grows with the temperature in dry steam.
    ///
    /// Wet steam lies on the line between the two sides of the boiling point, as IF97 gives them. Dry steam is found by Newton's steps.
    fn found(
        pascal: f64,
        value: f64,
        property: Property,
        slope: Property,
    ) -> Result<Self, GasError> {
        let boils = |kelvin| saturation_pressure(Temperature::new(kelvin)).map_err(refused);
        let range = [boils(STEAM_K[0])?.value(), boils(BOILS_UP_TO_K)?.value()];
        let pressure = Pressure::new(within("steam_pressure_pa", pascal, range)?);
        let boiling = If97SaturationPair::at_pressure(pressure).map_err(refused)?;
        let (water, steam) = (boiling.liquid(), boiling.vapor());
        let (low, high) = (property(water), property(steam));
        if value.is_nan() || value <= high {
            let dry = within("share_of_steam", (value - low) / (high - low), [0.0, 1.0])?;
            let between = |of: Property| of(water) + dry * (of(steam) - of(water));
            return Ok(Self {
                pascal,
                kelvin: boiling.temperature().value(),
                j_kg: between(HEAT),
                j_kg_k: between(ENTROPY),
                dry,
            });
        }
        let boils_k = boiling.temperature().value();
        let (mut state, mut kelvin) = (*steam, boils_k);
        for _ in 0..STEPS {
            let next = kelvin + (value - property(&state)) / slope(&state);
            // Dry steam gets hotter with every joule, so an answer above the range drives the search to its end.
            let next = next.clamp(boils_k.next_up(), STEAM_K[1]);
            state = dry_steam(next, pascal)?;
            if (next - kelvin).abs() <= STILL_K {
                let hottest = STEAM_K[1].next_down();
                within("steam_temperature_k", next, [boils_k, hottest])?;
                return Ok(Self::dry(&state));
            }
            kelvin = next;
        }
        Err(GasError::NoConvergence { iterations: STEPS })
    }
}
