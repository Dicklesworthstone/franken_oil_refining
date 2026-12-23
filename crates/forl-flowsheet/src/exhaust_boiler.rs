//! A boiler that a gas turbine heats with its exhaust: one pressure of steam, no burner of its own (RC-33.41).
//!
//! The gas first superheats and boils the water, then it warms the feed water until it boils. Where the boiling begins, the gas is a number of kelvin
//! hotter than the boiling water. That number, the pinch, belongs to one boiler. The first law does the rest, with FrankenSim's gases
//! (`forl_thermo_bridge::expansion`) and FrankenSim's steam (`forl_thermo_bridge::water`).
//!
//! [`from_chimney`] needs no pinch: it gives the steam that the first law leaves once the chimney's temperature is known. [`exhaust`] gives the turbine's
//! exhaust from its fuel, air and power, for a machine of which no pressure is known.
//!
//! `tests/exhaust_boiler.rs` holds all three against the flow sheets of one refinery, which were foretold before they were read. The forecasts fail,
//! because the sheets leave part of the fuel's heat without a place.
//!
//! Steam at a second pressure, a burner in the duct, water that condenses in the chimney, and the loss of pressure on both sides are not in here.

use forl_unitops::network::expansion::{HotGas, METHANE_KG, Moles, NITROGEN_KG};
use forl_unitops::network::gas::GasError;
use forl_unitops::network::water::{Saturation, steam_j_kg};
use std::fmt;

/// What a generator gives of the turbine's power.
/// numbers: published (NETL, cost and performance baseline, volume 5, 2023, page 139 of the file)
pub const GENERATOR: f64 = 0.986;
/// The higher over the lower heating value of the natural gas in that report.
/// numbers: published (NETL, volume 5, exhibit 2-4)
const HIGHER: f64 = 52_295.0 / 47_201.0;
/// Heat that a turbine loses to its surroundings, as a share of the fuel's lower heat.
/// numbers: published (NETL, volume 5, exhibit 3-62)
pub const LOST_BY_TURBINE: f64 = 10.0 / 1_056.0 * HIGHER;
/// The same for a turbine with its boiler and a steam turbine.
/// numbers: published (NETL, volume 5, exhibit 3-101)
pub const LOST_BY_BOTH: f64 = 26.0 / 2_513.0 * HIGHER;
/// The pinches that the law accepts, K. The rule of RC-33.41 set them before any answer was read.
/// numbers: invented
pub const PINCH_K: [f64; 2] = [3.0, 60.0];
/// Air and fuel count their heat from here, K.
/// numbers: exact
const STANDARD_K: f64 = 298.15;

/// Gas that flows: moles a second of nitrogen, oxygen, argon, carbon dioxide and water, and its temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    pub mol_s: Moles,
    pub kelvin: f64,
}

/// What goes into a gas turbine, and the power it gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fired {
    pub air_kg_s: f64,
    /// Kilograms in a kilogram of dry air.
    pub air_water: f64,
    pub air_k: f64,
    /// With its lower heating value, at 25 °C.
    pub fuel_w: f64,
    /// Whatever is heavier than methane with the same heat counts as nitrogen.
    pub fuel_kg_s: f64,
    /// Steam that is blown into the burner, with its enthalpy as in [`steam_j_kg`].
    pub injected_kg_s: f64,
    pub injected_j_kg: f64,
    /// Before the generator.
    pub shaft_w: f64,
    pub lost_w: f64,
}

