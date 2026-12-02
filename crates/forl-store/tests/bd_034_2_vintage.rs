//! BD-034.2's source vintages: append-only vintage records in the journal, read back as-of by replay (§49.6, §49.9,
//! §62.3). Each test works in its own scratch journal.

use forl_store::{Anchor, Journal, Metadata, VINTAGE_SCHEMA, Vintage, VintageIndex};
use forl_types::{
    AsOf, AxisAsOf, AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, SchemaId, SourceId,
    TimeAxis, UtcInstant, VintageId,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let p = std::env::temp_dir().join(format!(
                "forl-store-vintage-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// A stamp made available at `available` and recorded at `recorded` (ns since the epoch).
fn stamp(available: i64, recorded: i64) -> AxisStamp {
    AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(1)),
            None,
            UtcInstant(available),
            UtcInstant(recorded),
            None,
        )
        .unwrap(),
    )
}

fn query(available: i64, recorded: i64) -> AxisAsOf {
    AxisAsOf::Utc(AsOf::new(TimeAxis::Utc, UtcInstant(available), UtcInstant(recorded)).unwrap())
}

fn eia01() -> SourceId {
    SourceId::parse("SRC:EIA-01").unwrap()
}

fn vid(v: &str) -> VintageId {
    VintageId::parse(v).unwrap()
}

/// Put `bytes` in the journal's CAS and name them as a vintage of SRC:EIA-01.
fn vintage(j: &Journal, v: &str, bytes: &[u8]) -> Vintage {
    Vintage {
        source: eia01(),
        vintage: vid(v),
        payload: j.blobs().put(bytes).unwrap(),
    }
}

fn everything(j: &mut Journal) -> VintageIndex {
    let head = j.head();
    j.vintages_as_of(head, &query(i64::MAX, i64::MAX)).unwrap()
}

#[test]
fn vintage_append_only() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    // Two vintages of one period: the March release of 2024's annual table, then its June revision.
    let march = vintage(&j, "2024-annual.r2025-03", b"crude runs 16.2");
    let june = vintage(&j, "2024-annual.r2025-06", &vec![b'7'; 5000]);
    let first = j
        .append_vintage(j.head(), &march, stamp(10, 10), RightsLabel::default())
        .unwrap();
    // A record of another schema between them is not a vintage.
    let other = j
        .append(
            first,
            Metadata {
                schema: SchemaId::parse("ledger.test").unwrap(),
                stamp: stamp(15, 15),
                rights: RightsLabel::default(),
                corrects: None,
            },
            b"not a vintage",
        )
        .unwrap();
    let second = j
        .append_vintage(other, &june, stamp(20, 20), RightsLabel::default())
        .unwrap();
    assert_eq!((first.seq, second.seq), (1, 3));

    // At the head both are present, and the first is unchanged.
    let now = everything(&mut j);
    assert_eq!(now.len(), 2);
    let versions: Vec<(&VintageId, usize)> = now
        .of_source(&eia01())
        .map(|(v, records)| (v, records.len()))
        .collect();
    assert_eq!(
        versions,
        [
            (&vid("2024-annual.r2025-03"), 1),
            (&vid("2024-annual.r2025-06"), 1)
        ]
    );
    let kept = &now.records(&eia01(), &vid("2024-annual.r2025-03"))[0];
    assert_eq!(
        (kept.anchor, &kept.vintage, kept.corrects),
        (first, &march, None)
    );
    assert_eq!(kept.stamp, stamp(10, 10));
    assert_eq!(
        j.blobs().read(kept.vintage.payload).unwrap(),
        b"crude runs 16.2"
    );
    let revised = &now.records(&eia01(), &vid("2024-annual.r2025-06"))[0];
    assert_eq!((revised.anchor, &revised.vintage), (second, &june));
    assert_eq!(
        j.blobs().read(revised.vintage.payload).unwrap(),
        vec![b'7'; 5000]
    );

    // As-of at the earlier seq, and as-of a recorded time before the revision, return only the first.
    for index in [
        j.vintages_as_of(first, &query(i64::MAX, i64::MAX)).unwrap(),
        j.vintages_as_of(second, &query(30, 19)).unwrap(),
    ] {
        assert_eq!(index.len(), 1);
        assert_eq!(index.iter().next().unwrap().vintage, march);
        assert!(
            index
                .records(&eia01(), &vid("2024-annual.r2025-06"))
                .is_empty()
        );
    }
}

