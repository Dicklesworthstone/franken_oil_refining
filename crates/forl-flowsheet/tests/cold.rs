//! The loop of propane that cools what water cannot, and the law of its machine (`src/chiller.rs`, `crates/forl-archetype/src/site/cold.rs`, RC-33.83).
//!
//! The rule was stamped by two outside authorities at 19:50:38 UTC on 2026-12-26 and the forecast at 19:51:43. Then the answers of three open sets of data were
//! read: a heat pump in Aachen, one in Barcelona, and what a maker lists for thirteen machines.
//!
//! `scripts/plant/cold_reference.py` is the second calculation. It made the forecast, and it checks the refinery's loop. Lines that begin with `number`,
//! `verdict` or `told` go into the log of `scripts/e2e/rc_33_cold.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_refinery.rs"]
mod site;

use forl_flowsheet::chiller::{RATIOS, SUCTION_PA, efficiency};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, RANGE_PA, Side};
use site::cold::{self, APPROACH_K, Cold};
use site::own_gas::{self, HOUR_S};
use site::refinery::{Basis, plant::plant, reformer_drums};
use site::{ZERO_K, cooling, pumps};
use std::sync::OnceLock;

/// The loop in the usual hour, and what the stabilizer's condenser and the second drum give, W.
fn settled() -> &'static (Cold, [f64; 2]) {
    static ALL: OnceLock<(Cold, [f64; 2])> = OnceLock::new();
    ALL.get_or_init(|| {
        let basis: Basis = site::basis();
        let whole = site::run(&basis).expect("the refinery settles");
        let dry = site::parted(&basis, &whole);
        let own = own_gas::run(&basis, &whole, &dry).expect("it burns");
        let drum = pumps::propane_w(&basis, &whole, &own.pushed).unwrap();
        (own.steam.cold, [own.steam.condensers[1] / HOUR_S, drum])
    })
}

fn near(a: f64, b: f64, part: f64) {
    assert!((a / b - 1.0).abs() < part, "{a} {b}");
}

/// Judgment 6 in the usual hour.
#[test]
fn the_loop_closes_its_books() {
    let (cold, [head_w, drum_w]) = settled();
    let [before, compressed, condensed, valve] = cold.corners;
    near(cold.head_w[0] + cold.head_w[1], *head_w, 1e-12);
    near(cold.drum_w, *drum_w, 1e-12);
    assert!(cold.gap().abs() < 1e-9, "{:e}", cold.gap());
    // Each part of the loop by itself.
    near(cold.kg_s * (before.j_kg - valve.j_kg), cold.taken_w(), 1e-9);
    near(cold.kg_s * (compressed.j_kg - before.j_kg), cold.watt, 1e-9);
    assert_eq!(condensed.j_kg, valve.j_kg);
    assert_eq!(
        [before.pascal, compressed.pascal],
        [valve.pascal, condensed.pascal]
    );

    // What water takes of the stabilizer's head, from the vapor that comes to it.
    let head = &cold.head;
    let names: Vec<&str> = head.names.iter().map(String::as_str).collect();
    let oils = Hydrocarbons::new(&names).unwrap();
    let warm = oils.split(cold.water_k, head.pascal, &head.shares).unwrap();
    let colder = oils
        .split(head.behind.kelvin, head.pascal, &head.shares)
        .unwrap();
    near(colder.j_mol, head.behind.j_mol, 1e-6);
    near(
        head.mol_s * (warm.j_mol - colder.j_mol),
        cold.head_w[1],
        1e-6,
    );
    let drums = reformer_drums()[2].kelvin;
    let coldest_k = drums.min(head.behind.kelvin);
    near(before.kelvin, coldest_k - APPROACH_K, 1e-12);

    let carnot = cold.water_k / before.kelvin - 1.0;
    assert!(cold.watt > cold.taken_w() * carnot);
    println!(
        "\ntold the stabilizer's head gives {:.4} MW at {:.2} K and {:.0} Pa, {:.4} to the water and {:.4} to the propane; the second drum gives {:.4} at {drums:.2} K",
        head_w / 1e6,
        head.behind.kelvin,
        head.pascal,
        cold.head_w[0] / 1e6,
        cold.head_w[1] / 1e6,
        drum_w / 1e6
    );
    println!(
        "told {:.4} kg/s of propane from {:.0} to {:.0} Pa, efficiency {:.4}, {:.2} kW, cold over electricity {:.3} (Carnot {:.3}), {:.4} MW to the water, {:.0} m3/h before the machine",
        cold.kg_s,
        before.pascal,
        compressed.pascal,
        cold.efficiency,
        cold.watt / 1e3,
        cold.taken_w() / cold.watt,
        1.0 / carnot,
        cold.given_w() / 1e6,
        HOUR_S * cold.kg_s / before.kg_m3
    );
    for (name, one) in ["before", "compressed", "condensed", "valve"]
        .iter()
        .zip(cold.corners)
    {
        println!("told {name}: {one:?}");
    }
    assert!(compressed.kg_m3 > before.kg_m3 && condensed.kg_m3 > compressed.kg_m3);
    assert!(valve.kg_m3 > before.kg_m3 && valve.vapor > 0.0 && valve.vapor < 1.0);
}

