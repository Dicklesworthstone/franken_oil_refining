//! The least feed of the crude tower (BD-111). With too little vapor the liquid falls through the holes of a tray instead of over its weir, and the tower
//! no longer parts what it should.
//!
//! - **The law.** Summers, Spiegel and Kolesnikov (Sulzer, 2010) put 688 measured points of five kinds of trays on one number: the root of the pressure drop
//!   through the dry tray over the head of the liquid on it. Above 0.6 less than 30% of the liquid falls through, but for four points, and a tray still works.
//! - **The tower.** The drop through the dry tray goes with the square of the vapor, and the liquid's head hardly changes. So one measured pressure drop gives the
//!   share of a tower's flows at which it comes to 0.6. That of the tower whose flows FORL's has was measured: 0.28 bar over 42 trays.
//! - **The liquid** stands as high as a usual weir, because nobody printed this tower's. Between the two ends of what the paper calls usual the answer moves by
//!   about ten hundredths of the feed.
//! - All trays count as one. The ones below the feed, where only steam rises, are not told apart. The vacuum tower has no least feed here: its pressure drop was
//!   printed for no single tray.
//!
//! numbers: published (`trays/summers` and `crude-column/radu` in tests/fixtures/plant/figures.tsv), invented (the weir of this tower)

use super::refinery::plant::plant;
use forl_flowsheet::crude_tower::CrudeRun;
use forl_unitops::crude::cuts::{WATER_KG_M3, hot_density};

/// numbers: exact
const GRAVITY_M_S2: f64 = 9.806_65;
/// Pa in a bar, and metres in a millimetre.
/// numbers: exact
const BAR: f64 = 1e5;
const MM: f64 = 1e-3;

/// The lowest and the highest of the weirs that the paper calls usual, m.
pub fn usual_weirs_m() -> [f64; 2] {
    ["smallest_usual_weir", "largest_usual_weir"].map(|end| plant("trays/summers", end) * MM)
}

/// The measured pressure drop of one tray, Pa.
pub fn measured_pa() -> f64 {
    let of = |quantity: &str| plant("crude-column/radu", quantity);
    (of("bottom_pressure") - of("top_pressure")) * BAR / of("trays")
}

/// The share of its flows at which a tray with this pressure drop weeps, if the liquid on it is so dense and stands so high. `None`: the liquid alone would take
/// more pressure than was measured.
pub fn least_share(pascal: f64, kg_m3: f64, liquid_m: f64) -> Option<f64> {
    let dry_m = pascal / (GRAVITY_M_S2 * kg_m3) - liquid_m;
    let least = plant("trays/summers", "least_stability");
    (dry_m > 0.0).then(|| least * (liquid_m / dry_m).sqrt())
}

/// The mean density of the hot liquid on the trays, kg/m³. All flows of the tower go with its crude, so this is the same at every load.
pub fn liquid_kg_m3(run: &CrudeRun) -> f64 {
    // The condenser stands before them, and the strippers' trays behind.
    let trays = plant("crude-column/radu", "trays") as usize;
    let trays = &run.tower.stages[1..=trays];
    let each = trays.iter().filter_map(|tray| {
        let falls: f64 = tray.liquid.iter().sum();
        let volume = tray.liquid.iter().zip(&run.slices.gravity);
        let volume: f64 = volume.map(|(kg, gravity)| kg / gravity).sum();
        (falls > 0.0).then(|| hot_density(tray.kelvin, falls / volume * WATER_KG_M3))
    });
    let (count, sum) = each.fold((0.0, 0.0), |(n, sum), one| (n + 1.0, sum + one));
    sum / count
}

/// The crude of an hour, over the usual one, at which the tower begins to weep.
pub fn least_crude(run: &CrudeRun) -> f64 {
    let [low, high] = usual_weirs_m();
    least_share(measured_pa(), liquid_kg_m3(run), (low + high) / 2.0)
        .expect("the liquid on a tray weighs less than the tray takes")
}
