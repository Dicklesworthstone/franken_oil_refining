//! The reforming gases of FrankenSim against NASA's fits of measured values and against the bank they come from.
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::reforming::{GASES, PerGas, ReformingGas};

/// `gas property low_k high_k values`. NASA's viscosities and conductivities are fits: ln(value) = a ln T + b/T + c/T² + d,
/// in micropoise and µW/(cm K).
const RECORDS: &str = include_str!("../../../tests/fixtures/plant/reforming_records.tsv");

fn nasa(gas: &str, property: &str, kelvin: f64) -> f64 {
    let row = RECORDS
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|row| {
            let [low, high] = [2, 3].map(|i| row[i].parse::<f64>().unwrap());
            row[0] == gas && row[1] == property && (low..=high).contains(&kelvin)
        })
        .unwrap();
    let values: Vec<f64> = row[4].split(' ').map(|x| x.parse().unwrap()).collect();
    let [a, b, c, d] = values[..] else {
        panic!("{gas} {property}: {values:?}")
    };
    (a * kelvin.ln() + b / kelvin + c / (kelvin * kelvin) + d).exp()
}

fn gas() -> ReformingGas {
    ReformingGas::new(&GasData::gri30().unwrap()).unwrap()
}

/// Steam is polar, and the theory does not know it.
#[test]
fn kinetic_theory_lies_near_nasas_fits() {
    let gas = gas();
    for kelvin in [800.0, 950.0, 1100.0] {
        let found = gas.transport(kelvin, 3e6, &[1.0; GASES.len()]).unwrap();
        for (i, name) in GASES.into_iter().enumerate() {
            let viscosity = found.pure_viscosity[i] / (nasa(name, "viscosity", kelvin) * 1e-7);
            let conductivity =
                found.pure_conductivity[i] / (nasa(name, "conductivity", kelvin) * 1e-4);
            println!("{name} {kelvin} K: {viscosity:.3} {conductivity:.3}");
            let [thick, warm] = match name {
                "H2O" => [1.12..1.18, 1.22..1.36],
                _ => [0.95..1.01, 0.81..0.99],
            };
            assert!(thick.contains(&viscosity) && warm.contains(&conductivity));
        }
    }
}

/// Marrero and Mason, Gaseous Diffusion Coefficients, J. Phys. Chem. Ref. Data 1, 3 (1972), table 13, page 35
/// (https://srd.nist.gov/jpcrdreprint/1.3253094.pdf, read 2026-12-22). They fitted measured values by
/// ln(p D) = ln A + s ln T - S/T, in atm, cm²/s and K. The four pairs here are good beyond 1000 K. Then the theory's value
/// over theirs.
const MEASURED: [(&str, &str, [f64; 3], f64); 4] = [
    ("CH4", "H2", [3.13e-5, 1.765, 0.0], 0.91),
    ("CH4", "N2", [1.00e-5, 1.750, 0.0], 1.00),
    ("CO2", "N2", [3.15e-5, 1.570, 113.6], 0.90),
    ("CO2", "H2O", [9.24e-5, 1.500, 307.9], 0.77),
];

#[test]
fn gases_diffuse_as_measured_except_through_steam() {
    let found = gas()
        .transport(1000.0, 101_325.0, &[1.0; GASES.len()])
        .unwrap();
    let place = |name: &str| GASES.iter().position(|gas| *gas == name).unwrap();
    for (a, b, [factor, power, cold], expected) in MEASURED {
        let measured = factor * 1000_f64.powf(power) * (-cold / 1000.0).exp() * 1e-4;
        let ratio = found.diffusivity[place(a)][place(b)] / measured;
        assert!((ratio - expected).abs() < 0.01, "{a} in {b}: {ratio}");
        assert_eq!(
            found.diffusivity[place(a)][place(b)],
            found.diffusivity[place(b)][place(a)]
        );
    }
}

#[test]
fn heats_are_those_of_the_full_bank() {
    let bank = GasData::gri30().unwrap();
    let six = ReformingGas::new(&bank).unwrap();
    for kelvin in [500.0, 773.15, 1100.0, 1400.0] {
        let at = six.caloric(kelvin).unwrap();
        for (i, name) in GASES.into_iter().enumerate() {
            let known = bank.enthalpy_j(kelvin, &[(name, 1.0)]).unwrap();
            assert!((at.enthalpy_j[i] - known).abs() < 1e-6, "{name} {kelvin} K");
        }
        let change: PerGas = [-1.0, 1.0, 0.0, 3.0, -1.0, 0.0];
        let gibbs: f64 = change.iter().zip(at.gibbs_j).map(|(n, g)| n * g).sum();
        let known = bank
            .log_k(kelvin, &[("CH4", -1), ("H2O", -1), ("CO", 1), ("H2", 3)])
            .unwrap();
        assert!((-gibbs / (8.314_462_618 * kelvin) - known).abs() < 1e-9);
    }
}

#[test]
fn a_state_outside_the_range_is_refused() {
    let gas = gas();
    let even = [1.0; GASES.len()];
    for refused in [
        gas.caloric(1500.0).err(),
        gas.transport(400.0, 3e6, &even).err(),
        gas.transport(900.0, 6e6, &even).err(),
    ] {
        assert_eq!(refused.unwrap().refusal_code(), Some(106));
    }
    assert!(matches!(
        gas.caloric(f64::NAN),
        Err(GasError::OutsideDomain { .. })
    ));
}
