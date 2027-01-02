//! A crude tower as a unit of the network, and Leona crude in the network's components (RC-33.50).
//!
//! The rule stands on the bead since before the kernel existed. Leona's figures and a first run of the tower on it had been seen, so nothing here is a blind
//! forecast. No plant was found that prints a crude's analysis together with the composition of its tower's products: what is judged is that the kernel
//! keeps its books, that it is the library's tower, and that a second calculation finds the same.
//!
//! `scripts/plant/leona_reference.py` is that calculation. Lines that begin with `number` (place, name, FORL, second calculation) or `verdict`
//! go into the log of `scripts/e2e/rc_33_crude_network.sh`.

#[path = "../../forl-unitops/tests/crude/mod.rs"]
mod crude;
mod crudes;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;
#[path = "../../forl-unitops/tests/vacuum/mod.rs"]
mod vacuum;

use forl_flowsheet::carbon_numbers::{SpreadError, Totals, spread, spread_between};
use forl_flowsheet::crude_tower::{
    Boils, Crude, CrudeOperation, CrudeRun, CrudeTowerKernel, Known,
};
use forl_flowsheet::network::caloric::{CaloricCard, CaloricPackage, CaloricPhase, CaloricRecords};
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, DependencyRef, Digest32,
    EnergyCard, EnthalpyReferenceId, FlowEnthalpyPort, MaterialAmount, ProcessStream,
    ReferenceKind, SimDurationNs, SpeciesToken, StreamInventory, TraceAccount, UnitCardId,
    UnitCardRef,
};
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::naphtha::{LUMPS, Lump, vapor};
use forl_thermo_bridge::records::{HeatRecord, bound_in_fuel, liquid, liquid_water};
use forl_unitops::crude::cuts::heat;
use std::collections::{BTreeMap, HashMap};

const SECOND: &str = include_str!("../../../tests/fixtures/plant/leona_reference.tsv");
const HOUR: SimDurationNs = SimDurationNs(3_600_000_000_000);
/// Atomic number and grams per mole, in the order of a cut's element accounts.
const GRAMS: [(u8, f64); 5] = [
    (6, 12.011),
    (1, 1.008),
    (16, 32.06),
    (7, 14.007),
    (8, 15.999),
];
/// Nickel and vanadium, grams per mole. No unit here lets them react, so they count as the metals themselves and bring no heat of formation.
const METALS: [(u8, f64); 2] = [(28, 58.693), (23, 50.942)];
const WATER: ComponentIx = ComponentIx(21);
const COOLED_K: f64 = 311.0;
const PRODUCTS: [&str; 7] = [
    "gas",
    "naphtha",
    "kerosene",
    "light_diesel",
    "diesel",
    "gas_oil",
    "residue",
];

fn lump(which: Lump) -> ComponentIx {
    ComponentIx(LUMPS.iter().position(|l| *l == which).unwrap() as u32)
}

/// The heavy cuts follow the water.
fn heavy(number: usize) -> ComponentIx {
    ComponentIx(18 + number as u32)
}

fn name(ix: ComponentIx) -> String {
    match LUMPS.get(ix.0 as usize) {
        Some(Lump::Paraffin(n)) => format!("P{n}"),
        Some(Lump::Naphthene(n)) => format!("N{n}"),
        Some(Lump::Aromatic(n)) => format!("A{n}"),
        Some(Lump::Hydrogen) => "H2".into(),
        None => format!("cut_{}", ix.0 - 18),
    }
}

