//! ASTM D1160 against the example of Riazi's table 3.13, there and back, and what is refused (RC-33.53).

use forl_assay::d1160::{Correction, D1160Error, SHARES};
use forl_assay::vacuum::{AbsoluteMmHg, ObservedTemp, VacuumObservation, WatsonFactor};

const ZERO_C: f64 = 273.15;

/// °C at 10 mm Hg as K at one atmosphere.
fn normal(celsius: f64) -> f64 {
    let seen = VacuumObservation {
        temperature: ObservedTemp::from_millikelvin(((celsius + ZERO_C) * 1e3).round() as i64)
            .unwrap(),
        pressure: AbsoluteMmHg::new(10.0).unwrap(),
        watson: WatsonFactor::new(12.0).unwrap(),
    };
    seen.atmospheric_tbp().unwrap().kelvin()
}

/// 150, 205 and 250 °C at 10, 30 and 50 vol% become 142.5, 200.9 and 250. The start is not part of the example.
#[test]
fn the_books_example() {
    let correction = Correction::of_d1160([100.0, 150.0, 205.0, 250.0].map(normal)).unwrap();
    let [_, tenth, third, half] = correction.at_shares();
    assert!((150.0 + tenth - 142.5).abs() < 0.05, "{tenth}");
    assert!((205.0 + third - 200.9).abs() < 0.05, "{third}");
    assert_eq!(half, 0.0);
    // A temperature goes to 10 mm Hg, is corrected there, and comes back.
    let boils = correction.to_true(normal(205.0), 0.3);
    assert!((boils - normal(205.0 + third)).abs() < 1e-3);
    assert_eq!(
        correction.to_true(normal(290.0), 0.7).round(),
        normal(290.0).round()
    );
}

#[test]
fn there_and_back() {
    for printed in [
        [488.0, 565.0, 625.0, 700.0],
        [600.0, 640.0, 700.0, 760.0],
        [500.0, 520.0, 530.0, 545.0],
    ] {
        let there = Correction::of_d1160(printed).unwrap();
        let boils = std::array::from_fn(|i| there.to_true(printed[i], SHARES[i]));
        let back = Correction::of_true(boils).unwrap();
        for (i, share) in SHARES.into_iter().enumerate() {
            assert!(
                (back.to_d1160(boils[i], share) - printed[i]).abs() < 1e-6,
                "{printed:?} at {share}"
            );
        }
        // Between two of the shares the correction runs in a straight line, at 10 mm Hg.
        let middle = 0.5 * (printed[1] + printed[2]);
        assert!((back.to_d1160(there.to_true(middle, 0.2), 0.2) - middle).abs() < 1e-6);
    }
}

#[test]
fn refusals() {
    let unordered = Correction::of_d1160([500.0, 560.0, 560.0, 640.0]).unwrap_err();
    assert_eq!(unordered, D1160Error::Unordered { point: 2 });
    assert_eq!(unordered.refusal_code(), Some(105));
    assert_eq!(unordered.to_string(), "Unordered { point: 2 }");
    assert_eq!(
        Correction::of_d1160([500.0, f64::NAN, 600.0, 640.0]),
        Err(D1160Error::OutsideRange { point: 1 })
    );
    // The equations keep neighbours 0.3 K apart at least.
    let narrow = Correction::of_true([500.0, 560.0, 560.1, 640.0]).unwrap_err();
    assert_eq!(narrow, D1160Error::TooNarrow { point: 1 });
    assert_eq!(narrow.refusal_code(), None);
}