/// Colder propane and warmer water both ask for more electricity.
#[test]
fn colder_and_warmer_cost_more() {
    let (usual, [_, drum_w]) = settled();
    let drum = [*drum_w, reformer_drums()[2].kelvin];
    let with = |approach_k, warmer_k| cold::with(approach_k, usual.head.clone(), drum, warmer_k);
    let powers = [3.0, APPROACH_K, 10.0].map(|approach| with(approach, 0.0).unwrap().watt);
    println!("\ntold with 3, 5 and 10 K between propane and the coldest stream: {powers:?} W");
    assert!(powers.is_sorted() && powers[0] < powers[2]);
    let warmer = [0.0, 5.0, 13.0].map(|warmer| with(APPROACH_K, warmer).unwrap());
    println!(
        "told with water 0, 5 and 13 K warmer: {:?} W",
        warmer.each_ref().map(|one| one.watt)
    );
    assert!(warmer.is_sorted_by(|a, b| a.watt < b.watt && a.taken_w() < b.taken_w()));
    // No loop runs backwards.
    assert_eq!(
        with(APPROACH_K, -30.0).unwrap_err().refusal_code(),
        Some(110)
    );
    let nothing = cold::run(usual.head.clone(), [0.0, drum[1]], 0.0);
    assert_eq!(nothing.unwrap_err().refusal_code(), Some(110));
}

/// Outside of what it was set on the law says so by name.
#[test]
fn the_law_names_its_range() {
    let name = |found: Result<f64, GasError>| match found {
        Err(GasError::OutsideDomain { variable, .. }) => variable,
        other => panic!("{other:?}"),
    };
    let at = |low, ratio, warmer| efficiency([low, low * ratio], warmer);
    assert_eq!(name(at(5e5, 1.9, 0.0)), "ratio_of_pressures");
    assert_eq!(name(at(1e5, 18.1, 0.0)), "ratio_of_pressures");
    assert_eq!(name(at(5e5, f64::NAN, 0.0)), "ratio_of_pressures");
    assert_eq!(name(at(4.9e4, 3.0, 0.0)), "suction_pa");
    assert_eq!(name(at(7.6e5, 3.0, 0.0)), "suction_pa");
    assert_eq!(name(at(5e5, 3.0, -0.1)), "superheat_k");
    assert_eq!(name(at(5e5, 3.0, f64::NAN)), "superheat_k");
    for (low, ratio) in [(SUCTION_PA[0], RATIOS[0]), (SUCTION_PA[0], RATIOS[1])] {
        assert!(at(low, ratio, 20.0).is_ok());
    }
}

