//! The sour water stripper against a laboratory report, a second solver and working plants.
//!
//! - `sour_water_equilibrium.tsv` holds five tables of G. M. Wilson's report for the EPA (1980): what its own program returned and
//!   what laboratories had measured. The constants come from the same report, and most of the measured points had a part in them.
//! - `sour_water_reference.tsv` holds four columns solved by `scripts/plant/sour_water_reference.py`.
//! - `sour_water_strippers.tsv` is the American Petroleum Institute's survey of 1972. One number is fitted, the share of the way to
//!   equilibrium that a tray gets, and always on other towers than the one it is judged on.
mod plant;
mod survey;

use forl_thermo_bridge::water::Saturation;
use forl_unitops::sws::column::*;
use forl_unitops::sws::equilibrium::*;
use survey::{Judged, Survey, al_dhafiri};

const NAMES: [&str; 3] = ["nh3", "co2", "h2s"];
const MM_HG_PA: f64 = 133.322_387_415;
const WATER_KG_MOL: f64 = 0.018_015;

/// Typical factor between pairs of numbers: the exponential of the root mean square of ln(a / b).
fn factor(pairs: &[(f64, f64)]) -> f64 {
    let squares: f64 = pairs.iter().map(|(a, b)| (a / b).ln().powi(2)).sum();
    (squares / pairs.len() as f64).sqrt().exp()
}

#[test]
fn the_law_returns_the_reports_own_results() {
    let (mut checked, mut far, mut refused) = (0, Vec::new(), 0);
    let mut measured = [const { Vec::new() }; 3];
    for row in plant::sour_water() {
        let held = NAMES.map(|n| row.number(n).unwrap());
        let celsius = row.number("celsius").unwrap();
        let at = |gases: Gases| {
            let water = SourWater { gases, base: 0.0 };
            water.evaluate(celsius + 273.15).map(|at| at.pressures_pa)
        };
        let ours = match at(held) {
            Ok(ours) => ours,
            Err(error) => {
                assert_eq!(error.refusal_code(), Some(106), "{row:?}: {error}");
                refused += 1;
                continue;
            }
        };
        for (i, name) in NAMES.iter().enumerate() {
            let print = row.text(&format!("{name}_printed"));
            let Ok(printed) = print.parse::<f64>() else {
                continue;
            };
            // The print rounds its result, and the amounts that went in to three decimals.
            let decimals = print.split_once('.').map_or(0, |(_, d)| d.len());
            let mut slack = 0.5 * 10f64.powi(-(decimals as i32)) * MM_HG_PA;
            for gas in 0..3 {
                if held[gas] > 0.0 {
                    let mut near = held;
                    near[gas] += 0.0005;
                    slack += (at(near).unwrap()[i] - ours[i]).abs();
                }
            }
            let mine = ours[i] / MM_HG_PA;
            if (mine / printed - 1.0).abs() > 0.01 && (mine - printed).abs() * MM_HG_PA > slack {
                // The largest: 2.8 %, and 0.05 mm Hg on a pressure that is printed as 0.9.
                assert!((mine / printed - 1.0).abs() < 0.03 || (mine - printed).abs() < 0.06);
                assert_eq!(*name, "co2");
                far.push(format!(
                    "{celsius} C {held:?} {name}: {mine:.2}, printed {print}"
                ));
            }
            checked += 1;
            if let Some(m) = row.number(&format!("{name}_measured")) {
                measured[i].push((mine, m));
            }
        }
    }
    println!("{checked} pressures, {refused} rows outside, beyond 1% and rounding: {far:#?}");
    assert_eq!((checked, refused, far.len()), (255, 10, 8));
    // Against the laboratories, whose own results scatter. Ammonia, carbon dioxide, hydrogen sulfide.
    let typical = [1.60, 2.33, 1.34];
    for ((name, pairs), typical) in NAMES.iter().zip(&measured).zip(typical) {
        assert!((factor(pairs) - typical).abs() < 0.01, "{name}");
        let large: Vec<_> = pairs.iter().copied().filter(|(_, m)| *m >= 10.0).collect();
        println!(
            "{name}: {} measured, typical factor {:.3}; {} of at least 10 mm Hg, {:.3}",
            pairs.len(),
            factor(pairs),
            large.len(),
            factor(&large)
        );
    }
}

