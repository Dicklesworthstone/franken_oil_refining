//! What crosses a process boundary: a `WorkRequest` goes out, a `CheckedReceipt` comes back, and the caller holds a
//! `QualifiedOutcome` (§56, §58.6, §62.6; BD-045). `stack_lock_preflight` is the comparison that a receiver makes first
//! (X2 #126).
//!
//! A success carries the receipt of the job, and a receipt says how its job ended. So that this ends somewhere, a
//! receipt holds an [`OutcomeSummary`], which holds no receipt.

use crate::budget::JobBudgetDecl;
use crate::codec::{
    FrameReader, frame, present, put_named_digests, put_optional_digest, put_optional_text, worded,
};
use crate::error::{RAISED_BY, WireError};
use crate::receipt::{ReproducibilityReceipt, RunResult, declared_none};
use forl_types::{
    CanonicalRecord, DecodeErrorKind, Digest32, DigestMismatch, Refusal, RegistryError, RowStatus,
    refusal_catalogue,
};
use std::collections::BTreeMap;

pub const WORK_REQUEST_SCHEMA: &str = "forl.wire.work-request.v1";
pub const OUTCOME_SUMMARY_SCHEMA: &str = "forl.wire.outcome-summary.v1";
pub const CHECKED_RECEIPT_SCHEMA: &str = "forl.wire.checked-receipt.v1";
pub const QUALIFIED_OUTCOME_SCHEMA: &str = "forl.wire.qualified-outcome.v1";

/// Pure S0 preflight verdict before allocating worker state (X2 #126).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreflightVerdict {
    Admitted,
    /// Maps to FORL-REF-901 (`stack_lock_mismatch`, exit 8) by the receiver.
    StackLockMismatch {
        admitted: Digest32,
        presented: Digest32,
    },
    /// Maps to FORL-REF-915 (`forl_catalogue_changed`, exit 6) by the receiver.
    CatalogueChanged {
        admitted: Digest32,
        presented: Digest32,
    },
}

impl PreflightVerdict {
    /// Convert a rejected preflight verdict into its registered §60.9 [`Refusal`] raised by
    /// `forl-wire` (`901 stack_lock_mismatch` exit 8 or `915 forl_catalogue_changed` exit 6).
    /// Returns `Ok(None)` when admitted.
    pub fn into_refusal(self) -> Result<Option<Refusal>, RegistryError> {
        match self {
            Self::Admitted => Ok(None),
            Self::StackLockMismatch {
                admitted,
                presented,
            } => Refusal::new(
                901,
                None,
                RAISED_BY,
                format!("stack lock mismatch: admitted {admitted}, presented {presented}"),
            )
            .map(Some),
            Self::CatalogueChanged {
                admitted,
                presented,
            } => Refusal::new(
                915,
                None,
                RAISED_BY,
                format!("catalogue digest changed: admitted {admitted}, presented {presented}"),
            )
            .map(Some),
        }
    }
}

/// Single pure S0 digest preflight shared by runtime, workers, and islands (X2 #126).
#[must_use]
pub fn stack_lock_preflight(
    admitted_stack_lock: Digest32,
    presented_stack_lock: Digest32,
    admitted_catalogue: Digest32,
    presented_catalogue: Digest32,
) -> PreflightVerdict {
    if admitted_stack_lock != presented_stack_lock {
        return PreflightVerdict::StackLockMismatch {
            admitted: admitted_stack_lock,
            presented: presented_stack_lock,
        };
    }
    if admitted_catalogue != presented_catalogue {
        return PreflightVerdict::CatalogueChanged {
            admitted: admitted_catalogue,
            presented: presented_catalogue,
        };
    }
    PreflightVerdict::Admitted
}

/// Budgeted work request crossing a process or island boundary (§62.6). The body itself travels beside the frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRequest {
    pub worker_generation: u64,
    pub stack_lock: Digest32,
    pub catalogue: Digest32,
    pub budget: JobBudgetDecl,
    pub operation: String,
    /// The digest of the operation's own arguments.
    pub body: Digest32,
    /// What the operation reads besides its arguments, by name.
    pub inputs: BTreeMap<String, Digest32>,
}

impl WorkRequest {
    pub fn validate(&self) -> Result<(), WireError> {
        present(WORK_REQUEST_SCHEMA, "stack_lock", self.stack_lock)?;
        present(WORK_REQUEST_SCHEMA, "catalogue", self.catalogue)?;
        self.budget.validate()?;
        worded(WORK_REQUEST_SCHEMA, "operation", &self.operation)?;
        present(WORK_REQUEST_SCHEMA, "body", self.body)?;
        for (name, digest) in &self.inputs {
            worded(WORK_REQUEST_SCHEMA, "inputs", name)?;
            present(WORK_REQUEST_SCHEMA, "inputs", *digest)?;
        }
        Ok(())
    }

