//! The cost models of `plant_grid` find what is there, their intervals keep their promise, and a slow unit is seen (RC-12.2).
#[allow(dead_code)]
#[path = "../examples/plant_grid.rs"]
mod grid;

use forl_flowsheet::network::MaterialAmount;
use grid::causes::WatchedPlant;
use grid::model::{CostModel, FORMS, Form};
use grid::{GATE, LARGE, PlantShape, REGION, Random, SEED, hour};
use std::collections::BTreeMap;
use std::time::Duration;

fn made_up_cost(form: Form, shape: &PlantShape, coefficients: &[f64]) -> f64 {
    let sum = form.terms(shape).iter().zip(coefficients).map(|(term, factor)| term * factor).sum::<f64>();
    if form == Form::Powers { sum.exp() } else { sum }
}

fn sizes(shape: &PlantShape) -> [usize; 5] {
    [shape.components, shape.l0, shape.l1, shape.tanks, shape.month]
}

#[test]
fn the_fit_finds_the_exponents_of_a_made_up_cost() {
    for form in FORMS {
        let truth: Vec<f64> = (1..=form.terms(&LARGE[0]).len()).map(|k| 0.3 * if form == Form::Powers { (k as f64).sin() } else { k as f64 }).collect();
        let measured: Vec<_> = PlantShape::designed().into_iter().map(|shape| (shape, made_up_cost(form, &shape, &truth))).collect();
        assert_eq!(measured.len(), 30);
        let model = CostModel::fit(form, &measured);
        assert_eq!(model.coefficients.len(), if form == Form::Powers { 16 } else { 7 });
        for (found, truth) in model.coefficients.iter().zip(&truth) {
            assert!((found - truth).abs() < 1e-7, "{form:?}: {found} for {truth}");
        }
        for shape in LARGE {
            assert!((model.predict(&shape) / made_up_cost(form, &shape, &truth) - 1.0).abs() < 1e-7);
        }
    }
}

/// The fit makes the errors small as shares of the costs, so a cheap plant counts as much as a dear one.
#[test]
fn no_change_of_a_coefficient_makes_the_fit_better() {
    let mut random = Random(11);
    let uneven = |shape: PlantShape| (shape, (shape.components * (shape.l0 + shape.l1) + 40 * shape.tanks) as f64 * (1.0 + 0.2 * random.unit()));
    let measured: Vec<_> = PlantShape::designed().into_iter().map(uneven).collect();
    for form in FORMS {
        let model = CostModel::fit(form, &measured);
        let badness = |model: &CostModel| {
            let error = |(shape, cost): &(PlantShape, f64)| match form {
                Form::Powers => cost.ln() - model.predict(shape).ln(),
                Form::Sums => 1.0 - model.predict(shape) / cost,
            };
            measured.iter().map(|plant| error(plant).powi(2)).sum::<f64>()
        };
        for k in 0..model.coefficients.len() {
            for change in [-0.01, 0.01] {
                let mut other = model.clone();
                other.coefficients[k] *= 1.0 + change;
                assert!(badness(&other) > badness(&model), "{form:?}: coefficient {k} changed by {change}");
            }
        }
    }
}

#[test]
fn plants_are_drawn_from_the_whole_region_and_only_from_there() {
    let mut random = Random(1);
    let drawn: Vec<_> = (0..4000).map(|_| PlantShape::drawn(&mut random)).collect();
    for plants in [&drawn, &PlantShape::designed()] {
        for (k, [least, most]) in REGION.into_iter().enumerate() {
            let of = |shape| sizes(shape)[k];
            assert_eq!([plants.iter().map(of).min().unwrap(), plants.iter().map(of).max().unwrap()], [least, most], "size {k}");
        }
    }
    for shape in LARGE {
        assert!(sizes(&shape)[..4].iter().zip(REGION).all(|(&size, [_, most])| size > most), "{shape:?} is not larger");
    }
}

/// The promise needs neither a true model nor normal errors. The cost here has neither form, and one measurement in ten is far off.
#[test]
fn sixteen_unseen_plants_give_an_interval_that_holds_sixteen_times_in_seventeen() {
    for form in FORMS {
        let mut random = Random(20_261_224);
        let mut noisy = |shape: PlantShape| {
            let work = 200.0 + 0.8 * (shape.components * (shape.l0 + 3 * shape.l1)) as f64 + 0.002 * (shape.components.pow(2) * shape.tanks) as f64;
            let error = if random.unit() < 0.1 { random.unit() } else { 0.05 * random.unit() };
            (shape, work * error.exp())
        };
        let mut plants = Random(7);
        let trials = 6000;
        let held = (0..trials)
            .filter(|_| {
                let design: Vec<_> = PlantShape::designed().into_iter().map(&mut noisy).collect();
                let unseen: Vec<_> = (0..16).map(|_| noisy(PlantShape::drawn(&mut plants))).collect();
                let next = noisy(PlantShape::drawn(&mut plants));
                CostModel::fit(form, &design).calibrated(&unseen, 0.9).holds(&next)
            })
            .count();
        let share = held as f64 / f64::from(trials);
        // Four standard errors of a share of 16/17 in that many trials.
        assert!((share - 16.0 / 17.0).abs() < 4.0 * (16.0 / 289.0 / f64::from(trials)).sqrt(), "{form:?}: {share}");
    }
}

#[test]
fn a_model_that_has_not_seen_enough_plants_promises_nothing() {
    let measured: Vec<_> = PlantShape::designed().into_iter().map(|shape| (shape, shape.components as f64)).collect();
    let few = CostModel::fit(Form::Powers, &measured).calibrated(&measured[..8], 0.9);
    assert_eq!(few.interval(&LARGE[0]), [0.0, f64::INFINITY]);
    // Nor does one that predicts a cost below zero hold for any plant.
    let below_zero = CostModel { form: Form::Sums, coefficients: vec![-1.0; 7], margin: 1e9 };
    assert!(!below_zero.holds(&measured[0]));
}

