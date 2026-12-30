//! FORL runtime (S1, Piperack; BD-033): the sole crate naming `asupersync =0.7.0`.
//!
//! Provides:
//! - Validated `JobBudget` declarations and cumulative `BudgetLedger` accounting (`budget`);
//! - Files on a job's scratch disks, charged before they are written (`scratch`);
//! - Typed §58.4 region rows with their capabilities, and the narrowing of a context to its region (`regions`);
//! - `ForlRuntime`, which runs each job in its region, `CxMeter`, §58.6 cancellation mapping, OS/lab entropy
//!   binding and 719 attestation, strict-entropy world-step guard, work under an open obligation, and
//!   cancel-atomic two-phase commit (`cx`);
//! - A question to a server that ends with the job, the `rest_for_one` supervisor of the root region, the preflight on the stack
//!   lock and the fence between worker generations (`clauses`);
//! - C0 cross-ISA keyed Philox4x32-10 seed tree (`seed_tree`);
//! - `LabRuntime` / `DporExplorer` harness and X2 #34 fixed-lane coverage ratchet (`lab`).
#![forbid(unsafe_code)]

mod budget;
mod clauses;
mod cx;
mod lab;
mod regions;
mod scratch;
mod seed_tree;

pub use asupersync::cx::{CapSet, CpuCx, Cx, ScopedCpu, ScopedCpuError, cap};
pub use asupersync::gen_server::{GenServer, GenServerRef, Reply};
pub use asupersync::lab::{LabConfig, LabRuntime};
pub use asupersync::record::{ObligationAbortReason, ObligationKind, region::RegionState};
pub use asupersync::runtime::{RootDrainOutcome, RootDrainReport};
pub use asupersync::supervision::{
    ManagedChildFactory, ManagedGeneration, ManagedRestartMode, ManagedSupervisor,
    ManagedSupervisorBindError, ManagedSupervisorReport,
};
pub use asupersync::types::{
    Budget as AsupersyncBudget, CancelKind, CancelReason, Outcome, RegionId, Time,
};
pub use asupersync::util::{
    DetEntropy, EntropySource, OsEntropy, StrictEntropyGuard, strict_entropy_enabled,
};

pub use budget::*;
pub use clauses::*;
pub use cx::*;
pub use lab::*;
pub use regions::*;
pub use scratch::*;
pub use seed_tree::*;
