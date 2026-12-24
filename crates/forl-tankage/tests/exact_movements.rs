mod support;

use std::cell::Cell;
use std::collections::BTreeSet;

use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::ColumnSplit;
use forl_stream::origin::{OriginError, OriginSplitError, OriginVec};
use forl_stream::{
    AtomicWeights, ComponentLayout, ExactApportioner, InventoryError, MaterialAmount,
    RecipientWeight, SplitError, StreamInventory,
};
use forl_tankage::{
    CoverageVerdict, DrawFraction, MassEnvelope, MovementError, OriginPolicy, ReceiptInput,
    SegregationRegistry, TankContents, TankError, TankFarm, TankSeed, TankService, TankSpec,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SimTimeNs};
use support::*;

fn policy() -> OriginPolicy {
    OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 16,
    }
}

fn envelope(maximum_fg: u128) -> MassEnvelope {
    MassEnvelope {
        heel_fg: 0,
        minimum_stock_fg: 0,
        maximum_fg,
    }
}

fn seed(number: u8, contents: TankContents, envelope: MassEnvelope) -> TankSeed {
    TankSeed {
        spec: TankSpec {
            id: tank(number),
            service: TankService::Product,
            segregation: class("clean"),
            envelope,
        },
        contents,
    }
}

fn farm(fixture: &Fixture, seeds: Vec<TankSeed>) -> TankFarm<'_> {
    let registry =
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap();
    TankFarm::new(&fixture.layout, &fixture.weights, registry, policy(), seeds).unwrap()
}

fn incoming(id: &str, contents: TankContents) -> ReceiptInput {
    ReceiptInput {
        id: ReferenceKind::parse(id).unwrap(),
        segregation: class("clean"),
        contents,
    }
}

fn half() -> DrawFraction {
    DrawFraction::new(1, 1).unwrap()
}

#[test]
fn heterogeneous_draw_preserves_species_signed_carry_bulk_salts_and_ash_exactly() {
    let fixture = Fixture::new();
    let stock = fixture.heterogeneous();
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(stock.clone()),
            envelope(FULL_MASS),
        )],
    );
    let before = farm.digest();
    let generation = farm.tank(&tank(1)).unwrap().generation();
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), FULL_MASS);

    let draw = farm
        .withdraw(&tank(1), SimTimeNs(1), half(), &IntegerApportioner)
        .unwrap();
    assert_eq!(draw.contents.inventory(), &fixture.drawn_half());
    let retained = farm.tank(&tank(1)).unwrap();
    assert_eq!(retained.inventory(), &fixture.retained_half());
    assert_eq!(retained.mass_fg(), RETAINED_MASS);
    assert_eq!(retained.generation(), generation);
    assert_eq!(draw.receipt.moved_mass_fg(), DRAWN_MASS);
    assert_eq!(
        draw.receipt.material_digest(),
        fixture.drawn_half().digest()
    );
    assert_eq!(draw.receipt.before_farm_digest(), before);
    assert_eq!(draw.receipt.after_farm_digest(), farm.digest());
    assert_eq!(draw.receipt.at(), SimTimeNs(1));

    // These nine literal columns are the independent fixture, not a replay of
    // the allocator under test: 400 nmol water, five bulk columns, ash, two traces.
    let totals: Vec<_> = draw.material_receipts.iter().map(|r| r.total).collect();
    assert_eq!(totals, [400, 11, 23, 3, 5, 7, 9, 3, 1]);
    assert!(draw.origin_receipts.is_empty());
    for receipt in draw.material_receipts {
        assert_eq!(receipt.denominator, 2);
        assert_eq!(receipt.recipients[0].component.0, 0);
        assert_eq!(receipt.recipients[1].component.0, 1);
        assert_eq!(receipt.recipients[0].weight, 1);
        assert_eq!(receipt.recipients[1].weight, 1);
    }
    assert_eq!(RETAINED_MASS + DRAWN_MASS, FULL_MASS);
    assert_ne!(DRAWN_MASS, FULL_MASS / 2);
    let expected = stock.elements(&fixture.layout).unwrap();
    let remaining = retained.inventory().elements(&fixture.layout).unwrap();
    let removed = draw.contents.inventory().elements(&fixture.layout).unwrap();
    assert_eq!(remaining.ash_ug + removed.ash_ug, expected.ash_ug);
    for z in 0..119 {
        assert_eq!(
            remaining.atoms_nmol[z] + removed.atoms_nmol[z],
            expected.atoms_nmol[z]
        );
    }
}

/// A draw of one femtogram, the least there is, leaves the tank and is not in it any more.
#[test]
fn a_draw_of_one_femtogram_leaves_the_tank() {
    let fixture = Fixture::with_the_lightest_grain();
    let stock = TankContents::plain(fixture.mercury(10));
    let mut farm = farm(&fixture, vec![seed(1, stock, envelope(10))]);
    let tenth = DrawFraction::new(1, 9).unwrap();
    let draw = farm
        .withdraw(&tank(1), SimTimeNs(1), tenth, &IntegerApportioner)
        .unwrap();
    assert_eq!(draw.receipt.moved_mass_fg(), 1);
    assert_eq!(draw.contents.inventory(), &fixture.mercury(1));
    let left = farm.tank(&tank(1)).unwrap();
    assert_eq!(left.mass_fg(), 9);
    assert_eq!(left.inventory(), &fixture.mercury(9));
}

