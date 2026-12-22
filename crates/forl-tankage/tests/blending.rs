mod support;

use forl_balance::IntegerApportioner;
use forl_stream::ElementInventory;
use forl_tankage::{
    BlendDraw, BlendError, CoverageVerdict, DrawFraction, ElementMassFractionLimit,
    ElementQualitySpec, MassEnvelope, MaterialAmount, MovementError, OriginPolicy, QualityError,
    ReceiptInput, ReferenceKind, SegregationRegistry, SimTimeNs, StreamInventory, TankContents,
    TankError, TankFarm, TankSeed, TankService, TankSpec,
};
use forl_types::{Digest32, PassportId};
use support::{Fixture, RESIDUE, class, tank};

fn digest(name: &str) -> Digest32 {
    Digest32::of("blend-fixture", name.as_bytes())
}
fn quality(numerator: u64, denominator: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-BLEND-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator: numerator,
        maximum_denominator: denominator,
    }])
    .unwrap()
}

fn oil(f: &Fixture, carbon: i64, sulfur: i64) -> StreamInventory {
    StreamInventory::new(
        &f.layout,
        [(
            RESIDUE,
            MaterialAmount::Attributed {
                bulk_umol: [carbon, 0, sulfur, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap()
}

fn seed(number: u8, inventory: StreamInventory) -> TankSeed {
    TankSeed {
        spec: TankSpec {
            id: tank(number),
            service: if number == 3 {
                TankService::Blend
            } else {
                TankService::Intermediate
            },
            segregation: class("fuel"),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: u128::MAX,
            },
        },
        contents: TankContents::plain(inventory),
    }
}

fn farm(f: &Fixture, seeds: Vec<TankSeed>) -> TankFarm<'_> {
    TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(
            vec![class("fuel"), class("blocked")],
            vec![
                (class("fuel"), class("fuel")),
                (class("blocked"), class("blocked")),
            ],
        )
        .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        seeds,
    )
    .unwrap()
}

fn seeds(f: &Fixture, heel: StreamInventory) -> Vec<TankSeed> {
    vec![seed(1, oil(f, 8, 1)), seed(2, oil(f, 16, 0)), seed(3, heel)]
}

fn draws() -> Vec<BlendDraw> {
    [1, 2]
        .into_iter()
        .map(|number| BlendDraw {
            source: tank(number),
            fraction: DrawFraction::new(1, 0).unwrap(),
        })
        .collect()
}

fn atoms(f: &Fixture, farm: &TankFarm<'_>) -> ElementInventory {
    let mut total = ElementInventory::default();
    for tank in farm.tanks().values() {
        let elements = tank.inventory().elements(&f.layout).unwrap();
        for (sum, amount) in total.atoms_nmol.iter_mut().zip(elements.atoms_nmol) {
            *sum += amount;
        }
        total.ash_ug += elements.ash_ug;
    }
    total
}

#[test]
fn actual_multi_source_blend_meets_exact_quality_and_preserves_every_atom() {
    let f = Fixture::new();
    let mut farm = farm(&f, seeds(&f, f.empty()));
    let before = farm.digest();
    let original = atoms(&f, &farm);
    let result = farm
        .blend(
            &tank(3),
            SimTimeNs(10),
            draws(),
            &quality(1, 10),
            &IntegerApportioner,
        )
        .unwrap();
    assert!(result.quality.passed());
    // S=32 mass units, total=(8+16)*12+32=320: exactly ten percent.
    assert_eq!(result.quality.checks()[0].element_mass_fg, 32_000_000_000);
    assert_eq!(result.quality.total_mass_fg(), 320_000_000_000);
    assert_eq!(farm.tank(&tank(3)).unwrap().mass_fg(), 320_000_000_000);
    assert_eq!(farm.tank(&tank(3)).unwrap().generation(), 1);
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 0);
    assert_eq!(farm.tank(&tank(2)).unwrap().mass_fg(), 0);
    assert_eq!(atoms(&f, &farm), original);
    assert_eq!(original.atoms_nmol[6], 24_000);
    assert_eq!(original.atoms_nmol[16], 1_000);
    assert_eq!(result.receipt.before_farm_digest(), before);
    assert_eq!(result.receipt.after_farm_digest(), farm.digest());
    assert_eq!(result.receipt.quality_digest(), result.quality.digest());
    assert_eq!(result.receipt.withdrawals().len(), 2);
    assert_eq!(result.withdrawals.len(), 2);
    assert!(
        result
            .withdrawals
            .iter()
            .all(|draw| !draw.material_receipts.is_empty())
    );
    assert_eq!(
        result.receipt.destination_receipt().moved_mass_fg(),
        320_000_000_000
    );
}

#[test]
fn contaminated_heel_can_fail_a_passing_recipe_and_clean_stock_can_correct_it() {
    let f = Fixture::new();
    let mut farm = farm(&f, seeds(&f, oil(&f, 8, 1)));
    for number in [1, 2, 3] {
        let mass = farm.tank(&tank(number)).unwrap().mass_fg();
        farm.release(&tank(number), digest("old-release"), mass)
            .unwrap();
    }
    let before = farm.digest();
    let error = farm
        .blend(
            &tank(3),
            SimTimeNs(10),
            draws(),
            &quality(1, 10),
            &IntegerApportioner,
        )
        .unwrap_err();
    let BlendError::OffSpecification(report) = error else {
        panic!("off-spec prospective stock expected")
    };
    assert_eq!(report.checks()[0].element_mass_fg, 64_000_000_000);
    assert_eq!(report.total_mass_fg(), 448_000_000_000);
    assert!(!report.passed());
    assert_eq!(farm.digest(), before); // Includes all stocks, generations and coverage.

    farm.receive(
        &tank(2),
        SimTimeNs(10),
        vec![ReceiptInput {
            id: ReferenceKind::parse("corrective-stock").unwrap(),
            segregation: class("fuel"),
            contents: TankContents::plain(oil(&f, 16, 0)),
        }],
    )
    .unwrap();
    let original = atoms(&f, &farm);
    let result = farm
        .blend(
            &tank(3),
            SimTimeNs(11),
            draws(),
            &quality(1, 10),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(result.quality.total_mass_fg(), 640_000_000_000);
    assert_eq!(result.quality.checks()[0].element_mass_fg, 64_000_000_000);
    assert!(result.quality.passed());
    assert_eq!(atoms(&f, &farm), original);
    assert_eq!(farm.tank(&tank(3)).unwrap().generation(), 1);
    assert!(matches!(
        farm.check_coverage(&tank(3), digest("old-release"), 1)
            .unwrap(),
        CoverageVerdict::StaleGeneration { .. }
    ));
}

#[test]
fn finite_grain_withdrawals_check_achieved_quality_not_the_parent_fraction() {
    let f = Fixture::new();
    let mut farm = farm(&f, vec![seed(1, oil(&f, 3, 2)), seed(3, f.empty())]);
    let before = farm.digest();
    let error = farm
        .blend(
            &tank(3),
            SimTimeNs(1),
            vec![BlendDraw {
                source: tank(1),
                fraction: DrawFraction::new(1, 1).unwrap(),
            }],
            &quality(2, 3),
            &IntegerApportioner,
        )
        .unwrap_err();
    // Parent S=64/100 passes 2/3. Retention wins the odd C tie, so the
    // actual child is C1 S1: S=32/44, which fails the requested limit.
    let BlendError::OffSpecification(report) = error else {
        panic!("actual-grain quality expected")
    };
    assert_eq!(report.total_mass_fg(), 44_000_000_000);
    assert_eq!(report.checks()[0].element_mass_fg, 32_000_000_000);
    assert_eq!(farm.digest(), before);
}

#[test]
fn late_destination_capacity_and_segregation_failures_roll_back_every_source() {
    let f = Fixture::new();
    for blocked in [false, true] {
        let mut entries = seeds(&f, f.empty());
        if blocked {
            entries[1].spec.segregation = class("blocked");
        } else {
            entries[2].spec.envelope.maximum_fg = 320_000_000_000 - 1;
        }
        let mut farm = farm(&f, entries);
        farm.release(&tank(1), digest("release"), 128_000_000_000)
            .unwrap();
        let before = farm.digest();
        let error = farm
            .blend(
                &tank(3),
                SimTimeNs(1),
                draws(),
                &quality(1, 10),
                &IntegerApportioner,
            )
            .unwrap_err();
        if blocked {
            assert!(matches!(
                error,
                BlendError::Movement(MovementError::Tank(TankError::ForbiddenSegregation { .. }))
            ));
        } else {
            assert!(matches!(
                error,
                BlendError::Movement(MovementError::Tank(TankError::MaximumMassExceeded { .. }))
            ));
        }
        assert_eq!(farm.digest(), before);
    }
}

#[test]
fn a_late_source_heel_failure_rolls_back_earlier_source_draw_and_coverage() {
    let f = Fixture::new();
    let mut entries = seeds(&f, f.empty());
    entries[1].spec.envelope.heel_fg = 1;
    let mut farm = farm(&f, entries);
    farm.release(&tank(1), digest("release"), 128_000_000_000)
        .unwrap();
    let before = farm.digest();
    let error = farm
        .blend(
            &tank(3),
            SimTimeNs(1),
            draws(),
            &quality(1, 1),
            &IntegerApportioner,
        )
        .unwrap_err();
    assert!(
        matches!(error, BlendError::Movement(MovementError::Tank(TankError::BelowWithdrawalFloor { tank: failed, .. })) if failed == tank(2))
    );
    assert_eq!(farm.digest(), before);
}

#[test]
fn simultaneous_recipe_order_and_equivalent_fractions_are_canonical() {
    let f = Fixture::new();
    let mut a = farm(&f, seeds(&f, f.empty()));
    let mut b = a.clone();
    let first = a
        .blend(
            &tank(3),
            SimTimeNs(1),
            draws(),
            &quality(1, 10),
            &IntegerApportioner,
        )
        .unwrap();
    let reversed = [2, 1]
        .into_iter()
        .map(|number| BlendDraw {
            source: tank(number),
            fraction: DrawFraction::new(7, 0).unwrap(),
        })
        .collect();
    let second = b
        .blend(
            &tank(3),
            SimTimeNs(1),
            reversed,
            &quality(2, 20),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(a.digest(), b.digest());
    assert_eq!(first.receipt, second.receipt);
    assert_eq!(first.quality, second.quality);
    for (one, two) in first.withdrawals.iter().zip(second.withdrawals) {
        assert_eq!(one.receipt, two.receipt);
        assert_eq!(one.contents, two.contents);
        assert_eq!(one.material_receipts, two.material_receipts);
    }
    assert_eq!(first.receipt.draws()[0].source, tank(1));
    assert_eq!(first.receipt.draws()[1].source, tank(2));
}

#[test]
fn ambiguous_or_missing_recipe_endpoints_are_refused_before_any_change() {
    let f = Fixture::new();
    let mut farm = farm(&f, seeds(&f, f.empty()));
    let before = farm.digest();
    let duplicate = vec![draws()[0].clone(), draws()[0].clone()];
    assert!(matches!(
        farm.blend(
            &tank(3),
            SimTimeNs(1),
            duplicate,
            &quality(1, 1),
            &IntegerApportioner
        ),
        Err(BlendError::DuplicateSource(_))
    ));
    assert!(matches!(
        farm.blend(
            &tank(1),
            SimTimeNs(1),
            draws(),
            &quality(1, 1),
            &IntegerApportioner
        ),
        Err(BlendError::DestinationIsSource(_))
    ));
    assert!(matches!(
        farm.blend(
            &tank(3),
            SimTimeNs(1),
            vec![],
            &quality(1, 1),
            &IntegerApportioner
        ),
        Err(BlendError::EmptyRecipe)
    ));
    for (destination, sources) in [
        (tank(9), draws()),
        (
            tank(3),
            vec![BlendDraw {
                source: tank(9),
                fraction: DrawFraction::new(1, 0).unwrap(),
            }],
        ),
    ] {
        assert!(matches!(
            farm.blend(
                &destination,
                SimTimeNs(1),
                sources,
                &quality(1, 1),
                &IntegerApportioner
            ),
            Err(BlendError::Movement(MovementError::Tank(
                TankError::UnknownTank(_)
            )))
        ));
    }
    assert_eq!(farm.digest(), before);
}

#[test]
fn physically_empty_blend_cannot_manufacture_a_passing_quality_result() {
    let f = Fixture::new();
    let mut farm = farm(&f, vec![seed(1, f.empty()), seed(3, f.empty())]);
    let before = farm.digest();
    let error = farm
        .blend(
            &tank(3),
            SimTimeNs(1),
            vec![BlendDraw {
                source: tank(1),
                fraction: DrawFraction::new(1, 0).unwrap(),
            }],
            &quality(1, 1),
            &IntegerApportioner,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        BlendError::Quality(QualityError::EmptyProduct)
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn successful_blend_invalidates_old_destination_release_without_granting_a_new_one() {
    let f = Fixture::new();
    let mut farm = farm(&f, seeds(&f, oil(&f, 8, 0)));
    let release = digest("release");
    for number in [1, 2, 3] {
        let mass = farm.tank(&tank(number)).unwrap().mass_fg();
        farm.release(&tank(number), release, mass).unwrap();
    }
    farm.blend(
        &tank(3),
        SimTimeNs(1),
        draws(),
        &quality(1, 10),
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(farm.tank(&tank(3)).unwrap().generation(), 1);
    assert!(matches!(
        farm.check_coverage(&tank(3), release, 1).unwrap(),
        CoverageVerdict::StaleGeneration { .. }
    ));
    for number in [1, 2] {
        assert!(matches!(
            farm.check_coverage(&tank(number), release, 1).unwrap(),
            CoverageVerdict::CoverageExhausted { .. }
        ));
    }
}

#[test]
fn bound_limits_change_blend_receipts_even_when_physical_products_are_equal() {
    let f = Fixture::new();
    let mut a = farm(&f, seeds(&f, f.empty()));
    let mut b = a.clone();
    let one = a
        .blend(
            &tank(3),
            SimTimeNs(1),
            draws(),
            &quality(1, 10),
            &IntegerApportioner,
        )
        .unwrap();
    let two = b
        .blend(
            &tank(3),
            SimTimeNs(1),
            draws(),
            &quality(1, 5),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(a.digest(), b.digest());
    assert_ne!(one.quality.digest(), two.quality.digest());
    assert_ne!(one.receipt.digest(), two.receipt.digest());
    assert_eq!(one.receipt.destination(), &tank(3));
    assert_eq!(one.receipt.at(), SimTimeNs(1));
}
