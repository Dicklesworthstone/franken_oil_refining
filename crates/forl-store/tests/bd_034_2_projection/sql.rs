//! BD-034.2's fsqlite half: the same log behind the same questions, answered by the database and by the in-memory index.
//! Built only with the feature `fsqlite`.

use super::*;
use forl_store::{ProjectionKey, SqlProjection};
use fsqlite::blocking::Connection;
use std::path::Path;

/// Where [`Journal::sql_projection`] keeps the file.
fn file(root: &Path) -> PathBuf {
    root.join("projection.provisional").join("index.fsqlite")
}

/// Change the database behind the store's back, as damage or a hand would.
fn by_hand(file: &Path, sql: &str) {
    let db = Connection::open(file).unwrap();
    db.execute_batch(sql).unwrap();
}

/// Every read of the two backends, side by side.
fn same_reads(sql: &SqlProjection, index: &MemIndex, j: &Journal) {
    assert_eq!(sql.watermark(), index.watermark());
    assert_eq!(sql.count().unwrap(), index.len() as u64);
    let schemas = sql.schemas().unwrap();
    assert!(schemas.iter().eq(index.schemas()));
    for schema in schemas {
        let kept: Vec<_> = index.of_schema(&schema).cloned().collect();
        assert_eq!(sql.of_schema(&schema).unwrap(), kept, "{schema}");
    }
    let unknown = SchemaId::parse("ledger.unknown").unwrap();
    assert!(sql.of_schema(&unknown).unwrap().is_empty());
    let last = index.watermark().seq;
    for seq in [0, 1, 8, 17, 249, 250, 251, 4_250, 4_999, last, last + 1] {
        assert_eq!(sql.get(seq).unwrap().as_ref(), index.get(seq), "{seq}");
        let kept: Vec<_> = index.corrections_of(seq).cloned().collect();
        assert_eq!(sql.corrections_of(seq).unwrap(), kept, "{seq}");
        assert_eq!(
            sql.payload(seq, j.blobs()).unwrap(),
            index.payload(seq, j.blobs()).unwrap(),
            "{seq}"
        );
    }
    assert!(
        sql.recovered_tails()
            .unwrap()
            .into_iter()
            .eq(index.recovered_tails())
    );
}

#[test]
fn rebuild_parity_fsqlite() {
    const N: u64 = 10_000;
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let (mut live, why) = j.sql_projection(None).unwrap();
    assert!(why.unwrap().contains("none yet"));
    for i in 1..=N {
        let (m, bytes) = mixed(i);
        let acked = append(&mut j, m, &bytes);
        // One record for each transaction to begin with, then a thousand.
        if i <= 100 || i.is_multiple_of(1000) {
            assert_eq!(j.publish(&mut live).unwrap(), acked);
        }
    }
    let head = j.head();
    assert_eq!((head.seq, live.watermark()), (N, head));

    // A second database, written from the log at one go, and the in-memory index: one content, one digest.
    let mut fresh = SqlProjection::create(&s.0.join("second"), None).unwrap();
    j.catch_up(&mut fresh, head).unwrap();
    let index: MemIndex = j.rebuild(head).unwrap();
    let digest = index.digest();
    assert_eq!(live.content().unwrap().digest(), digest);
    assert_eq!(fresh.content().unwrap().digest(), digest);
    assert_eq!(*live.content().unwrap(), index);
    assert_eq!(j.check_projection(&live).unwrap(), None);
    same_reads(&live, &index, &j);
    same_reads(&fresh, &index, &j);
    assert_eq!(index.len(), N as usize);

    // The checkpoint's digest is the same whichever backend it is taken from.
    let taken = live.content().unwrap().digest();
    let checkpoint = j.publish_checkpoint(Some(taken)).unwrap();
    assert_eq!(checkpoint.projection, Some(digest));

    // Opened again, the file is used as it stands.
    drop(live);
    let (again, why) = j.sql_projection(None).unwrap();
    assert_eq!(why, None);
    assert_eq!(again.watermark(), head);
}

