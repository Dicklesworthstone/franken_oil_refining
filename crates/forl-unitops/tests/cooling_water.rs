//! Independent sensible-heat examples for the provisional cooling service.
use forl_balance::energy::EnergyCard;
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort};
use forl_thermo_bridge::{FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy};
use forl_types::{Digest32, UnitCardId, UnitCardRef};
use forl_unitops::cooling_water::{
    CoolingWaterCard, CoolingWaterError, CoolingWaterOperation, CoolingWaterParameters,
};
use forl_unitops::heater::SensibleFlow;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("cooling-capacity-test", b"synthetic"))
}

fn energy() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:cooling-water:l1:synthetic@0.1.0").unwrap(),
            digest: Digest32::of("cooling-capacity-test", b"source"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn flow(temperature: f64, cp: f64) -> SensibleFlow {
    let r = reference();
    SensibleFlow::new(
        r,
        temperature,
        cp,
        TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(r, 0),
            SensibleEnthalpy::on_reference(r, ((temperature - 300.0) * cp) as i64),
            ResidualEnthalpy::on_reference(r, 0),
            r,
        )
        .unwrap(),
    )
    .unwrap()
}

fn offset_enthalpy(r: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(r, joules),
        SensibleEnthalpy::on_reference(r, 0),
        ResidualEnthalpy::on_reference(r, 0),
        r,
    )
    .unwrap()
}

fn parameters() -> CoolingWaterParameters {
    CoolingWaterParameters {
        area_m2: 10.0,
        clean_u_w_per_m2_k: 100.0,
        wet_bulb_temperature_k: [280.0, 340.0],
        approach_k: 5.0,
        process_temperature_k: [280.0, 600.0],
        maximum_return_temperature_k: 500.0,
        maximum_transfer_w: 1_000_000,
    }
}

fn operation() -> CoolingWaterOperation {
    CoolingWaterOperation {
        wet_bulb_temperature_k: 295.0,
        fouling_resistance_m2_k_per_w: 0.0,
        interval_seconds: 1,
    }
}

#[test]
fn hot_weather_and_fouling_reduce_independently_known_equal_capacity_duty() {
    let card = CoolingWaterCard::new(parameters()).unwrap();
    let hot = flow(500.0, 1000.0);
    let water = flow(300.0, 1000.0);
    let clean = card.capacity(&energy(), hot, water, operation()).unwrap();
    // Equal capacities: epsilon = NTU/(1+NTU) = 1/2.
    assert_eq!(clean.ua_w_per_k, 1000.0);
    assert_eq!(clean.effectiveness, 0.5);
    assert_eq!(clean.maximum_heat_j, 100_000);
    let summer = card
        .capacity(
            &energy(),
            hot,
            flow(320.0, 1000.0),
            CoolingWaterOperation {
                wet_bulb_temperature_k: 315.0,
                ..operation()
            },
        )
        .unwrap();
    assert_eq!(summer.supply_temperature_k, 320.0);
    assert_eq!(summer.maximum_heat_j, 90_000);
    let dirty = card
        .capacity(
            &energy(),
            hot,
            water,
            CoolingWaterOperation {
                fouling_resistance_m2_k_per_w: 0.01,
                ..operation()
            },
        )
        .unwrap();
    // 10/(1/100 + .01) = 500 W/K, epsilon = 1/3.
    assert_eq!(dirty.ua_w_per_k, 500.0);
    assert_eq!(dirty.maximum_heat_j, 66_666);
}