/// The same boiling pressure from the two sides: at it both phases have one fugacity.
#[test]
fn propane_boils_where_both_phases_agree() {
    let propane = Hydrocarbons::new(&["propane"]).unwrap();
    for kelvin in [250.0, 278.26, 311.0, 330.0] {
        let pascal = cold::boils_under(&propane, kelvin).unwrap();
        let ln = |side| {
            propane
                .phase(kelvin, pascal, &[1.0], side)
                .unwrap()
                .ln_fugacity[0]
        };
        let gap = ln(Side::Liquid) - ln(Side::Vapor);
        assert!(gap.abs() < 1e-9, "{kelvin} {gap:e}");
    }
}

/// A table of `scripts/plant/cold_reference.py`: its columns by name.
struct Table {
    names: Vec<&'static str>,
    rows: Vec<Vec<&'static str>>,
}

impl Table {
    fn read(text: &'static str) -> Self {
        let mut lines = text.lines().filter(|line| !line.starts_with("# "));
        let cells = |line: &'static str| line.split('\t').collect::<Vec<_>>();
        let names = cells(lines.next().unwrap());
        let rows: Vec<_> = lines.map(cells).collect();
        assert!(!rows.is_empty() && rows.iter().all(|row| row.len() == names.len()));
        Self { names, rows }
    }

    /// Nothing where a cell is empty.
    fn some(&self, name: &str) -> Vec<Option<f64>> {
        let at = self.names.iter().position(|one| *one == name);
        let at = at.unwrap_or_else(|| panic!("no column {name}"));
        let cells = self.rows.iter().map(|row| row[at]);
        cells
            .map(|cell| (!cell.is_empty()).then(|| cell.parse().unwrap()))
            .collect()
    }

    fn column(&self, name: &str) -> Vec<f64> {
        self.some(name).into_iter().map(Option::unwrap).collect()
    }
}

macro_rules! table {
    ($name:literal) => {
        Table::read(include_str!(concat!(
            "../../../tests/fixtures/plant/cold_",
            $name,
            ".tsv"
        )))
    };
}

fn rms(values: impl IntoIterator<Item = f64>) -> f64 {
    let values: Vec<f64> = values.into_iter().collect();
    assert!(!values.is_empty() && values.iter().all(|one| one.is_finite()));
    (values.iter().map(|one| one * one).sum::<f64>() / values.len() as f64).sqrt()
}

fn verdict(name: &str, good: bool) {
    println!("verdict {name}: {}", if good { "holds" } else { "FAILS" });
}

/// What a machine without losses needs, J/kg, and the vapor's boiling point, K.
fn lossless(propane: &Hydrocarbons, kelvin: f64, [low, high]: [f64; 2]) -> [f64; 2] {
    let before = propane.vapor(kelvin, low, &[1.0]).unwrap();
    let behind = propane.raised_without_loss(&before, high, &[1.0]).unwrap();
    let dew = propane.boils(low, &[1.0]).unwrap().0;
    [(behind.j_mol - before.j_mol) / propane.kg_mol()[0], dew]
}

/// The boiling point under any pressure of the condenser in Aachen, K. One state lies above the 2.6 MPa up to which FORL's own search is allowed. There it
/// is the temperature at which both phases, which FORL has up to 6 MPa, hold the same fugacity.
fn boils_at(propane: &Hydrocarbons, pascal: f64) -> f64 {
    let top = RANGE_PA[1];
    let known = propane.boils(pascal.min(top), &[1.0]).unwrap().0;
    if pascal <= top {
        return known;
    }
    let gap = |kelvin: f64| {
        let ln = |side| propane.phase(kelvin, pascal, &[1.0], side).unwrap();
        ln(Side::Liquid).ln_fugacity[0] - ln(Side::Vapor).ln_fugacity[0]
    };
    let (mut before, mut here) = (known, known + 0.5);
    for _ in 0..40 {
        let slope = (gap(here) - gap(before)) / (here - before);
        let step = gap(here) / slope;
        (before, here) = (here, here - step);
        if step.abs() < 1e-9 {
            return here;
        }
    }
    panic!("no boiling point under {pascal} Pa");
}