#[test]
fn a_row_changed_by_hand_is_named_and_written_again() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=60 {
        let (m, bytes) = mixed(i);
        append(&mut j, m, &bytes);
    }
    let index: MemIndex = j.rebuild(j.head()).unwrap();
    let path = file(&s.0);
    // Each kind of damage, and the table and key that the check names. Record 34 corrects 17.
    for (sql, table, key) in [
        (
            "UPDATE record SET body = x'00' WHERE seq = 41",
            "records",
            "41",
        ),
        ("DELETE FROM record WHERE seq = 7", "records", "7"),
        (
            "UPDATE record SET corrects = 16 WHERE seq = 34",
            "records",
            "34",
        ),
        (
            "INSERT INTO recovered (seq, bytes) VALUES (12, 5)",
            "recovered",
            "12",
        ),
    ] {
        drop(j.sql_projection(None).unwrap());
        by_hand(&path, sql);
        let bad = SqlProjection::open(path.parent().unwrap(), None).unwrap();
        assert_eq!(
            j.check_projection(&bad).unwrap(),
            Some(ProjectionMismatch {
                table,
                key: key.to_owned()
            }),
            "{sql}"
        );
        drop(bad);
        let (live, why) = j.sql_projection(None).unwrap();
        assert_eq!(why, Some(format!("its {table} {key} is not the log's")));
        assert_eq!(live.content().unwrap().digest(), index.digest());
        drop(live);
        assert_eq!(j.sql_projection(None).unwrap().1, None);
    }
    // Damage that does not even read back as a record, a file of another layout, and one that is no database.
    for (sql, reason) in [
        (
            "UPDATE record SET stamp = x'ff' WHERE seq = 3",
            "record 3 holds no stamp",
        ),
        (
            "UPDATE record SET body = NULL WHERE seq = 5",
            "record 5 holds no body",
        ),
        ("DELETE FROM watermark", "no watermark"),
        ("PRAGMA user_version = 9", "its layout is version 9"),
        (
            "DROP INDEX record_schema; DROP TABLE recovered",
            "recovered",
        ),
    ] {
        drop(j.sql_projection(None).unwrap());
        by_hand(&path, sql);
        let (live, why) = j.sql_projection(None).unwrap();
        let why = why.unwrap();
        assert!(why.contains(reason), "{sql}: {why}");
        assert_eq!(live.content().unwrap().digest(), index.digest());
    }
    // With the database file alone overwritten, the engine may still find every page in its log beside it. With all its
    // files overwritten it cannot. The answers are right in both cases.
    for whole_folder in [false, true] {
        drop(j.sql_projection(None).unwrap());
        for at in files(path.parent().unwrap()) {
            if whole_folder || at == path {
                fs::write(&at, [7u8; 5000]).unwrap();
            }
        }
        let (live, why) = j.sql_projection(None).unwrap();
        assert!(why.is_some() || !whole_folder);
        assert_eq!(live.content().unwrap().digest(), index.digest());
    }
}

/// The first key of the only inner page of a table is made too small. Every row can still be read in order, and a search for
/// one of the first goes to the wrong leaf.
#[test]
fn a_page_that_leads_a_search_astray_is_found_at_the_opening() {
    const INNER_TABLE_PAGE: u8 = 0x05;
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=100 {
        append(&mut j, meta(SCHEMAS[0], i, i, None), &[b'x'; 200]);
    }
    let index: MemIndex = j.rebuild(j.head()).unwrap();
    drop(j.sql_projection(None).unwrap());
    let path = file(&s.0);
    by_hand(&path, "PRAGMA wal_checkpoint(TRUNCATE)");
    let mut bytes = fs::read(&path).unwrap();
    let size = usize::from(u16::from_be_bytes([bytes[16], bytes[17]]));
    let inner: Vec<_> = (1..bytes.len() / size)
        .map(|page| page * size)
        .filter(|&at| bytes[at] == INNER_TABLE_PAGE)
        .collect();
    let [page] = inner[..] else {
        panic!("{} inner table pages, one was expected", inner.len());
    };
    // Twelve bytes of header, then the cells' offsets; a cell is the child's number in four bytes and the largest key there.
    let cell = page + usize::from(u16::from_be_bytes([bytes[page + 12], bytes[page + 13]]));
    assert!((3..0x80).contains(&bytes[cell + 4]));
    bytes[cell + 4] = 1;
    fs::write(&path, bytes).unwrap();

    let db = Connection::open(&path).unwrap();
    let count = |sql: &str| -> i64 { db.query_row(sql, [], |row| row.get(0)).unwrap() };
    assert_eq!(count("SELECT SUM(seq) FROM record"), 5050);
    assert_eq!(count("SELECT COUNT(body) FROM record WHERE seq = 2"), 0);
    drop(db);

    let (live, why) = j.sql_projection(None).unwrap();
    let why = why.unwrap();
    assert!(why.contains("its pages are damaged"), "{why}");
    same_reads(&live, &index, &j);
}