/// The state of the water and steam. All steam leaves with the same pressure and temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    pub feed_k: f64,
    /// Where it boils.
    pub drum_pa: f64,
    pub steam_pa: f64,
    pub steam_k: f64,
    /// Boiling water that is let out to keep salt from building up.
    pub blowdown_kg_s: f64,
    /// Heat that the boiler loses to its surroundings.
    pub lost_w: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoilerOutlet {
    pub steam_kg_s: f64,
    pub chimney_k: f64,
    pub boils_k: f64,
    /// What water and steam took up.
    pub heat_w: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoilerError {
    /// A flow, heat or temperature that is negative or no number, or fuel that is lighter than methane with the same heat.
    InvalidOperation,
    /// The gas is no hotter than the steam should be, or has no heat left to make any.
    NoSteam,
    /// The feed water would have to cool the gas below its own temperature.
    ChimneyTooCold,
    /// A temperature, pressure or pinch outside its range, or no solution.
    Gas(GasError),
}

impl BoilerError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NoSteam | Self::ChimneyTooCold => Some(106),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for BoilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for BoilerError {}

impl From<GasError> for BoilerError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

fn sound(values: &[f64]) -> Result<(), BoilerError> {
    if values.iter().all(|v| v.is_finite() && *v >= 0.0) {
        Ok(())
    } else {
        Err(BoilerError::InvalidOperation)
    }
}

/// The exhaust of a turbine from what goes into it and the power it gives.
pub fn exhaust(gas: &HotGas, fired: &Fired) -> Result<Stream, BoilerError> {
    let Fired {
        air_kg_s,
        air_water,
        air_k,
        fuel_w,
        fuel_kg_s,
        injected_kg_s,
        injected_j_kg,
        shaft_w,
        lost_w,
    } = *fired;
    let given = [
        air_kg_s,
        air_water,
        air_k,
        fuel_w,
        fuel_kg_s,
        injected_kg_s,
        injected_j_kg,
        shaft_w,
        lost_w,
    ];
    sound(&given)?;
    let dry_kg_s = air_kg_s / (1.0 + air_water);
    let air = HotGas::air(air_water).map(|mol| mol * dry_kg_s);
    let burned = gas.burned(fuel_w)?;
    // Each mole of methane leaves one of carbon dioxide.
    let rest_kg_s = fuel_kg_s - burned[3] * METHANE_KG;
    if rest_kg_s < 0.0 {
        return Err(BoilerError::InvalidOperation);
    }
    let rest = [rest_kg_s / NITROGEN_KG, 0.0, 0.0, 0.0, 0.0];
    // A kilogram of vapor in a kilogram of dry air, less that air: the steam alone.
    let [dry, damp] = [0.0, 1.0].map(HotGas::air);
    let steam: Moles = std::array::from_fn(|i| (damp[i] - dry[i]) * injected_kg_s);
    let mol_s: Moles = std::array::from_fn(|i| air[i] + burned[i] + rest[i] + steam[i]);
    if mol_s.iter().any(|mol| *mol < 0.0) {
        return Err(BoilerError::InvalidOperation);
    }
    let above = |mol: &Moles, kelvin: f64| -> Result<f64, GasError> {
        Ok(gas.enthalpy(mol, kelvin)? - gas.enthalpy(mol, STANDARD_K)?)
    };
    // Steam counts from the vapor at 25 °C, like the water in the gas.
    let vapor = Saturation::at_temperature(STANDARD_K)?.vapor_j_kg;
    let brought = fuel_w + above(&air, air_k)? + injected_kg_s * (injected_j_kg - vapor);
    let kept = brought - shaft_w - lost_w + gas.enthalpy(&mol_s, STANDARD_K)?;
    let kelvin = gas.temperature(&mol_s, kept)?;
    Ok(Stream { mol_s, kelvin })
}

/// Joules that a kilogram takes up: from feed water to boiling, and from boiling to the steam that leaves.
struct Path {
    boils_k: f64,
    warms: f64,
    boils: f64,
}

fn path(water: &Water) -> Result<Path, BoilerError> {
    let Water {
        feed_k,
        drum_pa,
        steam_pa,
        steam_k,
        blowdown_kg_s,
        lost_w,
    } = *water;
    sound(&[feed_k, drum_pa, steam_pa, steam_k, blowdown_kg_s, lost_w])?;
    let drum = Saturation::at_pressure(drum_pa)?;
    if feed_k > drum.temperature_k || steam_pa > drum_pa {
        return Err(BoilerError::InvalidOperation);
    }
    Ok(Path {
        boils_k: drum.temperature_k,
        warms: drum.liquid_j_kg - Saturation::at_temperature(feed_k)?.liquid_j_kg,
        boils: steam_j_kg(steam_k, steam_pa)? - drum.liquid_j_kg,
    })
}

/// All steam that the first law leaves, kg/s, if the gas goes up the chimney with this temperature.
pub fn from_chimney(
    gas: &HotGas,
    from: &Stream,
    chimney_k: f64,
    water: &Water,
) -> Result<f64, BoilerError> {
    let Path { warms, boils, .. } = path(water)?;
    let given = gas.enthalpy(&from.mol_s, from.kelvin)? - gas.enthalpy(&from.mol_s, chimney_k)?;
    let steam = (given - water.lost_w - water.blowdown_kg_s * warms) / (warms + boils);
    if steam > 0.0 {
        Ok(steam)
    } else {
        Err(BoilerError::NoSteam)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ExhaustBoiler {
    pub gas: HotGas,
    /// How much hotter the gas is than the boiling water where the boiling begins, K.
    pub pinch_k: f64,
}

impl ExhaustBoiler {
    pub fn run(&self, from: &Stream, water: &Water) -> Result<BoilerOutlet, BoilerError> {
        if !(PINCH_K[0]..=PINCH_K[1]).contains(&self.pinch_k) {
            return Err(BoilerError::Gas(GasError::OutsideDomain {
                variable: "pinch_k",
                value: self.pinch_k,
                supported: PINCH_K,
            }));
        }
        let Path {
            boils_k,
            warms,
            boils,
        } = path(water)?;
        let begins = self.gas.enthalpy(&from.mol_s, boils_k + self.pinch_k)?;
        let given = self.gas.enthalpy(&from.mol_s, from.kelvin)? - begins - water.lost_w;
        if from.kelvin <= water.steam_k || given <= 0.0 {
            return Err(BoilerError::NoSteam);
        }
        let steam_kg_s = given / boils;
        let warmed = (steam_kg_s + water.blowdown_kg_s) * warms;
        let coldest = self.gas.enthalpy(&from.mol_s, water.feed_k)?;
        if begins - warmed <= coldest {
            return Err(BoilerError::ChimneyTooCold);
        }
        Ok(BoilerOutlet {
            steam_kg_s,
            chimney_k: self.gas.temperature(&from.mol_s, begins - warmed)?,
            boils_k,
            heat_w: given + warmed,
        })
    }
}