struct Basis {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

/// A layout with the lumps, water and as many cuts as there are heat records.
fn basis(cuts: Vec<HeatRecord>) -> Basis {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: Digest32::of("forl.crude-network", b"components"),
    };
    let reference =
        EnthalpyReferenceId(Digest32::of("forl.crude-network", b"elements at 298.15 K"));
    let gas = GasData::gri30().unwrap();
    let mut cards = BTreeMap::new();
    let mut slots = Vec::new();
    let mut add = |kind, kg_per_mol, liquid, vapor| {
        let ix = ComponentIx(slots.len() as u32);
        let records = CaloricRecords {
            kg_per_mol,
            liquid,
            vapor,
        };
        let card = CaloricCard::from_records(reference, records, [1e4, 1e7]).unwrap();
        cards.insert(ix, card);
        slots.push((ix, kind));
    };
    let species = |name: String, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(&name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("ideal-gas").unwrap(),
    };
    for lump in LUMPS {
        let [c, h] = lump.atoms();
        let grams = f64::from(c) * GRAMS[0].1 + f64::from(h) * GRAMS[1].1;
        let (token, atoms) = match [c, h].map(|n| n as u16) {
            [0, h] => ("H2".to_owned(), vec![(1, h)]),
            [1, h] => (format!("CH{h}"), vec![(1, h), (6, 1)]),
            [c, h] => (format!("C{c}H{h}"), vec![(1, h), (6, c)]),
        };
        let kind = species(token, atoms);
        add(
            kind,
            grams / 1e3,
            liquid(lump),
            Some(vapor(&gas, lump).unwrap()),
        );
    }
    let steam = Some(gas.record("H2O").unwrap());
    let water = species("H2O".into(), vec![(1, 2), (8, 1)]);
    add(
        water,
        (2.0 * GRAMS[1].1 + GRAMS[4].1) / 1e3,
        Some(liquid_water()),
        steam,
    );
    let first = LUMPS.len() + 1;
    let count = cuts.len();
    for (i, record) in cuts.into_iter().enumerate() {
        let kind = ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse(&format!("cut-{i}")).unwrap(),
            characterization: revision.clone(),
        };
        add(kind, 8.314_462_618, Some(record), None);
    }
    let layout = ComponentLayout::new(revision.clone(), slots).unwrap();
    let mut caloric = CaloricPackage::new(&layout, reference, cards, BTreeMap::new()).unwrap();
    for i in first..first + count {
        let mut bound = bound_in_fuel(GRAMS.map(|(_, g)| g / 1e3)).to_vec();
        bound.extend(METALS.map(|(z, _)| (z, 0.0)));
        caloric = caloric
            .with_bound_elements(&layout, ComponentIx(i as u32), &bound)
            .unwrap();
    }
    let grams = GRAMS.into_iter().chain(METALS);
    let rows: Vec<_> = grams.map(|(z, g)| (z, (g * 1e6).round() as i64)).collect();
    Basis {
        weights: AtomicWeights::new(revision.digest, &rows).unwrap(),
        layout,
        caloric,
    }
}

impl Basis {
    fn card(&self) -> EnergyCard {
        let card = UnitCardRef {
            id: UnitCardId::parse("card:crude-tower:l1:crude-network@0.1.0").unwrap(),
            digest: Digest32::of("forl.crude-network.card", b"crude-tower"),
        };
        EnergyCard::new(card, self.caloric.reference(), 0).unwrap()
    }

    /// Kilograms of a species.
    fn species(&self, ix: ComponentIx, kilograms: f64) -> (ComponentIx, MaterialAmount) {
        let (_, kind) = &self.layout.slots()[ix.0 as usize];
        let ComponentKind::DefinedSpecies { atoms, .. } = kind else {
            panic!("no species");
        };
        let grams = |z: u8| GRAMS.iter().find(|row| row.0 == z).unwrap().1;
        let molar: f64 = atoms.iter().map(|&(z, n)| f64::from(n) * grams(z)).sum();
        let umol = (kilograms * 1e9 / molar).round() as i64;
        (
            ix,
            MaterialAmount::Species {
                umol,
                carry_nmol: 0,
            },
        )
    }

    fn priced(&self, inventory: StreamInventory, kelvin: f64) -> ProcessStream {
        let phase = |ix: Option<ComponentIx>| match ix {
            // The network knows no liquid butane.
            Some(ix) if ix == lump(Lump::Paraffin(4)) => CaloricPhase::Vapor,
            _ => CaloricPhase::Liquid,
        };
        let found = self
            .caloric
            .evaluate_mixed(&self.layout, &inventory, &self.weights, kelvin, 1e5, phase)
            .unwrap();
        ProcessStream {
            enthalpy: found.enthalpy,
            inventory,
        }
    }

