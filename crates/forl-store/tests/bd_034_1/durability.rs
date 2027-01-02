//! The durability order of §62.3 taken apart: when a commit is acknowledged, what a killed process or a power cut can
//! leave between two of its steps, which damage a journal refuses, and what a copy of it has to hold.

use super::{Scratch, meta};
use forl_registry::schemas::{OwnerRulings, OwnerRulingsRows, RulingStatus};
use forl_store::{
    Anchor, Body, CasError, CasRef, Checkpoint, ConsistentCutWitness, CoupledEvent, Entry,
    FieldKind, INLINE_LIMIT, Journal, LogId, MIGRATION_SCHEMA, MemIndex, Metadata, RECORD_SCHEMAS,
    REGISTRY_LOCK_RULINGS, RecordSchema, RegistryLoad, SWEEP_SCHEMA, Step, StoreError,
    VINTAGE_SCHEMA, Vintage, contains_secret_marker, forbidden_field, installed_phase,
    load_registry,
};
use forl_types::{Decoder, Digest32, SchemaId, SourceId, VintageId};
use std::{
    collections::BTreeMap,
    fs,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    path::Path,
    sync::{Arc, Mutex},
};

/// Bytes before a frame's record and after it.
const HEADER: usize = 44;
const DIGEST: usize = 32;

/// Code, exit and subcase of a refusal.
fn code(error: &StoreError) -> (u16, u8, Option<String>) {
    let refusal = error.to_refusal().unwrap().expect("a registered refusal");
    (
        refusal.code().value(),
        refusal.exit().value(),
        refusal.subcase().map(str::to_owned),
    )
}

fn mid_log() -> (u16, u8, Option<String>) {
    (505, 8, Some("mid_log_corruption".to_owned()))
}

fn refused(root: &Path) -> StoreError {
    match Journal::open(root) {
        Ok(_) => panic!("this journal must not open"),
        Err(error) => error,
    }
}

/// The steps that the journal takes from now on, in their order.
fn steps(j: &mut Journal) -> Arc<Mutex<Vec<Step>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    j.watch_steps(move |step| log.lock().unwrap().push(step));
    seen
}

/// Runs `action` and ends it, as a kill ends a process, once `last` has returned.
fn killed_after<T>(j: &mut Journal, last: Step, action: impl FnOnce(&mut Journal) -> T) {
    j.watch_steps(move |step| {
        if step == last {
            resume_unwind(Box::new("killed"));
        }
    });
    let ended = catch_unwind(AssertUnwindSafe(|| {
        action(j);
    }));
    assert!(ended.is_err(), "{last:?} was never taken");
}

/// The blob files of a store by name, with their bytes.
fn blobs(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(root.join("cas"))
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            (name, fs::read(path).unwrap())
        })
        .collect()
}

fn vintage(payload: CasRef) -> Vintage {
    Vintage {
        source: SourceId::parse("SRC:EIA-01").unwrap(),
        vintage: VintageId::parse("2024-annual.r2025-03").unwrap(),
        payload,
    }
}

fn append_vintage(j: &mut Journal, payload: CasRef) -> Result<Anchor, StoreError> {
    let Metadata { stamp, rights, .. } = meta(None);
    j.append_vintage(j.head(), &vintage(payload), stamp, rights)
}

fn as_vintage() -> Metadata {
    Metadata {
        schema: SchemaId::parse(VINTAGE_SCHEMA).unwrap(),
        ..meta(None)
    }
}

/// The inline body of the record at `seq`.
fn inline(j: &mut Journal, seq: u64) -> Vec<u8> {
    match j.read(seq).unwrap().unwrap().entry {
        Entry::Data {
            body: Body::Inline(bytes),
            ..
        } => bytes,
        other => panic!("record {seq} has no inline body: {other:?}"),
    }
}

/// The body of a vintage's record, as the store writes it.
fn vintage_body(payload: &[u8]) -> Vec<u8> {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let blob = j.blobs().put(payload).unwrap();
    append_vintage(&mut j, blob).unwrap();
    inline(&mut j, 1)
}

/// `n` small records, and the log's length after each of them.
fn grow(root: &Path, n: u8) -> (Journal, Vec<usize>) {
    let mut j = Journal::create(root).unwrap();
    let mut ends = Vec::new();
    for i in 0..n {
        j.append(j.head(), meta(None), &[i; 20]).unwrap();
        ends.push(
            fs::metadata(root.join("journal.provisional"))
                .unwrap()
                .len() as usize,
        );
    }
    (j, ends)
}

#[test]
fn append_ack_after_fsync() {
    use Step::{BlobNamed, BlobSynced, BlobWritten, DirectorySynced, LogSynced, RecordWritten};
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let seen = steps(&mut j);
    // The acknowledgement is what `append` returns, and by then the log's sync has returned, last of all.
    j.append(j.head(), meta(None), b"small").unwrap();
    assert_eq!(
        std::mem::take(&mut *seen.lock().unwrap()),
        [RecordWritten, LogSynced]
    );
    j.append(j.head(), meta(None), &[7; INLINE_LIMIT + 1])
        .unwrap();
    assert_eq!(
        std::mem::take(&mut *seen.lock().unwrap()),
        [
            BlobWritten,
            BlobSynced,
            BlobNamed,
            DirectorySynced,
            RecordWritten,
            LogSynced
        ]
    );
}

/// A way into the journal for a vintage's body.
type Door = fn(&mut Journal, &[u8]) -> Result<Anchor, StoreError>;

#[test]
fn cas_ref_before_fsync_refused() {
    use Step::{BlobSynced, BlobWritten, DirectorySynced, LogSynced, RecordWritten};
    let bytes = b"the bytes of a source's vintage";
    // A blob that came no further than step 1 or 2 has no name yet, and a record cannot cite it.
    for last in [BlobWritten, BlobSynced] {
        let s = Scratch::new();
        let mut j = Journal::create(&s.0).unwrap();
        killed_after(&mut j, last, |j| j.blobs().put(bytes));
        j.watch_steps(|_| ());
        let error = append_vintage(&mut j, CasRef::for_bytes(bytes)).unwrap_err();
        assert_eq!(code(&error), (506, 5, None), "{last:?}");
        assert_eq!(j.head().seq, 0, "{last:?}");
    }
    // A blob that somebody put there without a sync gets its own before the record that cites it is written.
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let blob = CasRef::for_bytes(bytes);
    fs::write(s.0.join("cas").join(blob.digest.to_string()), bytes).unwrap();
    let seen = steps(&mut j);
    append_vintage(&mut j, blob).unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        [BlobSynced, DirectorySynced, RecordWritten, LogSynced]
    );
    // It is the same for a vintage's body that is handed to `append` itself, and for one inside a coupled event.
    let doors: [Door; 2] = [
        |j, body| j.append(j.head(), as_vintage(), body),
        |j, body| {
            let log = LogId::parse("warrant").unwrap();
            let operation = Digest32::of("test.operation", b"first");
            let event = CoupledEvent::Authorization;
            j.append_coupled(j.head(), &log, operation, &event, as_vintage(), body)
                .map(|at| at.anchor)
        },
    ];
    let body = vintage_body(bytes);
    for door in doors {
        let s = Scratch::new();
        let mut j = Journal::create(&s.0).unwrap();
        assert_eq!(code(&door(&mut j, &body).unwrap_err()), (506, 5, None));
        assert_eq!(j.head().seq, 0);
        fs::write(s.0.join("cas").join(blob.digest.to_string()), bytes).unwrap();
        let seen = steps(&mut j);
        door(&mut j, &body).unwrap();
        assert_eq!(
            *seen.lock().unwrap(),
            [BlobSynced, DirectorySynced, RecordWritten, LogSynced]
        );
    }
}

