//! A log of several files is the same log as one in a single file, and damage to any of the files is refused (§62.3).

use super::{Scratch, meta};
use forl_store::{Anchor, Entry, INLINE_LIMIT, Journal, SegmentHeader, Step, StoreError};
use std::{
    fs,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    path::{Path, PathBuf},
};

fn file(root: &Path, number: u32) -> PathBuf {
    root.join(match number {
        0 => "journal.provisional".to_owned(),
        later => format!("journal.provisional.{later:06}"),
    })
}

fn files(root: &Path) -> Vec<Vec<u8>> {
    (0..)
        .map_while(|number| fs::read(file(root, number)).ok())
        .collect()
}

/// The body of the record at `seq`; every third one goes to the blob store.
fn body(seq: u64) -> Vec<u8> {
    let length = if seq.is_multiple_of(3) {
        INLINE_LIMIT + 1
    } else {
        20
    };
    vec![seq as u8; length]
}

/// Append records until the log has `to` of them.
fn grow(j: &mut Journal, to: u64) {
    for seq in j.head().seq + 1..=to {
        j.append(j.head(), meta(None), &body(seq)).unwrap();
    }
}

/// Nine records in segments of four, three and two, and the head.
fn three(root: &Path) -> Anchor {
    let mut j = Journal::create(root).unwrap();
    for to in [4, 7] {
        grow(&mut j, to);
        j.rotate().unwrap();
    }
    grow(&mut j, 9);
    j.head()
}

fn refused(root: &Path) -> (u16, u8, Option<String>, StoreError) {
    let held = files(root);
    let Err(error) = Journal::open(root) else {
        panic!("this journal must not open");
    };
    assert_eq!(files(root), held, "a refusal changes nothing");
    let said = error.to_refusal().unwrap().expect("a registered refusal");
    let (code, exit) = (said.code().value(), said.exit().value());
    (code, exit, said.subcase().map(str::to_owned), error)
}

#[track_caller]
fn mid_log(root: &Path) -> u64 {
    let (code, exit, subcase, error) = refused(root);
    assert_eq!((code, exit), (505, 8), "{error}");
    assert_eq!(subcase.as_deref(), Some("mid_log_corruption"));
    match error {
        StoreError::Corrupt { offset } => offset,
        other => panic!("{other}"),
    }
}

#[test]
fn a_log_of_segments_is_the_same_log() {
    let (one, many) = (Scratch::new(), Scratch::new());
    let mut whole = Journal::create(&one.0).unwrap();
    grow(&mut whole, 9);
    let head = three(&many.0);
    assert_eq!(files(&many.0).len(), 3);
    assert_eq!(head, whole.head());

    let mut j = Journal::open(&many.0).unwrap();
    assert_eq!((j.head(), j.mmr_root()), (head, whole.mmr_root()));
    for seq in 1..=9 {
        assert_eq!(j.read(seq).unwrap(), whole.read(seq).unwrap(), "{seq}");
    }
    // It goes on where it was, in the last file and no other.
    let before = files(&many.0);
    grow(&mut j, 10);
    grow(&mut whole, 10);
    assert_eq!(j.head(), whole.head());
    let after = files(&many.0);
    assert_eq!(after[..2], before[..2]);
    assert!(after[2].starts_with(&before[2]) && after[2].len() > before[2].len());
}

#[test]
fn a_segment_begins_with_what_stands_before_it() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = Anchor {
        seq: 0,
        head: forl_types::Digest32::from_bytes([0; 32]),
    };
    let wanted = |segment: u32, before: Anchor| SegmentHeader {
        segment,
        first_seq: before.seq + 1,
        prev_last: before.head,
        codec: SegmentHeader::PROVISIONAL_CODEC_V1,
    };
    // Nothing ends a segment that has no record.
    assert_eq!(j.rotate().unwrap(), wanted(0, genesis));
    grow(&mut j, 2);
    assert_eq!(j.segment_header(), wanted(0, genesis));
    let second = j.head();
    for _ in 0..2 {
        assert_eq!(j.rotate().unwrap(), wanted(1, second));
    }
    assert_eq!(files(&s.0).len(), 2);
    drop(j);
    // A log whose last segment is still empty opens, and its first record goes there.
    let mut j = Journal::open(&s.0).unwrap();
    assert_eq!((j.head(), j.segment_header()), (second, wanted(1, second)));
    grow(&mut j, 3);
    assert_eq!(j.segment_header(), wanted(1, second));
    drop(j);
    let mut j = Journal::open(&s.0).unwrap();
    assert_eq!(j.segment_header(), wanted(1, second));
    let third = j.head();
    assert_eq!(j.rotate().unwrap(), wanted(2, third));
    // Its header stands at the beginning of its file.
    let begins = wanted(1, second).encode();
    assert!(files(&s.0)[1].starts_with(&begins));
}

