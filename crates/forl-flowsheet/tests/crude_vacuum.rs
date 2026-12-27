//! The vacuum tower of Luján de Cuyo behind Leona's residue, as `examples/crude_refinery.rs` runs it (RC-33.54).
//!
//! The rule stands on the bead since before any vacuum tower on Leona was calculated. No plant ran this crude through this tower: what is judged is that
//! nothing gets lost, in the residue's division and in the tower, and that a second calculation finds the same. How well the division foretells the next
//! cut of a crude stands in `crates/forl-assay/tests/residue.rs`, and what the tower is worth at two plants in `docs/twin.md`.
//!
//! `scripts/plant/crude_vacuum_reference.py` is the second calculation. Lines that begin with `number` (case, quantity, FORL, measured, second calculation,
//! allowed difference to it) or `verdict` go into the log of `scripts/e2e/rc_33_crude_vacuum.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_refinery.rs"]
mod site;

use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{ComponentIx, FlowEnthalpyPort, ProcessStream};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use site::crudes;
use site::refinery::{Basis, plant::plant, port};
use site::vacuum::{HEAVY, LIGHT, TRAYS};
use site::{Towers, heavy, tonnes};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/crude_vacuum_reference.tsv");
/// What a piece of the residue holds, in the order of `crudes::Cut::holds`. The nickel behind them only follows the vanadium.
const HELD: [&str; 5] = [
    "hydrogen",
    "sulfur",
    "nitrogen",
    "vanadium",
    "carbon_residue",
];
/// The vacuum tower's outlets with their names in the second calculation. The two before them are the gas and the naphtha.
const PRODUCTS: [(&str, usize); 3] = [("light_gas_oil", 2), ("heavy_gas_oil", 3), ("residue", 4)];

/// All tests look at one run.
fn settled() -> (&'static Basis, &'static Towers<'static>) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static TOWERS: OnceLock<Towers<'static>> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let towers = TOWERS.get_or_init(|| site::towers(basis).expect("both towers settle"));
    (basis, towers)
}

fn second() -> BTreeMap<(&'static str, &'static str), f64> {
    let rows = SECOND.lines().skip(1).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        ((cells[0], cells[1]), cells[3].parse().unwrap())
    });
    rows.collect()
}

fn name(ix: ComponentIx) -> String {
    match LUMPS.get(ix.0 as usize) {
        Some(Lump::Paraffin(n)) => format!("P{n}"),
        Some(Lump::Naphthene(n)) => format!("N{n}"),
        Some(Lump::Aromatic(n)) => format!("A{n}"),
        Some(Lump::Hydrogen) => "H2".into(),
        None => {
            let number = crudes::HEAVY.clone().find(|n| heavy(*n) == ix);
            number.map_or("other".into(), |n| format!("cut_{n}"))
        }
    }
}

fn kilograms(basis: &Basis, stream: &ProcessStream) -> BTreeMap<String, f64> {
    let masses = stream
        .inventory
        .cut_masses_fg(&basis.layout, &basis.weights);
    masses
        .unwrap()
        .into_iter()
        .map(|(ix, fg)| (name(ix), fg as f64 / 1e18))
        .collect()
}

/// In 100 of a stream's weight: hydrogen, sulfur, nitrogen and vanadium by its atoms, carbon residue by its cuts.
fn holds(basis: &Basis, stream: &ProcessStream) -> [f64; 5] {
    let atoms = stream.inventory.elements(&basis.layout).unwrap().atoms_nmol;
    let whole = tonnes(basis, stream) * 1e3;
    let of = |z: usize, grams: f64| atoms[z] as f64 / 1e12 * grams / whole * 100.0;
    let there = kilograms(basis, stream);
    let residue = crudes::HEAVY.map(|n| {
        let kg = there.get(&format!("cut_{n}")).copied().unwrap_or(0.0);
        kg * crudes::leona().cuts()[n].holds[4] / whole
    });
    [
        of(1, 1.008),
        of(16, 32.06),
        of(7, 14.007),
        of(23, 50.942),
        residue.sum(),
    ]
}