#[test]
fn fx_edr_02_does_not_round_a_large_integer_through_float() {
    let fixture = Fixture::new();
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.water(18_014_398_509_481_983, 0)),
            envelope(400_000_000_000_000_000_000_000_000_000),
        )],
    );
    let draw = farm
        .withdraw(&tank(1), SimTimeNs(1), half(), &IntegerApportioner)
        .unwrap();
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory().rows()[&WATER],
        MaterialAmount::Species {
            umol: 9_007_199_254_740_992,
            carry_nmol: 0,
        }
    );
    assert_eq!(
        draw.contents.inventory().rows()[&WATER],
        MaterialAmount::Species {
            umol: 9_007_199_254_740_991,
            carry_nmol: 0,
        }
    );
    assert_eq!(draw.material_receipts.len(), 1);
    assert_eq!(draw.material_receipts[0].total, 18_014_398_509_481_983);
    assert_eq!(draw.material_receipts[0].remainder_units, 1);
    assert_eq!(
        draw.receipt.moved_mass_fg(),
        162_129_586_585_337_838_000_000_000
    );
}

#[test]
fn ten_origins_follow_actual_drawn_grains_and_survive_the_inline_capacity() {
    let fixture = Fixture::new();
    let mut tracked = seed(
        1,
        TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins()),
        envelope(FULL_MASS),
    );
    tracked.spec.service = TankService::Crude;
    let mut farm = farm(&fixture, vec![tracked]);
    let draw = farm
        .withdraw(&tank(1), SimTimeNs(1), half(), &IntegerApportioner)
        .unwrap();
    let drawn = draw.contents.origins().unwrap();
    let retained = farm.tank(&tank(1)).unwrap().origins().unwrap();
    assert_eq!(
        draw.receipt.moved_contents_digest(),
        Some(draw.contents.digest())
    );
    // The same material with an invented source has a valid total mass but
    // cannot match the movement's bound delivered-attribution identity.
    let forged = TankContents::tracked(
        draw.contents.inventory().clone(),
        OriginVec::single(origin(99), DRAWN_MASS as i128).unwrap(),
    );
    assert_ne!(draw.receipt.moved_contents_digest(), Some(forged.digest()));
    assert_eq!(drawn.entries().len(), 10);
    assert_eq!(retained.entries().len(), 10);
    for tag in 1..=10 {
        assert_eq!(drawn.bound_fg(origin(tag)), 18_663_500_000);
        assert_eq!(retained.bound_fg(origin(tag)), 26_276_400_000);
    }
    assert_eq!(drawn.total_fg(), 186_635_000_000);
    assert_eq!(retained.total_fg(), 262_764_000_000);
    assert_eq!(drawn.residual_fg(), 0);
    assert_eq!(retained.residual_fg(), 0);
    assert_eq!(draw.material_receipts.len(), 9);
    assert_eq!(draw.origin_receipts.len(), 10);
    for receipt in draw.origin_receipts {
        assert_eq!(receipt.total, 44_939_900_000);
    }
    drawn
        .check_mass(draw.contents.inventory(), &fixture.layout, &fixture.weights)
        .unwrap();
    retained
        .check_mass(
            farm.tank(&tank(1)).unwrap().inventory(),
            &fixture.layout,
            &fixture.weights,
        )
        .unwrap();
}

#[test]
fn destination_capacity_and_source_floors_use_actual_material_grains() {
    let fixture = Fixture::new();
    // A fractional mass shortcut would incorrectly reject this move: the
    // actual draw is 186.635e9 fg; half the initial mass is 224.6995e9 fg.
    let mut source = seed(
        1,
        TankContents::plain(fixture.heterogeneous()),
        envelope(FULL_MASS),
    );
    source.spec.envelope.heel_fg = RETAINED_MASS;
    source.spec.envelope.minimum_stock_fg = RETAINED_MASS - 1;
    let destination = seed(
        2,
        TankContents::plain(fixture.empty()),
        envelope(DRAWN_MASS),
    );
    let mut farm = farm(&fixture, vec![source, destination]);
    let source_generation = farm.tank(&tank(1)).unwrap().generation();
    let destination_generation = farm.tank(&tank(2)).unwrap().generation();
    let result = farm
        .transfer(
            &tank(1),
            &tank(2),
            SimTimeNs(5),
            half(),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(result.receipt.moved_mass_fg(), DRAWN_MASS);
    assert_eq!(
        result.receipt.moved_contents_digest(),
        Some(result.contents.digest())
    );
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory(),
        &fixture.retained_half()
    );
    assert_eq!(
        farm.tank(&tank(2)).unwrap().inventory(),
        &fixture.drawn_half()
    );
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), RETAINED_MASS);
    assert_eq!(farm.tank(&tank(2)).unwrap().mass_fg(), DRAWN_MASS);
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), source_generation);
    assert_eq!(
        farm.tank(&tank(2)).unwrap().generation(),
        destination_generation + 1
    );
}

#[test]
fn one_fg_overfill_or_below_floor_rolls_back_both_tanks_and_generations() {
    let fixture = Fixture::new();
    for case in 0..3 {
        let mut source = seed(
            1,
            TankContents::plain(fixture.heterogeneous()),
            envelope(FULL_MASS),
        );
        let mut capacity = DRAWN_MASS;
        match case {
            0 => capacity -= 1,
            1 => source.spec.envelope.heel_fg = RETAINED_MASS + 1,
            _ => source.spec.envelope.minimum_stock_fg = RETAINED_MASS + 1,
        }
        let mut farm = farm(
            &fixture,
            vec![
                source,
                seed(2, TankContents::plain(fixture.empty()), envelope(capacity)),
            ],
        );
        let before = farm.digest();
        let source_before = farm.tank(&tank(1)).unwrap().digest();
        let destination_before = farm.tank(&tank(2)).unwrap().digest();
        let result = farm.transfer(
            &tank(1),
            &tank(2),
            SimTimeNs(1),
            half(),
            &IntegerApportioner,
        );
        if case == 0 {
            assert!(
                matches!(result, Err(MovementError::Tank(TankError::MaximumMassExceeded {
                actual_fg: DRAWN_MASS,
                maximum_fg,
                ..
            })) if maximum_fg == DRAWN_MASS - 1)
            );
        } else {
            assert!(
                matches!(result, Err(MovementError::Tank(TankError::BelowWithdrawalFloor {
                remaining_fg: RETAINED_MASS,
                minimum_fg,
                ..
            })) if minimum_fg == RETAINED_MASS + 1)
            );
        }
        assert_eq!(farm.digest(), before);
        assert_eq!(farm.tank(&tank(1)).unwrap().digest(), source_before);
        assert_eq!(farm.tank(&tank(2)).unwrap().digest(), destination_before);
    }
}

