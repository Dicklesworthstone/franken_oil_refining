//! The cold that cooling water cannot give: a loop of propane in `crude_refinery.rs` (RC-33.83).
//!
//! - **Two places are too cold for water.** The vapor at the head of `STABILIZER` condenses at 285 K, and the drum `RECONTACT2` stands at 283 K. Water takes the
//!   stabilizer's head as far down as it takes everything else in this refinery, to 311 K, and propane takes the rest and all of the drum's heat.
//! - **The loop** has four corners. Propane boils [`APPROACH_K`] below the colder place and comes to the machine as vapor that is just dry. The machine lifts it
//!   to the pressure at which it condenses at 311 K. It leaves the condenser as a liquid that is about to boil, and a valve lets it down again.
//! - **The machine** needs what `forl_flowsheet::chiller` says, its motor included, and all of that ends in the propane. The law was set on two small machines.
//!   This one moves some forty times the vapor of the largest that it was held against. Its vapor has no superheat, and the law's points have 4.8 K or more.
//! - **Where the water is warmer** than 16 °C, both temperatures of 311 K rise with it (`weather_year.rs`).
//!
//! Several stages with a drum between them, cold that products give back to feeds, oil and leaks are missing.
//!
//! numbers: invented (how much colder the propane is than what it cools)

use super::own_gas::HOUR_S;
use super::refinery::joints::COOLED_K;
use forl_flowsheet::chiller::efficiency;
use forl_flowsheet::light_column::ColumnError;
use forl_flowsheet::light_column::kernel::ColumnRun;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, RANGE_PA, Side, Split};
use forl_flowsheet::network::records::GAS_CONSTANT;
use forl_flowsheet::network::{det, moist_air::root};

/// How much colder than the colder of the two places the propane boils, K. No source was found.
/// numbers: invented
pub const APPROACH_K: f64 = 5.0;
const PURE: [f64; 1] = [1.0];

/// The vapor that comes to the stabilizer's condenser in a second, and what it is behind it.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub names: Vec<String>,
    pub shares: Vec<f64>,
    pub mol_s: f64,
    pub pascal: f64,
    pub behind: Split,
    /// What the condenser takes, W.
    pub heat_w: f64,
}

impl Head {
    /// Of a column's hour whose condenser stands under this pressure.
    pub fn of(run: &ColumnRun, pascal: f64) -> Self {
        let settled = &run.settled;
        Self {
            names: run.names.clone(),
            shares: settled.vapor[0].clone(),
            mol_s: settled.vapor_mol_s[0] / HOUR_S,
            pascal,
            behind: settled.overhead.clone(),
            heat_w: settled.condenser_w / HOUR_S,
        }
    }
}

/// Propane between two parts of the loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub pascal: f64,
    pub kelvin: f64,
    pub kg_m3: f64,
    /// Above the ideal gas at 25 °C.
    pub j_kg: f64,
    /// Kilograms of vapor in a kilogram.
    pub vapor: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cold {
    /// What comes to the stabilizer's condenser.
    pub head: Head,
    /// Down to which water takes that, and at which the propane condenses.
    pub water_k: f64,
    /// What water and what propane take of the stabilizer's head, W.
    pub head_w: [f64; 2],
    /// Of the second drum, W.
    pub drum_w: f64,
    pub kg_s: f64,
    /// Before the machine, behind it, behind the condenser and behind the valve.
    pub corners: [Corner; 4],
    /// Work without losses over electricity.
    pub efficiency: f64,
    /// Electricity, W.
    pub watt: f64,
}

impl Cold {
    /// What the propane takes in, W.
    pub fn taken_w(&self) -> f64 {
        self.head_w[1] + self.drum_w
    }

    /// What it gives to the water, W.
    pub fn given_w(&self) -> f64 {
        self.kg_s * (self.corners[1].j_kg - self.corners[2].j_kg)
    }

    /// How far the loop's books are open, as a share: cold and electricity come in, and the condenser lets them out.
    pub fn gap(&self) -> f64 {
        (self.taken_w() + self.watt) / self.given_w() - 1.0
    }
}

