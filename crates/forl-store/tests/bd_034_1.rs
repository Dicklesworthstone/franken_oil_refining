use forl_store::{Body, Entry, INLINE_LIMIT, Journal, Metadata, StoreError};
use forl_types::{
    AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, SchemaId, TimeAxis, UtcInstant,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

#[path = "bd_034_1/durability.rs"]
mod durability;
#[path = "bd_034_1/segments.rs"]
mod segments;
#[path = "bd_034_1/writer.rs"]
mod writer;

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let p = std::env::temp_dir().join(format!(
                "forl-store-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("scratch directory: {e}"),
            }
        }
    }
    fn path(&self) -> PathBuf {
        self.0.join("journal.provisional")
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn meta(corrects: Option<u64>) -> Metadata {
    let t = UtcInstant(42);
    Metadata {
        schema: SchemaId::parse("ledger.test").unwrap(),
        rights: RightsLabel::default(),
        corrects,
        stamp: AxisStamp::Utc(
            QuadTemporalStamp::new(TimeAxis::Utc, (t, UtcInstant(43)), Some(t), t, t, None)
                .unwrap(),
        ),
    }
}

#[test]
fn corrections_anchors_and_cas_survive_reopen() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    assert!(Journal::open(&s.0).is_err());
    let a = j.head();
    let b = j.append(a, meta(None), &vec![0; INLINE_LIMIT]).unwrap();
    assert!(matches!(
        j.append(a, meta(None), b"stale"),
        Err(StoreError::StaleAnchor { .. })
    ));
    assert!(j.append(b, meta(Some(2)), b"future").is_err());
    let payload = vec![7; INLINE_LIMIT + 1];
    let c = j.append(b, meta(Some(1)), &payload).unwrap();
    drop(j);
    let mut j = Journal::open(&s.0).unwrap();
    assert_eq!(j.head(), c);
    assert!(
        matches!(j.read(1).unwrap().unwrap().entry, Entry::Data{body:Body::Inline(b),..} if b.len()==INLINE_LIMIT)
    );
    let r = j.read(2).unwrap().unwrap();
    assert_eq!(r.prev, b.head);
    let Entry::Data {
        meta,
        body: Body::Cas(blob),
    } = r.entry
    else {
        panic!("expected cas")
    };
    assert_eq!(meta.corrects, Some(1));
    assert_eq!(j.blobs().read(blob).unwrap(), payload);
    let path = s.0.join("cas").join(blob.digest.to_string());
    fs::write(&path, vec![0; payload.len()]).unwrap();
    assert_eq!(j.read(2).unwrap_err().refusal_code(), Some(505));
    fs::remove_file(path).unwrap();
    assert_eq!(j.read(2).unwrap_err().refusal_code(), Some(506));
}

fn pair(root: &Path) -> (Vec<u8>, usize) {
    let p = root.join("journal.provisional");
    let mut j = Journal::create(root).unwrap();
    let a = j.append(j.head(), meta(None), b"one").unwrap();
    let end = fs::metadata(&p).unwrap().len() as usize;
    j.append(a, meta(None), b"two").unwrap();
    (fs::read(p).unwrap(), end)
}

#[test]
fn every_partial_final_frame_becomes_one_linked_recovery_event() {
    let s = Scratch::new();
    let (bytes, start) = pair(&s.0);
    for end in start + 1..bytes.len() {
        fs::write(s.path(), &bytes[..end]).unwrap();
        let mut j = Journal::open(&s.0).unwrap();
        let first = j.read(1).unwrap().unwrap();
        let recovery = j.read(2).unwrap().unwrap();
        assert!(
            matches!(recovery.entry,Entry::RecoveredTail{discarded_bytes} if discarded_bytes==(end-start) as u64)
        );
        assert_eq!(recovery.prev, first.anchor.head);
        assert_eq!(j.head(), recovery.anchor);
        drop(j);
        let mut j = Journal::open(&s.0).unwrap();
        assert_eq!(j.head(), recovery.anchor);
        j.append(recovery.anchor, meta(None), b"next").unwrap();
        assert_eq!(j.read(3).unwrap().unwrap().prev, recovery.anchor.head);
    }
}

#[test]
fn corrupt_complete_records_are_never_truncated() {
    let s = Scratch::new();
    let (bytes, start) = pair(&s.0);
    for i in [0, 4, 8, 15, start - 1, bytes.len() - 1] {
        fs::write(s.path(), &bytes).unwrap();
        let mut j = Journal::open(&s.0).unwrap();
        let mut damaged = bytes.clone();
        damaged[i] ^= 4;
        fs::write(s.path(), &damaged).unwrap();
        let seq = if i < start { 1 } else { 2 };
        assert!(matches!(
            j.read(seq),
            Err(StoreError::RecordMismatch { .. })
        ));
        drop(j);
        assert!(matches!(
            Journal::open(&s.0),
            Err(StoreError::Corrupt { .. })
        ));
        assert_eq!(fs::read(s.path()).unwrap(), damaged);
    }
}