#[test]
fn only_the_engines_files_are_removed() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    append(&mut j, meta(SCHEMAS[0], 1, 1, None), b"one");
    // Somebody's file in a folder of that name, before there is a database and when one is thrown away.
    let folder = s.0.join("projection.provisional");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("notes.txt"), "mine").unwrap();
    for reason in ["none yet", "its layout is version 9"] {
        let (live, why) = j.sql_projection(None).unwrap();
        assert!(why.unwrap().contains(reason));
        assert_eq!(live.count().unwrap(), 1);
        drop(live);
        by_hand(&file(&s.0), "PRAGMA user_version = 9");
        assert_eq!(fs::read(folder.join("notes.txt")).unwrap(), b"mine");
    }
}

#[test]
fn one_handle_at_a_time_has_the_file() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    append(&mut j, meta(SCHEMAS[0], 1, 1, None), b"one");
    let folder = s.0.join("projection.provisional");
    let (mut first, _) = j.sql_projection(None).unwrap();
    // The handle outlives its journal, and the lock is the handle's.
    drop(j);
    let mut j = Journal::open(&s.0).unwrap();
    for second in [
        j.sql_projection(None).err(),
        SqlProjection::open(&folder, None).err(),
    ] {
        let error = second.expect("a second handle was given out");
        assert!(matches!(error, StoreError::Invalid(_)), "{error}");
    }
    // The first one was not disturbed, and with it gone the file is free and was not written again.
    let two = append(&mut j, meta(SCHEMAS[0], 2, 2, None), b"two");
    assert_eq!(j.publish(&mut first).unwrap(), two);
    drop(first);
    let (live, why) = j.sql_projection(None).unwrap();
    assert_eq!((why, live.watermark()), (None, two));
}

#[test]
fn the_projection_of_another_log_is_written_again() {
    let (a, b) = (Scratch::new(), Scratch::new());
    let mut one = Journal::create(&a.0).unwrap();
    let mut two = Journal::create(&b.0).unwrap();
    append(&mut one, meta(SCHEMAS[0], 1, 1, None), b"one");
    append(&mut two, meta(SCHEMAS[0], 1, 1, None), b"two");
    drop(one.sql_projection(None).unwrap());
    drop(two.sql_projection(None).unwrap());
    fs::rename(b.0.join("projection.provisional"), b.0.join("set aside")).unwrap();
    fs::rename(
        a.0.join("projection.provisional"),
        b.0.join("projection.provisional"),
    )
    .unwrap();
    let (live, why) = two.sql_projection(None).unwrap();
    assert_eq!(why.as_deref(), Some("it is not of this log"));
    assert_eq!(
        live.payload(1, two.blobs()).unwrap().as_deref(),
        Some(&b"two"[..])
    );
    // A record that does not follow the watermark is refused, and what was applied stays.
    let record = two.read(1).unwrap().unwrap();
    let mut live = live;
    assert!(matches!(
        live.apply(&record),
        Err(StoreError::StaleAnchor { .. })
    ));
    assert_eq!(live.count().unwrap(), 1);
}

#[test]
fn read_after_ack_before_publish_fsqlite() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=3 {
        append(&mut j, meta(SCHEMAS[2], i * 10, i * 10, None), b"earlier");
    }
    let three = j.head();
    let (mut live, _) = j.sql_projection(None).unwrap();
    // Record 4 is acknowledged (step 5); publication (step 6) has not run.
    let big = vec![7u8; INLINE_LIMIT * 2];
    let four = append(&mut j, meta(SCHEMAS[2], 40, 40, None), &big);
    let before = j.read_at(&live, four).unwrap().into_owned();
    assert_eq!(before.watermark(), four);
    assert_eq!(
        before.payload(4, j.blobs()).unwrap().as_deref(),
        Some(&big[..])
    );
    // The read did not publish: the database still ends at record 3.
    assert_eq!(live.watermark(), three);
    assert_eq!(live.get(4).unwrap(), None);

    assert_eq!(j.publish(&mut live).unwrap(), four);
    assert_eq!(
        live.payload(4, j.blobs()).unwrap().as_deref(),
        Some(&big[..])
    );
    assert_eq!(live.get(4).unwrap().as_ref(), before.get(4));
    assert_eq!(live.content().unwrap().digest(), before.digest());
}

