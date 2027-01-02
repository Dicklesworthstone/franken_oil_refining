//! The writer as a job in `StoreRegion`: what it may write, and what a cancellation leaves (§58.4–§58.6, §62.3).

use super::{Scratch, meta};
use forl_runtime::{
    BudgetError, CancelKind, Cx, ForlRuntime, JobBudget, JobBudgetDecl, RetryPolicy, ScratchQuota,
};
use forl_store::{
    Anchor, CoupledEvent, INLINE_LIMIT, Journal, LogId, Step, StoreError, WriteError, write_job,
};
use forl_types::{Digest32, WorkUnits};
use std::{fs, path::Path, sync::Arc, sync::atomic::AtomicUsize, sync::atomic::Ordering};

/// A job that may write `disk` bytes, and has time enough on a busy machine.
fn budget(disk: u64) -> Option<JobBudget> {
    let declaration = JobBudgetDecl {
        cores: 1,
        mem_bytes: 64 << 20,
        wall_ns: 600_000_000_000,
        work: WorkUnits(1),
        poll_quota: 1_000,
        priority: 128,
        retries: RetryPolicy::new(1).unwrap(),
        scratch: ScratchQuota::new(0, disk),
    };
    Some(JobBudget::new(declaration).unwrap())
}

/// The bytes of every file below `folder`.
fn bytes(folder: &Path) -> u64 {
    let mut sum = 0;
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        sum += if entry.file_type().unwrap().is_dir() {
            bytes(&entry.path())
        } else {
            entry.metadata().unwrap().len()
        };
    }
    sum
}

/// Code, exit and raiser.
fn said(error: &WriteError) -> (u16, u8, String) {
    let refusal = error.to_refusal().unwrap().expect("a registered refusal");
    let raiser = refusal.raised_by().to_owned();
    (refusal.code().value(), refusal.exit().value(), raiser)
}

#[test]
fn a_job_of_the_writer_declares_its_budget() {
    let (s, runtime) = (Scratch::new(), ForlRuntime::production().unwrap());
    let journal = Journal::create(&s.0).unwrap();
    let before = bytes(&s.0);
    let result = write_job(&runtime, None, journal, async |writer| {
        writer.append(writer.head(), meta(None), b"record").await
    });
    let (code, exit, raiser) = said(&result.unwrap_err());
    assert_eq!((code, exit, raiser.as_str()), (919, 2, "forl-runtime"));
    assert_eq!(bytes(&s.0), before);

    // With a budget the same job does it, and gives the log back to whoever comes next.
    let journal = Journal::open(&s.0).unwrap();
    let head = write_job(&runtime, budget(1 << 20), journal, async |writer| {
        let first = writer.append(writer.head(), meta(None), b"record").await?;
        writer.append(first, meta(Some(1)), b"correction").await
    });
    let head = head.unwrap();
    assert!(runtime.is_quiescent());
    assert_eq!(Journal::open(&s.0).unwrap().head(), head);
    assert_eq!(head.seq, 2);
}

/// What a commit is charged is what it writes, for each kind of commit.
#[test]
fn a_commit_is_charged_for_the_bytes_that_it_writes() {
    let runtime = ForlRuntime::production().unwrap();
    for (case, length) in [
        (0, 20),
        (0, INLINE_LIMIT),
        (0, INLINE_LIMIT + 1),
        (1, 20),
        (2, 0),
    ] {
        let commit = move |disk: u64| {
            let s = Scratch::new();
            let journal = Journal::create(&s.0).unwrap();
            let before = bytes(&s.0);
            let done = write_job(&runtime_of(), budget(disk), journal, async move |writer| {
                let (on, body) = (writer.head(), vec![7; length]);
                match case {
                    0 => writer.append(on, meta(None), &body).await.map(drop),
                    1 => {
                        let log = LogId::parse("outbox").unwrap();
                        let (operation, event) =
                            (Digest32::of_content(b"one"), CoupledEvent::Authorization);
                        writer
                            .append_coupled(on, &log, operation, &event, meta(None), &body)
                            .await
                            .map(drop)
                    }
                    _ => writer.publish_checkpoint(None).await.map(drop),
                }
            });
            (done, bytes(&s.0) - before)
        };
        let (done, written) = commit(1 << 20);
        done.unwrap();
        assert!(written > length as u64);
        commit(written).0.unwrap();
        // One byte less, and not one byte is written.
        let (refused, nothing) = commit(written - 1);
        let (code, exit, raiser) = said(&refused.unwrap_err());
        assert_eq!((code, exit, raiser.as_str()), (903, 4, "forl-runtime"));
        assert_eq!(nothing, 0, "case {case}, {length} bytes");
    }
    assert!(runtime.is_quiescent());
}

fn runtime_of() -> ForlRuntime {
    ForlRuntime::production().unwrap()
}

