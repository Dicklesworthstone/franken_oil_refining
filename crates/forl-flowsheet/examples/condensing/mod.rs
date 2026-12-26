//! The condenser behind the turbine of `crude_refinery.rs`: tubes with cooling water in them, and a pressure that follows from the steam and the water
//! (RC-33.82).
//!
//! - **The tubes** are a copy: diameters, length, passes and brass of the condenser in a Polish power plant of 200 MW, with what twelve condensers in service
//!   kept of the film (`forl_flowsheet::condenser::IN_SERVICE`).
//! - **Their number** is the refinery's own. It is the least with which the most steam that the turbine's last part swallows condenses at no more than the
//!   0.05 bar of Taranto's design ([`BEHIND_PA`]), with water that comes at 16 °C and leaves at 27 °C.
//! - **The water** takes the same joules in every kilogram, whatever its temperature, as everywhere at the tower (`cooling`). So its flow follows the heat, and
//!   with much steam it runs faster through the tubes than they are built for.
//! - **The pressure** is the one at which both agree: the last part of the turbine gives its power against it, what is left condenses, and the water takes
//!   that heat.
//!
//! Air that leaks in, dirt that grows and the loss of the steam that leaves the last blades are missing.
//!
//! numbers: published (tests/fixtures/plant; the number of tubes follows from the turbine)

use super::own_gas::FULL_KG_S;
use super::pumps;
use super::refinery::plant::plant;
use forl_flowsheet::condenser::{
    Condenser, CondenserError, CondenserInlet, CondenserOutlet, IN_SERVICE,
};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::moist_air::root;
use forl_flowsheet::network::tube::{LiquidWater, Tube};
use forl_flowsheet::network::water::{Saturation, Steam};
use forl_flowsheet::steam_turbine::{End, Fall, Part, Size};

/// In each pass: the least that keep the design's pressure.
pub const TUBES: u32 = 888;
/// The steam is at least so much warmer than the water that comes, K. The water takes eleven times as much, so no answer lies below.
/// numbers: solver
const LEAST_K: f64 = 1.0;
/// Where the search ends: above it the condenser would stand under more than one atmosphere.
/// numbers: solver
const HOTTEST_K: f64 = 373.15;
/// A BTU for each pound and °F, a pound and a foot.
/// numbers: exact
const BTU_LB_F: f64 = 4_186.8;
const POUND_KG: f64 = 0.453_592_37;
const FOOT_M: f64 = 0.3048;

/// The last part of the turbine and its condenser in one hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condensed {
    pub fall: Fall,
    pub leaves: CondenserOutlet,
    pub cold_k: f64,
    pub water_kg_s: f64,
    /// In the tubes, as the water comes.
    pub water_m_s: f64,
}

pub fn water_pa() -> f64 {
    plant("condenser/poland-200", "water_pressure") * 1e5
}

pub fn condenser(tubes_a_pass: u32) -> Condenser {
    let own = |quantity: &str| plant("condenser/poland-200", quantity);
    let brass = plant("condenser/admiralty", "conductivity") * BTU_LB_F * POUND_KG;
    Condenser {
        tube: Tube {
            outer_m: own("outer_diameter") / 1e3,
            inner_m: own("inner_diameter") / 1e3,
            metal_w_m_k: brass / FOOT_M / 3_600.0,
            fouling_m2_k_w: 0.0,
        },
        tubes_a_pass,
        passes: own("passes") as u32,
        length_m: own("length") / 1e3,
        factor: IN_SERVICE,
    }
}

/// `before` is the steam that comes to the last part, all `kg_s` of it.
pub fn run(before: &Steam, kg_s: f64, cold_k: f64) -> Result<Condensed, GasError> {
    with(TUBES, before, kg_s, cold_k)
}

pub fn with(
    tubes_a_pass: u32,
    before: &Steam,
    kg_s: f64,
    cold_k: f64,
) -> Result<Condensed, GasError> {
    let condenser = condenser(tubes_a_pass);
    let water_pa = water_pa();
    let at = |steam_k: f64| -> Result<(Fall, f64, f64, CondenserOutlet), GasError> {
        let line = Saturation::at_temperature(steam_k)?;
        let part = Part {
            pascal: line.pressure_pa,
            end: End::Condenser,
            size: Size::Flow(FULL_KG_S[2]),
        };
        let fall = part.turns_beside_a_valve(before, kg_s)?;
        let heat_w = kg_s * (fall.behind.j_kg - pumps::condensate_j_kg(line.pressure_pa)?);
        let water_kg_s = pumps::water_kg_s(heat_w)?;
        let inlet = CondenserInlet {
            steam_k,
            cold_k,
            water_kg_s,
            water_pa,
        };
        let leaves = condenser.run(&inlet).map_err(|error| match error {
            CondenserError::Gas(error) => error,
            _ => outside(kg_s),
        })?;
        Ok((fall, heat_w, water_kg_s, leaves))
    };
    let miss = |steam_k: f64| {
        let (_, heat_w, _, leaves) = at(steam_k)?;
        Ok(leaves.heat_w / heat_w - 1.0)
    };
    let hottest = miss(HOTTEST_K)?;
    if hottest.is_nan() || hottest < 0.0 {
        return Err(outside(kg_s));
    }
    let steam_k = root([cold_k + LEAST_K, HOTTEST_K], miss)?;
    let (fall, _, water_kg_s, leaves) = at(steam_k)?;
    let tube = condenser.tube.inner_m;
    let across_m2 = f64::from(tubes_a_pass) * std::f64::consts::PI / 4.0 * tube * tube;
    let kg_m3 = LiquidWater::at(cold_k, water_pa)?.kg_m3;
    Ok(Condensed {
        fall,
        leaves,
        cold_k,
        water_kg_s,
        water_m_s: water_kg_s / kg_m3 / across_m2,
    })
}

/// More steam than the condenser takes below one atmosphere, or none.
fn outside(kg_s: f64) -> GasError {
    GasError::OutsideDomain {
        variable: "steam for the condenser, more than 0 kg/s and what condenses below 100 °C",
        value: kg_s,
        supported: [0.0, f64::INFINITY],
    }
}
