//! BD-034.2's projection layer: the in-memory index rebuilt from the log, the rebuild-parity check, as-of by replay
//! and the read-after-commit watermark (§62.3 step 6, §62.5, INV-STORE-02; X2 #37). Each test works in its own
//! scratch journal. The fsqlite backend's half is in `bd_034_2_projection/sql.rs`, in a build with the feature `fsqlite`.

use forl_store::{
    Anchor, Body, INLINE_LIMIT, Journal, MemIndex, Metadata, Projection, ProjectionMismatch,
    StoreError,
};
use forl_types::{
    AsOf, AxisAsOf, AxisStamp, QuadTemporalStamp, RightsLabel, SchemaId, Stop, TimeAxis,
    UtcInstant, WorkMeter, WorkUnits,
};
use std::borrow::Cow;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(feature = "fsqlite")]
#[path = "bd_034_2_projection/sql.rs"]
mod sql;

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let p = std::env::temp_dir().join(format!(
                "forl-store-projection-{}-{}",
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

const SCHEMAS: [&str; 3] = ["ledger.alpha", "ledger.beta", "ledger.gamma"];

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

fn meta(schema: &str, available: i64, recorded: i64, corrects: Option<u64>) -> Metadata {
    Metadata {
        schema: SchemaId::parse(schema).unwrap(),
        stamp: stamp(available, recorded),
        rights: RightsLabel::default(),
        corrects,
    }
}

/// The mixed record `i` (from 1): its schema cycles through three, every 17th corrects record `i / 2`, and every
/// 250th carries a body too large to inline, so it goes to CAS.
fn mixed(i: u64) -> (Metadata, Vec<u8>) {
    let schema = SCHEMAS[(i % 3) as usize];
    let corrects = i.is_multiple_of(17).then_some(i / 2);
    let body = if i.is_multiple_of(250) {
        (0..INLINE_LIMIT + 1 + i as usize)
            .map(|n| (n as u64 ^ i) as u8)
            .collect()
    } else {
        format!("record {i}").into_bytes()
    };
    (meta(schema, i as i64, i as i64, corrects), body)
}

fn append(j: &mut Journal, m: Metadata, bytes: &[u8]) -> Anchor {
    let head = j.head();
    j.append(head, m, bytes).unwrap()
}

fn seqs<'a>(records: impl Iterator<Item = &'a forl_store::IndexedRecord>) -> Vec<u64> {
    records.map(|r| r.anchor.seq).collect()
}

#[test]
fn rebuild_parity_memindex() {
    const N: u64 = 10_000;
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    // The live projection is published after every acknowledged append; a second one only every 1,000 records.
    let mut live = MemIndex::default();
    let mut batched = MemIndex::default();
    for i in 1..=N {
        let (m, bytes) = mixed(i);
        let acked = append(&mut j, m, &bytes);
        assert_eq!(j.publish(&mut live).unwrap(), acked);
        if i.is_multiple_of(1000) {
            j.publish(&mut batched).unwrap();
        }
    }
    let head = j.head();
    assert_eq!(head.seq, N);
    assert_eq!(live.watermark(), head);
    assert_eq!(batched.watermark(), head);

    let rebuilt: MemIndex = j.rebuild(head).unwrap();
    assert_eq!(rebuilt.digest(), live.digest());
    assert_eq!(batched.digest(), live.digest());
    assert_eq!(rebuilt, live);
    assert_eq!(j.check_projection(&live).unwrap(), None);
    assert_eq!(live.len(), N as usize);

    // The query fixture set, answered by the rebuilt index and checked against the generator.
    for (k, schema) in SCHEMAS.iter().enumerate() {
        let id = SchemaId::parse(schema).unwrap();
        let expected: Vec<u64> = (1..=N).filter(|i| (i % 3) as usize == k).collect();
        assert_eq!(seqs(rebuilt.of_schema(&id)), expected, "{schema}");
        assert_eq!(seqs(live.of_schema(&id)), expected, "{schema}");
    }
    assert_eq!(rebuilt.schemas().count(), 3);
    // Records 17, 34 and 8,500 correct 8, 17 and 4,250; nothing corrects 4,999.
    for target in [8, 17, 4250, 4999] {
        let expected: Vec<u64> = (1..=N)
            .filter(|i| i.is_multiple_of(17) && i / 2 == target)
            .collect();
        assert_eq!(seqs(rebuilt.corrections_of(target)), expected, "{target}");
    }
    for i in [1, 249, 250, 251, 9_999, 10_000] {
        let (m, bytes) = mixed(i);
        let record = rebuilt.get(i).unwrap();
        assert_eq!(record.schema, m.schema);
        assert_eq!(record.stamp, m.stamp);
        assert_eq!(record.corrects, m.corrects);
        assert_eq!(matches!(record.body, Body::Cas(_)), i.is_multiple_of(250));
        assert_eq!(
            rebuilt.payload(i, j.blobs()).unwrap().as_deref(),
            Some(&bytes[..])
        );
    }
    assert_eq!(rebuilt.get(N + 1), None);
    assert_eq!(rebuilt.recovered_tails().count(), 0);

    // Reopening changes nothing a rebuild sees.
    drop(j);
    let mut j = Journal::open(&s.0).unwrap();
    let reopened: MemIndex = j.rebuild(j.head()).unwrap();
    assert_eq!(reopened.digest(), live.digest());
}

#[test]
fn parity_check_names_the_table_and_key() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=6 {
        // Record 4 is recorded only at 400, after every other.
        let recorded = if i == 4 { 400 } else { i * 10 };
        append(&mut j, meta(SCHEMAS[0], i * 10, recorded, None), b"x");
    }
    let head = j.head();
    let full: MemIndex = j.rebuild(head).unwrap();
    assert_eq!(j.check_projection(&full).unwrap(), None);

    // An as-of view at the head, cut at 100, holds the same watermark but lacks record 4. Passed off as the live
    // projection, it fails the parity check at that row.
    let view = j.index_as_of(head, &query(i64::MAX, 100)).unwrap();
    assert_eq!(view.watermark(), head);
    assert_eq!(view.len(), 5);
    let mismatch = ProjectionMismatch {
        table: "records",
        key: "4".to_owned(),
    };
    assert_eq!(full.first_difference(&view), Some(mismatch.clone()));
    assert_eq!(j.check_projection(&view).unwrap(), Some(mismatch));

    // Two logs that diverge at record 3 differ first at the watermark.
    let s2 = Scratch::new();
    let mut other = Journal::create(&s2.0).unwrap();
    for i in 1..=6 {
        let body: &[u8] = if i == 3 { b"y" } else { b"x" };
        let recorded = if i == 4 { 400 } else { i * 10 };
        append(&mut other, meta(SCHEMAS[0], i * 10, recorded, None), body);
    }
    let diverged: MemIndex = other.rebuild(other.head()).unwrap();
    assert_eq!(
        full.first_difference(&diverged),
        Some(ProjectionMismatch {
            table: "watermark",
            key: "6".to_owned(),
        })
    );
    // The diverged index is not a projection of this log at all: the check refuses before comparing.
    assert!(matches!(
        j.check_projection(&diverged),
        Err(StoreError::StaleAnchor { .. })
    ));
}

