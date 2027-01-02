//! The one writer of a log as a job in its region (§58.4, §58.6, §62.3).
//!
//! [`write_job`] runs a job in `StoreRegion`. The job says before it starts how much it may write, and each commit is charged
//! for its bytes before one of them is written. A commit is an open obligation of the job until the log has acknowledged it.

use crate::{Anchor, Checkpoint, CoupledEvent, CutRecordRef, Journal, LogId, Metadata, StoreError};
use forl_runtime::{
    BudgetError, BudgetLedger, CancelKind, Cx, CxMeter, ForlRuntime, JobBudget, ObligationError,
    ObligationKind, ScratchRoot, StoreCaps, StoreRegion, under_obligation,
};
use forl_types::{Digest32, Refusal, RefusalAdapterError};
use std::fmt;

/// Why a job of the writer did not do what it was asked.
#[derive(Debug)]
pub enum WriteError {
    /// The job has no budget (919), the quota of its disk refuses the commit (903), or the job was cancelled. In the last
    /// case an earlier commit of the job stands: ask the log before you try again.
    Budget(BudgetError),
    Store(StoreError),
    /// The job was cancelled before this commit began, and nothing of it was written.
    Stopped(CancelKind),
    /// The region takes no obligation, and nothing was written.
    NotOpened(String),
}

impl WriteError {
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RefusalAdapterError> {
        match self {
            Self::Budget(error) => Ok(error.refusal().cloned()),
            Self::Store(error) => error.to_refusal(),
            Self::Stopped(_) | Self::NotOpened(_) => Ok(None),
        }
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Budget(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
            Self::Stopped(kind) => write!(f, "cancelled before the commit began: {kind:?}"),
            Self::NotOpened(reason) => write!(f, "the commit was not begun: {reason}"),
        }
    }
}

impl std::error::Error for WriteError {}

impl From<BudgetError> for WriteError {
    fn from(error: BudgetError) -> Self {
        Self::Budget(error)
    }
}

impl From<StoreError> for WriteError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// Run `job` as the writer of `journal`, in `StoreRegion` and with its capabilities. Without a budget it is refused (919). The
/// bytes that it writes count against the quota of `$BIG_SCRATCH`, where logs and blobs live.
///
/// The journal is released when the job ends.
pub fn write_job<T, J>(
    runtime: &ForlRuntime,
    budget: Option<JobBudget>,
    mut journal: Journal,
    job: J,
) -> Result<T, WriteError>
where
    T: Send + 'static,
    J: AsyncFnOnce(&mut Writer<'_>) -> Result<T, WriteError> + 'static,
{
    runtime.block_on_job(budget, StoreRegion, move |cx, budget| async move {
        let mut ledger = BudgetLedger::new(Some(budget), 1)?;
        let mut writer = Writer {
            journal: &mut journal,
            cx: &cx,
            meter: CxMeter::begin(&mut ledger, &cx)?,
        };
        job(&mut writer).await
    })?
}

/// What a job of [`write_job`] writes with.
pub struct Writer<'a> {
    journal: &'a mut Journal,
    cx: &'a Cx<StoreCaps>,
    meter: CxMeter<'a, StoreCaps>,
}

impl Writer<'_> {
    pub fn head(&self) -> Anchor {
        self.journal.head()
    }

    /// [`Journal::append`].
    pub async fn append(
        &mut self,
        expected: Anchor,
        meta: Metadata,
        bytes: &[u8],
    ) -> Result<Anchor, WriteError> {
        let size = self.journal.size_of(&meta, bytes);
        self.commit(size, |journal| journal.append(expected, meta, bytes))
            .await
    }

    /// [`Journal::append_coupled`].
    pub async fn append_coupled(
        &mut self,
        expected: Anchor,
        log: &LogId,
        operation: Digest32,
        event: &CoupledEvent,
        meta: Metadata,
        payload: &[u8],
    ) -> Result<CutRecordRef, WriteError> {
        let (meta, bytes) = crate::cut::envelope(log, operation, event, meta, payload)?;
        let anchor = self.append(expected, meta, &bytes).await?;
        let log = log.clone();
        Ok(CutRecordRef { log, anchor })
    }

    /// [`Journal::publish_checkpoint`].
    pub async fn publish_checkpoint(
        &mut self,
        projection: Option<Digest32>,
    ) -> Result<Checkpoint, WriteError> {
        let size = self.journal.checkpoint(projection).encode().len() + 32;
        self.commit(size as u64, |journal| {
            journal.publish_checkpoint(projection)
        })
        .await
    }

    /// Do one commit that writes `size` bytes at most. `work` never waits, so nobody can stop it half way: a cancellation is
    /// heard before it or after it, and the record is there with its digest or is not there.
    async fn commit<T>(
        &mut self,
        size: u64,
        work: impl FnOnce(&mut Journal) -> Result<T, StoreError>,
    ) -> Result<T, WriteError> {
        self.meter.charge_scratch(ScratchRoot::BigScratch, size)?;
        let journal = &mut *self.journal;
        let done = under_obligation(self.cx, ObligationKind::Transaction, async {
            work(journal)
        });
        done.await.map_err(|error| match error {
            ObligationError::Stopped(kind) => WriteError::Stopped(kind),
            ObligationError::NotOpened(reason) => WriteError::NotOpened(reason),
            ObligationError::Work(error) => WriteError::Store(error),
        })
    }
}
