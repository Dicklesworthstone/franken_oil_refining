use forl_stream::ComponentIx;
use forl_thermo_bridge::flash::{FlashBin, FlashError, Phase, PropertyBin, flash_k, flash_pt};
use forl_thermo_bridge::vapor_pressure::{LeeKeslerCard, VaporPressureError};

const TOL: f64 = 1e-12;

fn bin(i: u32, nmol: u64, k: f64) -> FlashBin {
    FlashBin {
        component: ComponentIx(i),
        amount_nmol: nmol,
        k,
    }
}

#[test]
fn ternary_flash_recovers_phase_fraction_compositions_and_each_feed() {
    let bins = [bin(0, 50, 1.685), bin(1, 30, 0.742), bin(2, 20, 0.532)];
    let flash = flash_k(&bins, TOL, 45).unwrap();
    assert_eq!(flash.phase, Phase::TwoPhase);
    assert!((flash.vapor_fraction - 0.6907302627738543).abs() < TOL);
    assert!((flash.recovered_vapor_fraction - flash.vapor_fraction).abs() < TOL);
    let x = [0.33940869696634357, 0.3650560590371706, 0.2955352439964858];
    let y = [0.5719036543882889, 0.27087159580558057, 0.15722474980613046];
    for (i, row) in flash.recoveries.iter().enumerate() {
        assert_eq!(row.component, bins[i].component);
        let z = bins[i].amount_nmol as f64 / 100.0;
        let vapor = z * row.vapor_fraction;
        let liquid = z - vapor;
        assert!((liquid / (1.0 - flash.vapor_fraction) - x[i]).abs() < TOL);
        assert!((vapor / flash.vapor_fraction - y[i]).abs() < TOL);
    }
    assert!(flash.iterations <= 40);
    assert_eq!(
        flash_k(&bins, TOL, 3).unwrap_err(),
        FlashError::IterationBudget
    );
}

#[test]
fn no_flow_single_phase_and_saturation_require_no_root_search() {
    let empty = flash_k(&[bin(0, 0, 1.0)], TOL, 0).unwrap();
    assert_eq!(empty.phase, Phase::NoFlow);
    assert_eq!(empty.vapor_fraction, 0.0);
    let liquid = flash_k(&[bin(0, 1, 0.5), bin(1, 1, 1.5)], TOL, 0).unwrap();
    assert_eq!(liquid.phase, Phase::Liquid);
    assert_eq!(liquid.iterations, 0);
    assert!(liquid.recoveries.iter().all(|r| r.vapor_fraction == 0.0));
    let vapor = flash_k(&[bin(0, 1, 20.0), bin(1, 2, 1.0)], TOL, 0).unwrap();
    assert_eq!(vapor.phase, Phase::Vapor);
    assert!(vapor.recoveries.iter().all(|r| r.vapor_fraction == 1.0));
    let large = [bin(0, 1 << 53, 2.0), bin(1, 1, 3.0), bin(2, 1, 4.0)];
    assert_eq!(
        flash_k(&large, TOL, 0).unwrap().recovered_vapor_fraction,
        1.0
    );
    assert_eq!(
        flash_k(&[bin(0, 10, 1.0), bin(1, 0, 20.0)], TOL, 40).unwrap_err(),
        FlashError::IndeterminatePhase
    );
}

#[test]
fn invalid_inputs_refuse_and_extreme_positive_k_values_remain_bracketed() {
    assert_eq!(
        flash_k(&[], f64::NAN, 40).unwrap_err(),
        FlashError::InvalidTolerance
    );
    for k in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            flash_k(&[bin(3, 1, k)], TOL, 40).unwrap_err(),
            FlashError::InvalidRatio(ComponentIx(3))
        );
    }
    assert_eq!(
        flash_k(&[bin(1, 1, 0.5), bin(0, 1, 2.0)], TOL, 40).unwrap_err(),
        FlashError::UnorderedComponents
    );
    assert_eq!(
        flash_k(&[bin(0, u64::MAX, 0.5), bin(1, 1, 2.0)], TOL, 40).unwrap_err(),
        FlashError::AmountOverflow
    );
    let pair = [bin(0, 1, f64::from_bits(1)), bin(1, 1, f64::MAX)];
    let flash = flash_k(&pair, TOL, 40).unwrap();
    assert_eq!(flash.phase, Phase::TwoPhase);
    assert!((flash.vapor_fraction - 0.5).abs() < TOL);
    assert_eq!(flash.recoveries[1].vapor_fraction, 1.0);
}

#[test]
fn lowering_absolute_pressure_crosses_bubble_and_dew_with_card_errors_preserved() {
    let prop = |component, critical_pa| PropertyBin {
        component: ComponentIx(component),
        amount_nmol: 100,
        card: LeeKeslerCard::new(500.0, critical_pa, 0.15, 300.0, 450.0).unwrap(),
    };
    let bins = [prop(0, 4e6), prop(1, 1e6)];
    let light = bins[0].card.saturation_pressure_pa(350.0).unwrap();
    let heavy = bins[1].card.saturation_pressure_pa(350.0).unwrap();
    let pt = |pressure| flash_pt(&bins, 350.0, pressure, TOL, 45).unwrap();
    assert_eq!(pt(light * 1.1).phase, Phase::Liquid);
    let between = pt((light * heavy).sqrt());
    assert_eq!(between.phase, Phase::TwoPhase);
    assert!((between.vapor_fraction - 0.5).abs() < TOL);
    assert_eq!(pt(heavy * 0.9).phase, Phase::Vapor);
    assert_eq!(
        flash_pt(&bins, 350.0, 0.0, TOL, 45).unwrap_err(),
        FlashError::InvalidPressure
    );
    assert_eq!(
        flash_pt(&bins, 250.0, light, TOL, 45).unwrap_err(),
        FlashError::Property(ComponentIx(0), VaporPressureError::OutsideTemperatureRange)
    );
    assert_eq!(
        flash_pt(&bins, 350.0, f64::from_bits(1), TOL, 45).unwrap_err(),
        FlashError::InvalidRatio(ComponentIx(0))
    );
}
