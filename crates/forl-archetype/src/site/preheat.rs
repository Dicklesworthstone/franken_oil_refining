//! The preheat train of the refinery from crude: what leaves the two towers warms the crude before its heater does (RC-33.63).
//!
//! ```text
//! crude, water ─► naphtha pumparound ─► kerosene ─► light vacuum gas oil ─► kerosene pumparound ─► light diesel ─► diesel ─┐
//!   ┌───────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
//!   └─► diesel pumparound ─► desalter ─► heavy vacuum gas oil ─► its pumparound ─► gas oil ─► vacuum residue ─► the crude's heater
//! ```
//!
//! - **This arrangement is FORL's own, and no plant has it.** All the crude meets each hot stream once, the coldest first. The three plants of
//!   `tests/preheat_train.rs` split the crude, let hot streams pass two exchangers, or both.
//! - **How much passes** follows from `forl_flowsheet::train` with its one number, which misses the heater's inlet of a third refinery by 19 K.
//! - **A pumparound** gives the heat that its tower wants to be rid of, and no more. What the crude does not take, its cooler does.
//! - **The desalter** stands behind the seventh exchanger, and water comes and goes there: `desalter.rs`. Water warms in the train with the crude.
//! - **The crude tower's residue** warms no crude. It goes to the vacuum tower's heater as hot as it leaves the tower.
//! - **The vacuum tower's light pumparound** is a condenser in FORL's model: a heat without a flow. It warms nothing.
//! - **The crude stays liquid.** In a plant it begins to boil in the last exchangers.

use super::deaerator::MAKE_UP_K;
use super::desalter::{Washed, Waters, wash};
use super::{CRUDE_K, CrudeRun, CrudeTowerKernel, Whole, refinery};
use forl_flowsheet::network::gas::GasData;
use forl_flowsheet::train::{Carrier, Enters, Exchanger, Part, TrainError, UNITS, Warmed, warm};
use forl_unitops::crude::steam::Steam;

/// Where a hot stream leaves its tower.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leaves {
    Side(usize),
    Pumparound(usize),
    Bottom,
}
use Leaves::{Bottom, Pumparound, Side};

/// The hot streams in the order in which the crude meets them: their tower, their name there, and where they leave it.
pub const ORDER: [(&str, &str, Leaves); 11] = [
    ("TOWER", "pump.naphtha", Pumparound(0)),
    ("TOWER", "kerosene", Side(0)),
    ("VACUUM", "light_gas_oil", Side(0)),
    ("TOWER", "pump.kerosene", Pumparound(1)),
    ("TOWER", "light_diesel", Side(1)),
    ("TOWER", "diesel", Side(2)),
    ("TOWER", "pump.diesel", Pumparound(2)),
    ("VACUUM", "heavy_gas_oil", Side(1)),
    ("VACUUM", "pump.heavy_gas_oil", Pumparound(0)),
    ("TOWER", "gas_oil", Side(3)),
    ("VACUUM", "residue", Bottom),
];
/// So many exchangers stand before the desalter.
pub const BEFORE_THE_DESALTER: usize = 7;

pub struct Preheat {
    /// What each exchanger of [`ORDER`] did, and the crude behind each part. The desalter is a part of its own.
    pub warmed: Warmed,
    /// The crude with its water, before and behind the desalter.
    pub crude: [Carrier; 2],
    /// How warm the crude is with the water from its tank in it.
    pub mixed_k: f64,
    pub washed: Washed,
    /// Heat for the crude and for the crude tower's residue, J/h: what their heaters give, and what they would give to cold crude and to a residue
    /// that had been cooled to `joints::COOLED_K`.
    pub heaters: [[f64; 2]; 2],
}

fn tower<'a>(whole: &'a Whole<'_>, unit: &str) -> (&'a CrudeTowerKernel<'a>, &'a CrudeRun) {
    match unit {
        "TOWER" => (whole.front.tower.inner(), &whole.tower),
        "VACUUM" => (whole.front.vacuum.inner(), &whole.vacuum),
        other => unreachable!("not a tower: {other}"),
    }
}

/// A hot stream, its temperature, and the most that it may give, J/h.
pub fn hot(whole: &Whole<'_>, unit: &str, leaves: Leaves) -> (Carrier, f64, Option<f64>) {
    let (kernel, run) = tower(whole, unit);
    let found = &run.tower;
    let oil = |kg_h: &[f64]| Carrier::oil(kg_h, &run.slices.gravity);
    match leaves {
        Side(i) => (oil(&found.sides[i].cuts), found.sides[i].kelvin, None),
        Bottom => (oil(&found.residue.cuts), found.residue.kelvin, None),
        Pumparound(i) => {
            let pump = &kernel.operation().tower.pumparounds[i];
            let tray = &found.stages[pump.tray];
            let share = found.pumped_kg_h[i] / tray.liquid.iter().sum::<f64>();
            let stream = oil(&tray.liquid).share(share);
            (stream, tray.kelvin, Some(pump.heat_j_h))
        }
    }
}

