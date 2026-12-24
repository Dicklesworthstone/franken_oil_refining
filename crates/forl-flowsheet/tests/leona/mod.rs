//! Leona crude (Corpoven, Oil and Gas Journal, 9 June 1997) in the network's components, for the crude tower of Radu and others (RC-33.50).
//!
//! - The naphthas, up to 392 °F, are the reformer's lumps: three measured totals for each of three cuts, spread over carbon numbers by boiling points.
//! - What boils below 68 °F counts as butane. The assay does not say what it is.
//! - Above 392 °F each measured cut is one component with its own carbon, hydrogen, sulfur and nitrogen.
//! - The assay ends at 968 °F. What boils above is spread evenly up to 900 °C, which is invented and moves nothing in this tower, and its hydrogen is that of
//!   the National Bureau of Standards' law.
//! - Trays, pressures, steam and pumparounds are the plant's. Its products are given by cut points, because Leona is the heavier crude.
#![allow(dead_code)]

use super::crude;
use super::plant::{figures, plant};
use forl_flowsheet::carbon_numbers::{CARBONS, Totals, spread_between};
use forl_flowsheet::crude_tower::{Boils, Crude, Known};
use forl_flowsheet::network::{ComponentIx, MaterialAmount};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_thermo_bridge::records::HeatRecord;
use forl_unitops::crude::cuts::Cuts;
use forl_unitops::crude::tower::Tower;

const ZERO_C: f64 = 273.15;
/// Where the curve above the assay's last cut is made to end, °C.
const LAST_C: f64 = 900.0;
/// Where the plant's own products meet on its own crude's curve, °C: the bead's rule.
pub const CUT_POINTS_C: [f64; 5] = [153.0, 216.4, 246.4, 308.9, 326.9];
/// The heavy cuts, by their number in the assay's order.
pub const HEAVY: std::ops::RangeInclusive<usize> = 4..=10;

pub fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8
}

/// The crude's weight in an hour, kg: the plant's.
pub fn kg_h() -> f64 {
    plant("crude-column/radu", "crude") * 1e3 / 24.0
}

fn printed(case: &str, quantity: &str) -> Option<f64> {
    let all = figures();
    let found = all
        .iter()
        .find(|f| f.case == case && f.quantity == quantity);
    found.map(|figure| figure.value())
}

/// A measured cut: where it begins and ends, °C, and its weight in 100 of the crude.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub from_c: f64,
    pub to_c: f64,
    pub weight: f64,
    pub gravity: f64,
}

fn case(number: usize) -> String {
    let kind = if (1..=3).contains(&number) {
        "naphtha"
    } else {
        "crude"
    };
    format!("{kind}/leona-{number}")
}

/// All of them, the gases below 68 °F first.
pub fn cuts() -> Vec<Cut> {
    (0..=10)
        .map(|number| {
            let of = |quantity: &str| printed(&case(number), quantity);
            Cut {
                from_c: of("cut_from").map_or(0.0, celsius),
                to_c: of("cut_to").map_or(LAST_C, celsius),
                weight: of("yield").expect("a yield"),
                // Not printed for the gases. Butane's own would lie below what the tower's laws know.
                gravity: of("specific_gravity").unwrap_or(0.63),
            }
        })
        .collect()
}

/// The boiling curve: °C and the share of the weight below.
pub fn curve() -> Vec<[f64; 2]> {
    let mut below = 0.0;
    let mut curve = vec![[0.0, 0.0]];
    for cut in cuts() {
        below += cut.weight / 100.0;
        curve.push([cut.to_c, f64::min(below, 1.0)]);
    }
    curve
}

pub fn slices() -> Cuts {
    let gravity: Vec<_> = cuts().iter().map(|cut| [cut.to_c, cut.gravity]).collect();
    Cuts::measured(&curve(), kg_h(), &gravity, crude::CUT_K).expect("a crude")
}

/// The share of the crude's weight that has boiled at a temperature.
fn boiled(at_c: f64) -> f64 {
    let curve = curve();
    let i = curve.partition_point(|point| point[0] <= at_c);
    let [[from, low], [to, high]] = [curve[i - 1], curve[i]];
    low + (high - low) * (at_c - from) / (to - from)
}

