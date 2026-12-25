//! The gas plant inside FORL's own refinery (RC-33.68): what the cracker and the coker make, parted into dry gas, LPG and gasoline.
//!
//! `tests/gas_plant.rs` judges the towers against a plant in China. Here they stand behind FORL's cracker and coker, with oils that boil like those of the
//! plant whose products the cracker copies. This test holds the unit to its own limits and its books, and compares every stage with a second calculation,
//! `scripts/plant/gas_plant_unit_reference.py`. Lines that begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_gas_plant_unit.sh`, and
//! the lines that begin with `feed` are the first rows of the table that the second calculation reads.

#[allow(dead_code)]
#[path = "../examples/crude_refinery.rs"]
mod site;

use forl_flowsheet::gas_plant::kernel::{GasPlantKernel, GasPlantRun, WashDuty};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, MaterialAmount, ProcessStream, StreamInventory,
};
use forl_flowsheet::staged::Settled;
use site::refinery::{Basis, joints, plant::plant};
use site::{Whole, ZERO_K};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/gas_plant_unit_reference.tsv");
const CASE: &str = "gas-plant/sun-2023";
const PRODUCTS: [&str; 4] = ["dry gas", "LPG", "gasoline", "cycle oils"];
/// The unit's inlets, and the stream of the refinery that comes to each.
const FEEDS: [&str; 4] = ["CRACKER.0", "COKER.1", "CRACKER.1", "CRACKER.2"];
/// What the rule allows between the two calculations: K, and parts of a flow or a heat.
const ALLOWED: [f64; 2] = [0.01, 1e-4];

struct Hour {
    whole: Whole<'static>,
    inlets: Vec<ProcessStream>,
    done: GasPlantRun,
}

static BASIS: LazyLock<Basis> = LazyLock::new(site::basis);
static HOUR: LazyLock<Hour> = LazyLock::new(|| {
    let whole = site::run(&BASIS).expect("the refinery settles");
    let inlets = whole.inlets("GASPLANT");
    let done = site::parted(&BASIS, &whole);
    Hour {
        whole,
        inlets,
        done,
    }
});

fn kernel() -> &'static GasPlantKernel<'static> {
    HOUR.whole.front.gas_plant.inner()
}

/// Each gas and each oil that the plant knows, by name.
fn components() -> Vec<(ComponentIx, &'static str)> {
    let gases = site::gas_plant::gases();
    let mut all: Vec<_> = gases.iter().map(|(ix, parts)| (*ix, parts[0].0)).collect();
    let [light, heavy] = site::gas_plant::oils().unwrap().map(|oil| oil.0);
    all.extend([(light, "gasoline"), (heavy, "cycle oils")]);
    all
}

/// mol of a gas or kg of an oil in a stream, and the unit of it.
fn amount(stream: &ProcessStream, ix: ComponentIx) -> (f64, &'static str) {
    match stream.inventory.rows().get(&ix) {
        Some(MaterialAmount::Attributed { .. }) => {
            let masses = stream
                .inventory
                .cut_masses_fg(&BASIS.layout, &BASIS.weights);
            (masses.unwrap()[&ix] as f64 / 1e18, "kg/h")
        }
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            (*umol as f64 / 1e6 + f64::from(*carry_nmol) / 1e9, "mol/h")
        }
        None => (0.0, "mol/h"),
    }
}

fn weighs(moles: &[f64]) -> f64 {
    let each = moles.iter().zip(kernel().oils().kg_mol());
    each.map(|(n, kg)| n * kg).sum::<f64>() / 1e3
}

