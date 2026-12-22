//! The desulfurization rate law against a pilot reactor and a working diesel unit.
//!
//! - Shokri et al. (2010) ran a gas oil through a pilot reactor at 18 designed settings, so temperature, flow and pressure vary
//!   on their own. The law is fitted on 17 runs and judged on the one left out, 18 times.
//! - Petromidia's diesel unit (2025) printed eight days, 1 to 4 and 47 to 50. The operators held the product near 10 ppm of
//!   sulfur. The law is fitted on the first four days and set beside the last four, with ageing of the catalyst and without.
//!   The first four days show no ageing, so a fit that allows it returns zero.
//!   Such days turn out not to test a rate law at all, and `days_held_at_one_product_do_not_test_a_rate_law` shows why.
//! - Bandar Abbas's diesel unit (Daneshvar and Fatemi 2011) printed its feed, its flows, the temperature at both ends of its
//!   bed, and four pairs of runs that differ in one setting. The pilot's law goes down that bed with nothing set on the plant,
//!   and then with its rate alone set on one run of a pair to foretell the other. The points stand in drawings;
//!   `scripts/plant/read_drawing.py` reads them and checks the readings against a table of the same paper.
mod plant;

use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::reforming::{GASES, ReformingGas};
use forl_unitops::hydrotreater::bed::{AdiabaticBed, BedStation};
use forl_unitops::hydrotreater::*;
use plant::{least_squares, plant};

const R_GAS_J_MOL_K: f64 = 8.314_462_618;
/// 351 °C, the middle of the pilot runs.
const REFERENCE_K: f64 = 624.15;

#[derive(Clone, Copy)]
struct Run {
    kelvin: f64,
    lhsv: f64,
    pascal: f64,
    sulfur_in: f64,
    sulfur_out: f64,
    day: f64,
}

/// Order, activation energy in kJ/mol, ln of the rate at 351 °C, and loss of activity per day.
type Law = [f64; 4];

fn coefficients([order, activation, ln_rate, _]: Law) -> HdsCoefficients {
    HdsCoefficients {
        order,
        rate_at_reference: ln_rate.exp(),
        activation_temperature_k: 1e3 * activation / R_GAS_J_MOL_K,
        reference_temperature_k: REFERENCE_K,
        reference_hydrogen_pressure_pa: 5e6,
        hydrogen_pressure_order: 0.0,
        lhsv_exponent: 1.0,
        refractory_inhibition: 0.0,
    }
}

fn kinetics(law: Law) -> HdsKinetics {
    let everywhere = HdsDomain {
        temperature_k: [580.0, 680.0],
        hydrogen_partial_pressure_pa: [1e6, 1e7],
        lhsv_per_hour: [0.01, 10.0],
        inlet_sulfur_ppmw: [1.0, 30_000.0],
    };
    HdsKinetics::new(coefficients(law), everywhere).unwrap()
}

fn conditions(law: Law, run: &Run) -> HydrotreaterConditions {
    HydrotreaterConditions {
        temperature_k: run.kelvin,
        hydrogen_partial_pressure_pa: run.pascal,
        lhsv_per_hour: run.lhsv,
        activity: (-law[3] * run.day).exp(),
    }
}

fn outlet(law: Law, run: &Run) -> f64 {
    kinetics(law)
        .evaluate(run.sulfur_in, 0.0, conditions(law, run))
        .unwrap()
        .outlet_sulfur_ppmw
}

fn miss(law: Law, run: &Run) -> f64 {
    (outlet(law, run) / run.sulfur_out).ln()
}

/// The rate constant that takes this run from its inlet to its outlet at its temperature, per hour.
fn implied_rate(order: f64, run: &Run) -> f64 {
    let q = order - 1.0;
    let exposure = if q == 0.0 {
        (run.sulfur_in / run.sulfur_out).ln()
    } else {
        (run.sulfur_out.powf(-q) - run.sulfur_in.powf(-q)) / q
    };
    exposure * run.lhsv
}

