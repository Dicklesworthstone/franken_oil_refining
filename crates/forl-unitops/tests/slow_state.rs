//! Three states that change over weeks or hours, against records of real plants (RC-33.6).
//!
//! `scripts/plant/slow_reference.py` solves the same runs by other methods and finds the constants that a plant has to set; its table is
//! `tests/fixtures/plant/slow_reference.tsv`. Every comparison with a plant stands beside the simplest guess: that the plant does again
//! what it did the last time.
use forl_types::SimDurationNs;
use forl_unitops::coker::wall::{DrumWall, WallError, WallLayer, WallSide};
use forl_unitops::fouling::preheat::{Exchange, OilFlow, PreheatError, PreheatExchanger};
use forl_unitops::fouling::{FoulingCard, FoulingError, FoulingForm};
use forl_unitops::hydrotreater::catalyst::{CatalystCycle, CatalystLaw, WabtTarget};
use forl_unitops::hydrotreater::{HdsCoefficients, HdsDomain, HdsKinetics};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/slow_reference.tsv");
const INLETS: &str = include_str!("../../../tests/fixtures/plant/preheat_fouling.tsv");
const DEPOSITS: &str = include_str!("../../../tests/fixtures/plant/preheat_resistance.tsv");
const WALLS: &str = include_str!("../../../tests/fixtures/plant/coke_drum_wall.tsv");
const REFEREE: &str = include_str!("../../../tests/fixtures/plant/wall_reference.tsv");
const HOUR_NS: i64 = 3_600_000_000_000;
const DAY_NS: i64 = 24 * HOUR_NS;

fn rows(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines().skip(1).map(|line| line.split('\t').collect())
}

fn reference(case: &str, at: &str, quantity: &str) -> f64 {
    rows(REFERENCE)
        .find(|row| row[..3] == [case, at, quantity])
        .unwrap_or_else(|| panic!("no {case} {at} {quantity}"))[3]
        .parse()
        .unwrap()
}

fn rms(misses: impl IntoIterator<Item = f64>) -> f64 {
    let (n, sum) = misses
        .into_iter()
        .fold((0, 0.0), |(n, sum), x| (n + 1, sum + x * x));
    (sum / f64::from(n)).sqrt()
}

fn near(got: f64, stated: f64, by: f64) {
    assert!((got - stated).abs() <= by, "{got} is not {stated} ± {by}");
}

// ---- Two preheat exchangers of one refinery (Diaz-Bejarano et al. 2017).

const PERIODS: [&str; 3] = ["E05-P1", "E05-P3", "E02-P2"];

fn exchanger() -> PreheatExchanger {
    PreheatExchanger {
        area_m2: reference("preheat", "set", "area_m2"),
        clean_w_m2_k: 436.0,
        tubes_per_pass: 220.0,
        inner_m: 0.019_86,
        outer_m: 0.025_4,
        density_kg_m3: reference("preheat", "set", "density_kg_m3"),
        viscosity_m2_s: 0.7e-6,
    }
}

/// Residue, crude and the crude's measured outlet (°C) from this day on, for 25 days each.
fn inlets(period: &str) -> Vec<(f64, OilFlow, OilFlow, f64)> {
    let flow = |celsius: f64, m3_h: f64, api: f64| {
        let gravity = 141.5 / (131.5 + api);
        OilFlow {
            kelvin: celsius + 273.15,
            kg_s: m3_h * 999.016 * gravity / 3_600.0,
            gravity,
        }
    };
    rows(INLETS)
        .filter(|row| row[0] == period)
        .map(|row| {
            let v: Vec<f64> = row[1..].iter().map(|x| x.parse().unwrap()).collect();
            let residue = flow(v[2], v[6], 18.4);
            (v[1] - v[0], residue, flow(v[4], v[7], 35.0), v[5])
        })
        .collect()
}

fn deposits(period: &str) -> Vec<(i64, f64)> {
    rows(DEPOSITS)
        .filter(|row| row[0] == period)
        .map(|row| (row[1].parse().unwrap(), row[2].parse::<f64>().unwrap()))
        .collect()
}