/// What one interruption leaves on the disk: the log's bytes, and how much of each new file under `cas`.
type Left = (Vec<u8>, Option<usize>);

#[test]
fn durability_step_interrupts() {
    use Step::{BlobNamed, BlobSynced, BlobWritten, DirectorySynced, LogSynced, RecordWritten};
    let body = vec![9; INLINE_LIMIT + 50];
    for last in [
        BlobWritten,
        BlobSynced,
        BlobNamed,
        DirectorySynced,
        RecordWritten,
        LogSynced,
    ] {
        let live = Scratch::new();
        let mut j = Journal::create(&live.0).unwrap();
        let one = j.append(j.head(), meta(None), b"one").unwrap();
        let acknowledged = j.append(one, meta(None), &[2; INLINE_LIMIT + 1]).unwrap();
        let (log, before) = (fs::read(live.path()).unwrap(), blobs(&live.0));
        killed_after(&mut j, last, |j| j.append(acknowledged, meta(None), &body));
        drop(j);
        let (written, after) = (fs::read(live.path()).unwrap(), blobs(&live.0));

        // A kill leaves everything that was written. A power cut can also take what was not synced yet, whole or in
        // part: the new file's bytes before step 2, its names before the directory's sync, the record before step 5.
        let whole = Some(usize::MAX);
        let mut left: Vec<Left> = vec![(written.clone(), whole)];
        match last {
            BlobWritten => left.extend([None, Some(0), Some(100)].map(|n| (written.clone(), n))),
            BlobSynced | BlobNamed => left.push((written.clone(), None)),
            RecordWritten => {
                for extra in [
                    0,
                    1,
                    7,
                    20,
                    HEADER,
                    HEADER + 9,
                    written.len() - log.len() - 1,
                ] {
                    left.push((written[..log.len() + extra].to_vec(), whole));
                }
                // The file may also have its new length already, and zeros where its bytes should be.
                for extra in [0, HEADER, written.len() - log.len() - DIGEST] {
                    let mut zeros = written.clone();
                    zeros[log.len() + extra..].fill(0);
                    left.push((zeros, whole));
                }
            }
            _ => {}
        }
        for (segment, kept) in left {
            let case = format!("{last:?}, {} of the log, {kept:?}", segment.len());
            let s = Scratch::new();
            fs::create_dir(s.0.join("cas")).unwrap();
            fs::write(s.path(), &segment).unwrap();
            for (name, bytes) in &after {
                let n = if before.contains_key(name) {
                    whole
                } else {
                    kept
                };
                if let Some(n) = n {
                    fs::write(s.0.join("cas").join(name), &bytes[..n.min(bytes.len())]).unwrap();
                }
            }

            let mut j = Journal::open(&s.0).unwrap_or_else(|e| panic!("{case}: {e}"));
            // No acknowledged record is lost, nor is what it cites.
            assert_eq!(j.read(1).unwrap().unwrap().anchor, one, "{case}");
            assert_eq!(j.read(2).unwrap().unwrap().anchor, acknowledged, "{case}");
            if segment == log {
                assert_eq!(j.head(), acknowledged, "{case}");
            } else {
                assert!(matches!(last, RecordWritten | LogSynced), "{case}");
                let record = j.read(3).unwrap().unwrap();
                assert_eq!(record.prev, acknowledged.head, "{case}");
                match record.entry {
                    // The whole record had reached the disk, and with it the right to be read back.
                    Entry::Data {
                        body: Body::Cas(blob),
                        ..
                    } => {
                        assert_eq!(segment, written, "{case}");
                        assert_eq!(j.blobs().read(blob).unwrap(), body, "{case}");
                    }
                    Entry::RecoveredTail { discarded_bytes } => assert_eq!(
                        discarded_bytes,
                        (segment.len() - log.len()) as u64,
                        "{case}"
                    ),
                    other => panic!("{case}: {other:?}"),
                }
            }
            // The journal goes on from there, over whatever the interrupted commit left behind.
            let head = j.append(j.head(), meta(None), &body).unwrap();
            drop(j);
            Journal::verify_snapshot(&s.0, head).unwrap_or_else(|e| panic!("{case}: {e}"));
        }
    }
}

