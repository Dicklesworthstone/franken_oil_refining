//! `forl-warrant` (K1, pure, C0): §44 authority checker, decision-class `INV-WAR-12` validation,
//! `NoAuthorityFlags` enforcement (`BD-080`), single-use A2 tokens & K-side `AuthorizeAndReserve`
//! (`BD-081`), and OT boundary / derived MOC triggers (`BD-082`, `invariants` feature). The feature `full` adds the
//! probes that reviewers are tested with (`BD-158.2`, module `probe`), the queue of obligations that nothing may
//! outrank (`BD-158.3`, module `obligation`), the same steps for the moves of a season (`BD-158.1`, module `gym`), and the
//! record of every check apart from what its caller gets to see (`BD-158.4`, module `audit`).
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
//! Positive companion (`BD-081`): a `HumanAuthorityToken` converts directly into `AuthorityProof`:
//!
//! ```
//! use forl_types::{Digest32, SeatScope, SiteUid, UtcInstant};
//! use forl_warrant::{AuthorityProof, HumanAuthorityToken};
//!
//! let token = HumanAuthorityToken {
//!     id: "tok-1".into(),
//!     human: "jane.ops".into(),
//!     role: "OpsManager".into(),
//!     scope: SeatScope::Site(SiteUid::parse("SITE-000412").unwrap()),
//!     class: "DC-OPS".into(),
//!     effect: Digest32::of("forl.doctest", b"effect-1"),
//!     nonce: [1u8; 32],
//!     issued_utc: UtcInstant(1_000),
//!     expires_utc: UtcInstant(61_000),
//!     session_cert: "cert-1".into(),
//!     key: Digest32::of("forl.doctest", b"dev-key"),
//!     sig: vec![1, 2, 3],
//! };
//! let proof: AuthorityProof = token.into();
//! assert!(matches!(proof, AuthorityProof::HumanToken(_)));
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
//!     AuthorityRoot, CumulativeState, EffectIntent, KillState, PublicKeyVerifier, StopWorkState,
//!     VerifiedEffect, WarrantRegistry, check,
//! };
//!
//! fn mix(
//!     intent: &EffectIntent,
//!     effect: &VerifiedEffect<SimTimeNs>,
//!     reg: &WarrantRegistry,
//!     keys: &dyn PublicKeyVerifier,
//! ) {
//!     let _ = check(
//!         intent,
//!         effect,
//!         AuthorityRoot::None,
//!         &CumulativeState::default(),
//!         UtcInstant(0),
//!         reg,
//!         &KillState::default(),
//!         &StopWorkState::default(),
//!         keys,
//!     );
//! }
//! ```
//!
//! Nobody but `check()` can make a receipt, or change one:
//!
//! ```compile_fail,E0451
//! use forl_warrant::{ReleasedBy, WarrantCheckReceipt};
//!
//! fn forge(honest: WarrantCheckReceipt) -> WarrantCheckReceipt {
//!     WarrantCheckReceipt { released_by: ReleasedBy::Draft, loss_cents: 0, ..honest }
//! }
//! ```
//!
//! ```compile_fail,E0616
//! fn forge(receipt: &mut forl_warrant::WarrantCheckReceipt) {
//!     receipt.loss_cents = 0;
//! }
//! ```
//!
//! ```compile_fail,E0451
//! fn nothing_to_approve(rev: forl_types::Digest32) -> forl_warrant::MocScreen {
//!     forl_warrant::MocScreen { register_rev: rev, found: Default::default() }
//! }
//! ```
#![forbid(unsafe_code)]

#[cfg(feature = "full")]
pub mod audit;
pub mod boundary;
pub mod check;
pub mod classify;
pub mod envelope;
#[cfg(feature = "full")]
pub mod gym;
pub mod invariants;
#[cfg(feature = "full")]
pub mod obligation;
#[cfg(feature = "full")]
pub mod probe;
pub mod reserve;
pub mod types;

#[cfg(feature = "full")]
pub use audit::{
    AuditReceipt, CallerProjection, CheckerLog, CheckerRow, Fact, InspectionScope, RealCheck,
    Request, Requester, ResponseClock, ResponseQuantum, VISIBILITY_DENIED, facts_behind,
};
pub use boundary::{
    M0_401_FIX_WHY, build_401_payload, build_402_payload, classify_target_tag, derive_moc_triggers,
    is_valid_moc_approval,
};
pub use check::{
    EpochCheckOutcome, MAX_A2_TOKEN_TTL_NS, MAX_GRANT_TTL_NS, MAX_SESSION_CERT_TTL_NS, check,
    is_advisory_draft_verb, refuse_reservation_conflict, reject_gym_approval_on_real_dispatcher,
    verify_commit_epochs,
};
pub use classify::{ClassificationError, classify_effect};
pub use envelope::Envelope;
#[cfg(feature = "full")]
pub use gym::{
    Countermand, GYM_SIS_MOVE, GymCheckReceipt, GymLimit, GymMandate, GymRelease, GymUse,
    RELEASE_ACT, SeasonDesk, SeasonMove, SimPrincipal, StopSpan, check_gym, countermands,
};
pub use invariants::{WarrantRegistry, check_sod_at_commit};
#[cfg(feature = "full")]
pub use obligation::{
    AckRef, Acknowledgment, ConstrainRule, Cursor, Escalation, EscalationRule, FallbackCheck,
    OBLIGATION_OVERFLOW, ObligationAxis, ObligationId, ObligationItem, ObligationKind,
    ObligationQueue, ObligationRecord, ObligationState, OwnerRef, Posture, Postures, QueueEffect,
    QueueError, QueuePlace, RecordError, SafeFallbackRef, ScopeRule, StatuteRef,
};
#[cfg(feature = "full")]
pub use probe::{
    ApproverStudyId, Exit, InertSinkId, InertSinkRecord, NoProbe, PROBE_TO_LIVE_SINK,
    PlantedDefectClass, ProbeBody, ProbeEffect, ProbeId, ProbeRegister, ProbeRow, ProbeVerifier,
    Verdict, probe_guard, route_probe,
};
pub use reserve::{
    LimitId, LimitQuota, OutboxPlan, ReleaseBasis, Reservation, ReservationLedger, ReservationPlan,
    ReservationState, ReserveRequest, build_303_payload, build_epoch_stale_payload,
    build_reservation_conflict_payload,
};
pub use types::{
    AgentPrincipal, ApproverSessionCert, AuthorityProof, AuthorityRoot, AuthorityUniverse,
    AutonomyLevel, CoveredChangeKind, CumulativeState, DecisionClass, DecisiveClaim,
    DelegationGrant, DemotionAction, DeploymentOption, EffectIntent, EffectKind, EpochBindings,
    EpochSet, GymApproval, HumanAuthorityToken, Jurisdiction, JurisdictionRow, KillState, Lane,
    LegalBand, MocApprovalRef, MocScreen, PublicKeyVerifier, Ratification, ReleasedBy, Rev,
    RevRange, ReviewCapacity, SevLevel, SevRule, SiteChange, SiteRecord, SiteRegister, StepFailure,
    StepRecord, StopWorkState, TargetKind, VerifiedEffect, WarrantCheckReceipt, WarrantRefusal,
    WitnessRule,
};
