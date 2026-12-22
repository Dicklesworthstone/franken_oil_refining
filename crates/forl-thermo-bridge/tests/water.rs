//! FrankenSim's water at the bridge, against the table its source prints.
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::water::Saturation;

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
