//! Two crudes from Venezuela, Leona and the heavier Merey (Corpoven, Oil and Gas Journal, 9 June 1997), and any mixture of them in the network's
//! components, for the crude tower of Radu and others (RC-33.50) and the vacuum tower of Luján de Cuyo behind it (RC-33.54).
//!
//! - The naphthas, up to 392 °F, are the reformer's lumps: three measured totals for each of three cuts, spread over carbon numbers by boiling points.
//! - What boils below 68 °F counts as butane. The assay does not say what it is. Merey has none.
//! - Above 392 °F each measured cut is one component with its own carbon, hydrogen, sulfur, nitrogen and metals.
//! - The assays end at 968 °F and print what boils above as one residue. `forl_assay::residue` divides it at 1,022 °F and at 600 °C: volumes by the law of
//!   `forl_assay::heavy_end`, density by the last cut's Watson factor, and what it holds by the last two cuts. The last piece is what is left.
//! - The residue's hydrogen is that of the National Bureau of Standards' law. Of nickel the cuts print only a limit, so it goes with the vanadium.
//! - A mixture is ideal: `forl_assay::crude` adds up weights, volumes and what the cuts hold.
//! - Viscosities are the page's at 140 and 210 °F. The residue was measured as one, and its index of viscosity is divided among the pieces like sulfur. One of
//!   Leona's is a misprint: her cut from 862 °F stands with 81.5 mm²/s at 140 °F and 76.5 at 210 °F. It gets the slope of the cut below it.
//! - Trays, pressures, steam and pumparounds are the plants'. The products are given by cut points, because these are other crudes than theirs.
#![allow(dead_code)]

use super::crude::{self, CUT_K};
use super::plant::{Figure, figures, plant};
use super::vacuum;
pub use forl_assay::crude::{Crude as Assay, Cut, RUNS_C};
use forl_assay::heavy_end::HeavyEnd;
use forl_assay::residue::{Piece, divide};
use forl_assay::viscosity::{Measured, index, of_index};
use forl_flowsheet::carbon_numbers::{CARBONS, Totals, spread_between};
use forl_flowsheet::crude_tower::{Boils, Crude, Known};
use forl_flowsheet::network::{ComponentIx, MaterialAmount, det};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_thermo_bridge::records::HeatRecord;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::Cuts;
use forl_unitops::crude::tower::Tower;
use std::sync::{Arc, LazyLock};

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
/// The heavy cuts, by their number in an assay's order. The last three are pieces of its residue.
pub const HEAVY: std::ops::RangeInclusive<usize> = 4..=12;
/// The first piece of the residue.
pub const DIVIDED: usize = 10;
/// The assays' names for the temperatures of [`RUNS_C`], and the cut whose second viscosity cannot be right.
const RUNS_AT: [&str; 2] = ["viscosity_140F", "viscosity_210F"];
const MISPRINTED: (&str, usize) = ("leona", 9);
/// Where the gases end, °F: what Leona's assay prints. Merey's begins with its naphtha.
const GASES_F: f64 = 68.0;

pub fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8
}

/// The crude's weight in an hour, kg: the plant's.
pub fn kg_h() -> f64 {
    plant("crude-column/radu", "crude") * 1e3 / 24.0
}

fn printed(case: &str, quantity: &str) -> Option<f64> {
    // The table is read once: a crude asks it for two hundred figures.
    static ALL: LazyLock<Vec<Figure>> = LazyLock::new(figures);
    let found = ALL
        .iter()
        .find(|f| f.case == case && f.quantity == quantity);
    found.map(|figure| figure.value())
}

fn case(crude: &str, number: usize) -> String {
    let kind = if (1..=3).contains(&number) {
        "naphtha"
    } else {
        "crude"
    };
    format!("{kind}/{crude}-{number}")
}

/// A cut as an assay prints it, and what it holds: hydrogen, sulfur, nitrogen, vanadium and carbon residue in 100 of a heavy one.
struct Printed {
    from_c: f64,
    to_c: f64,
    weight: f64,
    gravity: f64,
    holds: [f64; 5],
}

