//! What a read says does not depend on how its file was ordered, and when a release is late.

use super::*;
use forl_ingest::{IngestSchedule, PublicObservation, canonical_digest};
use forl_src::{
    Cadence, CadenceKind, CalendarId, QuadTemporalStamp, RightsLabel, SimDurationNs, SourceHealth,
    TimeAxis,
};

const HEAD: &str = "REGISTRY_ID,NAME,CAPACITY_BPD,STATE\n";
const ROWS: [&str; 4] = [
    "110041234567,North,250000,TX\n",
    "110000307695,South,,LA\n",
    // One refinery in two rows, and one row twice.
    "110041234567,North annex,1000,TX\n",
    "110000307695,South,,LA\n",
];

/// Each order is a file of its own. Its vintage gets the same name here, because only the rows are compared.
fn read(order: [usize; 4]) -> Vec<PublicObservation> {
    let text = format!("{HEAD}{}", order.map(|one| ROWS[one]).concat());
    let (rights, source) = (eia_label(), eia());
    let receipt = receipt(&source, "2025-04-30T15:00:00Z", text.as_bytes(), terms());
    let vintage = IngestVintage::first_fetch(vid("2025-01"), &receipt, "January", PARSER);
    let table = schema().parse_csv(text.as_bytes()).unwrap();
    observe(&table, &vintage, &spec(&rights), |_| {
        Ok((utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")))
    })
    .unwrap()
}

#[test]
fn the_digest_of_a_read_does_not_depend_on_the_order_of_its_rows() {
    let first = read([0, 1, 2, 3]);
    let digest = canonical_digest(&first);
    for order in [[3, 2, 1, 0], [2, 0, 3, 1], [1, 3, 0, 2]] {
        let other = read(order);
        assert_ne!(other, first, "{order:?}: the record numbers differ");
        assert_eq!(canonical_digest(&other), digest, "{order:?}");
    }
    // The form of this digest is fixed: it stands in evidence. This one was also worked out without the crate.
    assert_eq!(
        digest.to_string(),
        "5e8f0fa64943982343e9812cd556ae3a54cb213934ef545793f8d562251b4680"
    );
    assert_ne!(
        canonical_digest(&first[1..]),
        digest,
        "a row less is another read"
    );
}

type Change<'a> = &'a dyn Fn(&mut PublicObservation);

#[test]
fn the_digest_of_a_read_has_every_field_but_the_record_number() {
    let first = read([0, 1, 2, 3]);
    let digest = canonical_digest(&first);
    let changed = |change: Change<'_>| {
        let mut other = first.clone();
        change(&mut other[3]);
        canonical_digest(&other)
    };
    let changes: [(&str, Change<'_>); 11] = [
        ("source", &|one| one.source = src("SRC:EIA-02")),
        ("vintage", &|one| one.vintage = vid("2025-02")),
        ("stamp", &|one| {
            one.stamp = QuadTemporalStamp::new(
                TimeAxis::Utc,
                one.stamp.valid(),
                None,
                one.stamp.available(),
                UtcInstant(one.stamp.recorded().0 + 1),
                one.stamp.vintage().cloned(),
            )
            .unwrap();
        }),
        ("subject", &|one| {
            one.subject = FRS.parse(Cell::Text("110000000001")).unwrap()
        }),
        ("key", &|one| one.key = "STATE_"),
        ("value", &|one| one.value = KnowledgeState::Unknown),
        ("estimated", &|one| {
            one.value = KnowledgeState::Known {
                value: "South".into(),
                estimated: true,
            };
        }),
        ("lane", &|one| one.lane = EvidenceLane::PilotObserved),
        ("event", &|one| {
            one.event_class = Some(forl_claim::EventObservationClass::ReportedDisclosure);
        }),
        ("evidence", &|one| one.evidence = EvidenceClass::Derived),
        ("rights", &|one| one.rights = RightsLabel::default()),
    ];
    for (name, change) in changes {
        assert_ne!(changed(change), digest, "{name}");
    }
    assert_ne!(changed(&|one| one.gate_eligible = false), digest);
    assert_eq!(changed(&|one| one.record = 99), digest);
}

#[test]
fn a_release_is_late_only_after_its_grace() {
    let expected_next = utc("2026-12-30T15:30:00Z");
    let hour = 3_600_000_000_000;
    let schedule = IngestSchedule {
        source: eia(),
        cadence: Cadence {
            primary: CadenceKind::Weekly,
            raw: "weekly".into(),
        },
        calendar: CalendarId::parse("utc").unwrap(),
        expected_next,
        grace: SimDurationNs(hour),
        health: SourceHealth::Active,
    };
    assert_eq!(schedule.due(), utc("2026-12-30T16:30:00Z"));
    for (at, late) in [(0, false), (hour, false), (hour + 1, true)] {
        assert_eq!(
            schedule.is_late(UtcInstant(expected_next.0 + at)),
            late,
            "{at}"
        );
    }
    let endless = IngestSchedule {
        grace: SimDurationNs(i64::MAX),
        ..schedule
    };
    assert!(!endless.is_late(UtcInstant(i64::MAX)));
}
