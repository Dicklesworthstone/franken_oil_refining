//! A delayed coker with closed element books, whose liquids get the hydrogen that coke and gas leave (RC-33.57).
//!
//! The rule stands on the bead since before the hydrogen of Chevron's residue was opened, and the forecast since before the two charts were read that say how
//! dense its liquids are. The forecast fails: the liquids hold more hydrogen than the unit leaves them, there and in four runs of another pilot plant.
//!
//! `scripts/plant/coker_unit_reference.py` is the second calculation, `scripts/plant/read_coker_cuts.py` reads the charts. Lines that begin with `number`
//! (case, quantity, FORL, measured, second calculation, allowed difference to it) or `verdict` go into the log of `scripts/e2e/rc_33_coker_unit.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_refinery.rs"]
mod site;

use forl_balance::closure::StepMaterials;
use forl_flowsheet::coker::kernel::{CokerKernel, CokerOperation, CokerRun, Makes};
use forl_flowsheet::coker::{Elements, GASES, GRAVITY, NAPHTHA_SULFUR, Products, divide};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{
    FlowEnthalpyPort, MaterialAmount, MolecularModel, ProcessStream, StreamInventory, UnitKernel,
};
use forl_unitops::coker::{
    CokerStepInput, CokerYieldsWtPct, DelayedCokerL1Card, VOLK_2002_CCR_WT_PCT, volk_2002_yields,
};
use site::refinery::plant::{figures, plant};
use site::refinery::{Basis, WATER};
use site::{Towers, crudes, heavy, tonnes};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/coker_unit_reference.tsv");
const CUTS: &str = include_str!("../../../tests/fixtures/plant/coker_cuts.tsv");
const COKES: &str = include_str!("../../../tests/fixtures/plant/coker_charts.tsv");
const EIGHT: &str = include_str!("../../../tests/fixtures/plant/coker_residues_reference.tsv");
/// What the second calculation only tells: Chevron with ethylene or butene for all olefins.
const ONLY_THERE: [&str; 2] = ["foretold_ethylene", "foretold_butene"];
/// Wt% of hydrogen that the bead's rule allows.
const ALLOWED: f64 = 0.5;
/// What the two calculations may differ by.
const APART: f64 = 0.01;
const BAR_PER_PSI: f64 = 0.068_947_572_931_683_6;
const PATENT: [&str; 4] = ["a", "b", "oil-a", "oil-b"];
/// Of the pilot plant in the order in which the weights' chart has them. Their temperatures say so.
const RUNS: [&str; 6] = ["1", "2a", "4", "5", "13", "14"];
const GRAMS: Elements = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
const NAMES: [&str; 7] = ["C", "H", "S", "N", "O", "Ni", "V"];
/// Atomic numbers in the same order.
const NUMBERS: [usize; 7] = [6, 1, 16, 7, 8, 28, 23];
const PRODUCTS: [&str; 4] = ["coke", "gas", "naphtha", "gas_oil"];

type Numbers = BTreeMap<(String, String), f64>;

/// All tests look at one run of the towers and the coker behind them.
fn settled() -> (&'static Basis, &'static Towers<'static>, &'static CokerRun) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static TOWERS: OnceLock<(Towers<'static>, CokerRun)> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let (towers, run) = TOWERS.get_or_init(|| {
        let towers = site::towers(basis).expect("both towers settle");
        let feed = [towers.runs[1].output.outlets[4].clone()];
        let run = towers.coker.evaluate_with_report(&basis.layout, &feed, &[]);
        (towers, run.expect("the residue can be coked"))
    });
    (basis, towers, run)
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let all: Vec<f64> = values.into_iter().collect();
    assert!(!all.is_empty());
    all.iter().sum::<f64>() / all.len() as f64
}

/// A printed number, if the source has it.
fn held(case: &str, quantity: &str) -> Option<f64> {
    let found = figures()
        .into_iter()
        .find(|f| f.case == case && f.quantity == quantity);
    found.map(|figure| figure.value())
}

/// National Bureau of Standards, Miscellaneous Publication 97 (1929).
fn by_density(gravity: f64) -> f64 {
    26.0 - 15.0 * gravity
}