#[test]
fn an_empty_tank_can_fill_below_the_pump_floor_but_cannot_draw_below_it() {
    let fixture = Fixture::new();
    let mut initial = seed(
        1,
        TankContents::plain(fixture.empty()),
        envelope(180_000_000_000),
    );
    initial.spec.envelope.minimum_stock_fg = 90_000_000_000;
    let mut farm = farm(&fixture, vec![initial]);
    farm.receive(
        &tank(1),
        SimTimeNs(1),
        vec![incoming(
            "receipt-1",
            TankContents::plain(fixture.water(2, 0)),
        )],
    )
    .unwrap();
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 36_000_000_000);
    let before = farm.digest();
    assert!(matches!(
        farm.withdraw(&tank(1), SimTimeNs(2), half(), &IntegerApportioner),
        Err(MovementError::Tank(TankError::BelowWithdrawalFloor {
            remaining_fg: 18_000_000_000,
            minimum_fg: 90_000_000_000,
            ..
        }))
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn simultaneous_receipt_permutations_have_identical_state_and_receipt_identity() {
    let fixture = Fixture::new();
    let initial = seed(1, TankContents::plain(fixture.empty()), envelope(FULL_MASS));
    let mut forward = farm(&fixture, vec![initial]);
    let mut reversed = forward.clone();
    let before = forward.digest();
    let generation = forward.tank(&tank(1)).unwrap().generation();
    let first = || incoming("receipt-a", TankContents::plain(fixture.retained_half()));
    let second = || incoming("receipt-b", TankContents::plain(fixture.drawn_half()));
    let a = forward
        .receive(&tank(1), SimTimeNs(10), vec![first(), second()])
        .unwrap();
    let b = reversed
        .receive(&tank(1), SimTimeNs(10), vec![second(), first()])
        .unwrap();
    assert_eq!(
        forward.tank(&tank(1)).unwrap().inventory(),
        &fixture.heterogeneous()
    );
    assert_eq!(forward.tank(&tank(1)).unwrap().generation(), generation + 1);
    assert_eq!(forward.digest(), reversed.digest());
    assert_eq!(a.digest(), b.digest());
    assert_eq!(a.input_digests(), b.input_digests());
    assert_eq!(a.moved_mass_fg(), FULL_MASS);
    assert_eq!(a.before_farm_digest(), before);
    assert_eq!(a.after_farm_digest(), forward.digest());
}

#[test]
fn distinct_arrival_times_preserve_material_but_change_quality_history() {
    let fixture = Fixture::new();
    let mut together = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.empty()),
            envelope(FULL_MASS),
        )],
    );
    let mut ordered = together.clone();
    let initial_generation = together.tank(&tank(1)).unwrap().generation();
    together
        .receive(
            &tank(1),
            SimTimeNs(20),
            vec![
                incoming("receipt-a", TankContents::plain(fixture.retained_half())),
                incoming("receipt-b", TankContents::plain(fixture.drawn_half())),
            ],
        )
        .unwrap();
    for (at, id, stock) in [
        (10, "receipt-a", fixture.retained_half()),
        (20, "receipt-b", fixture.drawn_half()),
    ] {
        ordered
            .receive(
                &tank(1),
                SimTimeNs(at),
                vec![incoming(id, TankContents::plain(stock))],
            )
            .unwrap();
    }
    assert_eq!(
        together.tank(&tank(1)).unwrap().inventory(),
        ordered.tank(&tank(1)).unwrap().inventory()
    );
    assert_eq!(
        together.tank(&tank(1)).unwrap().generation(),
        initial_generation + 1
    );
    assert_eq!(
        ordered.tank(&tank(1)).unwrap().generation(),
        initial_generation + 2
    );
    assert_ne!(together.digest(), ordered.digest());
    let before = ordered.digest();
    assert!(matches!(
        ordered.receive(
            &tank(1),
            SimTimeNs(19),
            vec![incoming("late", TankContents::plain(fixture.water(1, 0)))],
        ),
        Err(TankError::TimeWentBackwards {
            previous: SimTimeNs(20),
            at: SimTimeNs(19),
            ..
        })
    ));
    assert_eq!(ordered.digest(), before);
}

#[test]
fn repeated_execution_from_same_snapshot_has_identical_allocations_and_receipts() {
    let fixture = Fixture::new();
    let mut initial = seed(
        1,
        TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins()),
        envelope(FULL_MASS),
    );
    initial.spec.service = TankService::Slop;
    let baseline = farm(&fixture, vec![initial]);
    let run = || {
        let mut state = baseline.clone();
        let result = state
            .withdraw(&tank(1), SimTimeNs(7), half(), &IntegerApportioner)
            .unwrap();
        (
            state.digest(),
            result.receipt.digest(),
            result.contents.inventory().digest(),
            result.contents.origins().unwrap().digest(),
            result.material_receipts,
            result.origin_receipts,
        )
    };
    assert_eq!(run(), run());
}

struct RejectAt {
    calls: Cell<usize>,
    fail_at: usize,
}

