//! What a cracker's regenerator sends up its chimney, and how hot its bed gets (RC-33.59).
//!
//! [`burn`] turns a coke and an amount of air into flue gas, atom by atom. [`Regenerator::bed`] finds the temperature at which the first law closes: the heat
//! of burning warms the gas from the air's temperature, and the catalyst from the stripper's. The heats are those of FrankenSim's gas records and of NASA's
//! record for sulfur dioxide.
//!
//! **What this cannot do.** Six runs of commercial crackers were foretold before their beds were read (`tests/cracker_chimney.rs`). The beds are missed by
//! 35 K, where 12 were allowed. Three of them come out 48 K too hot. All heat of the flue gas is counted for the bed, also that of carbon monoxide which burns
//! above it.

use crate::coker::Elements;
use forl_unitops::network::gas::{GasData, GasError};
use forl_unitops::network::moist_air::root;
use forl_unitops::network::records::{HeatRecord, sulfur_dioxide};

/// Moles of oxygen in a mole of dry air. The rest counts as nitrogen.
/// numbers: published (NASA CEA, thermo.inp, the record "Air")
pub const OXYGEN_IN_AIR: f64 = 0.209_476;
/// Coke and catalyst count their heat from here, K.
/// numbers: exact
const STANDARD_K: f64 = 298.15;
/// Where a bed is looked for, K.
/// numbers: solver
const LOOKED_FOR_K: [f64; 2] = [300.0, 2000.0];
/// numbers: exact
const MOLES: f64 = 1000.0;

/// What burns, for one and the same span of time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    /// Kilograms. Its metals stay on the catalyst.
    pub coke: Elements,
    /// Kilomoles of dry air.
    pub air: f64,
    /// The part of the carbon that leaves as monoxide, 0 to 1.
    pub monoxide: f64,
}

/// Kilomoles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlueGas {
    pub carbon_dioxide: f64,
    pub carbon_monoxide: f64,
    pub oxygen: f64,
    pub sulfur_dioxide: f64,
    pub nitrogen: f64,
    pub water: f64,
}

impl FlueGas {
    /// Without its water, as a laboratory analyses it.
    pub fn dry(&self) -> f64 {
        self.carbon_dioxide
            + self.carbon_monoxide
            + self.oxygen
            + self.sulfur_dioxide
            + self.nitrogen
    }
}

/// What takes up the heat besides the gas, for the same span of time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Through {
    pub catalyst_kg: f64,
    pub catalyst_j_kg_k: f64,
    pub coke_j_kg_k: f64,
    /// Catalyst and coke come from the stripper with this temperature.
    pub stripper_k: f64,
    pub air_k: f64,
    pub lost_j: f64,
}

fn sound(variable: &'static str, values: &[f64]) -> Result<(), GasError> {
    let mut wrong = values.iter().filter(|v| !(v.is_finite() && **v >= 0.0));
    wrong.next().map_or(Ok(()), |&value| {
        Err(GasError::OutsideDomain {
            variable,
            value,
            supported: [0.0, f64::MAX],
        })
    })
}

/// The flue gas of a coke. `grams` in a mole of each element. Refuses air that does not hold enough oxygen.
pub fn burn(fire: &Fire, grams: Elements) -> Result<FlueGas, GasError> {
    let Fire {
        coke,
        air,
        monoxide,
    } = *fire;
    sound("coke of a regenerator, kg", &coke)?;
    sound("air of a regenerator, kmol", &[air])?;
    if !(0.0..=1.0).contains(&monoxide) {
        return Err(GasError::OutsideDomain {
            variable: "part of the carbon that leaves as monoxide",
            value: monoxide,
            supported: [0.0, 1.0],
        });
    }
    let kmol: Elements = std::array::from_fn(|i| coke[i] / grams[i]);
    let [carbon, hydrogen, sulfur, nitrogen, oxygen, ..] = kmol;
    // Moles of oxygen. Four of hydrogen take one. numbers: exact
    let taken = carbon * (1.0 - monoxide / 2.0) + hydrogen / 4.0 + sulfur - oxygen / 2.0;
    let left = OXYGEN_IN_AIR * air - taken;
    if left < 0.0 {
        return Err(GasError::OutsideDomain {
            variable: "air of a regenerator, kmol",
            value: air,
            supported: [taken / OXYGEN_IN_AIR, f64::MAX],
        });
    }
    Ok(FlueGas {
        carbon_dioxide: carbon * (1.0 - monoxide),
        carbon_monoxide: carbon * monoxide,
        oxygen: left,
        sulfur_dioxide: sulfur,
        nitrogen: nitrogen / 2.0 + (1.0 - OXYGEN_IN_AIR) * air,
        water: hydrogen / 2.0,
    })
}