/// 100 kg of a feed, its carbon by difference.
fn feed(case: &str, scale: f64) -> Elements {
    let [hydrogen, sulfur, nitrogen] =
        ["hydrogen", "sulfur", "nitrogen"].map(|q| held(case, q).unwrap_or(0.0) * scale);
    let carbon = 100.0 - hydrogen - sulfur - nitrogen;
    [carbon, hydrogen, sulfur, nitrogen, 0.0, 0.0, 0.0]
}

fn law(residue: f64, fahrenheit: f64, psig: f64) -> CokerYieldsWtPct {
    let kelvin = (fahrenheit - 32.0) / 1.8 + 273.15;
    volk_2002_yields(residue, kelvin, psig * BAR_PER_PSI).expect("inside the law's range")
}

/// Wt% of hydrogen in the two liquids together.
fn in_liquids(products: &Products) -> f64 {
    let [light, heavy] = [&products.naphtha, &products.gas_oil];
    100.0 * (light[1] + heavy[1]) / light.iter().chain(heavy).sum::<f64>()
}

fn chevron(fahrenheit: f64, scale: f64) -> (CokerYieldsWtPct, Products) {
    let at = |quantity| plant("coker/tulsa-final", quantity);
    let residue = plant("coker/tulsa-final-chevron", "carbon_residue");
    let yields = law(residue, fahrenheit, at("pressure_low"));
    // Only the hydrogen is brought to an analysis without a gap.
    let mut fed = feed("coker/tulsa-fluid-3", 1.0);
    let more = fed[1] * (scale - 1.0);
    fed[0] -= more;
    fed[1] += more;
    let products = divide(fed, &yields, GRAMS).expect("Chevron's residue can be coked");
    (yields, products)
}

/// Weight, density and hydrogen of Chevron's liquids by the charts.
struct Measured {
    numbers: Vec<(String, &'static str, f64)>,
    hydrogen: f64,
}

fn measured() -> Measured {
    let mut read: BTreeMap<(&str, &str), Vec<(&str, f64)>> = BTreeMap::new();
    for line in CUTS.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [_, cut, quantity, run, value] = cells[..] else {
            panic!("{line}");
        };
        let there = read.entry((cut, quantity)).or_default();
        there.push((run, value.parse().unwrap()));
    }
    let cuts: Vec<&str> = read
        .keys()
        .filter(|k| k.1 == "weight")
        .map(|k| k.0)
        .collect();
    assert_eq!(cuts.len(), 5);
    let hydrogen = |api: f64| by_density(141.5 / (131.5 + api));
    let together = |each: &[(f64, f64)]| {
        let weight: f64 = each.iter().map(|cut| cut.0).sum();
        let bound: f64 = each.iter().map(|cut| cut.0 * hydrogen(cut.1)).sum();
        bound / weight
    };
    let mut numbers = Vec::new();
    let mut average = Vec::new();
    for cut in &cuts {
        let of = |quantity| mean(read[&(*cut, quantity)].iter().map(|point| point.1));
        let (weight, api) = (of("weight"), of("gravity"));
        for (quantity, value) in [
            ("weight", weight),
            ("gravity", api),
            ("hydrogen", hydrogen(api)),
        ] {
            numbers.push((format!("chevron-{cut}"), quantity, value));
        }
        average.push((weight, api));
    }
    for (n, run) in RUNS.into_iter().enumerate() {
        let one = cuts.iter().map(|cut| {
            let api = read[&(*cut, "gravity")].iter().find(|point| point.0 == run);
            (
                read[&(*cut, "weight")][n].1,
                api.expect("a bar for each run").1,
            )
        });
        let one: Vec<_> = one.collect();
        numbers.push((format!("chevron-run-{run}"), "measured", together(&one)));
    }
    let hydrogen = together(&average);
    let weight = average.iter().map(|cut| cut.0).sum();
    numbers.push(("chevron".into(), "measured", hydrogen));
    numbers.push(("chevron".into(), "measured_liquid", weight));
    Measured { numbers, hydrogen }
}

/// A run of the patent: the hydrogen of its liquids by their densities, what the unit gives them, and the unit's products.
fn patent(run: &str) -> (f64, f64, Products) {
    let case = format!("coker/us-6673234-{run}");
    let of = |quantity: &str| plant(&case, quantity);
    let cuts = ["gasoline", "diesel", "gas_oil"];
    let bound = cuts.map(|cut| of(cut) * by_density(of(&format!("{cut}_density"))));
    let [naphtha, diesel, gas_oil] = cuts.map(of);
    let measured = bound.iter().sum::<f64>() / (naphtha + diesel + gas_oil);
    let yields = CokerYieldsWtPct {
        coke: of("coke"),
        gas: of("gas"),
        naphtha,
        gas_oil: diesel + gas_oil,
    };
    let products = divide(feed(&case, 1.0), &yields, GRAMS).expect("the patent's feeds");
    (measured, in_liquids(&products), products)
}