/// Least squares in ln(outlet), over the parts of the law marked `free`.
fn fit(start: Law, free: &[usize], runs: &[Run]) -> Law {
    let mut law = start;
    law[2] = runs
        .iter()
        .map(|r| {
            implied_rate(law[0], r).ln()
                - 1e3 * law[1] / R_GAS_J_MOL_K * (1.0 / REFERENCE_K - 1.0 / r.kelvin)
        })
        .sum::<f64>()
        / runs.len() as f64;
    let part = |of: Law| -> Vec<f64> { free.iter().map(|p| of[*p]).collect() };
    let whole = |found: &[f64]| {
        let mut whole = law;
        for (p, value) in free.iter().zip(found) {
            whole[*p] = *value;
        }
        whole
    };
    whole(&least_squares(
        &part(law),
        &part([1e-5, 1e-3, 1e-5, 1e-6]),
        &part([1.0, 0.0, f64::NEG_INFINITY, 0.0]),
        |found| runs.iter().map(|r| miss(whole(found), r)).collect(),
    ))
}

fn mean_size(misses: &[f64]) -> f64 {
    misses.iter().map(|m| m.abs()).sum::<f64>() / misses.len() as f64
}

// ---------------------------------------------------------------------------------------------------------------------------
// The pilot reactor
// ---------------------------------------------------------------------------------------------------------------------------

fn pilot() -> Vec<Run> {
    let unit = |quantity: &str| plant("hydrotreater/shokri", quantity);
    // Grams of oil that fill the catalyst bed once.
    let bed_g = unit("catalyst_volume") * unit("specific_gravity");
    (1..=18)
        .map(|n| {
            let at = |quantity: &str| plant(&format!("hydrotreater/shokri-run-{n}"), quantity);
            Run {
                kelvin: at("temperature") + 273.15,
                lhsv: at("flow") / bed_g,
                pascal: at("pressure") * 1e5,
                sulfur_in: unit("sulfur_in") * 1e4,
                sulfur_out: at("sulfur_out"),
                day: 0.0,
            }
        })
        .collect()
}

#[test]
fn a_run_left_out_is_predicted_better_than_by_a_guess() {
    let runs = pilot();
    let authors = [
        plant("hydrotreater/shokri", "order"),
        plant("hydrotreater/shokri", "activation"),
        0.0,
        0.0,
    ];
    let left_out = |start: Law, free: &[usize]| -> Vec<f64> {
        (0..runs.len())
            .map(|i| {
                let mut others = runs.clone();
                let held = others.remove(i);
                miss(fit(start, free, &others), &held)
            })
            .collect()
    };
    println!("ln(model / pilot) of the outlet sulfur, each run predicted from the other 17");
    let mut sizes = Vec::new();
    for (name, start, free) in [
        ("order, energy and rate fitted", authors, &[0, 1, 2][..]),
        ("authors' order and energy, rate fitted", authors, &[2][..]),
        (
            "first order, energy and rate fitted",
            [1.0, 90.0, 0.0, 0.0],
            &[1, 2][..],
        ),
    ] {
        let all = fit(start, free, &runs);
        let misses = left_out(start, free);
        println!(
            "  {name}: order {:.2}, {:.1} kJ/mol; mean size {:.2}, largest {:.2}",
            all[0],
            all[1],
            mean_size(&misses),
            misses.iter().fold(0.0_f64, |a, m| a.max(m.abs())),
        );
        sizes.push(mean_size(&misses));
    }
    // Without a model: the geometric mean of the other 17 runs.
    let logs: Vec<f64> = runs.iter().map(|r| r.sulfur_out.ln()).collect();
    let total: f64 = logs.iter().sum();
    let guess: Vec<f64> = logs.iter().map(|l| (total - l) / 17.0 - l).collect();
    // The last four runs repeat one setting.
    let centre = &logs[14..];
    let middle = centre.iter().sum::<f64>() / 4.0;
    let scatter = (centre.iter().map(|l| (l - middle).powi(2)).sum::<f64>() / 3.0).sqrt();
    println!(
        "  the mean of the other runs: {:.2}; the same setting run four times scatters by {scatter:.2}",
        mean_size(&guess)
    );
    assert!(sizes[0] < 0.40 && sizes[1] < 0.36, "{sizes:?}");
    assert!(sizes[1] < 0.7 * mean_size(&guess));
    // The law is far from as good as the pilot plant repeats itself. What is missing is not in the paper.
    assert!(sizes[1] > 2.0 * scatter);
}

