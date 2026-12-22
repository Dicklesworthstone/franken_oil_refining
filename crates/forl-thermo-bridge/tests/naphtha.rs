//! Heats of the reformer's vapour against NASA's own records, FrankenSim and NIST.
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::naphtha::{LUMPS, Lump, NaphthaGas};

/// Copied out of NASA's file, with the enthalpies they give, by `scripts/plant/reformer_reference.py --records`.
const RECORDS: &str = include_str!("../../../tests/fixtures/plant/naphtha_records.tsv");
const FIGURES: &str = include_str!("../../../tests/fixtures/plant/figures.tsv");

fn lump(name: &str) -> Lump {
    let carbons = name[1..].parse().unwrap();
    match &name[..1] {
        "P" => Lump::Paraffin(carbons),
        "N" => Lump::Naphthene(carbons),
        "A" => Lump::Aromatic(carbons),
        _ => Lump::Hydrogen,
    }
}

fn at(gas: &NaphthaGas, kelvin: f64, lump: Lump) -> f64 {
    let place = LUMPS.iter().position(|l| *l == lump).unwrap();
    gas.enthalpies(kelvin).unwrap()[place]
}

fn nist(quantity: &str) -> f64 {
    let row = format!("naphtha/nist\t{quantity}\t");
    let rest = FIGURES.lines().find_map(|l| l.strip_prefix(&row)).unwrap();
    rest.split('\t').next().unwrap().parse().unwrap()
}

#[test]
fn heats_are_those_of_nasas_records() {
    let source = GasData::gri30().unwrap();
    let gas = NaphthaGas::new(&source).unwrap();
    for line in RECORDS.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let lump = lump(cells[0]);
        for (kelvin, cell) in [300.0, 500.0, 770.0, 1000.0].into_iter().zip(&cells[10..]) {
            let nasa: f64 = cell.parse().unwrap();
            let off = (at(&gas, kelvin, lump) - nasa).abs();
            // The records themselves are copied; hydrogen and C1 to C3 come from FrankenSim and differ a little.
            let light = matches!(lump, Lump::Hydrogen | Lump::Paraffin(1..=3));
            let allowed = if light { 1_100.0 } else { 0.01 };
            assert!(off < allowed, "{lump:?} at {kelvin} K: {off} J/mol");
        }
    }
    // Between its six samples each light gas is still FrankenSim's to a thousandth of a joule.
    for (lump, species) in [
        (Lump::Hydrogen, "H2"),
        (Lump::Paraffin(1), "CH4"),
        (Lump::Paraffin(2), "C2H6"),
        (Lump::Paraffin(3), "C3H8"),
    ] {
        for kelvin in [333.0, 650.0, 777.0, 951.0] {
            let there = source.enthalpy_j(kelvin, &[(species, 1.0)]).unwrap();
            assert!((at(&gas, kelvin, lump) - there).abs() < 1e-3, "{species}");
        }
    }
}

/// Methylcyclohexane to toluene and three hydrogen: NIST's heats of formation and heat capacities, by trapezoids.
#[test]
fn a_naphthene_built_from_its_aromatic_is_two_percent_off() {
    let gas = NaphthaGas::new(&GasData::gri30().unwrap()).unwrap();
    let change = |kelvin: f64| {
        at(&gas, kelvin, Lump::Aromatic(7)) + 3.0 * at(&gas, kelvin, Lump::Hydrogen)
            - at(&gas, kelvin, Lump::Naphthene(7))
    };
    let mut heat = 1000.0 * (nist("toluene_formation") - nist("methylcyclohexane_formation"));
    let taken = |t: u32| {
        nist(&format!("toluene_heat_capacity_{t}_K"))
            - nist(&format!("methylcyclohexane_heat_capacity_{t}_K"))
    };
    let nodes = [
        (298, 298.15),
        (400, 400.0),
        (500, 500.0),
        (600, 600.0),
        (700, 700.0),
        (800, 800.0),
    ];
    for pair in nodes.windows(2) {
        heat += (pair[1].1 - pair[0].1) * (taken(pair[0].0) + taken(pair[1].0)) / 2.0;
    }
    heat += 3.0 * (at(&gas, 800.0, Lump::Hydrogen) - at(&gas, 300.0, Lump::Hydrogen));
    let ours = change(800.0);
    println!(
        "at 800 K: {:.1} kJ/mol from NIST, {:.1} here",
        heat / 1000.0,
        ours / 1000.0
    );
    assert!((0.01..0.03).contains(&(ours / heat - 1.0)));
}

#[test]
fn a_temperature_outside_the_records_is_refused() {
    let gas = NaphthaGas::new(&GasData::gri30().unwrap()).unwrap();
    for kelvin in [299.0, 1001.0, f64::NAN] {
        assert!(matches!(
            gas.enthalpies(kelvin),
            Err(GasError::OutsideDomain { .. })
        ));
    }
}