fn propane() -> Result<Hydrocarbons, GasError> {
    Hydrocarbons::new(&["propane"])
}

/// The pressure under which propane boils at this temperature, Pa.
pub fn boils_under(propane: &Hydrocarbons, kelvin: f64) -> Result<f64, GasError> {
    let ends = RANGE_PA.map(det::ln);
    let line = root(ends, |line| {
        // The logarithm's end may lie a last digit outside the range.
        let pascal = det::exp(line).clamp(RANGE_PA[0], RANGE_PA[1]);
        Ok(propane.boils(pascal, &PURE)?.0 - kelvin)
    })?;
    Ok(det::exp(line))
}

/// `drum`: the heat that the second drum has to lose, W, and its temperature, K. `warmer_k`: how much warmer than 16 °C the cooling water is.
pub fn run(head: Head, drum: [f64; 2], warmer_k: f64) -> Result<Cold, ColumnError> {
    with(APPROACH_K, head, drum, warmer_k)
}

pub fn with(
    approach_k: f64,
    head: Head,
    [drum_w, drum_k]: [f64; 2],
    warmer_k: f64,
) -> Result<Cold, ColumnError> {
    let water_k = COOLED_K + warmer_k;
    let coldest_k = drum_k.min(head.behind.kelvin);
    let sound = |x: f64| x.is_finite() && x > 0.0;
    if !(sound(drum_w) && sound(head.mol_s) && sound(approach_k) && coldest_k < water_k) {
        return Err(ColumnError::InvalidOperation);
    }
    let names: Vec<&str> = head.names.iter().map(String::as_str).collect();
    let between = Hydrocarbons::new(&names)?.split(water_k, head.pascal, &head.shares)?;
    let colder_w = head.mol_s * (between.j_mol - head.behind.j_mol);
    let head_w = [head.heat_w - colder_w, colder_w];
    if !head_w.into_iter().all(sound) {
        return Err(ColumnError::InvalidOperation);
    }

    let propane = propane()?;
    let kg_mol = propane.kg_mol()[0];
    let cold_k = coldest_k - approach_k;
    let [low, high] = [
        boils_under(&propane, cold_k)?,
        boils_under(&propane, water_k)?,
    ];
    let before = propane.vapor(cold_k, low, &PURE)?;
    let lossless = propane.raised_without_loss(&before, high, &PURE)?;
    let efficiency = efficiency([low, high], 0.0)?;
    let work = (lossless.j_mol - before.j_mol) / efficiency;
    let held = before.j_mol + work;
    let behind = propane.vapor_with_heat(held, high, &PURE, lossless.kelvin)?;
    // Heat, J/mol, and volume, m3/mol, of the boiling liquid.
    let liquid = |kelvin, pascal| {
        let found = propane.phase(kelvin, pascal, &PURE, Side::Liquid)?;
        let m3_mol = found.compressibility * GAS_CONSTANT * kelvin / pascal;
        Ok::<_, GasError>((found.j_mol, m3_mol))
    };
    let (condensed, condensed_m3) = liquid(water_k, high)?;
    let (boiling, boiling_m3) = liquid(cold_k, low)?;
    let mol_s = (colder_w + drum_w) / (before.j_mol - condensed);
    let vapor = (condensed - boiling) / (before.j_mol - boiling);
    let mixed_m3 = boiling_m3 + vapor * (before.m3_mol - boiling_m3);
    let corner = |pascal, kelvin, m3_mol: f64, j_mol: f64, vapor| Corner {
        pascal,
        kelvin,
        kg_m3: kg_mol / m3_mol,
        j_kg: j_mol / kg_mol,
        vapor,
    };
    Ok(Cold {
        water_k,
        head_w,
        drum_w,
        kg_s: mol_s * kg_mol,
        corners: [
            corner(low, cold_k, before.m3_mol, before.j_mol, 1.0),
            corner(high, behind.kelvin, behind.m3_mol, behind.j_mol, 1.0),
            corner(high, water_k, condensed_m3, condensed, 0.0),
            corner(low, cold_k, mixed_m3, condensed, vapor),
        ],
        efficiency,
        watt: mol_s * work,
        head,
    })
}