impl ExactApportioner for RejectAt {
    type Receipt = ApportionmentReceipt;
    type Error = ApportionmentError;

    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error> {
        let call = self.calls.get() + 1;
        self.calls.set(call);
        if call == self.fail_at {
            Err(ApportionmentError::ProductOutOfRange)
        } else {
            IntegerApportioner.apportion(column, total, recipients)
        }
    }
}

#[test]
fn late_material_or_origin_allocator_error_spends_nothing_and_keeps_native_error() {
    let fixture = Fixture::new();
    for fail_at in [2, 10] {
        let tracked = fail_at == 10;
        let contents = if tracked {
            TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins())
        } else {
            TankContents::plain(fixture.heterogeneous())
        };
        let mut initial = seed(1, contents, envelope(FULL_MASS));
        if tracked {
            initial.spec.service = TankService::Crude;
        }
        let mut farm = farm(&fixture, vec![initial]);
        let before = farm.digest();
        let allocator = RejectAt {
            calls: Cell::new(0),
            fail_at,
        };
        let result = farm.withdraw(&tank(1), SimTimeNs(1), half(), &allocator);
        if tracked {
            assert!(matches!(
                result,
                Err(MovementError::OriginSplit(OriginSplitError::Apportionment(
                    ApportionmentError::ProductOutOfRange
                )))
            ));
        } else {
            assert!(matches!(
                result,
                Err(MovementError::Split(SplitError::Apportionment(
                    ApportionmentError::ProductOutOfRange
                )))
            ));
        }
        assert_eq!(allocator.calls.get(), fail_at);
        assert_eq!(farm.digest(), before);
        assert_eq!(ApportionmentError::CODE, 102);
        assert_eq!(ApportionmentError::RAISED_BY, "forl-balance");
    }
}

#[test]
fn a_real_allocator_domain_overflow_keeps_the_original_error_and_farm_state() {
    let fixture = Fixture::new();
    let ratio = DrawFraction::new(u64::MAX, u64::MAX - 1).unwrap();
    for tracked in [false, true] {
        let contents = if tracked {
            TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins())
        } else {
            TankContents::plain(fixture.heterogeneous())
        };
        let mut initial = seed(1, contents, envelope(FULL_MASS));
        if tracked {
            initial.spec.service = TankService::Crude;
        }
        let mut farm = farm(&fixture, vec![initial]);
        let before = farm.digest();
        let result = farm.withdraw(&tank(1), SimTimeNs(1), ratio, &IntegerApportioner);
        if tracked {
            assert!(matches!(
                result,
                Err(MovementError::OriginSplit(OriginSplitError::Material(
                    SplitError::Apportionment(ApportionmentError::DenominatorOverflow)
                )))
            ));
        } else {
            assert!(matches!(
                result,
                Err(MovementError::Split(SplitError::Apportionment(
                    ApportionmentError::DenominatorOverflow
                )))
            ));
        }
        assert_eq!(farm.digest(), before);
    }
}

struct InventOneGrain;

impl ExactApportioner for InventOneGrain {
    type Receipt = ApportionmentReceipt;
    type Error = ApportionmentError;

    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error> {
        let mut result = IntegerApportioner.apportion(column, total, recipients)?;
        result.amounts[0] += 1;
        Ok(result)
    }
}

