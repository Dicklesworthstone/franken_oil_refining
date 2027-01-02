//! Steam between an oil's trays, counted from liquid water at 0 °C.
//!
//! The tower itself counts from another zero, and nobody has to boil the steam that it gets. Whoever asks a heater for the steam of water that
//! comes with the oil needs this one.

use super::tower::WATER_KG_KMOL;
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::water::Saturation;

/// Steam that boils at one temperature, and from there on is a gas that obeys the ideal law.
pub struct Steam {
    gas: GasData,
    /// Steam that boils there, J/kg, and what the gas data say of steam as hot as that.
    boiled: [f64; 2],
}

impl Steam {
    pub fn boiling_at(kelvin: f64) -> Result<Self, GasError> {
        let gas = GasData::gri30()?;
        let boiled = [
            Saturation::at_temperature(kelvin)?.vapor_j_kg,
            bare(&gas, kelvin)?,
        ];
        Ok(Self { gas, boiled })
    }

    pub fn j_kg(&self, kelvin: f64) -> Result<f64, GasError> {
        Ok(self.boiled[0] + bare(&self.gas, kelvin)? - self.boiled[1])
    }
}

fn bare(gas: &GasData, kelvin: f64) -> Result<f64, GasError> {
    Ok(gas.enthalpy_j(kelvin, &[("H2O", 1_000.0)])? / WATER_KG_KMOL)
}
