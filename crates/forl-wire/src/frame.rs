//! Process-boundary frames (`WorkRequest`, `CheckedReceipt`, `QualifiedOutcome`) and
//! `stack_lock_preflight` (X2 #126; §56, §58.6, §62.6; BD-045).

use crate::budget::{JobBudgetDecl, WireError};
use forl_types::{DecodeErrorKind, Decoder, Digest32, Encoder, Refusal, RegistryError};

pub const WORK_REQUEST_SCHEMA: &str = "forl.wire.work-request.v1";
pub const CHECKED_RECEIPT_SCHEMA: &str = "forl.wire.checked-receipt.v1";

/// Crate raiser identity registered in `registries/refusals.toml` (INV-OWN-07).
pub const RAISED_BY: &str = "forl-wire";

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

/// Budgeted work request crossing a process or island boundary (§62.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRequest {
    pub worker_generation: u64,
    pub stack_lock: Digest32,
    pub catalogue: Digest32,
    pub budget: JobBudgetDecl,
    pub operation: String,
    pub input_digest: Digest32,
}

impl WorkRequest {
    pub fn validate(&self) -> Result<(), WireError> {
        self.budget.validate()?;
        if self.operation.trim().is_empty() {
            return Err(WireError::MissingRequired { field: "operation" });
        }
        Ok(())
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(WORK_REQUEST_SCHEMA.as_bytes());
        enc.field(&self.worker_generation.to_le_bytes());
        enc.field(self.stack_lock.as_bytes());
        enc.field(self.catalogue.as_bytes());
        enc.field(&self.budget.encode());
        enc.field(self.operation.as_bytes());
        enc.field(self.input_digest.as_bytes());
        enc.into_bytes()
    }

    #[must_use]
    pub fn request_id(&self) -> Digest32 {
        Digest32::of(WORK_REQUEST_SCHEMA, &self.encode())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut d = Decoder::new(WORK_REQUEST_SCHEMA, bytes);
        if d.text().map_err(|e| WireError::Decode(e.to_string()))? != WORK_REQUEST_SCHEMA {
            return Err(WireError::Decode(
                d.error(DecodeErrorKind::UnknownVersion).to_string(),
            ));
        }
        let worker_generation =
            u64::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let stack_lock =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let catalogue =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let budget =
            JobBudgetDecl::decode(d.field().map_err(|e| WireError::Decode(e.to_string()))?)?;
        let operation = d
            .text()
            .map_err(|e| WireError::Decode(e.to_string()))?
            .to_owned();
        if operation.trim().is_empty() {
            return Err(WireError::MissingRequired { field: "operation" });
        }
        let input_digest =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        d.finish().map_err(|e| WireError::Decode(e.to_string()))?;
        Ok(Self {
            worker_generation,
            stack_lock,
            catalogue,
            budget,
            operation,
            input_digest,
        })
    }
}

