//! Gas that is compressed, burns methane and expands (RC-33.39). `forl-flowsheet`'s test `gas_turbine` holds the same laws against a measured machine.

use forl_thermo_bridge::expansion::{HotGas, METHANE_KG, choked};
use forl_thermo_bridge::gas::{GasData, GasError};

fn gas() -> HotGas {
    HotGas::new(&GasData::gri30().unwrap()).unwrap()
}

fn refused(error: GasError) -> &'static str {
    assert_eq!(error.refusal_code(), Some(106));
    match error {
        GasError::OutsideDomain { variable, .. } => variable,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_change_without_losses_can_be_taken_back() {
    let (gas, air) = (gas(), HotGas::air(0.01));
    for ratio in [1.5, 12.0, 30.0] {
        let hot = gas.lossless(&air, 288.15, ratio).unwrap();
        let back = gas.lossless(&air, hot, 1.0 / ratio).unwrap();
        assert!((back - 288.15).abs() < 1e-6, "{ratio}: {back}");
        // Air has a heat capacity between 7/2 and 9/2 R in this range, so the temperature rises less than with 7/2.
        assert!(
            hot < 288.15 * ratio.powf(2.0 / 7.0) * 1.001 && hot > 288.15 * ratio.powf(2.0 / 9.0)
        );
    }
    assert_eq!(gas.lossless(&air, 288.15, 1.0).unwrap().round(), 288.0);
}

#[test]
fn entropy_is_heat_over_temperature() {
    let (gas, air) = (gas(), HotGas::air(0.01));
    // Across 300 K, where a record begins, and across 1000 K, where its two ranges meet.
    for kelvin in [230.0, 299.99, 640.0, 999.99, 1_500.0] {
        let step = 0.02;
        let heat = gas.enthalpy(&air, kelvin + step).unwrap() - gas.enthalpy(&air, kelvin).unwrap();
        let entropy =
            gas.entropy(&air, kelvin + step).unwrap() - gas.entropy(&air, kelvin).unwrap();
        let middle = kelvin + step / 2.0;
        assert!((entropy * middle / heat - 1.0).abs() < 1e-5, "{kelvin}");
    }
}

#[test]
fn a_flame_keeps_its_atoms_and_its_heat() {
    let (gas, air) = (gas(), HotGas::air(0.0));
    let came = gas.enthalpy(&air, 600.0).unwrap();
    let (methane, burned) = gas.burn(&air, came, 1_400.0).unwrap();
    assert!((burned[3] - air[3] - methane).abs() < 1e-12);
    assert!((burned[4] - 2.0 * methane).abs() < 1e-12);
    assert!((air[1] - burned[1] - 2.0 * methane).abs() < 1e-12);
    let left = gas.enthalpy(&burned, 1_400.0).unwrap();
    // Methane at 25 °C carries its heat of formation, -74.6 kJ/mol, within 0.1.
    assert!(
        (left - came + 74_600.0 * methane).abs() < 100.0 * methane,
        "{left} {came}"
    );
    assert!((gas.temperature(&burned, left).unwrap() - 1_400.0).abs() < 1e-6);
    assert!((METHANE_KG - 0.016_043).abs() < 1e-6);
}

#[test]
fn what_cannot_burn_or_is_out_of_range_is_refused() {
    let (gas, air) = (gas(), HotGas::air(0.0));
    let cold = gas.enthalpy(&air, 300.0).unwrap();
    let hot = gas.enthalpy(&air, 1_500.0).unwrap();
    // Hotter already than it should become, and nitrogen with hardly any oxygen.
    assert_eq!(
        refused(gas.burn(&air, hot, 1_400.0).unwrap_err()),
        "methane_mol"
    );
    let stale = [1.0, 0.02, 0.0, 0.0, 0.0];
    let cold_stale = gas.enthalpy(&stale, 300.0).unwrap();
    assert_eq!(
        refused(gas.burn(&stale, cold_stale, 1_400.0).unwrap_err()),
        "methane_mol"
    );
    assert!(gas.burn(&air, cold, 1_400.0).is_ok());
    assert_eq!(
        refused(gas.enthalpy(&air, 199.0).unwrap_err()),
        "temperature_k"
    );
    assert_eq!(
        refused(gas.entropy(&air, 2_001.0).unwrap_err()),
        "temperature_k"
    );
    assert_eq!(
        refused(gas.lossless(&air, 300.0, 0.0).unwrap_err()),
        "pressure_ratio"
    );
    assert_eq!(
        refused(gas.lossless(&air, 300.0, f64::NAN).unwrap_err()),
        "pressure_ratio"
    );
}

#[test]
fn a_choked_nozzle_passes_more_when_pressed_and_less_when_hot() {
    assert_eq!(choked(0.01, 1e6, 1_600.0), 250.0);
    assert_eq!(choked(0.01, 2e6, 1_600.0), 500.0);
    assert_eq!(choked(0.01, 1e6, 400.0), 500.0);
}
