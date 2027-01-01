//! Check a complete ordered run against the schedule supplied by its caller (BD-056).
use crate::integrity::IntegrityFault;
use crate::unit_step::{UnitStepError, UnitStepReceipt};
use forl_types::{Digest32, Encoder, SimTimeNs, UnitId};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScheduledStep {
    pub unit: UnitId,
    pub step: SimTimeNs,
}

/// The sequence is the number of accepted closes, starting at one; the digest
/// commits to the schedule and every unit-step receipt in the declared order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunEnd {
    pub sequence: u64,
    pub digest: Digest32,
}

#[derive(Debug, Eq, PartialEq)]
pub enum RunFault {
    DuplicateInSchedule(ScheduledStep),
    Missing(ScheduledStep),
    Unexpected {
        expected: Option<ScheduledStep>,
        actual: ScheduledStep,
    },
    /// The step broke a law of conservation.
    Integrity {
        expected: Option<ScheduledStep>,
        fault: IntegrityFault,
    },
    /// The step could not be audited, which is no pass either.
    FailedAudit {
        expected: Option<ScheduledStep>,
        error: UnitStepError,
    },
    EndMismatch {
        expected: RunEnd,
        actual: RunEnd,
    },
}

pub struct ClosureRun<'a> {
    schedule: &'a [ScheduledStep],
    count: usize,
    head: Digest32,
}

impl<'a> ClosureRun<'a> {
    /// An explicitly empty schedule has a defined end. A schedule must always
    /// be supplied by the caller, independently of the receipts under review.
    pub fn start(schedule: &'a [ScheduledStep]) -> Result<Self, RunFault> {
        let mut seen = BTreeSet::new();
        let mut encoded = Encoder::new();
        encoded.field(&(schedule.len() as u64).to_le_bytes());
        for key in schedule {
            if !seen.insert(key) {
                return Err(RunFault::DuplicateInSchedule(key.clone()));
            }
            encoded.field(key.unit.as_str().as_bytes());
            encoded.field(&key.step.0.to_le_bytes());
        }
        let head = Digest32::of(
            "forl.closure-schedule.provisional.v1",
            &encoded.into_bytes(),
        );
        Ok(Self {
            schedule,
            count: 0,
            head,
        })
    }

    /// Consumes the old state so a rejected event cannot be skipped and the
    /// same verifier subsequently completed.
    pub fn record(mut self, receipt: &UnitStepReceipt) -> Result<Self, RunFault> {
        let expected = self.schedule.get(self.count);
        if expected != Some(receipt.key()) {
            return Err(RunFault::Unexpected {
                expected: expected.cloned(),
                actual: receipt.key().clone(),
            });
        }
        self.count += 1;
        let mut encoded = Encoder::new();
        encoded.field(self.head.as_bytes());
        encoded.field(&(self.count as u64).to_le_bytes());
        encoded.field(receipt.digest().as_bytes());
        self.head = Digest32::of("forl.closure-run.provisional.v1", &encoded.into_bytes());
        Ok(self)
    }

    pub fn close(self) -> Result<RunEnd, RunFault> {
        if let Some(key) = self.schedule.get(self.count) {
            return Err(RunFault::Missing(key.clone()));
        }
        Ok(RunEnd {
            sequence: self.count as u64,
            digest: self.head,
        })
    }
}

/// Consume fresh unit audits in order. The first failed audit, missing event or
/// unexpected event ends verification. The caller supplies the retained end
/// witness independently of the sequence being checked.
pub fn verify_closure_run(
    schedule: &[ScheduledStep],
    end: RunEnd,
    audits: impl IntoIterator<Item = Result<UnitStepReceipt, UnitStepError>>,
) -> Result<(), RunFault> {
    let mut run = ClosureRun::start(schedule)?;
    for item in audits {
        let receipt = item.map_err(|error| {
            let expected = schedule.get(run.count).cloned();
            let unit = expected.as_ref().map(|step| &step.unit);
            match IntegrityFault::new(error.refusal_code(), unit, &error) {
                Some(fault) => RunFault::Integrity { expected, fault },
                None => RunFault::FailedAudit { expected, error },
            }
        })?;
        run = run.record(&receipt)?;
    }
    let actual = run.close()?;
    if actual != end {
        return Err(RunFault::EndMismatch {
            expected: end,
            actual,
        });
    }
    Ok(())
}
