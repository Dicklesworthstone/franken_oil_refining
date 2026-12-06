//! BD-062 / §49.4–49.6: republication identities survive correction and replay.

use forl_ingest::{
    AvailabilityBasis, AvailabilityInterval, FetchReceipt, FetchSpec, IngestError, IngestVintage,
    ParserId, Recorded, ReleaseBasis, ReleaseEvidence, SelectionMode, VintageLedger,
};
use forl_src::{Digest32, SourceId, UtcInstant, VintageId};

const PARSER: ParserId = ParserId {
    name: "alias-fixture",
    version: "1.0.0",
};
const NEXT_PARSER: ParserId = ParserId {
    name: "alias-fixture",
    version: "2.0.0",
};

fn source() -> SourceId {
    SourceId::parse("SRC:EIA-01").unwrap()
}
fn id(value: &str) -> VintageId {
    VintageId::parse(value).unwrap()
}

fn receipt(source: &SourceId, bytes: &[u8], fetched: i64) -> FetchReceipt {
    FetchReceipt::new(
        FetchSpec {
            source: source.clone(),
            route: "https://example.invalid/release.csv".into(),
            fetched_utc: UtcInstant(fetched),
            http_status: 200,
            mirror: None,
            key_ref: None,
            terms_snapshot: Digest32::of_content(b"fixture terms"),
        },
        bytes,
    )
}

fn observed(
    source: &SourceId,
    name: &str,
    bytes: &[u8],
    released: i64,
    fetched: i64,
    parser: ParserId,
) -> IngestVintage {
    let release = ReleaseEvidence::new(
        name,
        Digest32::of_content(bytes),
        Digest32::of_content(b"fixture archived release evidence"),
        (UtcInstant(released), UtcInstant(released)),
        ReleaseBasis::PublisherTimestamp,
        None,
    )
    .unwrap();
    IngestVintage::observed(id(name), &receipt(source, bytes, fetched), &release, parser).unwrap()
}

fn read_id(ledger: &VintageLedger, source: &SourceId, at: i64, mode: SelectionMode) -> VintageId {
    ledger
        .as_known_at(source, UtcInstant(at), mode)
        .unwrap()
        .vintage()
        .clone()
}

fn refuses_without_mutation(ledger: &mut VintageLedger, vintage: IngestVintage) {
    let before = ledger.clone();
    assert!(matches!(
        ledger.record(vintage),
        Err(IngestError::Misuse { .. })
    ));
    assert_eq!(*ledger, before);
}

#[test]
fn correction_can_target_a_folded_republication_in_both_time_modes() {
    let source = source();
    let mut ledger = VintageLedger::new();
    ledger
        .record(observed(&source, "original", b"A", 10, 11, PARSER))
        .unwrap();
    let alias = IngestVintage::first_fetch(
        id("republished"),
        &receipt(&source, b"A", 21),
        "republished",
        PARSER,
    );
    assert_eq!(
        ledger.record(alias).unwrap(),
        Recorded::Republication {
            kept: id("original")
        }
    );
    assert_eq!(
        ledger
            .record(
                observed(&source, "corrected", b"B", 30, 31, PARSER).superseding(id("republished"))
            )
            .unwrap(),
        Recorded::Correction {
            supersedes: id("original")
        },
    );
    assert_eq!(ledger.vintages(&source).len(), 2);
    assert_eq!(
        ledger.vintages(&source)[1].supersedes(),
        Some(&id("original"))
    );
    for (mode, before, after) in [
        (SelectionMode::PubliclyAvailableAtTime, 29, 30),
        (SelectionMode::RecordedBySystem, 30, 31),
    ] {
        assert_eq!(read_id(&ledger, &source, before, mode), id("original"));
        assert_eq!(read_id(&ledger, &source, after, mode), id("corrected"));
    }
}

#[test]
fn a_folded_id_cannot_be_reused_for_other_bytes_parser_kind_or_lineage() {
    let source = source();
    let mut ledger = VintageLedger::new();
    ledger
        .record(observed(&source, "original", b"A", 10, 11, PARSER))
        .unwrap();
    let alias = observed(&source, "alias", b"A", 20, 21, PARSER);
    ledger.record(alias.clone()).unwrap();
    ledger
        .record(observed(&source, "other", b"C", 25, 26, PARSER))
        .unwrap();
    for conflicting in [
        observed(&source, "alias", b"B", 30, 31, PARSER),
        observed(&source, "alias", b"A", 30, 31, NEXT_PARSER),
        IngestVintage::reconstructed_latest(
            id("alias"),
            &receipt(&source, b"A", 31),
            "alias",
            AvailabilityInterval::at(UtcInstant(5), AvailabilityBasis::ReleaseCalendar),
            PARSER,
        ),
        observed(&source, "alias", b"A", 30, 31, PARSER).superseding(id("other")),
    ] {
        refuses_without_mutation(&mut ledger, conflicting);
    }
    let before = ledger.clone();
    assert_eq!(
        ledger.record(alias).unwrap(),
        Recorded::Republication {
            kept: id("original")
        }
    );
    assert_eq!(ledger, before);
}