    #[must_use]
    pub fn request_id(&self) -> Digest32 {
        Digest32::of(WORK_REQUEST_SCHEMA, &self.encode())
    }
}

impl CanonicalRecord for WorkRequest {
    type Error = WireError;
    const SCHEMA: &'static str = WORK_REQUEST_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(WORK_REQUEST_SCHEMA);
        out.field(&self.worker_generation.to_le_bytes());
        out.field(self.stack_lock.as_bytes());
        out.field(self.catalogue.as_bytes());
        out.field(&self.budget.encode());
        out.field(self.operation.as_bytes());
        out.field(self.body.as_bytes());
        put_named_digests(&mut out, &self.inputs);
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(WORK_REQUEST_SCHEMA, bytes)?;
        let request = Self {
            worker_generation: u64::from_le_bytes(r.fixed("worker_generation")?),
            stack_lock: r.digest("stack_lock")?,
            catalogue: r.digest("catalogue")?,
            budget: JobBudgetDecl::decode(r.nested("budget")?)?,
            operation: r.text("operation")?.to_owned(),
            body: r.digest("body")?,
            inputs: r.named_digests("inputs")?,
        };
        r.finish()?;
        request.validate()?;
        Ok(request)
    }
}

/// How a job ended, in a value that holds no receipt: what a [`CheckedReceipt`] says of it (X2 #60).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutcomeSummary {
    Completed {
        output_digest: Digest32,
    },
    Cancelled {
        resumable_checkpoint: Option<Digest32>,
    },
    Refused {
        code: u16,
        subcase: Option<String>,
    },
    /// Something outside may or may not have happened. `query` is the question that settles it before any retry.
    Indeterminate {
        query: String,
    },
}

impl OutcomeSummary {
    pub fn validate(&self) -> Result<(), WireError> {
        match self {
            Self::Completed { output_digest } => {
                present(OUTCOME_SUMMARY_SCHEMA, "output_digest", *output_digest)
            }
            Self::Cancelled {
                resumable_checkpoint: Some(digest),
            } => present(OUTCOME_SUMMARY_SCHEMA, "resumable_checkpoint", *digest),
            Self::Cancelled { .. } => Ok(()),
            Self::Refused { code, subcase } => {
                let no = |field, detail| {
                    Err(WireError::Invalid {
                        frame: OUTCOME_SUMMARY_SCHEMA,
                        field,
                        detail,
                    })
                };
                let row = refusal_catalogue()
                    .ok()
                    .and_then(|catalogue| catalogue.row(*code))
                    .filter(|row| matches!(row.status, RowStatus::Active | RowStatus::Proposed));
                match (row, subcase) {
                    (None, _) => no("code", "is not a refusal that anybody can raise"),
                    (Some(row), Some(key)) if row.subcases.iter().all(|known| known.key != key) => {
                        no("subcase", "is not registered under its code")
                    }
                    _ => Ok(()),
                }
            }
            Self::Indeterminate { query } => worded(OUTCOME_SUMMARY_SCHEMA, "query", query),
        }
    }
}

impl CanonicalRecord for OutcomeSummary {
    type Error = WireError;
    const SCHEMA: &'static str = OUTCOME_SUMMARY_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(OUTCOME_SUMMARY_SCHEMA);
        match self {
            Self::Completed { output_digest } => {
                out.field(b"Completed");
                out.field(output_digest.as_bytes());
            }
            Self::Cancelled {
                resumable_checkpoint,
            } => {
                out.field(b"Cancelled");
                put_optional_digest(&mut out, *resumable_checkpoint);
            }
            Self::Refused { code, subcase } => {
                out.field(b"Refused");
                out.field(&code.to_le_bytes());
                put_optional_text(&mut out, subcase.as_deref());
            }
            Self::Indeterminate { query } => {
                out.field(b"Indeterminate");
                out.field(query.as_bytes());
            }
        }
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(OUTCOME_SUMMARY_SCHEMA, bytes)?;
        let summary = match r.text("outcome")? {
            "Completed" => Self::Completed {
                output_digest: r.digest("output_digest")?,
            },
            "Cancelled" => Self::Cancelled {
                resumable_checkpoint: r.optional_digest("resumable_checkpoint")?,
            },
            "Refused" => Self::Refused {
                code: u16::from_le_bytes(r.fixed("code")?),
                subcase: r.optional_text("subcase")?,
            },
            "Indeterminate" => Self::Indeterminate {
                query: r.text("query")?.to_owned(),
            },
            other => {
                return Err(r.refuse("outcome", DecodeErrorKind::InvalidValue, Some(other)));
            }
        };
        r.finish()?;
        summary.validate()?;
        Ok(summary)
    }
}