#[test]
fn intact_successor_after_damaged_frame_length_refuses_recovery() {
    let s = Scratch::new();
    let (mut data, _) = pair(&s.0);
    let len = data.len() as u32 + 100;
    data[4..8].copy_from_slice(&len.to_le_bytes());
    data[8..12].copy_from_slice(&(!len).to_le_bytes());
    data[12..44]
        .copy_from_slice(Digest32::of("forl.frame-length.v1", &len.to_le_bytes()).as_bytes());
    fs::write(s.path(), &data).unwrap();
    assert!(matches!(
        Journal::open(&s.0),
        Err(StoreError::Corrupt { .. })
    ));
    assert_eq!(fs::read(s.path()).unwrap(), data);
}

#[test]
fn repair_intent_recovers_interruptions_before_during_and_after_event_write() {
    let s = Scratch::new();
    let (data, start) = pair(&s.0);
    let mut j = Journal::open(&s.0).unwrap();
    let first = j.read(1).unwrap().unwrap().anchor;
    drop(j);
    let lost = data.len() - start - 1;
    fs::write(s.path(), &data[..start + lost]).unwrap();
    let event = Journal::open(&s.0).unwrap().head();
    let repaired = fs::read(s.path()).unwrap();
    let mut marker = Vec::new();
    marker.extend((start as u64).to_le_bytes());
    marker.extend(first.seq.to_le_bytes());
    marker.extend(first.head.as_bytes());
    marker.extend((lost as u64).to_le_bytes());
    let digest = Digest32::of("forl.tail-repair.v1", &marker);
    marker.extend(digest.as_bytes());
    for prefix in [
        &data[..start + lost],
        &data[..start],
        &repaired[..start + 5],
        repaired.as_slice(),
    ] {
        fs::write(s.path(), prefix).unwrap();
        fs::write(s.0.join("tail-repair"), &marker).unwrap();
        // The segment may still match the old anchor after truncation, but the
        // repair intent requires the writer to finish publishing its audit event.
        let dest = Scratch::new();
        assert!(matches!(
            Journal::verify_snapshot(&s.0, first),
            Err(StoreError::ReopenRequired)
        ));
        assert!(matches!(
            Journal::restore_verified(&s.0, first, &dest.0),
            Err(StoreError::ReopenRequired)
        ));
        assert!(!dest.path().exists());
        let j = Journal::open(&s.0).unwrap();
        assert_eq!(j.head(), event);
        assert_eq!(fs::read(s.path()).unwrap(), repaired);
        assert!(!s.0.join("tail-repair").exists());
    }
}

#[test]
fn missing_authority_is_a_506_and_never_recreated_by_open() {
    let s = Scratch::new();
    let Err(error) = Journal::open(&s.0) else {
        panic!("unexpected empty log")
    };
    assert_eq!(error.refusal_code(), Some(506));
    assert!(!s.path().exists());
}

#[test]
fn decoder_rejects_noncanonical_small_cas_body() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    j.append(j.head(), meta(None), &vec![3; INLINE_LIMIT + 1])
        .unwrap();
    drop(j);
    let mut frame = fs::read(s.path()).unwrap();
    let hash_offset = frame.len() - 32;
    // A CAS reference ends in a fixed-width length. Rehash the modified payload
    // so the probe exercises record validation independently of frame integrity.
    frame[hash_offset - 8..hash_offset].copy_from_slice(&1u64.to_le_bytes());
    let valid_frame_hash = Digest32::of("forl.log.v1", &frame[44..hash_offset]);
    frame[hash_offset..].copy_from_slice(valid_frame_hash.as_bytes());
    fs::write(s.path(), &frame).unwrap();
    let Err(error) = Journal::open(&s.0) else {
        panic!("noncanonical reference accepted")
    };
    assert_eq!(error.refusal_code(), Some(902));
    assert_eq!(fs::read(s.path()).unwrap(), frame);
}