/// The greatest distance of two rows of numbers, as a share.
fn farthest(here: &[f64], there: &[f64]) -> f64 {
    assert_eq!(here.len(), there.len());
    let each = here.iter().zip(there).map(|(a, b)| (a / b - 1.0).abs());
    each.map(|gap| if gap.is_nan() { f64::INFINITY } else { gap })
        .fold(0.0, f64::max)
}

/// The law's unit of pressure is not named where it is printed. The points that it was set on tell it.
#[test]
fn the_law_returns_the_points_it_was_set_on() {
    let points = table!("set_on_reference");
    let [warmer, low, high, printed] =
        ["DeltaT_sh_K", "p_suc_bar", "p_dis_bar", "eta_is"].map(|name| points.column(name));
    // Some of them have a ratio below 2, where FORL refuses.
    let miss = |i: usize| {
        let found = efficiency([1e5 * low[i], 1e5 * high[i]], warmer[i]);
        Some((found.ok()? - printed[i]).abs())
    };
    let misses: Vec<f64> = (0..printed.len()).filter_map(miss).collect();
    let mean = misses.iter().sum::<f64>() / misses.len() as f64;
    println!(
        "\nnumber the law misses {} of its {} points of hydrocarbons by {mean:.4} on average, {:.4} at most",
        misses.len(),
        printed.len(),
        misses.iter().copied().fold(0.0, f64::max)
    );
    // Its authors print 0.012 as the mean over all of their points.
    assert!(misses.len() > 50 && mean < 0.02, "{mean}");
    let of = |name: &str| plant("compressor/doughty", name);
    assert_eq!(RATIOS, ["ratio_from", "ratio_to"].map(of));
    assert_eq!(
        SUCTION_PA,
        ["suction_from", "suction_to"].map(|n| 1e3 * of(n))
    );
    // Its coefficients as printed, in a state where every term counts.
    let [low, ratio, warmer] = [500.0_f64, 4.0_f64, 10.0];
    let printed = of("best") + of("warm") * warmer
        - of("lost") / ratio.powf(of("slower") * low)
        - of("steep") * ratio.powf(of("hydrocarbons"));
    near(efficiency([5e5, 2e6], warmer).unwrap(), printed, 1e-12);
}