/// A step log that a watcher fills, and what it holds since the last look.
#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<Step>>>);
impl Seen {
    fn watcher(&self) -> impl FnMut(Step) + Send + use<> {
        let log = Arc::clone(&self.0);
        move |step| log.lock().unwrap().push(step)
    }
    fn take(&self) -> Vec<Step> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

#[test]
fn every_name_and_every_file_beside_the_log_is_synced() {
    use Step::{
        BlobNamed, BlobSynced, BlobWritten, DirectorySynced, FileSynced, FolderSynced, LogSynced,
        RecordWritten,
    };
    let (s, seen) = (Scratch::new(), Seen::default());
    let mut j = Journal::watched(&s.0, true, seen.watcher()).unwrap();
    // One sync of the folder covers the names of the log and of the blob store.
    assert_eq!(seen.take(), [FolderSynced, LogSynced]);
    j.append(j.head(), meta(None), &[7; INLINE_LIMIT + 1])
        .unwrap();
    seen.take();
    j.publish_checkpoint(None).unwrap();
    assert_eq!(seen.take(), [FileSynced, FolderSynced]);
    let copy = Scratch::new();
    j.backup_to(&copy.0).unwrap();
    assert_eq!(
        seen.take(),
        [
            FolderSynced,
            FileSynced,
            BlobWritten,
            BlobSynced,
            BlobNamed,
            DirectorySynced,
            FolderSynced
        ]
    );
    drop(j);

    // The writer before this one may have failed to sync its last record, so its bytes are written again first.
    let log = fs::read(s.path()).unwrap();
    let j = Journal::watched(&s.0, false, seen.watcher()).unwrap();
    assert_eq!(seen.take(), [FolderSynced, RecordWritten, LogSynced]);
    drop(j);
    assert_eq!(fs::read(s.path()).unwrap(), log);

    // A torn tail: the intent, the cut, the record of it, and the end of the intent, each durable before the next.
    fs::write(s.path(), [&log[..], b"FRL1"].concat()).unwrap();
    let repair = [
        FolderSynced,
        FileSynced,
        FolderSynced,
        LogSynced,
        RecordWritten,
        LogSynced,
        FolderSynced,
    ];
    let intent = Arc::new(Mutex::new(Vec::new()));
    let (kept, root) = (Arc::clone(&intent), s.0.clone());
    let mut told = seen.watcher();
    drop(
        Journal::watched(&s.0, false, move |step| {
            told(step);
            if let Ok(bytes) = fs::read(root.join("tail-repair")) {
                *kept.lock().unwrap() = bytes;
            }
        })
        .unwrap(),
    );
    assert_eq!(seen.take(), repair);
    // The recovery's record had reached the log and the intent still stood: the record is settled before the intent goes.
    let intent = intent.lock().unwrap().clone();
    assert!(!intent.is_empty());
    fs::write(s.0.join("tail-repair"), intent).unwrap();
    let j = Journal::watched(&s.0, false, seen.watcher()).unwrap();
    assert_eq!(
        seen.take(),
        [FolderSynced, RecordWritten, LogSynced, FolderSynced]
    );
    assert_eq!(j.head().seq, 2);
}

#[test]
fn only_one_place_syncs() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut read = 0;
    for entry in fs::read_dir(sources).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let syncs = text.contains("sync_all") || text.contains("sync_data");
        assert_eq!(syncs, path.ends_with("steps.rs"), "{}", path.display());
        read += 1;
    }
    assert!(read > 15, "{read} source files");
}

#[test]
fn a_tail_that_was_never_written_is_recovered_and_no_other() {
    let s = Scratch::new();
    let (j, ends) = grow(&s.0, 3);
    drop(j);
    let honest = fs::read(s.path()).unwrap();
    let recovers = |segment: &[u8], from: usize, what: &str| {
        fs::write(s.path(), segment).unwrap();
        let mut j = Journal::open(&s.0).unwrap_or_else(|e| panic!("{what}: {e}"));
        let event = j.read(j.head().seq).unwrap().unwrap().entry;
        let discarded_bytes = (segment.len() - from) as u64;
        assert_eq!(event, Entry::RecoveredTail { discarded_bytes }, "{what}");
    };
    let zeros = |n: usize| [&honest[..], &vec![0; n]].concat();
    // The file had grown and the bytes were lost: all of them, or all behind some block of the frame.
    for n in [1, 3, HEADER, HEADER + 1, 5000] {
        recovers(&zeros(n), ends[2], "zeros");
    }
    let whole = ends[2] - ends[1];
    for kept in [
        1,
        5,
        9,
        14,
        HEADER - 1,
        HEADER,
        HEADER + 30,
        whole - DIGEST,
        whole - 9,
    ] {
        let mut tail = honest.clone();
        tail[ends[1] + kept..].fill(0);
        recovers(&tail, ends[1], "the beginning of a frame, then zeros");
    }
    // Anything else in a complete frame may be damage to a record that somebody was told is safe. It stays as it is.
    let still_refused = |segment: Vec<u8>, what: &str| {
        fs::write(s.path(), &segment).unwrap();
        assert_eq!(code(&refused(&s.0)), mid_log(), "{what}");
        assert!(
            fs::read(s.path()).unwrap() == segment,
            "{what}: the log changed"
        );
    };
    let last = ends[2] - 1;
    for (at, what) in [
        (last, "the last byte of the last digest"),
        (last - DIGEST, "the last byte of the last body"),
    ] {
        let mut damaged = honest.clone();
        damaged[at] ^= 1;
        still_refused(damaged, what);
    }
    let mut middle = honest.clone();
    middle[ends[1] + HEADER + 60..ends[2] - DIGEST].fill(0);
    still_refused(middle, "zeros in the middle of a frame");
    let mut earlier = honest.clone();
    earlier[ends[1] - DIGEST..ends[1]].fill(0);
    still_refused(earlier, "zeros for the digest of an earlier record");
    still_refused([zeros(100), vec![1]].concat(), "zeros and then a byte");
    let longest = HEADER + 8 * 1024 * 1024 + DIGEST;
    still_refused(zeros(longest + 1), "more zeros than a frame can have");
}

/// Zeros from the start of a frame to the end of the log look the same whether one record never arrived there or several
/// stood there that somebody was told are safe. Without a checkpoint the log says how many bytes it let go, and no more.
/// With one it refuses and stays as it is.
#[test]
fn only_a_checkpoint_tells_zeros_over_whole_records_from_an_unfinished_one() {
    for published in [false, true] {
        let s = Scratch::new();
        let (mut j, ends) = grow(&s.0, 5);
        if published {
            j.publish_checkpoint(None).unwrap();
        }
        drop(j);
        let mut damaged = fs::read(s.path()).unwrap();
        damaged[ends[2]..].fill(0);
        fs::write(s.path(), &damaged).unwrap();
        if published {
            let (number, exit, _) = code(&refused(&s.0));
            assert_eq!((number, exit), (505, 8));
            assert!(fs::read(s.path()).unwrap() == damaged, "the log changed");
        } else {
            let mut j = Journal::open(&s.0).unwrap();
            let event = j.read(j.head().seq).unwrap().unwrap().entry;
            let discarded_bytes = (ends[4] - ends[2]) as u64;
            assert_eq!(event, Entry::RecoveredTail { discarded_bytes });
            assert_eq!(j.head().seq, 4);
        }
    }
}

#[test]
fn a_copy_does_not_go_where_a_checkpoint_stands() {
    let (live, dest) = (Scratch::new(), Scratch::new());
    let (mut j, _) = grow(&live.0, 2);
    let (mut other, _) = grow(&dest.0, 5);
    other.publish_checkpoint(None).unwrap();
    drop(other);
    fs::remove_file(dest.path()).unwrap();
    // A journal that was restored here would refuse to open, or open under a promise that was made for another.
    let error = j.backup_to(&dest.0).unwrap_err();
    assert!(matches!(error, StoreError::Invalid(_)), "{error}");
    assert!(!dest.path().exists());
    fs::remove_file(dest.0.join("checkpoint.provisional")).unwrap();
    let head = j.backup_to(&dest.0).unwrap();
    assert_eq!(Journal::open(&dest.0).unwrap().head(), head);
}

