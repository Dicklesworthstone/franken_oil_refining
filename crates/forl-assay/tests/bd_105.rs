//! In-memory exact material and decision-time witnesses for the measured assay path.
use forl_assay::*;
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_basis::{ComponentIx, ComponentKind, ExactApportioner, RecipientWeight, TbpBasisPair};
use forl_types::{AxisStamp, FixKind, Refusal, WorldId};

fn axis(name: &str) -> TimeAxis {
    TimeAxis::Sim(WorldId::parse(name).unwrap())
}
fn cutoff(t: i64) -> AsOf<SimTimeNs> {
    AsOf::at(axis("world-a"), SimTimeNs(t)).unwrap()
}
fn name(s: &str) -> ReferenceKind {
    ReferenceKind::parse(s).unwrap()
}
fn digest(s: &str) -> Digest32 {
    Digest32::of("assay-test", s.as_bytes())
}
fn evidence(available: i64, recorded: i64) -> AssayEvidence {
    AssayEvidence {
        grade: GradeToken::parse("grade:toy").unwrap(),
        batch: name("batch-a"),
        method: DependencyRef {
            kind: name("atmospheric-tbp"),
            digest: digest("method"),
        },
        sampling: digest("sampling"),
        custody: digest("custody"),
        source: digest("source"),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis("world-a"),
            (SimTimeNs(0), SimTimeNs(1000)),
            Some(SimTimeNs(1)),
            SimTimeNs(available),
            SimTimeNs(recorded),
            None,
        )
        .unwrap(),
    }
}
fn amounts(carbon: i64) -> AssayAmounts {
    AssayAmounts {
        bulk_umol: [carbon, 0, 0, 0, 0, 0, 0],
        ..AssayAmounts::default()
    }
}
fn knots(upper: i16, total: AssayAmounts) -> Vec<AssayKnot> {
    vec![
        AssayKnot {
            temperature_c: -50,
            cumulative: AssayAmounts::default(),
        },
        AssayKnot {
            temperature_c: upper,
            cumulative: total,
        },
    ]
}
fn pair() -> TbpBasisPair {
    let pin = DependencyRef {
        kind: name("synthetic-basis"),
        digest: digest("basis"),
    };
    TbpBasisPair::new(
        &pin,
        &[ComponentKind::AttributedLump {
            class: name("held-stock"),
            card: pin.clone(),
        }],
    )
    .unwrap()
}

#[test]
fn selected_revision_obeys_grade_batch_validity_and_both_inclusive_cutoffs() {
    let earlier = AssayRevision::new(evidence(5, 6), knots(20, amounts(8)), None).unwrap();
    let later = AssayRevision::new(evidence(10, 15), knots(20, amounts(9)), None).unwrap();
    let book = AssayBook::new(
        EvidenceLane::SyntheticTruth,
        vec![later.clone(), earlier.clone()],
    )
    .unwrap();
    let select = |grade: &str, batch: &str, valid_at: i64, at: &AsOf<SimTimeNs>| {
        book.select(grade, &name(batch), SimTimeNs(valid_at), at)
            .map(AssayRevision::digest)
    };
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(5)),
        Err(AssayLookupError::Missing)
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(6)),
        Ok(earlier.digest())
    );
    let historical = AsOf::new(axis("world-a"), SimTimeNs(9), SimTimeNs(99)).unwrap();
    assert_eq!(
        select("grade:toy", "batch-a", 1, &historical),
        Ok(earlier.digest())
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(14)),
        Ok(earlier.digest())
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(15)),
        Ok(later.digest())
    );
    assert_eq!(
        select("grade:toy", "batch-b", 1, &cutoff(15)),
        Err(AssayLookupError::Missing)
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1000, &cutoff(1010)),
        Err(AssayLookupError::Missing)
    );
    assert_eq!(
        select("toy", "batch-a", 1, &cutoff(15))
            .unwrap_err()
            .refusal_code(),
        Some(112)
    );
    assert_eq!(
        AssayLookupError::Missing.missing_fix(),
        Some(FixKind::SupplyInput { field: "assay" })
    );
    assert_eq!(
        QuadTemporalStamp::<SimTimeNs>::decode(&later.evidence().stamp.encode()).unwrap(),
        later.evidence().stamp
    );
    assert!(matches!(
        later.cut_as_of(&cutoff(12), &pair(), &IntegerApportioner),
        Err(AssayCutError::Unavailable)
    ));
    assert!(matches!(
        later.cut_as_of(&cutoff(1000), &pair(), &IntegerApportioner),
        Err(AssayCutError::OutsideValidity {
            valid_at: SimTimeNs(1000)
        })
    ));
    let historical_cut = later
        .cut_at(SimTimeNs(1), &cutoff(1000), &pair(), &IntegerApportioner)
        .unwrap();
    assert_ne!(
        historical_cut.digest(),
        later
            .cut_at(SimTimeNs(2), &cutoff(1000), &pair(), &IntegerApportioner)
            .unwrap()
            .digest()
    );
    let wrong_world = AsOf::at(axis("world-b"), SimTimeNs(80)).unwrap();
    assert!(matches!(
        later.cut_as_of(&wrong_world, &pair(), &IntegerApportioner),
        Err(AssayCutError::Time(_))
    ));
}