#[test]
fn replaying_an_alias_does_not_duplicate_receipts_or_discard_release_evidence() {
    let source = source();
    let mut ledger = VintageLedger::new();
    let original = IngestVintage::first_fetch(
        id("first-fetch"),
        &receipt(&source, b"A", 30),
        "unattributed",
        PARSER,
    );
    let archive = observed(&source, "archived-release", b"A", 10, 40, PARSER);
    ledger.record(original.clone()).unwrap();
    ledger.record(archive.clone()).unwrap();
    let before = ledger.clone();
    for capture in [original, archive] {
        assert_eq!(
            ledger.record(capture).unwrap(),
            Recorded::Republication {
                kept: id("first-fetch")
            }
        );
        assert_eq!(ledger, before);
    }
    let kept = &ledger.vintages(&source)[0];
    assert_eq!(kept.receipts().len(), 2);
    assert_eq!(kept.availability().latest(), UtcInstant(10));
    assert_eq!(
        kept.availability().basis(),
        AvailabilityBasis::PublisherTimestamp
    );
    assert_eq!(
        read_id(&ledger, &source, 10, SelectionMode::PubliclyAvailableAtTime),
        id("first-fetch")
    );
    assert!(
        ledger
            .as_known_at(&source, UtcInstant(29), SelectionMode::RecordedBySystem)
            .is_err()
    );
    assert_eq!(
        read_id(&ledger, &source, 30, SelectionMode::RecordedBySystem),
        id("first-fetch")
    );
}

#[test]
fn identical_bytes_under_another_parser_keep_their_own_provenance() {
    let source = source();
    let mut ledger = VintageLedger::new();
    ledger
        .record(observed(&source, "parser-one", b"A", 10, 11, PARSER))
        .unwrap();
    assert_eq!(
        ledger
            .record(observed(&source, "parser-two", b"A", 20, 21, NEXT_PARSER))
            .unwrap(),
        Recorded::New,
    );
    assert_eq!(
        ledger
            .record(observed(
                &source,
                "parser-two-copy",
                b"A",
                30,
                31,
                NEXT_PARSER
            ))
            .unwrap(),
        Recorded::Republication {
            kept: id("parser-two")
        },
    );
    assert_eq!(ledger.vintages(&source).len(), 2);
    assert_eq!(ledger.vintages(&source)[0].parser(), PARSER);
    assert_eq!(ledger.vintages(&source)[0].receipts().len(), 1);
    assert_eq!(ledger.vintages(&source)[1].parser(), NEXT_PARSER);
    assert_eq!(ledger.vintages(&source)[1].receipts().len(), 2);
    refuses_without_mutation(
        &mut ledger,
        observed(&source, "parser-one", b"A", 40, 41, NEXT_PARSER),
    );
    assert_eq!(
        ledger
            .record(
                observed(&source, "parser-two-fix", b"B", 50, 51, NEXT_PARSER)
                    .superseding(id("parser-two-copy"))
            )
            .unwrap(),
        Recorded::Correction {
            supersedes: id("parser-two")
        },
    );
}

#[test]
fn republications_of_corrections_preserve_canonical_ancestry_and_declared_identity() {
    let source = source();
    let mut ledger = VintageLedger::new();
    ledger
        .record(observed(&source, "original", b"A", 10, 11, PARSER))
        .unwrap();
    ledger
        .record(observed(&source, "original-copy", b"A", 20, 21, PARSER))
        .unwrap();
    ledger
        .record(observed(&source, "fixed", b"B", 30, 31, PARSER).superseding(id("original-copy")))
        .unwrap();
    let explicit =
        observed(&source, "fixed-copy", b"B", 40, 41, PARSER).superseding(id("original"));
    let implicit = observed(&source, "fixed-latest", b"B", 50, 51, PARSER);
    for capture in [explicit.clone(), implicit.clone()] {
        assert_eq!(
            ledger.record(capture).unwrap(),
            Recorded::Republication { kept: id("fixed") }
        );
    }
    let before = ledger.clone();
    for capture in [explicit.superseding(id("original-copy")), implicit.clone()] {
        assert_eq!(
            ledger.record(capture).unwrap(),
            Recorded::Republication { kept: id("fixed") }
        );
        assert_eq!(ledger, before);
    }
    refuses_without_mutation(&mut ledger, implicit.superseding(id("original")));
    assert_eq!(
        ledger
            .record(
                observed(&source, "fixed-again", b"C", 60, 61, PARSER)
                    .superseding(id("fixed-latest"))
            )
            .unwrap(),
        Recorded::Correction {
            supersedes: id("fixed")
        },
    );
    assert_eq!(ledger.vintages(&source).len(), 3);
    let fixed = &ledger.vintages(&source)[1];
    assert_eq!(fixed.supersedes(), Some(&id("original")));
    assert_eq!(fixed.receipts().len(), 3);
    assert_eq!(
        read_id(&ledger, &source, 35, SelectionMode::PubliclyAvailableAtTime),
        id("fixed")
    );
    assert_eq!(
        read_id(&ledger, &source, 60, SelectionMode::PubliclyAvailableAtTime),
        id("fixed-again")
    );
}