pub fn preheat(whole: &Whole<'_>) -> Result<Preheat, TrainError> {
    let slices = &whole.tower.slices;
    let given = &whole.front.tower.inner().operation().tower;
    let waters = Waters::before(given);
    let oil = Carrier::oil(&slices.kg_h, &slices.gravity);
    let [wet, desalted] = [waters.arrives(), waters.carried].map(|kg_h| oil.with_water(kg_h));
    // The crude's own water is as warm as the crude.
    let came = oil.with_water(waters.own).joule_h(CRUDE_K);
    let mixed_k = wet.kelvin(came + Carrier::water(waters.wash[0]).joule_h(MAKE_UP_K));
    let parts = |crude: Carrier, met: &[(&str, &str, Leaves)]| -> Vec<Part> {
        let each = met.iter().map(|&(unit, _, leaves)| {
            let (hot, kelvin, most_j_h) = hot(whole, unit, leaves);
            Part::Branches(vec![vec![Exchanger {
                hot,
                enters: Enters::At(kelvin),
                crude,
                most_j_h,
            }]])
        });
        each.collect()
    };
    let (colder, hotter) = ORDER.split_at(BEFORE_THE_DESALTER);
    let mut warmed = warm(mixed_k, &parts(wet, colder), UNITS)?;
    let washed = wash(waters, oil, warmed.kelvin);
    let behind = warm(washed.kelvin, &parts(desalted, hotter), UNITS)?;
    warmed.kelvin = behind.kelvin;
    warmed.exchangers.extend(behind.exchangers);
    warmed.behind_k.push(washed.kelvin);
    warmed.behind_k.extend(behind.behind_k);

    // What comes to the vacuum tower's heater, as the crude tower counts it. The vacuum tower itself joins the lightest traces into one cut.
    let left = &whole.tower.tower.residue.cuts;
    let kg = |of: &[f64]| of.iter().sum::<f64>();
    let arrives = kg(&whole.vacuum.slices.kg_h) / kg(left);
    let residue = Carrier::oil(left, &slices.gravity).share(arrives);
    let asked = |feed_j_h: f64, stream: Carrier, from: [f64; 2]| {
        from.map(|kelvin| feed_j_h - stream.joule_h(kelvin))
    };
    let cold = refinery::joints::COOLED_K;
    let steam = Steam::boiling_at(given.condenser_k).and_then(|steam| steam.j_kg(given.feed_k));
    let steam = steam.expect("steam in a tower that has been solved");
    let feed_j_h = whole.tower.tower.feed_j_h + waters.carried * steam;
    let heaters = [
        asked(feed_j_h, desalted, [warmed.kelvin, CRUDE_K]),
        asked(
            whole.vacuum.tower.feed_j_h,
            residue,
            [whole.tower.tower.residue.kelvin, cold],
        ),
    ];
    Ok(Preheat {
        warmed,
        crude: [wet, desalted],
        mixed_k,
        washed,
        heaters,
    })
}

/// The train as a line of the refinery's report.
pub fn line(whole: &Whole<'_>) -> Result<refinery::Line, TrainError> {
    let found = preheat(whole)?;
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let [[crude, cold_crude], [residue, cold_residue]] = found.heaters;
    let passed: f64 = found.warmed.exchangers.iter().map(|one| one.joule_h).sum();
    // Burnt with exactly enough oxygen, and all water as steam, at the coldest temperature of these records.
    let gas = GasData::gri30().expect("gas data");
    let hot = |of: &[(&str, f64)]| gas.enthalpy_j(300.0, of).expect("a gas at 300 K");
    let methane = hot(&[("CH4", 1.0), ("O2", 2.0)]) - hot(&[("CO2", 1.0), ("H2O", 2.0)]);
    let spared = (cold_crude - crude + cold_residue - residue) / methane * 16.043e-6;
    Ok(refinery::Line {
        unit: "PREHEAT",
        model: "one number of transfer units for all exchangers, set on one refinery, in an arrangement of FORL's own",
        level: 1,
        values: vec![
            (
                "desalter_c",
                found.warmed.behind_k[BEFORE_THE_DESALTER] - 273.15,
            ),
            (
                "crude_to_the_desalter_c",
                found.warmed.behind_k[BEFORE_THE_DESALTER - 1] - 273.15,
            ),
            ("heater_inlet_c", found.warmed.kelvin - 273.15),
            ("heat_mw", megawatts(passed)),
            ("crude_heater_mw", megawatts(crude)),
            ("crude_heater_without_the_train_mw", megawatts(cold_crude)),
            ("vacuum_heater_mw", megawatts(residue)),
            (
                "vacuum_heater_with_cold_residue_mw",
                megawatts(cold_residue),
            ),
            ("methane_spared_at_least_t_h", spared),
        ],
        seconds: 0.0,
    })
}