#[test]
fn the_heats_follow_from_the_pressures() {
    let gases = [0.3, 0.03, 0.12];
    for t in [330.0, 370.0, 405.0] {
        // Heat of a kilogram of this water with a little more gas in it.
        let whole = |more: Gases| {
            let kg = 1.0 + (0..3).map(|g| more[g] * KG_MOL[g]).sum::<f64>();
            let held = std::array::from_fn(|g| (gases[g] + more[g]) / kg);
            let water = SourWater {
                gases: held,
                base: 0.0,
            };
            kg * water.evaluate(t).unwrap().heat_j_kg
        };
        for gas in 0..3 {
            let mut more = [0.0; 3];
            more[gas] = 1e-4;
            let heat = (whole(more) - whole([0.0; 3])) / 1e-4;
            let ln_pressure = |t: f64| {
                let water = SourWater { gases, base: 0.0 };
                water.evaluate(t).unwrap().pressures_pa[gas].ln()
            };
            let (above, below) = (t + 0.05, t - 0.05);
            let slope = (ln_pressure(above) - ln_pressure(below)) / (1.0 / above - 1.0 / below);
            let by_pressure = -8.314_462_618 * slope;
            println!(
                "{t} K {}: heat {heat:.0} J/mol, by the pressure {by_pressure:.0}",
                NAMES[gas]
            );
            // The mixture's own activity takes a small part in the pressure and none in the heat.
            assert!((heat / by_pressure - 1.0).abs() < 0.012);
        }
    }
}