#[test]
fn offline_verification_binds_the_head_and_reachable_bodies_without_repair() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let empty = j.head();
    let bytes = vec![9; INLINE_LIMIT + 1];
    let blob = j.blobs().put(&bytes).unwrap();
    let head = j.append(empty, meta(None), &bytes).unwrap();
    assert!(Journal::verify_snapshot(&s.0, head).is_err());
    drop(j);
    Journal::verify_snapshot(&s.0, head).unwrap();
    assert_eq!(
        Journal::verify_snapshot(&s.0, empty)
            .unwrap_err()
            .refusal_code(),
        Some(502)
    );
    let mut damaged = fs::read(s.path()).unwrap();
    damaged.push(b'F');
    fs::write(s.path(), &damaged).unwrap();
    assert_eq!(
        Journal::verify_snapshot(&s.0, head)
            .unwrap_err()
            .refusal_code(),
        Some(505)
    );
    assert_eq!(fs::read(s.path()).unwrap(), damaged);
    fs::write(s.path(), &damaged[..damaged.len() - 1]).unwrap();
    let path = s.0.join("cas").join(blob.digest.to_string());
    fs::write(&path, vec![8; bytes.len()]).unwrap();
    assert_eq!(
        Journal::verify_snapshot(&s.0, head)
            .unwrap_err()
            .refusal_code(),
        Some(505)
    );
    fs::remove_file(&path).unwrap();
    assert_eq!(
        Journal::verify_snapshot(&s.0, head)
            .unwrap_err()
            .refusal_code(),
        Some(506)
    );
}

#[test]
fn independent_backup_restores_a_writable_chain_and_only_reachable_bodies() {
    let live = Scratch::new();
    let backup = Scratch::new();
    let restored = Scratch::new();
    let mut j = Journal::create(&live.0).unwrap();
    let orphan = j.blobs().put(b"unused").unwrap();
    let old = j.append(j.head(), meta(None), b"first version").unwrap();
    let payload = vec![4; INLINE_LIMIT + 12];
    let head = j.append(old, meta(Some(1)), &payload).unwrap();
    assert_eq!(j.backup_to(&backup.0).unwrap(), head);
    assert!(
        !backup
            .0
            .join("cas")
            .join(orphan.digest.to_string())
            .exists()
    );
    j.append(head, meta(None), b"later").unwrap();
    drop(j);
    drop(live);

    Journal::verify_snapshot(&backup.0, head).unwrap();
    assert!(Journal::restore_verified(&backup.0, old, &restored.0).is_err());
    assert!(!restored.path().exists());
    Journal::restore_verified(&backup.0, head, &restored.0).unwrap();
    assert_eq!(
        fs::read(backup.path()).unwrap(),
        fs::read(restored.path()).unwrap()
    );
    let mut j = Journal::open(&restored.0).unwrap();
    let Entry::Data {
        meta: info,
        body: Body::Cas(blob),
    } = j.read(2).unwrap().unwrap().entry
    else {
        panic!("expected restored CAS body");
    };
    assert_eq!(info.corrects, Some(1));
    assert_eq!(j.blobs().read(blob).unwrap(), payload);
    let advanced = j
        .append(head, meta(None), b"continued after restore")
        .unwrap();
    assert!(Journal::restore_verified(&backup.0, head, &restored.0).is_err());
    drop(j);
    Journal::verify_snapshot(&restored.0, advanced).unwrap();
    Journal::verify_snapshot(&backup.0, head).unwrap();

    fs::remove_file(backup.0.join("cas").join(blob.digest.to_string())).unwrap();
    let incomplete = Scratch::new();
    let error = Journal::restore_verified(&backup.0, head, &incomplete.0).unwrap_err();
    assert_eq!(error.refusal_code(), Some(506));
    assert!(!incomplete.path().exists());
    Journal::verify_snapshot(&restored.0, advanced).unwrap();
}

