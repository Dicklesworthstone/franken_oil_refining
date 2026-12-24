mod support;

use std::cell::Cell;

use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::ColumnSplit;
use forl_stream::origin::{OriginError, OriginSplitError, OriginVec};
use forl_stream::{
    ExactApportioner, InventoryError, RecipientWeight, SplitError, StreamInventory, TraceAccount,
};
use forl_tankage::linefill::{
    GradeToken, LinefillBatch, LinefillError, LinefillGrade, LinefillMovementError,
    LinefillOperationKind, LinefillPosition, LinefillSpec, MaterialInterfaceCard,
};
use forl_tankage::{DrawFraction, OriginPolicy, SegregationRegistry, TankContents, TankError};
use forl_types::{Digest32, ReferenceKind, SimTimeNs};
use support::*;

fn id(value: &str) -> ReferenceKind {
    ReferenceKind::parse(value).unwrap()
}
fn grade(value: &str) -> GradeToken {
    GradeToken::parse(&format!("grade:{value}")).unwrap()
}
fn half() -> DrawFraction {
    DrawFraction::new(1, 1).unwrap()
}
fn whole() -> DrawFraction {
    DrawFraction::new(1, 0).unwrap()
}
fn zero() -> DrawFraction {
    DrawFraction::new(0, 1).unwrap()
}

fn registry() -> SegregationRegistry {
    SegregationRegistry::new([class("clean")], [(class("clean"), class("clean"))]).unwrap()
}

fn spec(tracked: bool) -> LinefillSpec {
    let names = ["a", "b", "transmix"];
    LinefillSpec {
        line: id("line-one"),
        shipper: id("shipper-one"),
        capacity_fg: FULL_MASS * 8,
        max_lots: 32,
        max_operations: 128,
        max_lot_ids: 128,
        track_origins: tracked,
        origin_policy: OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 16,
        },
        line_class: class("clean"),
        grades: names
            .iter()
            .map(|name| LinefillGrade {
                grade: grade(name),
                segregation: class("clean"),
            })
            .collect(),
        interfaces: names
            .iter()
            .flat_map(|from| {
                names.iter().map(move |to| MaterialInterfaceCard {
                    id: id(&format!("card-{from}-{to}")),
                    from: grade(from),
                    to: grade(to),
                    tail_fraction: zero(),
                    head_fraction: zero(),
                    transmix_grade: grade("transmix"),
                })
            })
            .collect(),
    }
}

fn with_cut(mut config: LinefillSpec) -> LinefillSpec {
    let card = config
        .interfaces
        .iter_mut()
        .find(|card| card.from == grade("a") && card.to == grade("b"))
        .unwrap();
    card.tail_fraction = half();
    card.head_fraction = half();
    config
}

fn position(fixture: &Fixture, config: LinefillSpec) -> LinefillPosition<'_> {
    LinefillPosition::new(
        &fixture.layout,
        &fixture.weights,
        registry(),
        config,
        SimTimeNs(0),
    )
    .unwrap()
}

fn batch(name: &str, token: &str, contents: TankContents, eligible_at: i64) -> LinefillBatch {
    LinefillBatch {
        id: id(name),
        cycle: id("cycle-one"),
        grade: grade(token),
        contents,
        eligible_at: SimTimeNs(eligible_at),
    }
}

fn tracked(fixture: &Fixture, tag: u8) -> TankContents {
    TankContents::tracked(
        fixture.heterogeneous(),
        OriginVec::single(origin(tag), FULL_MASS as i128).unwrap(),
    )
}

fn expect_error<T>(
    result: Result<T, LinefillMovementError<ApportionmentError>>,
    expected: LinefillError,
) {
    match result {
        Err(LinefillMovementError::Linefill(actual)) => assert_eq!(actual, expected),
        Err(other) => panic!("wrong native error: {other:?}"),
        Ok(_) => panic!("linefill operation unexpectedly succeeded"),
    }
}

fn assert_material_closure(
    fixture: &Fixture,
    inputs: &[StreamInventory],
    outputs: &[StreamInventory],
) {
    let before = StreamInventory::mix(&fixture.layout, inputs).unwrap();
    let after = StreamInventory::mix(&fixture.layout, outputs).unwrap();
    // This checks every species/carry, bulk account and trace, rather than a
    // scalar mass assertion that could hide substitution of one element.
    assert_eq!(after, before);
    let expected = before.elements(&fixture.layout).unwrap();
    let actual = after.elements(&fixture.layout).unwrap();
    assert_eq!(actual.atoms_nmol, expected.atoms_nmol);
    assert_eq!(actual.ash_ug, expected.ash_ug);
    assert_eq!(
        fixture.weights.mass_fg(&actual),
        fixture.weights.mass_fg(&expected)
    );
}

