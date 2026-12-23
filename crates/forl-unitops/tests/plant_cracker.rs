//! The catalytic cracker against four operating points of a working one (Ali and Rohani 1997, printed by Heydari et al. 2010).
//!
//! The rate constants are Han and Chung's, which nobody here has fitted. Two factors belong to the unit: its catalyst's
//! activity and its extra coke. They are fitted on some of the points and judged on the others, for every way to choose one
//! point or two. No choice is hidden and none is picked.
mod plant;

#[path = "support/fcc.rs"]
mod fcc_support;

use forl_thermo_bridge::gas::GasData;
use forl_unitops::fcc::*;

const REACTIONS: [&str; 5] = [
    "gas_oil_to_gasoline",
    "gas_oil_to_gas",
    "gas_oil_to_coke",
    "gasoline_to_gas",
    "gasoline_to_coke",
];
const POINTS: [usize; 4] = [1, 2, 3, 4];

fn at(point: usize, quantity: &str) -> f64 {
    plant::plant(&format!("cracker/ali-rohani-{point}"), quantity)
}

/// The rate constants that the source prints, with no factor for the unit.
fn printed() -> FourLumpKinetics {
    let of =
        |what: &str| REACTIONS.map(|r| plant::plant("cracker/han-chung", &format!("{r}_{what}")));
    FourLumpKinetics {
        frequency_per_s: of("frequency"),
        activation_j_mol: of("activation"),
        heat_kj_kg: of("heat"),
        activity: 1.0,
        coke: 1.0,
    }
}

fn pipe(point: usize) -> RiserContact {
    RiserContact::Pipe {
        diameter_m: plant::plant("cracker/ali-rohani", "riser_diameter"),
        height_m: plant::plant("cracker/ali-rohani", "riser_height"),
        pressure_pa: at(point, "inlet_pressure") * 1_000.0,
    }
}

struct Point {
    feed: RiserFeed,
    cat_to_oil: f64,
    catalyst_k: f64,
    /// Gasoline and coke in wt% of the feed, outlet temperature in K.
    measured: [f64; 3],
}

fn points() -> [Point; 4] {
    POINTS.map(|p| Point {
        feed: RiserFeed {
            oil_kg_s: at(p, "feed_flow"),
            oil_k: at(p, "feed_temperature"),
            steam_kg_s: at(p, "feed_flow") * at(p, "steam") / 100.0,
            steam_k: at(p, "steam_temperature"),
            contact: pipe(p),
        },
        cat_to_oil: at(p, "catalyst_to_oil"),
        catalyst_k: at(p, "catalyst_temperature"),
        measured: ["gasoline", "coke", "outlet_temperature"].map(|q| at(p, q)),
    })
}

/// Model minus plant.
fn miss(kinetics: FourLumpKinetics, p: &Point) -> [f64; 3] {
    let card = FccL1Card {
        kinetics,
        ..FccL1Card::default()
    };
    let out = card.riser(&p.feed, p.cat_to_oil, p.catalyst_k).unwrap();
    let model = [
        100.0 * out.yields.gasoline,
        100.0 * out.yields.coke,
        out.temperature_k,
    ];
    std::array::from_fn(|i| model[i] - p.measured[i])
}

/// The two factors with the least squared relative error in gasoline and coke. The outlet temperature takes no part.
fn fit(base: FourLumpKinetics, train: &[&Point]) -> FourLumpKinetics {
    let cost = |activity: f64, coke: f64| -> f64 {
        let k = FourLumpKinetics {
            activity,
            coke,
            ..base
        };
        train
            .iter()
            .flat_map(|p| {
                let m = miss(k, p);
                [m[0] / p.measured[0], m[1] / p.measured[1]]
            })
            .map(|e| e * e)
            .sum()
    };
    let better = |best: [f64; 3], activity: f64, coke: f64| {
        let c = cost(activity, coke);
        if c < best[0] {
            [c, activity, coke]
        } else {
            best
        }
    };
    let mut best = [f64::INFINITY, 0.0, 0.0];
    for activity in [0.05, 0.1, 0.2] {
        for coke in [1.0, 2.0, 3.0] {
            best = better(best, activity, coke);
        }
    }
    let mut step = 1.25;
    while step > 1.000_5 {
        let mut next = best;
        for a in [1.0 / step, 1.0, step] {
            for c in [1.0 / step, 1.0, step] {
                next = better(next, best[1] * a, best[2] * c);
            }
        }
        if next[0] < best[0] {
            best = next;
        } else {
            step = step.sqrt();
        }
    }
    FourLumpKinetics {
        activity: best[1],
        coke: best[2],
        ..base
    }
}

