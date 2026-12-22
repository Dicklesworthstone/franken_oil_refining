//! The desulfurization rate law against a pilot reactor and a working diesel unit.
//!
//! - Shokri et al. (2010) ran a gas oil through a pilot reactor at 18 designed settings, so temperature, flow and pressure vary
//!   on their own. The law is fitted on 17 runs and judged on the one left out, 18 times.
//! - Petromidia's diesel unit (2025) printed eight days, 1 to 4 and 47 to 50. The operators held the product near 10 ppm of
//!   sulfur. The law is fitted on the first four days and set beside the last four, with ageing of the catalyst and without.
//!   The first four days show no ageing, so a fit that allows it returns zero.
//!   Such days turn out not to test a rate law at all, and the last test shows why.
mod plant;

use forl_unitops::hydrotreater::*;
use plant::plant;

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

fn outlet(law: Law, run: &Run) -> f64 {
    let everywhere = HdsDomain {
        temperature_k: [580.0, 680.0],
        hydrogen_partial_pressure_pa: [1e6, 1e7],
        lhsv_per_hour: [0.01, 10.0],
        inlet_sulfur_ppmw: [1.0, 30_000.0],
    };
    HdsKinetics::new(coefficients(law), everywhere)
        .unwrap()
        .evaluate(
            run.sulfur_in,
            0.0,
            HydrotreaterConditions {
                temperature_k: run.kelvin,
                hydrogen_partial_pressure_pa: run.pascal,
                lhsv_per_hour: run.lhsv,
                activity: (-law[3] * run.day).exp(),
            },
        )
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

/// Least squares in ln(outlet), over the parts of the law marked `free`. Damped Gauss and Newton steps with numerical slopes.
fn fit(start: Law, free: &[usize], runs: &[Run]) -> Law {
    let cost = |law: Law| runs.iter().map(|r| miss(law, r).powi(2)).sum::<f64>();
    let floor = [1.0, 0.0, f64::NEG_INFINITY, 0.0];
    let nudge = [1e-5, 1e-3, 1e-5, 1e-6];
    let mut law = start;
    law[2] = runs
        .iter()
        .map(|r| {
            implied_rate(law[0], r).ln()
                - 1e3 * law[1] / R_GAS_J_MOL_K * (1.0 / REFERENCE_K - 1.0 / r.kelvin)
        })
        .sum::<f64>()
        / runs.len() as f64;
    let (mut here, mut damping) = (cost(law), 1e-3);
    for _ in 0..200 {
        let n = free.len();
        let mut system = vec![vec![0.0; n + 1]; n];
        for run in runs {
            let base = miss(law, run);
            let slope: Vec<f64> = free
                .iter()
                .map(|p| {
                    let mut moved = law;
                    moved[*p] += nudge[*p];
                    (miss(moved, run) - base) / nudge[*p]
                })
                .collect();
            for i in 0..n {
                for j in 0..n {
                    system[i][j] += slope[i] * slope[j];
                }
                system[i][n] -= slope[i] * base;
            }
        }
        for (i, row) in system.iter_mut().enumerate() {
            row[i] *= 1.0 + damping;
        }
        // Gauss elimination. The damped matrix is positive definite, so no pivoting is needed.
        for i in 0..n {
            for k in i + 1..n {
                let share = system[k][i] / system[i][i];
                for j in i..=n {
                    system[k][j] -= share * system[i][j];
                }
            }
        }
        let mut step = vec![0.0; n];
        for i in (0..n).rev() {
            let known: f64 = (i + 1..n).map(|j| system[i][j] * step[j]).sum();
            step[i] = (system[i][n] - known) / system[i][i];
        }
        let mut next = law;
        for (p, s) in free.iter().zip(&step) {
            next[*p] = (next[*p] + s).max(floor[*p]);
        }
        let there = cost(next);
        if there < here {
            let done = here - there < 1e-14;
            (law, here, damping) = (next, there, damping * 0.3);
            if done {
                break;
            }
        } else {
            damping *= 4.0;
            if damping > 1e12 {
                break;
            }
        }
    }
    law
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
