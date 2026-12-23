//! RC-33.32: the shift beds, the furnace and the stack of `examples/published_refinery.rs`.
//!
//! The beds convert 98.5% of the carbon monoxide in NETL's gas, and NETL prints 97.2%. The stack is held against 18 tests at a hydrogen plant in
//! Detroit, with the hydrogen, the oxygen and the weather of each day: 54 numbers, missed by 9.5% where 10% were allowed, and by 19.9% with
//! NETL's own stack for the same hydrogen. The margin is thin. The gas flow alone is missed by 12%, and nearly always too low. All these answers
//! were known before the network had a furnace, so nothing here is a blind forecast. `scripts/plant/hydrogen_plant_reference.py` does the sums
//! without FORL. Lines that begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_hydrogen_plant.sh`.

#[allow(dead_code)]
#[path = "../examples/published_refinery.rs"]
mod refinery;

use forl_flowsheet::hydrogen_plant::{FurnaceError, FurnaceOperation, ShiftBeds};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{ProcessStream, StreamInventory};
use forl_thermo_bridge::gas::GasData;
use refinery::{
    Basis, CO2, Case, H2, H2S, N2, Outcome, SO2, Units, WATER, furnace, furnace_gas,
    furnace_operation, gas_kmol, joints, kmol, plant, plant::plant, run, shift_beds,
};
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

const SPECIES: [&str; 6] = ["CH4", "CO", "CO2", "H2", "H2O", "N2"];
const JUDGED: [&str; 3] = ["dry_flow", "water", "carbon_dioxide"];
/// Percent, the largest root mean square miss that keeps the stack at level 3.
const ALLOWED: f64 = 10.0;

type Table = BTreeMap<(String, String), f64>;

fn table(text: &str) -> Table {
    let rows = text.lines().skip(1).map(|line| {
        let cells: Vec<_> = line.split('\t').collect();
        let key = (cells[0].to_owned(), cells[1].to_owned());
        (key, cells[2].parse().expect("a number"))
    });
    rows.collect()
}

/// The second calculation of this plant.
static SECOND: LazyLock<Table> = LazyLock::new(|| {
    table(include_str!(
        "../../../tests/fixtures/plant/hydrogen_plant_reference.tsv"
    ))
});
/// That of RC-33.31, with the weather of each test and NETL's stack for its hydrogen.
static CHAIN: LazyLock<Table> = LazyLock::new(|| {
    table(include_str!(
        "../../../tests/fixtures/plant/hydrogen_stack_reference.tsv"
    ))
});

fn of(table: &Table, case: &str, quantity: &str) -> f64 {
    table[&(case.to_owned(), quantity.to_owned())]
}

fn settled() -> &'static (Basis, Outcome) {
    static SETTLED: OnceLock<(Basis, Outcome)> = OnceLock::new();
    SETTLED.get_or_init(|| {
        let basis = Basis::new();
        let outcome = run(&basis, &Units::new(&basis), &Case::default()).unwrap();
        (basis, outcome)
    })
}

/// The beds beside the second calculation: K, and shares of the gas. FrankenSim's gas data here and NASA's there.
fn beside_the_second(name: &str, feed: [f64; 6]) -> [f64; 2] {
    let beds = shift_beds().beds(feed).unwrap();
    for (i, (gas, kelvin)) in (1..).zip(&beds) {
        let theirs = of(&SECOND, name, &format!("bed.{i}:kelvin"));
        assert!((kelvin - theirs).abs() < 1.0, "{name} {i} {kelvin}");
        let all: f64 = gas.iter().sum();
        for (species, moles) in SPECIES.iter().zip(gas) {
            let theirs = of(&SECOND, name, &format!("bed.{i}:{species}"));
            let far = moles / all - theirs;
            assert!(far.abs() < 0.002, "{name} {i} {species} {far}");
        }
    }
    let last = beds[2].0;
    let [_, monoxide, .., water, _] = last;
    let dry = last.iter().sum::<f64>() - water;
    let found = [100.0 * (1.0 - monoxide / feed[1]), water / dry];
    for (what, value) in ["converted_percent", "steam_to_dry_gas"].iter().zip(found) {
        let theirs = of(&SECOND, name, what);
        println!("{name} {what}: {value:.4} here, {theirs:.4} there");
        assert!((value / theirs - 1.0).abs() < 0.005, "{name} {what}");
    }
    found
}

