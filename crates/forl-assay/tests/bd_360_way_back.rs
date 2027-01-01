//! BD-360: from a TBP curve back to the D86 curve that the API's procedure would have turned into it.

use forl_assay::d86::{D86Error, D86VolumeTemperaturesF};

/// A diesel's D86 curve, °F, and the registered one of ORC-05 (registries/oracles.toml).
const DIESEL: [f64; 7] = [350.0, 380.0, 404.0, 433.0, 469.0, 511.0, 540.0];
const REGISTERED: [f64; 7] = [91.0, 128.0, 174.0, 218.0, 267.0, 330.0, 415.0];

#[test]
fn there_and_back_is_the_same_curve() {
    for curve in [DIESEL, REGISTERED] {
        let d86 = D86VolumeTemperaturesF::new(curve).unwrap();
        let tbp = *d86.to_tbp().unwrap().tbp_fahrenheit();
        let back = D86VolumeTemperaturesF::from_tbp(tbp).unwrap();
        for (found, given) in back.fahrenheit().iter().zip(curve) {
            assert!((found - given).abs() < 1e-9, "{found}, not {given}");
        }
        // And the other way round.
        let again = *back.to_tbp().unwrap().tbp_fahrenheit();
        for (found, given) in again.iter().zip(tbp) {
            assert!((found - given).abs() < 1e-9, "{found}, not {given}");
        }
    }
}

/// By hand, with the procedure's constants: the median (500 / 0.87180)^(1/1.0258), and a gap of 50 °F over 30 to 50 % from
/// (50 / 3.0305)^(1/0.80076).
#[test]
fn one_median_and_one_gap_by_hand() {
    let tbp = [300.0, 350.0, 450.0, 500.0, 550.0, 620.0, 660.0];
    let back = D86VolumeTemperaturesF::from_tbp(tbp).unwrap();
    let f = back.fahrenheit();
    assert!((f[3] - 488.846).abs() < 0.01, "{}", f[3]);
    assert!((f[3] - f[2] - 33.142).abs() < 0.01, "{}", f[3] - f[2]);
}

#[test]
fn what_the_procedure_does_not_reach_has_no_way_back() {
    let refused = |tbp: [f64; 7]| D86VolumeTemperaturesF::from_tbp(tbp).unwrap_err();
    let diesel = D86VolumeTemperaturesF::new(DIESEL).unwrap();
    let tbp = *diesel.to_tbp().unwrap().tbp_fahrenheit();
    let with = |at: usize, value: f64| {
        let mut tbp = tbp;
        tbp[at] = value;
        tbp
    };
    assert!(matches!(
        refused(with(2, f64::NAN)),
        D86Error::NonfiniteTemperature { point: 2 }
    ));
    for below in [0.0, 1.0] {
        let error = refused(with(1, tbp[0] - below));
        assert_eq!(error, D86Error::UnorderedTbp { point: 1 });
        assert_eq!(error.refusal_code(), Some(105));
    }
    // Everything 300 °F higher has a median beyond the 600 °F up to which the procedure is said to hold.
    let error = refused(tbp.map(|f| f + 300.0));
    assert_eq!(error, D86Error::MedianOutsideCalibration);
    assert_eq!(error.refusal_code(), Some(106));
    assert_eq!(refused(tbp.map(|f| f - 500.0)), D86Error::NonpositiveMedian);
    // A gap that needs more than 100 °F of D86 between 70 and 90 %.
    let wide = [250.0, 290.0, 340.0, 400.0, 450.0, 560.0, 600.0];
    assert!(matches!(
        refused(wide),
        D86Error::GapOutsideCalibration { lower_point: 4 }
    ));
}