#[test]
fn a_read_verifies_what_a_small_record_cites() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let bytes = b"16.2 million barrels a day";
    let blob = j.blobs().put(bytes).unwrap();
    append_vintage(&mut j, blob).unwrap();
    let path = s.0.join("cas").join(blob.digest.to_string());
    fs::write(&path, b"16.3 million barrels a day").unwrap();
    assert_eq!(code(&j.read(1).unwrap_err()), (505, 8, None));
    fs::remove_file(&path).unwrap();
    let error = j.read(1).unwrap_err();
    assert_eq!(code(&error), (506, 5, None));
    assert!(error.to_string().contains(&blob.digest.to_string()));
    fs::write(&path, bytes).unwrap();
    assert_eq!(j.read(1).unwrap().unwrap().anchor, j.head());

    // A consistent cut is a promise about the same bytes, here behind a vintage inside a coupled event.
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    j.blobs().put(bytes).unwrap();
    let log = LogId::parse("warrant").unwrap();
    let head = j
        .append_coupled(
            j.head(),
            &log,
            Digest32::of("test.operation", b"first"),
            &CoupledEvent::Authorization,
            as_vintage(),
            &vintage_body(bytes),
        )
        .unwrap()
        .anchor;
    ConsistentCutWitness::capture([(log.clone(), head, &mut j)]).unwrap();
    fs::remove_file(s.0.join("cas").join(blob.digest.to_string())).unwrap();
    let error = ConsistentCutWitness::capture([(log, head, &mut j)]).unwrap_err();
    assert_eq!(code(&error), (506, 5, None));
}

#[test]
fn a_sweep_takes_interrupted_puts_and_nothing_else() {
    use Step::{BlobNamed, BlobWritten, DirectorySynced, LogSynced, RecordWritten};
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let Metadata { stamp, rights, .. } = meta(None);
    let sweep = |j: &mut Journal| j.sweep_blobs(stamp.clone(), rights.clone()).unwrap();
    // One blob is a record's own body, one is cited by a vintage, one by a vintage inside a coupled event.
    j.append(j.head(), meta(None), &[1; INLINE_LIMIT + 1])
        .unwrap();
    let cited = j.blobs().put(b"a vintage").unwrap();
    append_vintage(&mut j, cited).unwrap();
    let wrapped = vintage_body(b"another vintage");
    j.blobs().put(b"another vintage").unwrap();
    j.append_coupled(
        j.head(),
        &LogId::parse("warrant").unwrap(),
        Digest32::of("test.operation", b"first"),
        &CoupledEvent::Authorization,
        as_vintage(),
        &wrapped,
    )
    .unwrap();
    let (head, reached) = (j.head(), blobs(&s.0));
    assert_eq!(reached.len(), 3);
    let clean = sweep(&mut j);
    assert_eq!((clean.files, clean.bytes), (0, 0));
    assert!(clean.unreferenced.is_empty());
    assert_eq!(j.head(), head, "a sweep without a find leaves no record");

    // Two puts end before their blob has a name, one commit ends between its blob's name and its record.
    let lost = [5; 700];
    for bytes in [&lost[..], b"short"] {
        killed_after(&mut j, BlobWritten, |j| j.blobs().put(bytes));
    }
    killed_after(&mut j, BlobNamed, |j| j.blobs().put(b"no record names me"));
    let orphan = CasRef::for_bytes(b"no record names me").digest;
    // A put of another process still holds its file.
    let busy = s.0.join("cas").join(".pending-1-0");
    let writer = fs::File::create(&busy).unwrap();
    writer.try_lock().unwrap();
    // The third interrupted put had linked its file already, and that file is a second name of the same bytes.
    let seen = steps(&mut j);
    let found = sweep(&mut j);
    assert_eq!((found.files, found.bytes), (3, 700 + 5 + 18));
    assert_eq!(found.unreferenced, [orphan]);
    assert_eq!(
        *seen.lock().unwrap(),
        [RecordWritten, LogSynced, DirectorySynced]
    );
    let mut left = blobs(&s.0);
    assert!(left.remove(".pending-1-0").is_some());
    assert_eq!(
        left.remove(&orphan.to_string()).unwrap(),
        b"no record names me"
    );
    assert_eq!(left, reached);

    // The record says how much, and names no file of this machine.
    let counts: Vec<u8> = [3_u64, 723, 1]
        .iter()
        .flat_map(|n| [&[8][..], &n.to_le_bytes()].concat())
        .collect();
    assert_eq!(inline(&mut j, 4), counts);
    assert_eq!(j.head().seq, 4);
    // Once the writer is gone, its file goes with the next sweep.
    drop(writer);
    assert_eq!(sweep(&mut j).files, 1);
    assert!(!busy.exists());
    let head = j.head();
    drop(j);
    Journal::verify_snapshot(&s.0, head).unwrap();
}

#[test]
fn a_sweep_does_not_break_a_consistent_cut() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let log = LogId::parse("warrant").unwrap();
    let operation = Digest32::of("test.operation", b"first");
    let event = CoupledEvent::Authorization;
    j.append_coupled(j.head(), &log, operation, &event, meta(None), b"granted")
        .unwrap();
    killed_after(&mut j, Step::BlobWritten, |j| j.blobs().put(b"lost"));
    let Metadata { stamp, rights, .. } = meta(None);
    assert_eq!(j.sweep_blobs(stamp, rights).unwrap().files, 1);
    let head = j.head();
    assert_eq!(head.seq, 2);
    ConsistentCutWitness::capture([(log.clone(), head, &mut j)]).unwrap();
    // Its schema is no cloak for anything else.
    let disguised = Metadata {
        schema: SchemaId::parse(SWEEP_SCHEMA).unwrap(),
        ..meta(None)
    };
    let head = j.append(head, disguised, b"an effect").unwrap();
    let error = ConsistentCutWitness::capture([(log, head, &mut j)]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(902), "{error}");
}

#[test]
fn flipped_record_byte_505() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let body = b"the exact bytes of this body";
    let anchor = j.append(j.head(), meta(None), body).unwrap();
    let honest = fs::read(s.path()).unwrap();
    let at = honest
        .windows(body.len())
        .position(|part| part == body)
        .expect("the body lies inline in the log");
    let mut damaged = honest.clone();
    damaged[at + 4] ^= 1;
    fs::write(s.path(), damaged).unwrap();
    // A read that finds one changed byte is told apart from a log that will not open.
    assert_eq!(code(&j.read(1).unwrap_err()), (505, 8, None));
    fs::write(s.path(), honest).unwrap();
    assert_eq!(j.read(1).unwrap().unwrap().anchor, anchor);
    assert_eq!(inline(&mut j, 1), body);
}

