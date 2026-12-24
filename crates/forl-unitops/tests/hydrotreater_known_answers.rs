//! The desulfurization law has the declared space-velocity exponent and the declared effect of refractory sulfur.

use forl_unitops::hydrotreater::{HdsCoefficients, HdsDomain, HdsKinetics, HydrotreaterConditions};

const REFERENCE_K: f64 = 623.15;
const ACTIVATION_K: f64 = 12_027.0;
const FEED_PPMW: f64 = 10_000.0;

/// Order 1.5, so that S_out^(-1/2) = S_in^(-1/2) + rate / 2 / LHSV^beta / (1 + 8 r). Here S_in^(-1/2) = 0.01 and
/// rate / 2 = 0.19.
fn law(lhsv_exponent: f64) -> HdsKinetics {
    HdsKinetics::new(
        HdsCoefficients {
            order: 1.5,
            rate_at_reference: 0.38,
            activation_temperature_k: ACTIVATION_K,
            reference_temperature_k: REFERENCE_K,
            reference_hydrogen_pressure_pa: 5_000_000.0,
            hydrogen_pressure_order: 1.0,
            lhsv_exponent,
            refractory_inhibition: 8.0,
        },
        HdsDomain {
            temperature_k: [550.0, 700.0],
            hydrogen_partial_pressure_pa: [1_000_000.0, 15_000_000.0],
            lhsv_per_hour: [0.1, 10.0],
            inlet_sulfur_ppmw: [0.0, 1_000_000.0],
        },
    )
    .unwrap()
}

fn outlet(law: &HdsKinetics, lhsv_per_hour: f64, refractory: f64, temperature_k: f64) -> f64 {
    let conditions = HydrotreaterConditions {
        temperature_k,
        hydrogen_partial_pressure_pa: 5_000_000.0,
        lhsv_per_hour,
        activity: 1.0,
    };
    law.evaluate(FEED_PPMW, refractory, conditions)
        .unwrap()
        .outlet_sulfur_ppmw
}

fn near(found: f64, expected: f64) {
    assert!((found / expected - 1.0).abs() < 1e-12, "{found} {expected}");
}

#[test]
fn space_velocity_enters_with_its_declared_exponent() {
    for (exponent, lhsv, expected) in [
        // 1 / (0.01 + 0.19)^2, whatever the exponent.
        (0.5, 1.0, 25.0),
        (1.0, 1.0, 25.0),
        // 4^0.5 = 2, so 1 / (0.01 + 0.19 / 2)^2 = 1 / 0.105^2.
        (0.5, 4.0, 90.702_947_845_805),
        // An exponent of 1 gives the same at LHSV 2, and 1 / (0.01 + 0.19 / 4)^2 = 1 / 0.0575^2 at 4.
        (1.0, 2.0, 90.702_947_845_805),
        (1.0, 4.0, 302.457_466_918_714_5),
    ] {
        near(outlet(&law(exponent), lhsv, 0.0, REFERENCE_K), expected);
    }
}

#[test]
fn refractory_sulfur_divides_the_rate_by_one_plus_eight_times_its_share() {
    let law = law(0.5);
    for (share, lhsv, expected) in [
        // 1 + 8/4 = 3: 1 / (0.01 + 0.19 / 3)^2.
        (0.25, 1.0, 185.950_413_223_140_5),
        // 1 + 8/2 = 5: 1 / 0.048^2.
        (0.5, 1.0, 434.027_777_777_777_8),
        // 1 + 8 = 9: 1 / (0.01 + 0.19 / 9)^2.
        (1.0, 1.0, 1_033.163_265_306_122),
        // Together with a fourfold space velocity, 5 * 2 = 10: 1 / 0.029^2.
        (0.5, 4.0, 1_189.060_642_092_747),
    ] {
        near(outlet(&law, lhsv, share, REFERENCE_K), expected);
    }
}

#[test]
fn a_temperature_that_doubles_the_rate_makes_up_for_twice_the_space_velocity() {
    let law = law(1.0);
    // exp(E/R (1/T1 - 1/T2)) = 2.
    let hotter = 1.0 / (1.0 / REFERENCE_K - std::f64::consts::LN_2 / ACTIVATION_K);
    near(outlet(&law, 2.0, 0.0, hotter), 25.0);
    // It makes up for a refractory share of 1/8, too: 1 + 8/8 = 2.
    near(outlet(&law, 1.0, 0.125, hotter), 25.0);
}