#[test]
fn parity_check_names_a_recovery_event() {
    let s = Scratch::new();
    let path = s.0.join("journal.provisional");
    let mut j = Journal::create(&s.0).unwrap();
    append(&mut j, meta(SCHEMAS[1], 10, 10, None), b"one");
    let end = fs::metadata(&path).unwrap().len() as usize;
    append(&mut j, meta(SCHEMAS[1], 20, 20, None), b"two");
    drop(j);
    let bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..end + 3]).unwrap();

    let mut j = Journal::open(&s.0).unwrap();
    let head = j.head();
    assert_eq!(head.seq, 2);
    let full: MemIndex = j.rebuild(head).unwrap();
    assert_eq!(full.recovered_tails().collect::<Vec<_>>(), vec![(2, 3)]);
    assert_eq!(full.len(), 1);
    // Every data record is visible, so only the recovery event, which carries no stamp, is missing from the view.
    let view = j.index_as_of(head, &query(i64::MAX, i64::MAX)).unwrap();
    assert_eq!(
        full.first_difference(&view),
        Some(ProjectionMismatch {
            table: "recovered",
            key: "2".to_owned(),
        })
    );
}

#[test]
fn as_of_by_replay() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let mut published = MemIndex::default();
    let a1 = append(&mut j, meta(SCHEMAS[0], 10, 10, None), b"first");
    let a2 = append(&mut j, meta(SCHEMAS[1], 20, 20, None), b"second");
    j.publish(&mut published).unwrap();
    let at_two = published.clone();
    // Recorded at 30 but available only from 50.
    let a3 = append(&mut j, meta(SCHEMAS[0], 50, 30, None), b"late");
    let a4 = append(
        &mut j,
        meta(SCHEMAS[0], 40, 40, Some(1)),
        b"first, corrected",
    );
    j.publish(&mut published).unwrap();
    let head = j.head();
    assert_eq!(head, a4);

    // By sequence: a rebuild through record 2, after records 3 and 4 exist, is the state published at record 2.
    let rebuilt_two: MemIndex = j.rebuild(a2).unwrap();
    assert_eq!(rebuilt_two, at_two);
    assert_eq!(rebuilt_two.digest(), at_two.digest());
    assert_eq!(rebuilt_two.get(3), None);
    let rebuilt_one: MemIndex = j.rebuild(a1).unwrap();
    assert_eq!(
        seqs(rebuilt_one.of_schema(&SchemaId::parse(SCHEMAS[0]).unwrap())),
        vec![1]
    );

    // By recorded stamp: the records recorded by 25 are 1 and 2.
    let by_25 = j.index_as_of(head, &query(i64::MAX, 25)).unwrap();
    assert_eq!(by_25.len(), 2);
    assert_eq!(by_25.get(3), None);
    assert_eq!(by_25.corrections_of(1).count(), 0);
    // By 45 the correction of record 1 is recorded, and record 3 too, but record 3 is not yet available at 45.
    let by_45 = j.index_as_of(head, &query(45, 45)).unwrap();
    assert_eq!(seqs(by_45.corrections_of(1)), vec![4]);
    assert_eq!(by_45.get(a3.seq), None);
    let by_45_avail_60 = j.index_as_of(head, &query(60, 45)).unwrap();
    assert!(by_45_avail_60.get(a3.seq).is_some());
    // With every record visible, the view is the projection itself.
    let all = j.index_as_of(head, &query(i64::MAX, i64::MAX)).unwrap();
    assert_eq!(all.digest(), published.digest());
    // A view is a fresh replay: the live projection is untouched.
    assert_eq!(published.len(), 4);
    assert_eq!(
        published.payload(1, j.blobs()).unwrap().as_deref(),
        Some(&b"first"[..])
    );
}