/// The plant's tower with its products at the plant's cut points. As much of what boils below the first is liquid as at the plant.
pub fn tower() -> Tower {
    let mut tower = crude::tower(crude::stripping());
    let of = |quantity: &str| plant("crude-column/radu", quantity) * 1e3;
    let products = ["kerosene", "light_diesel", "diesel", "gas_oil", "residue"];
    let heavier: f64 = products
        .map(|name| of(&format!("{name}_flow")))
        .iter()
        .sum();
    let liquid = of("naphtha_flow") / (kg_h() - heavier);
    tower.distillate_kg_h = liquid * boiled(CUT_POINTS_C[0]) * kg_h();
    for (side, ends) in tower.sides.iter_mut().zip(CUT_POINTS_C.windows(2)) {
        side.product_kg_h = (boiled(ends[1]) - boiled(ends[0])) * kg_h();
    }
    tower
}

/// The part of a stretch between two temperatures that lies in a slice.
fn overlap(from: f64, to: f64, slice: &[f64]) -> f64 {
    (to.min(slice[1]) - from.max(slice[0])).max(0.0) / (to - from)
}

/// Lumps in a naphtha (1 to 3), or in the gases (0): which one, in which slice, and its weight in 100 of the crude.
fn lumps_of(number: usize, edges: &[f64]) -> Vec<(Lump, usize, f64)> {
    let cut = cuts()[number];
    let mut found = Vec::new();
    for (s, slice) in edges.windows(2).enumerate() {
        if number == 0 {
            let part = cut.weight * overlap(cut.from_c, cut.to_c, slice);
            found.push((Lump::Paraffin(4), s, part));
            continue;
        }
        let [paraffins, naphthenes, aromatics] =
            totals(number).map(|share| share * cut.weight / 100.0);
        let straight = [[0.0, cut.from_c + ZERO_C], [1.0, cut.to_c + ZERO_C]];
        let of_crude = Totals {
            paraffins,
            naphthenes,
            aromatics,
        };
        let here = [slice[0] + ZERO_C, slice[1] + ZERO_C];
        let part = spread_between(&straight, of_crude, here).expect("a naphtha");
        for (i, carbon) in CARBONS.into_iter().enumerate() {
            // As in the reformer's own feed: cyclopentane counts as pentane, and what is heavier as ten carbon atoms.
            let n = carbon.min(10) as u8;
            let ring = if n == 5 {
                Lump::Paraffin(5)
            } else {
                Lump::Naphthene(n)
            };
            found.push((Lump::Paraffin(n), s, part.paraffins[i]));
            found.push((ring, s, part.naphthenes[i]));
            // No aromatic has five.
            found.push((Lump::Aromatic(n.max(6)), s, part.aromatics[i]));
        }
    }
    found
}

/// Weight of each lump in each slice, in 100 of the crude, in the order of [`LUMPS`].
pub fn lumps() -> Vec<(Lump, Vec<f64>)> {
    let edges = slices().edges_c;
    let mut weights = vec![vec![0.0; edges.len() - 1]; LUMPS.len()];
    for (lump, slice, weight) in (0..4).flat_map(|number| lumps_of(number, &edges)) {
        let i = LUMPS.iter().position(|l| *l == lump).expect("a lump");
        weights[i][slice] += weight;
    }
    LUMPS
        .into_iter()
        .zip(weights)
        .filter(|(_, weights)| weights.iter().sum::<f64>() > 0.0)
        .collect()
}

/// Hydrogen in 100 of the lumps that stand for a naphtha.
pub fn hydrogen_of_naphtha(number: usize) -> f64 {
    let [mut hydrogen, mut all] = [0.0; 2];
    for (lump, _, weight) in lumps_of(number, &slices().edges_c) {
        let [c, h] = lump.atoms().map(f64::from);
        hydrogen += weight * 1.008 * h / (12.011 * c + 1.008 * h);
        all += weight;
    }
    100.0 * hydrogen / all
}

/// Paraffins, naphthenes and aromatics of a naphtha in 100 of it. The analysis does not add up to 100, so it is scaled.
pub fn totals(number: usize) -> [f64; 3] {
    let found = ["paraffins", "naphthenes", "aromatics"].map(|q| plant(&case(number), q));
    let all: f64 = found.iter().sum();
    found.map(|weight| 100.0 * weight / all)
}