#[test]
fn conflicting_visible_revisions_require_disambiguation_and_duplicates_are_idempotent() {
    let one = AssayRevision::new(evidence(5, 6), knots(20, amounts(8)), None).unwrap();
    let two = AssayRevision::new(evidence(5, 6), knots(20, amounts(9)), None).unwrap();
    for rows in [
        vec![one.clone(), two.clone()],
        vec![two.clone(), one.clone()],
    ] {
        let book = AssayBook::new(EvidenceLane::SyntheticTruth, rows).unwrap();
        assert!(matches!(
            book.select("grade:toy", &name("batch-a"), SimTimeNs(1), &cutoff(6)),
            Err(AssayLookupError::Ambiguous { .. })
        ));
    }
    let book =
        AssayBook::new(EvidenceLane::SyntheticTruth, vec![one.clone(), one.clone()]).unwrap();
    assert_eq!(
        book.select("grade:toy", &name("batch-a"), SimTimeNs(1), &cutoff(6))
            .unwrap()
            .digest(),
        one.digest()
    );
}

#[test]
fn measured_interval_closes_every_account_with_known_fine_grains_and_separate_open_tail() {
    // The first two fine children are in different coarse slots. This makes the
    // tie direction visible after restriction even at 2^54 - 1 and i64::MAX.
    let high = AssayAmounts {
        bulk_umol: [(1 << 54) - 1, i64::MAX, 5, 4, 3, 2, 1],
        ash_ug: 7,
        organic_chlorine_nmol: 3,
    };
    let tail = amounts(20);
    let inputs = vec![
        AssayKnot {
            temperature_c: -46,
            cumulative: AssayAmounts::default(),
        },
        AssayKnot {
            temperature_c: -44,
            cumulative: high,
        },
    ];
    let rev = AssayRevision::new(evidence(5, 6), inputs.clone(), Some(tail)).unwrap();
    let basis = pair();
    let cut = rev
        .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
        .unwrap();
    let left = cut.rows()[&ComponentIx(0)];
    let right = cut.rows()[&ComponentIx(1)];
    assert_eq!(left.bulk_umol, [1 << 53, i64::MAX / 2 + 1, 3, 2, 2, 1, 1]);
    assert_eq!(
        right.bulk_umol,
        [(1 << 53) - 1, i64::MAX / 2, 2, 2, 1, 1, 0]
    );
    assert_eq!(
        (
            left.ash_ug,
            right.ash_ug,
            left.organic_chlorine_nmol,
            right.organic_chlorine_nmol
        ),
        (4, 3, 2, 1)
    );
    assert_eq!(cut.rows()[&cut.residue_slot().unwrap()], tail);
    assert_eq!(
        &cut.layout().slots()[..basis.coarse().slots().len()],
        basis.coarse().slots()
    );
    assert_eq!(cut.residue_slot(), Some(ComponentIx(181)));
    assert_eq!(cut.endpoint_c(), -44);
    assert_eq!(cut.receipts().len(), 9);
    let proof: &ApportionmentReceipt = &cut.receipts()[0].receipt;
    assert_eq!(proof.total, i128::from((1_i64 << 54) - 1));
    let direct = IntegerApportioner
        .apportion(
            proof.column,
            proof.total,
            &[
                RecipientWeight {
                    component: ComponentIx(4),
                    weight: 1,
                },
                RecipientWeight {
                    component: ComponentIx(5),
                    weight: 1,
                },
            ],
        )
        .unwrap();
    assert_eq!(proof.digest(), direct.receipt.digest());
    let reverse = AssayRevision::new(
        evidence(5, 6),
        inputs.into_iter().rev().collect(),
        Some(tail),
    )
    .unwrap();
    assert_eq!(rev.digest(), reverse.digest());
    assert_eq!(
        cut.digest(),
        reverse
            .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
            .unwrap()
            .digest()
    );
}

