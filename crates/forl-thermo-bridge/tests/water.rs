//! FrankenSim's water at the bridge, against the table its source prints.
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::water::{STEAM_K, Saturation, steam_j_kg};
use forl_types::Refusal;

/// IAPWS SR1-86(1992), Table 1 (https://iapws.org/public/documents/6dGkr/Supp-sat.pdf, read 2026-12-22): kelvin, pascal,
/// kg/m³ and J/kg of the liquid, J/kg of the steam; then half of each one's last printed digit.
const TABLE: [([f64; 5], [f64; 4]); 2] = [
    (
        [273.16, 611.657, 999.789, 0.611786, 2_500.5e3],
        [5e-4, 5e-4, 5e-7, 50.0],
    ),
    (
        [373.1243, 0.101325e6, 958.365, 419.05e3, 2_675.7e3],
        [0.5, 5e-4, 5.0, 50.0],
    ),
];

#[test]
fn saturated_water_has_the_values_its_source_prints() {
    for ([kelvin, pascal, density, liquid, steam], half_digit) in TABLE {
        let found = Saturation::at_temperature(kelvin).unwrap();
        let pairs = [
            (found.pressure_pa, pascal),
            (found.liquid_kg_m3, density),
            (found.liquid_j_kg, liquid),
            (found.vapor_j_kg, steam),
        ];
        for ((value, printed), tolerance) in pairs.into_iter().zip(half_digit) {
            assert!(
                (value - printed).abs() <= tolerance,
                "{kelvin} K: {value}, printed {printed}"
            );
        }
        assert_eq!(found.latent_j_kg(), found.vapor_j_kg - found.liquid_j_kg);
    }
}

#[test]
fn the_boiling_point_inverts_the_vapor_pressure() {
    for kelvin in [280.0, 373.15, 420.0, 600.0] {
        let there = Saturation::at_temperature(kelvin).unwrap();
        let back = Saturation::at_pressure(there.pressure_pa).unwrap();
        assert!(
            (back.temperature_k - kelvin).abs() < 1e-7,
            "{kelvin}: {back:?}"
        );
    }
}

/// IAPWS R7-97(2012), Table 15 (https://iapws.org/public/documents/UWTF-/IF97-Rev.pdf, read 2026-12-23): kelvin, pascal, J/kg.
#[test]
fn steam_has_the_enthalpies_its_source_prints() {
    for (kelvin, pascal, printed) in [
        (300.0, 3_500.0, 2_549_911.45),
        (700.0, 3_500.0, 3_335_683.75),
        (700.0, 30.0e6, 2_631_494.74),
    ] {
        let found = steam_j_kg(kelvin, pascal).unwrap();
        assert!(
            (found - printed).abs() <= 5e-3,
            "{found}, printed {printed}"
        );
    }
}

/// Two formulations of IAPWS meet where water boils. They put the boiling pressure a little apart, hence the small step below it.
#[test]
fn steam_begins_where_water_boils() {
    for kelvin in [300.0, 373.15, 450.0, 523.0, 600.0] {
        let boiling = Saturation::at_temperature(kelvin).unwrap();
        let steam = steam_j_kg(kelvin, 0.999 * boiling.pressure_pa).unwrap();
        let apart = steam - boiling.vapor_j_kg;
        println!("{kelvin} K: IF97 less SR1-86 {apart:.0} J/kg");
        assert!(apart.abs() < 2_000.0, "{kelvin}: {apart}");
    }
}

#[test]
fn water_and_the_dense_fluid_are_no_steam() {
    let boils = Saturation::at_temperature(500.0).unwrap().pressure_pa;
    for outside in [
        steam_j_kg(270.0, 100.0),
        steam_j_kg(1_100.0, 1.0e5),
        steam_j_kg(f64::NAN, 1.0e5),
        steam_j_kg(500.0, 1.01 * boils),
        steam_j_kg(640.0, 25.0e6),
        steam_j_kg(STEAM_K[1], 101.0e6),
        steam_j_kg(500.0, 0.0),
    ] {
        let error = outside.unwrap_err();
        assert!(matches!(error, GasError::OutsideDomain { .. }), "{error}");
        assert_eq!(error.refusal_code(), Some(106));
    }
}

#[test]
fn ice_and_the_critical_point_are_refused() {
    for outside in [
        Saturation::at_temperature(270.0),
        Saturation::at_temperature(650.0),
        Saturation::at_temperature(f64::NAN),
        Saturation::at_pressure(0.0),
        Saturation::at_pressure(23.0e6),
        Saturation::at_pressure(f64::NAN),
    ] {
        let error = outside.unwrap_err();
        assert!(matches!(error, GasError::OutsideDomain { .. }), "{error}");
        assert_eq!(error.refusal_code(), Some(106));
    }
}

/// IF97's equation for steam ends at 1073.15 K. Beyond it the refusal says what left the range, how far, and what would do.
#[test]
fn outside_its_range_steam_names_the_variable_and_the_limits() {
    let error = steam_j_kg(1_100.0, 1.0e5).unwrap_err();
    assert_eq!(
        error,
        GasError::OutsideDomain {
            variable: "steam_temperature_k",
            value: 1_100.0,
            supported: [273.16, 1_073.15],
        }
    );
    assert_eq!(error.refusal_code(), Some(106));
    let refusal = Refusal::new(106, None, "forl-thermo-bridge", error.to_string()).unwrap();
    assert_eq!(refusal.key(), "outside_validity_box");
    assert_eq!(refusal.exit().value(), 3);
    for part in ["steam_temperature_k", "1100", "273.16", "1073.15"] {
        assert!(refusal.what().contains(part), "{}", refusal.what());
    }
}