/// Judgments 1, 2 and 4, and 7 for these machines: FORL's library returns the stamped forecast, and the numbers that were judged.
#[test]
fn two_measured_machines() {
    let propane = Hydrocarbons::new(&["propane"]).unwrap();
    let aachen = table!("aachen_forecast");
    let of = |name: &str| aachen.column(name);
    let bar = |name: &str| -> Vec<f64> { of(name).into_iter().map(|p| 1e5 * p).collect() };
    let warm = |name: &str| -> Vec<f64> { of(name).into_iter().map(|t| t + ZERO_K).collect() };
    let [low, high, enters_pa, leaves_pa] = [
        "p_com_in_bar",
        "p_com_out_bar",
        "p_con_in_bar",
        "p_con_out_bar",
    ]
    .map(bar);
    let [starts_k, enters_k, leaves_k] = ["T_com_in_C", "T_con_in_C", "T_con_out_C"].map(warm);
    let count = low.len();
    let foretold: Vec<[f64; 5]> = (0..count)
        .map(|i| {
            let [work, dew_k] = lossless(&propane, starts_k[i], [low[i], high[i]]);
            let boils_k = boils_at(&propane, leaves_pa[i]);
            let phase = |kelvin, pascal, side| propane.phase(kelvin, pascal, &[1.0], side).unwrap();
            let gives = phase(enters_k[i], enters_pa[i], Side::Vapor).j_mol
                - phase(leaves_k[i], leaves_pa[i], Side::Liquid).j_mol;
            let law = efficiency([low[i], high[i]], starts_k[i] - dew_k).unwrap();
            [dew_k, boils_k, work, gives / propane.kg_mol()[0], law]
        })
        .collect();
    let [dew_k, boils_k, work, gives, law] =
        std::array::from_fn(|k| foretold.iter().map(|row| row[k]).collect::<Vec<f64>>());
    println!();
    for (name, here) in [
        ("boils_low_k", &dew_k),
        ("boils_high_k", &boils_k),
        ("work_j_kg", &work),
        ("gives_j_kg", &gives),
        ("eta_doughty", &law),
    ] {
        let gap = farthest(here, &of(&format!("told_{name}")));
        println!("number Aachen {name}: at most {gap:.1e} from the stamped forecast");
        assert!(gap < 2e-3);
    }
    let flow: Vec<f64> = of("m_flow_ref_gs").iter().map(|g| g / 1e3).collect();
    let [water, unsure, watt, speed] = [
        "Q_flow_con_hyd_kW",
        "U_Q_flow_con_hyd_kW",
        "P_el_com_kW",
        "f_comp_set_Hz",
    ]
    .map(of);
    let counts = |i: &usize| leaves_k[*i] <= boils_k[*i] - 1.0 && unsure[*i] <= 0.1 * water[*i];
    let sure: Vec<usize> = (0..count).filter(counts).collect();
    let heat = 100.0
        * rms(sure
            .iter()
            .map(|&i| flow[i] * gives[i] / (1e3 * water[i]) - 1.0));
    println!(
        "number 1: the propane's heat misses the water's by {heat:.2} in 100 over {} of {count} states (5)",
        sure.len()
    );
    verdict("1", heat <= 5.0);
    assert!((heat - 7.43).abs() < 0.05, "{heat}");
    let drop = |a: &str, b: &str| -> Vec<f64> {
        let (a, b) = (of(a), of(b));
        a.iter().zip(b).map(|(a, b)| 1e3 * (a - b)).collect()
    };
    let theirs = drop("h_con_in_kJkg", "h_con_out_kJkg");
    let heat = 100.0 * rms(sure.iter().map(|&i| gives[i] / theirs[i] - 1.0));
    let theirs = drop("h_com_out_is_kJkg", "h_com_in_kJkg");
    let lifted = 100.0 * rms((0..count).map(|i| work[i] / theirs[i] - 1.0));
    let boiling = [(&boils_k, "T_c_C"), (&dew_k, "T_e_C")]
        .map(|(here, there)| rms(here.iter().zip(warm(there)).map(|(a, b)| a - b)));
    println!(
        "number 2: against REFPROP heat {heat:.2} and work {lifted:.2} in 100 (2), boiling {:.3} and {:.3} K (0.5)",
        boiling[0], boiling[1]
    );
    let good = heat <= 2.0 && lifted <= 2.0 && boiling.iter().all(|gap| *gap <= 0.5);
    verdict("2", good);
    assert!(good);

    let ratio: Vec<f64> = (0..count)
        .map(|i| flow[i] * work[i] / law[i] / (1e3 * watt[i]))
        .collect();
    let height = 100.0 * rms(ratio.iter().map(|one| one - 1.0));
    // Around the mean at each of the two speeds.
    let scatter = |ratio: &[f64]| {
        let mut all = Vec::new();
        for at in [50.0, 90.0] {
            let own = ratio.iter().zip(&speed).filter(|(_, hertz)| **hertz == at);
            let own: Vec<f64> = own.map(|(one, _)| one.ln()).collect();
            let mean = own.iter().sum::<f64>() / own.len() as f64;
            all.extend(own.iter().map(|one| one - mean));
        }
        assert_eq!(all.len(), ratio.len());
        100.0 * rms(all)
    };
    let set_on = table!("set_on_reference").column("eta_is");
    let flat = set_on.iter().sum::<f64>() / set_on.len() as f64;
    let even = ratio.iter().zip(&law).map(|(one, law)| one * law / flat);
    let [shape, one_number] = [scatter(&ratio), scatter(&even.collect::<Vec<_>>())];
    let other = barcelona(&propane);
    println!(
        "number 4: electricity in Aachen {height:.2} and in Barcelona {other:.2} in 100 (15); scatter in Aachen {shape:.2} against {one_number:.2} with one number"
    );
    let good = height <= 15.0 && other <= 15.0 && shape < one_number;
    verdict("4", good);
    assert!(good && (height - 5.38).abs() < 0.05 && (other - 12.97).abs() < 0.05);
}