#[test]
fn a_damaged_segment_is_refused_as_it_stands() {
    let s = Scratch::new();
    let head = three(&s.0);
    let whole = files(&s.0);
    let from = |number: usize| whole[..number].iter().map(Vec::len).sum::<usize>() as u64;
    let with = |number: u32, bytes: &[u8]| {
        for (n, file_bytes) in (0..).zip(&whole) {
            fs::write(file(&s.0, n), file_bytes).unwrap();
        }
        fs::write(file(&s.0, number), bytes).unwrap();
    };
    // Each byte of a header, and a header that is not all there.
    let any = SegmentHeader {
        segment: 1,
        first_seq: 1,
        prev_last: head.head,
        codec: 1,
    };
    let header = any.encode().len() + 32;
    for at in 0..header {
        let mut bytes = whole[1].clone();
        bytes[at] ^= 1;
        with(1, &bytes);
        assert_eq!(mid_log(&s.0), from(1), "byte {at}");
    }
    for length in [0, 1, header - 1] {
        for number in [1, 2] {
            with(number, &whole[number as usize][..length]);
            assert_eq!(mid_log(&s.0), from(number as usize), "{length} bytes");
        }
    }
    // A segment that is not the last one ends with a whole record. So a tail of it is never cut off.
    for number in [0, 1] {
        let bytes = &whole[number as usize];
        for lost in [1, 40, 80] {
            with(number, &bytes[..bytes.len() - lost]);
            mid_log(&s.0);
        }
        with(number, &[&bytes[..], b"FRL1"].concat());
        assert_eq!(mid_log(&s.0), from(number as usize) + bytes.len() as u64);
    }
    // Two segments in each other's place, and one that stands there twice.
    with(1, &whole[2]);
    mid_log(&s.0);
    with(2, &whole[1]);
    mid_log(&s.0);
    with(0, &[]);
    assert_eq!(mid_log(&s.0), 0);
    with(0, &whole[0]);
    Journal::open(&s.0).unwrap();
}

#[test]
fn a_missing_segment_is_missing_input_or_a_matter_for_the_checkpoint() {
    let s = Scratch::new();
    let head = three(&s.0);
    let last = fs::read(file(&s.0, 2)).unwrap();
    fs::rename(file(&s.0, 1), s.0.join("elsewhere")).unwrap();
    let (code, exit, _, error) = refused(&s.0);
    assert_eq!((code, exit), (506, 5));
    assert!(error.to_string().contains("journal.provisional.000001"));
    // Nobody begins a new log beside what is left of another one, and no copy is laid there.
    fs::rename(file(&s.0, 0), s.0.join("first")).unwrap();
    for error in [Journal::create(&s.0).err().unwrap(), {
        let other = Scratch::new();
        three(&other.0);
        Journal::restore_verified(&other.0, head, &s.0).unwrap_err()
    }] {
        assert!(error.to_string().contains("another journal"), "{error}");
    }
    assert!(!file(&s.0, 0).exists());
    fs::rename(s.0.join("first"), file(&s.0, 0)).unwrap();
    fs::rename(s.0.join("elsewhere"), file(&s.0, 1)).unwrap();

    // The chain alone does not say that its end is missing.
    fs::remove_file(file(&s.0, 2)).unwrap();
    assert_eq!(Journal::open(&s.0).unwrap().head().seq, 7);
    fs::write(file(&s.0, 2), &last).unwrap();
    Journal::open(&s.0)
        .unwrap()
        .publish_checkpoint(None)
        .unwrap();
    fs::remove_file(file(&s.0, 2)).unwrap();
    let (code, _, subcase, error) = refused(&s.0);
    assert_eq!((code, subcase), (505, None));
    assert!(matches!(
        error,
        StoreError::CheckpointMismatch { seq: 9, .. }
    ));
    // Other files in the folder are no segments.
    fs::write(file(&s.0, 2), &last).unwrap();
    for other in ["journal.provisional.3", "journal.provisional.old"] {
        fs::write(s.0.join(other), b"notes").unwrap();
    }
    assert_eq!(Journal::open(&s.0).unwrap().head(), head);
}