#[test]
fn the_beds_convert_what_netl_prints() {
    let netl = |what: &str| plant("hydrogen-plant/netl", what);
    let shares = [
        "methane",
        "carbon_monoxide",
        "carbon_dioxide",
        "hydrogen",
        "water",
        "nitrogen",
    ];
    let feed = shares.map(|gas| netl("reformed_flow") * netl(&format!("reformed_{gas}")));
    let [converted, steam] = beside_the_second("netl", feed);
    let printed = netl("shift_conversion");
    println!("verdict shift_converted {converted:.2}");
    println!("verdict shift {:.2}", (converted - printed).abs());
    assert!((converted - printed).abs() <= 2.0, "{converted}");
    assert!((steam - netl("shift_exit_steam_to_dry_gas")).abs() < 0.01);

    let (_, outcome) = settled();
    let raw = &outcome.inlets("SHIFT")[0];
    beside_the_second("network", refinery::REFORMING.map(|ix| kmol(raw, ix)));
}

/// So hot and thin that hardly any methane forms, the least Gibbs energy of all FrankenSim's species is the shift alone.
#[test]
fn a_hot_bed_ends_where_frankensims_solver_does() {
    let gas = GasData::gri30().unwrap();
    let hot = ShiftBeds {
        gas: gas.clone(),
        inlets_k: vec![1250.0],
        pascal: 1e5,
    };
    let feed = [0.0, 1.0, 0.1, 0.5, 2.0, 0.2];
    let (left, kelvin) = hot.beds(feed).unwrap()[0];
    let fed: Vec<_> = SPECIES.into_iter().zip(feed).skip(1).collect();
    let rest = gas.equilibrium(kelvin, 1e5, &fed).unwrap();
    for (species, moles) in SPECIES.iter().zip(left).skip(1) {
        let far = moles / rest.mol(species) - 1.0;
        println!("{species}: {moles} at {kelvin} K, {far:+.1e}");
        assert!(far.abs() < 2e-3, "{species}");
    }
    let warmed = |flows: &[f64; 6], kelvin: f64| {
        let parts: Vec<_> = SPECIES.into_iter().zip(*flows).skip(1).collect();
        gas.enthalpy_j(kelvin, &parts).unwrap()
    };
    let [came, went] = [warmed(&feed, 1250.0), warmed(&left, kelvin)];
    assert!((came - went).abs() < 1e-6 * went.abs(), "{came} {went}");

    // Without steam nothing can shift.
    let dry = hot.beds([0.0, 1.0, 0.1, 0.5, 0.0, 0.2]).unwrap_err();
    assert!(matches!(
        dry,
        ModelError::OutsideRange {
            variable: "steam_to_monoxide",
            ..
        }
    ));
    assert_eq!(dry.refusal_code(), Some(106));
}

/// Megajoules and moles of the furnace as it stands in the network.
#[test]
fn the_furnace_keeps_every_atom_and_joule() {
    let (basis, outcome) = settled();
    let (kernel, report) = outcome.furnace(basis);
    let inlets = outcome.inlets("FURNACE");
    let flue = outcome.outlet("FURNACE", 0);
    let atoms = |gas: &ProcessStream| gas.inventory.elements(&basis.layout).unwrap().atoms_nmol;
    let mut came = atoms(&inlets[0]).map(|_| 0);
    for gas in &inlets {
        for (sum, atoms) in came.iter_mut().zip(atoms(gas)) {
            *sum += atoms;
        }
    }
    assert_eq!(came, atoms(flue));

    assert_eq!(report.released_j, report.tubes_j + report.steam_and_walls_j);
    let ledger = |unit: &str| outcome.unit(unit).heat_into_unit_j;
    assert_eq!(i128::from(report.tubes_j), i128::from(ledger("SMR")));
    assert_eq!(
        i128::from(report.released_j),
        -i128::from(ledger("FURNACE"))
    );
    // The tubes' share of the net heat is the one that was asked for.
    let net = |gas: &ProcessStream| kernel.net_heat(&basis.layout, &gas.inventory).unwrap();
    let fired: f64 = inlets[..3].iter().map(net).sum();
    assert!((report.tubes_j as f64 / fired / 0.4767 - 1.0).abs() < 1e-6);
    // All sulfur of the purge gas goes up the stack. Its sulfide burns two molecules at a time, so an odd micromole stays sulfide.
    let came = kmol(&inlets[1], H2S);
    assert!(came > 0.0 && kmol(flue, H2S) <= 1e-9);
    assert!((kmol(flue, SO2) + kmol(flue, H2S) - came).abs() < 1e-15);
}

