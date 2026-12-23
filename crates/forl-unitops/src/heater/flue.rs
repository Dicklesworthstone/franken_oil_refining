//! What a fired heater loses up its stack, from the fuel, the oxygen in the dry flue gas and two temperatures (§16.5, RC-33.26).
//!
//! The fuel burns completely, with as much air as the oxygen in the flue gas asks for. Its heating value is the higher one, all water leaves as
//! vapor, and sulfur dioxide counts as carbon dioxide in the heat. What the firebox loses through its walls is not in here.
//!
//! At a stack in Detroit with metered fuel it foretells flow, water and carbon dioxide within 4%, if the water in the air is added (RC-33.30). No
//! plant confirms the lost heat yet: the one heater that it was tried on burned more fuel than it foretold (docs/twin.md).

use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::records::liquid_water;
use std::fmt;

/// Moles of oxygen in a mole of dry air. The rest counts as nitrogen.
/// numbers: published (NASA CEA, thermo.inp, the record "Air")
pub const AIR_OXYGEN: f64 = 0.209_476;
/// All heats count from here, K.
const BASE_K: f64 = 300.0; // numbers: exact (the gas data begin here)
/// Colder air is refused, K.
const COLDEST_K: f64 = 223.15; // numbers: invented

/// Atoms that a fuel brings with each joule of its higher heating value, mol.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fuel {
    pub carbon: f64,
    pub hydrogen: f64,
    pub sulfur: f64,
    pub oxygen: f64,
    pub nitrogen: f64,
}

/// What leaves with each joule of the fuel's higher heating value, mol.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlueGas {
    pub carbon_dioxide: f64,
    pub sulfur_dioxide: f64,
    pub water: f64,
    pub nitrogen: f64,
    pub oxygen: f64,
    /// Dry air that came in.
    pub air: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FlueError {
    /// An amount that is negative or not finite, or nothing that burns.
    InvalidFuel,
    /// Oxygen or a temperature outside its range, or a refusal of the gas data.
    Gas(GasError),
}

impl FlueError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidFuel => Some(902),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for FlueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFuel => write!(f, "invalid fuel"),
            Self::Gas(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for FlueError {}

impl From<GasError> for FlueError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

fn within(variable: &'static str, value: f64, supported: [f64; 2]) -> Result<(), GasError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(())
    } else {
        Err(GasError::OutsideDomain {
            variable,
            value,
            supported,
        })
    }
}

impl FlueGas {
    /// `oxygen`: its share of the dry flue gas.
    pub fn new(fuel: &Fuel, oxygen: f64) -> Result<Self, FlueError> {
        let Fuel {
            carbon: c,
            hydrogen: h,
            sulfur: s,
            oxygen: o,
            nitrogen: n,
        } = *fuel;
        let needed = c + h / 4.0 + s - o / 2.0; // numbers: exact
        let amounts = [c, h, s, o, n].iter().all(|v| v.is_finite() && *v >= 0.0);
        if !(amounts && c + h > 0.0 && needed > 0.0) {
            return Err(FlueError::InvalidFuel);
        }
        // Gas with as much oxygen as the air has would be air.
        within("oxygen", oxygen, [0.0, AIR_OXYGEN.next_down()])?;
        let inert = 1.0 / AIR_OXYGEN - 1.0;
        let burned = c + s + n / 2.0 + needed * inert;
        let spare = oxygen * burned / (1.0 - oxygen / AIR_OXYGEN);
        Ok(Self {
            carbon_dioxide: c,
            sulfur_dioxide: s,
            water: h / 2.0,
            nitrogen: n / 2.0 + (needed + spare) * inert,
            oxygen: spare,
            air: (needed + spare) / AIR_OXYGEN,
        })
    }

    pub fn dry(&self) -> f64 {
        self.carbon_dioxide + self.sulfur_dioxide + self.nitrogen + self.oxygen
    }

    /// The share of the higher heating value that goes up the stack.
    pub fn loss(&self, gas: &GasData, stack_k: f64, air_k: f64) -> Result<f64, FlueError> {
        within("air_k", air_k, [COLDEST_K, f64::MAX])?;
        within("stack_k", stack_k, [air_k, f64::MAX])?;
        let air = [
            ("O2", self.air * AIR_OXYGEN),
            ("N2", self.air * (1.0 - AIR_OXYGEN)),
        ];
        // Below 300 K the air keeps the heat capacity that it has there.
        let at = air_k.max(BASE_K + 1.0); // numbers: solver
        let warmed = gas.enthalpy_j(at, &air)? - gas.enthalpy_j(BASE_K, &air)?;
        let brought = warmed / (at - BASE_K) * (air_k - BASE_K);
        let dry = [
            ("CO2", self.carbon_dioxide + self.sulfur_dioxide),
            ("N2", self.nitrogen),
            ("O2", self.oxygen),
        ];
        let wet = [dry[0], dry[1], dry[2], ("H2O", self.water)];
        // The heating value counts the water as a liquid.
        let liquid = liquid_water()
            .enthalpy(BASE_K)
            .map_err(|error| GasError::Refused(format!("{error:?}")))?;
        let leaves = gas.enthalpy_j(stack_k, &wet)? - gas.enthalpy_j(BASE_K, &dry)?;
        Ok(leaves - self.water * liquid - brought)
    }
}