/// Every number that the second calculation has too.
fn ours() -> Numbers {
    let mut all = Numbers::new();
    let mut put = |case: &str, quantity: &str, value: f64| {
        let before = all.insert((case.into(), quantity.into()), value);
        assert_eq!(before, None, "{case} {quantity}");
    };
    let at = |quantity| plant("coker/tulsa-final", quantity);
    let [low, high] = ["outlet_low", "outlet_high"].map(at);
    let middle = (low + high) / 2.0;

    // Chevron.
    let (yields, products) = chevron(middle, 1.0);
    let gas = products.gas(GRAMS);
    let liquid: Elements = std::array::from_fn(|i| products.naphtha[i] + products.gas_oil[i]);
    for (name, weight, elements) in [
        ("coke", yields.coke, &products.coke),
        ("gas", yields.gas, &gas),
        ("liquid", yields.naphtha + yields.gas_oil, &liquid),
    ] {
        put("chevron", name, weight);
        for i in 0..4 {
            put(
                "chevron",
                &format!("{name}_{}", NAMES[i]),
                100.0 * elements[i] / weight,
            );
        }
    }
    let foretold = in_liquids(&products);
    let scale = 100.0 / plant("coker/tulsa-fluid-3", "total");
    let fed = plant("coker/tulsa-fluid-3", "hydrogen");
    put("chevron", "foretold", foretold);
    put("chevron", "foretold_low", in_liquids(&chevron(low, 1.0).1));
    put(
        "chevron",
        "foretold_high",
        in_liquids(&chevron(high, 1.0).1),
    );
    put(
        "chevron",
        "foretold_to_100",
        in_liquids(&chevron(middle, scale).1),
    );
    let charts = measured();
    for (case, quantity, value) in &charts.numbers {
        put(case, quantity, *value);
    }

    // The patent's four runs.
    let (mut misses, mut ratios) = (Vec::new(), Vec::new());
    for run in PATENT {
        let case = format!("coker/us-6673234-{run}");
        let short = format!("patent-{run}");
        let (measured, unit, products) = patent(run);
        misses.push(unit - measured);
        ratios.push(measured / plant(&case, "hydrogen"));
        put(&short, "measured", measured);
        put(&short, "unit", unit);
        let gas = products.gas(GRAMS);
        put(&short, "gas_H", 100.0 * gas[1] / gas.iter().sum::<f64>());
        let residue = plant(&case, "carbon_residue");
        if residue >= VOLK_2002_CCR_WT_PCT[0] {
            let outlet = 1.8 * plant(&case, "outlet") + 32.0;
            let psig = plant(&case, "drum_pressure") * 10.0 / BAR_PER_PSI;
            let own = divide(feed(&case, 1.0), &law(residue, outlet, psig), GRAMS).unwrap();
            put(&short, "unit_own_yields", in_liquids(&own));
        }
    }
    let ratio = mean(ratios);
    put("patent", "miss", mean(misses.iter().map(|m| m * m)).sqrt());
    put("patent", "ratio", ratio);
    let [naphtha, behind, sulfur] = two_liquids();
    put("patent", "naphtha_gravity", thousandths(naphtha));
    put("patent", "behind_gravity", thousandths(behind));
    put("patent", "naphtha_sulfur", thousandths(sulfur));
    put("chevron", "rival_feed", fed);
    put("chevron", "rival_copy", ratio * fed);
    put("chevron", "rival_copy_to_100", ratio * fed * scale);
    for (name, value) in [
        ("foretold", foretold),
        ("rival_feed", fed),
        ("rival_copy", ratio * fed),
    ] {
        put("miss", name, value - charts.hydrogen);
    }

    // Leona, as the network runs it.
    let (basis, towers, run) = settled();
    let fed = tonnes(basis, &towers.runs[1].output.outlets[4]);
    put(
        "leona",
        "carbon_residue",
        towers.coker.operation().carbon_residue,
    );
    put("leona", "shift", run.products.shift);
    // Megajoules per kilogram.
    let duty = run.output.heat_into_unit_j as f64 / 1e9 / fed;
    put("leona", "duty", duty);
    for (name, stream) in PRODUCTS.into_iter().zip(&run.output.outlets) {
        put("leona", name, 100.0 * tonnes(basis, stream) / fed);
        let metals: &[usize] = if name == "coke" { &[5, 6] } else { &[] };
        for &i in [0, 1, 2, 3].iter().chain(metals) {
            let there = site::percent(basis, stream, NUMBERS[i], GRAMS[i]);
            put("leona", &format!("{name}_{}", NAMES[i]), there);
        }
    }
    all
}