fn towers(done: &GasPlantRun) -> [(&'static str, &Settled); 4] {
    let run = &done.run;
    [
        ("absorber", &run.absorber),
        ("reabsorber", &done.washed),
        ("desorber", &run.desorber),
        ("stabilizer", &run.stabilizer),
    ]
}

/// Every number of the table that the second calculation makes, from FORL.
fn numbers() -> BTreeMap<(String, String), f64> {
    let (done, megawatt) = (&HOUR.done, 3.6e9);
    let mut all = BTreeMap::new();
    let mut tell = |place: &str, quantity: &str, value: f64| {
        let twice = all.insert((place.to_owned(), quantity.to_owned()), value);
        assert_eq!(twice, None);
    };
    for (name, tower) in towers(done) {
        for (i, kelvin) in tower.kelvin.iter().enumerate() {
            let place = format!("{name}.{}", i + 1);
            tell(&place, "temperature", kelvin - ZERO_K);
            tell(&place, "liquid_flow", weighs(&tower.liquid[i]));
            tell(&place, "vapor_flow", weighs(&tower.vapor[i]));
        }
    }
    let (run, drum) = (&done.run, &done.run.drum);
    let meets: f64 = run.drum_mol_s.iter().sum();
    let phase = |shares: &[f64], part: f64| weighs(shares) * part * meets;
    tell("drum", "gas_flow", phase(&drum.vapor_shares, drum.vapor));
    let rest = 1.0 - drum.vapor;
    tell("drum", "liquid_flow", phase(&drum.liquid_shares, rest));
    for (name, stream) in PRODUCTS.iter().zip(&done.output.outlets) {
        for (ix, substance) in components() {
            tell(name, substance, amount(stream, ix).0);
        }
    }
    let ends = |tower: &Settled| {
        let last = tower.given_w.len() - 1;
        [tower.given_w[0], tower.given_w[last]].map(|w| w / megawatt)
    };
    tell("desorber reboiler", "heat", ends(&run.desorber)[1]);
    let [condenser, reboiler] = ends(&run.stabilizer);
    tell("stabilizer reboiler", "heat", reboiler);
    tell("condenser", "heat", condenser);
    for (i, watts) in run.absorber.cooled_w.iter().enumerate() {
        let place = format!("side cooler {}", i + 1);
        tell(&place, "heat", -watts / megawatt);
    }
    let heat = done.output.heat_into_unit_j as f64;
    tell("whole plant", "heat", heat / megawatt);
    tell("stabilizer", "feed_temperature", run.feed_k - ZERO_K);
    tell("stabilizer", "reflux", run.stabilizer.open[0]);
    tell("gasoline", "goes_round", weighs(&run.returns_mol_s));
    tell("cycle oils", "washes", weighs(&done.oil_mol));
    all
}

/// The gap between two temperatures counts in K. One between two flows is a part of what comes to the unit of the same thing, and one between two heats a
/// part of the larger reboiler's.
#[test]
fn a_second_calculation_finds_the_same_gas_plant() {
    let mut came: BTreeMap<&str, f64> = BTreeMap::new();
    let mut fed = Vec::new();
    for (place, stream) in FEEDS.iter().zip(&HOUR.inlets) {
        for (ix, name) in components() {
            let (value, unit) = amount(stream, ix);
            if value > 0.0 {
                println!("feed\t{place}\t{name}\t{unit}\t{value}");
                *came.entry(name).or_default() += value;
                fed.push((*place, name, value));
            }
        }
    }
    let rows: Vec<[&str; 5]> = SECOND
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            cells.try_into().expect("five cells")
        })
        .collect();
    let (given, made): (Vec<&[&str; 5]>, Vec<&[&str; 5]>) =
        rows.iter().partition(|row| row[0] == "feed");
    assert_eq!(given.len(), fed.len());
    for ([_, place, name, _, value], here) in given.iter().zip(&fed) {
        let there: f64 = value.parse().unwrap();
        assert_eq!((*place, *name), (here.0, here.1));
        assert!((here.2 / there - 1.0).abs() < 1e-9, "{place} {name}");
    }

    let found = numbers();
    assert_eq!(made.len(), found.len());
    let all: f64 = HOUR
        .inlets
        .iter()
        .map(|stream| site::tonnes(&BASIS, stream))
        .sum();
    let heat = found[&("stabilizer reboiler".to_owned(), "heat".to_owned())];
    let mut worst = [(0.0, String::new()), (0.0, String::new())];
    for [_, place, quantity, unit, value] in made {
        let here = found[&(place.to_string(), quantity.to_string())];
        let gap = (here - value.parse::<f64>().unwrap()).abs();
        let (kind, gap) = match *unit {
            "degC" => (0, gap),
            "mol/h" | "kg/h" => (1, gap / came[quantity]),
            "MW" => (1, gap / heat),
            "t/h" => (1, gap / all),
            _ => (1, gap / here),
        };
        if gap >= worst[kind].0 {
            worst[kind] = (gap, format!("{place} {quantity}"));
        }
    }
    let [(kelvin, warmest), (part, widest)] = worst;
    let holds = kelvin <= ALLOWED[0] && part <= ALLOWED[1];
    println!("number second_calculation_k {kelvin:.3e} at {warmest}");
    println!("number second_calculation_parts {part:.3e} at {widest}");
    println!(
        "verdict second_calculation {} {} numbers",
        if holds { "holds" } else { "fails" },
        found.len()
    );
    assert!(holds);
}