    fn steam(&self, kg: f64, kelvin: f64) -> ProcessStream {
        let row = self.species(WATER, kg);
        let inventory = StreamInventory::new(&self.layout, [row], []).unwrap();
        let vapor = CaloricPhase::Vapor;
        let found = self
            .caloric
            .evaluate(&self.layout, &inventory, &self.weights, kelvin, 1e5, vapor)
            .unwrap();
        ProcessStream {
            enthalpy: found.enthalpy,
            inventory,
        }
    }

    /// Kilograms of each component.
    fn kilograms(&self, inventory: &StreamInventory) -> BTreeMap<ComponentIx, f64> {
        let masses = inventory
            .cut_masses_fg(&self.layout, &self.weights)
            .unwrap();
        masses
            .into_iter()
            .map(|(ix, fg)| (ix, fg as f64 / 1e18))
            .collect()
    }
}

/// The basis with Leona's heavy cuts, and an hour of the crude.
fn leona_crude() -> (Basis, StreamInventory) {
    let assay = crudes::leona();
    let cuts = assay.cuts();
    let records = crudes::HEAVY.map(|number| {
        let cut = cuts[number];
        crudes::heat_record(cut.gravity, (cut.from_c + cut.to_c) / 2.0)
    });
    let basis = basis(records.collect());
    let rows = crudes::amounts(crudes::leona(), 1.0, lump, heavy);
    let inventory = StreamInventory::new(&basis.layout, rows, []).unwrap();
    (basis, inventory)
}

fn operation() -> CrudeOperation {
    CrudeOperation {
        tower: crudes::tower(crudes::leona()),
        cooled_k: COOLED_K,
        pascal: 1e5,
        water: WATER,
        feed_water: false,
        interval: HOUR,
    }
}

fn run(
    basis: &Basis,
    crude: Crude,
    operation: &CrudeOperation,
    oil: StreamInventory,
) -> (CrudeRun, [ProcessStream; 2]) {
    let card = basis.card();
    let kernel = CrudeTowerKernel::new(
        &card,
        crude,
        operation.clone(),
        &basis.weights,
        &basis.caloric,
    );
    let steam = basis.steam(operation.steam_kg_h(), operation.tower.steam_k);
    let inputs = [basis.priced(oil, 303.15), steam];
    let run = kernel
        .unwrap()
        .evaluate_with_report(&basis.layout, &inputs, &[])
        .expect("a run");
    (run, inputs)
}

fn leona_run() -> (Basis, CrudeRun, [ProcessStream; 2]) {
    let (basis, oil) = leona_crude();
    let crude = crudes::crude(crudes::leona(), lump, heavy, Known::AsLiquid);
    let (run, inputs) = run(&basis, crude, &operation(), oil);
    (basis, run, inputs)
}

fn joules(basis: &Basis, stream: &ProcessStream) -> i128 {
    i128::from(
        stream
            .flow_enthalpy_on(basis.caloric.reference())
            .expect("the same reference"),
    )
}