#[test]
fn reverting_to_older_bytes_creates_a_new_correction_lineage_without_a_cycle() {
    let source = source();
    let mut ledger = VintageLedger::new();
    ledger
        .record(observed(&source, "original", b"A", 10, 11, PARSER))
        .unwrap();
    let original_copy = observed(&source, "original-copy", b"A", 12, 13, PARSER);
    ledger.record(original_copy.clone()).unwrap();
    ledger
        .record(observed(&source, "fixed", b"B", 20, 21, PARSER).superseding(id("original")))
        .unwrap();
    assert_eq!(
        ledger
            .record(observed(&source, "restored", b"A", 30, 31, PARSER).superseding(id("fixed")))
            .unwrap(),
        Recorded::Correction {
            supersedes: id("fixed")
        },
    );
    assert_eq!(ledger.vintages(&source).len(), 3);
    refuses_without_mutation(
        &mut ledger,
        observed(&source, "ambiguous-copy", b"A", 40, 41, PARSER),
    );
    let before = ledger.clone();
    assert_eq!(
        ledger.record(original_copy.clone()).unwrap(),
        Recorded::Republication {
            kept: id("original")
        }
    );
    assert_eq!(ledger, before);
    refuses_without_mutation(&mut ledger, original_copy.superseding(id("fixed")));
    assert_eq!(
        ledger
            .record(
                observed(&source, "restored-copy", b"A", 40, 41, PARSER).superseding(id("fixed"))
            )
            .unwrap(),
        Recorded::Republication {
            kept: id("restored")
        },
    );
    assert_eq!(
        ledger
            .record(
                observed(&source, "latest", b"B", 50, 51, PARSER).superseding(id("restored-copy"))
            )
            .unwrap(),
        Recorded::Correction {
            supersedes: id("restored")
        },
    );
    for (at, name) in [
        (15, "original"),
        (25, "fixed"),
        (35, "restored"),
        (55, "latest"),
    ] {
        assert_eq!(
            read_id(&ledger, &source, at, SelectionMode::PubliclyAvailableAtTime),
            id(name)
        );
    }
}

#[test]
fn matching_observed_bytes_never_promote_a_reconstructed_identity() {
    let source = source();
    let mut ledger = VintageLedger::new();
    let stand_in = IngestVintage::reconstructed_latest(
        id("missing-release"),
        &receipt(&source, b"A", 100),
        "missing release",
        AvailabilityInterval::at(UtcInstant(10), AvailabilityBasis::ReleaseCalendar),
        PARSER,
    );
    ledger.record(stand_in.clone()).unwrap();
    assert_eq!(
        ledger
            .record(observed(&source, "actually-seen", b"A", 90, 100, PARSER))
            .unwrap(),
        Recorded::New,
    );
    refuses_without_mutation(
        &mut ledger,
        observed(&source, "missing-release", b"A", 10, 100, PARSER),
    );
    assert_eq!(ledger.vintages(&source).len(), 2);
    assert!(!ledger.vintages(&source)[0].is_observed());
    assert!(matches!(
        ledger.as_known_at(
            &source,
            UtcInstant(20),
            SelectionMode::PubliclyAvailableAtTime
        ),
        Err(IngestError::VintageNotObserved { .. }),
    ));
    let exploratory = ledger
        .as_known_at_exploratory(&source, UtcInstant(20))
        .unwrap();
    assert_eq!(exploratory.vintage.vintage(), stand_in.vintage());
    assert!(!exploratory.gate_eligible);
    assert_eq!(
        read_id(&ledger, &source, 90, SelectionMode::PubliclyAvailableAtTime),
        id("actually-seen")
    );
}

#[test]
fn alias_identity_is_source_scoped_and_unknown_parents_leave_no_partial_source() {
    let source = source();
    let other = SourceId::parse("SRC:EIA-02").unwrap();
    let mut ledger = VintageLedger::new();
    ledger
        .record(observed(&source, "original", b"A", 10, 11, PARSER))
        .unwrap();
    ledger
        .record(observed(&source, "alias", b"A", 20, 21, PARSER))
        .unwrap();
    refuses_without_mutation(
        &mut ledger,
        observed(&other, "correction", b"B", 30, 31, PARSER).superseding(id("alias")),
    );
    assert!(ledger.vintages(&other).is_empty());
    assert_eq!(
        ledger
            .record(observed(&other, "alias", b"B", 30, 31, PARSER))
            .unwrap(),
        Recorded::New
    );
    assert_eq!(
        ledger
            .record(observed(&other, "correction", b"C", 40, 41, PARSER).superseding(id("alias")))
            .unwrap(),
        Recorded::Correction {
            supersedes: id("alias")
        },
    );
    refuses_without_mutation(
        &mut ledger,
        observed(&other, "self-reference", b"D", 50, 51, PARSER).superseding(id("self-reference")),
    );
    assert_eq!(
        read_id(&ledger, &source, 60, SelectionMode::PubliclyAvailableAtTime),
        id("original")
    );
    assert_eq!(
        read_id(&ledger, &other, 60, SelectionMode::PubliclyAvailableAtTime),
        id("correction")
    );
}