/// The off-gas as the purifier leaves it, and a furnace that burns it alone.
fn without_purge() -> (&'static Basis, ProcessStream, u64) {
    let (basis, outcome) = settled();
    let tubes_j = outcome.unit("SMR").heat_into_unit_j as u64;
    (basis, outcome.outlet("PURIFIER", 1).clone(), tubes_j)
}

fn stream(basis: &Basis, gas: StreamInventory) -> ProcessStream {
    basis.stream(gas, joints::FIRED_K, 1e5, CaloricPhase::Vapor)
}

#[test]
fn the_furnace_refuses_what_it_cannot_do() {
    let (basis, off_gas, tubes_j) = without_purge();
    let layout = &basis.layout;
    let gases = [&off_gas.inventory, &off_gas.inventory];
    let fuel = furnace_gas(basis);
    let ask = |tubes_j: u64| furnace(basis, furnace_operation(tubes_j)).unwrap();

    // Two purifiers' off-gas is more than one plant's tubes can take.
    let error = ask(tubes_j).fill(layout, &gases, &fuel).unwrap_err();
    assert!(
        matches!(error, FurnaceError::TooMuchGas { brought_j, wanted_j } if brought_j > wanted_j)
    );
    assert_eq!(error.refusal_code(), Some(106));
    // The tubes cannot take more than the whole fire.
    let greedy = FurnaceOperation {
        tubes_share: 1.1,
        ..furnace_operation(tubes_j)
    };
    let error = furnace(basis, greedy).err();
    assert_eq!(error, Some(FurnaceError::InvalidOperation));
    assert_eq!(error.unwrap().refusal_code(), Some(110));
    // Nitrogen does not burn.
    let inert = basis.molecules([(N2, 1.0)]);
    let error = ask(3 * tubes_j).fill(layout, &gases, &inert).unwrap_err();
    assert_eq!(error, FurnaceError::MissingSpecies);
    assert_eq!(error.refusal_code(), Some(106));

    // With enough heat asked for, natural gas brings the rest.
    let kernel = ask(3 * tubes_j);
    let [gas, air] = kernel.fill(layout, &gases, &fuel).unwrap();
    let mut inlets = vec![off_gas.clone(), off_gas.clone(), stream(basis, gas)];
    let short = StreamInventory::new(layout, [], []).unwrap();
    inlets.push(stream(basis, short));
    let error = kernel
        .evaluate_with_report(layout, &inlets, &[])
        .unwrap_err();
    assert_eq!(error, FurnaceError::TooLittleAir);
    assert_eq!(error.refusal_code(), Some(106));
    inlets[3] = stream(basis, air);
    kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();

    // The same fire under tubes that want nearly all of its heat, with a stack so hot that it carries off more than is left.
    let greedy = FurnaceOperation {
        tubes_share: 0.99,
        stack_k: 600.0,
        ..furnace_operation(3 * tubes_j)
    };
    let kernel = furnace(basis, greedy).unwrap();
    let one = [&off_gas.inventory, &inert];
    let [gas, air] = kernel.fill(layout, &one, &fuel).unwrap();
    let inlets = [
        off_gas,
        stream(basis, inert),
        stream(basis, gas),
        stream(basis, air),
    ];
    let error = kernel
        .evaluate_with_report(layout, &inlets, &[])
        .unwrap_err();
    assert!(
        matches!(error, FurnaceError::TooLittleHeat { .. }),
        "{error}"
    );
    assert_eq!(error.refusal_code(), Some(111));
}

struct Test {
    case: String,
    name: String,
}

