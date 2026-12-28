//! The amine units against laboratories and working plants.
//!
//! - `amine_solubility.tsv` holds measured pressures of hydrogen sulfide and carbon dioxide over DEA, MDEA and MEA. The law is
//!   fitted on some of them and judged on other laboratories' points.
//! - St1's Gothenburg refinery ran its DEA regenerator at five settings (Wikström 2025). The regenerator is set on one run and
//!   judged on the other four, for every choice of that run.
//! - The Signalta gas plant ran an MDEA absorber and regenerator at three settings (MacKenzie et al. 1987). The circuit is set
//!   on one test and judged on the other two.
//!
//! Two factors belong to each plant and are fitted. One is the acid that steam cannot drive off. Neither plant measured it, and
//! the fitted number also absorbs the law's own shortfall at the low loadings of a lean solvent. The other is a tray
//! efficiency (regenerator) or a reaction rate (absorber) for carbon dioxide.
mod plant;

use self::plant::plant;
use forl_thermo_bridge::water::Saturation;
use forl_unitops::amine::contactor::*;
use forl_unitops::amine::equilibrium::*;
use forl_unitops::amine::stripper::*;
use std::collections::HashMap;

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/amine_reference.tsv");

const POUND_KG: f64 = 0.453_592_37;
const US_GALLON_M3: f64 = 0.003_785_411_784;
const PSI_PA: f64 = 6_894.757;
const ATMOSPHERE_PA: f64 = 101_325.0;

fn dea(mass_fraction: f64, bound_acid: f64) -> Solvent {
    Solvent {
        amine: Amine::Diethanolamine,
        mass_fraction,
        bound_acid,
    }
}

fn mdea(mass_fraction: f64, bound_acid: f64) -> Solvent {
    Solvent {
        amine: Amine::Methyldiethanolamine,
        mass_fraction,
        bound_acid,
    }
}

fn worst(values: &[f64]) -> f64 {
    values.iter().copied().fold(0.0, f64::max)
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let (sum, n) = values
        .into_iter()
        .fold((0.0, 0.0), |(sum, n), v| (sum + v, n + 1.0));
    sum / n
}

fn close(what: &str, ours: f64, theirs: f64, relative: f64) {
    assert!(
        (ours / theirs - 1.0).abs() < relative,
        "{what}: {ours} against {theirs}"
    );
}

/// The two factors with which a unit returns two measured values. `miss` gives ln(model / measured) of both. Newton's method
/// with numerical slopes; the first factor cannot go below zero, and there only the second one is fitted.
fn fit_two(start: [f64; 2], miss: impl Fn([f64; 2]) -> [f64; 2]) -> [f64; 2] {
    let mut x = start;
    for _ in 0..12 {
        let here = miss(x);
        let nudge = [1e-4, 1e-3 * x[1]];
        let slope: [[f64; 2]; 2] = std::array::from_fn(|j| {
            let mut moved = x;
            moved[j] += nudge[j];
            let there = miss(moved);
            std::array::from_fn(|i| (there[i] - here[i]) / nudge[j])
        });
        let determinant = slope[0][0] * slope[1][1] - slope[1][0] * slope[0][1];
        let mut change = [
            (here[1] * slope[1][0] - here[0] * slope[1][1]) / determinant,
            (here[0] * slope[0][1] - here[1] * slope[0][0]) / determinant,
        ];
        if x[0] + change[0] <= 0.0 {
            change[0] = -x[0];
            change[1] = -(here[1] + slope[0][1] * change[0]) / slope[1][1];
        }
        x[0] += change[0].clamp(-0.01, 0.01);
        x[1] *= (change[1] / x[1]).clamp(-0.5, 0.5) + 1.0;
        if change[0].abs() < 1e-7 && (change[1] / x[1]).abs() < 1e-6 {
            break;
        }
    }
    x
}

// ---------------------------------------------------------------------------------------------------------------------------
// The law and the solvers against a second implementation
// ---------------------------------------------------------------------------------------------------------------------------

fn reference(case: &str) -> HashMap<&'static str, f64> {
    let found: HashMap<_, _> = REFERENCE
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == case)
        .map(|cells| (cells[1], cells[2].parse().unwrap()))
        .collect();
    assert!(!found.is_empty(), "{case}");
    found
}

/// `scripts/plant/amine_reference.py` fits the constants again and solves the same equations another way. This holds the code
/// to the fit, since a constant that differed would show in the seventh digit.
#[test]
fn a_second_implementation_gives_the_same_pressures_and_heats() {
    let mut cases = 0;
    for (amine, name, numbers) in [
        (Amine::Diethanolamine, "DEA", 1..=4),
        (Amine::Methyldiethanolamine, "MDEA", 5..=7),
    ] {
        for number in numbers {
            let r = reference(&format!("law/{name}-{number}"));
            let solvent = Solvent {
                amine,
                mass_fraction: r["amine"],
                bound_acid: r["bound_acid"],
            };
            let loading = Loading {
                h2s: r["h2s"],
                co2: r["co2"],
            };
            let at = solvent.equilibrium(r["temperature_k"], loading).unwrap();
            close("H2S", at.h2s_pa, r["h2s_pa"], 1e-7);
            if loading.co2 == 0.0 {
                assert_eq!(at.co2_pa, 0.0);
            } else {
                close("CO2", at.co2_pa, r["co2_pa"], 1e-7);
            }
            close("free amine", at.free_amine_mol_m3, r["free_amine"], 1e-7);
            close("heat", at.heat_j_mol, r["heat"], 1e-7);
            cases += 1;
        }
    }
    assert_eq!(cases, 7);
}