#[test]
fn flipped_blob_byte_505_and_missing_blob_506_name_the_digest() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let body = vec![3; INLINE_LIMIT + 9];
    j.append(j.head(), meta(None), &body).unwrap();
    let digest = CasRef::for_bytes(&body).digest.to_string();
    let path = s.0.join("cas").join(&digest);
    let mut damaged = body.clone();
    damaged[INLINE_LIMIT] ^= 1;
    fs::write(&path, damaged).unwrap();
    let error = j.read(1).unwrap_err();
    assert_eq!(code(&error), (505, 8, None));
    assert!(error.to_string().contains(&digest), "{error}");
    fs::remove_file(&path).unwrap();
    let error = j.read(1).unwrap_err();
    assert_eq!(code(&error), (506, 5, None));
    assert!(error.to_string().contains(&digest), "{error}");
}

#[test]
fn anchor_moved_502() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let read = j.append(j.head(), meta(None), b"one").unwrap();
    let head = j.append(read, meta(None), b"two").unwrap();
    let error = j.append(read, meta(None), b"three").unwrap_err();
    assert_eq!(code(&error), (502, 6, None));
    assert_eq!(j.head(), head);
}

#[test]
fn mid_log_corruption_refuses_open() {
    let s = Scratch::new();
    let (j, ends) = grow(&s.0, 5);
    drop(j);
    let honest = fs::read(s.path()).unwrap();
    // The last byte of the body and the first of the digest behind it, in every record that has a successor.
    for end in &ends[..4] {
        for at in [end - DIGEST - 1, end - DIGEST] {
            let mut damaged = honest.clone();
            damaged[at] ^= 1;
            fs::write(s.path(), &damaged).unwrap();
            assert_eq!(code(&refused(&s.0)), mid_log(), "byte {at}");
            assert_eq!(fs::read(s.path()).unwrap(), damaged, "byte {at}");
        }
    }
    fs::write(s.path(), honest).unwrap();
    assert_eq!(Journal::open(&s.0).unwrap().head().seq, 5);
}

#[test]
fn a_torn_record_that_holds_another_journals_frames_is_recovered() {
    let other = Scratch::new();
    drop(grow(&other.0, 5));
    // Five complete frames, the later ones with higher sequences than this journal's next.
    let frames = fs::read(other.path()).unwrap();
    assert!(frames.len() <= INLINE_LIMIT);
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let one = j.append(j.head(), meta(None), b"one").unwrap();
    let start = fs::metadata(s.path()).unwrap().len() as usize;
    j.append(one, meta(None), &frames).unwrap();
    drop(j);
    let log = fs::read(s.path()).unwrap();
    for end in [log.len() - 1, log.len() - DIGEST, log.len() - DIGEST - 1] {
        fs::write(s.path(), &log[..end]).unwrap();
        let mut j = Journal::open(&s.0).unwrap_or_else(|e| panic!("cut at {end}: {e}"));
        let event = j.read(2).unwrap().unwrap();
        assert_eq!(event.prev, one.head);
        assert_eq!(
            event.entry,
            Entry::RecoveredTail {
                discarded_bytes: (end - start) as u64
            }
        );
    }
    // Under a false length the same frames could be this journal's own later records, so nothing is truncated.
    let mut lying = log[..log.len() - 1].to_vec();
    let len = u32::from_le_bytes(lying[start + 4..start + 8].try_into().unwrap()) + 40;
    lying[start + 4..start + 8].copy_from_slice(&len.to_le_bytes());
    lying[start + 8..start + 12].copy_from_slice(&(!len).to_le_bytes());
    lying[start + 12..start + HEADER]
        .copy_from_slice(Digest32::of("forl.frame-length.v1", &len.to_le_bytes()).as_bytes());
    fs::write(s.path(), &lying).unwrap();
    assert_eq!(code(&refused(&s.0)), mid_log());
    assert_eq!(fs::read(s.path()).unwrap(), lying);
}

#[test]
fn pre_checkpoint_corruption_refuses_open() {
    let s = Scratch::new();
    let (mut j, ends) = grow(&s.0, 4);
    j.publish_checkpoint(None).unwrap();
    j.append(j.head(), meta(None), b"after it").unwrap();
    drop(j);
    let honest = fs::read(s.path()).unwrap();
    let mut damaged = honest.clone();
    damaged[ends[1] - DIGEST - 1] ^= 1;
    fs::write(s.path(), &damaged).unwrap();
    assert_eq!(code(&refused(&s.0)), mid_log());
    assert_eq!(fs::read(s.path()).unwrap(), damaged);
    fs::write(s.path(), honest).unwrap();
    assert_eq!(Journal::open(&s.0).unwrap().head().seq, 5);
}

/// Puts `checkpoint` where a journal publishes its own.
fn plant(root: &Path, checkpoint: &Checkpoint) {
    let mut bytes = checkpoint.encode();
    let digest = Digest32::of("forl.checkpoint-file.v1", &bytes);
    bytes.extend(digest.as_bytes());
    fs::write(root.join("checkpoint.provisional"), bytes).unwrap();
}

