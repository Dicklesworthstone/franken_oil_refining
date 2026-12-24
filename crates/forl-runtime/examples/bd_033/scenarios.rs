//! The lab scenarios of BD-033. The tests run them, and so does the sweep of `scripts/e2e/bd_033_runtime_budgets.sh`.

use forl_runtime::{
    AsupersyncBudget, CancelReason, Cx, LabRuntime, ObligationKind, RegionId, TwoPhaseCommitBuffer,
    cancel_region, under_obligation,
};
use forl_types::Stop;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

pub type Shared<T> = Arc<Mutex<T>>;

/// Hand the thread back once, so that another task or a cancellation can come in between.
pub struct Pause(bool);

pub const fn pause() -> Pause {
    Pause(false)
}

impl Future for Pause {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

pub fn spawn(
    lab: &mut LabRuntime,
    region: RegionId,
    work: impl Future<Output = ()> + Send + 'static,
) {
    let (task, _) = lab
        .state
        .create_task(region, AsupersyncBudget::INFINITE, work)
        .expect("spawn a task");
    lab.scheduler.lock().schedule(task, 0);
}

/// Works without an end of its own, asks at every step whether it was cancelled, and signs off when it was.
async fn works_until_cancelled(seen: Shared<Vec<&'static str>>, name: &'static str) {
    let cx = Cx::current().expect("lab task Cx");
    while cx.checkpoint().is_ok() {
        pause().await;
    }
    seen.lock().unwrap().push(name);
}

/// A region with two workers, and a region below it with a third.
pub fn region_at_work(lab: &mut LabRuntime, seen: &Shared<Vec<&'static str>>) -> RegionId {
    let root = lab.state.create_root_region(AsupersyncBudget::INFINITE);
    let below = lab
        .state
        .create_child_region(root, AsupersyncBudget::INFINITE)
        .expect("region below");
    for (region, name) in [(root, "first"), (root, "second"), (below, "below")] {
        spawn(lab, region, works_until_cancelled(Arc::clone(seen), name));
    }
    root
}

/// Cancel a region while its three children work, after `steps` steps of the lab, and run on until it is at rest.
pub fn drain(lab: &mut LabRuntime, steps: u64) -> Vec<&'static str> {
    let seen = Shared::default();
    let root = region_at_work(lab, &seen);
    for _ in 0..steps {
        lab.step_for_test();
    }
    assert!(seen.lock().unwrap().is_empty(), "a worker ended by itself");
    let told = cancel_region(lab, root, &CancelReason::user("the job is stopped"));
    assert_eq!(told, 3);
    lab.run_until_quiescent();
    seen.lock().unwrap().clone()
}

pub const RECORD: &[u8] = b"tank 4, 812.5 t, closed at the end of the hour";

/// Appends [`RECORD`] in small parts under an open obligation, as the store's writer does, and gives up when it is cancelled.
async fn append(log: Shared<TwoPhaseCommitBuffer>) {
    let cx = Cx::current().expect("lab task Cx");
    let work = async {
        let mut staged = Vec::new();
        for part in RECORD.chunks(8) {
            if cx.checkpoint().is_err() {
                return Err(Stop::Cancelled);
            }
            staged.extend_from_slice(part);
            pause().await;
        }
        let mut log = log.lock().unwrap();
        let reservation = log.reserve(staged);
        log.commit(reservation, &cx)
    };
    // Whether it was appended is read from the log.
    let _ = under_obligation(&cx, ObligationKind::Transaction, work).await;
}

/// Cancel a region after `steps` steps while one of its tasks appends a record. Gives what the log holds at the end.
pub fn commit(lab: &mut LabRuntime, steps: u64) -> TwoPhaseCommitBuffer {
    let log = Shared::default();
    let seen = Shared::default();
    let root = region_at_work(lab, &seen);
    spawn(lab, root, append(Arc::clone(&log)));
    for _ in 0..steps {
        lab.step_for_test();
    }
    cancel_region(lab, root, &CancelReason::user("the job is stopped"));
    lab.run_until_quiescent();
    let log = log.lock().unwrap().clone();
    assert!(log.verify_all() && log.entries().len() <= 1);
    log
}