#[test]
fn a_torn_tail_of_the_last_segment_is_recovered_there() {
    let s = Scratch::new();
    three(&s.0);
    let whole = files(&s.0);
    let (first, second) = (whole[0].len(), whole[1].len());
    // The last record of the last segment, and the only one of a segment that was just begun.
    for alone in [false, true] {
        for (n, bytes) in (0..).zip(&whole) {
            fs::write(file(&s.0, n), bytes).unwrap();
        }
        let (number, seq) = if alone {
            let mut j = Journal::open(&s.0).unwrap();
            j.rotate().unwrap();
            grow(&mut j, 10);
            (3, 10)
        } else {
            (2, 9)
        };
        let bytes = fs::read(file(&s.0, number)).unwrap();
        fs::write(file(&s.0, number), &bytes[..bytes.len() - 7]).unwrap();
        let mut j = Journal::open(&s.0).unwrap();
        assert_eq!(j.head().seq, seq);
        let event = j.read(seq).unwrap().unwrap();
        assert!(
            matches!(event.entry, Entry::RecoveredTail { discarded_bytes } if discarded_bytes > 7)
        );
        let before = j.read(seq - 1).unwrap().unwrap();
        assert_eq!(event.prev, before.anchor.head);
        grow(&mut j, seq + 2);
        let head = j.head();
        drop(j);
        assert_eq!(Journal::open(&s.0).unwrap().head(), head);
        let now = files(&s.0);
        assert_eq!((now[0].len(), now[1].len()), (first, second));
        if alone {
            assert_eq!(now[2], whole[2]);
            fs::remove_file(file(&s.0, 3)).unwrap();
        }
    }
}

#[test]
fn a_rotation_that_ends_early_leaves_a_whole_log() {
    for (last, segments) in [(Step::FileSynced, 1), (Step::FolderSynced, 2)] {
        let s = Scratch::new();
        let mut j = Journal::create(&s.0).unwrap();
        grow(&mut j, 3);
        let head = j.head();
        j.watch_steps(move |step| {
            if step == last {
                resume_unwind(Box::new("killed"));
            }
        });
        let ended = catch_unwind(AssertUnwindSafe(|| j.rotate()));
        assert!(ended.is_err(), "{last:?} was never taken");
        // This handle does not know what reached the disk.
        j.watch_steps(|_| {});
        assert!(matches!(j.rotate(), Err(StoreError::ReopenRequired)));
        assert!(matches!(
            j.append(head, meta(None), b"more"),
            Err(StoreError::ReopenRequired)
        ));
        drop(j);
        let mut j = Journal::open(&s.0).unwrap();
        assert_eq!(j.head(), head);
        assert_eq!(files(&s.0).len(), segments);
        assert_eq!(j.rotate().unwrap().segment, 1);
        grow(&mut j, 5);
        let head = j.head();
        drop(j);
        assert_eq!(files(&s.0).len(), 2);
        assert_eq!(Journal::open(&s.0).unwrap().head(), head);
    }
}

#[test]
fn a_copy_of_segments_is_one_segment() {
    let s = Scratch::new();
    let head = three(&s.0);
    Journal::verify_snapshot(&s.0, head).unwrap();
    let one = Scratch::new();
    let mut whole = Journal::create(&one.0).unwrap();
    grow(&mut whole, 9);

    let (backup, restored) = (Scratch::new(), Scratch::new());
    let mut j = Journal::open(&s.0).unwrap();
    assert_eq!(j.backup_to(&backup.0).unwrap(), head);
    drop(j);
    Journal::restore_verified(&s.0, head, &restored.0).unwrap();
    for copy in [&backup, &restored] {
        assert_eq!(files(&copy.0), files(&one.0));
        Journal::verify_snapshot(&copy.0, head).unwrap();
        let mut j = Journal::open(&copy.0).unwrap();
        assert_eq!(j.mmr_root(), whole.mmr_root());
        assert_eq!(j.read(9).unwrap(), whole.read(9).unwrap());
    }

    // A check of the files as they stand sees a header too.
    let mut bytes = fs::read(file(&s.0, 2)).unwrap();
    bytes[3] ^= 1;
    fs::write(file(&s.0, 2), bytes).unwrap();
    assert!(matches!(
        Journal::verify_snapshot(&s.0, head),
        Err(StoreError::Corrupt { .. })
    ));
}