#[test]
fn a_quota_holds_for_the_whole_job_and_what_was_acknowledged_stays() {
    let (s, runtime) = (Scratch::new(), ForlRuntime::production().unwrap());
    let journal = Journal::create(&s.0).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let acknowledged = Arc::clone(&count);
    let result = write_job(&runtime, budget(2_000), journal, async move |writer| {
        loop {
            writer.append(writer.head(), meta(None), &[7; 20]).await?;
            acknowledged.fetch_add(1, Ordering::Relaxed);
        }
    });
    let result: Result<Anchor, WriteError> = result;
    assert_eq!(said(&result.unwrap_err()).0, 903);
    let held = Journal::open(&s.0).unwrap().head().seq;
    assert!(held > 1);
    assert_eq!(held, count.load(Ordering::Relaxed) as u64);
    assert!(bytes(&s.0) <= 2_000);
}

/// A refusal of the log is the log's own, and the job may go on after it.
#[test]
fn a_refusal_of_the_log_passes_through() {
    let (s, runtime) = (Scratch::new(), ForlRuntime::production().unwrap());
    let journal = Journal::create(&s.0).unwrap();
    let stale = journal.head();
    let head = write_job(&runtime, budget(1 << 20), journal, async move |writer| {
        writer.append(stale, meta(None), b"one").await?;
        let error = writer.append(stale, meta(None), b"two").await.unwrap_err();
        assert_eq!(said(&error), (502, 6, "forl-store".to_owned()));
        writer.append(writer.head(), meta(None), b"two").await
    });
    assert_eq!(head.unwrap().seq, 2);
}

/// A cancellation at any step of a commit, the first of them before it began. The record is there whole or not there at all,
/// and nothing of a record whose commit was not begun.
#[test]
fn a_cancelled_commit_is_whole_or_absent() {
    let runtime = ForlRuntime::production().unwrap();
    let steps = [
        Step::BlobWritten,
        Step::BlobSynced,
        Step::BlobNamed,
        Step::DirectorySynced,
        Step::RecordWritten,
        Step::LogSynced,
    ];
    for at in [None].into_iter().chain(steps.map(Some)) {
        let s = Scratch::new();
        let mut journal = Journal::create(&s.0).unwrap();
        let before = bytes(&s.0);
        journal.watch_steps(move |step| {
            if at == Some(step) {
                Cx::current()
                    .expect("a commit runs in its job")
                    .set_cancel_requested(true);
            }
        });
        let body = vec![7; INLINE_LIMIT + 1];
        let wanted = body.clone();
        let result = write_job(&runtime, budget(1 << 20), journal, async move |writer| {
            if at.is_none() {
                Cx::current().unwrap().set_cancel_requested(true);
            }
            let first = writer.append(writer.head(), meta(None), &body).await;
            match at {
                None => assert!(matches!(first, Err(WriteError::Stopped(CancelKind::User)))),
                Some(_) => assert_eq!(first.unwrap().seq, 1),
            }
            // The job hears of it before its next commit, whenever it came.
            let second = writer.append(writer.head(), meta(None), b"more").await;
            assert!(matches!(second, Err(WriteError::Stopped(CancelKind::User))));
            second
        });
        // Whoever was stopped gets no result, also if the record is there, and asks the log.
        let Err(WriteError::Budget(error)) = result else {
            panic!("{at:?}: {result:?}");
        };
        assert!(matches!(error, BudgetError::Cancelled { .. }), "{error}");
        assert_eq!(error.cancel_kind(), Some(CancelKind::User));
        assert!(runtime.is_quiescent());
        let mut journal = Journal::open(&s.0).unwrap();
        if at.is_none() {
            assert_eq!(journal.head().seq, 0);
            assert_eq!(bytes(&s.0), before);
        } else {
            assert_eq!(journal.head().seq, 1, "{at:?}");
            let record = journal.read(1).unwrap().unwrap();
            let forl_store::Entry::Data {
                body: forl_store::Body::Cas(blob),
                ..
            } = record.entry
            else {
                panic!("{at:?}: another record");
            };
            assert_eq!(journal.blobs().read(blob).unwrap(), wanted);
        }
    }
}

#[test]
fn a_job_cannot_take_the_log_from_its_writer() {
    let (s, runtime) = (Scratch::new(), ForlRuntime::production().unwrap());
    let root = s.0.clone();
    let journal = Journal::create(&s.0).unwrap();
    let head = write_job(&runtime, budget(1 << 20), journal, async move |writer| {
        assert!(matches!(Journal::open(&root), Err(StoreError::Io { .. })));
        writer.append(writer.head(), meta(None), b"one").await
    });
    assert_eq!(head.unwrap(), Journal::open(&s.0).unwrap().head());
}