fn tests() -> Vec<Test> {
    let judged =
        |case: &str| case.starts_with("stack/hydrogen-") || case.starts_with("stack/acid-");
    let mut cases: Vec<_> = plant::figures()
        .iter()
        .filter(|f| f.quantity == "dry_flow" && judged(f.case))
        .map(|f| f.case.to_owned())
        .collect();
    cases.sort();
    let named = |case: String| {
        let short = case.strip_prefix("stack/").unwrap();
        let name = short.strip_prefix("hydrogen-").unwrap_or(short).to_owned();
        Test { case, name }
    };
    cases.into_iter().map(named).collect()
}

impl Test {
    /// What the network's furnace sends up the stack for this day's hydrogen, oxygen and weather. The hydrogen was counted at 60 °F and the gas at
    /// 68 °F.
    fn stack(&self, basis: &Basis, gases: [&ProcessStream; 2], tubes_j: u64) -> [f64; 3] {
        let operation = FurnaceOperation {
            oxygen: plant(&self.case, "oxygen") / 100.0,
            damp: of(&CHAIN, "damp", &self.name) / 100.0,
            ..furnace_operation(tubes_j)
        };
        let kernel = furnace(basis, operation).unwrap();
        let burned = gases.map(|gas| &gas.inventory);
        let [gas, air] = kernel
            .fill(&basis.layout, &burned, &furnace_gas(basis))
            .unwrap();
        let inlets = [
            gases[0].clone(),
            gases[1].clone(),
            stream(basis, gas),
            stream(basis, air),
        ];
        let run = kernel
            .evaluate_with_report(&basis.layout, &inlets, &[])
            .unwrap();
        let flue = &run.output.outlets[0];
        let (water, dioxide) = (kmol(flue, WATER), kmol(flue, CO2));
        let dry = gas_kmol(flue) - water;
        let sold = kmol(settled().1.outlet("PURIFIER", 0), H2);
        let minute = plant(&self.case, "hydrogen") * 1e6 / 1440.0;
        [
            dry / sold * minute * (68.0 + 459.67) / (60.0 + 459.67),
            100.0 * water / (dry + water),
            100.0 * dioxide / dry,
        ]
    }

    fn rows(&self, table: &Table, case: &str) -> [f64; 3] {
        JUDGED.map(|what| of(table, case, &format!("{}:{what}", self.name)))
    }
}

/// Root mean square in percent.
fn rms(misses: impl Iterator<Item = f64>) -> f64 {
    let all: Vec<_> = misses.collect();
    100.0 * (all.iter().map(|m| m * m).sum::<f64>() / all.len() as f64).sqrt()
}

#[test]
fn the_stack_is_nearer_to_detroit_than_netls() {
    let (basis, off_gas, tubes_j) = without_purge();
    let none = stream(basis, StreamInventory::new(&basis.layout, [], []).unwrap());
    let purge = settled().1.outlet("PURGE", 1);
    let tests = tests();
    assert_eq!(tests.len(), 18);
    let mut misses: [Vec<[f64; 3]>; 3] = Default::default();
    for test in &tests {
        let printed = JUDGED.map(|what| plant(&test.case, what));
        let network = test.stack(basis, [&off_gas, &none], tubes_j);
        let purged = test.stack(basis, [&off_gas, purge], tubes_j);
        let rival = test.rows(&CHAIN, "netl");
        let second = test.rows(&SECOND, "stack");
        for (i, what) in JUDGED.iter().enumerate() {
            let far = network[i] / second[i] - 1.0;
            assert!(far.abs() < 0.01, "{} {what} {far}", test.name);
            println!(
                "number {} {what} {} {:.3} {:.3} {:.3}",
                test.name, printed[i], network[i], rival[i], second[i]
            );
        }
        for (all, found) in misses.iter_mut().zip([network, rival, purged]) {
            all.push(std::array::from_fn(|i| found[i] / printed[i] - 1.0));
        }
    }
    let mut verdicts = Vec::new();
    for (name, misses) in ["network", "netl", "with_purge_gas"].iter().zip(&misses) {
        let all = rms(misses.iter().flatten().copied());
        println!("verdict {name} {all:.2}");
        for (i, what) in JUDGED.iter().enumerate() {
            println!(
                "verdict {name}:{what} {:.2}",
                rms(misses.iter().map(|m| m[i]))
            );
        }
        verdicts.push(all);
    }
    assert!(verdicts[0] <= ALLOWED && verdicts[0] < verdicts[1]);
}