/// How far the electricity of the machine in Barcelona is missed, in 100.
fn barcelona(propane: &Hydrocarbons) -> f64 {
    let table = table!("barcelona_forecast");
    let of = |name: &str| table.column(name);
    let [cold, hot, warmer, flow, watt] = [
        "Evaporator_saturation_temperature",
        "Condenser_saturation_temperature",
        "Superheating",
        "Refrigerant_Mass_flow",
        "Compressor_power_consumption",
    ]
    .map(of);
    let foretold: Vec<[f64; 3]> = (0..cold.len())
        .map(|i| {
            let ends = [cold[i], hot[i]].map(|t| cold::boils_under(propane, t + ZERO_K).unwrap());
            let starts_k = cold[i] + ZERO_K + warmer[i];
            let [work, dew_k] = lossless(propane, starts_k, ends);
            [ends[0], work, efficiency(ends, starts_k - dew_k).unwrap()]
        })
        .collect();
    for (k, name) in ["low_pa", "work_j_kg", "eta_doughty"]
        .into_iter()
        .enumerate()
    {
        let here: Vec<f64> = foretold.iter().map(|row| row[k]).collect();
        let gap = farthest(&here, &of(&format!("told_{name}")));
        println!("number Barcelona {name}: at most {gap:.1e} from the stamped forecast");
        assert!(gap < 2e-3);
    }
    let miss = |(i, [_, work, law]): (usize, &[f64; 3])| {
        flow[i] / 1e3 * work / law / (1e3 * watt[i]) - 1.0
    };
    100.0 * rms(foretold.iter().enumerate().map(miss))
}

/// Judgment 3, and 7 for these machines. Where several names share their numbers and their size each name counts, as the rule has it.
#[test]
fn thirteen_machines_of_a_maker() {
    let propane = Hydrocarbons::new(&["propane"]).unwrap();
    let points = table!("makers_forecast");
    let of = |name: &str| points.column(name);
    let [low, high, comes] = ["p_suc_bar", "p_dis_bar", "T_suc_C"].map(of);
    let [told_work, told_law] = ["told_work_j_kg", "told_eta_doughty"].map(of);
    let mut worst = [0.0_f64; 2];
    // Nothing where the ratio of pressures lies outside of what the law was set for.
    let mut laws = Vec::new();
    for i in 0..low.len() {
        let ends = [1e5 * low[i], 1e5 * high[i]];
        let [work, dew_k] = lossless(&propane, comes[i] + ZERO_K, ends);
        worst[0] = worst[0].max(farthest(&[work], &[told_work[i]]));
        laws.push(match efficiency(ends, comes[i] + ZERO_K - dew_k) {
            Ok(law) => {
                worst[1] = worst[1].max(farthest(&[law], &[told_law[i]]));
                Some(law)
            }
            Err(GasError::OutsideDomain { variable, .. }) => {
                assert_eq!(variable, "ratio_of_pressures");
                None
            }
            Err(other) => panic!("{other:?}"),
        });
    }
    println!(
        "\nnumber the maker's {} points: work without losses at most {:.1e} from the stamped forecast, efficiency {:.1e}",
        laws.len(),
        worst[0],
        worst[1]
    );
    assert!(worst[0] < 2e-3 && worst[1] < 2e-3);
    let machines = include_str!("../../../tests/fixtures/plant/cold_machines_reference.tsv");
    let mut each = Vec::new();
    for line in machines.lines().skip(2) {
        let cells: Vec<_> = line.split('\t').collect();
        let listed = points.some(cells[0]);
        let misses = listed.iter().zip(&laws);
        let misses = misses.filter_map(|(listed, law)| Some((*listed)? / (*law)? - 1.0));
        let miss = 100.0 * rms(misses);
        // These two have the size of the machines that the law was set on.
        let kin = ["Bitzer 2DESP-2Z", "Bock HG22e"].contains(&cells[0]);
        let why = if kin { ", not judged" } else { "" };
        println!("told {}: {miss:.2} in 100{why}", cells[1]);
        if !kin {
            each.extend(cells[1].split(", ").map(|_| miss));
        }
    }
    assert_eq!(each.len(), 13);
    let miss = rms(each);
    println!(
        "number 3: the electricity of thirteen listed machines is missed by {miss:.2} in 100 (10)"
    );
    verdict("3", miss <= 10.0);
    assert!((miss - 23.80).abs() < 0.05, "{miss}");
}