#[test]
fn checkpoint_binding_mismatch_refuses_open() {
    let s = Scratch::new();
    let (mut j, ends) = grow(&s.0, 4);
    let mut live = MemIndex::default();
    j.publish(&mut live).unwrap();
    let projection = live.digest();
    let published = j.publish_checkpoint(Some(projection)).unwrap();
    assert_eq!((published.seq, published.projection), (4, Some(projection)));
    drop(j);
    let honest = fs::read(s.path()).unwrap();
    let still_refused = |segment: &[u8], what: &str| {
        fs::write(s.path(), segment).unwrap();
        assert_eq!(code(&refused(&s.0)), (505, 8, None), "{what}");
        assert_eq!(fs::read(s.path()).unwrap(), segment, "{what}: truncated");
        assert!(!s.0.join("tail-repair").exists(), "{what}: a repair began");
    };

    // A log cut between two records is a valid chain, and one cut inside a record looks like a torn tail. Both lost
    // acknowledged records, and only the checkpoint can tell.
    still_refused(&honest[..ends[2]], "the last record is gone");
    still_refused(&honest[..ends[2] + 9], "the last record is torn");
    still_refused(&[], "everything is gone");
    let other = Scratch::new();
    let mut k = Journal::create(&other.0).unwrap();
    for i in 0..5 {
        k.append(k.head(), meta(None), &[i + 50; 20]).unwrap();
    }
    drop(k);
    still_refused(&fs::read(other.path()).unwrap(), "another journal's log");

    let wrong = Digest32::from_bytes([1; 32]);
    for (planted, what) in [
        (
            Checkpoint {
                head: wrong,
                ..published.clone()
            },
            "a false head",
        ),
        (
            Checkpoint {
                mmr_root: wrong,
                ..published.clone()
            },
            "a false root",
        ),
        (
            Checkpoint {
                seq: 3,
                ..published.clone()
            },
            "a false sequence",
        ),
        (
            Checkpoint {
                seq: u64::MAX,
                ..published.clone()
            },
            "a sequence out of reach",
        ),
    ] {
        plant(&s.0, &planted);
        still_refused(&honest, what);
    }
    // A checkpoint file with any byte changed is not taken for the absence of one.
    plant(&s.0, &published);
    let path = s.0.join("checkpoint.provisional");
    let file = fs::read(&path).unwrap();
    for at in 0..file.len() {
        let mut damaged = file.clone();
        damaged[at] ^= 1;
        fs::write(&path, damaged).unwrap();
        still_refused(&honest, &format!("byte {at} of the checkpoint"));
    }

    // The honest one opens, also behind a torn tail that no checkpoint vouches for, and moves with the head.
    fs::write(&path, file).unwrap();
    fs::write(s.path(), [&honest[..], b"FRL1"].concat()).unwrap();
    let mut j = Journal::open(&s.0).unwrap();
    assert_eq!(j.published_checkpoint().unwrap(), Some(published));
    assert_eq!(j.head().seq, 5);
    let next = j.publish_checkpoint(None).unwrap();
    assert_eq!((next.seq, next.head), (5, j.head().head));
    drop(j);
    let j = Journal::open(&s.0).unwrap();
    assert_eq!(j.published_checkpoint().unwrap(), Some(next));
}

#[test]
fn backup_restore_rehash() {
    let live = Scratch::new();
    let mut j = Journal::create(&live.0).unwrap();
    // One blob is a record's own body, one is cited by a vintage, one by a vintage inside a coupled event.
    let own = vec![1; INLINE_LIMIT + 1];
    let cited = b"16.2 million barrels a day".to_vec();
    let nested = b"15.9 million barrels a day".to_vec();
    j.append(j.head(), meta(None), &own).unwrap();
    let blob = j.blobs().put(&cited).unwrap();
    append_vintage(&mut j, blob).unwrap();
    let inner = vintage_body(&nested);
    j.blobs().put(&nested).unwrap();
    let head = j
        .append_coupled(
            j.head(),
            &LogId::parse("warrant").unwrap(),
            Digest32::of("test.operation", b"first"),
            &CoupledEvent::Authorization,
            as_vintage(),
            &inner,
        )
        .unwrap()
        .anchor;
    let orphan = j.blobs().put(b"cited by nothing").unwrap();

    let (backup, restored) = (Scratch::new(), Scratch::new());
    assert_eq!(j.backup_to(&backup.0).unwrap(), head);
    Journal::restore_verified(&backup.0, head, &restored.0).unwrap();
    let mut reachable = blobs(&live.0);
    assert!(reachable.remove(&orphan.digest.to_string()).is_some());
    assert_eq!(reachable.len(), 3);
    for copy in [&backup, &restored] {
        assert_eq!(
            fs::read(copy.path()).unwrap(),
            fs::read(live.path()).unwrap()
        );
        assert_eq!(blobs(&copy.0), reachable);
        for (name, bytes) in blobs(&copy.0) {
            assert_eq!(CasRef::for_bytes(&bytes).digest.to_string(), name);
        }
    }
    let mut copy = Journal::open(&restored.0).unwrap();
    let at = inline(&mut copy, 2);
    let payload = Vintage::decode(&at).unwrap().payload;
    assert_eq!(copy.blobs().read(payload).unwrap(), cited);

    // A copy that lacks a cited blob, or holds a damaged one, does not verify, and none is made from such a journal.
    for bytes in [&cited, &nested] {
        let name = CasRef::for_bytes(bytes).digest.to_string();
        for (root, original) in [(&backup.0, false), (&live.0, true)] {
            let path = root.join("cas").join(&name);
            for (damage, wanted) in [(Some(b"other bytes"), 505), (None, 506)] {
                match damage {
                    Some(other) => fs::write(&path, other).unwrap(),
                    None => fs::remove_file(&path).unwrap(),
                }
                let error = if original {
                    let dest = Scratch::new();
                    let error = j.backup_to(&dest.0).unwrap_err();
                    assert!(!dest.path().exists());
                    error
                } else {
                    Journal::verify_snapshot(root, head).unwrap_err()
                };
                assert_eq!(error.refusal_code(), Some(wanted), "{error}");
            }
            fs::write(&path, bytes).unwrap();
        }
    }
    Journal::verify_snapshot(&backup.0, head).unwrap();
}

#[test]
fn a_secret_never_reaches_the_store() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let armour = |label: &str| format!("notes\n-----BEGIN {label}-----\nMIIB\n").into_bytes();
    let mut secrets: Vec<Vec<u8>> = [
        "PRIVATE KEY",
        "RSA PRIVATE KEY",
        "EC PRIVATE KEY",
        "OPENSSH PRIVATE KEY",
        "ENCRYPTED PRIVATE KEY",
        "PGP PRIVATE KEY BLOCK",
    ]
    .map(armour)
    .into();
    secrets.push(b"forl.secret.arena-root".to_vec());
    for secret in secrets {
        let text = String::from_utf8_lossy(&secret).into_owned();
        assert!(contains_secret_marker(&secret), "{text}");
        assert!(
            matches!(j.blobs().put(&secret), Err(CasError::Secret)),
            "{text}"
        );
        assert!(j.append(j.head(), meta(None), &secret).is_err(), "{text}");
        let large = [vec![b' '; INLINE_LIMIT], secret].concat();
        assert!(j.append(j.head(), meta(None), &large).is_err(), "{text}");
    }
    // It gets in as little by the name of a schema as by a body.
    let named = Metadata {
        schema: SchemaId::parse("forl.secret.arena-root").unwrap(),
        ..meta(None)
    };
    assert!(j.append(j.head(), named, b"an honest body").is_err());
    assert_eq!(j.head().seq, 0);
    assert_eq!(fs::read(s.path()).unwrap(), b"");
    assert!(blobs(&s.0).is_empty());
    // What only looks like one is stored.
    for honest in [
        armour("CERTIFICATE"),
        armour("PUBLIC KEY"),
        b"-----BEGIN CERTIFICATE-----\nPRIVATE KEY".to_vec(),
        b"no PRIVATE KEY belongs into a record, says forl.store".to_vec(),
        b"-----BEGIN ".to_vec(),
    ] {
        assert!(!contains_secret_marker(&honest));
        j.append(j.head(), meta(None), &honest).unwrap();
        j.blobs().put(&honest).unwrap();
    }
}

