//! BD-034's acceptance over the assembled store: the log and the content-addressed blobs of BD-034.1 together with the
//! projection of BD-034.2. A flipped byte refuses 505, a missing blob 506 and a moved anchor 502, each as its row in
//! `registries/refusals.toml` says, and a projection rebuilt from the log has the live one's digest. The database's half
//! needs the feature `fsqlite`; without it the in-memory index answers the same questions.

use forl_registry::RegistrySchema;
use forl_registry::schemas::Refusals;
use forl_store::{
    Anchor, Body, Entry, INLINE_LIMIT, Journal, MemIndex, Metadata, Projection, StoreError,
};
use forl_types::{
    AxisStamp, QuadTemporalStamp, Refusal, RightsLabel, SchemaId, TimeAxis, UtcInstant,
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
                "forl-store-assembled-{}-{}",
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
    fn log(&self) -> PathBuf {
        self.0.join("journal.provisional")
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// Append the mixed record `i` (from 1): three schemas in turn, every 17th corrects record `i / 2`, and every 250th has a
/// body too large to stand in the log, so it goes to the blobs.
fn append(j: &mut Journal, i: u64) -> Anchor {
    let schema = ["ledger.alpha", "ledger.beta", "ledger.gamma"][(i % 3) as usize];
    let at = UtcInstant(i as i64);
    let stamp = QuadTemporalStamp::new(
        TimeAxis::Utc,
        (UtcInstant(0), UtcInstant(1)),
        None,
        at,
        at,
        None,
    );
    let meta = Metadata {
        schema: SchemaId::parse(schema).unwrap(),
        stamp: AxisStamp::Utc(stamp.unwrap()),
        rights: RightsLabel::default(),
        corrects: i.is_multiple_of(17).then_some(i / 2),
    };
    let body = if i.is_multiple_of(250) {
        vec![(i / 250) as u8; INLINE_LIMIT + 1]
    } else {
        format!("record {i}").into_bytes()
    };
    let head = j.head();
    j.append(head, meta, &body).unwrap()
}

/// A store of `n` mixed records.
fn store(s: &Scratch, n: u64) -> Journal {
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=n {
        append(&mut j, i);
    }
    j
}

/// The refusal behind `error`, held against its row of the live registry.
fn refused(error: &StoreError, code: u16, exit: u8) -> Refusal {
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(
        (refusal.code().value(), refusal.exit().value()),
        (code, exit),
        "{error}"
    );
    let rows = Refusals::parse(include_bytes!("../../../registries/refusals.toml")).unwrap();
    let row = &rows.rows[&code];
    assert_eq!((row.exit, row.owner.as_str()), (exit, "forl-store"));
    assert!(row.raised_by.iter().any(|r| r.krate == refusal.raised_by()));
    // A subcase may bring a remedy of its own.
    let subcase = refusal.subcase();
    let own = subcase.and_then(|key| rows.subcases[&(code, key.to_owned())].fix.as_ref());
    let fix = own.unwrap_or(&row.fix);
    assert!(format!("{:?}", refusal.fix()).starts_with(&fix.kind));
    refusal
}

#[test]
fn acceptance_505_record_and_blob() {
    let s = Scratch::new();
    let mut j = store(&s, 300);
    let start = fs::metadata(s.log()).unwrap().len() as usize;
    append(&mut j, 301);
    append(&mut j, 302);
    // Untouched, every record reads.
    for seq in 1..=302 {
        assert_eq!(j.read(seq).unwrap().unwrap().anchor.seq, seq);
    }

    // One byte of record 301.
    let whole = fs::read(s.log()).unwrap();
    let mut flipped = whole.clone();
    flipped[start + 60] ^= 1;
    fs::write(s.log(), &flipped).unwrap();
    let refusal = refused(&j.read(301).unwrap_err(), 505, 8);
    assert!(refusal.what().contains("301"), "{}", refusal.what());
    assert!(j.read(300).unwrap().is_some());
    drop(j);
    // Opened again, the store refuses as a whole and leaves the log as it found it.
    let refusal = refused(&Journal::open(&s.0).err().unwrap(), 505, 8);
    assert_eq!(refusal.subcase(), Some("mid_log_corruption"));
    assert_eq!(fs::read(s.log()).unwrap(), flipped);

    // One byte of a blob, with the log whole again.
    fs::write(s.log(), &whole).unwrap();
    let mut j = Journal::open(&s.0).unwrap();
    let blob = blob_of(&mut j, 250);
    let path = s.0.join("cas").join(&blob);
    let mut bytes = fs::read(&path).unwrap();
    bytes[INLINE_LIMIT / 2] ^= 1;
    fs::write(&path, bytes).unwrap();
    let refusal = refused(&j.read(250).unwrap_err(), 505, 8);
    assert!(refusal.what().contains(&blob), "{}", refusal.what());
    assert!(j.read(249).unwrap().is_some());
}

/// The name of the blob that holds record `seq`.
fn blob_of(j: &mut Journal, seq: u64) -> String {
    let Entry::Data {
        body: Body::Cas(blob),
        ..
    } = j.read(seq).unwrap().unwrap().entry
    else {
        panic!("record {seq} stands in the log itself");
    };
    blob.digest.to_string()
}

#[test]
fn acceptance_506_missing_blob() {
    let s = Scratch::new();
    let mut j = store(&s, 251);
    let blob = blob_of(&mut j, 250);
    fs::remove_file(s.0.join("cas").join(&blob)).unwrap();
    let refusal = refused(&j.read(250).unwrap_err(), 506, 5);
    assert!(refusal.what().contains(&blob), "{}", refusal.what());
    // Its neighbours still read, and the index still knows the record without its bytes.
    assert!(j.read(249).unwrap().is_some() && j.read(251).unwrap().is_some());
    let index: MemIndex = j.rebuild(j.head()).unwrap();
    assert!(index.get(250).is_some());
    refused(&index.payload(250, j.blobs()).unwrap_err(), 506, 5);
}

#[test]
fn acceptance_502_anchor_moved() {
    let s = Scratch::new();
    let mut j = store(&s, 20);
    let read = j.head();
    let moved = append(&mut j, 21);
    let before = fs::read(s.log()).unwrap();
    let meta = |j: &mut Journal| match j.read(1).unwrap().unwrap().entry {
        Entry::Data { meta, .. } => meta,
        _ => panic!("record 1 is data"),
    };
    let again = meta(&mut j);
    let error = j.append(read, again.clone(), b"late").unwrap_err();
    let refusal = refused(&error, 502, 6);
    for anchor in [read, moved] {
        assert!(refusal.what().contains(&anchor.head.to_string()));
    }
    // Nothing was written, and the remedy works: read the anchor again and write.
    assert_eq!((j.head(), fs::read(s.log()).unwrap()), (moved, before));
    assert_eq!(j.append(moved, again, b"late").unwrap().seq, 22);
}

#[test]
fn acceptance_projection_parity() {
    const N: u64 = 10_000;
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let mut live = MemIndex::default();
    #[cfg(feature = "fsqlite")]
    let mut sql = j.sql_projection(None).unwrap().0;
    for i in 1..=N {
        append(&mut j, i);
        if i.is_multiple_of(500) {
            j.publish(&mut live).unwrap();
            #[cfg(feature = "fsqlite")]
            j.publish(&mut sql).unwrap();
        }
    }
    let head = j.head();
    let rebuilt: MemIndex = j.rebuild(head).unwrap();
    assert_eq!((rebuilt.watermark(), rebuilt.len() as u64), (head, N));
    assert_eq!(rebuilt.digest(), live.digest());
    assert_eq!(j.check_projection(&live).unwrap(), None);

    #[cfg(feature = "fsqlite")]
    {
        // The database written along with the log, one written from it at one go, and the index: one digest.
        let mut fresh = forl_store::SqlProjection::create(&s.0.join("fresh"), None).unwrap();
        j.catch_up(&mut fresh, head).unwrap();
        for db in [&sql, &fresh] {
            assert_eq!(db.content().unwrap().digest(), rebuilt.digest());
        }
        // A row changed in SQL is named.
        drop(fresh);
        fsqlite::blocking::Connection::open(s.0.join("fresh").join("index.fsqlite"))
            .unwrap()
            .execute_batch("UPDATE record SET body = x'00' WHERE seq = 4242")
            .unwrap();
        let bad = forl_store::SqlProjection::open(&s.0.join("fresh"), None).unwrap();
        let named = j.check_projection(&bad).unwrap().unwrap();
        assert_eq!((named.table, named.key.as_str()), ("records", "4242"));
    }
}

#[test]
fn assembled_recovery_then_parity() {
    let s = Scratch::new();
    let mut j = store(&s, 260);
    // One projection stops at the last record that will survive, the other has seen the one that is torn.
    let mut behind: MemIndex = j.rebuild(j.head()).unwrap();
    let kept = fs::metadata(s.log()).unwrap().len();
    append(&mut j, 261);
    let mut ahead: MemIndex = j.rebuild(j.head()).unwrap();
    #[cfg(feature = "fsqlite")]
    drop(j.sql_projection(None).unwrap());
    drop(j);
    let torn = 25;
    let log = fs::OpenOptions::new().write(true).open(s.log()).unwrap();
    log.set_len(kept + torn).unwrap();
    drop(log);

    let mut j = Journal::open(&s.0).unwrap();
    let head = j.head();
    let Entry::RecoveredTail { discarded_bytes } = j.read(261).unwrap().unwrap().entry else {
        panic!("the torn record left no event");
    };
    assert_eq!((head.seq, discarded_bytes), (261, torn));
    let rebuilt: MemIndex = j.rebuild(head).unwrap();
    assert_eq!(rebuilt.len(), 260);
    assert!(rebuilt.recovered_tails().eq([(261, torn)]));
    j.publish(&mut behind).unwrap();
    assert_eq!(behind.digest(), rebuilt.digest());
    // A projection never leads the log: the one that holds the torn record is refused, not mended.
    refused(&j.publish(&mut ahead).unwrap_err(), 502, 6);
    #[cfg(feature = "fsqlite")]
    {
        let (sql, why) = j.sql_projection(None).unwrap();
        assert_eq!(why.as_deref(), Some("it is not of this log"));
        assert_eq!(sql.content().unwrap().digest(), rebuilt.digest());
    }
}

#[test]
fn an_empty_store_and_a_missing_projection_answer() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let empty: MemIndex = j.rebuild(j.head()).unwrap();
    assert!(empty.is_empty() && j.read(1).unwrap().is_none());
    assert_eq!(empty.digest(), MemIndex::default().digest());
    #[cfg(feature = "fsqlite")]
    {
        // No file yet is a reason to write one, never an error to whoever reads.
        for i in 0..2 {
            let (sql, why) = j.sql_projection(None).unwrap();
            assert!(why.unwrap().contains("none yet"));
            assert_eq!(sql.watermark(), j.head());
            drop(sql);
            append(&mut j, i + 1);
            fs::rename(
                s.0.join("projection.provisional"),
                s.0.join(format!("set aside {i}")),
            )
            .unwrap();
        }
    }
}