#[test]
fn a_planted_allocator_that_invents_one_grain_never_publishes_a_transfer() {
    let fixture = Fixture::new();
    let mut farm = farm(
        &fixture,
        vec![
            seed(
                1,
                TankContents::plain(fixture.heterogeneous()),
                envelope(FULL_MASS),
            ),
            seed(2, TankContents::plain(fixture.empty()), envelope(FULL_MASS)),
        ],
    );
    let before = farm.digest();
    assert!(matches!(
        farm.transfer(&tank(1), &tank(2), SimTimeNs(1), half(), &InventOneGrain),
        Err(MovementError::Split(SplitError::InvalidAllocation))
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn covered_draw_checks_actual_grains_and_debits_the_release_exactly_once() {
    let fixture = Fixture::new();
    let spec = Digest32::of("tankage-fixture", b"effective-product-spec");
    for covered_fg in [DRAWN_MASS - 1, DRAWN_MASS] {
        let mut farm = farm(
            &fixture,
            vec![seed(
                1,
                TankContents::plain(fixture.heterogeneous()),
                envelope(FULL_MASS),
            )],
        );
        farm.release(&tank(1), spec, covered_fg).unwrap();
        let before = farm.digest();
        let generation = farm.tank(&tank(1)).unwrap().generation();
        let result =
            farm.withdraw_covered(&tank(1), SimTimeNs(1), half(), spec, &IntegerApportioner);
        if covered_fg < DRAWN_MASS {
            assert!(
                matches!(result, Err(MovementError::Tank(TankError::ReleaseRejected(
                CoverageVerdict::CoverageExhausted { requested_fg: DRAWN_MASS, remaining_fg }
            ))) if remaining_fg == DRAWN_MASS - 1)
            );
            assert_eq!(farm.digest(), before);
            assert_eq!(
                farm.tank(&tank(1))
                    .unwrap()
                    .coverage()
                    .unwrap()
                    .remaining_fg(),
                DRAWN_MASS - 1
            );
        } else {
            let draw = result.unwrap();
            assert_eq!(draw.receipt.moved_mass_fg(), DRAWN_MASS);
            assert_eq!(draw.contents.inventory(), &fixture.drawn_half());
            let tank = farm.tank(&tank(1)).unwrap();
            assert_eq!(tank.inventory(), &fixture.retained_half());
            assert_eq!(tank.generation(), generation);
            assert_eq!(tank.coverage().unwrap().remaining_fg(), 0);
            assert_eq!(draw.receipt.after_farm_digest(), farm.digest());
        }
    }
}

#[test]
fn ordinary_draw_consumes_partial_coverage_and_later_covered_draw_cannot_reuse_it() {
    let fixture = Fixture::new();
    let spec = Digest32::of("tankage-fixture", b"effective-product-spec");
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.water(100, 0)),
            envelope(1_800_000_000_000),
        )],
    );
    // 100 µmol stock, 40 µmol released, 30 µmol drawn leaves 10 µmol coverage.
    // Merely clipping old coverage to remaining stock would wrongly leave 40.
    farm.release(&tank(1), spec, 720_000_000_000).unwrap();
    let generation = farm.tank(&tank(1)).unwrap().generation();
    farm.withdraw(
        &tank(1),
        SimTimeNs(1),
        DrawFraction::new(3, 7).unwrap(),
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory(),
        &fixture.water(70, 0)
    );
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        180_000_000_000
    );
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), generation);

    let before = farm.digest();
    assert!(matches!(
        farm.withdraw_covered(&tank(1), SimTimeNs(2), half(), spec, &IntegerApportioner),
        Err(MovementError::Tank(TankError::ReleaseRejected(
            CoverageVerdict::CoverageExhausted {
                requested_fg: 630_000_000_000,
                remaining_fg: 180_000_000_000,
            }
        )))
    ));
    assert_eq!(farm.digest(), before);
    farm.withdraw_covered(
        &tank(1),
        SimTimeNs(2),
        DrawFraction::new(1, 6).unwrap(),
        spec,
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory(),
        &fixture.water(60, 0)
    );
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
fn uncovered_or_wrong_spec_draw_spends_neither_material_nor_coverage() {
    let fixture = Fixture::new();
    let released_spec = Digest32::of("tankage-fixture", b"released-spec");
    let other_spec = Digest32::of("tankage-fixture", b"different-effective-spec");
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.water(12, 0)),
            envelope(216_000_000_000),
        )],
    );
    let before = farm.digest();
    assert!(matches!(
        farm.withdraw_covered(&tank(1), SimTimeNs(1), half(), released_spec, &IntegerApportioner),
        Err(MovementError::Tank(TankError::NoRelease(id))) if id == tank(1)
    ));
    assert_eq!(farm.digest(), before);
    farm.release(&tank(1), released_spec, 216_000_000_000)
        .unwrap();
    let before = farm.digest();
    let coverage_before = farm.tank(&tank(1)).unwrap().coverage().unwrap().digest();
    assert!(matches!(
        farm.withdraw_covered(&tank(1), SimTimeNs(1), half(), other_spec, &IntegerApportioner),
        Err(MovementError::Tank(TankError::ReleaseRejected(CoverageVerdict::SpecMismatch {
            released_spec_digest, effective_spec_digest,
        }))) if released_spec_digest == released_spec && effective_spec_digest == other_spec
    ));
    assert_eq!(farm.digest(), before);
    assert_eq!(
        farm.tank(&tank(1)).unwrap().coverage().unwrap().digest(),
        coverage_before
    );
}

#[test]
fn chemically_identical_top_up_stales_a_release_but_homogeneous_draw_keeps_generation() {
    let fixture = Fixture::new();
    let spec = Digest32::of("tankage-fixture", b"released-spec");
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.water(12, 0)),
            envelope(360_000_000_000),
        )],
    );
    farm.release(&tank(1), spec, 216_000_000_000).unwrap();
    let released_generation = farm.tank(&tank(1)).unwrap().generation();
    farm.withdraw_covered(&tank(1), SimTimeNs(1), half(), spec, &IntegerApportioner)
        .unwrap();
    assert_eq!(
        farm.tank(&tank(1)).unwrap().generation(),
        released_generation
    );
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        108_000_000_000
    );
    farm.receive(
        &tank(1),
        SimTimeNs(2),
        vec![incoming("top-up", TankContents::plain(fixture.water(2, 0)))],
    )
    .unwrap();
    let current_generation = farm.tank(&tank(1)).unwrap().generation();
    assert_eq!(current_generation, released_generation + 1);
    let before = farm.digest();
    let coverage_before = farm.tank(&tank(1)).unwrap().coverage().unwrap().digest();
    assert!(matches!(
        farm.withdraw_covered(&tank(1), SimTimeNs(3), half(), spec, &IntegerApportioner),
        Err(MovementError::Tank(TankError::ReleaseRejected(CoverageVerdict::StaleGeneration {
            released, current,
        }))) if released == released_generation && current == current_generation
    ));
    assert_eq!(farm.digest(), before);
    assert_eq!(
        farm.tank(&tank(1)).unwrap().coverage().unwrap().digest(),
        coverage_before
    );
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory(),
        &fixture.water(8, 0)
    );
}

#[test]
fn a_zero_actual_draw_cannot_spend_coverage_or_advance_quality_generation() {
    let fixture = Fixture::new();
    let spec = Digest32::of("tankage-fixture", b"released-spec");
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.water(1, 0)),
            envelope(18_000_000_000),
        )],
    );
    farm.release(&tank(1), spec, 18_000_000_000).unwrap();
    let generation = farm.tank(&tank(1)).unwrap().generation();
    let result = farm
        .withdraw_covered(&tank(1), SimTimeNs(1), half(), spec, &IntegerApportioner)
        .unwrap();
    assert_eq!(result.receipt.moved_mass_fg(), 0);
    assert_eq!(result.contents.inventory(), &fixture.empty());
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory(),
        &fixture.water(1, 0)
    );
    assert_eq!(farm.tank(&tank(1)).unwrap().generation(), generation);
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        18_000_000_000
    );
}