fn thousandths(value: f64) -> f64 {
    (value * 1e3).round() / 1e3
}

/// Densities of the patent's gasoline and of all liquid behind it, and the gasoline's sulfur as a part of theirs, averaged over the four runs.
fn two_liquids() -> [f64; 3] {
    let each = PATENT.map(|run| {
        let case = format!("coker/us-6673234-{run}");
        let of = |quantity: &str| plant(&case, quantity);
        let behind = ["diesel", "gas_oil"].map(|cut| {
            let weight = of(cut);
            let volume = weight / of(&format!("{cut}_density"));
            [weight, volume, weight * of(&format!("{cut}_sulfur"))]
        });
        let [weight, volume, sulfur] = [0, 1, 2].map(|i| behind[0][i] + behind[1][i]);
        [
            of("gasoline_density"),
            weight / volume,
            of("gasoline_sulfur") * weight / sulfur,
        ]
    });
    [0, 1, 2].map(|i| mean(each.iter().map(|run| run[i])))
}

#[test]
fn a_second_calculation_finds_the_same() {
    let ours = ours();
    let measured = |case: &str, quantity: &str| match (case, quantity) {
        ("chevron", "liquid_H" | "foretold" | "rival_feed" | "rival_copy") => {
            Some(ours[&("chevron".into(), "measured".into())])
        }
        (_, "unit" | "unit_own_yields") => Some(ours[&(case.into(), "measured".into())]),
        _ => None,
    };
    let (mut count, mut worst) = (0, 0.0_f64);
    for line in SECOND.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [case, quantity, there] = cells[..] else {
            panic!("{line}");
        };
        if ONLY_THERE.contains(&quantity) {
            println!("also second_calculation {case} {quantity} {there} wt% of hydrogen");
            continue;
        }
        let there: f64 = there.parse().unwrap();
        let here = ours[&(case.to_owned(), quantity.to_owned())];
        let seen = measured(case, quantity).map_or("-".to_owned(), |m| format!("{m:.6}"));
        println!("number {case} {quantity} {here:.6} {seen} {there:.6} {APART}");
        let apart = (here - there).abs();
        assert!(apart <= APART, "{case} {quantity}: {here} and {there}");
        worst = worst.max(apart);
        count += 1;
    }
    assert_eq!(count, ours.len());
    println!(
        "verdict second_calculation holds: {count} numbers, at most {worst:.1e} apart; allowed {APART}"
    );
}

/// Judgment 1, blind.
#[test]
fn chevrons_liquids_hold_more_hydrogen_than_was_foretold() {
    let ours = ours();
    let of = |quantity: &str| ours[&("chevron".to_owned(), quantity.to_owned())];
    let (foretold, measured) = (of("foretold"), of("measured"));
    let miss = foretold - measured;
    println!(
        "verdict chevron fails: {foretold:.2} wt% of hydrogen in the liquids foretold, {measured:.2} by their densities, {miss:+.2}; allowed {ALLOWED}"
    );
    assert!(miss < -ALLOWED);
    println!(
        "also chevron_to_100 with the feed's analysis brought to 100: {:.2}, and the copy {:.2}",
        of("foretold_to_100"),
        of("rival_copy_to_100")
    );
    println!(
        "also chevron_coke {:.1} wt% of carbon in the unit's coke, {:.1} measured",
        of("coke_C"),
        mean(COKES.lines().filter_map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let of_chevron = cells[1..3] == ["chevron", "coke"] && cells[4] == "carbon";
            of_chevron.then(|| cells[5].parse().unwrap())
        }))
    );
}