#[test]
fn projection_crash_rebuild_fsqlite() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let path = s.0.join("journal.provisional");
    for i in 1..=5 {
        append(&mut j, meta(SCHEMAS[0], i, i, None), b"published");
    }
    let (mut live, _) = j.sql_projection(None).unwrap();
    let five = live.watermark();
    // Two more records are acknowledged and one of them is applied, but nothing commits it: the process ends there.
    append(&mut j, meta(SCHEMAS[1], 6, 6, None), b"acknowledged");
    let end = fs::metadata(&path).unwrap().len() as usize;
    append(&mut j, meta(SCHEMAS[1], 7, 7, None), b"torn");
    let six = j.read(6).unwrap().unwrap();
    live.apply(&six).unwrap();
    assert_eq!(live.watermark().seq, 6);
    drop(live);
    drop(j);
    let bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..end + 4]).unwrap();

    let mut j = Journal::open(&s.0).unwrap();
    let kept = SqlProjection::open(&s.0.join("projection.provisional"), None).unwrap();
    assert_eq!(kept.watermark(), five);
    assert_eq!(kept.count().unwrap(), 5);
    drop(kept);
    // The torn seventh record is a recovery event now. The database is used and caught up, not written again.
    let (live, why) = j.sql_projection(None).unwrap();
    assert_eq!(why, None);
    let index: MemIndex = j.rebuild(j.head()).unwrap();
    assert_eq!(live.recovered_tails().unwrap(), vec![(7, 4)]);
    assert_eq!(live.content().unwrap().digest(), index.digest());
    same_reads(&live, &index, &j);
}

#[test]
fn an_empty_log_has_one_digest() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let (live, _) = j.sql_projection(None).unwrap();
    assert_eq!(live.watermark(), MemIndex::default().watermark());
    assert_eq!(
        live.content().unwrap().digest(),
        MemIndex::default().digest()
    );
    same_reads(&live, &MemIndex::default(), &j);
    drop(live);
    // A record without a byte is a record all the same, in SQL too, where nothing and none look alike.
    append(&mut j, meta(SCHEMAS[0], 1, 1, None), b"");
    let (live, why) = j.sql_projection(None).unwrap();
    assert_eq!(why, None);
    assert_eq!(live.payload(1, j.blobs()).unwrap(), Some(Vec::new()));
    let index: MemIndex = j.rebuild(j.head()).unwrap();
    same_reads(&live, &index, &j);
}

/// All files below a folder.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

fn holds(file: &Path, bytes: &[u8]) -> bool {
    let content = fs::read(file).unwrap();
    content.windows(bytes.len()).any(|at| at == bytes)
}

#[test]
fn a_key_changes_the_pages_and_not_the_content() {
    const PLAIN: &[u8] = b"a body that can be found in a plain page";
    let secret: [u8; 32] = std::array::from_fn(|i| 0x9d ^ (i as u8 * 7));
    let hex: String = secret.iter().map(|byte| format!("{byte:02x}")).collect();
    let key = ProjectionKey::new(secret);
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    append(&mut j, meta(SCHEMAS[0], 1, 1, None), PLAIN);
    let index: MemIndex = j.rebuild(j.head()).unwrap();
    let folder = s.0.join("projection.provisional");
    let in_pages = |bytes: &[u8]| files(&folder).iter().any(|file| holds(file, bytes));

    // The honest control: without a key the body can be found.
    drop(j.sql_projection(None).unwrap());
    assert!(in_pages(PLAIN));
    // Another key is another file, written from the log.
    let (live, why) = j.sql_projection(Some(&key)).unwrap();
    assert!(why.is_some());
    assert_eq!(live.content().unwrap().digest(), index.digest());
    // Also not in the engine's log beside the file, where a killed process would leave it.
    assert!(!in_pages(PLAIN));
    drop(live);
    assert!(!in_pages(PLAIN));
    assert_eq!(j.sql_projection(Some(&key)).unwrap().1, None);

    // The key is in no file of the store, neither as bytes nor as text, and no error or debug print shows it.
    for file in files(&s.0) {
        assert!(!holds(&file, &secret), "{}", file.display());
        assert!(!holds(&file, hex.as_bytes()), "{}", file.display());
    }
    assert_eq!(format!("{key:?}"), "ProjectionKey(..)");
    let wrong = ProjectionKey::new([3; 32]);
    let refused = SqlProjection::open(&folder, Some(&wrong)).err().unwrap();
    assert!(refused.to_string().contains("its key does not open it"));
    assert!(!refused.to_string().contains("0303"));
    // Without the key it does not open either, and nobody writes the bodies in plain because a key was forgotten.
    let forgotten = j.sql_projection(None).err().unwrap();
    assert!(matches!(forgotten, StoreError::Invalid(_)), "{forgotten}");
    assert!(!in_pages(PLAIN));
    assert_eq!(j.sql_projection(Some(&key)).unwrap().1, None);
}

/// The engine's connection stays with the task that opened it. This compiles only while [`SqlProjection`] is not [`Send`]:
/// were it so, both traits would apply and `check` would name neither.
#[test]
fn connection_stays_on_task() {
    trait NotSend<Which> {
        fn check() {}
    }
    impl<T: ?Sized> NotSend<()> for T {}
    impl<T: ?Sized + Send> NotSend<u8> for T {}
    <SqlProjection as NotSend<_>>::check();
}