fn ruled() -> OwnerRulingsRows {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let RegistryLoad::Loaded(loaded) =
        load_registry::<OwnerRulings>(&dir, installed_phase(&dir).unwrap()).unwrap()
    else {
        panic!("owner_rulings.toml is a WK0 registry");
    };
    let mut rows = loaded.rows;
    for id in REGISTRY_LOCK_RULINGS {
        let row = rows.rulings.get_mut(id).unwrap();
        row.status = RulingStatus::Ruled;
        row.adr = Some("ADR-017".to_owned());
    }
    rows
}

/// A journal whose lock holds a frozen schema and one migration, and the blob that this migration cites.
fn migrated(root: &Path) -> (Journal, CasRef) {
    let mut j = Journal::create(root).unwrap();
    let domain = SchemaId::parse("forl.fixture.widget").unwrap();
    let Metadata { stamp, rights, .. } = meta(None);
    let layout = |v: &str| Digest32::of_content(v.as_bytes());
    j.declare_schema(
        j.head(),
        &domain,
        layout("v1"),
        None,
        stamp.clone(),
        rights.clone(),
    )
    .unwrap();
    j.freeze_schema(j.head(), &domain, &ruled(), stamp.clone(), rights.clone())
        .unwrap();
    let record = j.blobs().put(b"v2 adds the unit").unwrap();
    j.declare_schema(j.head(), &domain, layout("v2"), Some(record), stamp, rights)
        .unwrap();
    (j, record)
}

#[test]
fn a_backup_holds_the_record_of_a_migration() {
    let (live, backup) = (Scratch::new(), Scratch::new());
    let (mut j, record) = migrated(&live.0);
    let head = j.backup_to(&backup.0).unwrap();
    let copy = Journal::open(&backup.0).unwrap();
    assert_eq!(copy.blobs().read(record).unwrap(), b"v2 adds the unit");
    drop(copy);
    fs::remove_file(backup.0.join("cas").join(record.digest.to_string())).unwrap();
    let error = Journal::verify_snapshot(&backup.0, head).unwrap_err();
    assert_eq!(code(&error), (506, 5, None));
}

/// Whether `bytes` are exactly the fields that `row` names, each of its kind.
fn holds(row: &RecordSchema, bytes: &[u8]) -> bool {
    let mut d = Decoder::new(row.id, bytes);
    row.fields.iter().all(|(_, kind)| {
        d.field().is_ok_and(|field| match kind {
            FieldKind::U32 => field.len() == 4,
            FieldKind::U64 => field.len() == 8,
            FieldKind::Digest => field.len() == 32,
            FieldKind::Text => !field.is_empty() && std::str::from_utf8(field).is_ok(),
            FieldKind::Bytes => true,
        })
    }) && d.finish().is_ok()
}

#[test]
fn taint_lint() {
    // The rows are what the codecs write, so the lint reads the names of fields that exist.
    let (a, b, c) = (Scratch::new(), Scratch::new(), Scratch::new());
    let mut j = Journal::create(&a.0).unwrap();
    let mut ends = vec![0];
    let mut end = || ends.push(fs::metadata(a.path()).unwrap().len() as usize);
    j.append(j.head(), meta(None), b"one").unwrap();
    end();
    j.append(j.head(), meta(Some(1)), b"corrected").unwrap();
    end();
    j.append(j.head(), meta(Some(1)), &[1; INLINE_LIMIT + 1])
        .unwrap();
    end();
    let blob = j.blobs().put(b"a vintage").unwrap();
    append_vintage(&mut j, blob).unwrap();
    end();
    let mut samples = vec![("forl.store.vintage.v1", "", inline(&mut j, 4))];
    drop(j);
    let torn = [&fs::read(a.path()).unwrap()[..], b"FRL1"].concat();
    fs::write(a.path(), torn).unwrap();
    drop(Journal::open(&a.0).unwrap());
    end();
    let log = fs::read(a.path()).unwrap();
    for (i, variant) in [(2, "inline data"), (3, "data"), (5, "recovered tail")] {
        let record = log[ends[i - 1] + HEADER..ends[i] - DIGEST].to_vec();
        samples.push(("forl.log.v1", variant, record));
    }
    let (mut j, _) = migrated(&b.0);
    samples.push((MIGRATION_SCHEMA, "freeze", inline(&mut j, 2)));
    samples.push((MIGRATION_SCHEMA, "migrate", inline(&mut j, 3)));

    killed_after(&mut j, Step::BlobWritten, |j| j.blobs().put(b"lost"));
    let Metadata { stamp, rights, .. } = meta(None);
    j.sweep_blobs(stamp, rights).unwrap();
    samples.push((SWEEP_SCHEMA, "", inline(&mut j, 4)));

    let mut j = Journal::create(&c.0).unwrap();
    let (log, operation) = (
        LogId::parse("warrant").unwrap(),
        Digest32::of("test", b"op"),
    );
    let mut coupled = |event: &CoupledEvent| {
        j.append_coupled(j.head(), &log, operation, event, meta(None), b"body")
            .unwrap()
    };
    let effect = CoupledEvent::Effect {
        authorization: coupled(&CoupledEvent::Authorization),
        reservation: coupled(&CoupledEvent::Reservation),
        token_spend: coupled(&CoupledEvent::TokenSpend),
    };
    let last = coupled(&effect).anchor;
    let event = inline(&mut j, 4);
    let cut = ConsistentCutWitness::capture([(log, last, &mut j)]).unwrap();
    let checkpoint = Checkpoint {
        signature: Some("signature reference".to_owned()),
        ..j.checkpoint(Some(operation))
    };
    let header = j.segment_header().encode();
    for row in RECORD_SCHEMAS {
        let sample = samples
            .iter()
            .find(|(id, variant, _)| (*id, *variant) == (row.id, row.variant))
            .map(|(_, _, bytes)| bytes.clone())
            .unwrap_or_else(|| match (row.id, row.variant) {
                (_, "effect") => event.clone(),
                (id, _) if id == forl_store::CHECKPOINT_DOMAIN => checkpoint.encode(),
                (id, _) if id == forl_store::SEGMENT_HEADER_DOMAIN => header.clone(),
                _ => cut.encode(),
            });
        assert!(holds(row, &sample), "{} {}", row.id, row.variant);
        assert_eq!(forbidden_field(row), None, "{} {}", row.id, row.variant);
        // One field more or less would be noticed.
        let mut longer = sample.clone();
        longer.push(0);
        assert!(!holds(row, &longer), "{} {}", row.id, row.variant);
    }

    // Planted fields fail, each under its own invariant.
    for (name, kind, invariant) in [
        ("seed_root", FieldKind::Digest, "INV-STORE-03"),
        ("signing_key", FieldKind::Bytes, "INV-STORE-03"),
        ("wall_time", FieldKind::U64, "INV-STORE-04"),
        ("trace_fingerprint", FieldKind::Digest, "INV-STORE-04"),
        ("worker_id", FieldKind::U32, "INV-STORE-04"),
    ] {
        let planted: &'static [(&'static str, FieldKind)] =
            Box::leak(Box::new([("seq", FieldKind::U64), (name, kind)]));
        let row = RecordSchema {
            id: "forl.fixture.v1",
            variant: "",
            fields: planted,
        };
        assert_eq!(forbidden_field(&row), Some((name, invariant)));
    }
}

