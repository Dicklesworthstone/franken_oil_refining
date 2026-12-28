//! The gases of a sulfur plant (RC-60). The solver is not trusted: its answer has to keep every atom, and no reaction may be able to gain from it.

use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::records::hydrogen_sulfide;
use forl_thermo_bridge::sulfur::{
    CH4, CO, CO2, COS, CS2, GASES, H2, H2O, H2S, Moles, N2, NH3, O2, RANGE_K, S2, SO2, adiabatic,
    atoms, condensed, equilibrium, free_sulfur, heat, liquid_heat, liquid_record, over_liquid,
    potential, record,
};

/// Reactions that the molecules of a furnace can make, each with what goes in as negative.
const REACTIONS: [&[(usize, f64)]; 12] = [
    // Claus.
    &[(H2S, -2.0), (SO2, -1.0), (S2, 1.5), (H2O, 2.0)],
    // Hydrogen sulfide falls apart.
    &[(H2S, -2.0), (H2, 2.0), (S2, 1.0)],
    &[(CO, -1.0), (H2O, -1.0), (CO2, 1.0), (H2, 1.0)],
    &[(COS, -1.0), (H2O, -1.0), (CO2, 1.0), (H2S, 1.0)],
    &[(CS2, -1.0), (H2O, -2.0), (CO2, 1.0), (H2S, 2.0)],
    &[(NH3, -2.0), (N2, 1.0), (H2, 3.0)],
    &[(S2, -1.5), (S2 + 1, 1.0)],
    &[(S2, -2.0), (S2 + 2, 1.0)],
    &[(S2, -2.5), (S2 + 3, 1.0)],
    &[(S2, -3.0), (S2 + 4, 1.0)],
    &[(S2, -3.5), (S2 + 5, 1.0)],
    &[(S2, -4.0), (S2 + 6, 1.0)],
];

fn feed(parts: &[(usize, f64)]) -> Moles {
    let mut moles = [0.0; GASES.len()];
    for &(i, n) in parts {
        moles[i] = n;
    }
    moles
}

/// Acid gas with some ammonia, carbon dioxide and methane, and air for a third of its sulfide.
fn burner() -> Moles {
    feed(&[
        (H2S, 90.0),
        (CO2, 4.0),
        (H2O, 8.0),
        (NH3, 5.0),
        (CH4, 0.5),
        (O2, 49.0),
        (N2, 182.6),
    ])
}

fn keeps_its_atoms(before: &Moles, after: &Moles) {
    for (a, b) in atoms(before).into_iter().zip(atoms(after)) {
        assert!((a - b).abs() <= 1e-11 * a.max(1.0), "{a} became {b}");
    }
}

/// The most that a reaction between gases of `among` could still gain, in units of `R T`.
fn gain(among: &[usize], gas: &Moles, kelvin: f64, pascal: f64) -> f64 {
    let all: f64 = gas.iter().sum();
    let open = REACTIONS.iter().filter(|reaction| {
        let mut parts = reaction.iter();
        parts.all(|(i, _)| among.contains(i) && gas[*i] / all > 1e-250)
    });
    let left = open.map(|reaction| {
        let parts = reaction.iter();
        let sum: f64 = parts
            .map(|&(i, n)| n * potential(i, gas[i] / all, kelvin, pascal))
            .sum();
        sum.abs()
    });
    left.fold(0.0, f64::max)
}

#[test]
fn no_reaction_could_still_gain_and_no_atom_is_lost() {
    let all: Vec<usize> = (0..GASES.len()).collect();
    let converter: Vec<usize> = [H2S, SO2, H2O, COS, CS2, CO2]
        .into_iter()
        .chain(S2..GASES.len())
        .collect();
    let fresh = burner();
    let furnace = equilibrium(&all, &fresh, 1_500.0, 1.6e5).unwrap();
    for kelvin in [450.0, 500.0, 600.0, 900.0, 1_300.0, 1_600.0, 2_000.0] {
        for pascal in [2e4, 1.5e5, 2e6] {
            for (among, moles) in [(&all, &fresh), (&converter, &furnace)] {
                let found = equilibrium(among, moles, kelvin, pascal).unwrap();
                keeps_its_atoms(moles, &found);
                assert!(found.iter().all(|n| *n >= 0.0));
                let left = gain(among, &found, kelvin, pascal);
                assert!(left < 1e-8, "{left} at {kelvin} K and {pascal} Pa");
            }
        }
    }
    // What may not react passes, and thins the others.
    let found = equilibrium(&converter, &furnace, 550.0, 1.5e5).unwrap();
    for i in [H2, CO, N2, O2] {
        assert_eq!(found[i], furnace[i], "{}", GASES[i]);
    }
    assert!(free_sulfur(&found) > free_sulfur(&furnace));
}

