//! FrankenSim's water at the bridge, against the table its source prints.
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::water::{STEAM_K, Saturation, Steam, steam_j_kg};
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

/// The same table: kelvin, pascal, J/(kg K).
#[test]
fn steam_has_the_entropies_its_source_prints() {
    for (kelvin, pascal, printed) in [
        (300.0, 3_500.0, 8_522.389_67),
        (700.0, 3_500.0, 10_174.999_6),
        (700.0, 30.0e6, 5_175.402_98),
    ] {
        let found = Steam::at(kelvin, pascal).unwrap();
        assert!((found.j_kg_k - printed).abs() <= 5e-5, "{found:?}");
        assert_eq!(found.j_kg, steam_j_kg(kelvin, pascal).unwrap());
        assert_eq!(
            (found.kelvin, found.pascal, found.dry),
            (kelvin, pascal, 1.0)
        );
    }
}

/// Table 36 of the same release: pascal, K. Half dry steam stands there, whichever way it is asked for.
#[test]
fn wet_steam_stands_at_the_boiling_point_that_its_source_prints() {
    for (pascal, printed) in [
        (0.1e6, 372.755_919),
        (1.0e6, 453.035_632),
        (10.0e6, 584.149_488),
    ] {
        let edges = [2.0e6, 2.6e6].map(|j_kg| Steam::with_heat(j_kg, pascal).unwrap());
        for wet in edges {
            assert!((wet.kelvin - printed).abs() <= 5e-7, "{wet:?}");
            assert!(wet.dry > 0.0 && wet.dry < 1.0, "{wet:?}");
            let back = Steam::with_entropy(wet.j_kg_k, pascal).unwrap();
            assert!((back.j_kg - wet.j_kg).abs() < 1e-6, "{back:?}");
        }
        // Where two phases stand together, heat and entropy grow alike: by the temperature.
        let [low, high] = edges;
        let slope = (high.j_kg - low.j_kg) / (high.j_kg_k - low.j_kg_k);
        assert!((slope / printed - 1.0).abs() < 1e-5, "{slope}");
    }
}

/// At constant entropy the enthalpy grows with the pressure by the specific volume, which table 15 prints too, in m³/kg.
#[test]
fn an_ideal_fall_gives_the_volume_that_its_source_prints() {
    for (kelvin, pascal, volume) in [
        (300.0, 3_500.0, 39.491_386_6),
        (700.0, 3_500.0, 92.301_589_8),
    ] {
        let above = Steam::at(kelvin, pascal).unwrap();
        let above = Steam::with_entropy(above.j_kg_k, 1.001 * pascal).unwrap();
        let below = above.falls_to(0.999 * pascal).unwrap();
        assert_eq!((above.dry, below.dry), (1.0, 1.0));
        let found = (above.j_kg - below.j_kg) / (0.002 * pascal);
        assert!((found / volume - 1.0).abs() < 1e-6, "{found} {volume}");
    }
}

/// Steam of FORL's boilers gets wet on its fall. The two ways to find it meet there, and it can start from just there.
#[test]
fn an_ideal_fall_does_not_jump_where_steam_gets_wet() {
    let steam = Steam::at(643.15, 3_951_325.0).unwrap();
    let (mut dry, mut wet) = (4.5e5, 1.48e6);
    assert!(steam.falls_to(dry).unwrap().dry < 1.0);
    assert!(steam.falls_to(wet).unwrap().dry == 1.0);
    while wet - dry > 1e-3 {
        let middle = f64::midpoint(wet, dry);
        if steam.falls_to(middle).unwrap().dry < 1.0 {
            dry = middle;
        } else {
            wet = middle;
        }
    }
    let [below, above] = [dry, wet].map(|pascal| steam.falls_to(pascal).unwrap());
    println!("gets wet at {wet:.1} Pa, {:.4} K", above.kelvin);
    assert!(
        (above.j_kg - below.j_kg).abs() < 0.01,
        "{above:?} {below:?}"
    );
    assert!((above.kelvin - below.kelvin).abs() < 1e-5);
    assert!((above.dry - below.dry).abs() < 1e-6);
    let on = above.falls_to(5_000.0).unwrap();
    let whole = steam.falls_to(5_000.0).unwrap();
    assert!((on.j_kg - whole.j_kg).abs() < 1e-5, "{on:?} {whole:?}");
}

#[test]
fn dry_steam_is_found_again_from_its_heat_and_its_entropy() {
    for (kelvin, pascal) in [(480.0, 1.0e6), (643.15, 3_951_325.0), (1_070.0, 2_000.0)] {
        let steam = Steam::at(kelvin, pascal).unwrap();
        for found in [
            Steam::with_heat(steam.j_kg, pascal),
            Steam::with_entropy(steam.j_kg_k, pascal),
        ] {
            let found = found.unwrap();
            assert!((found.kelvin - kelvin).abs() < 1e-8, "{found:?}");
        }
    }
}

#[test]
fn what_no_steam_can_be_is_refused() {
    let steam = Steam::at(643.15, 3_951_325.0).unwrap();
    for outside in [
        // A fall upwards, to nothing, and to where ice begins.
        steam.falls_to(4.0e6),
        steam.falls_to(0.0),
        steam.falls_to(500.0),
        steam.falls_to(f64::NAN),
        // Water alone, and steam hotter than the equation reaches.
        Steam::with_heat(1.0e5, 1.0e5),
        Steam::with_heat(4.2e6, 1.0e5),
        Steam::with_heat(f64::NAN, 1.0e5),
        Steam::with_entropy(1.2e4, 1.0e5),
        Steam::with_entropy(5.0e3, 18.0e6),
        Steam::at(500.0, 3.0e6),
    ] {
        let error = outside.unwrap_err();
        assert!(matches!(error, GasError::OutsideDomain { .. }), "{error}");
        assert_eq!(error.refusal_code(), Some(106));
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