/// The largest difference, as a share of what is allowed.
#[derive(Default)]
struct Compared {
    worst: f64,
    count: usize,
}

impl Compared {
    fn number(&mut self, case: &str, quantity: &str, found: f64, there: f64, allowed: f64) {
        println!("number {case} {quantity} {found:.7} - {there:.7} {allowed:.7}");
        let apart = (found - there).abs() / allowed;
        assert!(apart <= 1.0, "{case} {quantity}: {found} and {there}");
        self.worst = self.worst.max(apart);
        self.count += 1;
    }
}

#[test]
fn the_pieces_are_leonas_residue() {
    let second = second();
    let residue = |quantity: &str| plant("crude/leona-10", quantity);
    let pieces = &crudes::leona().cuts()[crudes::DIVIDED..];
    assert_eq!(pieces.len(), 3);
    let mut compared = Compared::default();
    for (piece, number) in pieces.iter().zip(crudes::DIVIDED..) {
        let case = format!("piece/cut_{number}");
        let mut number = |quantity: &str, found: f64| {
            let there = second[&(case.as_str(), quantity)];
            compared.number(&case, quantity, found, there, 1e-3 * there);
        };
        number("yield", piece.weight);
        number("gravity", piece.gravity);
        for (quantity, found) in HELD.into_iter().zip(piece.holds) {
            number(quantity, found);
        }
    }
    // Together they are what the assay prints, by weight, by volume and by what they hold.
    let sum = |of: &dyn Fn(&crudes::Cut) -> f64| pieces.iter().map(of).sum::<f64>();
    let whole = residue("yield");
    assert!((sum(&|p| p.weight) / whole - 1.0).abs() < 1e-12);
    let volume = whole / residue("specific_gravity");
    assert!((sum(&|p| p.weight / p.gravity) / volume - 1.0).abs() < 1e-12);
    for (what, printed) in [
        (1, residue("sulfur")),
        (2, residue("nitrogen") / 1e4),
        (3, residue("vanadium") / 1e4),
        (4, residue("carbon_residue")),
    ] {
        let held = sum(&|p| p.weight * p.holds[what]) / whole;
        assert!((held / printed - 1.0).abs() < 1e-12, "{}", HELD[what]);
    }
    // Each is heavier and holds more than the one before it, and the first more than the assay's last cut.
    let rising = &crudes::leona().cuts()[crudes::DIVIDED - 1..];
    for two in rising.windows(2) {
        assert!(two[0].gravity < two[1].gravity);
        for what in [1, 2, 3, 4] {
            assert!(two[0].holds[what] < two[1].holds[what], "{}", HELD[what]);
        }
        assert!(two[0].holds[0] > two[1].holds[0]);
    }
    println!(
        "verdict pieces hold: they add up to the printed residue, and the second calculation is at most {:.1e} of what is allowed apart",
        compared.worst
    );
}

#[test]
fn every_element_and_every_joule_closes() {
    let (basis, towers) = settled();
    let [first, second] = &towers.runs;
    let steam = &towers.feeds[&port("VACUUM", 1)];
    let inlets = [&first.output.outlets[6], steam];
    let outlets: Vec<_> = second.output.outlets.iter().collect();
    assert_eq!(outlets.len(), 6);
    let books = |streams: &[&ProcessStream]| {
        let mut atoms = [0_i128; 119];
        let mut joules = 0_i128;
        for stream in streams {
            let found = stream.inventory.elements(&basis.layout).unwrap();
            for (sum, found) in atoms.iter_mut().zip(found.atoms_nmol) {
                *sum += found;
            }
            joules += i128::from(stream.flow_enthalpy_on(basis.caloric.reference()).unwrap());
        }
        (atoms, joules)
    };
    let (came, left) = (books(&inlets), books(&outlets));
    assert_eq!(came.0, left.0);
    for z in [6, 1, 16, 7, 8, 28, 23] {
        assert!(came.0[z] > 0, "element {z}");
    }
    assert_eq!(left.1 - came.1, i128::from(second.output.heat_into_unit_j));
    println!("verdict tower_books hold every element to the count, heat to 0 J");
    // The network knows no gas as heavy as this, so both light outlets are empty, and the light gas oil takes what the tower leaves in the gas.
    for empty in &outlets[..2] {
        assert_eq!(tonnes(basis, empty), 0.0);
    }
    let gas: f64 = second.tower.gas.iter().sum();
    let [to_gas, to_naphtha, to_gas_oil] = second.moved_kg;
    assert_eq!([to_gas, to_naphtha], [0.0; 2]);
    assert!((to_gas_oil / gas - 1.0).abs() < 1e-9, "{to_gas_oil} {gas}");
    println!("also oil_with_the_gas {to_gas_oil:.1} kg/h counts as light gas oil");
}