/// Qualified terminal outcome of every [`WorkRequest`] (§58.6, §62.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QualifiedOutcome {
    Completed {
        output_digest: Digest32,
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
    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        match self {
            Self::Completed { output_digest } => {
                enc.field(&[0]);
                enc.field(output_digest.as_bytes());
            }
            Self::Cancelled {
                resumable_checkpoint,
            } => {
                enc.field(&[1]);
                match resumable_checkpoint {
                    None => enc.field(&[]),
                    Some(d) => enc.field(d.as_bytes()),
                }
            }
            Self::Refused {
                code,
                subcase,
                detail,
            } => {
                enc.field(&[2]);
                enc.field(&code.to_le_bytes());
                match subcase {
                    None => enc.field(&[0]),
                    Some(s) => {
                        enc.field(&[1]);
                        enc.field(s.as_bytes());
                    }
                }
                enc.field(detail.as_bytes());
            }
            Self::Indeterminate { query } => {
                enc.field(&[3]);
                enc.field(query.as_bytes());
            }
        }
    }

    pub(crate) fn decode_from(d: &mut Decoder<'_>) -> Result<Self, WireError> {
        let tag = d
            .fixed::<1>()
            .map_err(|e| WireError::Decode(e.to_string()))?[0];
        match tag {
            0 => {
                let output_digest =
                    Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
                Ok(Self::Completed { output_digest })
            }
            1 => {
                let cp = match d.field().map_err(|e| WireError::Decode(e.to_string()))? {
                    [] => None,
                    raw => {
                        let arr: [u8; 32] = raw.try_into().map_err(|_| {
                            WireError::Decode("invalid checkpoint digest len".into())
                        })?;
                        Some(Digest32::from_bytes(arr))
                    }
                };
                Ok(Self::Cancelled {
                    resumable_checkpoint: cp,
                })
            }
            2 => {
                let code =
                    u16::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
                let subcase = match d
                    .fixed::<1>()
                    .map_err(|e| WireError::Decode(e.to_string()))?[0]
                {
                    0 => None,
                    1 => {
                        let sub = d.text().map_err(|e| WireError::Decode(e.to_string()))?;
                        if sub.is_empty() {
                            return Err(WireError::Decode(
                                "empty subcase with Some presence tag".into(),
                            ));
                        }
                        Some(sub.to_owned())
                    }
                    _ => return Err(WireError::Decode("invalid subcase presence tag".into())),
                };
                let detail = d
                    .text()
                    .map_err(|e| WireError::Decode(e.to_string()))?
                    .to_owned();
                Ok(Self::Refused {
                    code,
                    subcase,
                    detail,
                })
            }
            3 => {
                let query = d
                    .text()
                    .map_err(|e| WireError::Decode(e.to_string()))?
                    .to_owned();
                if query.trim().is_empty() {
                    return Err(WireError::MissingRequired { field: "query" });
                }
                Ok(Self::Indeterminate { query })
            }
            _ => Err(WireError::Decode("unknown QualifiedOutcome tag".into())),
        }
    }
}

/// Checked reply to every [`WorkRequest`] carrying derived integrity identity (§62.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedReceipt {
    pub request_id: Digest32,
    pub worker_generation: u64,
    pub stack_lock: Digest32,
    pub catalogue: Digest32,
    pub budget: JobBudgetDecl,
    pub outcome: QualifiedOutcome,
}

impl CheckedReceipt {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(CHECKED_RECEIPT_SCHEMA.as_bytes());
        enc.field(self.request_id.as_bytes());
        enc.field(&self.worker_generation.to_le_bytes());
        enc.field(self.stack_lock.as_bytes());
        enc.field(self.catalogue.as_bytes());
        enc.field(&self.budget.encode());
        self.outcome.encode_into(&mut enc);
        enc.into_bytes()
    }

    #[must_use]
    pub fn receipt_id(&self) -> Digest32 {
        Digest32::of(CHECKED_RECEIPT_SCHEMA, &self.encode())
    }

    pub fn decode_and_verify(asserted_id: Digest32, bytes: &[u8]) -> Result<Self, WireError> {
        let receipt = Self::decode(bytes)?;
        let recomputed = receipt.receipt_id();
        if recomputed != asserted_id {
            return Err(WireError::DigestMismatch {
                expected: asserted_id,
                actual: recomputed,
            });
        }
        Ok(receipt)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut d = Decoder::new(CHECKED_RECEIPT_SCHEMA, bytes);
        if d.text().map_err(|e| WireError::Decode(e.to_string()))? != CHECKED_RECEIPT_SCHEMA {
            return Err(WireError::Decode(
                d.error(DecodeErrorKind::UnknownVersion).to_string(),
            ));
        }
        let request_id =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let worker_generation =
            u64::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let stack_lock =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let catalogue =
            Digest32::from_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let budget =
            JobBudgetDecl::decode(d.field().map_err(|e| WireError::Decode(e.to_string()))?)?;
        let outcome = QualifiedOutcome::decode_from(&mut d)?;
        d.finish().map_err(|e| WireError::Decode(e.to_string()))?;
        Ok(Self {
            request_id,
            worker_generation,
            stack_lock,
            catalogue,
            budget,
            outcome,
        })
    }
}