fn mean_size(misses: &[[f64; 3]]) -> [f64; 3] {
    std::array::from_fn(|i| misses.iter().map(|m| m[i].abs()).sum::<f64>() / misses.len() as f64)
}

fn show(misses: impl IntoIterator<Item = (usize, [f64; 3])>) -> String {
    misses
        .into_iter()
        .map(|(p, m)| format!("  {p}: {:+5.1} {:+5.2} {:+4.0}", m[0], m[1], m[2]))
        .collect()
}

#[test]
fn the_card_carries_the_printed_constants() {
    let card = FccL1Card::default();
    assert_eq!(
        card.kinetics,
        FourLumpKinetics {
            activity: card.kinetics.activity,
            coke: card.kinetics.coke,
            ..printed()
        }
    );
    for (value, quantity) in [
        (card.cp_cat_kj_kg_k, "catalyst_heat_capacity"),
        (card.cp_coke_kj_kg_k, "coke_heat_capacity"),
        (card.cp_steam_kj_kg_k, "steam_heat_capacity"),
        (card.cp_oil_liquid_kj_kg_k, "oil_liquid_heat_capacity"),
        (card.cp_oil_vapor_kj_kg_k, "oil_vapor_heat_capacity"),
        (card.oil_vaporization_k, "vaporization_temperature"),
        (card.oil_vaporization_kj_kg, "vaporization_heat"),
    ] {
        assert_eq!(value, plant::plant("cracker/ali-rohani", quantity));
    }
}

/// `scripts/plant/riser_reference.py` solves the same riser with SciPy, in metres and kg/s and with another method. What
/// differs is the error of the card's 20 steps (plan §17.3): it falls 22-fold when they are halved, down to 4e-10 at 400.
#[test]
fn an_independent_solver_gives_the_same_riser() {
    let points = points();
    // The card's factors, then a catalyst more than twice as active, which reacts faster than 20 steps follow as closely.
    let mut worst = [[0.0_f64; 2]; 2];
    let mut rows = 0;
    for line in include_str!("../../../tests/fixtures/plant/riser_reference.tsv")
        .lines()
        .skip(1)
    {
        let v: Vec<f64> = line.split('\t').map(|c| c.parse().unwrap()).collect();
        let card = FccL1Card {
            kinetics: FourLumpKinetics {
                activity: v[1],
                coke: v[2],
                ..FourLumpKinetics::default()
            },
            ..FccL1Card::default()
        };
        let p = &points[v[0] as usize - 1];
        let worst = &mut worst[rows / 4];
        let out = card.riser(&p.feed, p.cat_to_oil, p.catalyst_k).unwrap();
        let y = out.yields;
        for (ours, theirs) in [y.unconverted_vgo, y.gasoline, y.gas, y.coke]
            .iter()
            .zip(&v[3..7])
        {
            worst[0] = worst[0].max((ours - theirs).abs());
        }
        worst[1] = worst[1].max((out.temperature_k - v[7]).abs());
        rows += 1;
    }
    println!("largest difference from SciPy, share of the feed and K: {worst:?}");
    assert_eq!(rows, 8);
    assert!(worst[0][0] < 1e-5 && worst[0][1] < 3e-4, "{worst:?}");
    assert!(worst[1][0] < 2e-4 && worst[1][1] < 4e-3, "{worst:?}");
}

