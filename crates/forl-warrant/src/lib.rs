//! `forl-warrant` (K1, pure, C0): §44 authority checker, decision-class `INV-WAR-12` validation,
//! and `NoAuthorityFlags` enforcement (`BD-080`, `invariants` feature).
//!
//! # Compile-Time Authority & Time-Axis Isolation (`INV-WAR-3`, `INV-TIME-04`)
//!
//! A `GymApproval` can never convert into an `AuthorityProof`:
//!
//! ```compile_fail,E0277
//! use forl_types::SeatId;
//! use forl_warrant::{AuthorityProof, GymApproval};
//!
//! let gym = GymApproval {
//!     season: "S1".into(),
//!     seat: SeatId::parse("seat-1").unwrap(),
//!     principal: "sim-op".into(),
//!     card: "card-1".into(),
//!     act: "HA-MOC-APPROVE".into(),
//! };
//! let _proof: AuthorityProof = gym.into();
//! ```
//!
//! A `GymApproval` can never convert into an `EffectIntent`:
//!
//! ```compile_fail,E0277
//! use forl_types::SeatId;
//! use forl_warrant::{EffectIntent, GymApproval};
//!
//! let gym = GymApproval {
//!     season: "S1".into(),
//!     seat: SeatId::parse("seat-1").unwrap(),
//!     principal: "sim-op".into(),
//!     card: "card-1".into(),
//!     act: "HA-MOC-APPROVE".into(),
//! };
//! let _intent: EffectIntent = gym.into();
//! ```
//!
//! A simulation-axis `VerifiedEffect<SimTimeNs>` cannot be passed to real-universe `check()`:
//!
//! ```compile_fail,E0308
//! use forl_types::{SimTimeNs, UtcInstant};
//! use forl_warrant::{
//!     AuthorityRoot, CumulativeState, EffectIntent, KillState, StopWorkState,
//!     VerifiedEffect, WarrantRegistry, check,
//! };
//!
//! fn mix(intent: &EffectIntent, effect: &VerifiedEffect<SimTimeNs>, reg: &WarrantRegistry) {
//!     let _ = check(
//!         intent,
//!         effect,
//!         AuthorityRoot::None,
//!         &CumulativeState::default(),
//!         UtcInstant(0),
//!         reg,
//!         &KillState::default(),
//!         &StopWorkState::default(),
//!     );
//! }
//! ```
#![forbid(unsafe_code)]

pub mod check;
pub mod classify;
pub mod envelope;
pub mod invariants;
pub mod types;

pub use check::{
    EpochCheckOutcome, MAX_A2_TOKEN_TTL_NS, check, refuse_reservation_conflict,
    verify_commit_epochs,
};
pub use classify::{ClassificationError, classify_effect};
pub use envelope::Envelope;
pub use invariants::{
    FlagLintPhase, FlagLiteralFinding, InvWar12Error, InvWar12Violation, WarrantRegistry,
    b4_unamended_fixture_classes, check_flag_literal_source, check_sod_at_commit,
    open_own_11_default_classes, validate_inv_war_12,
};
pub use types::{
    AgentPrincipal, ApproverSessionCert, AuthorityProof, AuthorityRoot, AuthorityUniverse,
    AutonomyLevel, CumulativeState, DecisionClass, DecisiveClaimRef, DelegationGrant,
    DemotionAction, DeploymentOption, EffectIntent, EffectKind, EpochBindings, GymApproval,
    HumanAuthorityToken, Jurisdiction, JurisdictionRow, KillState, Lane, LegalBand, Ratification,
    Rev, RevRange, ReviewCapacity, SevLevel, SevRule, StepFailure, StepRecord, StopWorkState,
    TargetKind, VerifiedEffect, WarrantCheckReceipt, WarrantRefusal, WitnessRule,
};
