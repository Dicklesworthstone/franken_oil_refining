mod support;

use forl_balance::IntegerApportioner;
use forl_tankage::{
    CoverageError, CoverageVerdict, DrawFraction, ElementMassFractionLimit, ElementQualitySpec,
    MassEnvelope, MaterialAmount, MovementError, OriginPolicy, QualityError, QualityReleaseError,
    ReceiptInput, ReferenceKind, SegregationRegistry, SimTimeNs, StreamInventory, TankContents,
    TankError, TankFarm, TankSeed, TankService, TankSpec,
};
use forl_types::{Digest32, PassportId};
use support::{Fixture, RESIDUE, class, tank};

const STOCK: u128 = 180_000_000_000; // 10 umol H2O, declared integer atomic weights.

fn id(name: &str) -> ReferenceKind {
    ReferenceKind::parse(name).unwrap()
}
fn decision(name: &str) -> Digest32 {
    Digest32::of("modeled-release-test", name.as_bytes())
}

fn oxygen(numerator: u64, denominator: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-TK-1-oxygen").unwrap(),
        element: 8,
        maximum_numerator: numerator,
        maximum_denominator: denominator,
    }])
    .unwrap()
}

fn farm(f: &Fixture, water_umol: i64) -> TankFarm<'_> {
    TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![TankSeed {
            spec: TankSpec {
                id: tank(1),
                service: TankService::Product,
                segregation: class("clean"),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: 10 * STOCK,
                },
            },
            contents: TankContents::plain(f.water(water_umol, 0)),
        }],
    )
    .unwrap()
}

fn top_up(f: &Fixture, farm: &mut TankFarm<'_>, at: i64, quantity: i64) {
    farm.receive(
        &tank(1),
        SimTimeNs(at),
        vec![ReceiptInput {
            id: id("arrival"),
            segregation: class("clean"),
            contents: TankContents::plain(f.water(quantity, 0)),
        }],
    )
    .unwrap();
}

#[test]
fn delayed_modeled_analysis_releases_actual_product_then_spends_exact_coverage() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let before = farm.digest();
    let material = farm.tank(&tank(1)).unwrap().contents().digest();
    let pending = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(8), SimTimeNs(12), id("morning"), &spec)
        .unwrap();
    assert_eq!(farm.digest(), before);
    assert_eq!(
        pending.complete(SimTimeNs(11)),
        Err(QualityReleaseError::ResultsPending {
            at: SimTimeNs(11),
            available_at: SimTimeNs(12),
        })
    );
    let completed = pending.complete(SimTimeNs(12)).unwrap();
    assert!(completed.report().passed());
    assert_eq!(completed.report().total_mass_fg(), STOCK);
    assert_eq!(
        completed.report().checks()[0].element_mass_fg,
        160_000_000_000
    );
    let release = farm
        .release_modeled_quality(
            &completed,
            SimTimeNs(12),
            &spec,
            126_000_000_000,
            decision("release"),
        )
        .unwrap();
    assert_eq!(release.before_farm_digest(), before);
    assert_eq!(release.after_farm_digest(), farm.digest());
    assert_eq!(release.sample_digest(), completed.digest());
    assert_eq!(release.covered_fg(), 126_000_000_000);
    assert!(!release.no_authority().product_release_authorized());
    assert_eq!(farm.tank(&tank(1)).unwrap().contents().digest(), material);
    let first = farm
        .withdraw_covered(
            &tank(1),
            SimTimeNs(13),
            DrawFraction::new(1, 1).unwrap(),
            spec.digest(),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(first.receipt.moved_mass_fg(), 90_000_000_000);
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), 0);
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        36_000_000_000
    );
    let before_failure = farm.digest();
    assert!(matches!(
        farm.withdraw_covered(
            &tank(1),
            SimTimeNs(14),
            DrawFraction::new(1, 0).unwrap(),
            spec.digest(),
            &IntegerApportioner
        ),
        Err(MovementError::Tank(TankError::ReleaseRejected(
            CoverageVerdict::CoverageExhausted {
                requested_fg: 90_000_000_000,
                remaining_fg: 36_000_000_000,
            }
        )))
    ));
    assert_eq!(farm.digest(), before_failure);
    let second = farm
        .withdraw_covered(
            &tank(1),
            SimTimeNs(14),
            DrawFraction::new(1, 1).unwrap(),
            spec.digest(),
            &IntegerApportioner,
        )
        .unwrap();
    // Five umol cannot split evenly: a species row without a carry moves whole umol, here 2 of 5 (18e9 fg each).
    assert_eq!(second.receipt.moved_mass_fg(), 36_000_000_000);
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        0
    );
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 54_000_000_000);
}