#[test]
fn destination_rejection_never_debits_an_already_released_source() {
    let fixture = Fixture::new();
    let spec = Digest32::of("tankage-fixture", b"released-spec");
    let mut farm = farm(
        &fixture,
        vec![
            seed(
                1,
                TankContents::plain(fixture.heterogeneous()),
                envelope(FULL_MASS),
            ),
            seed(
                2,
                TankContents::plain(fixture.empty()),
                envelope(DRAWN_MASS - 1),
            ),
        ],
    );
    farm.release(&tank(1), spec, FULL_MASS).unwrap();
    let before = farm.digest();
    assert!(matches!(
        farm.transfer(
            &tank(1),
            &tank(2),
            SimTimeNs(1),
            half(),
            &IntegerApportioner
        ),
        Err(MovementError::Tank(TankError::MaximumMassExceeded { .. }))
    ));
    assert_eq!(farm.digest(), before);
    assert_eq!(
        farm.tank(&tank(1))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        FULL_MASS
    );
}

#[test]
fn origin_truncation_happens_once_after_the_complete_simultaneous_batch() {
    let fixture = Fixture::new();
    let mut initial = seed(
        1,
        TankContents::tracked(fixture.empty(), OriginVec::default()),
        envelope(178_200_000_000_000),
    );
    initial.spec.service = TankService::Crude;
    let mut state = farm(&fixture, vec![initial]);
    let inflow = |id, amount, origin_id| {
        incoming(
            id,
            TankContents::tracked(
                fixture.water(amount, 0),
                OriginVec::single(origin(origin_id), i128::from(amount) * 18_000_000_000).unwrap(),
            ),
        )
    };
    // Each minor receipt alone is below 1%; together the same origin crosses
    // the retention threshold. An incremental truncate/merge can lose it or
    // incorrectly demand residual history in this fully attributed batch.
    state
        .receive(
            &tank(1),
            SimTimeNs(1),
            vec![
                inflow("major", 9_800, 1),
                inflow("minor-a", 50, 2),
                inflow("minor-b", 50, 2),
            ],
        )
        .unwrap();
    let tank = state.tank(&tank(1)).unwrap();
    assert_eq!(tank.inventory(), &fixture.water(9_900, 0));
    assert_eq!(
        tank.origins().unwrap().entries(),
        &[
            (origin(1), 176_400_000_000_000),
            (origin(2), 1_800_000_000_000),
        ]
    );
    assert_eq!(tank.origins().unwrap().residual_fg(), 0);
}

/// Two farms that differ only in what a tank is for never share a digest.
#[test]
fn every_service_gives_a_tank_its_own_identity() {
    let fixture = Fixture::new();
    let identities: BTreeSet<_> = [
        TankService::Crude,
        TankService::Slop,
        TankService::Intermediate,
        TankService::Blend,
        TankService::Product,
    ]
    .into_iter()
    .map(|service| {
        let empty = fixture.empty();
        let contents = if service.tracks_origins() {
            TankContents::tracked(empty, OriginVec::default())
        } else {
            TankContents::plain(empty)
        };
        let mut one = seed(1, contents, envelope(FULL_MASS));
        one.spec.service = service;
        farm(&fixture, vec![one]).tank(&tank(1)).unwrap().digest()
    })
    .collect();
    assert_eq!(identities.len(), 5);
}

/// 2/200 is the rule 1/100, and it is not the rule 1/400.
#[test]
fn a_retention_rule_has_one_identity_however_it_is_written() {
    let fixture = Fixture::new();
    let identity = |numerator, denominator| {
        let clean = || class("clean");
        let registry = SegregationRegistry::new([clean()], [(clean(), clean())]).unwrap();
        let rule = OriginPolicy {
            retention_numerator: numerator,
            retention_denominator: denominator,
            max_entries: 16,
        };
        let stock = TankContents::plain(fixture.empty());
        let seeds = vec![seed(1, stock, envelope(FULL_MASS))];
        TankFarm::new(&fixture.layout, &fixture.weights, registry, rule, seeds)
            .unwrap()
            .digest()
    };
    assert_eq!(identity(2, 200), identity(1, 100));
    assert_ne!(identity(2, 200), identity(1, 400));
}

/// An agent looks a remedy up by the code, so a wrong code is a wrong instruction.
#[test]
fn every_tank_refusal_carries_its_registered_code() {
    let (one, clean, dirty) = (|| tank(1), || class("clean"), || class("dirty"));
    let sample = || ReferenceKind::parse("sample-1").unwrap();
    let time = SimTimeNs(0);
    let forbidden = TankError::ForbiddenSegregation {
        source: dirty(),
        destination: clean(),
    };
    let too_full = TankError::MaximumMassExceeded {
        tank: one(),
        actual_fg: 2,
        maximum_fg: 1,
    };
    let too_empty = TankError::BelowWithdrawalFloor {
        tank: one(),
        remaining_fg: 0,
        minimum_fg: 1,
    };
    let route = TankError::DuplicateSegregationRoute {
        source: clean(),
        destination: clean(),
    };
    let backwards = TankError::TimeWentBackwards {
        tank: one(),
        previous: SimTimeNs(1),
        at: time,
    };
    for (code, errors) in [
        (
            Some(102),
            vec![
                TankError::GenerationOverflow(one()),
                TankError::Overflow,
                TankError::Inventory(InventoryError::Overflow),
            ],
        ),
        (
            Some(105),
            vec![
                TankError::Origin(OriginError::RetentionBudget),
                TankError::Origin(OriginError::ResidualHistoryRequired),
            ],
        ),
        (Some(111), vec![too_full, too_empty]),
        (Some(116), vec![forbidden]),
        (
            Some(902),
            vec![
                TankError::InvalidEnvelope(one()),
                TankError::InvalidFraction,
                TankError::UnknownTank(one()),
                TankError::DuplicateTank(one()),
                TankError::SameTankTransfer(one()),
                TankError::DuplicateReceiptInput(sample()),
                TankError::DuplicateSegregationClass(clean()),
                route,
                TankError::UnknownSegregationClass(clean()),
                TankError::OriginsRequired(one()),
                TankError::OriginsForbidden(one()),
            ],
        ),
        (
            None,
            vec![
                TankError::OutOfService(one()),
                TankError::NoRelease(one()),
                TankError::Origin(OriginError::InvalidMass),
                backwards,
            ],
        ),
    ] {
        for error in errors {
            assert_eq!(error.refusal_code(), code, "{error:?}");
        }
    }
}