#[test]
fn no_statement_asks_the_database_for_the_past() {
    let source = include_str!("../../src/sql.rs").to_uppercase();
    assert!(source.contains("SELECT"));
    for word in ["SYSTEM_TIME", "SYSTEM TIME", "AS OF"] {
        assert!(!source.contains(word), "{word}");
    }
}

#[test]
fn a_stopped_rebuild_is_kept_in_the_file() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    for i in 1..=100 {
        let (m, bytes) = mixed(i);
        append(&mut j, m, &bytes);
    }
    let folder = s.0.join("second");
    let mut kept = SqlProjection::create(&folder, None).unwrap();
    let head = j.head();
    assert!(
        j.catch_up_within(&mut kept, head, &mut Allowed(30))
            .is_err()
    );
    drop(kept);
    // The 30 records are in the file, and a job in another process goes on from there.
    let kept = SqlProjection::open(&folder, None).unwrap();
    assert_eq!((kept.watermark().seq, kept.count().unwrap()), (30, 30));
    assert_eq!(j.check_projection(&kept).unwrap(), None);
    let mut fresh = SqlProjection::create(&s.0.join("third"), None).unwrap();
    in_jobs_of_forty(&mut j, &mut fresh);
    let index: MemIndex = j.rebuild(head).unwrap();
    assert_eq!(fresh.content().unwrap().digest(), index.digest());
}

/// The engine refuses a statement in the middle of a run or at its end. Nothing of the run stays, the handle says that it is
/// done, and the next opening gives a file that can be written.
#[test]
fn a_failed_run_ends_the_handle_and_not_the_projection() {
    for (planted, refused_at) in [
        ("BEFORE UPDATE ON watermark", "its end"),
        ("BEFORE INSERT ON record WHEN NEW.seq = 3", "record 3"),
    ] {
        let s = Scratch::new();
        let mut j = Journal::create(&s.0).unwrap();
        let one = append(&mut j, meta(SCHEMAS[0], 1, 1, None), b"kept");
        drop(j.sql_projection(None).unwrap());
        let path = file(&s.0);
        by_hand(
            &path,
            &format!("CREATE TRIGGER refuse {planted} BEGIN SELECT RAISE(ABORT, 'planted'); END"),
        );
        for i in 2..=4 {
            append(&mut j, meta(SCHEMAS[0], i, i, None), b"in the failed run");
        }
        let head = j.head();
        let mut live = SqlProjection::open(path.parent().unwrap(), None).unwrap();
        let error = j.publish(&mut live).unwrap_err();
        assert!(matches!(error, StoreError::Projection(_)), "{error}");
        assert_eq!(live.watermark(), one, "{refused_at}");
        assert!(live.count().is_err() && live.get(1).is_err() && live.schemas().is_err());
        assert!(j.read_at(&live, head).is_err() && j.publish(&mut live).is_err());
        drop(live);
        // A meter that ends the run says "stopped" only if the records paid for were kept.
        let mut live = SqlProjection::open(path.parent().unwrap(), None).unwrap();
        assert_eq!((live.watermark(), live.count().unwrap()), (one, 1));
        let stopped = j
            .catch_up_within(&mut live, head, &mut Allowed(1))
            .unwrap_err();
        let kept = matches!(stopped, StoreError::Stopped(_));
        assert_eq!(kept, refused_at == "record 3", "{stopped}");
        assert_eq!(live.watermark().seq, 1 + u64::from(kept));
        drop(live);

        let (live, why) = j.sql_projection(None).unwrap();
        assert!(why.unwrap().contains("planted"), "{refused_at}");
        let index: MemIndex = j.rebuild(head).unwrap();
        same_reads(&live, &index, &j);
    }
}

#[test]
fn what_the_last_run_wrote_is_compared_too() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    append(&mut j, meta(SCHEMAS[0], 1, 1, None), b"one");
    drop(j.sql_projection(None).unwrap());
    by_hand(
        &file(&s.0),
        "CREATE TRIGGER alters AFTER INSERT ON record BEGIN UPDATE record SET body = x'00' WHERE seq = NEW.seq; END",
    );
    append(&mut j, meta(SCHEMAS[0], 2, 2, None), b"two");
    let (live, why) = j.sql_projection(None).unwrap();
    assert_eq!(why.as_deref(), Some("its records 2 is not the log's"));
    assert_eq!(
        live.payload(2, j.blobs()).unwrap().as_deref(),
        Some(&b"two"[..])
    );
}