/// The set that the crate offers holds the authors' order and activation energy and one rate fitted on all 18 runs.
#[test]
fn the_published_set_is_the_fit_to_the_pilot_runs() {
    let runs = pilot();
    let kinetics = HdsKinetics::pilot_gas_oil();
    let c = kinetics.coefficients();
    let start = [
        plant("hydrotreater/shokri", "order"),
        plant("hydrotreater/shokri", "activation"),
        0.0,
        0.0,
    ];
    let fitted = coefficients(fit(start, &[2], &runs));
    assert_eq!(c.order, fitted.order);
    let ratio = |a: f64, b: f64| (a / b - 1.0).abs();
    assert!(ratio(c.activation_temperature_k, fitted.activation_temperature_k) < 1e-3);
    assert!(
        ratio(c.rate_at_reference, fitted.rate_at_reference) < 1e-3,
        "{}",
        fitted.rate_at_reference
    );

    // Its range is the pilot's: every run is inside, and a step beyond the hottest one is refused.
    let conditions = |r: &Run| HydrotreaterConditions {
        temperature_k: r.kelvin,
        hydrogen_partial_pressure_pa: r.pascal,
        lhsv_per_hour: r.lhsv,
        activity: 1.0,
    };
    for run in &runs {
        let out = kinetics
            .evaluate(run.sulfur_in, 0.0, conditions(run))
            .unwrap();
        assert!((out.outlet_sulfur_ppmw / run.sulfur_out).ln().abs() < 1.0);
    }
    let hotter = HydrotreaterConditions {
        temperature_k: 645.0,
        ..conditions(&runs[0])
    };
    assert_eq!(
        kinetics.evaluate(11_000.0, 0.0, hotter),
        Err(HdsKineticError::OutsideDomain)
    );
}

