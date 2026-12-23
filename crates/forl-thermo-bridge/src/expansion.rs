//! Gas that is compressed, burns methane and expands through a turbine (RC-33.39).
//!
//! The law is that of Morris (NASA TM 78653, 1978). A change of pressure without losses keeps the entropy, so `Σ n ∫ cp/T dT = Σ n R ln(p2/p1)`
//! (equations 1 to 4). The burner brings the gas to its temperature and loses no heat (15). The first nozzle of the turbine is choked, so that
//! `W √T / p` is a constant (16).
//!
//! Heats come from FrankenSim's gas records ([`crate::records`]). The gas is ideal and burns completely.

use crate::gas::{GasData, GasError};
use crate::moist_air::{AIR, DRY_AIR, WATER, molar, root, within};
use crate::records::{GAS_CONSTANT, HeatRecord, STANDARD_K};
use forl_qty::det;

/// Moles of nitrogen, oxygen, argon, carbon dioxide and water.
pub type Moles = [f64; 5];
const SPECIES: [&str; 5] = ["N2", "O2", "AR", "CO2", "H2O"];
/// What a mole of methane takes and gives.
const BURNED: Moles = [0.0, -2.0, 0.0, 1.0, 2.0];
/// Kilograms in a mole of methane (NASA CEA, thermo.inp, the record "CH4").
pub const METHANE_KG: f64 = 0.016_042_46;
/// Kilograms in a mole of nitrogen (NASA CEA, thermo.inp, the record "N2").
pub const NITROGEN_KG: f64 = 0.028_013_4;
/// Where a temperature is looked for, by our choice, K. A record that begins at 300 K keeps its first heat capacity below that.
const RANGE_K: [f64; 2] = [200.0, 2_000.0];

/// The gases that go through a gas turbine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HotGas {
    records: [HeatRecord; 5],
    /// Methane at 25 °C, J/mol.
    methane: f64,
}

impl HotGas {
    pub fn new(gas: &GasData) -> Result<Self, GasError> {
        let mut records = [gas.record(SPECIES[0])?; 5];
        for (slot, name) in records.iter_mut().zip(SPECIES) {
            *slot = gas.record(name)?;
        }
        Ok(Self {
            records,
            methane: molar(&gas.record("CH4")?, STANDARD_K)?,
        })
    }

    /// One kilogram of dry air with its water, kg.
    pub fn air(water: f64) -> Moles {
        SPECIES.map(|name| {
            let share = AIR.iter().find(|(gas, _)| *gas == name);
            share.map_or(water / WATER, |(_, share)| share / DRY_AIR)
        })
    }

    fn sum(
        &self,
        mol: &Moles,
        each: impl Fn(&HeatRecord) -> Result<f64, GasError>,
    ) -> Result<f64, GasError> {
        let mut pairs = self.records.iter().zip(mol);
        pairs.try_fold(0.0, |sum, (record, mol)| Ok(sum + mol * each(record)?))
    }

    /// Joules, heats of formation included.
    pub fn enthalpy(&self, mol: &Moles, kelvin: f64) -> Result<f64, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        self.sum(mol, |record| molar(record, kelvin))
    }

    /// The entropy function `Σ n ∫ cp/T dT`, J/K. Only differences mean something.
    pub fn entropy(&self, mol: &Moles, kelvin: f64) -> Result<f64, GasError> {
        within("temperature_k", kelvin, RANGE_K)?;
        self.sum(mol, |record| {
            let begins = record.range_k()[0];
            let inside = kelvin.max(begins);
            let refused = |error| GasError::Refused(format!("{error:?}"));
            let below = record.heat_capacity(inside).map_err(refused)? * det::ln(kelvin / inside);
            Ok(record.entropy(inside).map_err(refused)? + below)
        })
    }

    /// The temperature at which the gas holds so many joules.
    pub fn temperature(&self, mol: &Moles, joules: f64) -> Result<f64, GasError> {
        root(RANGE_K, |kelvin| Ok(self.enthalpy(mol, kelvin)? - joules))
    }

    /// Where a change of its pressure by this ratio brings the gas without losses, K.
    pub fn lossless(&self, mol: &Moles, kelvin: f64, ratio: f64) -> Result<f64, GasError> {
        within("pressure_ratio", ratio, [f64::MIN_POSITIVE, f64::MAX])?;
        let gained = GAS_CONSTANT * mol.iter().sum::<f64>() * det::ln(ratio);
        let wanted = self.entropy(mol, kelvin)? + gained;
        root(RANGE_K, |kelvin| Ok(self.entropy(mol, kelvin)? - wanted))
    }

    /// What the gas gains and loses, in moles, when so many joules of fuel burn in it. The fuel is methane, and its heat counts at 25 °C with water as
    /// vapor (RC-33.41).
    pub fn burned(&self, joules: f64) -> Result<Moles, GasError> {
        within("fuel_heat_j", joules, [0.0, f64::MAX])?;
        let methane = joules / (self.methane - self.enthalpy(&BURNED, STANDARD_K)?);
        Ok(BURNED.map(|mol| methane * mol))
    }

    /// The moles of methane at 25 °C that bring gas with so many joules to a temperature, and the gas afterwards.
    pub fn burn(&self, mol: &Moles, joules: f64, kelvin: f64) -> Result<(f64, Moles), GasError> {
        let released = self.methane - self.enthalpy(&BURNED, kelvin)?;
        let methane = (self.enthalpy(mol, kelvin)? - joules) / released;
        // Gas that is hotter already would need less than none, and no more burns than there is oxygen for.
        within("methane_mol", methane, [0.0, mol[1] / -BURNED[1]])?;
        Ok((
            methane,
            std::array::from_fn(|i| mol[i] + methane * BURNED[i]),
        ))
    }
}

/// What a choked nozzle lets through, kg/s. `number` is `W √T / p` in kg √K / (s Pa).
pub fn choked(number: f64, pascal: f64, kelvin: f64) -> f64 {
    number * pascal / det::sqrt(kelvin)
}