/// The four limits that the plant in China sets for its products, and what the limits do not say.
#[test]
fn every_product_holds_as_much_of_the_others_as_its_limit_allows() {
    let run = &HOUR.done.run;
    let names: Vec<_> = components().iter().map(|c| c.1).collect();
    let three_and_four = [
        "propane",
        "n-butane",
        "propylene",
        "isobutane",
        "isobutene",
        "cis-2-butene",
        "trans-2-butene",
    ];
    let one_and_two = ["methane", "ethane", "ethylene"];
    let heavier = ["n-pentane", "n-hexane", "1-pentene"];
    let share = |moles: &[f64], of: &[&str], cuts: bool| {
        let here = |(i, _): &(usize, &f64)| match names[..names.len() - 2].get(*i) {
            Some(name) => of.contains(name),
            None => cuts,
        };
        let part: f64 = moles.iter().enumerate().filter(here).map(|m| m.1).sum();
        100.0 * part / moles.iter().sum::<f64>()
    };
    let limit = |quantity: &str| plant(CASE, quantity);
    for (what, found, limit) in [
        (
            "middle_in_the_absorbers_gas",
            share(&run.gas, &three_and_four, false),
            limit("absorber_middle_limit"),
        ),
        (
            "light_in_the_desorbers_liquid",
            share(run.desorber.bottoms(), &one_and_two, false),
            limit("desorber_light_limit"),
        ),
        (
            "heavy_in_the_lpg",
            share(&run.lpg, &heavier, true),
            limit("stabilizer_heavy_limit"),
        ),
        (
            "middle_in_the_gasoline",
            share(&run.gasoline, &three_and_four, false),
            limit("stabilizer_middle_limit"),
        ),
    ] {
        println!("number {what} {found:.9} mol% where {limit} are set");
        assert!((found / limit - 1.0).abs() < 1e-6, "{what}");
    }
    println!("verdict limits holds");
}

#[test]
fn what_comes_to_the_gas_plant_leaves_it_to_the_last_molecule() {
    let (layout, done) = (&BASIS.layout, &HOUR.done);
    let whole = |streams: &[ProcessStream]| {
        let each: Vec<_> = streams.iter().map(|s| s.inventory.clone()).collect();
        StreamInventory::mix(layout, &each).unwrap()
    };
    let [came, left] = [&HOUR.inlets, &done.output.outlets].map(|s| whole(s));
    let some = |inventory: &StreamInventory| -> BTreeMap<_, _> {
        let rows = inventory.rows().iter();
        rows.filter(|(ix, _)| amount_is_there(inventory, **ix))
            .map(|(ix, amount)| (*ix, format!("{amount:?}")))
            .collect()
    };
    assert_eq!(some(&came), some(&left));
    let reference = BASIS.caloric.reference();
    let joules = |streams: &[ProcessStream]| -> i128 {
        let each = streams
            .iter()
            .map(|s| s.flow_enthalpy_on(reference).unwrap());
        each.map(i128::from).sum()
    };
    let heat = joules(&done.output.outlets) - joules(&HOUR.inlets);
    assert_eq!(heat, i128::from(done.output.heat_into_unit_j));

    // The wash oil may go out with the dry gas and by itself, and nothing but oil goes out with it.
    let [light, heavy] = site::gas_plant::oils().unwrap().map(|oil| oil.0);
    let of = |i: usize, ix| amount(&done.output.outlets[i], ix).0;
    assert!(of(0, heavy) > 0.0 && of(1, heavy) == 0.0 && of(2, heavy) == 0.0);
    assert!(of(0, light) > 0.0 && of(3, light) == 0.0);
    for (ix, name) in components() {
        assert!(ix == heavy || of(3, ix) == 0.0, "{name}");
    }
    println!("number wash_oil_in_the_dry_gas {:.3} kg/h", of(0, heavy));
    println!("verdict books hold every molecule, heat to 0 J");
}

fn amount_is_there(inventory: &StreamInventory, ix: ComponentIx) -> bool {
    match inventory.rows()[&ix] {
        MaterialAmount::Species { umol, carry_nmol } => (umol, carry_nmol) != (0, 0),
        MaterialAmount::Attributed { bulk_umol, ash_ug } => (bulk_umol, ash_ug) != ([0; 7], 0),
    }
}

/// As cool as the refinery hands everything on: the first two inlets are gases, the others oils.
fn handed_on(inlet: usize, inventory: StreamInventory) -> ProcessStream {
    let phase = if inlet < 2 {
        CaloricPhase::Vapor
    } else {
        CaloricPhase::Liquid
    };
    BASIS.stream(inventory, joints::COOLED_K, 1e6, phase)
}

