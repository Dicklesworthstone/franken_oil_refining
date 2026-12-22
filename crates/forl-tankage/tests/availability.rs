//! Explicit outages preserve stock and quality while disabling actual flow.
mod support;

use forl_balance::IntegerApportioner;
use forl_tankage::{
    BlendDraw, BlendError, DrawFraction, ElementMassFractionLimit, ElementQualitySpec,
    MassEnvelope, MovementError, OriginPolicy, ReceiptInput, ReferenceKind, SegregationRegistry,
    SimTimeNs, TankAvailability, TankAvailabilityTransition, TankAvailabilityTransitionError,
    TankContents, TankError, TankFarm, TankSeed, TankService, TankSpec,
};
use forl_types::{Digest32, PassportId};
use support::{Fixture, class, tank};

fn digest(value: &str) -> Digest32 {
    Digest32::of("tank-availability-test", value.as_bytes())
}
fn seed(number: u8, service: TankService, contents: TankContents) -> TankSeed {
    TankSeed {
        spec: TankSpec {
            id: tank(number),
            service,
            segregation: class("fuel"),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: u128::MAX,
            },
        },
        contents,
    }
}
fn farm(f: &Fixture) -> TankFarm<'_> {
    TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("fuel")], vec![(class("fuel"), class("fuel"))])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 16,
        },
        vec![
            seed(1, TankService::Product, TankContents::plain(f.water(8, 0))),
            seed(
                2,
                TankService::Intermediate,
                TankContents::plain(f.water(8, 0)),
            ),
            seed(3, TankService::Blend, TankContents::plain(f.empty())),
            seed(
                4,
                TankService::Crude,
                TankContents::tracked(f.heterogeneous(), f.ten_origins()),
            ),
        ],
    )
    .unwrap()
}
fn request(
    farm: &TankFarm<'_>,
    number: u8,
    at: i64,
    availability: TankAvailability,
) -> TankAvailabilityTransition {
    TankAvailabilityTransition {
        tank: tank(number),
        at: SimTimeNs(at),
        expected_farm: farm.digest(),
        availability,
        decision: digest("operator-evidence"),
    }
}
fn set(farm: &mut TankFarm<'_>, number: u8, at: i64, availability: TankAvailability) {
    let operation = request(farm, number, at, availability);
    farm.transition_availability(operation).unwrap();
}
fn input(f: &Fixture, amount: i64) -> Vec<ReceiptInput> {
    vec![ReceiptInput {
        id: ReferenceKind::parse("external-arrival").unwrap(),
        segregation: class("fuel"),
        contents: TankContents::plain(f.water(amount, 0)),
    }]
}
fn quality() -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-TK-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator: 0,
        maximum_denominator: 1,
    }])
    .unwrap()
}

