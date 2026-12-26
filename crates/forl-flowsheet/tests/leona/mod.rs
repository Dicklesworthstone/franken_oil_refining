//! Leona crude (Corpoven, Oil and Gas Journal, 9 June 1997) in the network's components, for the crude tower of Radu and others (RC-33.50) and the vacuum
//! tower of Luján de Cuyo behind it (RC-33.54).
//!
//! - The naphthas, up to 392 °F, are the reformer's lumps: three measured totals for each of three cuts, spread over carbon numbers by boiling points.
//! - What boils below 68 °F counts as butane. The assay does not say what it is.
//! - Above 392 °F each measured cut is one component with its own carbon, hydrogen, sulfur, nitrogen and metals.
//! - The assay ends at 968 °F and prints what boils above as one residue. `forl_assay::residue` divides it at 1,022 °F and at 600 °C: volumes by the law of
//!   `forl_assay::heavy_end`, density by the last cut's Watson factor, and what it holds by the last two cuts. The last piece is what is left.
//! - The residue's hydrogen is that of the National Bureau of Standards' law. Of nickel the two cuts print only a limit, so it goes with the vanadium.
//! - Trays, pressures, steam and pumparounds are the plants'. The products are given by cut points, because Leona is another crude than theirs.
#![allow(dead_code)]

use super::plant::{figures, plant};
use super::{crude, vacuum};
use forl_assay::heavy_end::HeavyEnd;
use forl_assay::residue::{Piece, divide};
use forl_flowsheet::carbon_numbers::{CARBONS, Totals, spread_between};
use forl_flowsheet::crude_tower::{Boils, Crude, Known};
use forl_flowsheet::network::{ComponentIx, MaterialAmount, det};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_thermo_bridge::records::HeatRecord;
use forl_unitops::crude::cuts::Cuts;
use forl_unitops::crude::tower::Tower;
use std::sync::OnceLock;

const ZERO_C: f64 = 273.15;
/// Where the residue is divided, °C: the vacuum tower's cut point of 1,022 °F, and 600.
const DIVIDED_C: [f64; 2] = [550.0, 600.0];
/// The end of the slices, and the distance of the curve's points above the assay's last cut, °C.
const LAST_C: f64 = 700.0;
const STEP_C: f64 = 10.0;
/// The curve ends where so much has boiled by the law. Nothing in the towers uses that end.
const BOILED: f64 = 0.99;
/// Where the plant's own products meet on its own crude's curve, °C: the bead's rule.
pub const CUT_POINTS_C: [f64; 5] = [153.0, 216.4, 246.4, 308.9, 326.9];
/// The heavy cuts, by their number in the assay's order. The last three are pieces of its residue.
pub const HEAVY: std::ops::RangeInclusive<usize> = 4..=12;
/// The first piece of the residue.
pub const DIVIDED: usize = 10;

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

/// A cut: where it begins and ends, °C, and its weight in 100 of the crude.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub from_c: f64,
    pub to_c: f64,
    pub weight: f64,
    pub gravity: f64,
    /// Hydrogen, sulfur, nitrogen, vanadium and carbon residue in 100 of a heavy cut.
    pub holds: [f64; 5],
}

fn case(number: usize) -> String {
    let kind = if (1..=3).contains(&number) {
        "naphtha"
    } else {
        "crude"
    };
    format!("{kind}/leona-{number}")
}