/// Judgment 2, not blind.
#[test]
fn so_do_the_liquids_of_four_runs_in_another_pilot_plant() {
    let ours = ours();
    let runs = PATENT.map(|run| {
        let of = |quantity: &str| ours[&(format!("patent-{run}"), quantity.to_owned())];
        assert!(of("unit") < of("measured"), "{run}");
        format!("{:.2} for {:.2}", of("unit"), of("measured"))
    });
    let miss = ours[&("patent".to_owned(), "miss".to_owned())];
    println!(
        "verdict patent fails: {}, {miss:.2} wt% together; allowed {ALLOWED}. Not blind",
        runs.join(", ")
    );
    assert!(miss > ALLOWED);
}

/// Judgment 3.
#[test]
fn a_copy_of_the_patent_knows_chevron_better() {
    let ours = ours();
    let miss = |name: &str| ours[&("miss".to_owned(), name.to_owned())];
    let [unit, feed, copy] = ["foretold", "rival_feed", "rival_copy"].map(miss);
    println!(
        "verdict rivals fails: the unit misses by {unit:+.2} wt%, the feed's own hydrogen by {feed:+.2}, and {:.2} times the feed's, as in the patent, by {copy:+.2}",
        ours[&("patent".to_owned(), "ratio".to_owned())]
    );
    assert!(unit.abs() < feed.abs() && copy.abs() < unit.abs());
}

fn atoms(basis: &Basis, stream: &ProcessStream) -> ([i128; 119], i128) {
    let held = stream.inventory.elements(&basis.layout).unwrap();
    (held.atoms_nmol, held.ash_ug)
}

fn joules(basis: &Basis, stream: &ProcessStream) -> i128 {
    i128::from(stream.flow_enthalpy_on(basis.caloric.reference()).unwrap())
}

fn operation(carbon_residue: f64) -> CokerOperation {
    CokerOperation {
        carbon_residue,
        ..*settled().1.coker.operation()
    }
}

fn kernel(basis: &Basis, makes: Makes, carbon_residue: f64) -> Result<CokerKernel<'_>, ModelError> {
    let (weights, caloric) = (&basis.weights, &basis.caloric);
    let card = basis.card("coker:l1");
    let o = operation(carbon_residue);
    CokerKernel::new(&card, &basis.layout, makes, o, weights, caloric)
}

/// An hour of a residue with these elements, as Leona's last cut.
fn residue(basis: &Basis, kilograms: f64, elements: Elements, ash_ug: i64) -> ProcessStream {
    let amount = match crudes::attributed(kilograms, elements) {
        MaterialAmount::Attributed { bulk_umol, .. } => {
            MaterialAmount::Attributed { bulk_umol, ash_ug }
        }
        other => other,
    };
    let rows = [(heavy(*crudes::HEAVY.end()), amount)];
    let inventory = StreamInventory::new(&basis.layout, rows, []).unwrap();
    basis.stream(inventory, 311.0, 1e5, CaloricPhase::Liquid)
}

/// Judgment 4. The refinery with its new unit is closed by `tests/crude_refinery.rs`.
#[test]
fn every_atom_and_every_joule_is_accounted_for() {
    let (basis, towers, run) = settled();
    let chevron = feed("coker/tulsa-fluid-3", 1.0);
    let other = residue(basis, 1e5, chevron, 0);
    let unit = kernel(basis, site::makes(), 20.25).unwrap();
    let inlets = [other.clone()];
    let second = unit
        .evaluate_with_report(&basis.layout, &inlets, &[])
        .unwrap();
    for (name, feed, run) in [
        ("leona", &towers.runs[1].output.outlets[4], run),
        ("chevron", &other, &second),
    ] {
        let (fed, ash) = atoms(basis, feed);
        let each: Vec<_> = run.output.outlets.iter().map(|s| atoms(basis, s)).collect();
        for z in 0..fed.len() {
            let left: i128 = each.iter().map(|product| product.0[z]).sum();
            assert_eq!(left, fed[z], "{name}: element {z}");
        }
        // Coke takes all metals.
        for z in &NUMBERS[5..] {
            assert_eq!(each[0].0[*z], fed[*z]);
        }
        assert!(ash == 0 && each.iter().all(|product| product.1 == 0));
        let carried: i128 = run.output.outlets.iter().map(|s| joules(basis, s)).sum();
        let heat = i128::from(run.output.heat_into_unit_j);
        assert_eq!(joules(basis, feed) + heat, carried, "{name}");
        // The network replays each reaction and looks at each account of each stream.
        let MolecularModel::AttributedReactions { card, extents } =
            unit.molecular_model(&run.output)
        else {
            panic!("a coker cracks");
        };
        let of = |streams: &[ProcessStream]| -> Vec<StreamInventory> {
            streams.iter().map(|s| s.inventory.clone()).collect()
        };
        let (inflows, outflows) = (of(std::slice::from_ref(feed)), of(&run.output.outlets));
        let step = StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
            holdup_before: &[],
            holdup_after: &[],
            sinks: &[],
        };
        card.audit_materials(&basis.layout, &step, extents).unwrap();
        let mut wrong = extents.to_vec();
        wrong[0].1.0 += 1;
        assert!(card.audit_materials(&basis.layout, &step, &wrong).is_err());
        // Whole micromoles are all that the network's kernel adds to the division.
        for (stream, kilograms) in [
            (&run.output.outlets[0], &run.products.coke),
            (&run.output.outlets[2], &run.products.naphtha),
            (&run.output.outlets[3], &run.products.gas_oil),
        ] {
            let there: f64 = kilograms.iter().sum();
            assert!((tonnes(basis, stream) * 1e3 - there).abs() < 1e-3 * there);
        }
    }
    println!(
        "verdict books holds: Leona's residue and Chevron's give up every atom and every joule"
    );
}