/// The viscosities of a heavy cut or of the residue at [`RUNS_C`], where the page has them.
fn runs(crude: &str, number: usize) -> [Option<f64>; 2] {
    let printed = RUNS_AT.map(|quantity| printed(&case(crude, number), quantity));
    if (crude, number) != MISPRINTED {
        return printed;
    }
    let kelvin = RUNS_C.map(|c| c + ZERO_C);
    let [Some(cold), Some(warm)] = runs(crude, number - 1) else {
        return [printed[0], None];
    };
    let neighbor = Measured::new(&[[kelvin[0], cold], [kelvin[1], warm]]).expect("a neighbor");
    let thins = |cst| neighbor.thins_like([kelvin[0], cst], kelvin[1]);
    [
        printed[0],
        printed[0].map(|cst| thins(cst).expect("a viscosity")),
    ]
}

/// The viscosities of the residue's pieces at the higher temperature, the only one at which the residue was measured. Nothing if a neighbor was not.
fn pieces_run(
    crude: &str,
    cuts: [&Piece<5>; 3],
    below: impl Fn(f64) -> f64,
    ends: &[f64],
) -> Vec<Option<f64>> {
    let mut with_index = Vec::new();
    for (cut, number) in cuts.into_iter().zip(DIVIDED - 2..) {
        let Some(cst) = runs(crude, number)[1] else {
            return vec![None; ends.len() + 1];
        };
        with_index.push(Piece {
            from_k: cut.from_k,
            to_k: cut.to_k,
            weight: cut.weight,
            gravity: cut.gravity,
            holds: [index(cst).expect("an index")],
        });
    }
    let [before, last, residue] = [0, 1, 2].map(|i| &with_index[i]);
    let pieces = divide([before, last], residue, below, ends).expect("pieces");
    let each = pieces.iter();
    each.map(|piece| Some(of_index(piece.holds[0]).expect("a viscosity")))
        .collect()
}

/// The gases below 68 °F come first and the residue last. That one ends at the curve's end.
fn measured(crude: &str, law: &HeavyEnd) -> Vec<Printed> {
    let mut end_c = 0.0;
    let mut cuts = Vec::new();
    for number in 0..=DIVIDED {
        let of = |quantity: &str| printed(&case(crude, number), quantity);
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
        // A cut begins where the one before it ends. Merey's assay prints 765 °F for one of them, where its neighbor ends at 756.
        let from_c = end_c;
        end_c = match number {
            0 => celsius(of("cut_to").unwrap_or(GASES_F)),
            DIVIDED => law.kelvin(BOILED).expect("a temperature") - ZERO_C,
            _ => celsius(of("cut_to").expect("an end")),
        };
        cuts.push(Printed {
            from_c,
            to_c: end_c,
            weight: match number {
                0 => of("yield").unwrap_or(0.0),
                _ => of("yield").expect("a yield"),
            },
            // A limit such as "<0.05" counts as itself. Nothing is printed for the gases. Butane's own would lie below what the tower's laws know.
            gravity: of("specific_gravity").unwrap_or(0.63),
            holds,
        });
    }
    cuts
}

/// Leona's `law`: T0 in K, A and B. Every program with this refinery begins with it, and to fit it anew took a fifth of a play of the refinery's month.
/// numbers: fitted (Leona's cut ends and volume yields, `fitted`; held by tests/leona_law.rs)
const LEONA_LAW: [f64; 3] = [245.3380967992725, 8.022696162785259, 1.9724614450478497];

/// The law of a crude's boiling curve, kept for Leona and fitted for any other.
pub fn law(crude: &str) -> HeavyEnd {
    if crude != "leona" {
        return fitted(crude);
    }
    let [start_k, a, b] = LEONA_LAW;
    HeavyEnd::new(start_k, a, b).expect("a law")
}

/// Riazi's distribution by volume, fitted to the ends of the measured cuts and led through the last of them.
pub fn fitted(crude: &str) -> HeavyEnd {
    let mut above = 0.0;
    let mut points = Vec::new();
    for number in (0..=DIVIDED).rev() {
        if let Some(end) = printed(&case(crude, number), "cut_to") {
            points.push([celsius(end) + ZERO_C, 1.0 - above / 100.0]);
        }
        above += printed(&case(crude, number), "volume_yield").unwrap_or(0.0);
    }
    points.reverse();
    let [kelvin, share] = points[points.len() - 1];
    let law = HeavyEnd::fit(&points).expect("a law");
    law.through(kelvin, share).expect("a law through a point")
}

/// Paraffins, naphthenes and aromatics of a naphtha in 100 of it. The analysis does not add up to 100, so it is scaled.
fn groups(crude: &str, number: usize) -> [f64; 3] {
    let found = ["paraffins", "naphthenes", "aromatics"].map(|q| plant(&case(crude, number), q));
    let all: f64 = found.iter().sum();
    found.map(|weight| 100.0 * weight / all)
}