#[test]
fn identical_bytes_remain_two_records() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let v = vintage(&j, "2024-annual.r2025-03", b"same bytes");
    let a = j
        .append_vintage(j.head(), &v, stamp(1, 1), RightsLabel::default())
        .unwrap();
    let b = j
        .append_vintage(a, &v, stamp(2, 2), RightsLabel::default())
        .unwrap();
    let index = everything(&mut j);
    let records = index.records(&eia01(), &vid("2024-annual.r2025-03"));
    assert_eq!(records.len(), 2);
    assert_eq!((records[0].anchor, records[1].anchor), (a, b));
    assert_eq!(records[0].vintage, records[1].vintage);
}

#[test]
fn vintages_replay_after_reopen() {
    let s = Scratch::new();
    let before = {
        let mut j = Journal::create(&s.0).unwrap();
        let v1 = vintage(&j, "r1", b"one");
        let v2 = vintage(&j, "r2", &vec![2; 4097]);
        let a = j
            .append_vintage(j.head(), &v1, stamp(1, 1), RightsLabel::default())
            .unwrap();
        j.append_vintage(a, &v2, stamp(2, 2), RightsLabel::default())
            .unwrap();
        everything(&mut j)
    };
    let mut reopened = Journal::open(&s.0).unwrap();
    assert_eq!(everything(&mut reopened), before);
    assert_eq!(before.len(), 2);
}

#[test]
fn a_vintage_needs_its_payload_in_cas() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    // A payload that was never put: 506, and nothing is appended.
    let absent = Vintage {
        source: eia01(),
        vintage: vid("r1"),
        payload: forl_store::CasRef {
            digest: Digest32::from_bytes([9; 32]),
            len: 10,
        },
    };
    let error = j
        .append_vintage(genesis, &absent, stamp(1, 1), RightsLabel::default())
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(506), "{error}");
    assert_eq!(j.head(), genesis);
    // A payload whose bytes changed under it: 505, and nothing is appended.
    let damaged = vintage(&j, "r2", b"original payload");
    let blob = s.0.join("cas").join(damaged.payload.digest.to_string());
    fs::write(&blob, b"tampered payload").unwrap();
    let error = j
        .append_vintage(genesis, &damaged, stamp(1, 1), RightsLabel::default())
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(505), "{error}");
    assert_eq!(j.head(), genesis);
    // A stale anchor: 502.
    let fine = vintage(&j, "r3", b"fine");
    let a = j
        .append_vintage(genesis, &fine, stamp(1, 1), RightsLabel::default())
        .unwrap();
    let error = j
        .append_vintage(genesis, &fine, stamp(1, 1), RightsLabel::default())
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(502), "{error}");
    assert_eq!(j.head(), a);
}

#[test]
fn a_malformed_vintage_record_refuses_902() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let head = j
        .append(
            j.head(),
            Metadata {
                schema: SchemaId::parse(VINTAGE_SCHEMA).unwrap(),
                stamp: stamp(1, 1),
                rights: RightsLabel::default(),
                corrects: None,
            },
            b"not a vintage body",
        )
        .unwrap();
    let error = j.vintages_as_of(head, &query(5, 5)).unwrap_err();
    assert_eq!(error.refusal_code(), Some(902), "{error}");
    // Before that record, the cut is simply empty.
    let genesis = Anchor {
        seq: 0,
        head: Digest32::from_bytes([0; 32]),
    };
    assert!(j.vintages_as_of(genesis, &query(5, 5)).unwrap().is_empty());
}