fn law(alpha: f64) -> FoulingCard {
    let form = FoulingForm::Panchal1999 {
        re_exp: -0.66,
        pr_exp: -0.33,
    };
    FoulingCard::new(form, alpha, 48_000.0, 4.03e-11, 0.0, 0.0)
        .and_then(|card| card.within([465.0, 530.0]))
        .unwrap()
}

/// The deposit (m² K/kW) after each of these days, in steps of a day over `parts`, and the largest leftover heat over duty.
fn foul(period: &str, card: &FoulingCard, days: &[i64], parts: i64) -> (Vec<f64>, f64) {
    let (exchanger, inlets) = (exchanger(), inlets(period));
    let mut state = card.state(deposits(period)[0].1 / 1e3).unwrap();
    let (mut out, mut leftover) = (Vec::new(), 0.0_f64);
    for n in 0..days[days.len() - 1] * parts {
        let day = n as f64 / parts as f64;
        let &(_, residue, crude, _) = inlets.iter().rfind(|(from, ..)| *from <= day).unwrap();
        let now = exchanger
            .exchange(residue, crude, state.resistance_m2_k_per_w())
            .unwrap();
        leftover = leftover.max((now.leftover_w / now.duty_w).abs());
        let interval = SimDurationNs(DAY_NS / parts);
        let step = card.advance(&mut state, &now.conditions, interval).unwrap();
        let grown = step.rates.net_m2_k_per_w_s * 86_400.0 / parts as f64;
        // The deposit's stock: what is there after the step is what was there and what the step added.
        assert!(
            (step.after_m2_k_per_w - step.before_m2_k_per_w - grown).abs() < 1e-17
                || step.projected_to_floor
        );
        if (n + 1) % parts == 0 && days.contains(&((n + 1) / parts)) {
            out.push(state.resistance_m2_k_per_w() * 1e3);
        }
    }
    (out, leftover)
}

#[test]
fn a_second_solver_finds_the_same_outlets_and_deposits() {
    let card = law(reference("preheat", "set", "alpha"));
    for period in PERIODS {
        let days: Vec<i64> = deposits(period)[1..].iter().map(|x| x.0).collect();
        let (daily, leftover) = foul(period, &card, &days, 1);
        let (halved, _) = foul(period, &card, &days, 2);
        assert!(leftover < 1e-9, "{period}: {leftover:e}");
        for (n, day) in days.iter().enumerate() {
            let at = day.to_string();
            let exact = reference(period, &at, "m2_k_kw");
            println!(
                "{period} day {day}: {exact:.4}, daily {:.4}, halved {:.4}",
                daily[n], halved[n]
            );
            assert!((daily[n] - halved[n]).abs() < 2e-3 * exact);
            assert!((daily[n] - exact).abs() < 4e-3 * exact);
            assert!((halved[n] - exact).abs() < 0.6 * (daily[n] - exact).abs());
            let inlets = inlets(period);
            let &(_, residue, crude, _) = inlets.iter().rfind(|x| x.0 < *day as f64).unwrap();
            let now = exchanger().exchange(residue, crude, exact / 1e3).unwrap();
            near(
                now.crude_out_k - 273.15,
                reference(period, &at, "crude_out_c"),
                1e-6,
            );
            near(
                now.residue_out_k - 273.15,
                reference(period, &at, "residue_out_c"),
                1e-6,
            );
        }
    }
}