fn references() -> [(&'static str, Stripper, Feed, Heat); 4] {
    let feed = |gases, base, kelvin| Feed {
        water: SourWater { gases, base },
        kelvin,
    };
    let blown = |kg| Heat::Steam {
        kg,
        enthalpy_j_kg: 2.75e6,
    };
    let tower = |trays, trays_above_feed, efficiency, pascal: [f64; 2], condenser_k| Stripper {
        trays,
        trays_above_feed,
        efficiency,
        bottom_pa: pascal[0],
        top_pa: pascal[1],
        condenser_k,
    };
    [
        (
            "live_steam",
            tower(8, 0, 0.3, [112e3, 106e3], None),
            feed([0.26, 0.0, 0.07], 0.0, 336.0),
            blown(0.30),
        ),
        (
            "equilibrium",
            tower(5, 0, 1.0, [150e3, 140e3], None),
            feed([0.15, 0.01, 0.12], 0.0, 360.0),
            blown(0.15),
        ),
        (
            "refluxed",
            tower(12, 2, 0.4, [180e3, 160e3], Some(363.15)),
            feed([0.20, 0.02, 0.14], 0.0, 370.0),
            Heat::Reboiler(4.5e5),
        ),
        (
            "caustic",
            tower(10, 0, 0.4, [170e3, 160e3], Some(358.15)),
            feed([0.20, 0.0, 0.10], 0.03, 365.0),
            blown(0.20),
        ),
    ]
}

#[test]
fn a_second_solver_finds_the_same_columns() {
    let rows = plant::sour_water_columns();
    let mut compared = 0;
    for (name, stripper, feed, heat) in references() {
        let done = stripper.strip(&feed, &heat).unwrap();
        for row in rows.iter().filter(|row| row.text("case") == name) {
            let stage = match row.text("stage") {
                "reflux" => done.reflux.as_ref().unwrap(),
                i => &done.stages[i.parse::<usize>().unwrap()],
            };
            let [nh3, co2, h2s] = stage.liquid.gases;
            for (column, ours) in [
                ("kelvin", stage.kelvin),
                ("steam", stage.vapor.water),
                ("nh3", nh3),
                ("co2", co2),
                ("h2s", h2s),
                ("ph", stage.ph),
            ] {
                let theirs = row.number(column).unwrap();
                assert!(
                    (ours - theirs).abs() <= 1e-6 * theirs.abs(),
                    "{name} {row:?} {column}: {ours}, by the other solver {theirs}"
                );
            }
            compared += 1;
        }
    }
    assert_eq!(compared, rows.len());
}

/// Water, every gas and heat around every stage, from the flows that the solver returns.
#[test]
fn every_stage_balances() {
    for (name, stripper, feed, heat) in references() {
        let done = stripper.strip(&feed, &heat).unwrap();
        let steam = |k: f64| Saturation::at_temperature(k).unwrap();
        let liquid_j =
            |s: &Stage| s.liquid.water * steam(s.kelvin).liquid_j_kg * WATER_KG_MOL - s.held_j;
        let vapor_j = |s: &Stage| s.vapor.water * steam(s.kelvin).vapor_j_kg * WATER_KG_MOL;
        let on = done.stages.len() - 1 - stripper.trays_above_feed;
        let mut worst = 0.0_f64;
        for (i, here) in done.stages.iter().enumerate() {
            let mut comes = Vec::new();
            if i > 0 {
                let below = &done.stages[i - 1];
                comes.push((below.vapor, vapor_j(below)));
            }
            if let Some(above) = done.stages.get(i + 1).or(done.reflux.as_ref()) {
                comes.push((above.liquid, liquid_j(above)));
            }
            if i == on {
                let fed = Flow {
                    water: feed.water.water_kg() / WATER_KG_MOL,
                    gases: feed.water.gases,
                };
                let gives = feed.water.evaluate(feed.kelvin).unwrap().heat_j_kg;
                let hot = fed.water * steam(feed.kelvin).liquid_j_kg * WATER_KG_MOL;
                comes.push((fed, hot - gives));
            }
            if i == 0 {
                comes.push(match heat {
                    Heat::Steam { kg, enthalpy_j_kg } => {
                        let blown = Flow {
                            water: kg / WATER_KG_MOL,
                            gases: [0.0; 3],
                        };
                        (blown, kg * enthalpy_j_kg)
                    }
                    Heat::Reboiler(joule) => (Flow::default(), joule),
                });
            }
            let close = |came: f64, left: f64| (came / left - 1.0).abs();
            let water: f64 = comes.iter().map(|(flow, _)| flow.water).sum();
            worst = worst.max(close(water, here.liquid.water + here.vapor.water));
            for gas in (0..3).filter(|g| feed.water.gases[*g] > 0.0) {
                let came: f64 = comes.iter().map(|(flow, _)| flow.gases[gas]).sum();
                let left = here.liquid.gases[gas] + here.vapor.gases[gas];
                worst = worst.max(close(came, left));
            }
            let joule: f64 = comes.iter().map(|(_, joule)| joule).sum();
            worst = worst.max(close(joule, liquid_j(here) + vapor_j(here)));
        }
        println!("{name}: {worst:.1e}");
        assert!(worst < 1e-8, "{name}: {worst:e}");
    }
}

#[test]
fn more_steam_more_trays_and_better_trays_leave_less() {
    let (_, tower, feed, _) = references()[0];
    let left = |stripper: Stripper, kg: f64| {
        let heat = Heat::Steam {
            kg,
            enthalpy_j_kg: 2.75e6,
        };
        let done = stripper.strip(&feed, &heat).unwrap();
        [AMMONIA, HYDROGEN_SULFIDE].map(|g| done.left(g))
    };
    let falls = |rows: [[f64; 2]; 5]| {
        let less = |pair: &[[f64; 2]]| (0..2).all(|g| pair[1][g] < pair[0][g]);
        assert!(rows.windows(2).all(less), "{rows:?}");
    };
    falls([0.18, 0.22, 0.26, 0.30, 0.36].map(|kg| left(tower, kg)));
    falls([4, 6, 8, 12, 18].map(|trays| left(Stripper { trays, ..tower }, 0.3)));
    falls([0.2, 0.3, 0.45, 0.7, 1.0].map(|efficiency| {
        let better = Stripper {
            efficiency,
            ..tower
        };
        left(better, 0.3)
    }));
}

/// A strong acid stays in the water and binds ammonia for good. Caustic sets ammonia free and holds sulfide.
#[test]
fn acid_holds_ammonia_and_caustic_frees_it() {
    let (_, tower, feed, heat) = references()[0];
    let left = |base: f64| {
        let water = SourWater { base, ..feed.water };
        let done = tower.strip(&Feed { water, ..feed }, &heat).unwrap();
        [AMMONIA, HYDROGEN_SULFIDE].map(|g| done.water().gases[g])
    };
    let (acid, plain, caustic) = (left(-0.02), left(0.0), left(0.02));
    println!("{acid:?} {plain:?} {caustic:?}");
    assert!(acid[0] > 0.02 && plain[0] > caustic[0], "ammonia");
    assert!(acid[1] < plain[1] && plain[1] < caustic[1], "sulfide");
}

#[test]
fn what_the_law_does_not_cover_is_refused() {
    let (_, tower, feed, heat) = references()[0];
    let wet = |gases| Feed {
        water: SourWater { gases, base: 0.0 },
        ..feed
    };
    let blown = |kg| Heat::Steam {
        kg,
        enthalpy_j_kg: 2.75e6,
    };
    let with = |change: fn(&mut Stripper)| {
        let mut changed = tower;
        change(&mut changed);
        changed
    };
    let cold = Feed {
        kelvin: 290.0,
        ..feed
    };
    for (stripper, feed, heat, code) in [
        (with(|t| t.trays = 0), feed, heat, 902),
        (with(|t| t.trays_above_feed = 8), feed, heat, 902),
        (with(|t| t.efficiency = 1.01), feed, heat, 902),
        (with(|t| t.efficiency = f64::NAN), feed, heat, 902),
        (with(|t| t.bottom_pa = 100e3), feed, heat, 902),
        (tower, wet([-0.1, 0.0, 0.0]), heat, 902),
        (tower, feed, blown(0.0), 902),
        // Above 50 psia, below 20 °C, and more than 30 % by weight dissolved.
        (with(|t| t.bottom_pa = 345e3), feed, heat, 106),
        (tower, cold, heat, 106),
        (tower, wet([18.0, 0.0, 0.0]), heat, 106),
        // The feed takes 0.07 kg of steam for each of its kilograms to come to the boil.
        (tower, feed, blown(0.03), 106),
        (tower, feed, blown(0.06), 106),
    ] {
        let refused = stripper.strip(&feed, &heat).expect_err("a refusal");
        assert_eq!(
            refused.refusal_code(),
            Some(code),
            "{stripper:?} {feed:?} {heat:?}: {refused}"
        );
    }
    let [little, enough] =
        [blown(0.10), heat].map(|heat| tower.strip(&feed, &heat).unwrap().left(AMMONIA));
    assert!(little > 5.0 * enough, "{little} {enough}");
}

/// Typical factor of the misses for one gas: of the column, and of "the same share as the others".
fn misses(judged: &[&Judged], gas: usize) -> [f64; 2] {
    [|j: &Judged| j.computed, |j: &Judged| j.same_share].map(|of| {
        let pairs = judged.iter().map(|j| (of(j)[gas], j.tower.left[gas]));
        factor(&pairs.collect::<Vec<_>>())
    })
}

/// How many towers come out within a factor of `by` of the plant's ammonia.
fn near(judged: &[&Judged], by: f64) -> usize {
    let off = |j: &&&Judged| (j.computed[0] / j.tower.left[0]).ln().abs() < by.ln();
    judged.iter().filter(off).count()
}

#[test]
fn the_towers_of_1972() {
    let survey = Survey::new();
    for (why, names) in &survey.left_out {
        println!("left out, {why}: {names:?}");
    }
    for (tower, own) in &survey.own {
        println!("{:6} asks for {own:.3}", tower.name);
    }
    println!("middle efficiency {:.3}", survey.efficiency);
    let open: Vec<_> = survey.open.iter().collect();
    let without_47: Vec<_> = survey
        .open
        .iter()
        .filter(|j| j.tower.name != "47")
        .collect();
    let refluxed: Vec<_> = survey.refluxed.iter().collect();
    for (kind, judged) in [
        ("open", &open),
        ("without 47", &without_47),
        ("refluxed", &refluxed),
    ] {
        println!(
            "{kind}: {} towers, {} within 2.5, ammonia {:.2?}, sulfide {:.2?}",
            judged.len(),
            near(judged, 2.5),
            misses(judged, 0),
            misses(judged, 1)
        );
        for j in judged.iter() {
            println!(
                "  {:6} at {:.3}: {:.1?}, plant {:?}, same share {:.1?}",
                j.tower.name, j.efficiency, j.computed, j.tower.left, j.same_share
            );
        }
    }
    let left_out: Vec<_> = survey.left_out.values().flatten().collect();
    let out = |name: &str| left_out.iter().any(|n| **n == name);
    // Of these the print's own steam hardly boils the water at the print's own pressure.
    assert!(out("53/1") && out("21A/1"));
    assert_eq!(
        (open.len(), refluxed.len(), survey.own.len()),
        (11, 9, 11),
        "{left_out:?}"
    );
    assert!((survey.efficiency - 0.372).abs() < 0.002);
    // Without a condenser the column comes within a factor of 2.5 at seven towers of eleven. At tower 47 it leaves next to nothing where the
    // plant left 115 ppm. Without 47 the ammonia is off by a factor of 2.1, and by 5.4 if every tower let the same share through.
    let close = |found: [f64; 2], stated: [f64; 2]| {
        (0..2).all(|i| (found[i] / stated[i] - 1.0).abs() < 0.02)
    };
    assert_eq!(
        [
            near(&open, 2.5),
            near(&without_47, 2.5),
            near(&refluxed, 2.5)
        ],
        [7, 7, 4]
    );
    assert!(close(misses(&open, 0), [6.50, 5.03]));
    assert!(close(misses(&without_47, 0), [2.08, 5.44]));
    assert!(close(misses(&without_47, 1), [4.91, 16.37]));
    // With a condenser it is worse than the same share for all.
    assert!(close(misses(&refluxed, 0), [9.24, 4.86]));
    // Hydrogen sulfide is far worse. At towers 47 and 22B the column leaves practically none, at four others 27 to 130 times too much.
    assert!(close(misses(&open, 1), [970.0, 15.9]));
    assert!(close(misses(&refluxed, 1), [2_396.0, 15.7]));
    // The factors above weigh the large misses, by the root mean square of the logarithm. By its plain mean the open towers' ammonia is off by
    // as much as with the same share for all, and the rest keeps its order.
    let plain = |judged: &[&Judged]| -> [f64; 2] {
        let size = |pairs: Vec<(f64, f64)>| {
            let sum: f64 = pairs.iter().map(|(a, b)| (a / b).ln().abs()).sum();
            (sum / pairs.len() as f64).exp()
        };
        let of = |left: fn(&Judged) -> f64| {
            size(judged.iter().map(|&j| (left(j), j.tower.left[0])).collect())
        };
        [of(|j| j.computed[0]), of(|j| j.same_share[0])]
    };
    let plain = [&open, &without_47, &refluxed].map(|judged| plain(judged));
    println!(
        "ammonia by the plain mean, column and same share: open, without 47, refluxed {plain:.2?}"
    );
    for (found, stated) in plain
        .into_iter()
        .zip([[2.99, 3.02], [1.88, 3.33], [5.14, 4.09]])
    {
        assert!(close(found, stated), "{found:?} {stated:?}");
    }

    let (mut computed, mut asked, mut outside) = (Vec::new(), Vec::new(), 0);
    for tower in al_dhafiri() {
        let (left, own) = (tower.leaves(survey.efficiency), tower.own_efficiency());
        println!(
            "1987, {}: {left:.3?}, plant {:?}, asks for {own:.3?}",
            tower.name, tower.left
        );
        match (left, own) {
            (Ok(left), Ok(own)) => {
                computed.push(left);
                asked.push(own);
            }
            (Err(error), _) => {
                assert_eq!(error.refusal_code(), Some(106));
                outside += 1;
            }
            other => panic!("{other:?}"),
        }
    }
    // The plant left 22 ppm of ammonia and 7 of hydrogen sulfide. The column leaves less at every corner, so its trays worked less well
    // than the middle one of 1972: they ask for 0.19 to 0.33.
    assert_eq!((computed.len(), outside), (12, 4));
    assert!(
        computed
            .iter()
            .all(|l| (1.2..14.5).contains(&l[0]) && l[1] < 0.6)
    );
    assert!(asked.iter().all(|own| (0.18..0.34).contains(own)));
}

/// The survey prints a pH for the water that leaves, and not the temperature at which it was read. If the samples were cold, 25 °C, every one
/// of them holds an acid that the survey does not print, and steam cannot drive out the ammonia that this acid holds. If they were read at
/// 60 °C, about a third of them need none. So the pH cannot settle why some towers left more than the column says, and it is not used.
#[test]
fn the_printed_ph_does_not_say_how_much_acid_there_was() {
    // Acid that brings the model's pH to the printed one, as a share of the ammonia.
    let share = |row: &plant::Row, kelvin: f64| {
        let [nh3, h2s, ph] = ["nh3_out", "h2s_out", "ph_out"].map(|c| row.number(c));
        let gases = [
            nh3? * 1e-6 / KG_MOL[AMMONIA],
            0.0,
            h2s? * 1e-6 / KG_MOL[HYDROGEN_SULFIDE],
        ];
        let ph = ph?;
        let (mut low, mut high) = (-0.2, 0.2);
        for _ in 0..60 {
            let acid = 0.5 * (low + high);
            let water = SourWater { gases, base: -acid };
            if water.evaluate(kelvin).unwrap().ph > ph {
                low = acid;
            } else {
                high = acid;
            }
        }
        Some(low / gases[AMMONIA])
    };
    for (celsius, without) in [(25.0, 0), (60.0, 13)] {
        let mut found: Vec<_> = plant::strippers()
            .iter()
            .filter_map(|row| Some((share(row, celsius + 273.15)?, row.text("stripper"))))
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{celsius} C, {} waters: {found:.2?}", found.len());
        let none = found.iter().filter(|(share, _)| *share < 0.0).count();
        assert_eq!((found.len(), none), (35, without));
    }
}
