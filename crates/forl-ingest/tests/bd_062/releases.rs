//! Which release a read finds when files came late, came back, or came from somebody else. Every case here was read wrongly
//! once.

use super::*;

const MAY: &[u8] = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,240000\n";

/// The file `bytes` of the release `label`, published at `out` and fetched at `fetched`.
fn release(id: &str, label: &str, bytes: &[u8], out: &str, fetched: &str) -> IngestVintage {
    let receipt = receipt(&eia(), fetched, bytes, terms());
    let evidence = released(label, bytes, out, ReleaseBasis::PublisherTimestamp);
    IngestVintage::observed(vid(id), &receipt, &evidence, PARSER).unwrap()
}

/// The same from a mirror, or from the publisher without a word of when it came out.
fn fetched(id: &str, label: &str, bytes: &[u8], at: &str, mirror: Option<&str>) -> IngestVintage {
    let spec = FetchSpec {
        source: eia(),
        route: "https://example.invalid/fixture.csv".into(),
        fetched_utc: utc(at),
        http_status: 200,
        mirror: mirror.map(str::to_owned),
        key_ref: None,
        terms_snapshot: terms(),
    };
    IngestVintage::first_fetch(vid(id), &FetchReceipt::new(spec, bytes), label, PARSER)
}

/// What a read at `at` finds, whatever order the files were written down in.
#[track_caller]
fn finds(files: &[IngestVintage], mode: SelectionMode, at: &str, wanted: &str) {
    for turn in 0..files.len() {
        let mut ledger = VintageLedger::new();
        for file in files[turn..].iter().chain(&files[..turn]) {
            ledger.record(file.clone()).unwrap();
        }
        let read = ledger.as_known_at(&eia(), utc(at), mode);
        let read = read.unwrap_or_else(|error| panic!("{mode:?} {at}: {error}"));
        assert_eq!(
            read.vintage(),
            &vid(wanted),
            "{mode:?} {at}, turned by {turn}"
        );
    }
}

#[test]
fn an_old_file_that_is_fetched_late_stays_old() {
    let files = [
        release("april", "April", APRIL, APRIL_AT, "2026-01-01T00:00:00Z"),
        release(
            "march",
            "March",
            MAY,
            "2025-03-31T14:30:00Z",
            "2026-02-01T00:00:00Z",
        ),
    ];
    for mode in MODES {
        finds(&files, mode, "2026-03-01T00:00:00Z", "april");
    }
    // A June that nobody captured is later than April, even if April was fetched after it.
    let mut ledger = VintageLedger::new();
    for file in files {
        ledger.record(file).unwrap();
    }
    let nominal = AvailabilityInterval::at(utc(JUNE_AT), AvailabilityBasis::ReleaseCalendar);
    let latest = receipt(&eia(), "2026-02-02T00:00:00Z", JUNE, terms());
    let stand_in =
        IngestVintage::reconstructed_latest(vid("june"), &latest, "June", nominal, PARSER);
    ledger.record(stand_in).unwrap();
    for mode in MODES {
        let error = ledger.as_known_at(&eia(), utc("2026-03-01T00:00:00Z"), mode);
        let error = error.unwrap_err();
        assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
    }
}

#[test]
fn a_file_under_embargo_is_not_read_before_its_lift_by_anybody() {
    let (early, lift) = ("2025-04-30T14:00:00Z", "2025-04-30T14:30:00Z");
    let evidence = ReleaseEvidence::new(
        "April",
        b3(APRIL),
        b3(b"the embargoed page"),
        (utc(early), utc(early)),
        ReleaseBasis::PublisherTimestamp,
        Some(utc(lift)),
    );
    let receipt = receipt(&eia(), early, APRIL, terms());
    let file = IngestVintage::observed(vid("april"), &receipt, &evidence.unwrap(), PARSER);
    let mut ledger = VintageLedger::new();
    ledger.record(file.unwrap()).unwrap();
    for mode in MODES {
        let error = ledger.as_known_at(&eia(), utc("2025-04-30T14:15:00Z"), mode);
        assert_refusal(
            &error.unwrap_err(),
            510,
            3,
            Some("observation"),
            "forl-ingest",
        );
        let read = ledger.as_known_at(&eia(), utc(lift), mode).unwrap();
        assert!(read.availability().latest() <= utc(lift));
    }
}

#[test]
fn a_publisher_that_goes_back_to_an_earlier_file_is_believed() {
    let back = [
        release("april", "April", APRIL, APRIL_AT, "2025-04-30T15:00:00Z"),
        release(
            "may",
            "May",
            MAY,
            "2025-05-31T14:30:00Z",
            "2025-05-31T15:00:00Z",
        ),
        release("june", "June", APRIL, JUNE_AT, "2025-06-30T15:00:00Z"),
    ];
    let mut ledger = VintageLedger::new();
    for file in &back {
        ledger.record(file.clone()).unwrap();
    }
    for mode in MODES {
        for (at, bytes) in [
            ("2025-05-15T00:00:00Z", APRIL),
            ("2025-06-15T00:00:00Z", MAY),
            ("2025-07-15T00:00:00Z", APRIL),
        ] {
            let read = ledger.as_known_at(&eia(), utc(at), mode).unwrap();
            assert_eq!(read.bytes(), b3(bytes), "{mode:?} {at}");
        }
        // Written down in any order, the answer is the same but for the name of the folded file.
        finds(&back[1..], mode, "2025-07-15T00:00:00Z", "june");
    }
    // The same where only the fetches have dates.
    let polled = [
        fetched("first", "January", APRIL, "2025-01-01T00:00:00Z", None),
        fetched("second", "January", MAY, "2025-01-05T00:00:00Z", None),
        fetched("third", "January", APRIL, "2025-01-08T00:00:00Z", None),
    ];
    let mut ledger = VintageLedger::new();
    for file in polled {
        ledger.record(file).unwrap();
    }
    for (at, bytes) in [
        ("2025-01-06T00:00:00Z", MAY),
        ("2025-01-09T00:00:00Z", APRIL),
    ] {
        let read = ledger.as_known_at(&eia(), utc(at), SelectionMode::RecordedBySystem);
        assert_eq!(read.unwrap().bytes(), b3(bytes), "{at}");
        let read = ledger.as_known_at_exploratory(&eia(), utc(at)).unwrap();
        assert_eq!(read.vintage.bytes(), b3(bytes), "{at}");
    }
}