/// The gases of a regenerator with their heats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regenerator {
    carbon_dioxide: HeatRecord,
    carbon_monoxide: HeatRecord,
    oxygen: HeatRecord,
    sulfur_dioxide: HeatRecord,
    nitrogen: HeatRecord,
    water: HeatRecord,
}

impl Regenerator {
    pub fn new(data: &GasData) -> Result<Self, GasError> {
        Ok(Self {
            carbon_dioxide: data.record("CO2")?,
            carbon_monoxide: data.record("CO")?,
            oxygen: data.record("O2")?,
            sulfur_dioxide: sulfur_dioxide(),
            nitrogen: data.record("N2")?,
            water: data.record("H2O")?,
        })
    }

    /// Joules in a gas, with its heat of formation.
    pub fn heat(&self, gas: &FlueGas, kelvin: f64) -> Result<f64, GasError> {
        let parts = [
            (gas.carbon_dioxide, &self.carbon_dioxide),
            (gas.carbon_monoxide, &self.carbon_monoxide),
            (gas.oxygen, &self.oxygen),
            (gas.sulfur_dioxide, &self.sulfur_dioxide),
            (gas.nitrogen, &self.nitrogen),
            (gas.water, &self.water),
        ];
        parts.iter().try_fold(0.0, |sum, (kmol, record)| {
            let each = record
                .enthalpy(kelvin)
                .map_err(|_| GasError::OutsideDomain {
                    variable: "temperature of a regenerator's gas, K",
                    value: kelvin,
                    supported: record.range_k(),
                })?;
            Ok(sum + kmol * MOLES * each)
        })
    }

    /// The bed's temperature, K. The coke is graphite, hydrogen gas and rhombic sulfur in its heat of formation, so it brings none.
    pub fn bed(&self, fire: &Fire, through: &Through, grams: Elements) -> Result<f64, GasError> {
        let gas = burn(fire, grams)?;
        let Through {
            catalyst_kg,
            catalyst_j_kg_k,
            coke_j_kg_k,
            stripper_k,
            air_k,
            lost_j,
        } = *through;
        let given = [
            catalyst_kg,
            catalyst_j_kg_k,
            coke_j_kg_k,
            stripper_k,
            lost_j,
        ];
        sound("what a regenerator is given", &given)?;
        let air = FlueGas {
            carbon_dioxide: 0.0,
            carbon_monoxide: 0.0,
            oxygen: OXYGEN_IN_AIR * fire.air,
            sulfur_dioxide: 0.0,
            nitrogen: (1.0 - OXYGEN_IN_AIR) * fire.air,
            water: 0.0,
        };
        let coke_kg: f64 = fire.coke.iter().sum();
        let brought =
            self.heat(&air, air_k)? + coke_kg * coke_j_kg_k * (stripper_k - STANDARD_K) - lost_j;
        root(LOOKED_FOR_K, |kelvin| {
            let taken = catalyst_kg * catalyst_j_kg_k * (kelvin - stripper_k);
            Ok(self.heat(&gas, kelvin)? + taken - brought)
        })
    }
}