#[test]
fn actual_water_flow_return_envelope_and_rated_duty_each_limit_capacity() {
    let card = CoolingWaterCard::new(parameters()).unwrap();
    let scarce = card
        .capacity(
            &energy(),
            flow(500.0, 1000.0),
            flow(300.0, 10.0),
            operation(),
        )
        .unwrap();
    assert!(scarce.maximum_heat_j <= 2000);
    assert!(scarce.maximum_heat_j < 100_000);
    let return_limited = CoolingWaterCard::new(CoolingWaterParameters {
        maximum_return_temperature_k: 350.0,
        ..parameters()
    })
    .unwrap()
    .capacity(
        &energy(),
        flow(500.0, 1000.0),
        flow(300.0, 1000.0),
        operation(),
    )
    .unwrap();
    assert_eq!(return_limited.water_return_limit_j, 50_000);
    assert_eq!(return_limited.maximum_heat_j, 50_000);
    let rated = CoolingWaterCard::new(CoolingWaterParameters {
        maximum_transfer_w: 7000,
        ..parameters()
    })
    .unwrap()
    .capacity(
        &energy(),
        flow(500.0, 1000.0),
        flow(300.0, 1000.0),
        CoolingWaterOperation {
            interval_seconds: 2,
            ..operation()
        },
    )
    .unwrap();
    assert_eq!(rated.rated_limit_j, 14_000);
    assert_eq!(rated.maximum_heat_j, 14_000);
}

#[test]
fn zero_flow_zero_area_and_reverse_temperature_head_cannot_supply_cooling() {
    let card = CoolingWaterCard::new(parameters()).unwrap();
    for (hot, water, no_process, no_water) in [
        (flow(500.0, 1000.0), flow(300.0, 0.0), false, true),
        (flow(500.0, 0.0), flow(300.0, 1000.0), true, false),
    ] {
        let run = card.capacity(&energy(), hot, water, operation()).unwrap();
        assert_eq!(run.maximum_heat_j, 0);
        assert_eq!(run.no_process_flow, no_process);
        assert_eq!(run.no_cooling_water, no_water);
    }
    for hot_k in [290.0, 300.0] {
        let run = card
            .capacity(
                &energy(),
                flow(hot_k, 1000.0),
                flow(300.0, 1000.0),
                operation(),
            )
            .unwrap();
        assert!(run.no_temperature_head);
        assert_eq!(run.maximum_heat_j, 0);
    }
    let no_area = CoolingWaterCard::new(CoolingWaterParameters {
        area_m2: 0.0,
        ..parameters()
    })
    .unwrap();
    assert_eq!(
        no_area
            .capacity(
                &energy(),
                flow(500.0, 1000.0),
                flow(300.0, 1000.0),
                operation()
            )
            .unwrap()
            .maximum_heat_j,
        0
    );
}

#[test]
fn invalid_weather_state_domain_and_overflow_refuse() {
    let card = CoolingWaterCard::new(parameters()).unwrap();
    for wet_bulb in [279.0, 341.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            card.supply_temperature_k(wet_bulb).unwrap_err(),
            CoolingWaterError::OutsideWeatherDomain
        );
    }
    assert_eq!(
        card.capacity(
            &energy(),
            flow(500.0, 1000.0),
            flow(310.0, 1000.0),
            operation()
        )
        .unwrap_err(),
        CoolingWaterError::SupplyTemperatureMismatch {
            expected_k: 300.0,
            actual_k: 310.0
        }
    );
    let overflow = card
        .capacity(
            &energy(),
            flow(500.0, 1000.0),
            flow(300.0, 1000.0),
            CoolingWaterOperation {
                interval_seconds: u64::MAX,
                ..operation()
            },
        )
        .unwrap_err();
    assert_eq!(overflow.refusal_code(), Some(102));
    for resistance in [-0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(
            card.capacity(
                &energy(),
                flow(500.0, 1000.0),
                flow(300.0, 1000.0),
                CoolingWaterOperation {
                    fouling_resistance_m2_k_per_w: resistance,
                    ..operation()
                },
            )
            .unwrap_err(),
            CoolingWaterError::InvalidOperation
        );
    }
}

#[test]
fn full_characterization_changes_card_identity() {
    let original = CoolingWaterCard::new(parameters())
        .unwrap()
        .configuration_digest();
    assert_eq!(
        original,
        CoolingWaterCard::new(parameters())
            .unwrap()
            .configuration_digest()
    );
    for changed in [
        CoolingWaterParameters {
            area_m2: 11.0,
            ..parameters()
        },
        CoolingWaterParameters {
            approach_k: 6.0,
            ..parameters()
        },
        CoolingWaterParameters {
            maximum_return_temperature_k: 490.0,
            ..parameters()
        },
        CoolingWaterParameters {
            maximum_transfer_w: 900_000,
            ..parameters()
        },
    ] {
        assert_ne!(
            original,
            CoolingWaterCard::new(changed)
                .unwrap()
                .configuration_digest()
        );
    }
}

