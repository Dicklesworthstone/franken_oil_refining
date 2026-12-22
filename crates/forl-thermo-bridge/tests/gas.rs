//! FrankenSim's gas data against values printed elsewhere, and the bridge's refusals.
use forl_thermo_bridge::gas::{GasData, GasError};

const REFORMING: [(&str, i128); 4] = [("CH4", -1), ("H2O", -1), ("CO", 1), ("H2", 3)];
const SHIFT: [(&str, i128); 4] = [("CO", -1), ("H2O", -1), ("CO2", 1), ("H2", 1)];

/// log10 of each compound's formation constant at 1000 K: NIST-JANAF Thermochemical Tables C-067, H-064, C-093 and C-095
/// (https://janaf.nist.gov/tables/C-067.txt and so on, read 2026-12-22). Hydrogen is the reference state: zero.
const JANAF_LOG10_KF_1000_K: [(&str, f64); 4] = [
    ("CH4", -1.018),
    ("H2O", 10.060),
    ("CO", 10.461),
    ("CO2", 20.679),
];

#[test]
fn reaction_constants_agree_with_the_janaf_tables() {
    let gas = GasData::gri30().unwrap();
    for reaction in [REFORMING, SHIFT] {
        let janaf: f64 = reaction
            .iter()
            .map(|(name, n)| {
                let formation = JANAF_LOG10_KF_1000_K.iter().find(|(s, _)| s == name);
                *n as f64 * formation.map_or(0.0, |(_, log10)| *log10)
            })
            .sum::<f64>()
            * std::f64::consts::LN_10;
        let found = gas.log_k(1000.0, &reaction).unwrap();
        println!("ln K(1000 K) {reaction:?}: {found:.4}, JANAF {janaf:.4}");
        assert!((found - janaf).abs() < 0.05, "{found} against {janaf}");
    }
}

#[test]
fn an_equilibrium_satisfies_its_own_reaction_constants_and_keeps_its_atoms() {
    let gas = GasData::gri30().unwrap();
    let (kelvin, atm) = (1100.0, 25.0);
    let feed = [("CH4", 1.0), ("H2O", 3.0), ("N2", 0.1)];
    let out = gas.equilibrium(kelvin, atm * 101_325.0, &feed).unwrap();
    let total: f64 = out.species.iter().map(|(_, mol)| mol).sum();
    for reaction in [REFORMING, SHIFT] {
        let quotient: f64 = reaction
            .iter()
            .map(|(name, n)| *n as f64 * (out.mol(name) / total * atm).ln())
            .sum();
        let constant = gas.log_k(kelvin, &reaction).unwrap();
        assert!((quotient - constant).abs() < 1e-7, "{quotient} {constant}");
    }
    let carbon = out.mol("CH4") + out.mol("CO") + out.mol("CO2");
    assert!((carbon - 1.0).abs() < 1e-3, "{carbon}");
}

#[test]
fn heat_of_reaction_is_the_difference_of_two_enthalpies() {
    // CH4 + H2O -> CO + 3 H2, from the same tables at 298.15 K: -110.527 + 74.873 + 241.826 = 206.172 kJ/mol.
    let gas = GasData::gri30().unwrap();
    let before = gas
        .enthalpy_j(300.0, &[("CH4", 1.0), ("H2O", 1.0)])
        .unwrap();
    let after = gas.enthalpy_j(300.0, &[("CO", 1.0), ("H2", 3.0)]).unwrap();
    assert!(
        (after - before - 206_172.0).abs() < 500.0,
        "{}",
        after - before
    );
}

#[test]
fn what_the_data_do_not_cover_is_refused() {
    let gas = GasData::gri30().unwrap();
    let cold = gas.equilibrium(250.0, 1e5, &[("CH4", 1.0)]).unwrap_err();
    assert_eq!(cold.refusal_code(), Some(106));
    let vacuum = gas.equilibrium(900.0, 0.0, &[("CH4", 1.0)]).unwrap_err();
    assert_eq!(vacuum.refusal_code(), Some(106));
    assert_eq!(
        gas.equilibrium(900.0, 1e5, &[("H2S", 1.0)]).unwrap_err(),
        GasError::UnknownSpecies("H2S".into())
    );
    let unbalanced = gas.log_k(900.0, &[("CH4", -1), ("CO", 1), ("H2", 2)]);
    assert!(
        matches!(unbalanced, Err(GasError::Refused(_))),
        "{unbalanced:?}"
    );
}
