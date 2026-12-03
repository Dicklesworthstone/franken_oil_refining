//! S0 `JobBudgetDecl` mirror of `forl-runtime`'s §58.5 `JobBudget` (P1 ruling S1 G02-44; BD-045).

use forl_types::{DecodeErrorKind, Decoder, Encoder, WorkUnits};
use std::fmt;

pub const BUDGET_DECL_SCHEMA: &str = "forl.wire.job-budget.v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    InvalidBudget {
        field: &'static str,
        detail: &'static str,
    },
    MissingRequired {
        field: &'static str,
    },
    Decode(String),
    DigestMismatch {
        expected: forl_types::Digest32,
        actual: forl_types::Digest32,
    },
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBudget { field, detail } => {
                write!(f, "invalid job budget {field}: {detail}")
            }
            Self::MissingRequired { field } => write!(f, "missing required wire field: {field}"),
            Self::Decode(msg) => write!(f, "wire decode rejected: {msg}"),
            Self::DigestMismatch { expected, actual } => {
                write!(
                    f,
                    "wire digest mismatch: asserted {expected}, recomputed {actual}"
                )
            }
        }
    }
}

impl std::error::Error for WireError {}

/// S0 mirror of `forl_runtime::RetryPolicy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryPolicyDecl {
    pub max_attempts: u32,
}

/// S0 mirror of `forl_runtime::ScratchQuota`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScratchQuotaDecl {
    pub build_ssd_bytes: u64,
    pub big_scratch_bytes: u64,
}

/// S0 mirror of `forl_runtime::JobBudgetDecl` (§58.5; P1 ruling S1 G02-44).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobBudgetDecl {
    pub cores: u16,
    pub mem_bytes: u64,
    pub wall_ns: u64,
    pub work: WorkUnits,
    pub poll_quota: u32,
    pub priority: u8,
    pub retries: RetryPolicyDecl,
    pub scratch: ScratchQuotaDecl,
}

impl JobBudgetDecl {
    pub fn validate(&self) -> Result<(), WireError> {
        if self.cores == 0 {
            return Err(WireError::InvalidBudget {
                field: "cores",
                detail: "must be > 0",
            });
        }
        if self.mem_bytes == 0 {
            return Err(WireError::InvalidBudget {
                field: "mem_bytes",
                detail: "must be > 0",
            });
        }
        if self.wall_ns == 0 {
            return Err(WireError::InvalidBudget {
                field: "wall_ns",
                detail: "must be > 0",
            });
        }
        if self.retries.max_attempts == 0 {
            return Err(WireError::InvalidBudget {
                field: "retries.max_attempts",
                detail: "must be >= 1",
            });
        }
        Ok(())
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(BUDGET_DECL_SCHEMA.as_bytes());
        enc.field(&self.cores.to_le_bytes());
        enc.field(&self.mem_bytes.to_le_bytes());
        enc.field(&self.wall_ns.to_le_bytes());
        enc.field(&self.work.0.to_le_bytes());
        enc.field(&self.poll_quota.to_le_bytes());
        enc.field(&[self.priority]);
        enc.field(&self.retries.max_attempts.to_le_bytes());
        enc.field(&self.scratch.build_ssd_bytes.to_le_bytes());
        enc.field(&self.scratch.big_scratch_bytes.to_le_bytes());
        enc.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut d = Decoder::new(BUDGET_DECL_SCHEMA, bytes);
        if d.text().map_err(|e| WireError::Decode(e.to_string()))? != BUDGET_DECL_SCHEMA {
            return Err(WireError::Decode(
                d.error(DecodeErrorKind::UnknownVersion).to_string(),
            ));
        }
        let cores = u16::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let mem_bytes =
            u64::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let wall_ns = u64::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let work = WorkUnits(u64::from_le_bytes(
            d.fixed().map_err(|e| WireError::Decode(e.to_string()))?,
        ));
        let poll_quota =
            u32::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let priority = d
            .fixed::<1>()
            .map_err(|e| WireError::Decode(e.to_string()))?[0];
        let max_attempts =
            u32::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let build_ssd_bytes =
            u64::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        let big_scratch_bytes =
            u64::from_le_bytes(d.fixed().map_err(|e| WireError::Decode(e.to_string()))?);
        d.finish().map_err(|e| WireError::Decode(e.to_string()))?;
        let decl = Self {
            cores,
            mem_bytes,
            wall_ns,
            work,
            poll_quota,
            priority,
            retries: RetryPolicyDecl { max_attempts },
            scratch: ScratchQuotaDecl {
                build_ssd_bytes,
                big_scratch_bytes,
            },
        };
        decl.validate()?;
        Ok(decl)
    }
}