#[test]
fn segregation_is_directional_and_a_refused_transfer_is_atomic() {
    let fixture = Fixture::new();
    let registry = SegregationRegistry::new(
        vec![class("clean"), class("dirty")],
        vec![
            (class("clean"), class("clean")),
            (class("dirty"), class("dirty")),
            (class("clean"), class("dirty")),
        ],
    )
    .unwrap();
    let first = seed(
        1,
        TankContents::plain(fixture.water(4, 0)),
        envelope(180_000_000_000),
    );
    let mut second = seed(
        2,
        TankContents::plain(fixture.water(2, 0)),
        envelope(180_000_000_000),
    );
    second.spec.segregation = class("dirty");
    let mut farm = TankFarm::new(
        &fixture.layout,
        &fixture.weights,
        registry,
        policy(),
        vec![first, second],
    )
    .unwrap();
    farm.transfer(
        &tank(1),
        &tank(2),
        SimTimeNs(1),
        half(),
        &IntegerApportioner,
    )
    .unwrap();
    assert_eq!(
        farm.tank(&tank(1)).unwrap().inventory(),
        &fixture.water(2, 0)
    );
    assert_eq!(
        farm.tank(&tank(2)).unwrap().inventory(),
        &fixture.water(4, 0)
    );
    let spec = Digest32::of("tankage-fixture", b"released-spec");
    farm.release(&tank(2), spec, 72_000_000_000).unwrap();
    let before = farm.digest();
    let result = farm.transfer(
        &tank(2),
        &tank(1),
        SimTimeNs(2),
        half(),
        &IntegerApportioner,
    );
    match result {
        Err(MovementError::Tank(error @ TankError::ForbiddenSegregation { .. })) => {
            assert_eq!(error.refusal_code(), Some(116));
        }
        other => panic!("expected segregation refusal, got {other:?}"),
    }
    assert_eq!(farm.digest(), before);
    assert_eq!(
        farm.tank(&tank(2))
            .unwrap()
            .coverage()
            .unwrap()
            .remaining_fg(),
        72_000_000_000
    );
}