/// As the assay prints them, the gases below 68 °F first and the residue last. That one ends at the curve's end.
fn measured() -> Vec<Cut> {
    let end_c = law().kelvin(BOILED).expect("a temperature") - ZERO_C;
    (0..=DIVIDED)
        .map(|number| {
            let of = |quantity: &str| printed(&case(number), quantity);
            let mut holds = [0.0; 5];
            if HEAVY.contains(&number) {
                let sulfur = of("sulfur").expect("sulfur");
                let nitrogen = of("nitrogen").unwrap_or(0.0) / 1e4;
                let hydrogen = match of("carbon_to_hydrogen") {
                    Some(ratio) => (100.0 - sulfur - nitrogen) / (1.0 + ratio),
                    // National Bureau of Standards, Miscellaneous Publication 97 (1929).
                    None => 26.0 - 15.0 * of("specific_gravity").expect("a gravity"),
                };
                let vanadium = of("vanadium").unwrap_or(0.0) / 1e4;
                let carbon = of("carbon_residue").unwrap_or(0.0);
                holds = [hydrogen, sulfur, nitrogen, vanadium, carbon];
            }
            Cut {
                from_c: of("cut_from").map_or(0.0, celsius),
                to_c: of("cut_to").map_or(end_c, celsius),
                weight: of("yield").expect("a yield"),
                // Not printed for the gases. Butane's own would lie below what the tower's laws know.
                gravity: of("specific_gravity").unwrap_or(0.63),
                holds,
            }
        })
        .collect()
}

/// Riazi's distribution by volume, fitted to the ends of the measured cuts and led through the last of them.
fn law() -> HeavyEnd {
    let mut above = 0.0;
    let mut points = Vec::new();
    for number in (0..=DIVIDED).rev() {
        if let Some(end) = printed(&case(number), "cut_to") {
            points.push([celsius(end) + ZERO_C, 1.0 - above / 100.0]);
        }
        above += printed(&case(number), "volume_yield").expect("a volume");
    }
    points.reverse();
    let [kelvin, share] = points[points.len() - 1];
    let law = HeavyEnd::fit(&points).expect("a law");
    law.through(kelvin, share).expect("a law through a point")
}

/// All cuts with the residue in pieces, and the boiling curve: °C and the share of the weight below.
fn assay() -> &'static (Vec<Cut>, Vec<[f64; 2]>) {
    static ASSAY: OnceLock<(Vec<Cut>, Vec<[f64; 2]>)> = OnceLock::new();
    ASSAY.get_or_init(|| {
        let law = law();
        let mut cuts = measured();
        let piece = |cut: &Cut| Piece {
            from_k: cut.from_c + ZERO_C,
            to_k: cut.to_c + ZERO_C,
            weight: cut.weight,
            gravity: cut.gravity,
            holds: cut.holds,
        };
        let [before, last, residue] = [2, 1, 0].map(|back| piece(&cuts[DIVIDED - back]));
        let below = |kelvin| law.share(kelvin);
        let ends = DIVIDED_C.map(|c| c + ZERO_C);
        let pieces = divide([&before, &last], &residue, below, &ends).expect("pieces");
        cuts.truncate(DIVIDED);
        cuts.extend(pieces.iter().map(|piece| Cut {
            from_c: piece.from_k - ZERO_C,
            to_c: piece.to_k - ZERO_C,
            weight: piece.weight,
            gravity: piece.gravity,
            holds: piece.holds,
        }));

        let mut under = 0.0;
        let mut curve = vec![[0.0, 0.0]];
        for (number, cut) in cuts.iter().enumerate() {
            // Inside a piece the weight follows the law.
            let at = |c: f64| law.share(c + ZERO_C) - law.share(cut.from_c + ZERO_C);
            let steps = (1..).map(|i| cut.from_c + STEP_C * f64::from(i));
            for c in steps.take_while(|c| number >= DIVIDED && *c < cut.to_c - 1e-9 && *c <= LAST_C)
            {
                curve.push([c, under + cut.weight / 100.0 * at(c) / at(cut.to_c)]);
            }
            under += cut.weight / 100.0;
            curve.push([cut.to_c, f64::min(under, 1.0)]);
        }
        (cuts, curve)
    })
}

pub fn cuts() -> &'static [Cut] {
    &assay().0
}

pub fn curve() -> &'static [[f64; 2]] {
    &assay().1
}