/// An assay with its residue in pieces, and its boiling curve by weight.
fn assay(crude: &str) -> Arc<Assay> {
    let law = law(crude);
    let mut cuts = measured(crude, &law);
    let piece = |cut: &Printed| Piece {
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
    let pieces_run = pieces_run(crude, [&before, &last, &residue], below, &ends);
    cuts.truncate(DIVIDED);
    cuts.extend(pieces.iter().map(|piece| Printed {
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
        for c in steps.take_while(|c| number >= DIVIDED && *c < cut.to_c - 1e-9 && *c <= LAST_C) {
            curve.push([c, under + cut.weight / 100.0 * at(c) / at(cut.to_c)]);
        }
        under += cut.weight / 100.0;
        curve.push([cut.to_c, f64::min(under, 1.0)]);
    }

    let of = |quantity: &str| plant(&case(crude, DIVIDED), quantity);
    let [nickel, vanadium] = ["nickel", "vanadium"].map(of);
    let cuts = cuts.into_iter().enumerate().map(|(number, cut)| {
        let [hydrogen, sulfur, nitrogen, metal, carbon] = cut.holds;
        // Of the cuts' nickel the assays only print a limit.
        let limit = if number < DIVIDED {
            printed(&case(crude, number), "nickel")
        } else {
            None
        };
        let nickel = (metal * nickel / vanadium).min(limit.map_or(f64::INFINITY, |ppm| ppm / 1e4));
        Cut {
            from_c: cut.from_c,
            to_c: cut.to_c,
            weight: cut.weight,
            gravity: cut.gravity,
            holds: [hydrogen, sulfur, nitrogen, metal, carbon, nickel],
            groups: (1..=3).contains(&number).then(|| groups(crude, number)),
            runs: match number {
                DIVIDED.. => [None, pieces_run[number - DIVIDED]],
                _ if HEAVY.contains(&number) => runs(crude, number),
                _ => [None; 2],
            },
        }
    });
    let whole = plant(&format!("crude/{crude}"), "specific_gravity");
    let made = Assay::new(crude, whole, cuts.collect(), curve);
    let sodium = plant(&format!("crude/{crude}"), "sodium");
    Arc::new(
        made.and_then(|one| one.with_sodium(sodium))
            .expect("an assay"),
    )
}

/// The crude of the twin.
pub fn leona() -> &'static Arc<Assay> {
    static LEONA: LazyLock<Arc<Assay>> = LazyLock::new(|| assay("leona"));
    &LEONA
}

/// The heavier one, from the same page.
pub fn merey() -> &'static Arc<Assay> {
    static MEREY: LazyLock<Arc<Assay>> = LazyLock::new(|| assay("merey"));
    &MEREY
}

/// So many thousandths of the weight are Merey, and the others Leona. Nothing of one of them is the other as it was measured.
pub fn blend(merey_thousandths: u32) -> Arc<Assay> {
    let rest = 1000 - merey_thousandths;
    let name = format!("leona{rest}-merey{merey_thousandths}");
    let shares = [rest, merey_thousandths].map(|share| f64::from(share) / 1e3);
    let [light, heavy] = [leona(), merey()];
    Arc::new(Assay::mixed(name, &[(light, shares[0]), (heavy, shares[1])]).expect("a mixture"))
}

/// The laws of the towers end at a specific gravity of 1.076, and the tar of a heavy crude can lie beyond.
pub fn known(assay: &Assay) -> Result<Cuts, CrudeError> {
    let cuts = assay.cuts().iter();
    let gravity: Vec<_> = cuts.map(|cut| [cut.to_c, cut.gravity]).collect();
    Cuts::measured(assay.curve(), kg_h(), &gravity, CUT_K, LAST_C)
}

pub fn slices(assay: &Assay) -> Cuts {
    known(assay).expect("a crude that the towers know")
}

/// The plant's tower with its products at the plant's cut points. As much of what boils below the first is liquid as at the plant.
pub fn tower(assay: &Assay) -> Tower {
    let mut tower = crude::tower(crude::stripping());
    let boiled = |c| assay.boiled(c);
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

/// A tower at a share of its flows, as a board man turns it down: steam, products and the heat of the pumparounds go with the crude. So every tray stays as
/// warm as it was.
pub fn at_load(mut tower: Tower, share: f64) -> Tower {
    for flow in [
        &mut tower.distillate_kg_h,
        &mut tower.steam_kg_h,
        &mut tower.feed_steam_kg_h,
    ] {
        *flow *= share;
    }
    for side in &mut tower.sides {
        side.steam_kg_h *= share;
        side.product_kg_h *= share;
    }
    for pump in &mut tower.pumparounds {
        pump.heat_j_h *= share;
    }
    tower
}

/// Where Luján's light and heavy gas oil end, °C.
pub fn vacuum_cut_points_c() -> [f64; 2] {
    ["light", "heavy"]
        .map(|name| celsius(plant(vacuum::AFTER, &format!("{name}_gas_oil_cut_point"))))
}

/// Luján's vacuum tower with what boils up to its own cut points as gas oil. `residue`: the oil that comes from the crude tower.
pub fn vacuum_tower(assay: &Assay, residue: &Cuts, share: f64) -> Tower {
    let boiled = |c| assay.boiled(c);
    let [light, heavy] = vacuum_cut_points_c().map(boiled);
    let first = boiled(CUT_POINTS_C[4]);
    vacuum::tower(
        residue,
        1.0,
        (light - first) * kg_h() * share,
        (heavy - light) * kg_h() * share,
    )
}

/// The part of a stretch between two temperatures that lies in a slice.
fn overlap(from: f64, to: f64, slice: &[f64]) -> f64 {
    (to.min(slice[1]) - from.max(slice[0])).max(0.0) / (to - from)
}

/// Lumps in a naphtha (1 to 3), or in the gases (0): which one, in which slice, and its weight in 100 of the crude.
fn lumps_of(assay: &Assay, number: usize, edges: &[f64]) -> Vec<(Lump, usize, f64)> {
    let cut = assay.cuts()[number];
    let mut found = Vec::new();
    for (s, slice) in edges.windows(2).enumerate() {
        let Some(groups) = cut.groups else {
            let part = cut.weight * overlap(cut.from_c, cut.to_c, slice);
            found.push((Lump::Paraffin(4), s, part));
            continue;
        };
        let [paraffins, naphthenes, aromatics] = groups.map(|share| share * cut.weight / 100.0);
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
pub fn lumps(assay: &Assay) -> Vec<(Lump, Vec<f64>)> {
    let edges = slices(assay).edges_c;
    let mut weights = vec![vec![0.0; edges.len() - 1]; LUMPS.len()];
    for (lump, slice, weight) in (0..4).flat_map(|number| lumps_of(assay, number, &edges)) {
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
pub fn hydrogen_of_naphtha(assay: &Assay, number: usize) -> f64 {
    let [mut hydrogen, mut all] = [0.0; 2];
    for (lump, _, weight) in lumps_of(assay, number, &slices(assay).edges_c) {
        let [c, h] = lump.atoms().map(f64::from);
        hydrogen += weight * 1.008 * h / (12.011 * c + 1.008 * h);
        all += weight;
    }
    100.0 * hydrogen / all
}

/// Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium in 100 of a heavy cut. The assays print no oxygen.
pub fn elements(cut: &Cut) -> [f64; 7] {
    let [hydrogen, sulfur, nitrogen, vanadium, _, nickel] = cut.holds;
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
    assay: &Assay,
    share: f64,
    lump: impl Fn(Lump) -> ComponentIx,
    heavy: impl Fn(usize) -> ComponentIx,
) -> Vec<(ComponentIx, MaterialAmount)> {
    let hundredth = kg_h() * share / 100.0;
    let molecules = lumps(assay).into_iter().map(|(which, weights)| {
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
    let oils = HEAVY.map(|number| {
        let cut = &assay.cuts()[number];
        let kilograms = hundredth * cut.weight;
        (heavy(number), attributed(kilograms, elements(cut)))
    });
    molecules.chain(oils).collect()
}

/// Where each component boils, and how the network knows the heavy cuts.
pub fn crude(
    assay: &Assay,
    lump: impl Fn(Lump) -> ComponentIx,
    heavy: impl Fn(usize) -> ComponentIx,
    known: Known,
) -> Crude {
    let slices = slices(assay);
    let shares = |weights: Vec<f64>| {
        let all: f64 = weights.iter().sum();
        weights.into_iter().map(|weight| weight / all).collect()
    };
    let mut parts: Vec<Boils> = lumps(assay)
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
    for (number, cut) in assay.cuts().iter().enumerate().skip(*HEAVY.start()) {
        let inside = |slice: &[f64]| {
            let [from, to] =
                [slice[0], slice[1]].map(|c| assay.boiled(c.clamp(cut.from_c, cut.to_c)));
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