#[test]
fn a_second_calculation_finds_the_same_tower() {
    let (basis, towers) = settled();
    let run = &towers.runs[1];
    let second = second();
    let mut compared = Compared::default();
    for (i, stage) in run.tower.stages.iter().enumerate() {
        let there = second[&("stage", i.to_string().as_str())];
        let case = format!("stage/{i}");
        compared.number(&case, "degC", stage.kelvin - 273.15, there, 0.1);
    }
    assert_eq!(run.tower.stages.len(), TRAYS + 1);
    let fall: f64 = run.tower.stages[TRAYS - 1].liquid.iter().sum();
    for (quantity, found) in [
        ("overflash", fall),
        ("to_the_ejectors", run.moved_kg[2]),
        ("top_heat", run.tower.condenser_j_h),
    ] {
        let there = second[&("tower", quantity)];
        compared.number("tower", quantity, found, there, 1e-2 * there);
    }
    for (product, outlet) in PRODUCTS {
        let stream = &run.output.outlets[outlet];
        let here = kilograms(basis, stream);
        let there: BTreeMap<_, _> = second
            .iter()
            .filter(|(row, _)| row.0 == product && !HELD.contains(&row.1))
            .map(|(row, kg)| (row.1, *kg))
            .collect();
        let all: f64 = there.values().sum();
        for (component, kg) in &there {
            let found = here.get(*component).copied().unwrap_or(0.0);
            compared.number(product, component, found, *kg, 1e-3 * all);
        }
        let strange = here
            .iter()
            .find(|(k, kg)| **kg > 0.0 && !there.contains_key(k.as_str()));
        assert_eq!(strange, None, "{product}");
        for (quantity, found) in HELD.into_iter().zip(holds(basis, stream)) {
            let there = second[&(product, quantity)];
            compared.number(product, quantity, found, there, 1e-2 * there);
        }
    }
    println!(
        "verdict second_tower holds: {} numbers, at most {:.1e} of what is allowed apart",
        compared.count, compared.worst
    );
}