/// One constant, the rate, is set on the first period and judged on two others: the same exchanger after a second cleaning, and its
/// neighbour, which is cooler, slower and fouls faster.
#[test]
fn the_deposit_grows_as_the_plant_saw_about_as_well_as_a_copy_of_its_last_growth() {
    let first = deposits(PERIODS[0]);
    let published = law(1.4e-2);
    let set = law(reference("preheat", "set", "alpha"));
    let mut found = Vec::new();
    for period in PERIODS {
        let plant = deposits(period);
        let days: Vec<i64> = plant[1..].iter().map(|x| x.0).collect();
        let miss = |got: &[f64]| rms(got.iter().zip(&plant[1..]).map(|(x, seen)| x - seen.1));
        let model = foul(period, &set, &days, 1).0;
        let copy: Vec<f64> = (1..plant.len())
            .map(|n| first[n].1 - first[0].1 + plant[0].1)
            .collect();
        let untouched = foul(period, &published, &days, 1).0;
        // The crude's outlet with each of these deposits, against the thermometer's.
        let outlets = |got: &[f64]| {
            rms(got.iter().zip(&days).map(|(deposit, day)| {
                let inlets = inlets(period);
                let &(_, residue, crude, seen) =
                    inlets.iter().rfind(|x| x.0 < *day as f64).unwrap();
                let now = exchanger().exchange(residue, crude, deposit / 1e3).unwrap();
                now.crude_out_k - 273.15 - seen
            }))
        };
        let line = [
            miss(&model),
            miss(&copy),
            miss(&untouched),
            outlets(&model),
            outlets(&copy),
            outlets(&vec![0.0; days.len()]),
        ];
        println!(
            "{period}: deposit model {:.2}, copy {:.2}, published {:.2}; outlet model {:.1}, copy {:.1}, clean {:.1}",
            line[0], line[1], line[2], line[3], line[4], line[5]
        );
        found.push(line);
    }
    // The published rate predicts no fouling at all here.
    assert!(foul("E05-P1", &published, &[300], 1).0[0] < 0.05);
    assert!(found.iter().all(|line| line[2] > 4.0));
    // The model's deposit is a little nearer to the plant than the copy, in both periods that were not used to set it. The crude's
    // outlet, which a thermometer measured, is no nearer. So the law does not beat the copy, and the unit stays below level 3.
    let [_, again, neighbour] = found[..] else {
        panic!("three periods")
    };
    assert!((0.85..0.95).contains(&again[0]) && (1.05..1.15).contains(&again[1]));
    assert!((0.53..0.61).contains(&neighbour[0]) && (0.60..0.65).contains(&neighbour[1]));
    assert!((2.8..3.4).contains(&again[3]) && (1.6..2.0).contains(&again[4]));
    assert!((1.0..1.3).contains(&neighbour[3]) && (1.0..1.4).contains(&neighbour[4]));
    assert!(again[5] > 20.0 && neighbour[5] > 15.0, "clean tubes");
}

#[test]
fn an_exchange_outside_what_is_known_is_refused() {
    let (_, residue, crude, _) = inlets("E05-P1")[0];
    let good = exchanger();
    let code = |got: Result<Exchange, PreheatError>| got.unwrap_err().refusal_code();
    assert_eq!(code(good.exchange(crude, residue, 0.0)), 902);
    assert_eq!(code(good.exchange(residue, crude, -1e-3)), 902);
    assert_eq!(
        code(
            PreheatExchanger {
                area_m2: 0.0,
                ..good
            }
            .exchange(residue, crude, 0.0)
        ),
        902
    );
    let hot = OilFlow {
        kelvin: 700.0,
        ..residue
    };
    assert_eq!(code(good.exchange(hot, crude, 0.0)), 106);
    let light = OilFlow {
        gravity: 0.6,
        ..crude
    };
    assert_eq!(code(good.exchange(residue, light, 0.0)), 106);
    let slow = OilFlow { kg_s: 1.0, ..crude };
    assert_eq!(code(good.exchange(residue, slow, 0.0)), 106);
    // The published card's range begins at 492 K in the film; the cooler exchanger runs below it.
    let (_, residue, crude, _) = inlets("E02-P2")[1];
    let now = good.exchange(residue, crude, 2e-3).unwrap();
    let card = FoulingCard::panchal_1999().unwrap();
    assert_eq!(card.rates(&now.conditions), Err(FoulingError::OutsideRange));
}

// ---- The wall of a coke drum (Orino and Bedoya 2016, slide 24): six fills in eight days.

