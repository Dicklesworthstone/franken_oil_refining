use forl_thermo_bridge::vapor_pressure::{LeeKeslerCard, VaporPressureError};

#[test]
fn ethylbenzene_saturation_pressure_matches_reference() {
    // The Properties of Gases and Liquids worked input, independently tabulated
    // in chemicals.vapor_pressure.Lee_Kesler's example.
    let card = LeeKeslerCard::new(617.1, 3.6e6, 0.299, 300.0, 500.0).unwrap();
    let pa = card.saturation_pressure_pa(347.2).unwrap();
    assert!((pa - 13_078.694162949312).abs() < 1.0e-6);
    assert!(card.saturation_pressure_pa(400.0).unwrap() > pa);
}

#[test]
fn boiling_anchor_and_card_envelope_are_enforced() {
    let card = LeeKeslerCard::from_normal_boiling_point(617.1, 3.6e6, 409.3, 300.0, 500.0).unwrap();
    assert!((card.saturation_pressure_pa(409.3).unwrap() - 101_325.0).abs() < 1.0e-6);
    for t in [f64::NAN, 299.999, 500.001, 617.1] {
        assert_eq!(
            card.saturation_pressure_pa(t),
            Err(VaporPressureError::OutsideTemperatureRange)
        );
    }
    assert!(LeeKeslerCard::new(617.1, 3.6e6, 0.2, 300.0, 700.0).is_err());
    assert!(LeeKeslerCard::from_normal_boiling_point(617.1, 3.6e6, 250.0, 300.0, 500.0).is_err());
}