#[test]
fn top_up_between_sampling_and_completion_cannot_inherit_morning_quality() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let sample = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(8), SimTimeNs(12), id("morning"), &spec)
        .unwrap();
    let quality_before = farm.tank(&tank(1)).unwrap().quality_history_digest();
    top_up(&f, &mut farm, 9, 2);
    assert_ne!(
        farm.tank(&tank(1)).unwrap().quality_history_digest(),
        quality_before
    );
    let completed = sample.complete(SimTimeNs(12)).unwrap();
    assert_eq!(completed.report().total_mass_fg(), STOCK); // original sample, not today's stock.
    let before = farm.digest();
    assert_eq!(
        farm.release_modeled_quality(&completed, SimTimeNs(12), &spec, STOCK, decision("old")),
        Err(QualityReleaseError::StaleGeneration {
            tank: tank(1),
            sampled: 0,
            current: 1
        })
    );
    assert_eq!(farm.digest(), before);
    assert!(farm.tank(&tank(1)).unwrap().coverage().is_none());
    // Only a new sample of the accepted generation can make this stock usable.
    let new_sample = farm
        .sample_modeled_quality(
            &tank(1),
            SimTimeNs(12),
            SimTimeNs(16),
            id("replacement"),
            &spec,
        )
        .unwrap();
    let new_result = new_sample.complete(SimTimeNs(16)).unwrap();
    farm.release_modeled_quality(&new_result, SimTimeNs(16), &spec, STOCK, decision("new"))
        .unwrap();
    assert!(matches!(
        farm.check_coverage(&tank(1), spec.digest(), STOCK).unwrap(),
        CoverageVerdict::Covered { remaining_fg: 0 }
    ));
}

#[test]
fn homogeneous_draw_during_analysis_keeps_quality_but_caps_release_to_remaining_stock() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let sample = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(8), SimTimeNs(12), id("sample"), &spec)
        .unwrap();
    let history = farm.tank(&tank(1)).unwrap().quality_history_digest();
    farm.withdraw(
        &tank(1),
        SimTimeNs(9),
        DrawFraction::new(1, 1).unwrap(),
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(
        farm.tank(&tank(1)).unwrap().quality_history_digest(),
        history
    );
    let completed = sample.complete(SimTimeNs(12)).unwrap();
    let before = farm.digest();
    assert_eq!(
        farm.release_modeled_quality(
            &completed,
            SimTimeNs(12),
            &spec,
            STOCK,
            decision("too-large")
        ),
        Err(QualityReleaseError::Coverage(CoverageError::ExceedsStock {
            covered_fg: STOCK,
            stock_fg: STOCK / 2,
        }))
    );
    assert_eq!(farm.digest(), before);
    farm.release_modeled_quality(
        &completed,
        SimTimeNs(12),
        &spec,
        STOCK / 2,
        decision("remaining"),
    )
    .unwrap();
}

#[test]
fn released_sample_cannot_refill_spent_coverage_with_a_new_decision() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let pending = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(1), id("sample"), &spec)
        .unwrap();
    let completed = pending.complete(SimTimeNs(1)).unwrap();
    farm.release_modeled_quality(
        &completed,
        SimTimeNs(1),
        &spec,
        STOCK / 2,
        decision("first"),
    )
    .unwrap();
    farm.withdraw_covered(
        &tank(1),
        SimTimeNs(2),
        DrawFraction::new(1, 1).unwrap(),
        spec.digest(),
        &IntegerApportioner,
    )
    .unwrap();
    let before = farm.digest();
    for result in [&completed, &pending.complete(SimTimeNs(3)).unwrap()] {
        assert_eq!(
            farm.release_modeled_quality(result, SimTimeNs(3), &spec, STOCK / 2, decision("retry")),
            Err(QualityReleaseError::SampleAlreadyReleased(id("sample")))
        );
        assert_eq!(farm.digest(), before);
    }
    assert_eq!(
        farm.sample_modeled_quality(&tank(1), SimTimeNs(3), SimTimeNs(3), id("sample"), &spec),
        Err(QualityReleaseError::SampleAlreadyReleased(id("sample")))
    );
    // A fresh sample may replace coverage, but does not add to any old allowance.
    let next = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(3), SimTimeNs(4), id("next"), &spec)
        .unwrap()
        .complete(SimTimeNs(4))
        .unwrap();
    farm.release_modeled_quality(&next, SimTimeNs(4), &spec, STOCK / 4, decision("fresh"))
        .unwrap();
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        STOCK / 4
    );
    assert_eq!(
        farm.release_modeled_quality(
            &completed,
            SimTimeNs(4),
            &spec,
            STOCK / 2,
            decision("old-after-new")
        ),
        Err(QualityReleaseError::SampleAlreadyReleased(id("sample")))
    );
}