/// The reference puts all balances of all stages into one system. The code here sweeps from stage to stage.
#[test]
fn a_general_root_finder_gives_the_same_columns() {
    for amine in [Amine::Diethanolamine, Amine::Methyldiethanolamine] {
        let name = if amine == Amine::Diethanolamine {
            "DEA"
        } else {
            "MDEA"
        };
        let r = reference(&format!("stripper/{name}"));
        let rich = RichSolvent {
            solvent: Solvent {
                amine,
                mass_fraction: r["amine"],
                bound_acid: r["bound_acid"],
            },
            loading: Loading {
                h2s: r["rich_h2s"],
                co2: r["rich_co2"],
            },
            temperature_k: r["feed_k"],
        };
        let out = Stripper {
            stages: r["stages"] as usize,
            co2_efficiency: r["co2_efficiency"],
            reboiler_pa: r["reboiler_pa"],
            top_pa: r["top_pa"],
            condenser_k: r["condenser_k"],
        }
        .regenerate(&rich, r["heat"])
        .unwrap();
        close("lean H2S", out.lean.h2s, r["lean_h2s"], 1e-6);
        close("lean CO2", out.lean.co2, r["lean_co2"], 1e-6);
        close("reflux", out.reflux_kg_kg, r["reflux"], 1e-6);
        close("top", out.top_k, r["top_k"], 1e-8);
        close("reboiler", out.reboiler_k, r["reboiler_k"], 1e-8);
    }

    let r = reference("absorber/MDEA");
    let out = Contactor {
        stages: (1..=5)
            .map(|i| ContactStage {
                lean_share: r[format!("share_{i}").as_str()],
                liquid_m3: r[format!("liquid_{i}").as_str()],
            })
            .collect(),
        co2_rate_m3_mol_s: r["rate"],
    }
    .absorb(
        &SourGas {
            mol_s: r["gas_mol_s"],
            h2s: r["gas_h2s"],
            co2: r["gas_co2"],
            temperature_k: r["gas_k"],
            pressure_pa: r["pressure_pa"],
            heat_capacity_j_mol_k: r["gas_heat_capacity"],
        },
        &LeanSolvent {
            solvent: mdea(r["amine"], r["bound_acid"]),
            loading: Loading {
                h2s: r["lean_h2s"],
                co2: r["lean_co2"],
            },
            temperature_k: r["lean_k"],
            kg_s: r["solvent_kg_s"],
        },
    )
    .unwrap();
    close("treated H2S", out.h2s, r["treated_h2s"], 1e-6);
    close("treated CO2", out.co2, r["treated_co2"], 1e-6);
    close("rich H2S", out.rich.h2s, r["rich_h2s"], 1e-6);
    close("rich CO2", out.rich.co2, r["rich_co2"], 1e-6);
    close("gas out", out.gas_out_k, r["gas_out_k"], 1e-8);
    close("rich", out.rich_k, r["rich_k"], 1e-8);
}

// ---------------------------------------------------------------------------------------------------------------------------
// The law against laboratories
// ---------------------------------------------------------------------------------------------------------------------------

struct Point {
    fitted: bool,
    solvent: Solvent,
    kelvin: f64,
    loading: Loading,
    /// Measured pressures in pascal; `None` where the source prints none.
    measured: [Option<f64>; 2],
}

fn laboratory() -> Vec<Point> {
    let water_kg_mol = 0.018_015;
    plant::solubility()
        .into_iter()
        .map(|point| {
            let [
                role,
                amine,
                kelvin,
                strength,
                strength_unit,
                h2s,
                co2,
                loading_unit,
                p_h2s,
                p_co2,
                unit,
                ..,
            ] = point;
            let number = |cell: &str| (cell != "-").then(|| cell.parse::<f64>().unwrap());
            let (amine, kg_mol) = match amine {
                "DEA" => (Amine::Diethanolamine, 0.105_14),
                "MDEA" => (Amine::Methyldiethanolamine, 0.119_16),
                "MEA" => (Amine::Monoethanolamine, 0.061_08),
                other => panic!("{other}"),
            };
            let strength = number(strength).unwrap();
            let mass_fraction = match strength_unit {
                "mol/l" => 1_000.0 * strength * kg_mol / SOLUTION_KG_M3,
                "wt%" => strength / 100.0,
                "mass fraction" => strength,
                "mol/kg water" => 1.0 / (1.0 + 1.0 / (strength * kg_mol)),
                other => panic!("{other}"),
            };
            let solvent = Solvent {
                amine,
                mass_fraction,
                bound_acid: 0.0,
            };
            let share = solvent.amine_mol_kg() / (solvent.amine_mol_kg() + solvent.water_mol_kg());
            assert!((solvent.water_mol_kg() * water_kg_mol + mass_fraction - 1.0).abs() < 1e-9);
            let per_amine = |cell: &str| {
                let x = number(cell).unwrap_or(0.0);
                match loading_unit {
                    "mol/mol amine" => x,
                    "mol/kg water" => x / strength,
                    // Moles of gas per mole of liquid, gas included.
                    "mole fraction" => x / (1.0 - x) / share,
                    // Kilograms of carbon dioxide per kilogram of liquid, gas included.
                    "mass fraction" => x / (1.0 - x) / 0.044_01 / solvent.amine_mol_kg(),
                    other => panic!("{other}"),
                }
            };
            let kelvin = number(kelvin).unwrap();
            let pascal = |cell: &str| {
                number(cell).map(|p| match unit {
                    "bar" => 1e5 * p,
                    "kPa" => 1e3 * p,
                    // Bubble points: the water's share comes off.
                    "kPa total" => {
                        let water = Saturation::at_temperature(kelvin).unwrap().pressure_pa;
                        1e3 * p - water * (1.0 - share)
                    }
                    other => panic!("{other}"),
                })
            };
            Point {
                fitted: role == "fit",
                solvent,
                kelvin,
                loading: Loading {
                    h2s: per_amine(h2s),
                    co2: per_amine(co2),
                },
                measured: [pascal(p_h2s), pascal(p_co2)],
            }
        })
        .collect()
}

