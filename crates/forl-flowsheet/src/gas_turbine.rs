//! A gas turbine: air is compressed, methane burns in it, and the hot gas drives the compressor and a generator (RC-33.39).
//!
//! The first law, FrankenSim's gas data and Morris's cycle (NASA TM 78653, `forl_thermo_bridge::expansion`) give the exhaust and the power from the weather,
//! the compressor's discharge pressure and the temperature before the turbine. Three numbers belong to one machine: the efficiencies of compressor and
//! turbine, and how much its first nozzle lets through. The burner's loss of pressure, cooling air, bearings and the generator are in them. Measured hours
//! cannot tell a better compressor from a smaller machine, so the compressor's number has to come from somewhere else.
//!
//! [`TURKEY`] belongs to one machine in Turkey and holds for no other. `tests/gas_turbine.rs` holds it against two later years that were foretold before
//! they were read.
//!
//! Guide vanes, starts, stops, soot on the blades, carbon monoxide and nitrogen oxides are not in here. The fuel is methane, whatever the plant burns.

use forl_unitops::network::expansion::{HotGas, METHANE_KG, Moles, choked};
use forl_unitops::network::gas::GasError;
use std::fmt;

/// What belongs to one machine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    /// Work without losses over work done.
    pub compressor: f64,
    /// Work done over work without losses.
    pub turbine: f64,
    /// Gas flow times the root of its temperature over its pressure at the first nozzle, kg √K / (s Pa).
    pub nozzle: f64,
    /// The temperatures before the turbine and the ratios of pressure for which the numbers were held against measurements. Others are refused.
    pub fired_k: [f64; 2],
    pub ratio: [f64; 2],
}

/// A gas turbine in the north-west of Turkey, from its hourly record (UCI dataset 551, CC BY 4.0).
/// numbers: fitted (exhaust and yield of every tenth hour of 2011 to 2013 in UCI dataset 551)
pub const TURKEY: Machine = Machine {
    // numbers: published (Kotowicz and others 2016, figure 5, cautious case at a pressure ratio of 12)
    compressor: 0.89,
    // numbers: fitted (exhaust and yield of every tenth hour of 2011 to 2013 in UCI dataset 551)
    turbine: 0.891_72,
    nozzle: 1.252_453e-2,
    // numbers: published (the lowest and highest of every tenth hour of 2011 to 2015 in UCI dataset 551)
    fired_k: [1_284.8, 1_374.0],
    ratio: [9.8, 14.9],
};

/// What comes to the machine and what its operators set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurbineInlet {
    pub air_k: f64,
    /// Kilograms in a kilogram of dry air.
    pub water: f64,
    /// Behind the filter.
    pub air_pa: f64,
    pub discharge_pa: f64,
    /// The gas before the turbine.
    pub fired_k: f64,
    /// Behind the turbine.
    pub exhaust_pa: f64,
}

/// What leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurbineOutlet {
    pub power_w: f64,
    pub exhaust_k: f64,
    pub exhaust_kg_s: f64,
    /// Moles a second of nitrogen, oxygen, argon, carbon dioxide and water.
    pub exhaust: Moles,
    pub compressed_k: f64,
    /// With its water.
    pub air_kg_s: f64,
    pub methane_kg_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TurbineError {
    /// A pressure or number that is not positive, an efficiency above one, or a discharge pressure that is not above both others.
    InvalidOperation,
    /// The compressor would take all that the turbine gives.
    NoPower,
    /// A temperature or pressure outside its range, more methane than the air can burn, or no solution.
    Gas(GasError),
}

impl TurbineError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NoPower => Some(106),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for TurbineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TurbineError {}

impl From<GasError> for TurbineError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

fn covered(variable: &'static str, value: f64, supported: [f64; 2]) -> Result<(), GasError> {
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

#[derive(Clone, Copy, Debug)]
pub struct GasTurbine {
    pub gas: HotGas,
    pub machine: Machine,
}

impl GasTurbine {
    fn sound(&self, inlet: &TurbineInlet) -> bool {
        let Machine {
            compressor,
            turbine,
            nozzle,
            ..
        } = self.machine;
        let positive = [
            compressor,
            turbine,
            nozzle,
            inlet.air_k,
            inlet.air_pa,
            inlet.exhaust_pa,
        ];
        positive.iter().all(|v| v.is_finite() && *v > 0.0)
            && compressor <= 1.0
            && turbine <= 1.0
            && inlet.water.is_finite()
            && inlet.water >= 0.0
            && inlet.discharge_pa > inlet.air_pa
            && inlet.discharge_pa > inlet.exhaust_pa
    }

    pub fn run(&self, inlet: &TurbineInlet) -> Result<TurbineOutlet, TurbineError> {
        if !self.sound(inlet) {
            return Err(TurbineError::InvalidOperation);
        }
        let ratio = inlet.discharge_pa / inlet.air_pa;
        covered("fired_k", inlet.fired_k, self.machine.fired_k)?;
        covered("pressure_ratio", ratio, self.machine.ratio)?;
        // Everything up to the flow counts for one kilogram of dry air.
        let air = HotGas::air(inlet.water);
        let came = self.gas.enthalpy(&air, inlet.air_k)?;
        let ideal_k = self.gas.lossless(&air, inlet.air_k, ratio)?;
        let taken = (self.gas.enthalpy(&air, ideal_k)? - came) / self.machine.compressor;
        let (methane, hot) = self.gas.burn(&air, came + taken, inlet.fired_k)?;
        let fired = self.gas.enthalpy(&hot, inlet.fired_k)?;
        let expands = inlet.exhaust_pa / inlet.discharge_pa;
        let ideal_k = self.gas.lossless(&hot, inlet.fired_k, expands)?;
        let given = (fired - self.gas.enthalpy(&hot, ideal_k)?) * self.machine.turbine;
        if given <= taken {
            return Err(TurbineError::NoPower);
        }
        let leaves_kg = 1.0 + inlet.water + methane * METHANE_KG;
        let exhaust_kg_s = choked(self.machine.nozzle, inlet.discharge_pa, inlet.fired_k);
        let dry_kg_s = exhaust_kg_s / leaves_kg;
        Ok(TurbineOutlet {
            power_w: dry_kg_s * (given - taken),
            exhaust_k: self.gas.temperature(&hot, fired - given)?,
            exhaust_kg_s,
            exhaust: hot.map(|mol| mol * dry_kg_s),
            compressed_k: self.gas.temperature(&air, came + taken)?,
            air_kg_s: dry_kg_s * (1.0 + inlet.water),
            methane_kg_s: dry_kg_s * methane * METHANE_KG,
        })
    }
}