/// The fit sees the designed plants only, the margin the random ones only, and neither sees a larger plant.
#[test]
fn a_model_does_not_look_at_the_plants_that_check_it() {
    let plants = |dearer: &str| {
        let mut random = Random(3);
        let mut plants: Vec<_> = PlantShape::designed().into_iter().map(|shape| ("design", shape)).collect();
        plants.extend(PlantShape::unseen(&mut random).into_iter().map(|shape| ("calibration", shape)));
        plants.extend(LARGE.map(|shape| ("large", shape)));
        plants.push(("one row", LARGE[0]));
        let cost = |(role, shape): (&'static str, PlantShape)| {
            let uneven = 1.0 + 0.01 * (sizes(&shape).iter().sum::<usize>() % 7) as f64;
            (role, shape, shape.components as f64 * uneven * if role == dearer { 2.0 } else { 1.0 })
        };
        plants.into_iter().map(cost).collect::<Vec<_>>()
    };
    for form in FORMS {
        let with = |dearer| CostModel::of(form, &plants(dearer));
        let plain = with("none");
        assert_eq!(with("large"), plain);
        assert_eq!(with("one row"), plain);
        let calibration = with("calibration");
        assert_eq!(calibration.coefficients, plain.coefficients);
        assert!((calibration.margin - plain.margin - 2f64.ln()).abs() < 0.2, "{} and {}", calibration.margin, plain.margin);
        assert_ne!(with("design").coefficients, plain.coefficients);
    }
}

/// Which elements a cut holds, and whether it holds ash.
fn held(row: &MaterialAmount) -> [bool; 8] {
    match row {
        MaterialAmount::Attributed { bulk_umol, ash_ug } => std::array::from_fn(|k| *bulk_umol.get(k).unwrap_or(ash_ug) > 0),
        MaterialAmount::Species { umol, .. } => [*umol > 0; 8],
    }
}

/// All plants of the runs on record. A drum that boils off all or nothing costs less than one that has two phases to describe.
#[test]
fn every_splitter_and_drum_has_material_at_both_outlets() {
    let mut shapes: Vec<(PlantShape, bool)> = Vec::new();
    for shape in PlantShape::designed().into_iter().chain(LARGE).chain(PlantShape::unseen(&mut Random(SEED))) {
        let shape = (PlantShape { month: 1, ..shape }, true);
        if !shapes.contains(&shape) {
            shapes.push(shape);
        }
    }
    shapes.push((GATE, false));
    for (shape, three_rows) in shapes {
        let m = shape.materials();
        let plant = shape.plant(&m, three_rows);
        let settled = hour(&mut shape.open(&plant), &plant).unwrap();
        let units = &settled.flowsheet.units;
        assert_eq!(units.len(), shape.l0 + shape.l1);
        for (id, unit) in units.iter().filter(|(id, _)| ["SPLIT", "DRUM"].iter().any(|kind| id.as_str().contains(kind))) {
            let outlets: Vec<BTreeMap<_, _>> =
                unit.outlets.iter().map(|outlet| outlet.inventory.rows().iter().map(|(&ix, row)| (ix, held(row))).collect()).collect();
            let widths: Vec<_> = outlets.iter().map(BTreeMap::len).collect();
            assert!(!widths.contains(&0), "{id:?} has an empty outlet: {widths:?} in {shape:?}");
            // With too little oil, rounding sends every atom of a rare element to one outlet.
            assert!(id.as_str().contains("DRUM") || outlets[0] == outlets[1], "{id:?} in {shape:?}");
            let sees = widths.iter().max().unwrap();
            let third = shape.components / 3;
            assert!(if three_rows { *sees <= third + 3 } else { *sees > 2 * third }, "{id:?} sees {widths:?} cuts in {shape:?}");
        }
    }
}

#[test]
fn a_millisecond_lost_in_one_unit_is_found_there() {
    let shape = PlantShape { components: 12, l0: 4, l1: 1, tanks: 8, month: 1 };
    let m = shape.materials();
    let plant = shape.plant(&m, true);
    // In turns, and the least of many hours, so that a busy host does not look like a slow unit. A least only falls, and a millisecond that is
    // really lost stays in every hour, so more hours take away the host's share and never the unit's.
    let mut watched = [None, Some(("DRUM-1", Duration::from_millis(1)))].map(|slow| (WatchedPlant::new(&plant, slow), shape.open(&plant)));
    let mut least = [BTreeMap::<String, f64>::new(), BTreeMap::new()];
    for turn in 1..=400 {
        for ((plant, state), least) in watched.iter_mut().zip(&mut least) {
            for (cause, us) in plant.hour(state).parts {
                let known = least.entry(cause).or_insert(f64::INFINITY);
                *known = known.min(us);
            }
        }
        let [quick, slow] = &least;
        if turn >= 25 && slow.iter().all(|(cause, us)| cause == "unit DRUM-1" || us - quick[cause] < 300.0) {
            break;
        }
    }
    let [quick, slow] = least;
    assert_eq!(quick.len(), 5 + 10, "{:?}", quick.keys());
    let lost: BTreeMap<_, _> = slow.iter().map(|(cause, us)| (cause.as_str(), us - quick[cause])).collect();
    assert!(lost["unit DRUM-1"] > 900.0, "{lost:?}");
    assert!(lost.iter().all(|(&cause, &us)| cause == "unit DRUM-1" || us < 300.0), "{lost:?}");
}
