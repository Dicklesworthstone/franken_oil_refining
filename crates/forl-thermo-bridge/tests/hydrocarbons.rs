//! Light hydrocarbons against measured vapor pressures and heats of vaporization, and against a second calculation (RC-33.42).
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::hydrocarbons::{
    Hydrocarbons, PHASES_PA, RANGE_K, RANGE_PA, Side, Split, tray_efficiency,
};
use std::collections::HashMap;

/// Copied out of the package `chemicals` 1.5.2 by `scripts/plant/light_column_reference.py --records`, with what that script makes of the constants.
const TABLE: &str = include_str!("../../../tests/fixtures/plant/hydrocarbons.tsv");
const BAR: [u32; 5] = [1, 2, 5, 20, 26];

type Row = HashMap<&'static str, &'static str>;

fn rows() -> Vec<Row> {
    let mut lines = TABLE.lines().map(|l| l.split('\t'));
    let head: Vec<_> = lines.next().unwrap().collect();
    let rows: Vec<Row> = lines
        .map(|cells| head.iter().copied().zip(cells).collect())
        .collect();
    assert_eq!(rows.len(), 40);
    rows
}

fn read(row: &Row, column: &str) -> Option<f64> {
    (row[column] != "-").then(|| row[column].parse().unwrap())
}

fn near(what: &str, forl: f64, there: f64, allowed: f64) {
    assert!((forl - there).abs() < allowed, "{what}: {forl} and {there}");
}

/// Boiling points, heats and viscosities of every substance are those of the second calculation, which has its own equation of state.
#[test]
fn forl_and_python_agree() {
    for row in rows() {
        let name = row["substance"];
        let alone = Hydrocarbons::new(&[name]).unwrap();
        assert!(alone.names().eq([name]));
        let atoms =
            12.011e-3 * read(&row, "carbon").unwrap() + 1.008e-3 * read(&row, "hydrogen").unwrap();
        near(name, alone.kg_mol()[0], atoms, 1e-15);
        near(
            name,
            alone.critical_k().next().unwrap(),
            read(&row, "critical_k").unwrap(),
            1e-12,
        );
        for bar in BAR {
            if let Some(there) = read(&row, &format!("boils_{bar}_bar_k")) {
                let (boils, vapor) = alone.boils(f64::from(bar) * 1e5, &[1.0]).unwrap();
                near(name, boils, there, 1e-6);
                near(name, vapor[0], 1.0, 1e-15);
                let condenses = alone.condenses(f64::from(bar) * 1e5, &[1.0]).unwrap().0;
                near(name, condenses, boils, 1e-9);
            }
        }
        let j_mol = |kelvin, side| alone.phase(kelvin, 1e5, &[1.0], side).unwrap().j_mol;
        // Hydrogen, methane and ethane boil below the range at 1 bar.
        if let Some(boils) = read(&row, "boils_1_bar_k") {
            let vapor = j_mol(boils, Side::Vapor);
            near(name, vapor, read(&row, "vapor_1_bar_j_mol").unwrap(), 1e-3);
            near(
                name,
                vapor - j_mol(boils, Side::Liquid),
                read(&row, "latent_1_bar_j_mol").unwrap(),
                1e-3,
            );
        }
        near(
            name,
            j_mol(600.0, Side::Vapor),
            read(&row, "vapor_600_k_j_mol").unwrap(),
            1e-3,
        );
        let viscosity = alone.viscosity(340.0, &[1.0]);
        match read(&row, "viscosity_340_k_cp") {
            Some(there) => near(name, 1e3 * viscosity.unwrap(), there, 1e-9),
            None => assert_eq!(viscosity.unwrap_err().refusal_code(), Some(106), "{name}"),
        }
    }
}