/// The first law over the regenerator, with every gas's heat of formation taken from FrankenSim's data and none of the card's
/// three heating values: what enters with the air and the coke leaves with the flue gas, the catalyst, the cooler and the
/// loss. Solid carbon is not in the data. Its 16 J/mol between 298.15 and 300 K are left out, and so is sulfur.
#[test]
fn the_first_law_closes_over_the_regenerator() {
    let gas = GasData::gri30().unwrap();
    let h = |kelvin: f64, species: &[(&str, f64)]| gas.enthalpy_j(kelvin, species).unwrap() / 1e6;
    let weights = fcc_support::atomic_weights();
    for mode in [
        RegeneratorMode::FullBurn {
            co_to_co2_ratio: 0.005,
            excess_o2_frac: 0.02,
        },
        RegeneratorMode::PartialBurn {
            co_to_co2_ratio: 0.5,
        },
    ] {
        let card = FccL1Card {
            mode,
            ..FccL1Card::default()
        };
        let input = FccStepInput {
            steam_kg_s: 2.0,
            steam_inlet_k: 473.15,
            rot_k: 798.15,
            oil_inlet_k: 494.0,
            contact: RiserContact::Seconds(3.0),
            air_inlet_k: 423.15,
            cat_cooler_kw: 1_000.0,
            step_seconds: 1.0,
            feed_c_umol: 2_900_000_000,
            feed_h_umol: 4_800_000_000,
            feed_s_umol: 0,
            feed_n_umol: 0,
            s_to_coke_frac: 0.0,
            n_to_coke_frac: 0.0,
        };
        let out = card.solve(&input, &weights).unwrap();
        let mol = |umol: i128| umol as f64 * 1e-6;
        let (coke, flue, hot) = (out.burned_coke, out.flue_gas, out.regen_temp_k);
        let nitrogen = out.air_required_kg_s * (1.0 - card.air_oxygen_mass_frac) / 0.028_014;
        let enters = h(300.0, &[("H2", mol(coke.h / 2))])
            + out.coke_burn_kg_s * card.cp_coke_kj_kg_k * (input.rot_k - 300.0) / 1e3
            + h(
                input.air_inlet_k,
                &[("O2", mol(flue.air_o2_in)), ("N2", nitrogen)],
            );
        let leaves = h(
            hot,
            &[
                ("CO2", mol(flue.co2)),
                ("CO", mol(flue.co)),
                ("H2O", mol(flue.h2o)),
                ("O2", mol(flue.o2_excess)),
                ("N2", nitrogen),
            ],
        ) + (out.cat_circulation_kg_s * card.cp_cat_kj_kg_k * (hot - input.rot_k)
            + input.cat_cooler_kw
            + card.regen_heat_loss_kw)
            / 1e3;
        println!(
            "{mode:?}: {hot:.0} K, {enters:.3} MW enter and {leaves:.3} leave; the coke releases {:.3}",
            out.heat_generated_kw / 1e3
        );
        assert!((enters - leaves).abs() < 1e-3 * out.heat_generated_kw / 1e3);
    }
}