#[test]
fn off_specification_and_changed_effective_specification_cannot_create_coverage() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let strict = oxygen(4, 5); // 16/18 oxygen exceeds 80 percent.
    let relaxed = oxygen(9, 10);
    let failed = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(1), id("failed"), &strict)
        .unwrap()
        .complete(SimTimeNs(1))
        .unwrap();
    assert!(!failed.report().passed());
    let before = farm.digest();
    assert!(matches!(
        farm.release_modeled_quality(&failed, SimTimeNs(1), &strict, STOCK, decision("off-spec")),
        Err(QualityReleaseError::OffSpecification { .. })
    ));
    assert_eq!(farm.digest(), before);
    let passing = farm
        .sample_modeled_quality(
            &tank(1),
            SimTimeNs(0),
            SimTimeNs(1),
            id("passing"),
            &relaxed,
        )
        .unwrap()
        .complete(SimTimeNs(1))
        .unwrap();
    assert_eq!(
        farm.release_modeled_quality(
            &passing,
            SimTimeNs(1),
            &strict,
            STOCK,
            decision("changed-spec")
        ),
        Err(QualityReleaseError::SpecificationMismatch {
            sampled: relaxed.digest(),
            effective: strict.digest()
        })
    );
    assert_eq!(farm.digest(), before);
    // A failed release did not burn the sample identity.
    farm.release_modeled_quality(
        &passing,
        SimTimeNs(1),
        &relaxed,
        STOCK,
        decision("matching-spec"),
    )
    .unwrap();
}

#[test]
fn sample_from_unrelated_initial_stock_with_same_generation_is_rejected() {
    let f = Fixture::new();
    let source = farm(&f, 10);
    let mut other = farm(&f, 20);
    let spec = oxygen(9, 10);
    assert_eq!(source.configuration_digest(), other.configuration_digest());
    assert_eq!(
        source.tank(&tank(1)).unwrap().generation(),
        other.tank(&tank(1)).unwrap().generation()
    );
    let sample = source
        .sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(1), id("foreign"), &spec)
        .unwrap()
        .complete(SimTimeNs(1))
        .unwrap();
    let before = other.digest();
    assert!(matches!(
        other.release_modeled_quality(&sample, SimTimeNs(1), &spec, STOCK, decision("foreign")),
        Err(QualityReleaseError::QualityHistoryMismatch { .. })
    ));
    assert_eq!(other.digest(), before);
}

#[test]
fn exact_grain_shift_after_sampling_cannot_release_an_off_spec_remaining_stock() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(
        &f.layout,
        [(
            RESIDUE,
            MaterialAmount::Attributed {
                bulk_umol: [2, 0, 1, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap();
    let mut farm = TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![TankSeed {
            spec: TankSpec {
                id: tank(1),
                service: TankService::Product,
                segregation: class("clean"),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: STOCK,
                },
            },
            contents: TankContents::plain(inventory),
        }],
    )
    .unwrap();
    let spec = ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-TK-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator: 3,
        maximum_denominator: 5,
    }])
    .unwrap();
    let sample = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(2), id("grain"), &spec)
        .unwrap();
    // Parent C2 S1: S=32/56 passes 60 percent. Retention wins the S tie,
    // leaving C1 S1: S=32/44 fails, although no new quality generation begins.
    farm.withdraw(
        &tank(1),
        SimTimeNs(1),
        DrawFraction::new(1, 1).unwrap(),
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), 0);
    let completed = sample.complete(SimTimeNs(2)).unwrap();
    assert!(completed.report().passed());
    let before = farm.digest();
    let error = farm
        .release_modeled_quality(
            &completed,
            SimTimeNs(2),
            &spec,
            44_000_000_000,
            decision("grain"),
        )
        .unwrap_err();
    let QualityReleaseError::CurrentOffSpecification { report } = error else {
        panic!("expected current modeled stock to fail its exact sulfur limit");
    };
    assert_eq!(report.total_mass_fg(), 44_000_000_000);
    assert_eq!(report.checks()[0].element_mass_fg, 32_000_000_000);
    assert_eq!(farm.digest(), before);
}

