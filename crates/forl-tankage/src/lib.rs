//! Exact, well-mixed tank stocks and atomic physical movements (BD-123.1).
//!
//! Limits are declared mass envelopes over complete inventories, not geometric
//! fill levels. All draws use the composition root's exact apportioner through
//! `forl-stream`; this crate supplies no allocator, density law, phase model or
//! regulatory release authority. Crude/slop attribution follows actual child
//! masses. Product tanks have no admitted origin cohorts.
#![forbid(unsafe_code)]

mod availability;
mod blend;
mod characterized;
mod compatibility;
mod coverage;
mod error;
mod farm;
pub mod linefill;
mod measurement;
mod model;
mod movements;
mod quality_release;
mod segregation;

pub use availability::{
    TankAvailability, TankAvailabilityTransition, TankAvailabilityTransitionError,
    TankAvailabilityTransitionReceipt,
};
pub use blend::{BlendDraw, BlendError, BlendOutcome, BlendReceipt};
pub use characterized::{
    CharacterizedBlendError, CharacterizedBlendOutcome, TankBlendProfile, TankProfileError,
};
pub use compatibility::{CrudeScreenError, GradeMasses, ScreenedCrudeMovement};
pub use coverage::{CoverageError, CoverageVerdict, ReleaseCoverage};
pub use error::{MovementError, TankError};
pub use farm::TankFarm;
pub use measurement::{Correction, CustodyMeasurement, Gauged, MeasurementError, Witness};
pub use model::{
    DrawFraction, MassEnvelope, MovementKind, MovementReceipt, OriginPolicy, ReceiptInput, Tank,
    TankContents, TankSeed, TankService, TankSpec, Transfer, Withdrawal,
};
pub use movements::{
    Account, CUSTODY_ACT, Custody, CustodyMovementEvent, Divider, Draw, Entry, Executor,
    HumanActRef, InternalMoveKind, InternalMovementEvent, LedgerError, LedgerMovementEvent,
    LedgerRefusal, Lineup, Movement, MovementLedger, NodeRef, Order, chain, matched,
};
pub use quality_release::{
    CompletedQualitySample, ModeledQualityReleaseReceipt, PendingQualitySample, QualityReleaseError,
};
pub use segregation::SegregationRegistry;

pub use forl_stream::blend::{
    BlendGrade, BlendQuality, CharacterizedStock, GradeAssessment, RefutasCard,
};
pub use forl_stream::origin::{
    OriginBudget, OriginError, OriginId, OriginInflow, OriginSplitError, OriginVec, TauRet,
};
pub use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementMassFractionCheck,
    ElementMassFractionLimit, ElementQualityReport, ElementQualitySpec, ExactApportioner,
    InventoryError, MaterialAmount, QualityError, RecipientWeight, SplitError, StreamInventory,
    TraceAccount,
};
pub use forl_types::{
    CertificateId, Digest32, DigestEncoder, Fields, History, HistoryEntry, HumanActId, LineupId,
    MovementId, PartyId, QuadTemporalStamp, ReferenceKind, SegClassId, SimTimeNs, TankId, TicketId,
    TitlePointId, UnitId, ValuationPolicyRef,
};