#[test]
fn every_element_and_all_heat_closes() {
    let (basis, run, inputs) = leona_run();
    let elements = |streams: &[ProcessStream]| {
        let mut all = [0_i128; 119];
        for stream in streams {
            let found = stream.inventory.elements(&basis.layout).unwrap();
            for (sum, atoms) in all.iter_mut().zip(found.atoms_nmol) {
                *sum += atoms;
            }
        }
        all
    };
    let outlets = &run.output.outlets;
    assert_eq!(outlets.len(), PRODUCTS.len() + 1);
    let came = elements(&inputs);
    assert_eq!(came, elements(outlets));
    for z in [6, 1, 16, 7, 8, 28, 23] {
        assert!(came[z] > 0, "element {z}");
    }
    let heat: i128 = outlets.iter().map(|s| joules(&basis, s)).sum::<i128>()
        - inputs.iter().map(|s| joules(&basis, s)).sum::<i128>();
    assert_eq!(heat, i128::from(run.output.heat_into_unit_j));
    // Nothing reacts, so the liquids only grow 8 K warmer than they came, a little gas forms, and the steam turns to water.
    let gigajoules = heat as f64 / 1e9;
    println!("also unit_heat {gigajoules:.2} GJ/h");
    let furnace = run.tower.feed_j_h / 1e9;
    println!("also tower_feed_heat {furnace:.1} GJ/h above liquid oil at 0 degC");
    println!(
        "also tower_condenser {:.1} GJ/h",
        run.tower.condenser_j_h / 1e9
    );
    println!(
        "also moved_to_gas {:.1} kg/h of butane that the tower leaves in liquids",
        run.moved_kg[0]
    );
    println!(
        "also moved_to_naphtha {:.3} kg/h of heavy cuts that the tower leaves in the gas",
        run.moved_kg[1]
    );
}

/// What a product weighs behind the unit is what the tower lets go, with what the unit moves from the other products.
#[test]
fn every_product_says_what_it_gets_from_the_others() {
    let (basis, run, _) = leona_run();
    let tower = &run.tower;
    let sides = tower.sides.iter().map(|side| &side.cuts);
    let oils = [&tower.gas, &tower.distillate.cuts]
        .into_iter()
        .chain(sides)
        .chain([&tower.residue.cuts]);
    let crude: f64 = run.slices.kg_h.iter().sum();
    let outlets = &run.output.outlets;
    assert_eq!(run.handed_kg.len(), outlets.len() - 1);
    for ((stream, oil), [more, less]) in outlets.iter().zip(oils).zip(&run.handed_kg) {
        let masses = stream
            .inventory
            .cut_masses_fg(&basis.layout, &basis.weights)
            .unwrap();
        let kilograms: f64 = masses.into_values().map(|fg| fg as f64 / 1e18).sum();
        let gap = (kilograms - oil.iter().sum::<f64>() - more + less) / crude;
        assert!(gap.abs() < 1e-9, "{gap:e}");
    }
    let named: f64 = run.moved_kg.iter().sum();
    assert!(named > 0.0);
    for i in [0, 1] {
        let all: f64 = run.handed_kg.iter().map(|handed| handed[i]).sum();
        assert!((all - named).abs() / crude < 1e-12, "{all} {named}");
    }
}