/// The reply to every [`WorkRequest`]: which request it answers, how the job ended, and the receipt of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedReceipt {
    pub request_id: Digest32,
    pub worker_generation: u64,
    pub outcome: OutcomeSummary,
    pub receipt: ReproducibilityReceipt,
}

impl CheckedReceipt {
    /// The outcome and the receipt must tell of one job: a success has the receipt's output (505), and a job that did not
    /// complete has neither a run that passed nor an output.
    pub fn validate(&self) -> Result<(), WireError> {
        present(CHECKED_RECEIPT_SCHEMA, "request_id", self.request_id)?;
        self.outcome.validate()?;
        self.receipt.validate()?;
        match &self.outcome {
            OutcomeSummary::Completed { output_digest } => {
                same_digest(CHECKED_RECEIPT_SCHEMA, *output_digest, self.receipt.output)
            }
            _ if self.receipt.run.result == RunResult::Pass => Err(WireError::Invalid {
                frame: CHECKED_RECEIPT_SCHEMA,
                field: "receipt",
                detail: "says that the run passed, but the job did not complete",
            }),
            _ if self.receipt.output != declared_none("output") => Err(WireError::Invalid {
                frame: CHECKED_RECEIPT_SCHEMA,
                field: "output",
                detail: "is there, but the job did not complete",
            }),
            _ => Ok(()),
        }
    }

    #[must_use]
    pub fn receipt_id(&self) -> Digest32 {
        Digest32::of(CHECKED_RECEIPT_SCHEMA, &self.encode())
    }

    /// Whether this answers that request: its id (505), and unless it is a refusal, the same worker generation and a
    /// receipt under the request's locks, catalogue and budget. Without this check a valid receipt of another job would
    /// pass for the answer.
    ///
    /// A refusal says what the receiver has. 901, 904 and 915 are raised because that is not what the request names.
    pub fn answers(&self, request: &WorkRequest) -> Result<(), WireError> {
        self.request_id
            .verify(WORK_REQUEST_SCHEMA, &request.encode())
            .map_err(WireError::Digest)?;
        if matches!(self.outcome, OutcomeSummary::Refused { .. }) {
            return Ok(());
        }
        for (field, same) in [
            (
                "worker_generation",
                self.worker_generation == request.worker_generation,
            ),
            ("stack_lock", self.receipt.stack_lock == request.stack_lock),
            ("catalogue", self.receipt.catalogue == request.catalogue),
            ("job_budget", self.receipt.run.job_budget == request.budget),
        ] {
            if !same {
                return Err(WireError::Invalid {
                    frame: CHECKED_RECEIPT_SCHEMA,
                    field,
                    detail: "is not the request's",
                });
            }
        }
        Ok(())
    }

    /// Whether these are the bytes that the job put out. `tag` is the output's own schema (505).
    pub fn verify_output(&self, tag: &'static str, output: &[u8]) -> Result<(), WireError> {
        self.receipt
            .output
            .verify(tag, output)
            .map_err(WireError::Digest)
    }
}

impl CanonicalRecord for CheckedReceipt {
    type Error = WireError;
    const SCHEMA: &'static str = CHECKED_RECEIPT_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(CHECKED_RECEIPT_SCHEMA);
        out.field(self.request_id.as_bytes());
        out.field(&self.worker_generation.to_le_bytes());
        out.field(&self.outcome.encode());
        out.field(&self.receipt.encode());
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(CHECKED_RECEIPT_SCHEMA, bytes)?;
        let checked = Self {
            request_id: r.digest("request_id")?,
            worker_generation: u64::from_le_bytes(r.fixed("worker_generation")?),
            outcome: OutcomeSummary::decode(r.nested("outcome")?)?,
            receipt: ReproducibilityReceipt::decode(r.nested("receipt")?)?,
        };
        r.finish()?;
        checked.validate()?;
        Ok(checked)
    }
}

/// What a caller holds when a [`WorkRequest`] has ended (§58.6). The names of the variants are on the wire; the goldens
/// of BD-045 hold them, and another name is another schema version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QualifiedOutcome {
    Completed {
        output_digest: Digest32,
        receipt: Box<CheckedReceipt>,
    },
    Cancelled {
        resumable_checkpoint: Option<Digest32>,
    },
    Refused {
        code: u16,
        subcase: Option<String>,
        detail: String,
    },
    Indeterminate {
        query: String,
    },
}

impl QualifiedOutcome {
    /// The success that a checked receipt tells of. Any other receipt is no success.
    pub fn completed(receipt: CheckedReceipt) -> Result<Self, WireError> {
        let outcome = Self::Completed {
            output_digest: receipt.receipt.output,
            receipt: Box::new(receipt),
        };
        outcome.validate()?;
        Ok(outcome)
    }