/// What the bead wants told and does not judge.
#[test]
fn what_the_products_are_worth_knowing_for() {
    let (basis, towers) = settled();
    let [first, second] = &towers.runs;
    let fed = tonnes(basis, &first.output.outlets[6]);
    for (product, outlet) in PRODUCTS {
        let stream = &second.output.outlets[outlet];
        let [hydrogen, sulfur, nitrogen, vanadium, carbon] = holds(basis, stream);
        let t_h = tonnes(basis, stream);
        println!(
            "also {product} {t_h:.2} t/h, {:.2} wt% of the residue: hydrogen {hydrogen:.2}, sulfur {sulfur:.3}, carbon residue {carbon:.3} wt%, nitrogen {:.0}, \
             vanadium {:.2} ppm",
            100.0 * t_h / fed,
            1e4 * nitrogen,
            1e4 * vanadium,
        );
    }
    let tower = &towers.kernels[1].operation().tower;
    let volume = |kg_h: &[f64]| -> f64 {
        let each = kg_h.iter().zip(&second.slices.gravity);
        each.map(|(kg, gravity)| kg / gravity).sum()
    };
    let fall = &second.tower.stages[TRAYS - 1].liquid;
    let share = 100.0 * volume(fall) / volume(&second.slices.kg_h);
    let typical = plant("crude-column/jechura", "overflash");
    println!("also overflash {share:.2} vol% of the feed, typical {typical}");
    assert!(share > typical);
    // With the heat of the plant's own tower the light section stays wet.
    let wet = second.tower.stages[LIGHT..HEAVY]
        .iter()
        .map(|stage| stage.liquid.iter().sum::<f64>())
        .fold(f64::INFINITY, f64::min);
    assert!(wet > 0.0);
    println!(
        "also light_section {:.1} t/h of liquid at its driest tray, with {} of the heat that the tower of 1992 took out",
        wet / 1e3,
        site::vacuum::PART
    );
    assert_eq!(tower.efficiency, 1.0);
    // The assay prints three wider residues. They are not what their cuts add up to.
    for (start, from) in [(650, 7), (756, 8), (862, 9)] {
        let case = format!("residue/leona-{start}");
        let cuts = &crudes::leona().cuts()[from..];
        let weight: f64 = cuts.iter().map(|cut| cut.weight).sum();
        let held = |what: usize| cuts.iter().map(|c| c.weight * c.holds[what]).sum::<f64>();
        let [sulfur, nitrogen, vanadium, carbon] = [1, 2, 3, 4].map(|what| held(what) / weight);
        println!(
            "also residue_above_{start}_F printed and as the sum of its cuts: sulfur {} {sulfur:.3}, nitrogen {} {:.0}, vanadium {} {:.1}, carbon residue {} {carbon:.2}",
            plant(&case, "sulfur"),
            plant(&case, "nitrogen"),
            1e4 * nitrogen,
            plant(&case, "vanadium"),
            1e4 * vanadium,
            plant(&case, "carbon_residue"),
        );
        assert!((weight / plant(&case, "yield") - 1.0).abs() < 1e-3);
        // The cuts fall short of the printed sulfur by 4 to 6 in 100.
        let short = 1.0 - sulfur / plant(&case, "sulfur");
        assert!((0.03..0.07).contains(&short), "{short}");
    }
}

/// The slices of the second tower are those of the first, but for the lightest. There is so little of them that they are one.
#[test]
fn the_residue_keeps_its_slices() {
    let (basis, towers) = settled();
    let [first, second] = &towers.runs;
    let left = &first.tower.residue.cuts;
    let slices = towers.kernels[1].crude().slices();
    let joined = left.len() - slices.kg_h.len();
    assert!(joined > 0);
    assert_eq!(slices.boiling_k[..], first.slices.boiling_k[joined..]);
    assert_eq!(slices.kg_h[1..], left[joined + 1..]);
    let whole: f64 = left.iter().sum();
    let light: f64 = left[..=joined].iter().sum();
    assert!((slices.kg_h[0] / light - 1.0).abs() < 1e-14);
    assert!(light >= 1e-6 * whole && light - left[joined] < 1e-6 * whole);
    println!(
        "also joined {} slices up to {:.0} degC, {:.1} kg/h together",
        joined + 1,
        slices.edges_c[1],
        light
    );
    // What the network brings is what the first tower left, slice by slice.
    let mut worst = 0.0_f64;
    for (came, left) in second.slices.kg_h.iter().zip(&slices.kg_h) {
        worst = worst.max((came - left).abs() / whole);
    }
    println!("also slice_gap {worst:.1e} of the residue");
    assert!(worst < 1e-6, "{worst}");
    // It takes no oil for its steam.
    let kernel = &towers.kernels[1];
    let crude = towers.feeds[&port("TOWER", 0)].clone();
    let inlets = [first.output.outlets[6].clone(), crude];
    let error = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    let Err(error) = error else {
        panic!("no refusal");
    };
    assert!(
        matches!(error, ModelError::UncharacterizedComponent(_)),
        "{error:?}"
    );
}