#[test]
fn three_hours_in_one_make_three_times_the_products_at_the_same_temperatures() {
    let thrice = |(i, stream): (usize, &ProcessStream)| {
        let many = [(); 3].map(|()| stream.inventory.clone());
        handed_on(i, StreamInventory::mix(&BASIS.layout, &many).unwrap())
    };
    let inlets: Vec<_> = HOUR.inlets.iter().enumerate().map(thrice).collect();
    let three = kernel().evaluate_with_report(&BASIS.layout, &inlets, &[]);
    let three = three.unwrap();
    let mut worst = [0.0_f64; 2];
    for ((_, one), (_, all)) in towers(&HOUR.done).into_iter().zip(towers(&three)) {
        for (a, b) in one.kelvin.iter().zip(&all.kelvin) {
            worst[0] = worst[0].max((a - b).abs());
        }
    }
    for (one, all) in HOUR.done.output.outlets.iter().zip(&three.output.outlets) {
        for (ix, _) in components() {
            let (one, all) = (amount(one, ix).0, amount(all, ix).0);
            let came: f64 = HOUR.inlets.iter().map(|s| amount(s, ix).0).sum();
            worst[1] = worst[1].max((all / 3.0 - one).abs() / came);
        }
    }
    let [one, all] = [&HOUR.done, &three].map(|done| done.output.heat_into_unit_j as f64);
    let heat = (all / 3.0 / one - 1.0).abs();
    println!("number three_hours_k {:.2e}", worst[0]);
    println!("number three_hours_parts {:.2e}", worst[1]);
    println!("number three_hours_heat {heat:.2e}");
    assert!(
        worst[0] < 1e-4 && worst[1] < 1e-6 && heat < 1e-5,
        "{worst:?} {heat}"
    );
}

#[test]
fn what_the_unit_cannot_do_is_refused() {
    let (layout, kernel) = (&BASIS.layout, kernel());
    let refused = |inlets: &[ProcessStream]| {
        let error = kernel.evaluate_with_report(layout, inlets, &[]);
        let error = error.map(|_| ()).unwrap_err();
        (error.refusal_code(), error)
    };
    let [cracked, coked, gasoline, cycle] = &HOUR.inlets[..] else {
        panic!("four inlets");
    };

    // The oils in each other's place.
    let swapped = [cracked, coked, cycle, gasoline].map(Clone::clone);
    assert_eq!(refused(&swapped), (Some(902), ModelError::InvalidOperation));

    // A twenty-fifth of the cycle oil is not enough for the gas.
    let rows = cycle.inventory.rows().iter();
    let little = rows.map(|(ix, amount)| match *amount {
        MaterialAmount::Attributed { bulk_umol, ash_ug } => {
            let bulk_umol = bulk_umol.map(|umol| umol / 25);
            (*ix, MaterialAmount::Attributed { bulk_umol, ash_ug })
        }
        other => (*ix, other),
    });
    let little: Vec<_> = little.collect();
    let little = handed_on(3, StreamInventory::new(layout, little, []).unwrap());
    let few = [cracked.clone(), coked.clone(), gasoline.clone(), little];
    let (code, error) = refused(&few);
    println!("number little wash oil is refused with {code:?}: {error}");
    assert_eq!(code, Some(106));
    assert!(matches!(error, ModelError::OutsideRange { .. }));

    // A gas of which the plant knows nothing.
    let nitrogen = handed_on(0, BASIS.molecules([(site::refinery::N2, 1.0)]));
    let strange = [nitrogen, coked.clone(), gasoline.clone(), cycle.clone()];
    let (code, error) = refused(&strange);
    println!("number nitrogen is refused with {code:?}: {error}");
    assert_eq!(code, Some(106));

    // A second absorber with one stage, or without oil.
    let new = |wash: WashDuty| {
        let mut duty = site::gas_plant::duty();
        duty.wash = wash;
        GasPlantKernel::new(
            &BASIS.card("gas-plant:l2"),
            layout,
            2,
            duty,
            &site::gas_plant::gases(),
            site::gas_plant::oils().unwrap(),
            joints::COOLED_K,
            &BASIS.weights,
            &BASIS.caloric,
        )
        .map(|_| ())
    };
    let wash = site::gas_plant::duty().wash;
    assert_eq!(new(wash), Ok(()));
    let one = WashDuty { stages: 1, ..wash };
    let dry = WashDuty {
        oil_kg_kg: 0.0,
        ..wash
    };
    for wash in [one, dry] {
        assert_eq!(new(wash), Err(ModelError::InvalidOperation));
    }
}