/// Carbon, hydrogen, sulfur and nitrogen in 100 of a heavy cut.
pub fn elements(number: usize) -> [f64; 4] {
    let of = |quantity: &str| printed(&case(number), quantity);
    let sulfur = of("sulfur").expect("sulfur");
    let nitrogen = of("nitrogen").unwrap_or(0.0) / 1e4;
    let rest = 100.0 - sulfur - nitrogen;
    let hydrogen = match of("carbon_to_hydrogen") {
        Some(ratio) => rest / (1.0 + ratio),
        // National Bureau of Standards, Miscellaneous Publication 97 (1929).
        None => 26.0 - 15.0 * of("specific_gravity").expect("a gravity"),
    };
    [rest - hydrogen, hydrogen, sulfur, nitrogen]
}

/// Watson and Nelson's law for the heat of an oil, per 8.314 kg, so that the record's terms are J/(kg K). It is the diesel's record in
/// `examples/published_refinery.rs`, for an oil of any gravity that boils at `boils_c`.
pub fn heat_record(gravity: f64, boils_c: f64) -> HeatRecord {
    let oil = |quantity: &str| plant("oil/watson-nelson", quantity);
    let factor = ((boils_c + ZERO_C) * 1.8).cbrt() / gravity;
    let scale = 4186.8 * (oil("k_constant") + oil("k_slope") * factor);
    // Per degree Fahrenheit, and at 0 °F.
    let slope = scale * (oil("slope") - oil("slope_gravity") * gravity) / 1e3;
    let level = scale * (oil("constant") - oil("gravity") * gravity);
    HeatRecord::line(level - 459.67 * slope, 1.8 * slope, [300.0, 700.0]).unwrap()
}

/// Kilograms with carbon, hydrogen, sulfur and nitrogen in 100 of it.
pub fn attributed(kilograms: f64, elements: [f64; 4]) -> MaterialAmount {
    let grams = [12.011, 1.008, 32.06, 14.007];
    let mut bulk_umol = [0; 7];
    for ((umol, percent), grams) in bulk_umol.iter_mut().zip(elements).zip(grams) {
        *umol = (kilograms * percent / 100.0 * 1e9 / grams).round() as i64;
    }
    MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    }
}

/// An hour of the crude: the lumps by `lump`, then the heavy cuts by `heavy`, which takes 4 to 10.
pub fn amounts(
    lump: impl Fn(Lump) -> ComponentIx,
    heavy: impl Fn(usize) -> ComponentIx,
) -> Vec<(ComponentIx, MaterialAmount)> {
    let hundredth = kg_h() / 100.0;
    let molecules = lumps().into_iter().map(|(which, weights)| {
        let [c, h] = which.atoms().map(f64::from);
        let kilograms = hundredth * weights.iter().sum::<f64>();
        let umol = (kilograms * 1e9 / (c * 12.011 + h * 1.008)).round() as i64;
        (
            lump(which),
            MaterialAmount::Species {
                umol,
                carry_nmol: 0,
            },
        )
    });
    let cuts = cuts();
    let oils = HEAVY.map(|number| {
        let kilograms = hundredth * cuts[number].weight;
        (heavy(number), attributed(kilograms, elements(number)))
    });
    molecules.chain(oils).collect()
}

/// Where each component boils, and how the network knows the heavy cuts.
pub fn crude(
    lump: impl Fn(Lump) -> ComponentIx,
    heavy: impl Fn(usize) -> ComponentIx,
    known: Known,
) -> Crude {
    let slices = slices();
    let shares = |weights: Vec<f64>| {
        let all: f64 = weights.iter().sum();
        weights.into_iter().map(|weight| weight / all).collect()
    };
    let mut parts: Vec<Boils> = lumps()
        .into_iter()
        .map(|(which, weights)| Boils {
            component: lump(which),
            known: if which == Lump::Paraffin(4) {
                Known::AsGas
            } else {
                Known::AsBoth
            },
            shares: shares(weights),
        })
        .collect();
    for (number, cut) in cuts().into_iter().enumerate().skip(4) {
        let inside = slices.edges_c.windows(2);
        parts.push(Boils {
            component: heavy(number),
            known,
            shares: shares(
                inside
                    .map(|slice| overlap(cut.from_c, cut.to_c, slice))
                    .collect(),
            ),
        });
    }
    Crude::new(slices, parts).expect("shares that add up")
}