#[test]
fn outage_recovery_preserve_material_origins_quality_and_coverage_with_distinct_history() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let mass = farm.tank(&tank(4)).unwrap().mass_fg();
    farm.release(&tank(4), digest("quality"), mass).unwrap();
    let original = farm.clone();
    let stock = farm.tank(&tank(4)).unwrap().clone();
    assert_eq!(stock.availability(), TankAvailability::InService);
    let operation = request(&farm, 4, 10, TankAvailability::OutOfService);
    let outage = farm.transition_availability(operation.clone()).unwrap();
    assert_eq!(outage.before_farm_digest(), original.digest());
    assert_eq!(outage.after_farm_digest(), farm.digest());
    assert_eq!(outage.before_tank_digest(), stock.digest());
    assert_eq!(
        outage.after_tank_digest(),
        farm.tank(&tank(4)).unwrap().digest()
    );
    assert_eq!(
        (outage.before(), outage.after()),
        (TankAvailability::InService, TankAvailability::OutOfService)
    );
    assert_eq!(outage.at(), SimTimeNs(10));
    assert_eq!(outage.decision(), operation.decision);
    assert_eq!(outage.tank(), &tank(4));
    let mut replay = original.clone();
    assert_eq!(
        replay.transition_availability(operation.clone()).unwrap(),
        outage
    );
    assert_eq!(replay.digest(), farm.digest());
    let mut different = original.clone();
    let mut other_decision = operation.clone();
    other_decision.decision = digest("other-evidence");
    different.transition_availability(other_decision).unwrap();
    assert_ne!(different.digest(), farm.digest());

    // Recovery at the same physical instant is a distinct, ordered decision.
    set(&mut farm, 4, 10, TankAvailability::InService);
    let recovered = farm.tank(&tank(4)).unwrap();
    assert_eq!(recovered.contents(), stock.contents());
    assert_eq!(recovered.mass_fg(), mass);
    assert_eq!(recovered.origins(), stock.origins());
    assert_eq!(recovered.generation(), stock.generation());
    assert_eq!(
        recovered.quality_history_digest(),
        stock.quality_history_digest()
    );
    assert_eq!(recovered.coverage(), stock.coverage());
    assert_ne!(
        recovered.availability_history_digest(),
        stock.availability_history_digest()
    );
    assert_ne!(farm.digest(), original.digest());
    let before = farm.digest();
    assert!(matches!(
        farm.transition_availability(operation),
        Err(TankAvailabilityTransitionError::FarmMismatch { .. })
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn positive_receipts_draws_and_covered_exports_refuse_until_explicit_recovery() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let mass = farm.tank(&tank(1)).unwrap().mass_fg();
    farm.release(&tank(1), digest("quality"), mass).unwrap();
    set(&mut farm, 1, 5, TankAvailability::OutOfService);
    let unavailable = farm.digest();
    assert_eq!(
        farm.receive(&tank(1), SimTimeNs(100), input(&f, 1))
            .unwrap_err(),
        TankError::OutOfService(tank(1))
    );
    assert_eq!(farm.digest(), unavailable);
    for covered in [false, true] {
        let draw = if covered {
            farm.withdraw_covered(
                &tank(1),
                SimTimeNs(100),
                DrawFraction::new(1, 1).unwrap(),
                digest("quality"),
                &IntegerApportioner,
            )
        } else {
            farm.withdraw(
                &tank(1),
                SimTimeNs(100),
                DrawFraction::new(1, 1).unwrap(),
                &IntegerApportioner,
            )
        };
        let MovementError::Tank(error) = draw.unwrap_err() else {
            panic!("physical availability refusal expected")
        };
        assert_eq!(error, TankError::OutOfService(tank(1)));
        assert_eq!(error.refusal_code(), None);
        assert_eq!(farm.digest(), unavailable);
    }
    // Rejected future requests never move the native physical cursor.
    assert_eq!(
        farm.tank(&tank(1)).unwrap().last_changed_at(),
        Some(SimTimeNs(5))
    );
    set(&mut farm, 1, 6, TankAvailability::InService);
    let drawn = farm
        .withdraw_covered(
            &tank(1),
            SimTimeNs(6),
            DrawFraction::new(1, 1).unwrap(),
            digest("quality"),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(drawn.receipt.moved_mass_fg(), mass / 2);
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        mass / 2
    );
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), 0);
}

#[test]
fn unavailable_transfer_or_blend_endpoint_rolls_back_every_other_tank() {
    let f = Fixture::new();
    for unavailable_tank in [1, 3] {
        let mut farm = farm(&f);
        let mass = farm.tank(&tank(1)).unwrap().mass_fg();
        farm.release(&tank(1), digest("quality"), mass).unwrap();
        set(
            &mut farm,
            unavailable_tank,
            1,
            TankAvailability::OutOfService,
        );
        let before = farm.digest();
        let transfer = farm
            .transfer(
                &tank(1),
                &tank(3),
                SimTimeNs(1),
                DrawFraction::new(1, 1).unwrap(),
                &IntegerApportioner,
            )
            .unwrap_err();
        assert!(
            matches!(transfer, MovementError::Tank(TankError::OutOfService(id)) if id == tank(unavailable_tank))
        );
        assert_eq!(farm.digest(), before);
        let draws = [1, 2]
            .into_iter()
            .map(|number| BlendDraw {
                source: tank(number),
                fraction: DrawFraction::new(1, 1).unwrap(),
            })
            .collect();
        let blend = farm
            .blend(
                &tank(3),
                SimTimeNs(1),
                draws,
                &quality(),
                &IntegerApportioner,
            )
            .unwrap_err();
        assert!(
            matches!(blend, BlendError::Movement(MovementError::Tank(TankError::OutOfService(id))) if id == tank(unavailable_tank))
        );
        assert_eq!(farm.digest(), before);
        assert_eq!(
            farm.tank(&tank(1))
                .unwrap()
                .coverage()
                .unwrap()
                .remaining_fg(),
            mass
        );
    }
}

