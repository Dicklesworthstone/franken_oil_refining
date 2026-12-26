//! Moist air, and how fast it takes heat and vapor from water (RC-33.34).
//!
//! Saturation comes from FrankenSim's IAPWS equations ([`crate::water`]), the heats from its gas records and NASA's liquid water
//! ([`crate::records`]). Amounts and enthalpies are for one kilogram of dry air, and enthalpies count from liquid water at 0 °C. Air with more water than
//! it can hold carries the rest as mist of its own temperature.
//!
//! The gas is ideal. What real air holds beyond that is left out.

use crate::gas::{GasData, GasError};
use crate::records::{GAS_CONSTANT, HeatRecord, liquid_water};
use crate::water::Saturation;
use forl_qty::det;

/// Kilograms in a mole of dry air and of water, and the moles in one of dry air (NASA CEA, thermo.inp, the records "Air" and "H2O").
pub(crate) const DRY_AIR: f64 = 0.028_965_115_9;
pub(crate) const WATER: f64 = 0.018_015_28;
pub(crate) const AIR: [(&str, f64); 4] = [
    ("N2", 0.780_84),
    ("O2", 0.209_476),
    ("AR", 0.009_365),
    ("CO2", 0.000_319),
];
/// Ice is not covered, and neither is air at the boiling point of water at one atmosphere, K.
pub const RANGE_K: [f64; 2] = [273.16, 373.15];
const MELTING_K: f64 = 273.15;
/// From high mountains to a little below the sea, by our choice.
pub const RANGE_PA: [f64; 2] = [50_000.0, 110_000.0];
/// The solver's limit of steps and its tolerance, K.
const STEPS: usize = 100;
const TOLERANCE_K: f64 = 1e-10;

/// Air at one pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoistAir {
    dry: [(HeatRecord, f64); 4],
    vapor: HeatRecord,
    liquid: HeatRecord,
    /// Liquid water at 0 °C, J/kg on the records' own reference.
    zero: f64,
    pascal: f64,
}

/// A record below its range keeps the heat capacity that it has at the beginning.
pub(crate) fn molar(record: &HeatRecord, kelvin: f64) -> Result<f64, GasError> {
    let begins = record.range_k()[0];
    let inside = kelvin.max(begins);
    let refused = |error| GasError::Refused(format!("{error:?}"));
    let below = record.heat_capacity(inside).map_err(refused)? * (kelvin - inside);
    Ok(record.enthalpy(inside).map_err(refused)? + below)
}

pub(crate) fn within(
    variable: &'static str,
    value: f64,
    supported: [f64; 2],
) -> Result<f64, GasError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(value)
    } else {
        Err(GasError::OutsideDomain {
            variable,
            value,
            supported,
        })
    }
}

/// Where a rising function changes its sign, by regula falsi with the Illinois rule.
pub fn root(
    [mut low, mut high]: [f64; 2],
    mut at: impl FnMut(f64) -> Result<f64, GasError>,
) -> Result<f64, GasError> {
    let (mut below, mut above) = (at(low)?, at(high)?);
    if below > 0.0 || above < 0.0 {
        return Err(GasError::NoConvergence { iterations: 0 });
    }
    let mut last = 0.0;
    for _ in 0..STEPS {
        let guess = low - below * (high - low) / (above - below);
        let middle = if guess > low && guess < high {
            guess
        } else {
            f64::midpoint(low, high)
        };
        let found = at(middle)?;
        if found == 0.0 || high - low < TOLERANCE_K || (middle - last).abs() < TOLERANCE_K {
            return Ok(middle);
        }
        if found < 0.0 {
            if last == low {
                above /= 2.0;
            }
            (low, below) = (middle, found);
        } else {
            if last == high {
                below /= 2.0;
            }
            (high, above) = (middle, found);
        }
        last = middle;
    }
    Err(GasError::NoConvergence { iterations: STEPS })
}

impl MoistAir {
    pub fn new(gas: &GasData, pascal: f64) -> Result<Self, GasError> {
        within("pressure_pa", pascal, RANGE_PA)?;
        let mut dry = [(liquid_water(), 0.0); 4];
        for (slot, (name, share)) in dry.iter_mut().zip(AIR) {
            *slot = (gas.record(name)?, share / DRY_AIR);
        }
        Ok(Self {
            dry,
            vapor: gas.record("H2O")?,
            liquid: liquid_water(),
            zero: molar(&liquid_water(), MELTING_K)? / WATER,
            pascal,
        })
    }

    pub fn pascal(&self) -> f64 {
        self.pascal
    }

    /// Joules in a kilogram of dry air, also below freezing.
    pub fn dry(&self, kelvin: f64) -> Result<f64, GasError> {
        self.dry.iter().try_fold(0.0, |sum, (record, mol)| {
            Ok(sum + mol * molar(record, kelvin)?)
        })
    }

    /// Joules in a kilogram of liquid water.
    pub fn liquid(&self, kelvin: f64) -> Result<f64, GasError> {
        Ok(molar(&self.liquid, kelvin)? / WATER - self.zero)
    }

    /// Joules in a kilogram of water vapor.
    pub fn vapor(&self, kelvin: f64) -> Result<f64, GasError> {
        Ok(molar(&self.vapor, kelvin)? / WATER - self.zero)
    }