#[test]
fn as_of_projection_requires_anchor_membership_availability_and_recording() {
    use forl_types::{AsOf, AxisAsOf};
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    fn stamp(available: i64, recorded: i64, corrects: Option<u64>) -> Metadata {
        let mut m = meta(corrects);
        m.stamp = AxisStamp::Utc(
            QuadTemporalStamp::new(
                TimeAxis::Utc,
                (UtcInstant(0), UtcInstant(1)),
                None,
                UtcInstant(available),
                UtcInstant(recorded),
                None,
            )
            .unwrap(),
        );
        m
    }
    let original = j.append(genesis, stamp(5, 5, None), b"first").unwrap();
    let future = vec![7; INLINE_LIMIT + 1];
    let hidden = j.append(original, stamp(12, 8, None), &future).unwrap();
    let later = j
        .append(hidden, stamp(6, 11, Some(1)), b"corrected")
        .unwrap();
    let payload = vec![6; INLINE_LIMIT + 1];
    let head = j.append(later, stamp(10, 10, None), &payload).unwrap();
    // A withheld body cannot affect a historical projection, even if its file is missing.
    let blob = j.blobs().put(&future).unwrap();
    fs::remove_file(s.0.join("cas").join(blob.digest.to_string())).unwrap();
    let query =
        |a, r| AxisAsOf::Utc(AsOf::new(TimeAxis::Utc, UtcInstant(a), UtcInstant(r)).unwrap());
    let collect = |rows: &mut Vec<_>, anchor: forl_store::Anchor, m: Metadata, bytes: Vec<u8>| {
        rows.push((anchor.seq, m.corrects, bytes));
        Ok(())
    };
    assert!(
        j.project_as_of(genesis, &query(10, 10), Vec::new(), collect)
            .unwrap()
            .is_empty()
    );
    let prefix = j
        .project_as_of(original, &query(10, 10), Vec::new(), collect)
        .unwrap();
    assert_eq!(prefix, vec![(1, None, b"first".to_vec())]);
    let visible = j
        .project_as_of(head, &query(10, 10), Vec::new(), collect)
        .unwrap();
    assert_eq!(
        visible,
        vec![(1, None, b"first".to_vec()), (4, None, payload)]
    );
    let revised = j
        .project_as_of(later, &query(10, 11), Vec::new(), collect)
        .unwrap();
    assert_eq!(revised[1], (3, Some(1), b"corrected".to_vec()));
    let error = j
        .project_as_of(head, &query(12, 12), Vec::new(), collect)
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(506));
    let wrong = forl_store::Anchor {
        seq: 1,
        head: head.head,
    };
    let error = j
        .project_as_of(wrong, &query(10, 10), (), |_, _, _, _| {
            panic!("stale anchor")
        })
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(502));
}

#[test]
fn coupled_cut_verifies_each_dependency_within_the_named_prefix_and_replays() {
    use forl_store::{ConsistentCutWitness, CoupledEvent, LogId};
    let source = Scratch::new();
    let sink = Scratch::new();
    let mut authority = Journal::create(&source.0).unwrap();
    let mut outbox = Journal::create(&sink.0).unwrap();
    let warrant = LogId::parse("warrant").unwrap();
    let out = LogId::parse("outbox").unwrap();
    let op = Digest32::of("test.operation", b"first");
    let authorization = authority
        .append_coupled(
            authority.head(),
            &warrant,
            op,
            &CoupledEvent::Authorization,
            meta(None),
            b"allowed",
        )
        .unwrap();
    let spend = authority
        .append_coupled(
            authorization.anchor,
            &warrant,
            op,
            &CoupledEvent::TokenSpend,
            meta(None),
            b"spent",
        )
        .unwrap();
    let before_reservation = spend.anchor;
    let payload = vec![7; INLINE_LIMIT + 1];
    let reservation = authority
        .append_coupled(
            before_reservation,
            &warrant,
            op,
            &CoupledEvent::Reservation,
            meta(None),
            &payload,
        )
        .unwrap();
    let authorised = reservation.anchor;
    let effect = CoupledEvent::Effect {
        authorization,
        reservation,
        token_spend: spend,
    };
    let dispatched = outbox
        .append_coupled(outbox.head(), &out, op, &effect, meta(None), b"effect")
        .unwrap()
        .anchor;
    let err = ConsistentCutWitness::capture([
        (warrant.clone(), before_reservation, &mut authority),
        (out.clone(), dispatched, &mut outbox),
    ])
    .unwrap_err();
    assert_eq!(err.refusal_code(), Some(502));
    assert_eq!(err.to_refusal().unwrap().unwrap().exit().value(), 6);
    assert!(err.to_string().contains("reservation"));
    let missing_log = ConsistentCutWitness::capture([(out.clone(), dispatched, &mut outbox)]);
    assert_eq!(missing_log.unwrap_err().refusal_code(), Some(502));
    let cut = ConsistentCutWitness::capture([
        (warrant.clone(), authorised, &mut authority),
        (out.clone(), dispatched, &mut outbox),
    ])
    .unwrap();
    let wire = cut.encode();
    drop(authority);
    let mut authority = Journal::open(&source.0).unwrap();
    let later = authority
        .append_coupled(
            authorised,
            &warrant,
            op,
            &CoupledEvent::Authorization,
            meta(None),
            b"later",
        )
        .unwrap()
        .anchor;
    assert_eq!(
        ConsistentCutWitness::verify(
            &wire,
            [
                (out.clone(), dispatched, &mut outbox),
                (warrant.clone(), authorised, &mut authority)
            ]
        )
        .unwrap(),
        cut
    );
    let moved = ConsistentCutWitness::verify(
        &wire,
        [
            (out.clone(), dispatched, &mut outbox),
            (warrant.clone(), later, &mut authority),
        ],
    );
    assert_eq!(moved.unwrap_err().refusal_code(), Some(502));
    let mut forged = wire;
    *forged.last_mut().unwrap() ^= 1;
    let mismatch = ConsistentCutWitness::verify(
        &forged,
        [
            (warrant.clone(), authorised, &mut authority),
            (out.clone(), dispatched, &mut outbox),
        ],
    );
    assert_eq!(mismatch.unwrap_err().refusal_code(), Some(505));
    let rec = authority.read(authorised.seq).unwrap().unwrap();
    let Entry::Data {
        body: Body::Cas(blob),
        ..
    } = rec.entry
    else {
        panic!("expected CAS envelope")
    };
    let bytes = authority.blobs().read(blob).unwrap();
    let (log, id, event, schema, original) = CoupledEvent::decode(&bytes).unwrap();
    assert_eq!(
        (log, id, event),
        (warrant.clone(), op, CoupledEvent::Reservation)
    );
    assert_eq!(schema.as_str(), "ledger.test");
    assert_eq!(original, payload.as_slice());
    fs::remove_file(source.0.join("cas").join(blob.digest.to_string())).unwrap();
    let missing = ConsistentCutWitness::capture([
        (warrant, authorised, &mut authority),
        (out, dispatched, &mut outbox),
    ]);
    assert_eq!(missing.unwrap_err().refusal_code(), Some(506));
}