const AIR_K: f64 = 305.37;
const STEEL: WallLayer = WallLayer {
    thickness_m: 0.031_75,
    density_kg_m3: 7_850.0,
    heat_j_kg_k: 620.0,
    conductivity_w_m_k: 36.0,
    cells: 4,
};

fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8 + 273.15
}

/// Hours after the start of this fill, and what the thermocouple read in K.
fn fill(number: usize) -> Vec<(f64, f64)> {
    rows(WALLS)
        .filter(|row| row[0].parse() == Ok(number))
        .map(|row| (row[1].parse().unwrap(), kelvin(row[2].parse().unwrap())))
        .collect()
}

fn read_at(curve: &[(f64, f64)], hour: f64) -> Option<f64> {
    let after = curve.iter().position(|x| x.0 >= hour)?;
    let (b, a) = (curve[after], curve[after.saturating_sub(1)]);
    (after > 0).then(|| a.1 + (b.1 - a.1) * (hour - a.0) / (b.0 - a.0))
}

/// Hour at which the coke stands still, loss to the air in W/(m² K), and the coke's effusivity in W s^½/(m² K).
type Drum = [f64; 3];

fn drum(number: usize) -> Drum {
    ["settled_h", "loss_w_m2_k", "effusivity"]
        .map(|name| reference(&format!("fill-{number}"), "set", name))
}

/// The outer face at 2, 3, … 16 h after the start of a fill that reached `peak`, in steps of `seconds`.
fn cool([settled, loss, effusivity]: Drum, peak: f64, seconds: f64, coke_cells: usize) -> Vec<f64> {
    let heat = 1.35e6;
    let coke = WallLayer {
        thickness_m: 1.2,
        density_kg_m3: 900.0,
        heat_j_kg_k: heat / 900.0,
        conductivity_w_m_k: effusivity * effusivity / heat,
        cells: coke_cells,
    };
    let air = Some(WallSide {
        temperature_k: AIR_K,
        resistance_m2_k_w: 1.0 / loss,
    });
    let mut wall = DrumWall::new(&[STEEL], peak).unwrap();
    wall.settle(coke, peak).unwrap();
    let (mut now, mut before) = (settled, (settled, wall.outer_face_k(air)));
    let mut out = Vec::new();
    for hour in 2..=16 {
        let hour = f64::from(hour);
        while now < hour {
            before = (now, wall.outer_face_k(air));
            let held = wall.stored();
            let step = wall
                .step(SimDurationNs((seconds * 1e9) as i64), None, air)
                .unwrap();
            now += seconds / 3_600.0;
            assert_eq!(step.from_inside, 0.0);
            assert!(step.leftover.abs() < 1e-9 * held);
            assert!((wall.stored() - held - step.stored).abs() < 1e-9 * held);
        }
        let last = wall.outer_face_k(air);
        out.push(if hour <= settled {
            peak
        } else {
            before.1 + (last - before.1) * (hour - before.0) / (now - before.0)
        });
    }
    out
}

fn peak(curve: &[(f64, f64)]) -> f64 {
    curve.iter().map(|x| x.1).fold(0.0, f64::max)
}

#[test]
fn the_drums_wall_is_the_exact_solution_of_its_equations() {
    for number in 1..=6 {
        let peak = peak(&fill(number));
        let steps = [600.0, 300.0].map(|seconds| cool(drum(number), peak, seconds, 120));
        let mut worst = [0.0_f64; 2];
        for hour in 4..=16 {
            let exact = reference(&format!("fill-{number}"), &hour.to_string(), "outer_face_k");
            for (worst, got) in worst.iter_mut().zip(&steps) {
                *worst = worst.max((got[hour - 2] - exact).abs());
            }
        }
        println!(
            "fill {number}: largest miss {:.3} K in steps of 600 s, {:.3} K in steps of 300 s",
            worst[0], worst[1]
        );
        assert!(worst[0] < 1.5 && worst[1] < 0.6 * worst[0]);
    }
}