/// The law's closed form against the differential equation it solves, stepped through the bed.
#[test]
fn stepping_through_the_bed_gives_the_same_outlet() {
    let c = HdsKinetics::pilot_gas_oil().coefficients();
    for run in pilot() {
        let rate = c.rate_at_reference
            * (c.activation_temperature_k * (1.0 / REFERENCE_K - 1.0 / run.kelvin)).exp()
            / run.lhsv;
        // In ln(sulfur), which falls smoothly: d ln S / dz = −k S^(n−1).
        let slope = |ln_s: f64| -rate * ((c.order - 1.0) * ln_s).exp();
        let steps = 4_000;
        let h = 1.0 / f64::from(steps);
        let mut ln_s = run.sulfur_in.ln();
        for _ in 0..steps {
            let k1 = slope(ln_s);
            let k2 = slope(ln_s + 0.5 * h * k1);
            let k3 = slope(ln_s + 0.5 * h * k2);
            let k4 = slope(ln_s + h * k3);
            ln_s += h / 6.0 * (k1 + 2.0 * (k2 + k3) + k4);
        }
        let closed = HdsKinetics::pilot_gas_oil()
            .evaluate(
                run.sulfur_in,
                0.0,
                HydrotreaterConditions {
                    temperature_k: run.kelvin,
                    hydrogen_partial_pressure_pa: run.pascal,
                    lhsv_per_hour: run.lhsv,
                    activity: 1.0,
                },
            )
            .unwrap()
            .outlet_sulfur_ppmw;
        assert!(
            (ln_s.exp() / closed - 1.0).abs() < 1e-8,
            "{} {closed}",
            ln_s.exp()
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// The working unit
// ---------------------------------------------------------------------------------------------------------------------------

/// The paper does not print the catalyst volume, so a hundredth of the flow in m³/h stands for the space velocity. The volume
/// goes into the fitted rate.
fn petromidia(day: u32) -> Run {
    let at = |quantity: &str| plant(&format!("hydrotreater/petromidia-day-{day}"), quantity);
    Run {
        kelvin: at("bed_temperature") + 273.15,
        lhsv: at("diesel_flow") / 100.0,
        pascal: 5e6,
        sulfur_in: at("sulfur_in") * 1e4,
        sulfur_out: at("sulfur_out") * 10.0,
        day: f64::from(day),
    }
}

#[test]
fn days_held_at_one_product_do_not_test_a_rate_law() {
    let early = [1, 2, 3, 4].map(petromidia);
    let late = [47, 48, 49, 50].map(petromidia);
    let ppm = |values: Vec<f64>| {
        values
            .iter()
            .map(|v| format!("{v:5.1}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    println!("outlet sulfur on days 47 to 50, ppm");
    println!(
        "  {:84}{}",
        "plant",
        ppm(late.iter().map(|r| r.sulfur_out).collect())
    );
    let mut best = f64::INFINITY;
    for (name, order, activation) in [
        (
            "Petromidia's own order 1, 47.75 kJ/mol",
            1.0,
            plant("hydrotreater/petromidia", "activation"),
        ),
        (
            "the pilot's order 1.4, 92.66 kJ/mol",
            plant("hydrotreater/shokri", "order"),
            plant("hydrotreater/shokri", "activation"),
        ),
    ] {
        // Day 1 ran at a fifth of the usual flow, so the fits are made with it and without it.
        for (days, train) in [("1 to 4", &early[..]), ("2 to 4", &early[1..])] {
            for free in [&[2][..], &[2, 3][..]] {
                let law = fit([order, activation, 0.0, 0.0], free, train);
                let misses: Vec<f64> = late.iter().map(|r| miss(law, r)).collect();
                let ageing = match free.len() {
                    1 => "no ageing".to_string(),
                    _ => format!("ageing fitted: {:.4}/day", law[3]),
                };
                println!(
                    "  {:84}{}   mean |ln| {:.2}",
                    format!("{name}, set on days {days}, {ageing}"),
                    ppm(late.iter().map(|r| outlet(law, r)).collect()),
                    mean_size(&misses),
                );
                best = best.min(mean_size(&misses));
            }
        }
    }
    let usual = early.iter().map(|r| r.sulfur_out.ln()).sum::<f64>() / 4.0;
    let guess: Vec<f64> = late.iter().map(|r| usual - r.sulfur_out.ln()).collect();
    println!(
        "  \"as on days 1 to 4\" {:.1} ppm, mean |ln| {:.2}",
        usual.exp(),
        mean_size(&guess)
    );
    // Neither law beats the guess, so these days cannot raise the unit's level.
    assert!(best > mean_size(&guess));

    // Why: a product held at one sulfur makes the rate look proportional to the flow, whatever the catalyst does.
    let activation = plant("hydrotreater/petromidia", "activation");
    println!("day, flow m3/h, rate implied at 351 C, ln(inlet/outlet)");
    let mut exposures = Vec::new();
    for run in early.iter().chain(&late) {
        let at_reference = implied_rate(1.0, run)
            * (1e3 * activation / R_GAS_J_MOL_K * (1.0 / run.kelvin - 1.0 / REFERENCE_K)).exp();
        let exposure = (run.sulfur_in / run.sulfur_out).ln();
        println!(
            "  {:2} {:6.1} {at_reference:5.2} {exposure:.2}",
            run.day,
            100.0 * run.lhsv
        );
        exposures.push(exposure);
    }
    let (low, high) = exposures
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(l, h), e| (l.min(*e), h.max(*e)));
    // The flow changes fivefold and the exposure by an eighth.
    assert!(high / low < 1.13, "{low} {high}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// The bed of a refinery's diesel unit
// ---------------------------------------------------------------------------------------------------------------------------

fn bandar(quantity: &str) -> f64 {
    plant("hydrotreater/bandar-abbas", quantity)
}

/// The run of figure 1. The other pairs start at slightly other sulfurs. The paper's axis of concentrations is ten times
/// smaller than its feed table allows, so only ratios are taken from it.
fn base_run() -> Run {
    let sulfur_in = bandar("sulfur_in") * 1e4;
    Run {
        kelvin: bandar("inlet_temperature") + 273.15,
        lhsv: bandar("lhsv"),
        pascal: bandar("pressure") * 1e6,
        sulfur_in,
        sulfur_out: sulfur_in * bandar("sulfur_end") / bandar("sulfur_start"),
        day: 0.0,
    }
}

/// Kelvins that the bed would gain if it removed all sulfur, from the two measured temperatures.
fn warming(run: &Run) -> f64 {
    let base = base_run();
    let measured = bandar("temperature_end") - bandar("inlet_temperature");
    measured / (1.0 - base.sulfur_out / base.sulfur_in) * run.sulfur_in / base.sulfur_in
}

fn bed(law: Law, run: &Run, warming_k: f64) -> Vec<BedStation> {
    AdiabaticBed {
        kinetics: kinetics(law),
        warming_k,
    }
    .run(run.sulfur_in, conditions(law, run), 200)
    .unwrap()
}

fn leaves(law: Law, run: &Run) -> f64 {
    bed(law, run, warming(run))[200].sulfur_ppmw
}

/// The law with the rate at which this run leaves what the plant left.
fn set_on(mut law: Law, run: &Run) -> Law {
    let [mut slow, mut fast] = [-30.0, 10.0];
    for _ in 0..60 {
        law[2] = (slow + fast) / 2.0;
        if leaves(law, run) > run.sulfur_out {
            slow = law[2];
        } else {
            fast = law[2];
        }
    }
    law
}

fn pilot_law() -> Law {
    let c = HdsKinetics::pilot_gas_oil().coefficients();
    [
        c.order,
        c.activation_temperature_k * R_GAS_J_MOL_K / 1e3,
        c.rate_at_reference.ln(),
        0.0,
    ]
}

/// The bed steps down the catalyst. The catalyst that an element of oil needs can also be summed over its sulfur, which uses
/// none of the bed's arithmetic.
#[test]
fn the_bed_agrees_with_a_sum_over_the_sulfur() {
    let run = base_run();
    for law in [pilot_law(), [1.0, 47.75, 1.0, 0.0], [2.0, 92.66, -9.0, 0.0]] {
        let isothermal = bed(law, &run, 0.0);
        assert!((isothermal[200].sulfur_ppmw / outlet(law, &run) - 1.0).abs() < 1e-11);

        let warm = warming(&run);
        let stations = bed(law, &run, warm);
        for s in stations.iter().skip(50).step_by(50) {
            // Simpson's rule in ln(sulfur), from this station up to the top.
            let [top, here] = [run.sulfur_in.ln(), s.sulfur_ppmw.ln()];
            let needed = |ln_sulfur: f64| {
                let sulfur = ln_sulfur.exp();
                let kelvin = run.kelvin + warm * (1.0 - sulfur / run.sulfur_in);
                let rate =
                    law[2] + 1e3 * law[1] / R_GAS_J_MOL_K * (1.0 / REFERENCE_K - 1.0 / kelvin);
                sulfur.powf(1.0 - law[0]) / rate.exp()
            };
            let parts = 2000;
            let step = (top - here) / f64::from(parts);
            let sum: f64 = (0..=parts)
                .map(|i| {
                    let weight = match i {
                        i if i == 0 || i == parts => 1.0,
                        i if i % 2 == 1 => 4.0,
                        _ => 2.0,
                    };
                    weight * needed(here + step * f64::from(i))
                })
                .sum();
            let depth = sum * step / 3.0 * run.lhsv;
            println!("{law:?} depth {:.4}, summed {depth:.6}", s.depth);
            assert!((depth - s.depth).abs() < 2e-5);
        }
    }
}

#[test]
fn a_bed_refuses_what_its_law_does_not_cover() {
    let run = base_run();
    let at = conditions(pilot_law(), &run);
    let bed = |warming_k| AdiabaticBed {
        kinetics: HdsKinetics::pilot_gas_oil(),
        warming_k,
    };
    // The refinery's oil holds more sulfur than the pilot's and passes a little faster.
    assert_eq!(
        bed(0.0).run(run.sulfur_in, at, 10),
        Err(HdsKineticError::OutsideDomain)
    );
    let slower = HydrotreaterConditions {
        lhsv_per_hour: 2.0,
        ..at
    };
    assert!(bed(20.0).run(11_000.0, slower, 10).is_ok());
    // The bottom of the bed becomes hotter than any pilot run.
    assert_eq!(
        bed(25.0).run(11_000.0, slower, 10),
        Err(HdsKineticError::OutsideDomain)
    );
    for (warming_k, steps) in [(-1.0, 10), (f64::NAN, 10), (20.0, 0)] {
        assert_eq!(
            bed(warming_k).run(11_000.0, slower, steps),
            Err(HdsKineticError::InvalidCard)
        );
    }
}

/// With nothing set on the plant, the pilot's law removes far more sulfur than the refinery did.
#[test]
fn the_pilots_catalyst_is_six_times_as_active_as_the_refinerys() {
    let run = base_run();
    let law = pilot_law();
    let warm = bed(law, &run, warming(&run))[200].sulfur_ppmw;
    let cold = bed(law, &run, 0.0)[200].sulfur_ppmw;
    let activity = (set_on(law, &run)[2] - law[2]).exp();
    println!(
        "sulfur left, ppm: plant {:.0}, pilot's law {warm:.0}, the same without the bed's own heat {cold:.0}",
        run.sulfur_out
    );
    println!("the refinery's catalyst has {activity:.3} of the pilot's activity");
    assert!((1800.0..1950.0).contains(&run.sulfur_out));
    assert!((35.0..60.0).contains(&warm));
    assert!((3.0..5.0).contains(&(cold / warm)));
    assert!((0.15..0.19).contains(&activity));
}

/// One setting of a pair, and the least sulfur that a triangle's place allows.
struct Setting {
    run: Run,
    least: f64,
}

/// `names` are the start, the end marked with a square and the end marked with a triangle.
fn pair(names: [&str; 3], change: impl Fn(&mut Run, usize)) -> [Setting; 2] {
    std::array::from_fn(|i| {
        let mut run = base_run();
        let ppm = run.sulfur_in / bandar("sulfur_start");
        run.sulfur_in = ppm * bandar(names[0]);
        run.sulfur_out = ppm * bandar(names[1 + i]);
        change(&mut run, i);
        let least = run.sulfur_out - [0.0, 0.05][i] * ppm;
        Setting { run, least }
    })
}

/// The sulfur left in the second setting over that in the first, as the plant's marks bound it.
fn change([before, after]: &[Setting; 2]) -> [f64; 2] {
    [after.least, after.run.sulfur_out].map(|out| out / before.run.sulfur_out)
}

/// The same, foretold by a law whose rate is set on the first setting.
fn foretold(law: Law, [before, after]: &[Setting; 2]) -> f64 {
    leaves(set_on(law, &before.run), &after.run) / before.run.sulfur_out
}

#[test]
fn the_pilots_law_foretells_what_the_refinery_gained_from_heat_and_time() {
    let pairs = [
        pair(
            [
                "sulfur_start_temperature_pair",
                "sulfur_end_340_degC",
                "sulfur_end_334_degC",
            ],
            |run, i| run.kelvin = [340.0, 334.0][i] + 273.15,
        ),
        pair(
            [
                "sulfur_start_flow_pair",
                "sulfur_end_lhsv_2.34",
                "sulfur_end_lhsv_2.1",
            ],
            |run, i| run.lhsv = [2.34, 2.1][i],
        ),
    ];
    let plant = pairs.each_ref().map(change);
    println!(
        "sulfur left after the change over that before it: 340 to 334 °C, and LHSV 2.34 to 2.10"
    );
    println!(
        "  {:28}{:.2} to {:.2}   {:.2} to {:.2}",
        "plant", plant[0][0], plant[0][1], plant[1][0], plant[1][1]
    );
    let [order, activation, ..] = pilot_law();
    let within = [
        ("the pilot's law", [order, activation, 0.0, 0.0]),
        ("order 1", [1.0, activation, 0.0, 0.0]),
        ("order 2", [2.0, activation, 0.0, 0.0]),
        ("Petromidia's 47.75 kJ/mol", [order, 47.75, 0.0, 0.0]),
    ]
    .map(|(name, law)| {
        let found = pairs.each_ref().map(|p| foretold(law, p));
        println!("  {name:28}{:.3}          {:.3}", found[0], found[1]);
        [0, 1].map(|i| plant[i][0] <= found[i] && found[i] <= plant[i][1])
    });
    assert_eq!(
        within,
        [[true, true], [false, true], [false, false], [false, false]]
    );
}

/// The law has no term for the gas rate, and none for the pressure because the pilot runs showed no effect. The refinery
/// gained from both.
#[test]
fn the_law_is_blind_to_gas_and_pressure() {
    let gas = pair(
        [
            "sulfur_start_gas_pair",
            "sulfur_end_gas_184",
            "sulfur_end_gas_156",
        ],
        |_, _| {},
    );
    let pressure = pair(
        [
            "sulfur_start_pressure_pair",
            "sulfur_end_5.17_MPa",
            "sulfur_end_6.1_MPa",
        ],
        |run, i| run.pascal = [5.17e6, 6.1e6][i],
    );
    for (name, pair, least, most) in [
        ("gas from 184 to 156 Nm3/m3", gas, 1.25, 1.45),
        ("pressure from 5.17 to 6.1 MPa", pressure, 0.86, 0.95),
    ] {
        let [low, high] = change(&pair);
        let by_law = foretold(pilot_law(), &pair);
        println!("{name}: sulfur left changes by {low:.2} to {high:.2}, by the law {by_law:.3}");
        assert!((by_law - 1.0).abs() < 1e-9);
        assert!(least < low && high < most);
    }
}

/// The heat that warms the bed, per mole of sulfur removed, from the measured temperatures and the heat contents of oil
/// (Watson and Nelson) and hydrogen (FrankenSim). Beside it the heats of taking the sulfur out of three ring compounds, which
/// use no plant figure.
#[test]
fn the_bed_makes_more_heat_than_its_heavy_sulfur() {
    let run = base_run();
    let removed = (run.sulfur_in - run.sulfur_out) * 1e-6 / 0.032_06;
    let middle = (bandar("inlet_temperature") + bandar("temperature_end")) / 2.0;
    let gravity = bandar("density");
    let oil = |quantity: &str| plant("oil/watson-nelson", quantity);
    let k_factor = ((bandar("boiling_point_50_percent") + 273.15) * 1.8).cbrt() / gravity;
    let slope = oil("slope") - oil("slope_gravity") * gravity;
    let oil_heat = 4186.8
        * (oil("k_constant") + oil("k_slope") * k_factor)
        * (oil("constant") - oil("gravity") * gravity + slope * (middle * 1.8 + 32.0) / 1e3);

    let hydrogen = GASES.iter().position(|g| *g == "H2").unwrap();
    let gas = ReformingGas::new(&GasData::gri30().unwrap()).unwrap();
    let molar = gas.caloric(middle + 273.15).unwrap().heat_capacity_j_k[hydrogen];
    let normal_volume = R_GAS_J_MOL_K * 273.15 / 101_325.0;
    let gas_heat = bandar("gas_to_oil") / (gravity * 1e3) / normal_volume * molar;

    let rise = bandar("temperature_end") - bandar("inlet_temperature");
    let heat = rise * (oil_heat + gas_heat) / removed / 1e3;
    println!("a kilogram of oil holds {oil_heat:.0} J/K, its gas {gas_heat:.0}");
    println!("the bed makes {heat:.0} kJ per mole of sulfur removed and warms by {rise:.1} K");

    let formation =
        |what: &str| plant("sulfur/burcat", &format!("{what}_formation")) * R_GAS_J_MOL_K / 1e3;
    let [thiophene, benzothiophene, dibenzothiophene] = [
        ("thiophene", "butane"),
        ("benzothiophene", "ethylbenzene"),
        ("dibenzothiophene", "biphenyl"),
    ]
    .map(|(ring, left)| {
        let made = formation(ring) - formation(left) - formation("hydrogen_sulfide");
        println!(
            "  {ring:18}{made:4.0} kJ, which would warm it by {:.0} K",
            rise * made / heat
        );
        made
    });
    assert!((200.0..214.0).contains(&heat));
    assert!((260.0..265.0).contains(&thiophene));
    assert!((155.0..158.0).contains(&benzothiophene));
    assert!((49.0..51.0).contains(&dibenzothiophene));
}