#[test]
fn zero_actual_flow_is_allowed_even_when_positive_requested_fraction_rounds_to_zero() {
    let f = Fixture::new();
    let mut farm = TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("fuel")], vec![(class("fuel"), class("fuel"))])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![
            seed(
                1,
                TankService::Intermediate,
                TankContents::plain(f.water(0, 1)),
            ),
            seed(2, TankService::Intermediate, TankContents::plain(f.empty())),
        ],
    )
    .unwrap();
    set(&mut farm, 1, 0, TankAvailability::OutOfService);
    set(&mut farm, 2, 0, TankAvailability::OutOfService);
    let before = farm.digest();
    let zero = farm
        .withdraw(
            &tank(1),
            SimTimeNs(1),
            DrawFraction::new(0, 1).unwrap(),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(zero.receipt.moved_mass_fg(), 0);
    // One nanomole, equal weights: retention wins the allocation tie.
    let rounded = farm
        .transfer(
            &tank(1),
            &tank(2),
            SimTimeNs(1),
            DrawFraction::new(1, 1).unwrap(),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(rounded.receipt.moved_mass_fg(), 0);
    assert_eq!(rounded.contents.inventory(), &f.empty());
    assert_eq!(
        farm.receive(&tank(2), SimTimeNs(1), input(&f, 0))
            .unwrap()
            .moved_mass_fg(),
        0
    );
    assert_eq!(farm.digest(), before);
    let nonzero = farm
        .withdraw(
            &tank(1),
            SimTimeNs(1),
            DrawFraction::new(1, 0).unwrap(),
            &IntegerApportioner,
        )
        .unwrap_err();
    assert!(matches!(
        nonzero,
        MovementError::Tank(TankError::OutOfService(_))
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn modeled_sample_and_remaining_release_survive_outage_without_refresh() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let specification = quality();
    let mass = farm.tank(&tank(1)).unwrap().mass_fg();
    let pending = farm
        .sample_modeled_quality(
            &tank(1),
            SimTimeNs(0),
            SimTimeNs(2),
            ReferenceKind::parse("before-outage").unwrap(),
            &specification,
        )
        .unwrap();
    set(&mut farm, 1, 1, TankAvailability::OutOfService);
    set(&mut farm, 1, 2, TankAvailability::InService);
    let completed = pending.complete(SimTimeNs(2)).unwrap();
    farm.release_modeled_quality(
        &completed,
        SimTimeNs(2),
        &specification,
        mass,
        digest("quality-release"),
    )
    .unwrap();
    farm.withdraw_covered(
        &tank(1),
        SimTimeNs(2),
        DrawFraction::new(1, 1).unwrap(),
        specification.digest(),
        &IntegerApportioner,
    )
    .unwrap();
    let coverage = farm.tank(&tank(1)).unwrap().coverage().unwrap().clone();
    let history = farm.tank(&tank(1)).unwrap().quality_history_digest();
    set(&mut farm, 1, 3, TankAvailability::OutOfService);
    set(&mut farm, 1, 4, TankAvailability::InService);
    let stock = farm.tank(&tank(1)).unwrap();
    assert_eq!(stock.coverage(), Some(&coverage));
    assert_eq!(coverage.remaining_fg(), mass / 2);
    assert_eq!(stock.generation(), completed.sample().generation());
    assert_eq!(stock.quality_history_digest(), history);
    farm.withdraw_covered(
        &tank(1),
        SimTimeNs(4),
        DrawFraction::new(1, 0).unwrap(),
        specification.digest(),
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        0
    );
}

#[test]
fn invalid_pins_noop_and_backdated_changes_are_atomic_and_recovery_obeys_time() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let before = farm.digest();
    let noop = request(&farm, 1, 0, TankAvailability::InService);
    assert!(matches!(
        farm.transition_availability(noop),
        Err(TankAvailabilityTransitionError::AlreadyInState { .. })
    ));
    assert_eq!(farm.digest(), before);
    let unknown = request(&farm, 9, 0, TankAvailability::OutOfService);
    assert!(matches!(
        farm.transition_availability(unknown),
        Err(TankAvailabilityTransitionError::Tank(
            TankError::UnknownTank(_)
        ))
    ));
    assert_eq!(farm.digest(), before);
    let mut wrong = request(&farm, 1, 0, TankAvailability::OutOfService);
    wrong.expected_farm = digest("wrong-farm");
    assert!(matches!(
        farm.transition_availability(wrong),
        Err(TankAvailabilityTransitionError::FarmMismatch { .. })
    ));
    assert_eq!(farm.digest(), before);
    set(&mut farm, 1, 20, TankAvailability::OutOfService);
    let unavailable = farm.digest();
    let backdated = request(&farm, 1, 19, TankAvailability::InService);
    assert!(matches!(
        farm.transition_availability(backdated),
        Err(TankAvailabilityTransitionError::Tank(
            TankError::TimeWentBackwards {
                previous: SimTimeNs(20),
                ..
            }
        ))
    ));
    assert_eq!(farm.digest(), unavailable);
    set(&mut farm, 1, 21, TankAvailability::InService);
    let recovered = farm.digest();
    assert!(matches!(
        farm.receive(&tank(1), SimTimeNs(20), input(&f, 1)),
        Err(TankError::TimeWentBackwards { .. })
    ));
    assert_eq!(farm.digest(), recovered);
}