#[test]
fn read_after_ack_before_publish() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let mut live = MemIndex::default();
    for i in 1..=3 {
        append(&mut j, meta(SCHEMAS[2], i * 10, i * 10, None), b"earlier");
    }
    let three = j.publish(&mut live).unwrap();
    // Record 4 is acknowledged (step 5); publication (step 6) has not run.
    let big = vec![7u8; INLINE_LIMIT * 2];
    let four = append(&mut j, meta(SCHEMAS[2], 40, 40, None), &big);
    assert_eq!(live.watermark(), three);

    let before = j.read_at(&live, four).unwrap();
    assert!(matches!(before, Cow::Owned(_)));
    assert_eq!(before.watermark(), four);
    assert_eq!(
        before.payload(4, j.blobs()).unwrap().as_deref(),
        Some(&big[..])
    );
    let before_digest = before.digest();
    let before_record = before.get(4).cloned();
    drop(before);
    // The read did not publish: the live watermark stays at record 3.
    assert_eq!(live.watermark(), three);
    assert_eq!(live.get(4), None);
    // The default requirement, the log's head, is the same read.
    let head = j.head();
    assert_eq!(j.read_at(&live, head).unwrap().digest(), before_digest);

    assert_eq!(j.publish(&mut live).unwrap(), four);
    let after = j.read_at(&live, four).unwrap();
    assert!(matches!(after, Cow::Borrowed(_)));
    assert_eq!(after.digest(), before_digest);
    assert_eq!(after.get(4).cloned(), before_record);
    // An older requirement is served by the projection as it stands.
    assert!(matches!(j.read_at(&live, three).unwrap(), Cow::Borrowed(_)));

    // A requirement this log does not hold refuses.
    let s2 = Scratch::new();
    let mut other = Journal::create(&s2.0).unwrap();
    let foreign = append(&mut other, meta(SCHEMAS[2], 10, 10, None), b"elsewhere");
    assert!(matches!(
        j.read_at(&live, foreign),
        Err(StoreError::StaleAnchor { .. })
    ));
    let past = Anchor {
        seq: 5,
        head: four.head,
    };
    assert!(matches!(
        j.read_at(&live, past),
        Err(StoreError::StaleAnchor { .. })
    ));
}