#[test]
fn the_law_misses_other_laboratories_by_as_much_as_stated() {
    // ln(model / measured), by amine, by role and by gas; and the points that the law refuses.
    let mut misses: HashMap<(&str, bool, &str), Vec<f64>> = HashMap::new();
    let mut refused = [0, 0];
    let mut lean = Vec::new();
    for p in laboratory() {
        let name = match p.solvent.amine {
            Amine::Diethanolamine => "DEA",
            Amine::Methyldiethanolamine => "MDEA",
            Amine::Monoethanolamine => "MEA",
        };
        let at = match p.solvent.equilibrium(p.kelvin, p.loading) {
            Ok(at) => at,
            Err(AmineModelError::OutsideDomain { .. }) => {
                refused[usize::from(p.fitted)] += 1;
                continue;
            }
            Err(other) => panic!("{other}"),
        };
        for ((gas, model), measured) in [("H2S", at.h2s_pa), ("CO2", at.co2_pa)]
            .into_iter()
            .zip(p.measured)
        {
            let Some(measured) = measured else { continue };
            let miss = (model / measured).ln();
            misses.entry((name, p.fitted, gas)).or_default().push(miss);
            if !p.fitted && gas == "H2S" && name == "DEA" && p.loading.h2s < 0.02 {
                lean.push(miss);
            }
        }
    }
    println!("ln(model / measured) of the pressures over loaded amine");
    // The last number bounds the mean size of the miss. It was read off the fit and is here to catch a change.
    for (name, fitted, gas, points, limit) in [
        ("DEA", true, "H2S", 114, 0.34),
        ("DEA", true, "CO2", 45, 0.30),
        ("DEA", false, "H2S", 41, 0.41),
        ("DEA", false, "CO2", 40, 0.56),
        ("MDEA", true, "H2S", 30, 0.14),
        ("MDEA", true, "CO2", 30, 0.32),
        ("MDEA", false, "H2S", 6, 0.15),
        ("MDEA", false, "CO2", 10, 0.55),
        // Near 393 K the law of MEA stands a fifth too low.
        ("MEA", true, "CO2", 49, 0.24),
        ("MEA", false, "CO2", 38, 0.30),
    ] {
        let found = &misses[&(name, fitted, gas)];
        let size = mean(found.iter().map(|m| m.abs()));
        let lean_on = mean(found.iter().copied());
        println!(
            "  {name:4} {gas} {}: {points:3} points, mean {lean_on:+.2}, mean size {size:.2}",
            if fitted {
                "fitted            "
            } else {
                "other laboratories"
            }
        );
        assert_eq!(found.len(), points, "{name} {fitted} {gas}");
        assert!(size < limit, "{name} {fitted} {gas}: {size}");
    }
    println!(
        "  DEA below an H2S loading of 0.02: {} points, mean {:+.2}",
        lean.len(),
        mean(lean.iter().copied())
    );
    println!(
        "  refused: {} fitted points and {} of other laboratories",
        refused[1], refused[0]
    );
    // Loadings above 0.8, mostly from the study at high pressure, and ten points at 70 wt% MDEA.
    assert_eq!(refused, [99, 4]);
}

/// For DEA the calorimeter's readings are part of the fit. For MDEA the heat was never fitted: it follows from how the sulfide
/// constant and the two acids' strengths change with temperature.
#[test]
fn the_heat_of_absorption_agrees_with_calorimeters() {
    for (solvent, kelvin, case, quantity, limit) in [
        (
            dea(0.15, 0.0),
            322.5,
            "dea-little-co2",
            "heat_of_co2_15wt_322.5_K",
            4.0,
        ),
        (
            dea(0.30, 0.0),
            322.5,
            "dea-little-co2",
            "heat_of_co2_30wt_322.5_K",
            4.0,
        ),
        (
            dea(0.15, 0.0),
            372.9,
            "dea-little-co2",
            "heat_of_co2_15wt_372.9_K",
            4.0,
        ),
        (
            dea(0.30, 0.0),
            372.9,
            "dea-little-co2",
            "heat_of_co2_30wt_372.9_K",
            4.0,
        ),
        (
            mdea(0.15, 0.0),
            322.5,
            "mdea-322.5-K",
            "heat_of_co2_15wt_520kPa",
            3.0,
        ),
        (
            mdea(0.15, 0.0),
            322.5,
            "mdea-322.5-K",
            "heat_of_co2_15wt_980kPa",
            3.0,
        ),
        (
            mdea(0.30, 0.0),
            322.5,
            "mdea-322.5-K",
            "heat_of_co2_30wt_520kPa",
            3.0,
        ),
    ] {
        // One paper counts the heat given off as negative.
        let measured = plant(&format!("amine-solution/{case}"), quantity).abs();
        let loading = Loading { h2s: 0.0, co2: 0.1 };
        let ours = solvent.equilibrium(kelvin, loading).unwrap().heat_j_mol / 0.1 / 1e3;
        println!("{case} {quantity}: {ours:.1} kJ/mol, measured {measured}");
        assert!((ours - measured).abs() < limit);
    }
}

