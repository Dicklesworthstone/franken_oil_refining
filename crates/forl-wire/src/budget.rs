//! S0 `JobBudgetDecl` mirror of `forl-runtime`'s §58.5 `JobBudget` (P1 ruling S1 G02-44; BD-045).
//!
//! `xtask check-budget-parity` compares the three declarations below with the runtime's, field by field.

use crate::codec::{FrameReader, frame};
use crate::error::WireError;
use forl_types::{CanonicalRecord, WorkUnits};

pub const BUDGET_DECL_SCHEMA: &str = "forl.wire.job-budget.v1";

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
    /// A budget declares at least its cores, its memory and its time, and one attempt (§58.5).
    pub fn validate(&self) -> Result<(), WireError> {
        for (field, declared) in [
            ("cores", self.cores != 0),
            ("mem_bytes", self.mem_bytes != 0),
            ("wall_ns", self.wall_ns != 0),
            ("retries.max_attempts", self.retries.max_attempts != 0),
        ] {
            if !declared {
                return Err(WireError::Missing {
                    frame: BUDGET_DECL_SCHEMA,
                    field,
                });
            }
        }
        Ok(())
    }
}

impl CanonicalRecord for JobBudgetDecl {
    type Error = WireError;
    const SCHEMA: &'static str = BUDGET_DECL_SCHEMA;

    fn encode(&self) -> Vec<u8> {
        let mut out = frame(BUDGET_DECL_SCHEMA);
        out.field(&self.cores.to_le_bytes());
        out.field(&self.mem_bytes.to_le_bytes());
        out.field(&self.wall_ns.to_le_bytes());
        out.field(&self.work.0.to_le_bytes());
        out.field(&self.poll_quota.to_le_bytes());
        out.field(&[self.priority]);
        out.field(&self.retries.max_attempts.to_le_bytes());
        out.field(&self.scratch.build_ssd_bytes.to_le_bytes());
        out.field(&self.scratch.big_scratch_bytes.to_le_bytes());
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = FrameReader::open(BUDGET_DECL_SCHEMA, bytes)?;
        let budget = Self {
            cores: u16::from_le_bytes(r.fixed("cores")?),
            mem_bytes: u64::from_le_bytes(r.fixed("mem_bytes")?),
            wall_ns: u64::from_le_bytes(r.fixed("wall_ns")?),
            work: WorkUnits(u64::from_le_bytes(r.fixed("work")?)),
            poll_quota: u32::from_le_bytes(r.fixed("poll_quota")?),
            priority: u8::from_le_bytes(r.fixed("priority")?),
            retries: RetryPolicyDecl {
                max_attempts: u32::from_le_bytes(r.fixed("retries.max_attempts")?),
            },
            scratch: ScratchQuotaDecl {
                build_ssd_bytes: u64::from_le_bytes(r.fixed("scratch.build_ssd_bytes")?),
                big_scratch_bytes: u64::from_le_bytes(r.fixed("scratch.big_scratch_bytes")?),
            },
        };
        r.finish()?;
        budget.validate()?;
        Ok(budget)
    }
}