/// An interface between two batches takes half of each. One femtogram stays on either side, the least there is, and both stay in the line.
#[test]
fn a_cut_that_leaves_one_femtogram_leaves_a_lot() {
    let fixture = Fixture::with_the_lightest_grain();
    let mut line = position(&fixture, with_cut(spec(false)));
    for (name, token, interface) in [("lot-a", "a", None), ("lot-b", "b", Some(id("mixed")))] {
        line.receive(
            SimTimeNs(0),
            &id(&format!("receive-{name}")),
            batch(name, token, TankContents::plain(fixture.mercury(2)), 0),
            interface,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    }
    let lots = line.lots().iter().map(|lot| lot.contents().inventory());
    let left = [1, 2, 1].map(|nmol| fixture.mercury(nmol));
    assert!(lots.eq(&left));
    assert_eq!(line.mass_fg(), 4);
}

/// Each limit alone is enough to refuse the line.
#[test]
fn a_line_without_room_or_beyond_the_catalog_limits_is_refused() {
    let fixture = Fixture::new();
    let refused = |change: fn(&mut LinefillSpec)| {
        let mut config = spec(false);
        change(&mut config);
        let start = SimTimeNs(0);
        let line =
            LinefillPosition::new(&fixture.layout, &fixture.weights, registry(), config, start);
        line.err() == Some(LinefillError::InvalidConfiguration)
    };
    assert!(!refused(|_| {}));
    assert!(!refused(|line| line.capacity_fg = i128::MAX as u128));
    assert!(!refused(|line| line.max_lots = line.max_lot_ids));
    // The largest catalog: 64 grades, and an interface for each pair.
    assert!(!refused(|line| {
        let first = (line.grades[0].clone(), line.interfaces[0].clone());
        let names: Vec<_> = (0..64).map(|k| grade(&format!("grade-{k}"))).collect();
        line.grades.clear();
        line.interfaces.clear();
        for from in &names {
            let mut row = first.0.clone();
            row.grade = from.clone();
            line.grades.push(row);
            for to in &names {
                let mut card = first.1.clone();
                card.id = id(&format!("interface-{}", line.interfaces.len()));
                (card.from, card.to) = (from.clone(), to.clone());
                card.transmix_grade = from.clone();
                line.interfaces.push(card);
            }
        }
        assert_eq!(line.interfaces.len(), 4096);
    }));
    for (k, change) in [
        (|line| line.capacity_fg = 0) as fn(&mut LinefillSpec),
        |line| line.capacity_fg = i128::MAX as u128 + 1,
        |line| line.max_lots = 0,
        |line| line.max_operations = 0,
        |line| line.max_lots = line.max_lot_ids + 1,
        |line| line.grades.clear(),
        |line| line.grades = vec![line.grades[0].clone(); 65],
        |line| line.interfaces = vec![line.interfaces[0].clone(); 4097],
        |line| line.line_class = class("unknown"),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(refused(change), "case {k}");
    }
}

/// The line's own conditions have no registered number. What lies below them keeps the number it has.
#[test]
fn every_linefill_refusal_carries_its_registered_code() {
    type Moved = LinefillMovementError<ApportionmentError>;
    let budget = || OriginError::RetentionBudget;
    for (error, code) in [
        (LinefillError::Overflow, Some(102)),
        (
            LinefillError::Inventory(InventoryError::Overflow),
            Some(102),
        ),
        (LinefillError::Origin(budget()), Some(105)),
        (LinefillError::Tank(TankError::InvalidFraction), Some(902)),
        (LinefillError::WrongFront, None),
    ] {
        assert_eq!(error.refusal_code(), code, "{error:?}");
        assert_eq!(Moved::Linefill(error).refusal_code(), code);
    }
    for (error, code) in [
        (Moved::Split(SplitError::Overflow), Some(102)),
        (Moved::Split(SplitError::InvalidAllocation), None),
        (
            Moved::OriginSplit(OriginSplitError::WeightDomain),
            Some(102),
        ),
        (
            Moved::OriginSplit(OriginSplitError::Origin(budget())),
            Some(105),
        ),
    ] {
        assert_eq!(error.refusal_code(), code, "{error:?}");
    }
}

/// The bytes under a receipt's digest: a change of the format shows here, and it needs a new schema tag.
#[test]
fn linefill_receipts_keep_their_digests() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, spec(true));
    let contents = TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins());
    let received = line
        .receive(
            SimTimeNs(0),
            &id("receive-one"),
            batch("lot-a", "a", contents, 2),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let drawn = line
        .drain_front(
            SimTimeNs(2),
            &id("draw-one"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(
        [received.receipt, drawn.receipt].map(|receipt| receipt.digest().to_string()),
        [
            "e25b3c2fe61c2264ccc2ce72ab959666c5ec73cbe60d32868a77b71bf56ef229",
            "bc735ca3eb06dac53cf28802fb2284ab26c26fc2e3c86395450908d1d7915e4c",
        ]
    );
}

#[test]
fn partial_front_draw_uses_real_column_grains_and_ten_origin_cohorts() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, spec(true));
    line.receive(
        SimTimeNs(0),
        &id("receive-one"),
        batch(
            "lot-a",
            "a",
            TankContents::tracked(fixture.heterogeneous(), fixture.ten_origins()),
            2,
        ),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = line.digest();
    let physical_before = line.position_digest();
    let previous = line.head();
    let out = line
        .drain_front(
            SimTimeNs(2),
            &id("draw-one"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let parcel = out.parcel.unwrap();
    assert!(!out.replayed);
    assert_eq!(parcel.lot, id("lot-a"));
    assert_eq!(parcel.grade, grade("a"));
    assert!(!parcel.transmix);
    assert_eq!(parcel.contents.inventory(), &fixture.drawn_half());
    let remaining = line.front().unwrap();
    assert_eq!(remaining.id(), &id("lot-a"));
    assert_eq!(remaining.cycle(), Some(&id("cycle-one")));
    assert_eq!(remaining.contents().inventory(), &fixture.retained_half());
    assert_eq!(line.mass_fg(), RETAINED_MASS);
    assert_eq!(out.receipt.moved_mass_fg(), DRAWN_MASS);
    assert_ne!(DRAWN_MASS, FULL_MASS / 2);
    assert_eq!(out.receipt.kind(), LinefillOperationKind::Discharge);
    assert_eq!(out.receipt.before_state(), before);
    assert_eq!(out.receipt.after_state(), line.digest());
    assert_eq!(out.receipt.before_position(), physical_before);
    assert_eq!(out.receipt.after_position(), line.position_digest());
    assert_eq!(out.receipt.previous(), previous);
    assert_eq!(out.receipt.digest(), line.head());
    assert_eq!(
        out.receipt.moved_contents_digest(),
        parcel.contents.digest()
    );
    assert_eq!(out.receipt.at(), SimTimeNs(2));
    assert_eq!(
        out.material_receipts
            .iter()
            .map(|r| r.total)
            .collect::<Vec<_>>(),
        [400, 11, 23, 3, 5, 7, 9, 3, 1]
    );
    assert_eq!(out.origin_receipts.len(), 10);
    let material_proofs: Vec<_> = out.material_receipts.iter().map(|r| r.digest()).collect();
    let origin_proofs: Vec<_> = out.origin_receipts.iter().map(|r| r.digest()).collect();
    assert_eq!(out.receipt.material_proofs(), material_proofs.as_slice());
    assert_eq!(out.receipt.origin_proofs(), origin_proofs.as_slice());
    let drawn_origins = parcel.contents.origins().unwrap();
    let retained_origins = remaining.contents().origins().unwrap();
    for tag in 1..=10 {
        assert_eq!(drawn_origins.bound_fg(origin(tag)), 18_663_500_000);
        assert_eq!(retained_origins.bound_fg(origin(tag)), 26_276_400_000);
    }
    assert_eq!(drawn_origins.total_fg(), DRAWN_MASS as i128);
    assert_eq!(retained_origins.total_fg(), RETAINED_MASS as i128);
    assert_material_closure(
        &fixture,
        &[fixture.heterogeneous()],
        &[
            parcel.contents.inventory().clone(),
            remaining.contents().inventory().clone(),
        ],
    );
}

#[test]
fn future_front_blocks_later_eligible_lots_and_partial_draw_preserves_fifo() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, spec(false));
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", TankContents::plain(fixture.water(4, 0)), 10),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    line.receive(
        SimTimeNs(0),
        &id("receive-b"),
        batch("lot-b", "a", TankContents::plain(fixture.water(8, 0)), 0),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    assert_eq!(
        line.lots()
            .iter()
            .map(|lot| lot.id().clone())
            .collect::<Vec<_>>(),
        [id("lot-a"), id("lot-b")]
    );
    let before = line.digest();
    expect_error(
        line.drain_front(
            SimTimeNs(9),
            &id("too-early"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::NotEligible,
    );
    expect_error(
        line.drain_front(
            SimTimeNs(10),
            &id("skip-head"),
            &id("lot-b"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::WrongFront,
    );
    assert_eq!(line.digest(), before);
    let partial = line
        .drain_front(
            SimTimeNs(10),
            &id("partial"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(
        partial.parcel.unwrap().contents.inventory(),
        &fixture.water(2, 0)
    );
    assert_eq!(line.front().unwrap().id(), &id("lot-a"));
    assert_eq!(line.lots().len(), 2);
    line.drain_front(
        SimTimeNs(10),
        &id("finish-a"),
        &id("lot-a"),
        whole(),
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    assert_eq!(line.front().unwrap().id(), &id("lot-b"));
    let last = line
        .drain_front(
            SimTimeNs(10),
            &id("finish-b"),
            &id("lot-b"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(
        last.parcel.unwrap().contents.inventory(),
        &fixture.water(8, 0)
    );
    assert!(line.front().is_none());
    assert_eq!(line.mass_fg(), 0);
}

#[test]
fn declared_interface_cuts_both_neighbors_without_losing_trace_or_origin_material() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, with_cut(spec(true)));
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", tracked(&fixture, 20), 1),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let result = line
        .receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", tracked(&fixture, 21), 5),
            Some(id("interface-ab")),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(line.mass_fg(), FULL_MASS * 2);
    assert_eq!(
        line.lots()
            .iter()
            .map(|lot| lot.id().clone())
            .collect::<Vec<_>>(),
        [id("lot-a"), id("interface-ab"), id("lot-b")]
    );
    let lots: Vec<_> = line.lots().iter().collect();
    assert_eq!(lots[0].contents().inventory(), &fixture.retained_half());
    assert_eq!(lots[2].contents().inventory(), &fixture.retained_half());
    assert!(!lots[0].is_transmix());
    assert!(!lots[2].is_transmix());
    assert!(lots[1].is_transmix());
    assert_eq!(lots[1].grade(), &grade("transmix"));
    assert_eq!(lots[1].eligible_at(), SimTimeNs(5));
    assert_eq!(lots[1].cycle(), None);
    let expected_interface = StreamInventory::mix(
        &fixture.layout,
        &[fixture.drawn_half(), fixture.drawn_half()],
    )
    .unwrap();
    assert_eq!(lots[1].contents().inventory(), &expected_interface);
    assert_eq!(
        lots[1]
            .contents()
            .inventory()
            .traces()
            .get(&TraceAccount::MagnesiumChloride),
        None
    );
    assert_eq!(
        lots[1]
            .contents()
            .inventory()
            .traces()
            .get(&TraceAccount::OrganicChlorine(RESIDUE)),
        Some(&2)
    );
    let origins = lots[1].contents().origins().unwrap();
    assert_eq!(origins.bound_fg(origin(20)), DRAWN_MASS as i128);
    assert_eq!(origins.bound_fg(origin(21)), DRAWN_MASS as i128);
    assert_eq!(origins.total_fg(), 373_270_000_000);
    assert!(result.receipt.interface_digest().is_some());
    assert_eq!(result.receipt.moved_mass_fg(), FULL_MASS);
    assert_eq!(result.material_receipts.len(), 18);
    assert_eq!(result.origin_receipts.len(), 2);
    let before_outputs: Vec<_> = lots
        .iter()
        .map(|lot| lot.contents().inventory().clone())
        .collect();
    assert_material_closure(
        &fixture,
        &[fixture.heterogeneous(), fixture.heterogeneous()],
        &before_outputs,
    );

    let first = line
        .drain_front(
            SimTimeNs(1),
            &id("out-a"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap()
        .parcel
        .unwrap();
    let pending = line.digest();
    expect_error(
        line.drain_front(
            SimTimeNs(4),
            &id("out-ab"),
            &id("interface-ab"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::NotEligible,
    );
    assert_eq!(line.digest(), pending);
    let middle = line
        .drain_front(
            SimTimeNs(5),
            &id("out-ab"),
            &id("interface-ab"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap()
        .parcel
        .unwrap();
    let last = line
        .drain_front(
            SimTimeNs(5),
            &id("out-b"),
            &id("lot-b"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap()
        .parcel
        .unwrap();
    assert!(middle.transmix);
    assert_eq!(line.mass_fg(), 0);
    assert_material_closure(
        &fixture,
        &[fixture.heterogeneous(), fixture.heterogeneous()],
        &[
            first.contents.inventory().clone(),
            middle.contents.inventory().clone(),
            last.contents.inventory().clone(),
        ],
    );
}

#[test]
fn an_interface_takes_every_cut_and_leaves_no_empty_lot() {
    let fixture = Fixture::new();
    let a_hundredth = || DrawFraction::new(1, 99).unwrap();
    for (tail, head, expected) in [
        (whole(), whole(), vec!["interface-ab"]),
        (half(), whole(), vec!["lot-a", "interface-ab"]),
        (whole(), half(), vec!["interface-ab", "lot-b"]),
        (zero(), whole(), vec!["lot-a", "interface-ab"]),
        (half(), zero(), vec!["lot-a", "interface-ab", "lot-b"]),
        (zero(), half(), vec!["lot-a", "interface-ab", "lot-b"]),
        // Less than one grain of either lot, so nothing mixes.
        (a_hundredth(), a_hundredth(), vec!["lot-a", "lot-b"]),
    ] {
        let mut config = with_cut(spec(false));
        for card in &mut config.interfaces {
            if card.from == grade("a") && card.to == grade("b") {
                (card.tail_fraction, card.head_fraction) = (tail, head);
            }
        }
        let mut line = position(&fixture, config);
        for (lot, token, interface) in [
            ("lot-a", "a", None),
            ("lot-b", "b", Some(id("interface-ab"))),
        ] {
            line.receive(
                SimTimeNs(0),
                &id(&format!("receive-{lot}")),
                batch(lot, token, TankContents::plain(fixture.water(2, 0)), 0),
                interface,
                &IntegerApportioner,
                |receipt| receipt.digest(),
            )
            .unwrap();
        }
        let lots = line.lots().iter();
        assert_eq!(
            lots.map(|lot| lot.id().clone()).collect::<Vec<_>>(),
            expected.into_iter().map(id).collect::<Vec<_>>()
        );
    }
}

#[test]
fn no_interface_default_or_unbound_interface_identity_is_inferred() {
    let fixture = Fixture::new();
    let mut absent = spec(false);
    absent
        .interfaces
        .retain(|card| !(card.from == grade("a") && card.to == grade("b")));
    let mut line = position(&fixture, absent);
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 0),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = line.digest();
    expect_error(
        line.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::MissingInterface,
    );
    assert_eq!(line.digest(), before);

    let mut cut = position(&fixture, with_cut(spec(false)));
    cut.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 0),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = cut.digest();
    expect_error(
        cut.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::InterfaceIdRequired,
    );
    assert_eq!(cut.digest(), before);
    cut.receive(
        SimTimeNs(1),
        &id("receive-b"),
        batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
        Some(id("interface-ab")),
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();

    let mut explicit_zero = position(&fixture, spec(false));
    explicit_zero
        .receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let before = explicit_zero.digest();
    expect_error(
        explicit_zero.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
            Some(id("invented-interface")),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::UnexpectedInterfaceId,
    );
    assert_eq!(explicit_zero.digest(), before);
    let never_called = RejectAt {
        calls: Cell::new(0),
        fail_at: 1,
    };
    let zero_cut = explicit_zero
        .receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
            None,
            &never_called,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(never_called.calls.get(), 0);
    assert!(zero_cut.material_receipts.is_empty());
    assert!(zero_cut.receipt.interface_digest().is_none());
    assert_eq!(explicit_zero.lots().len(), 2);
}

#[test]
fn actual_capacity_and_declared_segregation_fail_without_spending_ids() {
    let fixture = Fixture::new();
    let mut config = spec(false);
    config.capacity_fg = FULL_MASS;
    let mut line = position(&fixture, config);
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch(
            "lot-a",
            "a",
            TankContents::plain(fixture.heterogeneous()),
            0,
        ),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = line.digest();
    expect_error(
        line.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.drawn_half()), 1),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::CapacityExceeded {
            actual_fg: FULL_MASS + DRAWN_MASS,
            maximum_fg: FULL_MASS,
        },
    );
    assert_eq!(line.digest(), before);
    line.drain_front(
        SimTimeNs(1),
        &id("make-room"),
        &id("lot-a"),
        half(),
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    line.receive(
        SimTimeNs(1),
        &id("receive-b"),
        batch("lot-b", "b", TankContents::plain(fixture.drawn_half()), 1),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    assert_eq!(line.mass_fg(), FULL_MASS);

    let mut config = spec(false);
    config
        .grades
        .iter_mut()
        .find(|entry| entry.grade == grade("b"))
        .unwrap()
        .segregation = class("dirty");
    let declared = SegregationRegistry::new(
        [class("clean"), class("dirty")],
        [(class("clean"), class("clean"))],
    )
    .unwrap();
    assert!(matches!(
        LinefillPosition::new(&fixture.layout, &fixture.weights, declared, config, SimTimeNs(0)),
        Err(LinefillError::Tank(TankError::ForbiddenSegregation { source, destination }))
            if source == class("dirty") && destination == class("clean")
    ));
}

#[test]
fn exact_replay_never_recreates_material_or_rewinds_the_current_cursor() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, spec(true));
    let incoming = batch("lot-a", "a", tracked(&fixture, 20), 0);
    let received = line
        .receive(
            SimTimeNs(0),
            &id("receive-a"),
            incoming.clone(),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let drawn = line
        .drain_front(
            SimTimeNs(2),
            &id("draw-a"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let receipt = drawn.receipt.clone();
    let current = (line.digest(), line.head(), line.now(), line.mass_fg());
    let never_called = RejectAt {
        calls: Cell::new(0),
        fail_at: 1,
    };
    let replay_receive = line
        .receive(
            SimTimeNs(0),
            &id("receive-a"),
            incoming.clone(),
            None,
            &never_called,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert!(replay_receive.replayed);
    assert_eq!(replay_receive.receipt, received.receipt);
    let replay_draw = line
        .drain_front(
            SimTimeNs(2),
            &id("draw-a"),
            &id("lot-a"),
            half(),
            &never_called,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert!(replay_draw.replayed);
    assert!(replay_draw.parcel.is_none());
    assert!(replay_draw.material_receipts.is_empty());
    assert!(replay_draw.origin_receipts.is_empty());
    assert_eq!(replay_draw.receipt, receipt);
    assert_eq!(never_called.calls.get(), 0);
    assert_eq!(
        (line.digest(), line.head(), line.now(), line.mass_fg()),
        current
    );
    let changed = batch("lot-a", "a", tracked(&fixture, 21), 0);
    expect_error(
        line.receive(
            SimTimeNs(0),
            &id("receive-a"),
            changed,
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::OperationConflict(id("receive-a")),
    );
    expect_error(
        line.drain_front(
            SimTimeNs(2),
            &id("draw-a"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::OperationConflict(id("draw-a")),
    );
    expect_error(
        line.drain_front(
            SimTimeNs(0),
            &id("receive-a"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::OperationConflict(id("receive-a")),
    );
    assert_eq!(
        (line.digest(), line.head(), line.now(), line.mass_fg()),
        current
    );
}

#[test]
fn time_and_consumed_lot_identity_cannot_be_reused_after_the_queue_empties() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, spec(false));
    line.receive(
        SimTimeNs(3),
        &id("receive-a"),
        batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 4),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    line.drain_front(
        SimTimeNs(4),
        &id("drain-a"),
        &id("lot-a"),
        whole(),
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = (line.digest(), line.head(), line.now());
    expect_error(
        line.receive(
            SimTimeNs(3),
            &id("receive-b"),
            batch("lot-b", "a", TankContents::plain(fixture.water(2, 0)), 4),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::TimeWentBackwards,
    );
    expect_error(
        line.receive(
            SimTimeNs(4),
            &id("reuse-a"),
            batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 4),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::LotIdUsed(id("lot-a")),
    );
    expect_error(
        line.receive(
            SimTimeNs(4),
            &id("receive-b"),
            batch("lot-b", "a", TankContents::plain(fixture.water(2, 0)), 3),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::EligibilityBeforeEnqueue,
    );
    assert_eq!((line.digest(), line.head(), line.now()), before);
    line.receive(
        SimTimeNs(4),
        &id("receive-b"),
        batch("lot-b", "a", TankContents::plain(fixture.water(2, 0)), 4),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    assert_eq!(line.front().unwrap().id(), &id("lot-b"));
}

#[test]
fn active_lot_and_retained_history_bounds_refuse_atomically() {
    let fixture = Fixture::new();
    let mut config = spec(false);
    config.max_lots = 1;
    let mut line = position(&fixture, config);
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 0),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = line.digest();
    expect_error(
        line.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::LotCapacity,
    );
    assert_eq!(line.digest(), before);
    line.drain_front(
        SimTimeNs(1),
        &id("drain-a"),
        &id("lot-a"),
        whole(),
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    line.receive(
        SimTimeNs(1),
        &id("receive-b"),
        batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();

    let mut config = spec(false);
    config.max_operations = 1;
    let mut bounded = position(&fixture, config);
    bounded
        .receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let before = bounded.digest();
    expect_error(
        bounded.drain_front(
            SimTimeNs(1),
            &id("drain-a"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::OperationCapacity,
    );
    assert_eq!(bounded.digest(), before);

    let mut config = spec(false);
    config.max_lots = 1;
    config.max_lot_ids = 1;
    let mut history = position(&fixture, config);
    history
        .receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", TankContents::plain(fixture.water(2, 0)), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    history
        .drain_front(
            SimTimeNs(1),
            &id("drain-a"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let before = history.digest();
    expect_error(
        history.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", TankContents::plain(fixture.water(2, 0)), 1),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::IdentityCapacity,
    );
    assert_eq!(history.digest(), before);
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
fn late_material_and_origin_failures_keep_original_errors_and_publish_no_partial_cut() {
    let fixture = Fixture::new();
    for fail_at in [2, 10] {
        let is_tracked = fail_at == 10;
        let mut line = position(&fixture, spec(is_tracked));
        let contents = if is_tracked {
            tracked(&fixture, 20)
        } else {
            TankContents::plain(fixture.heterogeneous())
        };
        line.receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", contents, 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
        let before = (line.digest(), line.head(), line.now());
        let kernel = RejectAt {
            calls: Cell::new(0),
            fail_at,
        };
        let out = line.drain_front(
            SimTimeNs(1),
            &id("draw-a"),
            &id("lot-a"),
            half(),
            &kernel,
            |receipt| receipt.digest(),
        );
        if is_tracked {
            assert!(matches!(
                out,
                Err(LinefillMovementError::OriginSplit(
                    OriginSplitError::Apportionment(ApportionmentError::ProductOutOfRange)
                ))
            ));
        } else {
            assert!(matches!(
                out,
                Err(LinefillMovementError::Split(SplitError::Apportionment(
                    ApportionmentError::ProductOutOfRange
                )))
            ));
        }
        assert_eq!(kernel.calls.get(), fail_at);
        assert_eq!((line.digest(), line.head(), line.now()), before);
        line.drain_front(
            SimTimeNs(1),
            &id("draw-a"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    }

    let mut line = position(&fixture, with_cut(spec(true)));
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", tracked(&fixture, 20), 0),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
    let before = (line.digest(), line.head(), line.now());
    let kernel = RejectAt {
        calls: Cell::new(0),
        fail_at: 11,
    };
    let out = line.receive(
        SimTimeNs(1),
        &id("receive-b"),
        batch("lot-b", "b", tracked(&fixture, 21), 1),
        Some(id("interface-ab")),
        &kernel,
        |receipt| receipt.digest(),
    );
    assert!(matches!(
        out,
        Err(LinefillMovementError::OriginSplit(
            OriginSplitError::Material(SplitError::Apportionment(
                ApportionmentError::ProductOutOfRange
            ))
        ))
    ));
    assert_eq!(kernel.calls.get(), 11);
    assert_eq!((line.digest(), line.head(), line.now()), before);
    assert_eq!(
        line.front().unwrap().contents().inventory(),
        &fixture.heterogeneous()
    );
    line.receive(
        SimTimeNs(1),
        &id("receive-b"),
        batch("lot-b", "b", tracked(&fixture, 21), 1),
        Some(id("interface-ab")),
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();
}

#[test]
fn cloned_positions_replay_identically_and_configuration_and_request_identity_are_bound() {
    let fixture = Fixture::new();
    let config = with_cut(spec(true));
    let mut permuted = config.clone();
    permuted.grades.reverse();
    permuted.interfaces.reverse();
    let mut left = position(&fixture, config);
    let mut right = position(&fixture, permuted);
    assert_eq!(left.digest(), right.digest());
    for line in [&mut left, &mut right] {
        line.receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", tracked(&fixture, 20), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
        line.receive(
            SimTimeNs(1),
            &id("receive-b"),
            batch("lot-b", "b", tracked(&fixture, 21), 1),
            Some(id("interface-ab")),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    }
    assert_eq!(left.digest(), right.digest());
    assert_eq!(left.head(), right.head());
    let saved = left.clone();
    let same = right
        .drain_front(
            SimTimeNs(2),
            &id("draw-a"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let equivalent = left
        .drain_front(
            SimTimeNs(2),
            &id("draw-a"),
            &id("lot-a"),
            DrawFraction::new(7, 7).unwrap(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(equivalent.receipt, same.receipt);
    assert_eq!(equivalent.parcel, same.parcel);
    assert_ne!(saved.digest(), left.digest());
    assert_eq!(saved.mass_fg(), FULL_MASS * 2);
    let mut proof_variant = saved.clone();
    let alternate = proof_variant
        .drain_front(
            SimTimeNs(2),
            &id("draw-a"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| Digest32::of("fixture-alternate-proof", receipt.digest().as_bytes()),
        )
        .unwrap();
    assert_eq!(alternate.parcel, same.parcel);
    assert_eq!(proof_variant.position_digest(), right.position_digest());
    assert_ne!(alternate.receipt.digest(), same.receipt.digest());
    assert_ne!(proof_variant.digest(), right.digest());

    let mut changed_config = with_cut(spec(true));
    changed_config
        .interfaces
        .iter_mut()
        .find(|card| card.from == grade("a") && card.to == grade("b"))
        .unwrap()
        .id = id("revised-interface-card");
    let changed = position(&fixture, changed_config);
    assert_ne!(
        changed.digest(),
        position(&fixture, with_cut(spec(true))).digest()
    );

    let mut unknown = spec(false);
    unknown.grades.push(unknown.grades[0].clone());
    assert!(matches!(
        LinefillPosition::new(
            &fixture.layout,
            &fixture.weights,
            registry(),
            unknown,
            SimTimeNs(0)
        ),
        Err(LinefillError::DuplicateGrade(_))
    ));
}

#[test]
fn admission_checks_real_origin_mass_and_rounding_that_cannot_move_a_grain() {
    let fixture = Fixture::new();
    let mut line = position(&fixture, spec(true));
    let initial = line.digest();
    expect_error(
        line.receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch(
                "lot-a",
                "a",
                TankContents::plain(fixture.heterogeneous()),
                0,
            ),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::OriginsRequired,
    );
    let wrong_mass = TankContents::tracked(
        fixture.heterogeneous(),
        OriginVec::single(origin(20), 1).unwrap(),
    );
    assert!(matches!(
        line.receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", wrong_mass, 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest()
        ),
        Err(LinefillMovementError::Linefill(LinefillError::Origin(
            OriginError::MassMismatch { .. }
        )))
    ));
    assert_eq!(line.digest(), initial);
    line.receive(
        SimTimeNs(0),
        &id("receive-a"),
        batch("lot-a", "a", tracked(&fixture, 20), 0),
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .unwrap();

    let mut untracked = position(&fixture, spec(false));
    expect_error(
        untracked.receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", tracked(&fixture, 20), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::OriginsForbidden,
    );
    expect_error(
        untracked.receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", TankContents::plain(fixture.empty()), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::EmptyLot,
    );
    untracked
        .receive(
            SimTimeNs(0),
            &id("receive-a"),
            batch("lot-a", "a", TankContents::plain(fixture.water(0, 1)), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    let before = (untracked.digest(), untracked.head(), untracked.now());
    expect_error(
        untracked.drain_front(
            SimTimeNs(1),
            &id("grain-draw"),
            &id("lot-a"),
            half(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        ),
        LinefillError::ZeroDischarge,
    );
    assert_eq!(
        (untracked.digest(), untracked.head(), untracked.now()),
        before
    );
    let out = untracked
        .drain_front(
            SimTimeNs(1),
            &id("grain-draw"),
            &id("lot-a"),
            whole(),
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
    assert_eq!(
        out.parcel.unwrap().contents.inventory(),
        &fixture.water(0, 1)
    );
}

#[test]
fn large_integer_parcel_never_rounds_through_float_or_nominal_volume() {
    let fixture = Fixture::new();
    for (initial, retained, drawn, mass_fg) in [
        // A zero carry uses whole µmol grain: exactly 2^54 - 1 µmol.
        (
            fixture.water(18_014_398_509_481_983, 0),
            fixture.water(9_007_199_254_740_992, 0),
            fixture.water(9_007_199_254_740_991, 0),
            162_129_586_585_337_838_000_000_000,
        ),
        // Exactly 2^54 - 1 nmol. Nonzero carry selects nanomole grain;
        // preserving whole µmol and signed carry totals promotes both
        // children by a whole unit, leaving carries -8 and -9.
        (
            fixture.water(18_014_398_509_482, -17),
            fixture.water(9_007_199_254_741, -8),
            fixture.water(9_007_199_254_741, -9),
            162_129_586_585_337_838_000_000,
        ),
    ] {
        let mut config = spec(false);
        config.capacity_fg = 400_000_000_000_000_000_000_000_000_000;
        let mut line = position(&fixture, config);
        line.receive(
            SimTimeNs(0),
            &id("receive-large"),
            batch("lot-large", "a", TankContents::plain(initial.clone()), 0),
            None,
            &IntegerApportioner,
            |receipt| receipt.digest(),
        )
        .unwrap();
        let out = line
            .drain_front(
                SimTimeNs(1),
                &id("draw-large"),
                &id("lot-large"),
                half(),
                &IntegerApportioner,
                |receipt| receipt.digest(),
            )
            .unwrap();
        let parcel = out.parcel.unwrap();
        assert_eq!(parcel.contents.inventory(), &drawn);
        assert_eq!(line.front().unwrap().contents().inventory(), &retained);
        assert_eq!(out.receipt.moved_mass_fg(), mass_fg);
        assert_eq!(out.material_receipts[0].total, 18_014_398_509_481_983);
        assert_eq!(out.material_receipts[0].remainder_units, 1);
        assert_material_closure(
            &fixture,
            &[initial],
            &[
                parcel.contents.inventory().clone(),
                line.front().unwrap().contents().inventory().clone(),
            ],
        );
    }
}
