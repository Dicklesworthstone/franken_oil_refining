//! The hydrotreater of the naphtha in the rows of `crude_state.rs` (RC-33.72).
//!
//! - **It works on a copy.** `feed.NAPHTHATREATER-naphtha` is `DEHEXANIZER.0` once more, and a header line that begins with `# copy` says so. The reformer
//!   still gets the naphtha itself. Who adds up what the refinery takes in must leave the copy out, and `NAPHTHATREATER.0` and `.1` with it.
//! - **The treated naphtha is 0.2 K colder than it came**, with nothing taken from it. The network counts molecules by their formulas, so this unit
//!   spreads the isomers of each anew, where the dehexanizer had parted them, and the same heat warms that mixture a little less.
//! - **Hydrogen** is no copy. `HEADER.1` comes here, and `NAPHTHATREATER.2` is what is left to sell.
//! - **`NAPHTHATREATER/exchanger`** warms the feed with the bed's outlet, `/bottoms-exchanger` the stripper's feed with its bottoms. `/heater` and
//!   `/reboiler` have a fire each, `NAPHTHAFIRE` and `STRIPPERFIRE`.
//! - **`/condenser`, `/stage.…`, `/feed` and `/reboiler`** are the stripper, with the rows of `DEHEXANIZER`.
//! - **`/bed@0` and `/bed@1`** have the same temperature: this naphtha holds nothing that could warm the bed.

use super::rows::{Origin, Phases, Rows, feed_name};
use super::site::naphtha_treater::{PRODUCTS, TREATER, Treated};
use super::site::refinery::id;
use forl_flowsheet::network::hydrocarbons::RANGE_PA;

const UNIT: Origin<'static> = (Some(1), "model:forl_flowsheet::naphtha_treater");
/// The naphtha as the dehexanizer lets it go.
const NAPHTHA: Origin<'static> = (Some(2), "model:forl_flowsheet::light_column");
const BOTTOM: Origin<'static> = (None, "figure:dehexanizer/porvoo/bottom_pressure");
const LAST_PA: Origin<'static> = (
    Some(0),
    "invented:the last pressure at which the equation of state was held against measurements",
);
const AS_HOT: Origin<'static> = (
    Some(0),
    "invented:so high that the bottoms are as hot as naphtha-treater/kaduna/bottoms_supply",
);
const FED: Origin<'static> = (None, "figure:naphtha-stripper/balikpapan/feed_tray");

/// The unit, its level in `docs/twin.md` and what computes it.
pub fn units() -> [(&'static str, Origin<'static>); 1] {
    [(TREATER, UNIT)]
}

fn copy() -> String {
    feed_name(&format!("{TREATER} naphtha"))
}

/// The header's line for the stream that is counted twice, and the one that it repeats.
pub fn copies() -> [(String, &'static str); 1] {
    [(copy(), "DEHEXANIZER.0")]
}

/// The refinery's hydrogen comes here before it is sold.
pub fn taken(from: &str, index: usize) -> Option<&'static str> {
    ((from, index) == ("HEADER", 1)).then_some(TREATER)
}

/// Every stream here and its two ends, for the header.
pub fn connects() -> Vec<(String, &'static str, &'static str)> {
    let mut all = vec![(copy(), "-", TREATER)];
    for (_, from, index) in PRODUCTS {
        all.push((format!("{from}.{index}"), from, "-"));
    }
    all
}

/// `came_k` is as warm as the dehexanizer lets the naphtha go.
pub fn write(rows: &mut Rows<'_>, treated: &Treated, came_k: f64) {
    let (run, asked) = (&treated.run, &treated.duty);
    let settled = &run.settled;
    let warm = Phases::Known(run.came_k);
    let came = Some((asked.came_pa, BOTTOM));
    let itself = Phases::Known(came_k);
    rows.stream(&copy(), &treated.feeds[0], itself, NAPHTHA, came, NAPHTHA);
    let above = Some((asked.trays.top_pa, AS_HOT));
    for (index, phases, pressure) in [
        (0, warm, came),
        (1, Phases::KnownGas(settled.overhead.kelvin), above),
        (2, Phases::Gas, None),
    ] {
        let name = format!("{TREATER}.{index}");
        rows.stream(&name, treated.outlet(index), phases, UNIT, pressure, UNIT);
    }
    let found = &treated.ledger.units[&id(TREATER)];
    rows.row(TREATER, "heat", found.heat_into_unit_j, "J", UNIT);
    rows.row(TREATER, "work", found.shaft_work_by_unit_j, "J", UNIT);

    let at = |place: &str| format!("{TREATER}/{place}");
    rows.passes(&at("exchanger"), &run.exchanged);
    rows.row(&at("heater"), "boiled_before", run.boiled, "mol/mol", UNIT);
    for (place, kelvin, figure) in [
        ("bed@0", asked.inlet_k, "charge_target"),
        ("bed@1", asked.outlet_k, "effluent_supply"),
        ("drum", asked.feed_k, "feed_supply"),
    ] {
        let figure = format!("naphtha-treater/kaduna/{figure}");
        rows.figure(&at(place), "temperature", kelvin, "K", &figure);
    }
    assert_eq!(asked.bed_pa, RANGE_PA[1]);
    for place in ["bed", "drum"] {
        rows.row(&at(place), "pressure", asked.bed_pa, "Pa", LAST_PA);
    }
    rows.row(&at("cooler"), "heat", -run.cooled_j, "J", UNIT);
    let round: f64 = run.round_mol.iter().sum();
    let light = run.names.iter().position(|name| name == "hydrogen");
    let hydrogen = run.round_mol[light.expect("hydrogen goes round")] / round;
    rows.row(&at("drum"), "gas_amount", round, "mol", UNIT);
    rows.row(&at("drum"), "mole_fraction.H2", hydrogen, "1", UNIT);
    let dissolved = run.dissolved_mol;
    rows.row(&at("drum"), "hydrogen_dissolved", dissolved, "mol", UNIT);

    rows.passes(&at("bottoms-exchanger"), &run.warmed);
    let given = [AS_HOT, AS_HOT, FED];
    rows.column(
        TREATER,
        UNIT,
        given,
        &asked.trays,
        settled,
        run.warmed.joule,
    );
}