#[test]
fn covered_export_checks_actual_apportioned_child_and_rolls_back_on_off_spec_grains() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(
        &f.layout,
        [(
            RESIDUE,
            MaterialAmount::Attributed {
                bulk_umol: [3, 0, 2, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap();
    let mut farm = TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![TankSeed {
            spec: TankSpec {
                id: tank(1),
                service: TankService::Product,
                segregation: class("clean"),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: STOCK,
                },
            },
            contents: TankContents::plain(inventory),
        }],
    )
    .unwrap();
    let spec = ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-TK-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator: 65,
        maximum_denominator: 100,
    }])
    .unwrap();
    let sample = farm
        .sample_modeled_quality(
            &tank(1),
            SimTimeNs(0),
            SimTimeNs(0),
            id("draw-grain"),
            &spec,
        )
        .unwrap()
        .complete(SimTimeNs(0))
        .unwrap();
    // Parent C3 S2: 64/100 sulfur passes 65 percent. A half draw exports
    // C1 S1 (32/44 sulfur), which fails despite its valid parent evidence.
    farm.release_modeled_quality(
        &sample,
        SimTimeNs(0),
        &spec,
        100_000_000_000,
        decision("draw-grain"),
    )
    .unwrap();
    let before = farm.digest();
    let error = farm
        .withdraw_covered(
            &tank(1),
            SimTimeNs(1),
            DrawFraction::new(1, 1).unwrap(),
            spec.digest(),
            &IntegerApportioner,
        )
        .unwrap_err();
    let MovementError::Tank(TankError::ModeledOffSpecification(report)) = error else {
        panic!("expected actual exported child to fail sulfur limit");
    };
    assert_eq!(report.total_mass_fg(), 44_000_000_000);
    assert_eq!(report.checks()[0].element_mass_fg, 32_000_000_000);
    assert_eq!(farm.digest(), before);
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        100_000_000_000
    );
    // Exporting the complete passing stock avoids the failing grain partition.
    let lifted = farm
        .withdraw_covered(
            &tank(1),
            SimTimeNs(1),
            DrawFraction::new(1, 0).unwrap(),
            spec.digest(),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(lifted.receipt.moved_mass_fg(), 100_000_000_000);
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 0);
}

#[test]
fn release_cannot_be_backdated_or_spent_before_its_actual_completion() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let pending = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(8), SimTimeNs(12), id("sample"), &spec)
        .unwrap();
    let completed = pending.complete(SimTimeNs(13)).unwrap();
    let before = farm.digest();
    assert_eq!(
        farm.release_modeled_quality(&completed, SimTimeNs(12), &spec, STOCK, decision("early")),
        Err(QualityReleaseError::BeforeCompletion {
            at: SimTimeNs(12),
            completed_at: SimTimeNs(13)
        })
    );
    assert_eq!(farm.digest(), before);
    farm.release_modeled_quality(&completed, SimTimeNs(14), &spec, STOCK, decision("now"))
        .unwrap();
    let before = farm.digest();
    assert!(matches!(
        farm.withdraw_covered(
            &tank(1),
            SimTimeNs(13),
            DrawFraction::new(1, 1).unwrap(),
            spec.digest(),
            &IntegerApportioner
        ),
        Err(MovementError::Tank(TankError::TimeWentBackwards { .. }))
    ));
    assert_eq!(farm.digest(), before);
    assert!(matches!(
        farm.sample_modeled_quality(&tank(1), SimTimeNs(13), SimTimeNs(15), id("past"), &spec),
        Err(QualityReleaseError::Tank(
            TankError::TimeWentBackwards { .. }
        ))
    ));
}