#[test]
fn near_limit_reference_offsets_do_not_overflow_an_uncapped_capacity_trial() {
    let r = reference();
    let card = CoolingWaterCard::new(CoolingWaterParameters {
        area_m2: 1.0,
        clean_u_w_per_m2_k: 1.0,
        maximum_transfer_w: 1,
        ..parameters()
    })
    .unwrap();
    let process_h = offset_enthalpy(r, i64::MIN + 10);
    let water_h = offset_enthalpy(r, i64::MAX - 10);
    let process = SensibleFlow::new(r, 500.0, 1.0, process_h).unwrap();
    let water = SensibleFlow::new(r, 300.0, 1.0, water_h).unwrap();
    // Cp=1 and UA=1 over one second predict 100 J, but the actual rate caps
    // transfer at 1 J. Applying the unused 100 J would overflow both ports.
    assert!(process_h.add_heat(-100).is_err());
    assert!(water_h.add_heat(100).is_err());
    let run = card
        .capacity(&energy(), process, water, operation())
        .unwrap();
    assert_eq!(run.exchanger_limit_j, 100);
    assert_eq!(run.maximum_heat_j, 1);
    assert_eq!(process.flow_enthalpy_on(r).unwrap(), i64::MIN + 10);
    assert_eq!(water.flow_enthalpy_on(r).unwrap(), i64::MAX - 10);
    assert_eq!(
        process_h.add_heat(-1).unwrap().flow_enthalpy_on(r).unwrap(),
        i64::MIN + 9
    );
    assert_eq!(
        water_h.add_heat(1).unwrap().flow_enthalpy_on(r).unwrap(),
        i64::MAX - 9
    );
}

#[test]
fn zero_or_reverse_head_bypasses_without_applying_hypothetical_reverse_heat() {
    let r = reference();
    let card = CoolingWaterCard::new(CoolingWaterParameters {
        area_m2: 1.0,
        clean_u_w_per_m2_k: 1.0,
        ..parameters()
    })
    .unwrap();
    let process_h = offset_enthalpy(r, i64::MAX - 1);
    let water_h = offset_enthalpy(r, i64::MIN + 1);
    for process_k in [280.0, 300.0] {
        let process = SensibleFlow::new(r, process_k, 1.0, process_h).unwrap();
        let water = SensibleFlow::new(r, 300.0, 1.0, water_h).unwrap();
        let run = card
            .capacity(&energy(), process, water, operation())
            .unwrap();
        assert!(run.no_temperature_head);
        assert_eq!(run.predicted_exchange_heat_j, 0.0);
        assert_eq!(run.maximum_heat_j, 0);
        assert_eq!(process.flow_enthalpy_on(r).unwrap(), i64::MAX - 1);
        assert_eq!(water.flow_enthalpy_on(r).unwrap(), i64::MIN + 1);
    }
}

#[test]
fn zero_offset_capacity_trials_cannot_launder_either_inlet_reference() {
    let r = reference();
    let foreign = EnthalpyReferenceId(Digest32::of("cooling-capacity-test", b"foreign"));
    let card = CoolingWaterCard::new(parameters()).unwrap();
    for (process_reference, water_reference) in [(foreign, r), (r, foreign)] {
        // No positive temperature head must still validate both real ports.
        let process = SensibleFlow::new(
            process_reference,
            290.0,
            1.0,
            offset_enthalpy(process_reference, i64::MAX - 1),
        )
        .unwrap();
        let water = SensibleFlow::new(
            water_reference,
            300.0,
            1.0,
            offset_enthalpy(water_reference, i64::MIN + 1),
        )
        .unwrap();
        let error = card
            .capacity(&energy(), process, water, operation())
            .unwrap_err();
        assert_eq!(error.refusal_code(), Some(924));
        assert_eq!(error.subcase(), Some(EnergyReferenceMismatch::SUBCASE));
        assert_eq!(error.raised_by(), "forl-stream");
    }
}
