//! Why there is no result.

use forl_claim::{ClaimError, MethodMismatch, MethodObservableKey, SampleId};
use forl_qty::QtyError;
use forl_types::{Refusal, RefusalAdapterError, SimTimeNs};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LabError {
    /// A result of one method was held against a specification of another, or of another edition.
    Mismatch(MethodMismatch),
    /// This protocol waits: its method has no row in the table, or no model here. No other edition stands in for it.
    Pending {
        asked: MethodObservableKey,
        lacks: &'static str,
    },
    /// The model needs a number that nobody brought along. None is put in its place.
    Missing { of: String, input: &'static str },
    /// The model's card does not hold for what the sample is made of.
    OutsideCard(QtyError),
    /// A prediction that was not sealed before its result was there.
    Late {
        sealed_at: SimTimeNs,
        available: SimTimeNs,
    },
    /// A result of a sample for which this receipt predicts nothing, or whose receipt is not in the book. Its own prediction was never
    /// sealed, which is as good as late.
    Unsealed { sample: SampleId },
    /// A seal with a time before that of the last one.
    Backdated { now: SimTimeNs, last: SimTimeNs },
    /// The claim could not be built.
    Claim(ClaimError),
    /// A crate below refused, and its refusal goes on as it is.
    Relayed(Refusal),
    /// A row of the table that says nothing this crate could go by.
    Row { edition: String, what: &'static str },
    /// The model and its card do not fit together, or the sample is not one that the model can read.
    Model { card: String, what: String },
    /// A measurement predicts nothing, so nobody seals one.
    Measured,
}

impl LabError {
    /// The registered refusal (§60.9). An error without a row there says so instead of inventing a code.
    pub fn refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        let what = self.to_string();
        let refusal = match self {
            Self::Mismatch(_) => {
                Refusal::new(113, Some("method_observable_mismatch"), "forl-lab", what)
            }
            Self::Pending { .. } | Self::Missing { .. } => {
                Refusal::new(506, None, "forl-lab", what)
            }
            Self::Late { .. } | Self::Unsealed { .. } | Self::Backdated { .. } => {
                Refusal::new(510, Some("prediction_receipt_late"), "forl-lab", what)
            }
            Self::OutsideCard(error) => return Refusal::try_from(error),
            Self::Claim(error) => return error.refusal(),
            Self::Relayed(refusal) => return Ok(refusal.clone()),
            Self::Row { .. } | Self::Model { .. } | Self::Measured => {
                let kind = "LabError";
                return Err(RefusalAdapterError::Unregistered { kind, what });
            }
        };
        Ok(refusal?)
    }
}

impl From<MethodMismatch> for LabError {
    fn from(error: MethodMismatch) -> Self {
        Self::Mismatch(error)
    }
}

impl From<ClaimError> for LabError {
    fn from(error: ClaimError) -> Self {
        Self::Claim(error)
    }
}

impl fmt::Display for LabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mismatch(error) => error.fmt(f),
            Self::Pending { asked, lacks } => {
                write!(f, "test_method_id: {asked} is Pending, it has no {lacks}")
            }
            Self::Missing { of, input } => write!(f, "{input}: nobody says it of {of}"),
            Self::OutsideCard(error) => error.fmt(f),
            Self::Late {
                sealed_at: SimTimeNs(sealed),
                available: SimTimeNs(there),
            } => write!(
                f,
                "sealed at {sealed} ns, and the result was there at {there} ns"
            ),
            Self::Unsealed { sample } => {
                let sample = sample.as_str();
                write!(
                    f,
                    "nothing was sealed for sample {sample} before its result"
                )
            }
            Self::Backdated {
                now: SimTimeNs(now),
                last: SimTimeNs(last),
            } => write!(f, "a seal at {now} ns after one at {last} ns"),
            Self::Claim(error) => error.fmt(f),
            Self::Relayed(refusal) => f.write_str(refusal.what()),
            Self::Row { edition, what } => write!(f, "test method {edition}: {what}"),
            Self::Model { card, what } => write!(f, "{card}: {what}"),
            Self::Measured => f.write_str("a measurement is no prediction"),
        }
    }
}

impl std::error::Error for LabError {}