/// FrankenSim's implicit conduction chain (`fs-thermal`) on the same cells and steps: an empty drum that warms, coke behind the wall, and
/// water on the empty wall. The program that wrote the table is in `evidence/RC-33.6/wall_referee`.
#[test]
fn frankensim_finds_the_same_wall() {
    let side = |temperature_k, film: f64| {
        Some(WallSide {
            temperature_k,
            resistance_m2_k_w: 1.0 / film,
        })
    };
    let coke = WallLayer {
        thickness_m: 1.2,
        density_kg_m3: 900.0,
        heat_j_kg_k: 1_500.0,
        conductivity_w_m_k: 0.25,
        cells: 60,
    };
    let mut compared = 0;
    for (name, start, inside) in [
        ("warm", 350.0, side(700.0, 80.0)),
        ("stand", 680.0, None),
        ("quench", 650.0, side(373.15, 500.0)),
    ] {
        for step_s in [300, 60] {
            let mut wall = DrumWall::new(&[STEEL], start).unwrap();
            if name == "stand" {
                wall.settle(coke, start).unwrap();
            }
            for step in 1..=4 * 3_600 / step_s {
                let interval = SimDurationNs(step_s * 1_000_000_000);
                wall.step(interval, inside, side(AIR_K, 6.0)).unwrap();
                if step * step_s % 3_600 != 0 {
                    continue;
                }
                let at = [
                    name,
                    &step_s.to_string(),
                    &(step * step_s / 3_600).to_string(),
                ]
                .map(str::to_owned);
                for row in rows(REFEREE).filter(|row| row[..3] == at) {
                    let cell: usize = row[3].parse().unwrap();
                    let theirs = row[4].parse().unwrap();
                    near(wall.temperatures().nth(cell).unwrap(), theirs, 1e-7);
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, rows(REFEREE).count());
}

/// Three constants set on one fill, judged on the five others, against that fill's own curve.
#[test]
fn a_fill_cools_as_the_plant_saw() {
    let marks = [2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0];
    let curves: Vec<_> = (1..=6).map(fill).collect();
    let (mut own, mut model, mut copy) = (Vec::new(), Vec::new(), Vec::new());
    for a in 0..6 {
        for b in 0..6 {
            let got = cool(drum(a + 1), peak(&curves[b]), 300.0, 120);
            let both = marks
                .iter()
                .filter_map(|&h| Some((h, read_at(&curves[a], h)?, read_at(&curves[b], h)?)));
            let both: Vec<_> = both.collect();
            let miss = rms(both
                .iter()
                .map(|(h, _, seen)| 1.8 * (got[*h as usize - 2] - seen)));
            if a == b {
                own.push(miss);
            } else {
                model.push(miss);
                copy.push(rms(both.iter().map(|(_, last, seen)| 1.8 * (last - seen))));
            }
        }
    }
    let better = model.iter().zip(&copy).filter(|(m, c)| m < c).count();
    let [mean, of_copy] = [&model, &copy].map(|m| m.iter().sum::<f64>() / m.len() as f64);
    println!("mean over the 30 pairs: {mean:.1} °F, copy {of_copy:.1}");
    // By the mean and not the middle case, the wall and the copy are practically equal.
    assert!((mean - of_copy).abs() < 2.5 && (48.0..54.0).contains(&mean));
    let middle = |list: &[f64]| {
        let mut list = list.to_vec();
        list.sort_by(f64::total_cmp);
        (
            list[0],
            0.5 * (list[list.len() / 2] + list[(list.len() - 1) / 2]),
            list[list.len() - 1],
        )
    };
    let (own, model, copy) = (middle(&own), middle(&model), middle(&copy));
    println!("own fill {own:?} °F; other fills {model:?}, copy {copy:?}, better in {better} of 30");
    // Set on its own fill, the wall follows it within 4 to 15 °F at these hours.
    assert!(own.0 > 3.0 && own.1 < 10.0 && own.2 < 16.0);
    // On another fill it misses by 42 °F in the middle case and by 106 °F in the worst. The other fill's curve itself is hardly worse.
    // The thirty pairs come from six curves, so 21 of 30 is weak evidence.
    assert!((38.0..46.0).contains(&model.1) && (46.0..53.0).contains(&copy.1));
    assert!(model.2 > 100.0 && copy.2 > 100.0 && (18..=24).contains(&better));
}

/// A slab whose face jumps from 700 to 400 K, against the textbook series.
#[test]
fn a_slab_follows_the_exact_series() {
    let (depth, conductivity, heat) = (0.5, 0.4, 1.0e6);
    let exact = |x: f64, t: f64| {
        let sum: f64 = (0..200)
            .map(|m| {
                let n = f64::from(2 * m + 1) * std::f64::consts::FRAC_PI_2;
                let sign = if m % 2 == 0 { 2.0 } else { -2.0 };
                sign / n
                    * (-conductivity / heat * (n / depth).powi(2) * t).exp()
                    * (n * x / depth).cos()
            })
            .sum();
        300.0_f64.mul_add(sum, 400.0)
    };
    let miss = |cells: usize, seconds: i64| {
        let slab = WallLayer {
            thickness_m: depth,
            density_kg_m3: 1_000.0,
            heat_j_kg_k: 1_000.0,
            conductivity_w_m_k: conductivity,
            cells,
        };
        let mut wall = DrumWall::new(&[slab], 700.0).unwrap();
        let face = Some(WallSide {
            temperature_k: 400.0,
            resistance_m2_k_w: 0.0,
        });
        for _ in 0..72_000 / seconds {
            wall.step(SimDurationNs(seconds * 1_000_000_000), None, face)
                .unwrap();
        }
        let centres = wall.temperatures().enumerate();
        centres
            .map(|(n, got)| (got - exact((n as f64 + 0.5) * depth / cells as f64, 72_000.0)).abs())
            .fold(0.0, f64::max)
    };
    let misses = [miss(80, 600), miss(80, 300), miss(80, 150)];
    println!("slab: {misses:?} K");
    assert!(misses[0] < 0.5 && misses[1] < 0.6 * misses[0] && misses[2] < 0.6 * misses[1]);
}

#[test]
fn a_wall_outside_what_is_known_is_refused_and_left_as_it_was() {
    let air = |temperature_k| {
        Some(WallSide {
            temperature_k,
            resistance_m2_k_w: 0.1,
        })
    };
    let mut wall = DrumWall::new(&[STEEL], 600.0).unwrap();
    let before = wall.clone();
    let hour = SimDurationNs(HOUR_NS);
    assert_eq!(
        wall.step(SimDurationNs(0), None, air(300.0)),
        Err(WallError::Invalid)
    );
    assert_eq!(
        wall.step(hour, None, air(1_500.0)),
        Err(WallError::OutsideRange)
    );
    assert_eq!(wall, before);
    assert_eq!(
        DrumWall::new(&[STEEL], 1_500.0),
        Err(WallError::OutsideRange)
    );
    assert_eq!(DrumWall::new(&[], 600.0), Err(WallError::Invalid));
    assert_eq!(
        [WallError::Invalid, WallError::OutsideRange].map(WallError::refusal_code),
        [902, 106]
    );
    // Coke brings its heat in and takes what is left of it out.
    let coke = WallLayer {
        cells: 10,
        conductivity_w_m_k: 0.4,
        ..STEEL
    };
    let empty = wall.stored();
    let brought = wall.settle(coke, 750.0).unwrap();
    let mut passed = 0.0;
    for _ in 0..24 {
        passed += wall.step(hour, None, air(300.0)).unwrap().from_outside;
    }
    let taken = wall.cut();
    assert!((empty + brought + passed - taken - wall.stored()).abs() < 1e-6 * empty);
}

// ---- The bed temperature of a diesel hydrotreater (Refinery Operations, 18 May 2011, pages 1 to 3).

const FEED_PPM: f64 = 11_000.0;
const MONTH_DAYS: f64 = 365.25 / 12.0;

/// Shokri's order and activation energy. The rate makes 10 ppm at 640 K with new catalyst, inside the 680 to 710 °F that the same
/// article gives for units at 10 ppm.
fn unit() -> HdsKinetics {
    let pilot = HdsKinetics::pilot_gas_oil().coefficients();
    let q = pilot.order - 1.0;
    HdsKinetics::new(
        HdsCoefficients {
            rate_at_reference: (10.0_f64.powf(-q) - FEED_PPM.powf(-q)) / q,
            reference_temperature_k: 640.0,
            ..pilot
        },
        HdsDomain {
            temperature_k: [600.0, 680.0],
            hydrogen_partial_pressure_pa: [4.0e6, 6.0e6],
            lhsv_per_hour: [1.0, 1.0],
            inlet_sulfur_ppmw: [FEED_PPM, FEED_PPM],
        },
    )
    .unwrap()
}

fn target(kinetics: &HdsKinetics, cycle: &CatalystCycle, left_ppm: f64) -> f64 {
    match cycle.target_wabt(kinetics, FEED_PPM, 0.0, 5.0e6, 1.0, left_ppm) {
        Ok(WabtTarget::Met { wabt_k, .. }) => wabt_k,
        other => panic!("{other:?}"),
    }
}

/// The bed at the end of each day, in steps of a day over `parts`, for 216 days at 10 ppm and 90 days at `severe` ppm.
fn creep(parts: i64, severe: f64) -> (Vec<f64>, f64) {
    let kinetics = unit();
    let mut cycle = CatalystLaw {
        fresh_activity: 1.0,
        minimum_activity: 0.2,
        reference_wabt_k: 640.0,
        deactivation_per_hour: reference("hydrotreater", "set", "ageing_per_hour"),
        deactivation_temperature_k: 0.0,
        maximum_wabt_k: 680.0,
    }
    .start()
    .unwrap();
    let mut beds = vec![target(&kinetics, &cycle, 10.0)];
    let mut jump = 0.0;
    for n in 0..306 * parts {
        let left = if n < 216 * parts { 10.0 } else { severe };
        let bed = target(&kinetics, &cycle, left);
        if n == 216 * parts {
            jump = bed - target(&kinetics, &cycle, 10.0);
        }
        let before = cycle.activity();
        cycle = cycle.project(SimDurationNs(DAY_NS / parts), bed).unwrap();
        // The stock is the exposure 1/a - 1: it grows by the rate times the time, whatever the temperature.
        let grown = cycle.activity().recip() - before.recip();
        near(
            grown,
            cycle.law().deactivation_per_hour * 24.0 / parts as f64,
            1e-13,
        );
        if (n + 1) % parts == 0 {
            beds.push(target(&kinetics, &cycle, left));
        }
    }
    (beds, jump)
}

#[test]
fn the_bed_creeps_as_set_and_misses_how_fast_a_severe_run_ages() {
    let (daily, jump) = creep(1, 6.9);
    let (halved, _) = creep(2, 6.9);
    for (a, b) in daily.iter().zip(&halved) {
        assert!((a - b).abs() < 1e-9, "{a} {b}");
    }
    for (day, name) in [
        (0, "wabt_k_10_ppm"),
        (108, "wabt_k_10_ppm"),
        (216, "wabt_k_10_ppm"),
        (306, "wabt_k_severe"),
    ] {
        near(
            daily[day],
            reference("hydrotreater", &day.to_string(), name),
            1e-6,
        );
    }
    let per_month = |from: usize, to: usize| {
        (daily[to] - daily[from]) * 1.8 / ((to - from) as f64 / MONTH_DAYS)
    };
    // Day 216 itself is still at 10 ppm, so the severe run's creep is taken from the day after.
    let (mild, severe) = (per_month(0, 216), per_month(217, 306));
    println!(
        "creep {mild:.2} °F a month, then {severe:.2} (plant 1.1, then 5.6); step {:.1} °F (plant about 14)",
        1.8 * jump
    );
    near(mild, 1.1, 1e-6);
    near(1.8 * jump, 10.6, 0.1);
    near(severe, 1.04, 0.02);
}