#[test]
fn factors_fitted_on_some_points_predict_the_others() {
    let points = points();
    let base = printed();
    println!(
        "model minus plant at the points that were not fitted: gasoline wt%, coke wt%, outlet K"
    );
    // Beside the model its rival: the other points are like the fitted ones, or like their mean.
    let (mut models, mut copies) = (Vec::new(), Vec::new());
    for first in 0..4 {
        for second in first..4 {
            let trained = |i: usize| i == first || i == second;
            let train: Vec<_> = (0..4).filter(|i| trained(*i)).map(|i| &points[i]).collect();
            let k = fit(base, &train);
            let held: Vec<_> = (0..4)
                .filter(|i| !trained(*i))
                .map(|i| (i + 1, miss(k, &points[i])))
                .collect();
            let mean = mean_size(&held.iter().map(|h| h.1).collect::<Vec<_>>());
            let like: [f64; 3] = std::array::from_fn(|q| {
                train.iter().map(|p| p.measured[q]).sum::<f64>() / train.len() as f64
            });
            let apart = held
                .iter()
                .map(|(i, _)| std::array::from_fn(|q| like[q] - points[i - 1].measured[q]));
            let copy = mean_size(&apart.collect::<Vec<_>>());
            if first == second {
                models.push(mean);
                copies.push(copy);
            }
            let on = if first == second {
                format!("{}  ", first + 1)
            } else {
                format!("{},{}", first + 1, second + 1)
            };
            println!(
                "fitted on {on}: activity {:.3}, coke {:.2}; mean {:.1} {:.2} {:.0}, of a copy {:.1} {:.2} {:.0};{}",
                k.activity,
                k.coke,
                mean[0],
                mean[1],
                mean[2],
                copy[0],
                copy[1],
                copy[2],
                show(held)
            );
            // The targets were set before this test was written (RC-33.2).
            assert!(mean[0] <= 5.0 && mean[1] <= 0.7, "{on}: {mean:?}");
        }
    }

    // The model does not beat a copy of the point it was fitted on (RC-33.11), so the riser is at level 2 of docs/twin.md.
    let nearer = models.iter().zip(&copies).filter(|(m, c)| m[0] < c[0]);
    let nearer = nearer.count();
    let [models, copies] = [models, copies].map(|m| mean_size(&m));
    println!(
        "fitted on one point, mean of the four: model {models:.2?}, copy {copies:.2?}; gasoline nearer than the copy's for {nearer} of 4"
    );
    assert_eq!(nearer, 1);
    assert!(copies[0] < models[0] && copies[2] < models[2]);
    let near = |found: f64, stated: f64| (found / stated - 1.0).abs() < 0.03;
    assert!(near(copies[0], 2.74) && near(copies[1], 0.29) && near(copies[2], 6.7));

    // The card's own factors are the fit to all four points, so this line is a description and not a prediction.
    let all = fit(base, &points.iter().collect::<Vec<_>>());
    let card = FccL1Card::default().kinetics;
    assert!((card.activity / all.activity - 1.0).abs() < 0.01, "{all:?}");
    assert!((card.coke / all.coke - 1.0).abs() < 0.01, "{all:?}");
    let of = |k| std::array::from_fn::<_, 4, _>(|i| (i + 1, miss(k, &points[i])));
    println!("the card, fitted on all four:{}", show(of(card)));
    let theirs = POINTS.map(|p| {
        std::array::from_fn(|i| {
            at(
                p,
                [
                    "authors_gasoline",
                    "authors_coke",
                    "authors_outlet_temperature",
                ][i],
            ) - points[p - 1].measured[i]
        })
    });
    let mean = mean_size(&theirs);
    println!(
        "the paper's own model misses these points by a mean of {:.1} {:.2} {:.0}",
        mean[0], mean[1], mean[2]
    );
}

/// RC-33.18, part 4. This plant prints no gas. With the gas factor of the unit in the Asia-Pacific region, activity and coke are fitted
/// again on one point at a time and judged on the other three. Gasoline is missed by less than without it, so the factor does no harm
/// here. It is not adopted all the same: it fails between other plants (`plant_cracker_gas`).
#[test]
fn another_plants_gas_factor_does_no_harm() {
    let table = include_str!("../../../tests/fixtures/plant/cracker_gas_reference.tsv");
    let second = |case: &str, quantity: &str| -> f64 {
        let row = format!("{case}\t{quantity}\t");
        let mut found = table.lines().filter_map(|line| line.strip_prefix(&row));
        found.next().unwrap().parse().unwrap()
    };
    let points = points();
    // The mean misses at the other three points, for each point that was fitted: gasoline wt%, coke wt%, outlet K.
    let [without, with] = ["printed", "B"].map(|name| {
        let mut base = printed();
        if name == "B" {
            base.frequency_per_s[1] *= second("own-B", "gas_factor");
        }
        POINTS.map(|p| {
            let k = fit(base, &[&points[p - 1]]);
            let case = format!("first-{name}-{p}");
            assert!((k.activity / second(&case, "activity") - 1.0).abs() < 0.005);
            assert!((k.coke / second(&case, "coke_factor") - 1.0).abs() < 0.005);
            let others = POINTS.iter().filter(|q| **q != p);
            mean_size(&others.map(|q| miss(k, &points[q - 1])).collect::<Vec<_>>())
        })
    });
    let misses = [
        ("gasoline_miss", 0.05),
        ("coke_miss", 0.02),
        ("outlet_miss", 0.3),
    ];
    for (p, (without, with)) in POINTS.iter().zip(without.iter().zip(&with)) {
        for (i, (quantity, near)) in misses.into_iter().enumerate() {
            let [before, after] =
                ["printed", "B"].map(|name| second(&format!("first-{name}-{p}"), quantity));
            println!(
                "number 4 fitted-on-{p} A {quantity} - {:.2} {:.2} {after:.2}",
                with[i], without[i]
            );
            assert!(
                (without[i] - before).abs() < near && (with[i] - after).abs() < near,
                "{p} {quantity}"
            );
        }
    }
    let gasoline = |means: [[f64; 3]; 4]| means.iter().map(|m| m[0]).sum::<f64>() / 4.0;
    println!(
        "gasoline, mean of all twelve: {:.2} with the factor, {:.2} without",
        gasoline(with),
        gasoline(without)
    );
    assert!(gasoline(with) <= gasoline(without));
}