/// McGarry's Wagner equations and Landolt-Börnstein's Antoine equations were fitted to measured vapor pressures. The misses are stated in K, which is what
/// a column's thermometer shows.
#[test]
fn the_equation_boils_where_measured_curves_say() {
    let mut compared = 0;
    for row in rows() {
        let name = row["substance"];
        let alone = Hydrocarbons::new(&[name]).unwrap();
        for bar in BAR {
            let curve = read(&row, &format!("curve_{bar}_bar_k"));
            if let (Some(there), true) = (curve, row[format!("boils_{bar}_bar_k").as_str()] != "-")
            {
                let miss = alone.boils(f64::from(bar) * 1e5, &[1.0]).unwrap().0 - there;
                let allowed = match (name, bar) {
                    // Its critical data in Yaws' collection are a copy of the 1,2 isomer's.
                    ("trans-1,3-dimethylcyclopentane", _) => 1.4,
                    ("n-propylcyclopentane", 5) => 1.8,
                    ("n-propylcyclopentane", 20) => 7.3,
                    ("n-propylcyclopentane", 26) => 7.8,
                    ("n-propylcyclohexane", 5) => 1.4,
                    ("n-propylcyclohexane" | "n-butylcyclohexane", 1) => 0.7,
                    ("1,2,4-trimethylbenzene", 5) => 0.8,
                    ("1,2,4-trimethylbenzene", 20) => 2.0,
                    (_, 20 | 26) => 0.9,
                    _ => 0.6,
                };
                assert!(miss.abs() < allowed, "{name} at {bar} bar: {miss} K");
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 154);
}

/// The CRC Handbook's heats of vaporization at the normal boiling point.
#[test]
fn heats_of_vaporization_are_the_handbooks_within_two_percent() {
    let mut compared = 0;
    for row in rows() {
        let boils = read(&row, "boils_1_bar_k");
        let (Some(there), Some(_)) = (read(&row, "measured_latent_j_mol"), boils) else {
            continue;
        };
        let alone = Hydrocarbons::new(&[row["substance"]]).unwrap();
        let boils = alone.boils(101_325.0, &[1.0]).unwrap().0;
        let [below, above] = [Side::Liquid, Side::Vapor]
            .map(|side| alone.phase(boils, 101_325.0, &[1.0], side).unwrap().j_mol);
        let miss = (above - below) / there - 1.0;
        let allowed = match row["substance"] {
            "ethylcyclohexane" => 0.027,
            _ => 0.02,
        };
        assert!(miss.abs() < allowed, "{}: {miss}", row["substance"]);
        compared += 1;
    }
    assert_eq!(compared, 30);
}

fn mixture() -> (Hydrocarbons, [f64; 4]) {
    let names = ["n-butane", "n-hexane", "benzene", "n-decane"];
    (Hydrocarbons::new(&names).unwrap(), [0.2, 0.3, 0.3, 0.2])
}

#[test]
fn a_mixture_splits_into_phases_that_are_in_balance() {
    let (oils, feed) = mixture();
    let pascal = 3e5;
    let boils = oils.boils(pascal, &feed).unwrap().0;
    let condenses = oils.condenses(pascal, &feed).unwrap().0;
    assert!(boils < condenses);
    let mut last = f64::NEG_INFINITY;
    for step in 1..10 {
        let kelvin = boils + (condenses - boils) * f64::from(step) / 10.0;
        let split = oils.split(kelvin, pascal, &feed).unwrap();
        assert!(split.vapor > 0.0 && split.vapor < 1.0 && split.j_mol > last);
        last = split.j_mol;
        let k = oils
            .ratios(kelvin, pascal, &split.liquid_shares, &split.vapor_shares)
            .unwrap();
        for i in 0..feed.len() {
            let (x, y) = (split.liquid_shares[i], split.vapor_shares[i]);
            near("equilibrium", y / x / k[i], 1.0, 1e-9);
            near(
                "balance",
                (1.0 - split.vapor) * x + split.vapor * y,
                feed[i],
                1e-12,
            );
        }
    }
    // Outside of that range there is one phase, and it is the right one.
    for (kelvin, vapor) in [
        (boils - 1.0, 0.0),
        (boils - 60.0, 0.0),
        (condenses + 1.0, 1.0),
        (condenses + 60.0, 1.0),
    ] {
        let split = oils.split(kelvin, pascal, &feed).unwrap();
        near("one phase", split.vapor, vapor, 1e-15);
        assert_eq!(split.liquid_shares.len(), feed.len());
    }
}

/// The temperature at which a given part of the weight is vapor, from none to all of it.
#[test]
fn a_mixture_holds_as_much_vapor_as_it_is_told() {
    let weight = |oils: &Hydrocarbons, split: &Split, feed: &[f64]| {
        let kg =
            |shares: &[f64]| -> f64 { shares.iter().zip(oils.kg_mol()).map(|(x, m)| x * m).sum() };
        split.vapor * kg(&split.vapor_shares) / kg(feed)
    };
    let (oils, feed) = mixture();
    let mut before = 0.0;
    for vapor in [0.0, 1e-4, 0.3, 0.9, 1.0] {
        let split = oils.holding(vapor, 3e5, &feed, None).unwrap();
        near("vapor", weight(&oils, &split, &feed), vapor, 1e-9);
        assert!(split.kelvin > before);
        // FrankenSim's search for the state of least Gibbs energy finds the same phases, except where one of them is about to vanish.
        if vapor > 0.0 && vapor < 1.0 {
            let same = oils.split(split.kelvin, 3e5, &feed).unwrap();
            near("split", same.vapor, split.vapor, 1e-8);
            near("heat", same.j_mol, split.j_mol, 1e-8);
        }
        // From elsewhere it comes to the same place.
        let far = oils.holding(0.6, 3e5, &feed, None).unwrap();
        let again = oils.holding(vapor, 3e5, &feed, Some(&far)).unwrap();
        near("again", again.kelvin, split.kelvin, 1e-10);
        before = split.kelvin;
    }
    let boils = oils.boils(3e5, &feed).unwrap().0;
    near(
        "boils",
        oils.holding(0.0, 3e5, &feed, None).unwrap().kelvin,
        boils,
        1e-9,
    );
    // With a little hydrogen a liquid boils at no temperature, but the vapor condenses.
    let oils = Hydrocarbons::new(&["hydrogen", "n-hexane", "toluene"]).unwrap();
    let feed = [0.03, 0.4, 0.57];
    assert!(oils.boils(1.2e6, &feed).is_err());
    let split = oils.holding(0.5, 1.2e6, &feed, None).unwrap();
    near("hydrogen", weight(&oils, &split, &feed), 0.5, 1e-9);
    assert!(oils.holding(1.1, 1.2e6, &feed, None).is_err());
}

#[test]
fn a_valve_keeps_the_heat() {
    let (oils, feed) = mixture();
    // A liquid just below its boiling point, a liquid far below it, a feed that already holds vapor, and a gas.
    let boils = oils.boils(1.2e6, &feed).unwrap().0;
    for kelvin in [boils - 0.008, boils - 40.0, boils + 15.0, 560.0] {
        let before = oils.split(kelvin, 1.2e6, &feed).unwrap();
        let after = oils.through_valve(&before, &feed, 3e5).unwrap();
        // The heat alone finds the same state.
        let found = oils.with_heat(before.j_mol, 3e5, &feed).unwrap();
        assert!((found.kelvin - after.kelvin).abs() < 1e-7);
        assert!((found.vapor - after.vapor).abs() < 1e-7);
        near("heat", after.j_mol, before.j_mol, 1e-4);
        assert!(
            after.kelvin < kelvin + 1.0 && after.vapor >= before.vapor,
            "{kelvin}"
        );
    }
}

#[test]
fn oconnells_number_is_the_printed_one() {
    let figures = include_str!("../../../tests/fixtures/plant/figures.tsv");
    let printed = |quantity: &str| -> f64 {
        let row = format!("tray-efficiency/oconnell\t{quantity}\t");
        let rest = figures.lines().find_map(|l| l.strip_prefix(&row)).unwrap();
        rest.split('\t').next().unwrap().parse().unwrap()
    };
    for (centipoise, volatility) in [(0.1, 2.0), (0.23, 1.13), (1.0, 1.0), (2.0, 3.0)] {
        let there = printed("coefficient") / 100.0
            * f64::powf(centipoise * volatility, printed("exponent"));
        near(
            "efficiency",
            tray_efficiency(centipoise / 1e3, volatility).unwrap(),
            there,
            1e-14,
        );
    }
}

#[test]
fn what_lies_outside_is_refused() {
    let error = Hydrocarbons::new(&["n-hexane", "water"]).unwrap_err();
    assert!(
        matches!(&error, GasError::UnknownSpecies(name) if name == "water"),
        "{error:?}"
    );
    let (oils, feed) = mixture();
    let outside = |error: GasError| assert_eq!(error.refusal_code(), Some(106), "{error:?}");
    for (kelvin, pascal) in [
        (RANGE_K[0] - 1.0, 1e5),
        (RANGE_K[1] + 1.0, 1e5),
        (350.0, PHASES_PA[0] - 1.0),
        (350.0, PHASES_PA[1] + 1.0),
        (f64::NAN, 1e5),
        (350.0, f64::NAN),
    ] {
        outside(oils.phase(kelvin, pascal, &feed, Side::Liquid).unwrap_err());
        outside(oils.split(kelvin, pascal, &feed).unwrap_err());
    }
    // Nothing measured holds a boiling point above 26 bar.
    let high = RANGE_PA[1] + 1.0;
    outside(oils.boils(high, &feed).unwrap_err());
    outside(oils.condenses(high, &feed).unwrap_err());
    outside(oils.holding(0.5, high, &feed, None).unwrap_err());
    outside(oils.viscosity(600.0, &feed).unwrap_err());
    outside(tray_efficiency(1e-5, 1.0).unwrap_err());
    outside(tray_efficiency(0.02, 1.0).unwrap_err());
    // One substance alone never boils at 20 bar if its critical pressure is lower.
    let heavy = Hydrocarbons::new(&["n-undecane"]).unwrap();
    assert!(heavy.boils(2e6, &[1.0]).is_err());
}