/// The amines' heat capacities in solution are what the measured mixtures leave after four fifths of a mole of water.
#[test]
fn the_solutions_heat_capacity_is_the_measured_one() {
    for (solvent, name) in [(dea as fn(f64, f64) -> Solvent, "dea"), (mdea, "mdea")] {
        let kg_mol = [0.105_14, 0.119_16][usize::from(name == "mdea")];
        let mass = 0.8 * 0.018_015 + 0.2 * kg_mol;
        for kelvin in ["303.2", "328.2", "353.2"] {
            let measured = plant(
                "amine-solution/four-fifths-water",
                &format!("{name}_rich_heat_capacity_{kelvin}_K"),
            );
            let t: f64 = kelvin.parse().unwrap();
            // The strengths of the measured mixtures lie above the law's range, which the enthalpy does not check.
            let s = solvent(0.2 * kg_mol / mass, 0.0);
            let ours =
                mass * (s.enthalpy_j_kg(t + 0.5).unwrap() - s.enthalpy_j_kg(t - 0.5).unwrap());
            println!("{name} at {kelvin} K: {ours:.1} J/(mol K), measured {measured}");
            assert!((ours - measured).abs() < 1.0);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// St1's DEA regenerator
// ---------------------------------------------------------------------------------------------------------------------------

struct Run {
    rich: RichSolvent,
    stripper: Stripper,
    heat_j_kg: f64,
    lean: Loading,
    /// kg of reflux per kg of lean solution, then the temperatures of the top tray and the reboiler inlet in °C.
    others: [f64; 3],
}

fn st1(run: usize) -> Run {
    let case = format!("amine-regenerator/st1-run-{run}");
    let at = |quantity: &str| plant(&case, quantity);
    let steam_pa = 1e5 * at("steam_pressure") + ATMOSPHERE_PA;
    let top_pa = 1e5 * plant("amine-regenerator/st1", "reflux_drum_pressure") + ATMOSPHERE_PA + 4e3;
    Run {
        rich: RichSolvent {
            solvent: dea(at("amine") / 100.0, 0.0),
            loading: Loading {
                h2s: at("rich_h2s"),
                co2: at("rich_co2"),
            },
            temperature_k: at("feed_temperature") + 273.15,
        },
        stripper: Stripper {
            // Two trays per equilibrium stage, the rule that MacKenzie et al. give for amine regenerators.
            stages: (plant("amine-regenerator/st1", "stripping_trays") / 2.0) as usize,
            co2_efficiency: 1.0,
            // The drum's pressure is measured. The drops, 4 kPa to the drum and 30 kPa over the trays, are assumed.
            reboiler_pa: top_pa + 3e4,
            top_pa,
            condenser_k: at("condenser_temperature") + 273.15,
        },
        // The steam condenses at the pressure it is supplied at. The shell loses nothing.
        heat_j_kg: at("steam") * Saturation::at_pressure(steam_pa).unwrap().latent_j_kg(),
        lean: Loading {
            h2s: at("lean_h2s"),
            co2: at("lean_co2"),
        },
        others: [
            at("reflux"),
            at("top_temperature"),
            at("reboiler_temperature"),
        ],
    }
}

/// The share of the steam's heat that the plant's own readings leave over: what the steam gives, minus what warms the solvent,
/// drives off the gases and leaves in the condenser. All temperatures, loadings and the reflux are the measured ones, so no
/// stage model takes part. The shell, the pipes and the steam meter share the rest.
fn heat_left_over(run: &Run) -> f64 {
    let [reflux, top, reboiler] = run.others;
    let solvent = run.rich.solvent;
    let state = |kelvin: f64, loading: Loading| {
        solvent.enthalpy_j_kg(kelvin).unwrap()
            - solvent.amine_mol_kg() * solvent.equilibrium(kelvin, loading).unwrap().heat_j_mol
    };
    let to_solvent =
        state(reboiler + 273.15, run.lean) - state(run.rich.temperature_k, run.rich.loading);
    let water = |kelvin: f64| Saturation::at_temperature(kelvin).unwrap();
    let to_condenser =
        reflux * (water(top + 273.15).vapor_j_kg - water(run.stripper.condenser_k).liquid_j_kg);
    1.0 - (to_solvent + to_condenser) / run.heat_j_kg
}

fn regenerate(run: &Run, lost: f64, [bound_acid, co2_efficiency]: [f64; 2]) -> Regeneration {
    let rich = RichSolvent {
        solvent: Solvent {
            bound_acid,
            ..run.rich.solvent
        },
        ..run.rich
    };
    Stripper {
        co2_efficiency: co2_efficiency.min(1.0),
        ..run.stripper
    }
    .regenerate(&rich, (1.0 - lost) * run.heat_j_kg)
    .unwrap()
}

fn lean_miss(run: &Run, lost: f64, factors: [f64; 2]) -> [f64; 2] {
    let out = regenerate(run, lost, factors);
    [
        (out.lean.h2s / run.lean.h2s).ln(),
        (out.lean.co2 / run.lean.co2).ln(),
    ]
}

#[test]
fn a_regenerator_set_on_one_run_predicts_the_other_four() {
    let runs: Vec<_> = (1..=5).map(st1).collect();
    println!("St1's regenerator, ln(model / plant) of the lean loadings of H2S and CO2");
    let bare: Vec<_> = runs.iter().map(|r| lean_miss(r, 0.0, [0.0, 1.0])).collect();
    println!("  nothing set on the plant: {bare:.2?}");
    let lost: Vec<f64> = runs.iter().map(heat_left_over).collect();
    println!("  share of the steam's heat that the plant's readings leave over: {lost:.3?}");
    // The reboiler's readings and the solvent's heats cannot leave less than nothing or a third of the steam over.
    assert!(lost.iter().all(|share| (0.0..0.33).contains(share)));

    let (mut ours, mut same) = (
        [Vec::new(), Vec::new(), Vec::new()],
        [Vec::new(), Vec::new(), Vec::new()],
    );
    for (set, fitted) in runs.iter().enumerate() {
        let factors = fit_two([0.002, 0.4], |f| lean_miss(fitted, lost[set], f));
        println!(
            "  set on run {}: {:.0}% of the heat lost, bound acid {:.4}, CO2 efficiency {:.2}",
            set + 1,
            100.0 * lost[set],
            factors[0],
            factors[1]
        );
        for (i, run) in runs.iter().enumerate() {
            let out = regenerate(run, lost[set], factors);
            let [reflux, top, reboiler] = run.others;
            println!(
                "    {}{}: H2S {:.5} ({:.5}), CO2 {:.4} ({:.4}), reflux {:.4} ({reflux:.4}), top {:.1} C ({top}), reboiler {:.1} C ({reboiler})",
                i + 1,
                if i == set { "*" } else { " " },
                out.lean.h2s,
                run.lean.h2s,
                out.lean.co2,
                run.lean.co2,
                out.reflux_kg_kg,
                out.top_k - 273.15,
                out.reboiler_k - 273.15,
            );
            if i == set {
                continue;
            }
            let size = |model: f64, plant: f64| (model / plant).ln().abs();
            ours[0].push(size(out.lean.h2s, run.lean.h2s));
            ours[1].push(size(out.lean.co2, run.lean.co2));
            ours[2].push(size(out.reflux_kg_kg, reflux));
            // The rule without a model: the next run gives what this one gave.
            same[0].push(size(fitted.lean.h2s, run.lean.h2s));
            same[1].push(size(fitted.lean.co2, run.lean.co2));
            same[2].push(size(fitted.others[0], reflux));
            // The reboiler only confirms the assumed pressure.
            assert!((out.top_k - 273.15 - top).abs() < 6.0);
            assert!((out.reboiler_k - 273.15 - reboiler).abs() < 4.0);
        }
    }
    let far = ours.each_ref().map(|v| worst(v).exp());
    println!(
        "  the worst of the 20, as a factor: H2S {:.1}, CO2 {:.1}, reflux {:.1}",
        far[0], far[1], far[2]
    );
    assert!((far[0] - 2.7).abs() < 0.05 && far[1] < 1.55 && far[2] < 1.45);
    let [ours, same] = [ours, same].map(|v| v.map(mean));
    println!(
        "  20 predictions of runs not used, mean |ln|: H2S {:.2}, CO2 {:.2}, reflux {:.2}; \"as in the run it was set on\" gives {:.2}, {:.2}, {:.2}",
        ours[0], ours[1], ours[2], same[0], same[1], same[2]
    );
    for (ours, same) in ours.iter().zip(same) {
        assert!(*ours < 0.7 * same, "{ours} {same}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// Signalta's MDEA circuit
// ---------------------------------------------------------------------------------------------------------------------------

fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit + 459.67) / 1.8
}

struct Test {
    circuit: AmineCircuit,
    gas: SourGas,
    heat_j_kg: f64,
    /// H2S in ppm (the middle of the printed range) and CO2 in mol% of the treated gas.
    treated: [f64; 2],
    /// Treated gas and rich solvent in °F.
    temperatures: [f64; 2],
    /// H2S and CO2 that leave the regenerator, moles per mole of amine. The solvent took up as much in the absorber, so this
    /// is the rich loading less the lean one. The acid gas was metered in tests b and c; the authors derived it for a.
    picked_up: [f64; 2],
}

fn signalta(test: &str) -> Test {
    let case = format!("amine-circuit/signalta-{test}");
    let at = |quantity: &str| plant(&case, quantity);
    let m3_s = at("amine_flow") * US_GALLON_M3 / 60.0;
    // Three trays per equilibrium stage, the authors' rule for absorbers: 6, 6 and 8 trays become 2, 2 and 3 stages.
    let mut stages = Vec::new();
    let mut passing = 0.0;
    for (tray, last, trays, count) in [(1, 6, 6.0, 2), (7, 12, 6.0, 2), (13, 20, 8.0, 3)] {
        let share = at(&format!("share_to_tray_{tray}")) / 100.0;
        passing += share;
        let seconds = at(&format!("residence_trays_{tray}_{last}"));
        for i in 0..count {
            stages.push(ContactStage {
                lean_share: if i == 0 { share } else { 0.0 },
                liquid_m3: passing * m3_s * seconds * trays / f64::from(count),
            });
        }
    }
    let reboiler_pa = at("reboiler_pressure") * PSI_PA;
    // Pounds of steam per gallon of solution. Its pressure is not printed; the heat is that of steam at the reboiler's
    // pressure.
    let steam = at("steam") * POUND_KG / (US_GALLON_M3 * SOLUTION_KG_M3);
    // A million cubic feet a day at 60 °F and 14.696 psia.
    let mol_s = |mmscfd: f64| {
        mmscfd * 1e6 * 0.028_316_846_592 * ATMOSPHERE_PA / (8.314_462_618 * kelvin(60.0)) / 86_400.0
    };
    let solvent = mdea(at("amine") / 100.0, 0.0);
    let solvent_kg_s = m3_s * SOLUTION_KG_M3;
    let picked_up = ["h2s", "co2"].map(|gas| {
        mol_s(at("acid_gas_flow")) * at(&format!("acid_gas_{gas}"))
            / 100.0
            / (solvent_kg_s * solvent.amine_mol_kg())
    });
    Test {
        picked_up,
        circuit: AmineCircuit {
            contactor: Contactor {
                stages,
                co2_rate_m3_mol_s: 2e-4,
            },
            stripper: Stripper {
                // Neither the trays nor the pressure drop of the regenerator is printed.
                stages: 10,
                co2_efficiency: 1.0,
                reboiler_pa,
                top_pa: reboiler_pa - 2.5e4,
                condenser_k: kelvin(at("condenser_temperature")),
            },
            solvent,
            solvent_kg_s,
            lean_k: kelvin(at("lean_temperature")),
            stripper_feed_k: kelvin(at("stripper_feed_temperature")),
        },
        gas: SourGas {
            mol_s: mol_s(at("inlet_flow")),
            h2s: at("inlet_h2s") / 100.0,
            co2: at("inlet_co2") / 100.0,
            temperature_k: kelvin(at("gas_in_temperature")),
            pressure_pa: at("pressure") * PSI_PA,
            // Methane near 30 bar and 290 K. An assumption: the rest of the gas is not printed.
            heat_capacity_j_mol_k: 38.0,
        },
        heat_j_kg: steam * Saturation::at_pressure(reboiler_pa).unwrap().latent_j_kg(),
        treated: [
            0.5 * (at("outlet_h2s_low") + at("outlet_h2s_high")),
            at("outlet_co2"),
        ],
        temperatures: [at("gas_out_temperature"), at("rich_temperature")],
    }
}

fn treat(test: &Test, [bound_acid, rate]: [f64; 2]) -> (Absorption, Regeneration) {
    let mut circuit = test.circuit.clone();
    circuit.solvent.bound_acid = bound_acid;
    circuit.contactor.co2_rate_m3_mol_s = rate;
    circuit.run(&test.gas, test.heat_j_kg).unwrap()
}

#[test]
fn a_circuit_set_on_one_test_predicts_the_other_two() {
    let names = ["a", "b", "c"];
    let tests = names.map(signalta);
    println!("Signalta's treated gas: H2S in ppm, CO2 in mol%, model (plant)");
    let (mut ours, mut same) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
    let mut loading = [Vec::new(), Vec::new()];
    for (set, fitted) in tests.iter().enumerate() {
        let factors = fit_two([0.02, 2e-4], |f| {
            let (out, _) = treat(fitted, f);
            [
                (1e6 * out.h2s / fitted.treated[0]).ln(),
                (100.0 * out.co2 / fitted.treated[1]).ln(),
            ]
        });
        println!(
            "  set on {}: bound acid {:.4}, rate {:.2e} m3/(mol s)",
            names[set], factors[0], factors[1]
        );
        for (i, test) in tests.iter().enumerate() {
            let (out, back) = treat(test, factors);
            let model = [1e6 * out.h2s, 100.0 * out.co2];
            let fahrenheit = [out.gas_out_k, out.rich_k].map(|k| 1.8 * k - 459.67);
            println!(
                "    {}{}: H2S {:.1} ({:.2}), CO2 {:.2} ({}), gas out {:.0} F ({}), rich {:.0} F ({}); lean {:.4} H2S, {:.0e} CO2",
                names[i],
                if i == set { "*" } else { " " },
                model[0],
                test.treated[0],
                model[1],
                test.treated[1],
                fahrenheit[0],
                test.temperatures[0],
                fahrenheit[1],
                test.temperatures[1],
                back.lean.h2s,
                back.lean.co2,
            );
            let picked_up = [out.rich.h2s - back.lean.h2s, out.rich.co2 - back.lean.co2];
            println!(
                "       taken up per mole of amine: H2S {:.4} ({:.4}), CO2 {:.4} ({:.4})",
                picked_up[0], test.picked_up[0], picked_up[1], test.picked_up[1]
            );
            if i == set {
                continue;
            }
            // Test a's acid gas was not metered.
            if names[i] != "a" {
                for (v, (model, plant)) in
                    loading.iter_mut().zip(picked_up.iter().zip(test.picked_up))
                {
                    v.push((model / plant - 1.0).abs());
                }
            }
            for (v, guess) in [(&mut ours, model), (&mut same, fitted.treated)] {
                v[0].push((guess[0] / test.treated[0]).ln().abs());
                v[1].push((guess[1] - test.treated[1]).abs());
            }
            // Nothing was fitted to the temperatures.
            assert!((fahrenheit[0] - test.temperatures[0]).abs() < 6.0);
            assert!((fahrenheit[1] - test.temperatures[1]).abs() < 10.0);
        }
    }
    let far = [worst(&ours[0]).exp(), worst(&ours[1])];
    println!(
        "  the worst of them: H2S by a factor of {:.1}, CO2 by {:.2} mol%",
        far[0], far[1]
    );
    assert!((far[0] - 2.1).abs() < 0.06 && far[1] < 0.145);
    let [ours, same] = [ours, same].map(|v| v.map(mean));
    println!(
        "  tests not used: H2S mean |ln| {:.2}, CO2 mean miss {:.2} mol%; \"same as the fitted test\" gives {:.2}, {:.2}",
        ours[0], ours[1], same[0], same[1]
    );
    assert!(ours[0] < 0.6 && ours[0] < same[0]);
    assert!(ours[1] < 0.12);
    let loading = loading.map(mean);
    println!(
        "  rich less lean loading of tests b and c, mean miss: H2S {:.1}%, CO2 {:.1}%",
        100.0 * loading[0],
        100.0 * loading[1]
    );
    assert!(loading[0] < 0.1 && loading[1] < 0.15, "{loading:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Two sources that cannot score a model
// ---------------------------------------------------------------------------------------------------------------------------

/// The South Pars paper prints no absorber pressure, and its own figures disagree: the solvent takes up half a mole of carbon
/// dioxide for each mole of hydrogen sulfide, while the gas loses nearly a whole one.
/// Nothing gets lost between two stages of either column. This adds up what the stages say of themselves, not the solvers' sums.
/// No plant measured these places.
#[test]
fn every_stage_of_both_columns_closes_its_own_balance() {
    let test = signalta("a");
    let AmineCircuit {
        contactor,
        stripper,
        solvent,
        ..
    } = test.circuit;
    // The regenerator's stages give no carbon dioxide in the vapor, so it gets a solvent without any. The plant's gas and lean
    // solvent are a little colder than the law's points reach, and here the law is asked for the heat of both. Both get 300 K.
    for co2 in [test.gas.co2, 0.0] {
        let gas = SourGas {
            co2,
            temperature_k: 300.0,
            ..test.gas
        };
        let lean = LeanSolvent {
            solvent,
            loading: Loading {
                h2s: 2e-3,
                co2: 0.1 * co2,
            },
            temperature_k: 300.0,
            kg_s: test.circuit.solvent_kg_s,
        };
        let stages = contactor.absorb_by_stage(&gas, &lean).unwrap();
        let whole = contactor.absorb(&gas, &lean).unwrap();
        assert_eq!((stages[0].h2s, stages[6].loading), (whole.h2s, whole.rich));

        let amine = solvent.amine_mol_kg();
        let carrier = gas.mol_s * (1.0 - gas.h2s - gas.co2);
        let per_kelvin = gas.mol_s * gas.heat_capacity_j_mol_k;
        // Joules in a flow of solvent, with the heat that its acid gave off when it dissolved.
        let warmth = |kg_s: f64, kelvin: f64, loading: Loading| {
            let given_off = solvent.equilibrium(kelvin, loading).unwrap().heat_j_mol;
            kg_s * (solvent.enthalpy_j_kg(kelvin).unwrap() - amine * given_off)
        };
        // From the top down: what falls onto a stage, as [H2S, CO2, joules] and kilograms.
        let (mut falling, mut kg_s) = ([0.0; 3], 0.0);
        for (i, stage) in stages.iter().enumerate() {
            let fresh = lean.kg_s * contactor.stages[i].lean_share;
            falling[0] += fresh * amine * lean.loading.h2s;
            falling[1] += fresh * amine * lean.loading.co2;
            falling[2] += warmth(fresh, lean.temperature_k, lean.loading);
            kg_s += fresh;
            let ratio = |h2s: f64, co2: f64| [h2s, co2].map(|y| carrier * y / (1.0 - h2s - co2));
            let below = stages.get(i + 1);
            let [h2s, co2] = below.map_or(ratio(gas.h2s, gas.co2), |s| ratio(s.h2s, s.co2));
            let kelvin = below.map_or(gas.temperature_k, |s| s.kelvin);
            let leaving = ratio(stage.h2s, stage.co2);
            let left = [
                kg_s * amine * stage.loading.h2s,
                kg_s * amine * stage.loading.co2,
                warmth(kg_s, stage.kelvin, stage.loading),
            ];
            let rising = per_kelvin * (kelvin - stage.kelvin);
            for (what, gap, scale) in [
                ("H2S", falling[0] + h2s - left[0] - leaving[0], left[0]),
                (
                    "CO2",
                    falling[1] + co2 - left[1] - leaving[1],
                    left[1].max(1e-3),
                ),
                ("heat", falling[2] + rising - left[2], left[2].abs()),
            ] {
                assert!(
                    gap.abs() < 1e-7 * scale,
                    "{what}, stage {i}: {gap:e} of {scale}"
                );
            }
            falling = left;
        }

        if co2 > 0.0 {
            continue;
        }
        let rich = RichSolvent {
            solvent,
            loading: whole.rich,
            temperature_k: test.circuit.stripper_feed_k,
        };
        let stages = stripper.regenerate_by_stage(&rich, test.heat_j_kg).unwrap();
        let whole = stripper.regenerate(&rich, test.heat_j_kg).unwrap();
        assert_eq!(
            (stages[0].loading, stages[10].kelvin),
            (whole.lean, whole.top_k)
        );
        // All per kilogram of unloaded solvent, from the reboiler up. The stage below sends as much water up as falls onto it.
        let water = solvent.water_mol_kg();
        let kilograms = (1.0 - solvent.mass_fraction) / water;
        let held = |stage: &Stage, reflux: f64| {
            let wet = Solvent {
                mass_fraction: solvent.mass_fraction / (1.0 + reflux * kilograms),
                ..solvent
            };
            let given_off = wet
                .equilibrium(stage.kelvin, stage.loading)
                .unwrap()
                .heat_j_mol;
            solvent.enthalpy_j_kg(stage.kelvin).unwrap() - amine * given_off
        };
        let lean_out = held(&stages[0], 0.0);
        let mut below = 0.0;
        for (i, stage) in stages.iter().enumerate() {
            let rises = stage.steam * stage.h2s / (1.0 - stage.h2s);
            let above = stages.get(i + 1);
            let onto = above.map_or(rich.loading.h2s, |s| s.loading.h2s);
            let gap = amine * (onto - stage.loading.h2s) + below - rises;
            assert!(
                gap.abs() < 1e-7 * rises,
                "H2S, stage {i}: {gap:e} of {rises}"
            );
            below = rises;

            // Around this stage and all below it: the reboiler's heat and the solvent and water from above, against the lean
            // solvent and the steam.
            let steam = Saturation::at_temperature(stage.kelvin).unwrap().vapor_j_kg;
            let cold = above.map_or(stripper.condenser_k, |s| s.kelvin);
            let liquid = Saturation::at_temperature(cold).unwrap().liquid_j_kg;
            let brought = above.map_or_else(
                || {
                    let fed = solvent
                        .equilibrium(rich.temperature_k, rich.loading)
                        .unwrap();
                    solvent.enthalpy_j_kg(rich.temperature_k).unwrap() - amine * fed.heat_j_mol
                },
                |s| held(s, stage.steam),
            );
            let gap =
                test.heat_j_kg + brought - lean_out - stage.steam * kilograms * (steam - liquid);
            assert!(
                gap.abs() < 1e-7 * test.heat_j_kg,
                "heat, stage {i}: {gap:e}"
            );
        }
    }
}

#[test]
fn the_south_pars_figures_contradict_each_other() {
    let at = |quantity: &str| plant("amine-absorber/south-pars", quantity);
    let gained =
        |gas: &str| at(&format!("rich_loading_{gas}")) - at(&format!("lean_loading_{gas}"));
    let in_solvent = gained("carbon_dioxide") / gained("hydrogen_sulfide");
    let feed = [at("feed_hydrogen_sulfide"), at("feed_carbon_dioxide")].map(|y| y / 100.0);
    let treated = [
        at("treated_hydrogen_sulfide") / 1e6,
        at("treated_carbon_dioxide") / 100.0,
    ];
    // Per mole of feed. The gas that neither acid belongs to stays the same.
    let left = (1.0 - feed[0] - feed[1]) / (1.0 - treated[0] - treated[1]);
    let from_gas = (feed[1] - left * treated[1]) / (feed[0] - left * treated[0]);
    println!("moles of CO2 per mole of H2S: solvent {in_solvent:.2}, gas {from_gas:.2}");
    assert!(from_gas / in_solvent > 1.8);
}

/// A refinery regenerator's data sheet and its authors' simulation. Design and simulated numbers score nothing. The sheet
/// closes for hydrogen sulfide within the digits it prints, and a first-law estimate shows how the simulated heat is spent.
#[test]
fn a_regenerators_data_sheet_closes_within_its_digits() {
    let at = |quantity: &str| plant("amine-regenerator/refinery-dea", quantity);
    let [rich, lean, gas] = ["rich_amine", "lean_amine", "acid_gas"].map(at);
    let enters = rich * at("rich_hydrogen_sulfide");
    let leaves = lean * at("lean_hydrogen_sulfide") + gas * at("acid_gas_hydrogen_sulfide");
    // Half of the last digit of each printed share.
    let doubt = 0.0005 * (rich + lean + gas);
    println!("H2S in {enters:.0} kg/h, out {leaves:.0} kg/h, rounding {doubt:.0} kg/h");
    assert!((enters - leaves).abs() < doubt);

    let solution = rich * (at("rich_dea") + at("rich_water"));
    let solvent = dea(at("rich_dea") / (at("rich_dea") + at("rich_water")), 0.0);
    let loading = |stream: &str| {
        at(&format!("{stream}_hydrogen_sulfide"))
            / 0.034_08
            / (at(&format!("{stream}_dea")) / 0.105_14)
    };
    let top_pa = at("acid_gas_pressure") * 98_066.5 + ATMOSPHERE_PA;
    let kw = |j_kg: f64| j_kg * solution / 3.6e6;
    let out = Stripper {
        stages: 10,
        co2_efficiency: 1.0,
        reboiler_pa: top_pa + 3e4,
        top_pa,
        condenser_k: at("acid_gas_temperature") + 273.15,
    }
    .regenerate(
        &RichSolvent {
            solvent,
            loading: Loading {
                h2s: loading("rich"),
                co2: 1e-6,
            },
            temperature_k: at("rich_temperature") + 273.15,
        },
        at("reboiler_duty") / solution * 3.6e6,
    )
    .unwrap();
    let condensed = out.reflux_kg_kg
        * (Saturation::at_temperature(out.top_k).unwrap().vapor_j_kg
            - Saturation::at_temperature(at("acid_gas_temperature") + 273.15)
                .unwrap()
                .liquid_j_kg);
    println!(
        "at the simulated reboiler duty of {:.1} MW the condenser takes {:.1} MW, the authors' simulation says {:.1}; \
         lean loading {:.4}, data sheet {:.4}",
        at("reboiler_duty") / 1e3,
        kw(condensed) / 1e3,
        at("condenser_duty") / 1e3,
        out.lean.h2s,
        loading("lean"),
    );
}

// ---------------------------------------------------------------------------------------------------------------------------
// Refusals
// ---------------------------------------------------------------------------------------------------------------------------

/// The gas behind a hydrotreater, with ten times the sulfide of the gas plant's. All but some millionths of it is
/// washed out, and a solver that takes differences between large numbers loses those millionths. In a tall column the gas at the
/// top is in equilibrium with the lean solvent, which gives the answer without the column.
#[test]
fn a_gas_washed_almost_clean_keeps_its_last_millionths() {
    let Test { circuit, gas, .. } = signalta("a");
    let gas = SourGas {
        mol_s: 107.0,
        h2s: 0.045,
        co2: 0.0,
        temperature_k: 311.0,
        pressure_pa: 5.17e6,
        ..gas
    };
    let lean = LeanSolvent {
        solvent: mdea(0.362, 0.0272),
        loading: Loading {
            h2s: 1.8e-3,
            co2: 0.0,
        },
        temperature_k: 316.0,
        kg_s: circuit.solvent_kg_s,
    };
    let mut before = f64::INFINITY;
    for count in [4, 7, 14, 28] {
        let stage = |i| ContactStage {
            lean_share: if i == 0 { 1.0 } else { 0.0 },
            liquid_m3: 0.1,
        };
        let contactor = Contactor {
            stages: (0..count).map(stage).collect(),
            co2_rate_m3_mol_s: 2.26e-4,
        };
        let found = contactor.absorb(&gas, &lean).unwrap();
        let over = lean
            .solvent
            .equilibrium(found.gas_out_k, lean.loading)
            .unwrap()
            .h2s_pa
            / gas.pressure_pa;
        let miss = found.h2s / over - 1.0;
        println!(
            "{count} stages: {:.4e}, {miss:.1e} above the limit",
            found.h2s
        );
        assert!(miss > -1e-9 && miss <= before.max(1e-9));
        before = miss;
    }
    assert!(before < 1e-9, "{before}");
}

#[test]
fn states_beyond_the_measured_points_are_refused() {
    let some = Loading { h2s: 0.1, co2: 0.2 };
    let refuses = |found: Result<Equilibrium, AmineModelError>, name: &str| match found {
        Err(error @ AmineModelError::OutsideDomain { variable, .. }) => {
            assert_eq!(variable, name);
            assert_eq!(error.refusal_code(), Some(106));
        }
        other => panic!("{name}: {other:?}"),
    };
    refuses(dea(0.3, 0.0).equilibrium(290.0, some), "temperature_k");
    refuses(dea(0.3, 0.0).equilibrium(420.0, some), "temperature_k");
    refuses(dea(0.3, 0.0).equilibrium(f64::NAN, some), "temperature_k");
    refuses(
        dea(0.6, 0.0).equilibrium(330.0, some),
        "amine_mass_fraction",
    );
    refuses(
        mdea(0.7, 0.0).equilibrium(330.0, some),
        "amine_mass_fraction",
    );
    refuses(dea(0.3, -0.1).equilibrium(330.0, some), "bound_acid");
    let full = Loading { h2s: 0.5, co2: 0.5 };
    refuses(dea(0.3, 0.0).equilibrium(330.0, full), "total_loading");
    let below = Loading {
        h2s: -0.1,
        co2: 0.5,
    };
    refuses(dea(0.3, 0.0).equilibrium(330.0, below), "h2s_loading");
}

#[test]
fn units_that_cannot_work_are_refused() {
    let run = st1(1);
    let code = |stripper: Stripper, heat: f64| {
        stripper
            .regenerate(&run.rich, heat)
            .unwrap_err()
            .refusal_code()
    };
    // Too little heat: the solvent would not even boil.
    assert_eq!(code(run.stripper, 1e4), Some(106));
    assert_eq!(code(run.stripper, 0.0), Some(902));
    let no_stages = Stripper {
        stages: 0,
        ..run.stripper
    };
    assert_eq!(code(no_stages, run.heat_j_kg), Some(902));
    let upside_down = Stripper {
        reboiler_pa: 1e5,
        ..run.stripper
    };
    assert_eq!(code(upside_down, run.heat_j_kg), Some(902));

    let test = signalta("a");
    let mut half_fed = test.circuit.clone();
    half_fed.contactor.stages[0].lean_share = 0.1;
    let error = half_fed.run(&test.gas, test.heat_j_kg).unwrap_err();
    assert_eq!(error, AmineModelError::InvalidSpecification);
    // Forty times the gas would load the solvent beyond the law.
    let flood = SourGas {
        mol_s: 40.0 * test.gas.mol_s,
        ..test.gas
    };
    let error = test.circuit.run(&flood, test.heat_j_kg).unwrap_err();
    println!("forty times the gas: {error}");
    assert!(matches!(error.refusal_code(), Some(106 | 107)));
}