    #[must_use]
    pub fn summary(&self) -> OutcomeSummary {
        match self {
            Self::Completed { output_digest, .. } => OutcomeSummary::Completed {
                output_digest: *output_digest,
            },
            Self::Cancelled {
                resumable_checkpoint,
            } => OutcomeSummary::Cancelled {
                resumable_checkpoint: *resumable_checkpoint,
            },
            Self::Refused { code, subcase, .. } => OutcomeSummary::Refused {
                code: *code,
                subcase: subcase.clone(),
            },
            Self::Indeterminate { query } => OutcomeSummary::Indeterminate {
                query: query.clone(),
            },
        }
    }

    pub fn validate(&self) -> Result<(), WireError> {
        self.summary().validate()?;
        let Self::Completed {
            output_digest,
            receipt,
        } = self
        else {
            return Ok(());
        };
        receipt.validate()?;
        match receipt.outcome {
            OutcomeSummary::Completed {
                output_digest: said,
            } => same_digest(QUALIFIED_OUTCOME_SCHEMA, *output_digest, said),
            _ => Err(WireError::Invalid {
                frame: QUALIFIED_OUTCOME_SCHEMA,
                field: "receipt",
                detail: "is of a job that did not complete",
            }),
        }
    }
}

impl CanonicalRecord for QualifiedOutcome {
    type Error = WireError;
    const SCHEMA: &'static str = QUALIFIED_OUTCOME_SCHEMA;

    /// The summary, then what only the outcome knows: the receipt of a success or the text of a refusal.
    fn encode(&self) -> Vec<u8> {
        let mut out = frame(QUALIFIED_OUTCOME_SCHEMA);
        out.field(&self.summary().encode());
        match self {
            Self::Completed { receipt, .. } => out.field(&receipt.encode()),
            Self::Refused { detail, .. } => out.field(detail.as_bytes()),
            Self::Cancelled { .. } | Self::Indeterminate { .. } => {}
        }
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(QUALIFIED_OUTCOME_SCHEMA, bytes)?;
        let outcome = match OutcomeSummary::decode(r.nested("outcome")?)? {
            OutcomeSummary::Completed { output_digest } => Self::Completed {
                output_digest,
                receipt: Box::new(CheckedReceipt::decode(r.nested("receipt")?)?),
            },
            OutcomeSummary::Cancelled {
                resumable_checkpoint,
            } => Self::Cancelled {
                resumable_checkpoint,
            },
            OutcomeSummary::Refused { code, subcase } => Self::Refused {
                code,
                subcase,
                detail: r.text("detail")?.to_owned(),
            },
            OutcomeSummary::Indeterminate { query } => Self::Indeterminate { query },
        };
        r.finish()?;
        outcome.validate()?;
        Ok(outcome)
    }
}

fn same_digest(tag: &'static str, asserted: Digest32, computed: Digest32) -> Result<(), WireError> {
    if asserted == computed {
        return Ok(());
    }
    Err(WireError::Digest(DigestMismatch {
        tag,
        asserted,
        computed,
    }))
}

/// Why the runtime stopped a job: asupersync's eleven `CancelKind`s, as plain data. `forl-runtime` maps its own type by
/// the same table (`map_cancel_kind`); neither crate may depend on the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelKindDto {
    User,
    Timeout,
    Deadline,
    PollQuota,
    CostBudget,
    FailFast,
    RaceLost,
    ParentCancelled,
    ResourceUnavailable,
    Shutdown,
    LinkedExit,
}

/// What the job had done outside itself when it was stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectState {
    /// Nothing outside the job changed.
    None,
    /// Something outside may have changed, and no commit was under way.
    Possible,
    /// A commit was under way.
    Committing,
}

impl CancelKindDto {
    /// §58.6's table. A stop during a commit is indeterminate whatever its reason. Only the four kinds that end a job
    /// from outside keep a checkpoint to resume from.
    #[must_use]
    pub fn outcome(self, effect: EffectState, checkpoint: Option<Digest32>) -> QualifiedOutcome {
        if effect == EffectState::Committing {
            return QualifiedOutcome::Indeterminate {
                query: "query_commit_anchor".into(),
            };
        }
        let refused = |code| QualifiedOutcome::Refused {
            code,
            subcase: None,
            detail: format!("the job was stopped: {self:?}"),
        };
        match self {
            Self::User | Self::Shutdown | Self::ParentCancelled | Self::LinkedExit => {
                QualifiedOutcome::Cancelled {
                    resumable_checkpoint: checkpoint,
                }
            }
            Self::Timeout | Self::Deadline | Self::RaceLost | Self::FailFast => {
                QualifiedOutcome::Cancelled {
                    resumable_checkpoint: None,
                }
            }
            Self::PollQuota | Self::CostBudget => refused(903),
            Self::ResourceUnavailable if effect == EffectState::Possible => refused(905),
            Self::ResourceUnavailable => refused(903),
        }
    }
}