#[test]
fn projection_crash_rebuild() {
    let s = Scratch::new();
    let path = s.0.join("journal.provisional");
    let mut j = Journal::create(&s.0).unwrap();
    let mut live = MemIndex::default();
    for i in 1..=3 {
        let (m, bytes) = mixed(i);
        append(&mut j, m, &bytes);
    }
    j.publish(&mut live).unwrap();
    let checkpointed = live.clone();
    // Records 4 and 5 are acknowledged but never published; record 6's write is torn by the crash.
    for i in 4..=5 {
        let (m, bytes) = mixed(i);
        append(&mut j, m, &bytes);
    }
    let end = fs::metadata(&path).unwrap().len() as usize;
    let (m, bytes) = mixed(6);
    append(&mut j, m, &bytes);
    drop(live);
    drop(j);
    let full = fs::read(&path).unwrap();
    fs::write(&path, &full[..end + 10]).unwrap();

    let mut j = Journal::open(&s.0).unwrap();
    let head = j.head();
    assert_eq!(head.seq, 6);
    let rebuilt: MemIndex = j.rebuild(head).unwrap();
    assert_eq!(rebuilt.len(), 5);
    assert_eq!(rebuilt.recovered_tails().collect::<Vec<_>>(), vec![(6, 10)]);
    assert_eq!(rebuilt.get(6), None);
    // Replaying from the last published state agrees with the rebuild.
    let mut replayed = checkpointed;
    assert_eq!(j.publish(&mut replayed).unwrap(), head);
    assert_eq!(replayed.digest(), rebuilt.digest());
    assert_eq!(j.check_projection(&replayed).unwrap(), None);
}

#[test]
fn apply_refuses_out_of_order_and_foreign_records() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=3 {
        append(&mut j, meta(SCHEMAS[0], i * 10, i * 10, None), b"x");
    }
    let one = j.read(1).unwrap().unwrap();
    let three = j.read(3).unwrap().unwrap();

    let mut index = MemIndex::default();
    // Record 3 cannot follow the genesis anchor.
    assert!(matches!(
        index.apply(&three),
        Err(StoreError::StaleAnchor { .. })
    ));
    index.apply(&one).unwrap();
    // Nor can record 1 be applied twice.
    assert!(matches!(
        index.apply(&one),
        Err(StoreError::StaleAnchor { .. })
    ));
    assert_eq!(index.len(), 1);

    // A projection of a log that diverged at record 2 cannot catch up on this one.
    let s2 = Scratch::new();
    let mut other = Journal::create(&s2.0).unwrap();
    append(&mut other, meta(SCHEMAS[0], 10, 10, None), b"x");
    append(&mut other, meta(SCHEMAS[0], 20, 20, None), b"diverged");
    let mut foreign = MemIndex::default();
    other.publish(&mut foreign).unwrap();
    let head = j.head();
    assert!(matches!(
        j.catch_up(&mut foreign, head),
        Err(StoreError::StaleAnchor { .. })
    ));
    // The shared first record is fine: the index at record 1 catches up.
    j.catch_up(&mut index, head).unwrap();
    assert_eq!(index.watermark(), head);
    // Catching up to an anchor behind the watermark, or one the log does not hold, refuses.
    let first = one.anchor;
    assert!(matches!(
        j.catch_up(&mut index, first),
        Err(StoreError::StaleAnchor { .. })
    ));
    assert!(matches!(
        j.rebuild::<MemIndex>(Anchor {
            seq: 4,
            head: head.head,
        }),
        Err(StoreError::StaleAnchor { .. })
    ));
}

/// A job's meter that allows so many records and then stops.
struct Allowed(u64);
impl WorkMeter for Allowed {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

/// Rebuild `projection` in jobs of 40 records each: every one but the last is stopped, at the record it paid for.
fn in_jobs_of_forty<P: Projection>(j: &mut Journal, projection: &mut P) {
    let head = j.head();
    for stopped_at in [40, 80] {
        let error = j
            .catch_up_within(projection, head, &mut Allowed(40))
            .unwrap_err();
        assert!(
            matches!(error, StoreError::Stopped(Stop::Budget)),
            "{error}"
        );
        assert_eq!(
            (error.refusal_code(), projection.watermark().seq),
            (None, stopped_at)
        );
    }
    let mut last = Allowed(40);
    j.catch_up_within(projection, head, &mut last).unwrap();
    assert_eq!((last.0, projection.watermark()), (20, head));
}

#[test]
fn a_rebuild_stops_with_its_budget_and_goes_on_from_there() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=100 {
        let (m, bytes) = mixed(i);
        append(&mut j, m, &bytes);
    }
    let mut index = MemIndex::default();
    in_jobs_of_forty(&mut j, &mut index);
    assert_eq!(index, j.rebuild::<MemIndex>(j.head()).unwrap());
}