#[test]
fn a_flame_without_losses_keeps_its_heat() {
    let all: Vec<usize> = (0..GASES.len()).collect();
    let fresh = burner();
    let joule = heat(&fresh, 330.0).unwrap();
    let (kelvin, gas) = adiabatic(&all, &fresh, joule, 1.6e5, [900.0, 2_600.0]).unwrap();
    println!("{:.1} °C", kelvin - 273.15);
    keeps_its_atoms(&fresh, &gas);
    assert!((heat(&gas, kelvin).unwrap() / joule - 1.0).abs() < 1e-9);
    // Warmer air makes a hotter flame.
    let warmer = joule + 1e6;
    assert!(
        adiabatic(&all, &fresh, warmer, 1.6e5, [900.0, 2_600.0])
            .unwrap()
            .0
            > kelvin
    );
    // A gas that holds less than it would at the lower end has no such temperature.
    assert!(adiabatic(&all, &fresh, joule - 1e9, 1.6e5, [900.0, 2_600.0]).is_err());
}

#[test]
fn sulfur_boils_where_it_should() {
    let mut last = 0.0;
    for kelvin in [390.0, 420.0, 432.0, 440.0, 500.0, 600.0, 700.0, 717.0] {
        let all: f64 = over_liquid(kelvin).unwrap().iter().sum();
        assert!(all > last, "{all} Pa at {kelvin} K");
        last = all;
    }
    // Sulfur boils at 717.824 K under one atmosphere (NIST-JANAF tables, 1998). The records give 0.91 atm at 717 K, where that point asks for some 0.99.
    println!("{:.4} atm at 717 K", last / 101_325.0);
    assert!((0.88..1.0).contains(&(last / 101_325.0)));
    // Most of the vapor is S8, S6 and S7, and hardly any is S2.
    let cold = over_liquid(430.0).unwrap();
    let all: f64 = cold.iter().sum();
    assert!(cold[6] > cold[4] && cold[4] > cold[5] && cold[0] < 1e-3 * all);
}

#[test]
fn a_condenser_leaves_what_the_liquid_lets_go() {
    let hot = feed(&[(H2S, 2.0), (H2O, 30.0), (N2, 60.0), (S2, 8.0)]);
    let (gas, liquid) = condensed(&hot, 433.15, 1.4e5).unwrap();
    assert!((free_sulfur(&gas) + liquid - 16.0).abs() < 1e-12 * 16.0);
    let all: f64 = gas.iter().sum();
    for (i, full) in over_liquid(433.15).unwrap().into_iter().enumerate() {
        let pressure = gas[S2 + i] / all * 1.4e5;
        assert!((pressure / full - 1.0).abs() < 1e-12);
    }
    // Hot enough, all of it stays vapor, and its molecules agree with each other.
    let (gas, liquid) = condensed(&hot, 650.0, 1.4e5).unwrap();
    assert_eq!(liquid, 0.0);
    assert!((free_sulfur(&gas) / 16.0 - 1.0).abs() < 1e-12);
    let molecules: Vec<usize> = (S2..GASES.len()).collect();
    assert!(gain(&molecules, &gas, 650.0, 1.4e5) < 1e-9);
}

#[test]
fn the_records_agree_with_those_of_the_network() {
    for kelvin in [320.0, 700.0, 1_400.0] {
        let here = record(H2S).enthalpy(kelvin).unwrap();
        assert_eq!(here, hydrogen_sulfide().enthalpy(kelvin).unwrap());
        assert!((heat(&feed(&[(H2S, 1.0)]), kelvin).unwrap() - here).abs() < 1e-6);
    }
    let one = liquid_record(8.0).enthalpy(408.15).unwrap();
    assert!((one - 8.0 * liquid_heat(408.15).unwrap()).abs() < 1e-6);
}

#[test]
fn what_the_records_do_not_cover_is_refused() {
    let gas = burner();
    let all: Vec<usize> = (0..GASES.len()).collect();
    let refused = |found: Result<Moles, GasError>| found.unwrap_err().refusal_code();
    assert_eq!(refused(equilibrium(&all, &gas, 299.0, 1e5)), Some(106));
    assert_eq!(
        refused(equilibrium(&all, &gas, RANGE_K[1] + 1.0, 1e5)),
        Some(106)
    );
    assert_eq!(refused(equilibrium(&all, &gas, 900.0, 0.0)), Some(106));
    assert_eq!(refused(equilibrium(&all, &gas, f64::NAN, 1e5)), Some(106));
    assert_eq!(over_liquid(380.0).unwrap_err().refusal_code(), Some(106));
    assert_eq!(over_liquid(718.0).unwrap_err().refusal_code(), Some(106));
    assert_eq!(heat(&gas, 200.0).unwrap_err().refusal_code(), Some(106));
}