#[test]
fn coupled_cut_rejects_wrong_role_operation_digest_and_unclassified_data() {
    use forl_store::{ConsistentCutWitness, CoupledEvent, LogId};
    let source = Scratch::new();
    let sink = Scratch::new();
    let mut authority = Journal::create(&source.0).unwrap();
    let mut outbox = Journal::create(&sink.0).unwrap();
    let src = LogId::parse("warrant").unwrap();
    let out = LogId::parse("outbox").unwrap();
    let op = Digest32::of("test.operation", b"one");
    let other = Digest32::of("test.operation", b"two");
    let auth = authority
        .append_coupled(
            authority.head(),
            &src,
            op,
            &CoupledEvent::Authorization,
            meta(None),
            b"a",
        )
        .unwrap();
    let spend = authority
        .append_coupled(
            authority.head(),
            &src,
            op,
            &CoupledEvent::TokenSpend,
            meta(None),
            b"s",
        )
        .unwrap();
    let wrong_op = authority
        .append_coupled(
            authority.head(),
            &src,
            other,
            &CoupledEvent::Reservation,
            meta(None),
            b"r2",
        )
        .unwrap();
    let mut wrong_digest = authority
        .append_coupled(
            authority.head(),
            &src,
            op,
            &CoupledEvent::Reservation,
            meta(None),
            b"r",
        )
        .unwrap();
    let head = authority.head();
    wrong_digest.anchor.head = op;
    for bad in [auth.clone(), wrong_op, wrong_digest] {
        // Isolate each effect so a previous defect cannot mask the next.
        let dir = Scratch::new();
        let mut journal = Journal::create(&dir.0).unwrap();
        let effect = CoupledEvent::Effect {
            authorization: auth.clone(),
            reservation: bad,
            token_spend: spend.clone(),
        };
        journal
            .append_coupled(journal.head(), &out, op, &effect, meta(None), b"attempt")
            .unwrap();
        let rejected = ConsistentCutWitness::capture([
            (src.clone(), head, &mut authority),
            (out.clone(), journal.head(), &mut journal),
        ]);
        assert_eq!(rejected.unwrap_err().refusal_code(), Some(502));
    }
    let bad_anchor = forl_store::Anchor {
        seq: head.seq,
        head: other,
    };
    let forged = ConsistentCutWitness::capture([(src.clone(), bad_anchor, &mut authority)]);
    assert_eq!(forged.unwrap_err().refusal_code(), Some(502));
    let renamed = ConsistentCutWitness::capture([(out.clone(), head, &mut authority)]);
    assert_eq!(renamed.unwrap_err().refusal_code(), Some(502));
    let duplicate = ConsistentCutWitness::capture([
        (src.clone(), head, &mut authority),
        (src, outbox.head(), &mut outbox),
    ]);
    assert_eq!(duplicate.unwrap_err().refusal_code(), Some(502));
    outbox.append(outbox.head(), meta(None), b"opaque").unwrap();
    let unclassified = ConsistentCutWitness::capture([(out, outbox.head(), &mut outbox)]);
    assert_eq!(unclassified.unwrap_err().refusal_code(), Some(502));
}