pub fn slices() -> Cuts {
    let gravity: Vec<_> = cuts().iter().map(|cut| [cut.to_c, cut.gravity]).collect();
    Cuts::measured(curve(), kg_h(), &gravity, crude::CUT_K, LAST_C).expect("a crude")
}

/// The share of the crude's weight that has boiled at a temperature.
pub fn boiled(at_c: f64) -> f64 {
    let curve = curve();
    let i = curve
        .partition_point(|point| point[0] <= at_c)
        .clamp(1, curve.len() - 1);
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

/// Where Luján's light and heavy gas oil end, °C.
pub fn vacuum_cut_points_c() -> [f64; 2] {
    ["light", "heavy"]
        .map(|name| celsius(plant(vacuum::AFTER, &format!("{name}_gas_oil_cut_point"))))
}

/// Luján's vacuum tower with what boils up to its own cut points as gas oil. `residue`: the oil that comes from the crude tower.
pub fn vacuum_tower(residue: &Cuts) -> Tower {
    let [light, heavy] = vacuum_cut_points_c().map(boiled);
    let first = boiled(CUT_POINTS_C[4]);
    vacuum::tower(
        residue,
        1.0,
        (light - first) * kg_h(),
        (heavy - light) * kg_h(),
    )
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

/// Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium in 100 of a heavy cut. The assay prints no oxygen.
pub fn elements(number: usize) -> [f64; 7] {
    let [hydrogen, sulfur, nitrogen, vanadium, _] = cuts()[number].holds;
    // Of the cuts' nickel the assay only says that it is below 5 ppm.
    let of = |quantity: &str| plant("crude/leona-10", quantity);
    let nickel = vanadium * of("nickel") / of("vanadium");
    let carbon = 100.0 - hydrogen - sulfur - nitrogen - nickel - vanadium;
    [carbon, hydrogen, sulfur, nitrogen, 0.0, nickel, vanadium]
}

/// Watson and Nelson's law for the heat of an oil, per 8.314 kg, so that the record's terms are J/(kg K). It is the diesel's record in
/// `examples/published_refinery.rs`, for an oil of any gravity that boils at `boils_c`.
pub fn heat_record(gravity: f64, boils_c: f64) -> HeatRecord {
    let oil = |quantity: &str| plant("oil/watson-nelson", quantity);
    let factor = det::exp(det::ln((boils_c + ZERO_C) * 1.8) / 3.0) / gravity;
    let scale = 4186.8 * (oil("k_constant") + oil("k_slope") * factor);
    // Per degree Fahrenheit, and at 0 °F.
    let slope = scale * (oil("slope") - oil("slope_gravity") * gravity) / 1e3;
    let level = scale * (oil("constant") - oil("gravity") * gravity);
    HeatRecord::line(level - 459.67 * slope, 1.8 * slope, [300.0, 700.0]).unwrap()
}

/// Kilograms with carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium in 100 of it.
pub fn attributed(kilograms: f64, elements: [f64; 7]) -> MaterialAmount {
    let grams = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
    let umol = |i: usize| (kilograms * elements[i] / 100.0 * 1e9 / grams[i]).round() as i64;
    MaterialAmount::Attributed {
        bulk_umol: std::array::from_fn(umol),
        ash_ug: 0,
    }
}

/// An hour of the crude: the lumps by `lump`, then the heavy cuts by `heavy`, which takes the numbers of [`HEAVY`].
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
    for (number, cut) in cuts().iter().enumerate().skip(*HEAVY.start()) {
        let inside = |slice: &[f64]| {
            let [from, to] = [slice[0], slice[1]].map(|c| boiled(c.clamp(cut.from_c, cut.to_c)));
            to - from
        };
        let weights = slices.edges_c.windows(2).map(inside);
        parts.push(Boils {
            component: heavy(number),
            known,
            shares: shares(weights.collect()),
        });
    }
    Crude::new(slices, parts).expect("shares that add up")
}