#[test]
fn what_no_coker_was_measured_on_is_refused() {
    let (basis, ..) = settled();
    let outside = |result: Result<CokerKernel<'_>, ModelError>| match result {
        Err(error @ ModelError::OutsideRange { .. }) => assert_eq!(error.refusal_code(), Some(106)),
        Err(other) => panic!("{other}"),
        Ok(_) => panic!("it should have been refused"),
    };
    for residue in [15.9, 29.1, f64::NAN] {
        outside(kernel(basis, site::makes(), residue));
    }
    let build = |change: fn(&mut CokerOperation)| {
        let mut o = operation(20.0);
        change(&mut o);
        let card = basis.card("coker:l1");
        let layout = &basis.layout;
        CokerKernel::new(
            &card,
            layout,
            site::makes(),
            o,
            &basis.weights,
            &basis.caloric,
        )
    };
    outside(build(|o| o.outlet_k = 700.0));
    outside(build(|o| o.drum_barg = 9.0));
    let wrong = build(|o| o.cooled_k = -1.0).err();
    assert_eq!(wrong, Some(ModelError::InvalidOperation));

    let good = feed("coker/tulsa-fluid-3", 1.0);
    let run = |makes: Makes, feed: ProcessStream| {
        let unit = kernel(basis, makes, 20.25);
        let all = unit.and_then(|unit| unit.evaluate_with_report(&basis.layout, &[feed], &[]));
        all.err()
    };
    assert_eq!(run(site::makes(), residue(basis, 1e5, good, 0)), None);
    // Oxygen, whose way was measured nowhere: in the oil, and as water.
    let mut oxygen = good;
    oxygen[0] -= 1.0;
    oxygen[4] += 1.0;
    let wet = basis.molecules([(WATER, 1.0)]);
    let wet = basis.stream(wet, 311.0, 1e5, CaloricPhase::Liquid);
    for feed in [residue(basis, 1e5, oxygen, 0), wet] {
        let refused = run(site::makes(), feed);
        assert!(
            matches!(refused, Some(ModelError::OutsideRange { .. })),
            "{refused:?}"
        );
    }
    // Ash, which the network lets stay with its component only.
    let refused = run(site::makes(), residue(basis, 1e5, good, 1));
    let cut = heavy(*crudes::HEAVY.end());
    assert_eq!(refused, Some(ModelError::UncharacterizedComponent(cut)));
    // Too little hydrogen for coke and gas alone.
    let dry = [97.0, 1.0, 1.5, 0.5, 0.0, 0.0, 0.0];
    let refused = run(site::makes(), residue(basis, 1e5, dry, 0));
    assert!(
        matches!(refused, Some(ModelError::OutsideRange { .. })),
        "{refused:?}"
    );
    // Another molecule or an oil where the unit counts with propylene.
    let mut makes = site::makes();
    makes.gases[7] = makes.gases[3];
    let refused = run(makes, residue(basis, 1e5, good, 0));
    assert_eq!(refused, Some(ModelError::WrongFormula(makes.gases[3])));
    makes.gases[7] = makes.coke;
    let refused = run(makes, residue(basis, 1e5, good, 0));
    assert_eq!(
        refused,
        Some(ModelError::UncharacterizedComponent(makes.coke))
    );

    let negative = divide([-1.0; 7], &law(20.0, 915.0, 15.0), GRAMS).err();
    assert_eq!(negative.and_then(|error| error.refusal_code()), Some(106));
}