#[test]
fn empty_samples_and_invalid_chronology_or_quantity_refuse_without_mutation() {
    let f = Fixture::new();
    let empty = farm(&f, 0);
    let spec = oxygen(9, 10);
    assert_eq!(
        empty.sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(1), id("empty"), &spec),
        Err(QualityReleaseError::Quality(QualityError::EmptyProduct))
    );
    let mut farm = farm(&f, 10);
    let before = farm.digest();
    assert_eq!(
        farm.sample_modeled_quality(&tank(1), SimTimeNs(5), SimTimeNs(4), id("early"), &spec),
        Err(QualityReleaseError::AvailabilityBeforeSample {
            sampled_at: SimTimeNs(5),
            available_at: SimTimeNs(4)
        })
    );
    let sample = farm
        .sample_modeled_quality(
            &tank(1),
            SimTimeNs(-5),
            SimTimeNs(-1),
            id("negative-time"),
            &spec,
        )
        .unwrap()
        .complete(SimTimeNs(-1))
        .unwrap();
    assert_eq!(
        farm.release_modeled_quality(&sample, SimTimeNs(-1), &spec, 0, decision("zero")),
        Err(QualityReleaseError::ZeroCoverage)
    );
    assert_eq!(farm.digest(), before);
    farm.release_modeled_quality(&sample, SimTimeNs(-1), &spec, STOCK, decision("valid"))
        .unwrap();
}

#[test]
fn sample_and_release_digests_bind_timing_decision_and_quantity() {
    let f = Fixture::new();
    let farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let sample = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(1), id("sample"), &spec)
        .unwrap();
    let same = farm
        .sample_modeled_quality(
            &tank(1),
            SimTimeNs(0),
            SimTimeNs(1),
            id("sample"),
            &oxygen(18, 20),
        )
        .unwrap();
    assert_eq!(sample.digest(), same.digest());
    let changed = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(0), SimTimeNs(2), id("sample"), &spec)
        .unwrap();
    assert_ne!(sample.digest(), changed.digest());
    let completed = sample.complete(SimTimeNs(2)).unwrap();
    let mut a = farm.clone();
    let mut b = farm.clone();
    let mut c = farm.clone();
    let ra = a
        .release_modeled_quality(&completed, SimTimeNs(2), &spec, STOCK, decision("a"))
        .unwrap();
    let rb = b
        .release_modeled_quality(&completed, SimTimeNs(2), &spec, STOCK, decision("b"))
        .unwrap();
    let rc = c
        .release_modeled_quality(&completed, SimTimeNs(2), &spec, STOCK / 2, decision("a"))
        .unwrap();
    assert_ne!(ra.digest(), rb.digest());
    assert_ne!(ra.digest(), rc.digest());
    assert_ne!(a.digest(), b.digest());
    assert_ne!(a.digest(), c.digest());
}

/// While the sample is at the laboratory, and after the result until somebody releases it, nothing is lifted, and the attempt leaves no trace.
#[test]
fn a_lifting_waits_for_the_result_and_for_its_release() {
    let f = Fixture::new();
    let mut farm = farm(&f, 10);
    let spec = oxygen(9, 10);
    let pending = farm
        .sample_modeled_quality(&tank(1), SimTimeNs(8), SimTimeNs(12), id("morning"), &spec)
        .unwrap();
    let before = farm.digest();
    let lift = |farm: &mut TankFarm<'_>, at| {
        farm.withdraw_covered(
            &tank(1),
            SimTimeNs(at),
            DrawFraction::new(1, 1).unwrap(),
            spec.digest(),
            &IntegerApportioner,
        )
    };
    for at in [9, 11] {
        assert!(pending.complete(SimTimeNs(at)).is_err());
        assert!(matches!(
            lift(&mut farm, at),
            Err(MovementError::Tank(TankError::NoRelease(id))) if id == tank(1)
        ));
        assert_eq!(farm.digest(), before);
    }
    let completed = pending.complete(SimTimeNs(12)).unwrap();
    assert!(matches!(
        lift(&mut farm, 12),
        Err(MovementError::Tank(TankError::NoRelease(_)))
    ));
    assert_eq!(farm.digest(), before);
    farm.release_modeled_quality(&completed, SimTimeNs(12), &spec, STOCK, decision("release"))
        .unwrap();
    let lifted = lift(&mut farm, 12).unwrap();
    assert_eq!(lifted.receipt.moved_mass_fg(), 90_000_000_000);
}