    /// Joules that a kilogram of liquid water takes for each kelvin.
    pub fn liquid_capacity(&self, kelvin: f64) -> Result<f64, GasError> {
        let found = self.liquid.heat_capacity(kelvin);
        Ok(found.map_err(|error| GasError::Refused(format!("{error:?}")))? / WATER)
    }

    fn humidity_of(&self, pressure: f64) -> Result<f64, GasError> {
        let pressure = within("vapor_pressure_pa", pressure, [0.0, self.pascal / 1.01])?;
        Ok(WATER / DRY_AIR * pressure / (self.pascal - pressure))
    }

    /// The water that air holds at most.
    pub fn full(&self, kelvin: f64) -> Result<f64, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        self.humidity_of(Saturation::at_temperature(kelvin)?.pressure_pa)
    }

    /// The water in air of a relative humidity from 0 to 1.
    pub fn humidity(&self, kelvin: f64, relative: f64) -> Result<f64, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        within("relative_humidity", relative, [0.0, 1.0])?;
        self.humidity_of(relative * Saturation::at_temperature(kelvin)?.pressure_pa)
    }

    /// Joules in one kilogram of dry air with its water.
    pub fn enthalpy(&self, kelvin: f64, water: f64) -> Result<f64, GasError> {
        let vapor = water.min(self.full(kelvin)?);
        let mist = (water - vapor) * self.liquid(kelvin)?;
        Ok(self.dry(kelvin)? + vapor * self.vapor(kelvin)? + mist)
    }

    /// Kilograms in a cubic meter of moist air, with all of its water. Mist counts with its weight and takes no room.
    pub fn density(&self, kelvin: f64, water: f64) -> Result<f64, GasError> {
        let vapor = water.min(self.full(kelvin)?);
        let mol = 1.0 / DRY_AIR + vapor / WATER;
        Ok(self.pascal * (1.0 + water) / (GAS_CONSTANT * kelvin * mol))
    }

    /// The temperature of air with this much water and heat. It is looked for between 0 °C and `highest_k`.
    pub fn temperature(&self, joules: f64, water: f64, highest_k: f64) -> Result<f64, GasError> {
        root([RANGE_K[0], highest_k], |kelvin| {
            Ok(self.enthalpy(kelvin, water)? - joules)
        })
    }

    /// Where water that evaporates into this air until it is full keeps its temperature.
    pub fn wet_bulb(&self, kelvin: f64, water: f64) -> Result<f64, GasError> {
        if water >= self.full(kelvin)? {
            return Ok(kelvin);
        }
        let had = self.enthalpy(kelvin, water)?;
        // Air with less heat than this would make ice.
        let full = self.full(RANGE_K[0])?;
        let least = self.enthalpy(RANGE_K[0], full)? - (full - water) * self.liquid(RANGE_K[0])?;
        within("air_enthalpy_j_kg", had, [least, f64::MAX])?;
        root([RANGE_K[0], kelvin], |bulb| {
            let full = self.full(bulb)?;
            Ok(self.enthalpy(bulb, full)? - had - (full - water) * self.liquid(bulb)?)
        })
    }

    /// What drives heat and vapor out of water of one temperature into air of another. First the heat that the water loses beyond that of the liquid
    /// that leaves it, J/kg of dry air: it warms the air, by the Lewis factor, and makes vapor. Then the vapor, kg/kg of dry air. Both times the
    /// transfer coefficient and the area are what flows.
    pub fn drive(&self, water_k: f64, air_k: f64, water: f64) -> Result<[f64; 2], GasError> {
        let [at_water, vapor] = [self.full(water_k)?, water.min(self.full(air_k)?)];
        let warming = self.dry(water_k)? - self.dry(air_k)?
            + vapor * (self.vapor(water_k)? - self.vapor(air_k)?)
            + (water - vapor) * (self.liquid(water_k)? - self.liquid(air_k)?);
        let latent = self.vapor(water_k)? - self.liquid(water_k)?;
        let humid = at_water - vapor;
        Ok([
            lewis_factor(at_water, vapor) * warming + humid * latent,
            humid,
        ])
    }
}

/// Heat transfer over mass transfer between water and air, by Bosnjakovic, as Erens and Dreyer print it (N&O Joernaal, April 1989, equation 30).
/// `at_water`: humidity of saturated air at the water's temperature.
pub fn lewis_factor(at_water: f64, water: f64) -> f64 {
    let ratio = (0.622 + at_water) / (0.622 + water);
    let still = det::exp(2.0 / 3.0 * det::ln(0.865));
    let excess = ratio - 1.0;
    // The quotient goes to one where the air is full.
    if excess.abs() < 1e-9 {
        still
    } else {
        still * excess / det::ln(ratio)
    }
}

/// How much a tower's fill transfers: `Me = number (water / air)^-exponent`, with both flows at their inlets. `Me` counts on the water's flow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    pub number: f64,
    pub exponent: f64,
    /// The flows for which the law was held against measurements. Others are refused.
    pub water_kg_s: [f64; 2],
    pub dry_air_kg_s: [f64; 2],
}

impl Fill {
    pub fn transfer_number(&self, water_kg_s: f64, dry_air_kg_s: f64) -> Result<f64, GasError> {
        let water = within("water_kg_s", water_kg_s, self.water_kg_s)?;
        let air = within("dry_air_kg_s", dry_air_kg_s, self.dry_air_kg_s)?;
        Ok(self.number * det::exp(-self.exponent * det::ln(water / air)))
    }
}