/// A number of the second calculation of RC-33.56.
fn eight(case: &str, quantity: &str) -> f64 {
    let row = EIGHT.lines().find_map(|line| {
        let mut cells = line.split('\t');
        let here = cells.next() == Some(case) && cells.next() == Some(quantity);
        here.then(|| cells.next().unwrap().parse().unwrap())
    });
    row.unwrap_or_else(|| panic!("{case} {quantity}"))
}

#[test]
fn the_library_holds_the_measured_averages() {
    let hundredths = |value: f64| (value * 1e2).round() / 1e2;
    let groups = [
        "hydrogen",
        "methane",
        "ethane",
        "propane",
        "c4",
        "c5",
        "c6_and_more",
        "olefins",
    ];
    for (gas, group) in GASES.iter().zip(groups) {
        let there = eight("average", &format!("gas_{group}_filled"));
        assert_eq!(gas.percent, hundredths(there), "{group}");
    }
    let [naphtha, behind, sulfur] = two_liquids().map(thousandths);
    assert_eq!((GRAVITY, NAPHTHA_SULFUR), ([naphtha, behind], sulfur));
}

/// What the bead wants told and does not judge.
#[test]
fn what_the_coker_makes_of_leona() {
    let (basis, towers, run) = settled();
    let feed = &towers.runs[1].output.outlets[4];
    let fed = tonnes(basis, feed);
    for (name, stream) in PRODUCTS.into_iter().zip(&run.output.outlets) {
        let of = |i: usize| site::percent(basis, stream, NUMBERS[i], GRAMS[i]);
        println!(
            "also {name} {:.2} t/h, {:.2} wt% of the residue: carbon {:.2}, hydrogen {:.2}, sulfur {:.3}, nitrogen {:.3} wt%, vanadium {:.0} ppm",
            tonnes(basis, stream),
            100.0 * tonnes(basis, stream) / fed,
            of(0),
            of(1),
            of(2),
            of(3),
            1e4 * of(6),
        );
    }
    println!(
        "also liquids {:.2} wt% of hydrogen, {:+.2} beside oils of their densities",
        in_liquids(&run.products),
        run.products.shift
    );
    println!(
        "also duty {:.2} MW to coke {fed:.1} t/h and to cool what comes of it, {:.0} kJ/kg",
        run.output.heat_into_unit_j as f64 / 3.6e9,
        run.output.heat_into_unit_j as f64 / 1e6 / fed
    );

    // The older kernel on the same feed.
    let operation = towers.coker.operation();
    let held = atoms(basis, feed).0;
    let input = CokerStepInput {
        feed_kg_s: fed / 3.6,
        ccr_wt_pct: operation.carbon_residue,
        fot_k: operation.outlet_k,
        drum_pressure_barg: operation.drum_barg,
        recycle_frac: 0.0,
        drum_pairs: 2,
        fill_hours: 16,
        step_seconds: 3600.0,
        feed_c_umol: held[6] / 1000,
        feed_h_umol: held[1] / 1000,
        feed_s_umol: held[16] / 1000,
        feed_n_umol: held[7] / 1000,
    };
    let old = DelayedCokerL1Card::default().solve(&input).unwrap();
    let weigh = |e: forl_unitops::coker::CokerElementsUmol| {
        let each = [(e.c, 0), (e.h, 1), (e.s, 2), (e.n, 3)];
        each.map(|(umol, i)| umol as f64 / 1e12 * GRAMS[i])
    };
    for (name, elements) in [
        ("coke", old.coke_lump),
        ("gas", old.gas),
        ("naphtha", old.naphtha),
        ("gas_oil", old.gas_oil),
    ] {
        let elements = weigh(elements);
        let whole: f64 = elements.iter().sum();
        println!(
            "also older_kernel {name} {whole:.2} t/h: hydrogen {:.2}, sulfur {:.3} wt%",
            100.0 * elements[1] / whole,
            100.0 * elements[2] / whole
        );
    }
}