/// Whether the crude tower gives more kerosene or less, the reformer runs nearly alike, and so does the loop. Told for the other seven settings of the month's
/// menu.
#[test]
fn other_settings_of_the_crude_tower() {
    let basis = site::basis();
    let built = site::usual_size(&basis).expect("it is built for its usual hour");
    let usual = settled().0.watt;
    let mut most = 0.0_f64;
    println!();
    for [kerosene, diesel, gas_oil] in [
        [0.85, 1.0, 1.0],
        [1.0, 0.92, 1.0],
        [1.0, 1.0, 0.85],
        [1.0, 1.03, 1.0],
        [1.1, 1.0, 1.0],
        [1.15, 0.96, 1.0],
        [1.2, 0.95, 1.0],
    ] {
        let hour = site::Hour {
            kerosene,
            diesel,
            gas_oil,
            ..site::Hour::default()
        };
        let whole = site::run_in(&basis, hour, &built).expect("the refinery settles");
        let dry = site::parted(&basis, &whole);
        let own = own_gas::run(&basis, &whole, &dry).expect("it burns");
        let cold = &own.steam.cold;
        println!(
            "told with {kerosene}, {diesel} and {gas_oil} of the usual kerosene, diesel and gas oil the loop takes {:.6} MW of cold and {:.4} kW",
            cold.taken_w() / 1e6,
            cold.watt / 1e3
        );
        most = most.max((cold.watt / usual - 1.0).abs());
    }
    println!(
        "told that is at most {most:.1e} from the usual {:.4} kW",
        usual / 1e3
    );
}

/// The books of `RECONTACT2` count heat and work together, as those of every drum in this refinery. So the propane takes away what the machine and the pump
/// before the drum brought and the machine's own cooler left (RC-33.89). Until then it took a little less than it would have had to.
#[test]
fn the_propane_takes_the_work_that_comes_to_the_second_drum() {
    let basis = site::basis();
    let whole = site::run(&basis).expect("the refinery settles");
    let dry = site::parted(&basis, &whole);
    let own = own_gas::run(&basis, &whole, &dry).expect("it burns");
    let others: f64 = cooling::others_w(&whole, &own).unwrap().iter().sum();
    let lifted = pumps::run(&basis, &whole, &own, others).expect("the pumps lift");
    let gas = own.pushed.iter().find(|one| one.name == "net-gas-2");
    let liquid = lifted.iter().find(|one| one.name == "reformer-liquid");
    let (gas, pump_w) = (gas.unwrap(), liquid.unwrap().shaft_w());
    let book_w = -(whole.rest.unit("RECONTACT2").heat_into_unit_j as f64) / HOUR_S;
    let cold = &own.steam.cold;
    near(
        cold.drum_w + gas.cooled_w(),
        book_w + gas.watt() + pump_w,
        1e-12,
    );
    println!(
        "\ntold the cooler behind the last machine for net gas takes {:.1} kW more than its work, and the pump gives its liquid {:.1}: the propane takes {:+.2} in 100 more than by the drum's book alone",
        (gas.cooled_w() - gas.watt()) / 1e3,
        pump_w / 1e3,
        100.0 * (cold.drum_w - book_w) / (cold.taken_w() - cold.drum_w + book_w)
    );
    assert!(cold.drum_w > book_w);
}