/// The coupled solve at the plant's feed, steam and riser outlet. The paper prints neither how the coke burned, nor the air
/// temperature, nor any other heat leaving the regenerator, so the regenerator's temperature cannot be a check. It is given:
/// the test finds the cooling that brings the card to it. The circulation that follows is a check, since nothing was fitted
/// to it. The yields are not: the card's two factors were fitted to them.
#[test]
fn at_the_plants_regenerator_temperature_the_circulation_follows() {
    let card = FccL1Card {
        t_rg_min_k: 850.0,
        t_rg_max_k: 1_250.0,
        rot_min_k: 773.15,
        ..FccL1Card::default()
    };
    let weights = fcc_support::atomic_weights();
    let mut misses = Vec::new();
    for (p, point) in POINTS.into_iter().zip(points()) {
        let umol = |mass_fraction: f64, kg_per_kmol: f64| {
            (point.feed.oil_kg_s * mass_fraction / kg_per_kmol * 1e9) as i128
        };
        let solve = |cat_cooler_kw: f64| {
            card.solve(
                &FccStepInput {
                    steam_kg_s: point.feed.steam_kg_s,
                    steam_inlet_k: point.feed.steam_k,
                    rot_k: point.measured[2],
                    oil_inlet_k: point.feed.oil_k,
                    contact: point.feed.contact,
                    air_inlet_k: 423.15,
                    cat_cooler_kw,
                    step_seconds: 1.0,
                    // A typical gas oil. The paper gives no analysis.
                    feed_c_umol: umol(0.86, 12.011),
                    feed_h_umol: umol(0.12, 1.008),
                    feed_s_umol: umol(0.015, 32.06),
                    feed_n_umol: umol(0.005, 14.007),
                    s_to_coke_frac: 0.15,
                    n_to_coke_frac: 0.35,
                },
                &weights,
            )
            .unwrap()
        };
        let uncooled = solve(0.0);
        assert!(uncooled.regen_temp_k > point.catalyst_k);
        let (mut less, mut more) = (0.0, 800.0 * point.feed.oil_kg_s);
        for _ in 0..40 {
            let middle = 0.5 * (less + more);
            if solve(middle).regen_temp_k > point.catalyst_k {
                less = middle;
            } else {
                more = middle;
            }
        }
        let out = solve(more);
        assert!((out.regen_temp_k - point.catalyst_k).abs() < 0.01);
        let miss = [
            100.0 * out.yields.gasoline - point.measured[0],
            100.0 * out.yields.coke - point.measured[1],
            out.cat_to_oil - point.cat_to_oil,
        ];
        println!(
            "point {p}: full burn alone reaches {:.0} K against {:.0}; with {:.0} kJ/kg oil taken away, catalyst to oil is {:.2} against {:.2}, gasoline {:+.1}, coke {:+.2}",
            uncooled.regen_temp_k,
            point.catalyst_k,
            more / point.feed.oil_kg_s,
            out.cat_to_oil,
            point.cat_to_oil,
            miss[0],
            miss[1],
        );
        misses.push(miss);
    }
    let mean = mean_size(&misses);
    println!(
        "mean size of the miss: gasoline {:.1}, coke {:.2}, catalyst to oil {:.2}",
        mean[0], mean[1], mean[2]
    );
    assert!(
        mean[0] <= 5.0 && mean[1] <= 0.7 && mean[2] <= 1.0,
        "{mean:?}"
    );
}