#[test]
fn product_cohorts_and_missing_crude_attribution_are_refused_at_both_boundaries() {
    let fixture = Fixture::new();
    let registry = || {
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap()
    };
    let invalid_product = seed(
        1,
        TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins()),
        envelope(FULL_MASS),
    );
    assert!(matches!(
        TankFarm::new(&fixture.layout, &fixture.weights, registry(), policy(), vec![invalid_product]),
        Err(TankError::OriginsForbidden(id)) if id == tank(1)
    ));
    let mut invalid_crude = seed(
        1,
        TankContents::plain(fixture.heterogeneous()),
        envelope(FULL_MASS),
    );
    invalid_crude.spec.service = TankService::Crude;
    assert!(matches!(
        TankFarm::new(&fixture.layout, &fixture.weights, registry(), policy(), vec![invalid_crude]),
        Err(TankError::OriginsRequired(id)) if id == tank(1)
    ));

    let mut crude = seed(
        1,
        TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins()),
        envelope(FULL_MASS),
    );
    crude.spec.service = TankService::Crude;
    let mut farm = farm(
        &fixture,
        vec![
            crude,
            seed(2, TankContents::plain(fixture.empty()), envelope(FULL_MASS)),
        ],
    );
    let before = farm.digest();
    assert!(matches!(
        farm.transfer(&tank(1), &tank(2), SimTimeNs(1), half(), &IntegerApportioner),
        Err(MovementError::Tank(TankError::OriginsForbidden(id))) if id == tank(2)
    ));
    assert_eq!(farm.digest(), before);
    assert!(matches!(
        farm.receive(&tank(1), SimTimeNs(1), vec![incoming("unattributed", TankContents::plain(fixture.water(1, 0)))]),
        Err(TankError::OriginsRequired(id)) if id == tank(1)
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn complete_origin_mass_and_retention_budget_are_admission_requirements() {
    let fixture = Fixture::new();
    let registry = || {
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap()
    };
    let mut mismatch = seed(
        1,
        TankContents::tracked(
            fixture.heterogeneous(),
            OriginVec::single(origin(1), 449_398_999_999).unwrap(),
        ),
        envelope(FULL_MASS),
    );
    mismatch.spec.service = TankService::Crude;
    assert!(matches!(
        TankFarm::new(
            &fixture.layout,
            &fixture.weights,
            registry(),
            policy(),
            vec![mismatch]
        ),
        Err(TankError::Origin(OriginError::MassMismatch {
            attributed_fg: 449_398_999_999,
            material_fg: 449_399_000_000,
        }))
    ));
    let mut complete = seed(
        1,
        TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins()),
        envelope(FULL_MASS),
    );
    complete.spec.service = TankService::Crude;
    let mut insufficient_budget = policy();
    insufficient_budget.max_entries = 8;
    assert!(matches!(
        TankFarm::new(
            &fixture.layout,
            &fixture.weights,
            registry(),
            insufficient_budget,
            vec![complete]
        ),
        Err(TankError::Origin(OriginError::RetentionBudget))
    ));
}

#[test]
fn malformed_receipt_batches_cannot_partially_fill_a_tank_or_advance_generation() {
    let fixture = Fixture::new();
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.empty()),
            envelope(18_000_000_000),
        )],
    );
    let before = farm.digest();
    let duplicate = || incoming("same-id", TankContents::plain(fixture.water(1, 0)));
    assert!(matches!(
        farm.receive(&tank(1), SimTimeNs(1), vec![duplicate(), duplicate()]),
        Err(TankError::DuplicateReceiptInput(_))
    ));
    assert_eq!(farm.digest(), before);
    assert!(matches!(
        farm.receive(
            &tank(1),
            SimTimeNs(1),
            vec![
                incoming("first", TankContents::plain(fixture.water(1, 0))),
                incoming("second", TankContents::plain(fixture.water(1, 0))),
            ]
        ),
        Err(TankError::MaximumMassExceeded {
            actual_fg: 36_000_000_000,
            maximum_fg: 18_000_000_000,
            ..
        })
    ));
    assert_eq!(farm.digest(), before);
    let mut unknown = incoming("unknown", TankContents::plain(fixture.empty()));
    unknown.segregation = class("not-declared");
    assert!(matches!(
        farm.receive(&tank(1), SimTimeNs(1), vec![unknown]),
        Err(TankError::UnknownSegregationClass(id)) if id == class("not-declared")
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn foreign_layout_or_missing_used_atomic_weight_is_never_admitted() {
    let fixture = Fixture::new();
    let registry = || {
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap()
    };
    let foreign_layout = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("tankage-fixture", b"foreign-layout"),
        },
        fixture.layout.slots().to_vec(),
    )
    .unwrap();
    let foreign_stock = StreamInventory::new(
        &foreign_layout,
        [(
            WATER,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap();
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.empty()),
            envelope(FULL_MASS),
        )],
    );
    let before = farm.digest();
    assert!(matches!(
        farm.receive(
            &tank(1),
            SimTimeNs(1),
            vec![
                incoming("first", TankContents::plain(fixture.water(1, 0))),
                incoming("foreign", TankContents::plain(foreign_stock)),
            ]
        ),
        Err(TankError::Inventory(InventoryError::LayoutMismatch))
    ));
    assert_eq!(farm.digest(), before);
    let missing_weights =
        AtomicWeights::new(Digest32::of("tankage-fixture", b"missing-weights"), &[]).unwrap();
    assert!(matches!(
        TankFarm::new(
            &fixture.layout,
            &missing_weights,
            registry(),
            policy(),
            vec![seed(
                1,
                TankContents::plain(fixture.water(1, 0)),
                envelope(FULL_MASS)
            ),]
        ),
        Err(TankError::Inventory(InventoryError::MissingWeight(1)))
    ));
}

#[test]
fn invalid_limits_and_fraction_are_rejected_before_any_movement() {
    let fixture = Fixture::new();
    let registry = || {
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap()
    };
    for bad_envelope in [
        MassEnvelope {
            heel_fg: 19,
            minimum_stock_fg: 0,
            maximum_fg: 18,
        },
        MassEnvelope {
            heel_fg: 0,
            minimum_stock_fg: 19,
            maximum_fg: 18,
        },
    ] {
        assert!(matches!(
            TankFarm::new(&fixture.layout, &fixture.weights, registry(), policy(), vec![
                seed(1, TankContents::plain(fixture.empty()), bad_envelope),
            ]),
            Err(TankError::InvalidEnvelope(id)) if id == tank(1)
        ));
    }
    assert!(matches!(
        DrawFraction::new(0, 0),
        Err(TankError::InvalidFraction)
    ));
    let mut farm = farm(
        &fixture,
        vec![seed(
            1,
            TankContents::plain(fixture.water(2, 0)),
            envelope(36_000_000_000),
        )],
    );
    let before = farm.digest();
    assert!(matches!(
        farm.transfer(&tank(1), &tank(1), SimTimeNs(1), half(), &IntegerApportioner),
        Err(MovementError::Tank(TankError::SameTankTransfer(id))) if id == tank(1)
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn farm_identity_is_order_independent_and_binds_actual_weight_values() {
    let fixture = Fixture::new();
    let registry = || {
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap()
    };
    let first = seed(
        1,
        TankContents::plain(fixture.water(12, 0)),
        envelope(1_000_000_000_000),
    );
    let second = seed(
        2,
        TankContents::plain(fixture.water(6, 0)),
        envelope(1_000_000_000_000),
    );
    let forward = farm(&fixture, vec![first.clone(), second.clone()]);
    let backward = farm(&fixture, vec![second.clone(), first.clone()]);
    assert_eq!(forward.digest(), backward.digest());
    assert_eq!(
        forward.configuration_digest(),
        backward.configuration_digest()
    );
    // Reusing an edition label must not conceal different supplied weights.
    let changed_weights = AtomicWeights::new(
        fixture.weights.revision(),
        &[(1, 2_000_000), (8, 16_000_000)],
    )
    .unwrap();
    let changed = TankFarm::new(
        &fixture.layout,
        &changed_weights,
        registry(),
        policy(),
        vec![first, second],
    )
    .unwrap();
    assert_eq!(forward.tank(&tank(1)).unwrap().mass_fg(), 216_000_000_000);
    assert_eq!(changed.tank(&tank(1)).unwrap().mass_fg(), 240_000_000_000);
    assert_ne!(
        forward.configuration_digest(),
        changed.configuration_digest()
    );
    assert_ne!(forward.digest(), changed.digest());
}
