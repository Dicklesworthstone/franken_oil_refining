use super::*;
use forl_types::{SimDurationNs, TimeRefusal};
use forl_unitops::hydrotreater::catalyst::{
    BedTemperature, CatalystError, CatalystLaw, WabtTarget, weighted_bed_temperature,
};

const HOUR: i64 = 3_600_000_000_000;

fn lot() -> CatalystLaw {
    CatalystLaw {
        fresh_activity: 1.0,
        minimum_activity: 0.5,
        reference_wabt_k: 623.15,
        deactivation_per_hour: 1.0 / 900.0,
        deactivation_temperature_k: 6000.0,
        maximum_wabt_k: 675.0,
    }
}

#[test]
fn bed_weighting_and_invalid_inputs() {
    let bed = BedTemperature {
        inlet_k: 600.0,
        outlet_k: 630.0,
        weight: 3,
    };
    let hot = BedTemperature {
        inlet_k: 630.0,
        outlet_k: 660.0,
        weight: 1,
    };
    assert_eq!(weighted_bed_temperature(&[bed, hot]), Ok(627.5));
    for beds in [
        vec![],
        vec![BedTemperature { weight: 0, ..bed }],
        vec![BedTemperature {
            outlet_k: f64::NAN,
            ..bed
        }],
    ] {
        assert_eq!(
            weighted_bed_temperature(&beds),
            Err(CatalystError::InvalidBeds)
        );
    }
    assert_eq!(
        CatalystLaw {
            minimum_activity: 1.1,
            ..lot()
        }
        .start(),
        Err(CatalystError::InvalidLaw)
    );
}

#[test]
fn age_then_restore_the_worked_diesel_target_or_report_the_ceiling() {
    let k = HdsKinetics::new(
        HdsCoefficients {
            order: 1.5,
            rate_at_reference: 0.612_455_532_033_675_9,
            ..coefficients()
        },
        domain(),
    )
    .unwrap();
    let aged = lot()
        .start()
        .unwrap()
        .project(SimDurationNs(100 * HOUR), 623.15)
        .unwrap();
    near(aged.activity(), 0.9, 1e-15);
    let solve = |target| aged.target_wabt(&k, 10_000.0, 0.0, 5_000_000.0, 1.0, target);
    let WabtTarget::Met {
        wabt_k,
        sulfur_ppmw,
    } = solve(10.0).unwrap()
    else {
        panic!("the characterized lot can restore 10 ppmw");
    };
    near(wabt_k - 623.15, 3.4204487220428, 1e-10);
    assert!(sulfur_ppmw <= 10.0);
    let before = HydrotreaterConditions {
        temperature_k: f64::from_bits(wabt_k.to_bits() - 1),
        activity: aged.activity(),
        ..conditions()
    };
    assert!(
        k.evaluate(10_000.0, 0.0, before)
            .unwrap()
            .outlet_sulfur_ppmw
            > 10.0
    );
    assert!(matches!(solve(0.1), Ok(WabtTarget::Unattainable {
        maximum_wabt_k: 675.0, sulfur_ppmw
    }) if sulfur_ppmw > 0.1));
    assert!(matches!(
        solve(10_000.0),
        Ok(WabtTarget::Met { wabt_k: 550.0, .. })
    ));
    assert_eq!(solve(f64::NAN), Err(CatalystError::InvalidTarget));
}

#[test]
fn severity_brings_forward_end_of_run_and_the_next_nanosecond_refuses() {
    let fresh = lot().start().unwrap();
    let horizon = SimDurationNs(1500 * HOUR);
    let low = fresh.remaining_at(623.15, horizon).unwrap();
    let hot = fresh.remaining_at(660.0, horizon).unwrap();
    assert!((low.0 - 900 * HOUR).abs() < 5);
    assert!(hot.0 > 0 && hot < low);
    let last = fresh.project(hot, 660.0).unwrap();
    assert!(last.activity() >= 0.5);
    assert_eq!(
        last.project(SimDurationNs(1), 660.0),
        Err(CatalystError::ActivityLimit)
    );
    assert_eq!(last.remaining_at(660.0, horizon), Ok(SimDurationNs(0)));
    assert_eq!(fresh.project(horizon, 676.0), Err(CatalystError::WabtLimit));
    assert_eq!(fresh.on_stream(), SimDurationNs(0));
    assert_eq!(fresh.last_wabt_k(), None);
}

#[test]
fn held_operation_is_partition_invariant_and_temperature_changes_keep_damage() {
    let fresh = lot().start().unwrap();
    let first = fresh.project(SimDurationNs(7 * HOUR + 13), 640.0).unwrap();
    let split = first.project(SimDurationNs(90 * HOUR - 13), 640.0).unwrap();
    assert_eq!(
        split,
        fresh.project(SimDurationNs(97 * HOUR), 640.0).unwrap()
    );
    let changed = split.project(SimDurationNs(HOUR), 620.0).unwrap();
    assert!(changed.activity() < split.activity());
    assert_eq!(changed.last_wabt_k(), Some(620.0));
    assert_eq!(changed.on_stream(), SimDurationNs(98 * HOUR));
    assert_eq!(
        changed.project(SimDurationNs(0), 620.0),
        Err(CatalystError::Time(TimeRefusal::NonPositivePeriod))
    );
    assert_eq!(
        changed.project(SimDurationNs(i64::MAX), 620.0),
        Err(CatalystError::Time(TimeRefusal::SimTimeOverflow))
    );
    let stable = CatalystLaw {
        deactivation_per_hour: 0.0,
        ..lot()
    }
    .start()
    .unwrap();
    assert_eq!(
        stable.remaining_at(675.0, SimDurationNs(i64::MAX)),
        Ok(SimDurationNs(i64::MAX))
    );
}