#[test]
fn an_archived_file_that_is_fetched_again_is_no_new_release() {
    let files = [
        release("april", "April", APRIL, APRIL_AT, "2025-04-30T15:00:00Z"),
        release("june", "June", JUNE, JUNE_AT, "2025-06-30T15:00:00Z"),
        fetched("again", "April", APRIL, "2025-08-01T00:00:00Z", None),
    ];
    for mode in MODES {
        finds(&files[..2], mode, "2025-09-01T00:00:00Z", "june");
    }
    finds(
        &files,
        SelectionMode::RecordedBySystem,
        "2025-09-01T00:00:00Z",
        "june",
    );
}

#[test]
fn the_publishers_file_stands_before_a_mirrors_of_the_same_release() {
    let recorded = SelectionMode::RecordedBySystem;
    let own = fetched("own", "January", APRIL, "2025-03-01T00:00:00Z", None);
    let copy = |label, at| fetched("copy", label, MAY, at, Some("zenodo"));
    let later = "2025-04-01T00:00:00Z";
    for at in ["2025-02-20T00:00:00Z", "2025-03-10T00:00:00Z"] {
        finds(&[own.clone(), copy("January", at)], recorded, later, "own");
    }
    // Before the publisher's file was there, the mirror's was all there was.
    let early = [own.clone(), copy("January", "2025-02-20T00:00:00Z")];
    finds(&early, recorded, "2025-02-25T00:00:00Z", "copy");
    // A mirror that has a later release is read.
    let next = [own, copy("February", "2025-03-10T00:00:00Z")];
    finds(&next, recorded, later, "copy");
}

/// Where a mirror brought a release, nothing else has to stand for it, also if it had the file before the calendar's day.
#[test]
fn a_mirrors_file_of_a_release_is_that_release() {
    let nominal = AvailabilityInterval::at(utc(JUNE_AT), AvailabilityBasis::ReleaseCalendar);
    let latest = receipt(&eia(), "2026-02-02T00:00:00Z", JUNE, terms());
    let stand_in =
        IngestVintage::reconstructed_latest(vid("june"), &latest, "June", nominal, PARSER);
    let files = |label| {
        let copy = fetched("copy", label, MAY, "2025-06-01T00:00:00Z", Some("zenodo"));
        [copy, stand_in.clone()]
    };
    let (recorded, later) = (SelectionMode::RecordedBySystem, "2026-03-01T00:00:00Z");
    finds(&files("June"), recorded, later, "copy");
    // The mirror's May does not stand for June.
    let mut ledger = VintageLedger::new();
    for file in files("May") {
        ledger.record(file).unwrap();
    }
    let error = ledger.as_known_at(&eia(), utc(later), recorded);
    let error = error.unwrap_err();
    assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
}

/// Exploring, one sees a file from the first time that it was out, and the file itself before what stands for it.
#[test]
fn an_exploratory_read_takes_the_file_and_not_its_stand_in() {
    let mut ledger = VintageLedger::new();
    for (id, label, out) in [("april", "April", APRIL_AT), ("again", "June", JUNE_AT)] {
        ledger
            .record(release(id, label, APRIL, out, "2026-01-01T00:00:00Z"))
            .unwrap();
    }
    let early = ledger.as_known_at_exploratory(&eia(), utc("2025-04-01T00:00:00Z"));
    match early.unwrap_err() {
        IngestError::Lookahead { next_available, .. } => assert_eq!(next_available, utc(APRIL_AT)),
        other => panic!("{other}"),
    }

    let nominal = AvailabilityInterval::at(utc(JUNE_AT), AvailabilityBasis::ReleaseCalendar);
    let latest = receipt(&eia(), "2026-02-02T00:00:00Z", MAY, terms());
    let mut ledger = VintageLedger::new();
    for file in [
        release("a-file", "June", JUNE, JUNE_AT, "2026-01-01T00:00:00Z"),
        IngestVintage::reconstructed_latest(vid("b-latest"), &latest, "June", nominal, PARSER),
    ] {
        ledger.record(file).unwrap();
    }
    let read = ledger.as_known_at_exploratory(&eia(), utc("2026-03-01T00:00:00Z"));
    assert_eq!(read.unwrap().vintage.vintage(), &vid("a-file"));
}

#[test]
fn release_evidence_whose_end_is_before_its_beginning_is_none() {
    let (before, after) = (utc(APRIL_AT), utc(JUNE_AT));
    for lift in [None, Some(after), Some(before)] {
        let made = |times| {
            let (bytes, basis) = (b3(APRIL), ReleaseBasis::ReleaseCalendar);
            ReleaseEvidence::new("April", bytes, b3(b"page"), times, basis, lift)
        };
        assert!(made((after, before)).is_none(), "{lift:?}");
        assert!(made((before, after)).is_some(), "{lift:?}");
    }
}