/// The kernel is the library's tower: the plant's own crude, with every slice a component.
#[test]
fn it_is_the_library_s_tower() {
    let slices = crude::crude(crude::CUT_K);
    let count = slices.kg_h.len();
    let records = (0..count)
        .map(|s| crudes::heat_record(slices.gravity[s], slices.boiling_k[s] - 273.15))
        .collect();
    let basis = basis(records);
    let ix = |s: usize| ComponentIx(22 + s as u32);
    let parts = (0..count)
        .map(|s| Boils {
            component: ix(s),
            known: Known::AsLiquid,
            shares: (0..count).map(|other| f64::from(other == s)).collect(),
        })
        .collect();
    let rows = (0..count).map(|s| {
        (
            ix(s),
            crudes::attributed(slices.kg_h[s], [86.0, 14.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        )
    });
    let oil = StreamInventory::new(&basis.layout, rows, []).unwrap();
    let operation = CrudeOperation {
        tower: crude::tower(crude::stripping()),
        ..operation()
    };
    let library = operation.tower.fractionate(&slices).unwrap();
    let crude = Crude::new(slices.clone(), parts).unwrap();
    let (run, _) = run(&basis, crude, &operation, oil);
    let mut worst = 0.0_f64;
    for (own, stage) in run.tower.stages.iter().zip(&library.stages) {
        worst = worst.max((own.kelvin - stage.kelvin).abs());
    }
    for (name, tower) in [("plant", &run.tower), ("leona", &leona_run().1.tower)] {
        let liquid: f64 = tower.distillate.cuts.iter().sum();
        println!(
            "also reflux {name} {:.2} times the liquid product",
            tower.reflux_kg_h / liquid
        );
    }
    println!("also library_tray_gap {worst:.1e} K");
    assert!(worst < 1e-6);
    let whole = slices.kg_h.iter().sum::<f64>();
    let mut gap = 0.0_f64;
    let sides = library.sides.iter().map(|side| side.cuts.clone());
    // The heavy components' part of the gas goes with the naphtha, and here all of them are heavy.
    let light = library.gas.iter().zip(&library.distillate.cuts);
    let light: Vec<f64> = light.map(|(gas, liquid)| gas + liquid).collect();
    let wanted = std::iter::once(light)
        .chain(sides)
        .chain([library.residue.cuts.clone()]);
    for (stream, wanted) in run.output.outlets[1..].iter().zip(wanted) {
        let found = basis.kilograms(&stream.inventory);
        for (s, kg) in wanted.iter().enumerate() {
            let own = found.get(&ix(s)).copied().unwrap_or(0.0);
            gap = gap.max((own - kg).abs() / whole);
        }
    }
    println!("also library_product_gap {gap:.1e} of the crude");
    assert!(gap < 1e-6);
}

#[test]
fn a_second_calculation_finds_the_same() {
    let (basis, run, inputs) = leona_run();
    let mut second: HashMap<(&str, &str), f64> = HashMap::new();
    for line in SECOND.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        second.insert((row[0], row[1]), row[2].parse().unwrap());
    }
    let mut seen = 0;
    let mut trays = 0.0_f64;
    for (i, stage) in run.tower.stages.iter().enumerate() {
        let wanted = second[&("stage", i.to_string().as_str())];
        let own = stage.kelvin - 273.15;
        println!("number stage {i} {own:.6} {wanted:.6}");
        trays = trays.max((own - wanted).abs());
        seen += 1;
    }
    let came = basis.kilograms(&inputs[0].inventory);
    let whole: f64 = came.values().sum();
    let mut worst = (0.0_f64, String::new());
    for (ix, kg) in &came {
        let wanted = second[&("crude", name(*ix).as_str())];
        let own = 100.0 * kg / whole;
        println!("number crude {} {own:.6} {wanted:.6}", name(*ix));
        assert!(
            (own - wanted).abs() < 1e-3,
            "{}: {own} and {wanted}",
            name(*ix)
        );
        seen += 1;
    }
    for (product, stream) in PRODUCTS.iter().zip(&run.output.outlets) {
        let found = basis.kilograms(&stream.inventory);
        let all: f64 = found.values().sum();
        println!("also flow {product} {:.2} t/h", all / 1e3);
        for (ix, kg) in &came {
            let own = found.get(ix).copied().unwrap_or(0.0) / kg;
            let wanted = second[&(*product, name(*ix).as_str())];
            println!("number {product} {} {own:.8} {wanted:.8}", name(*ix));
            seen += 1;
            if (own - wanted).abs() > worst.0 {
                worst = ((own - wanted).abs(), format!("{} in {product}", name(*ix)));
            }
        }
    }
    assert_eq!(seen, second.len());
    println!(
        "verdict second_calculation {trays:.1e} K {:.1e} of a component ({})",
        worst.0, worst.1
    );
    assert!(trays < 0.1, "{trays} K");
    assert!(worst.0 < 1e-3, "{worst:?}");
}

/// The network prices lumps by their records and cuts by Watson and Nelson's law, the tower prices every slice by the Bureau's.
#[test]
fn two_laws_price_the_same_crude() {
    let (basis, oil) = leona_crude();
    let [cold, warm] = [303.15, 373.15];
    let priced = |kelvin| joules(&basis, &basis.priced(oil.clone(), kelvin)) as f64;
    let network = priced(warm) - priced(cold);
    let slices = crudes::slices(crudes::leona());
    let tower: f64 = slices
        .kg_h
        .iter()
        .zip(&slices.gravity)
        .map(|(kg, &g)| kg * (heat(warm, g).liquid - heat(cold, g).liquid))
        .sum();
    let off = 100.0 * (network / tower - 1.0);
    println!(
        "verdict heat_laws {off:+.2}% network {:.2} tower {:.2} GJ/h",
        network / 1e9,
        tower / 1e9
    );
    assert!(off.abs() < 5.0);
}

/// What stands for a naphtha holds the hydrogen that was measured in it.
#[test]
fn the_lumps_hold_the_measured_hydrogen() {
    let mut worst = 0.0_f64;
    for number in 1..=3 {
        let ratio = plant::plant(&format!("naphtha/leona-{number}"), "carbon_to_hydrogen");
        let printed = 100.0 / (1.0 + ratio);
        let own = crudes::hydrogen_of_naphtha(crudes::leona(), number);
        println!("also hydrogen naphtha {number} {own:.2} wt% printed {printed:.2}");
        worst = worst.max((own - printed).abs());
    }
    println!("verdict hydrogen {worst:.3} points");
    assert!(worst < 0.5);
}

#[test]
fn it_refuses_what_it_cannot_run() {
    let (basis, oil) = leona_crude();
    let operation = operation();
    let card = basis.card();
    let kernel = CrudeTowerKernel::new(
        &card,
        crudes::crude(crudes::leona(), lump, heavy, Known::AsLiquid),
        operation.clone(),
        &basis.weights,
        &basis.caloric,
    )
    .unwrap();
    let steam = basis.steam(operation.steam_kg_h(), operation.tower.steam_k);
    let asked = |oil: StreamInventory, steam: &ProcessStream| {
        let crude = basis.priced(oil, 303.15);
        let run = kernel.evaluate_with_report(&basis.layout, &[crude, steam.clone()], &[]);
        run.map(|_| ()).unwrap_err()
    };
    let rows = oil.rows().iter().map(|(ix, amount)| (*ix, *amount));
    // A crude with water in it.
    let water = rows.clone().chain([basis.species(WATER, 1_000.0)]);
    let wet = StreamInventory::new(&basis.layout, water, []).unwrap();
    assert!(matches!(
        asked(wet, &steam),
        ModelError::UncharacterizedComponent(WATER)
    ));
    let salt = [(TraceAccount::SodiumChloride, 1_000)];
    let salty = StreamInventory::new(&basis.layout, rows, salt).unwrap();
    let crude = ProcessStream {
        inventory: salty,
        enthalpy: basis.priced(oil.clone(), 303.15).enthalpy,
    };
    let refused = kernel.evaluate_with_report(&basis.layout, &[crude, steam], &[]);
    assert!(matches!(refused, Err(ModelError::TraceInventory)));
    let little = basis.steam(0.9 * operation.steam_kg_h(), operation.tower.steam_k);
    assert!(matches!(
        asked(oil, &little),
        ModelError::OutsideRange {
            variable: "steam_kg_h",
            ..
        }
    ));
    let slices = crudes::slices(crudes::leona());
    let count = slices.kg_h.len();
    let part = |shares| Boils {
        component: lump(Lump::Hydrogen),
        known: Known::AsBoth,
        shares,
    };
    let mut short = vec![0.0; count];
    short[0] = 0.9;
    for parts in [
        vec![part(short)],
        vec![part(vec![1.0])],
        Vec::new(),
        vec![part(one(count)), part(one(count))],
    ] {
        let refused = Crude::new(slices.clone(), parts);
        assert!(matches!(refused, Err(ModelError::InvalidOperation)));
    }
}

/// Water that comes with the crude boils in the tower's heater. The products are those of a tower that gets the same water as steam, and the unit needs the heat
/// that makes steam of it.
#[test]
fn water_in_the_crude_has_an_inlet_of_its_own() {
    const KG_H: f64 = 1_400.0;
    let (basis, oil) = leona_crude();
    let card = basis.card();
    let liquid = |kg: f64| {
        let row = basis.species(WATER, kg);
        let inventory = StreamInventory::new(&basis.layout, [row], []).unwrap();
        basis.priced(inventory, 303.15)
    };
    let [as_steam, as_water] = [false, true].map(|feed_water| {
        let mut operation = operation();
        operation.tower.feed_steam_kg_h = KG_H;
        operation.feed_water = feed_water;
        let kernel = CrudeTowerKernel::new(
            &card,
            crudes::crude(crudes::leona(), lump, heavy, Known::AsLiquid),
            operation.clone(),
            &basis.weights,
            &basis.caloric,
        )
        .unwrap();
        let steam = basis.steam(operation.steam_kg_h(), operation.tower.steam_k);
        let two = [basis.priced(oil.clone(), 303.15), steam];
        let run =
            |inputs: &[ProcessStream]| kernel.evaluate_with_report(&basis.layout, inputs, &[]);
        if !feed_water {
            return run(&two).unwrap();
        }
        let three = |kg: f64| [two[0].clone(), two[1].clone(), liquid(kg)];
        let little = run(&three(0.9 * KG_H)).map(|_| ());
        assert!(matches!(
            little,
            Err(ModelError::OutsideRange {
                variable: "water_kg_h",
                ..
            })
        ));
        assert!(run(&two).is_err());
        run(&three(KG_H)).unwrap()
    });
    let count = PRODUCTS.len();
    for place in 0..count {
        let [one, other] = [&as_steam, &as_water].map(|run| &run.output.outlets[place].inventory);
        assert!(one == other, "{}", PRODUCTS[place]);
    }
    let [one, other] = [&as_steam, &as_water].map(|run| {
        let water = &run.output.outlets[count].inventory;
        basis.kilograms(water)[&WATER]
    });
    assert!((one - other).abs() < 1e-6, "{one} {other}");
    let boils = joules(&basis, &basis.steam(KG_H, operation().tower.steam_k))
        - joules(&basis, &liquid(KG_H));
    let more = as_water.output.heat_into_unit_j - as_steam.output.heat_into_unit_j;
    println!(
        "also water_in_the_crude needs {:.3} GJ/h",
        more as f64 / 1e9
    );
    assert!((i128::from(more) - boils).abs() < 10, "{more} {boils}");
}

/// Slices of a naphtha hold together what the whole does, and one outside of it holds nothing.
#[test]
fn slices_of_a_spread_add_up() {
    let totals = Totals {
        paraffins: 50.0,
        naphthenes: 30.0,
        aromatics: 20.0,
    };
    let curve = [[0.0, 300.0], [0.4, 380.0], [1.0, 470.0]];
    let families = |[from, to]: [f64; 2]| {
        let part = spread_between(&curve, totals, [from, to]).unwrap();
        [part.paraffins, part.naphthenes, part.aromatics].concat()
    };
    let mut sums = vec![0.0; 27];
    for step in 0..24 {
        let from = 290.0 + 8.0 * f64::from(step);
        for (sum, weight) in sums.iter_mut().zip(families([from, from + 8.0])) {
            assert!(weight >= 0.0);
            *sum += weight;
        }
    }
    let whole = spread(&curve, totals).unwrap();
    let whole = [whole.paraffins, whole.naphthenes, whole.aromatics].concat();
    for (sum, weight) in sums.iter().zip(whole) {
        assert!((sum - weight).abs() < 1e-12, "{sum} and {weight}");
    }
    assert_eq!(families([500.0, 510.0]), vec![0.0; 27]);
    let backwards = spread_between(&curve, totals, [400.0, 390.0]);
    assert_eq!(backwards, Err(SpreadError::InvalidOperation));
}

/// All in the first slice.
fn one(count: usize) -> Vec<f64> {
    let mut shares = vec![0.0; count];
    shares[0] = 1.0;
    shares
}