#[test]
fn decode_refusals_relayed() {
    let s = Scratch::new();
    drop(grow(&s.0, 1));
    let log = fs::read(s.path()).unwrap();
    // The same record with one field more, framed and hashed as a writer that knows this field would do it.
    let mut record = log[HEADER..log.len() - DIGEST].to_vec();
    record.extend([1, 7]);
    let len = record.len() as u32;
    let mut frame = b"FRL1".to_vec();
    frame.extend(len.to_le_bytes());
    frame.extend((!len).to_le_bytes());
    frame.extend(Digest32::of("forl.frame-length.v1", &len.to_le_bytes()).as_bytes());
    frame.extend(&record);
    frame.extend(Digest32::of("forl.log.v1", &record).as_bytes());
    fs::write(s.path(), &frame).unwrap();
    let error = refused(&s.0);
    let decoding = Some("canonical_decode_rejected".to_owned());
    assert_eq!(code(&error), (902, 5, decoding));
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(refusal.raised_by(), "forl-types");
    assert_eq!(fs::read(s.path()).unwrap(), frame);
    fs::write(s.path(), log).unwrap();
    assert_eq!(Journal::open(&s.0).unwrap().head().seq, 1);
}

#[test]
fn no_update_path() {
    // Whatever a journal is asked to do, the bytes that it already holds stay as they are (INV-STORE-01).
    let s = Scratch::new();
    let (mut j, _) = migrated(&s.0);
    let mut held = fs::read(s.path()).unwrap();
    let mut unchanged = |what: &str| {
        let now = fs::read(s.path()).unwrap();
        assert!(now.starts_with(&held), "{what} rewrote the log");
        held = now;
    };
    j.append(j.head(), meta(None), b"a record").unwrap();
    unchanged("append");
    let corrected = j.head().seq;
    j.append(j.head(), meta(Some(corrected)), b"its correction")
        .unwrap();
    unchanged("a correction");
    assert_eq!(inline(&mut j, corrected), b"a record");
    let blob = j.blobs().put(b"a vintage").unwrap();
    append_vintage(&mut j, blob).unwrap();
    unchanged("append_vintage");
    j.append_coupled(
        j.head(),
        &LogId::parse("warrant").unwrap(),
        Digest32::of("test", b"op"),
        &CoupledEvent::Reservation,
        meta(None),
        b"reserved",
    )
    .unwrap();
    unchanged("append_coupled");
    j.publish(&mut MemIndex::default()).unwrap();
    j.publish_checkpoint(None).unwrap();
    unchanged("publishing");
    j.backup_to(&Scratch::new().0).unwrap();
    unchanged("a backup");
    killed_after(&mut j, Step::BlobWritten, |j| j.blobs().put(b"lost"));
    j.watch_steps(|_| ());
    let Metadata { stamp, rights, .. } = meta(None);
    j.sweep_blobs(stamp, rights).unwrap();
    unchanged("a sweep");
    drop(j);
    drop(Journal::open(&s.0).unwrap());
    unchanged("reopening");
}

/// SplitMix64: enough for a test, and the same on every machine.
struct Draw(u64);
impl Draw {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

#[test]
fn chain_property() {
    const JOURNALS: usize = 100;
    const RECORDS: usize = 100;
    const WORKERS: usize = 10;
    // Every prefix of a journal is an append sequence of its own: 100 random journals of 100 records hold 10,000.
    std::thread::scope(|scope| {
        for worker in 0..WORKERS {
            scope.spawn(move || {
                for journal in (worker..JOURNALS).step_by(WORKERS) {
                    chain(&mut Draw(journal as u64), RECORDS);
                }
            });
        }
    });
}

fn chain(draw: &mut Draw, records: usize) {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let mut anchors = vec![(0, j.head())];
    for _ in 0..records {
        let seq = j.head().seq;
        let corrects = (seq > 0 && draw.below(4) == 0).then(|| 1 + draw.below(seq as usize) as u64);
        let large = draw.below(20) == 0;
        let len = draw.below(if large { 9000 } else { 60 });
        let body: Vec<u8> = (0..len).map(|_| draw.below(256) as u8).collect();
        let head = j.append(j.head(), meta(corrects), &body).unwrap();
        anchors.push((fs::metadata(s.path()).unwrap().len(), head));
    }
    drop(j);
    let log = fs::read(s.path()).unwrap();
    // Any single changed byte is noticed, in the log and in the blobs.
    for _ in 0..records {
        let mut damaged = log.clone();
        let at = draw.below(log.len());
        damaged[at] ^= 1 << draw.below(8);
        fs::write(s.path(), &damaged).unwrap();
        assert!(
            Journal::verify_snapshot(&s.0, anchors[records].1).is_err(),
            "byte {at}"
        );
    }
    fs::write(s.path(), &log).unwrap();
    for (name, bytes) in blobs(&s.0) {
        let path = s.0.join("cas").join(&name);
        let mut damaged = bytes.clone();
        let at = draw.below(bytes.len());
        damaged[at] ^= 1 << draw.below(8);
        fs::write(&path, damaged).unwrap();
        assert!(
            Journal::verify_snapshot(&s.0, anchors[records].1).is_err(),
            "byte {at} of {name}"
        );
        fs::write(&path, bytes).unwrap();
    }
    // Every prefix verifies against its own head, and against no other.
    for (i, (end, head)) in anchors.iter().enumerate().rev() {
        fs::write(s.path(), &log[..*end as usize]).unwrap();
        Journal::verify_snapshot(&s.0, *head).unwrap_or_else(|e| panic!("prefix {i}: {e}"));
        let other = anchors[(i + 1) % anchors.len()].1;
        assert!(Journal::verify_snapshot(&s.0, other).is_err(), "prefix {i}");
    }
}