#[test]
fn no_residue_or_extrapolation_is_inferred_at_partial_assay_endpoint() {
    let basis = pair();
    let rev = AssayRevision::new(evidence(5, 6), knots(-45, amounts(75)), None).unwrap();
    let result = rev
        .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(result.residue_slot(), None);
    assert_eq!(result.rows().len(), 1);
    assert_eq!(result.rows()[&ComponentIx(0)], amounts(75));
    assert_eq!(result.layout(), basis.coarse());
    let rev =
        AssayRevision::new(evidence(5, 6), knots(-45, amounts(75)), Some(amounts(25))).unwrap();
    let result = rev
        .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(result.rows().len(), 2);
    assert_eq!(result.rows()[&ComponentIx(0)], amounts(75));
    assert_eq!(result.rows()[&ComponentIx(181)], amounts(25));
    assert_eq!(rev.totals(), amounts(100));
}

#[test]
fn invalid_or_prohibited_assays_cannot_produce_physical_inputs() {
    let mut rows = knots(20, amounts(10));
    rows.push(AssayKnot {
        temperature_c: 30,
        cumulative: amounts(9),
    });
    assert!(matches!(
        AssayRevision::new(evidence(5, 6), rows, None),
        Err(AssayRevisionError::DecreasingAccount {
            at_c: 30,
            column: 0
        })
    ));
    assert!(matches!(
        AssayRevision::new(evidence(5, 6), knots(851, amounts(5)), None),
        Err(AssayRevisionError::TemperatureOutsideBasis(851))
    ));
    assert!(matches!(
        AssayRevision::new(
            evidence(5, 6),
            knots(10, amounts(i64::MAX)),
            Some(amounts(1))
        ),
        Err(AssayRevisionError::AccountOverflow { column: 0 })
    ));
    let mut reference = evidence(5, 6);
    reference.rights = AssayRights::ReferenceOnly;
    let reference = AssayRevision::new(reference, knots(10, amounts(5)), None).unwrap();
    assert!(matches!(
        reference.cut_as_of(&cutoff(6), &pair(), &IntegerApportioner),
        Err(AssayCutError::ReferenceOnly)
    ));
    let mut synthetic = evidence(5, 6);
    synthetic.lane = EvidenceLane::PublicObserved;
    assert_eq!(
        AssayRevision::new(synthetic, knots(10, amounts(5)), None),
        Err(AssayRevisionError::SyntheticLaneRequired)
    );
}

/// A guard outside this crate reads from the stamp when a revision became known, and so can turn it away from an earlier decision.
#[test]
fn a_revision_tells_a_guard_when_it_became_available() {
    let revision = AssayRevision::new(evidence(10, 15), knots(20, amounts(9)), None).unwrap();
    let stamp = &revision.evidence().stamp;
    assert_eq!(stamp.available(), SimTimeNs(10));
    let known_at = |decision| {
        let decision = AxisStamp::Sim(evidence(decision, decision).stamp);
        AxisStamp::Sim(stamp.clone()).available_as_of(&decision)
    };
    assert_eq!([9, 10].map(known_at), [Ok(false), Ok(true)]);
}

/// One nanosecond before the only revision is recorded, the grade has none. The refusal asks for the assay.
#[test]
fn a_grade_without_a_known_revision_asks_for_its_assay() {
    let revision = AssayRevision::new(evidence(10, 15), knots(20, amounts(9)), None).unwrap();
    let book = AssayBook::new(EvidenceLane::SyntheticTruth, vec![revision]).unwrap();
    let select = |at: &AsOf<SimTimeNs>| {
        book.select("grade:toy", &name("batch-a"), SimTimeNs(1), at)
            .map(AssayRevision::digest)
    };
    assert!(select(&cutoff(15)).is_ok());
    let error = select(&cutoff(14)).unwrap_err();
    assert_eq!(error.refusal_code(), Some(212));
    let refusal = Refusal::new(
        212,
        error.subcase(),
        error.raised_by(),
        format!("{error:?}"),
    )
    .unwrap();
    assert_eq!(refusal.subcase(), Some("assay_missing"));
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.fix(), &FixKind::SupplyInput { field: "assay" });
    assert_eq!(error.missing_fix().as_ref(), Some(refusal.fix()));
}
