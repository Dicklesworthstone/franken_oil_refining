use crate::{
    CoverageError, CoverageVerdict, ElementQualityReport, InventoryError, OriginError, QualityError, ReferenceKind, SegClassId,
    SimTimeNs, TankId,
};
use forl_stream::SplitError;
use forl_stream::origin::OriginSplitError;

/// Admission and physical-action failures. Capacity and segregation failures
/// describe rejected actions, not failures of conserved accounting.
#[derive(Debug, PartialEq, Eq)]
pub enum TankError {
    InvalidEnvelope(TankId),
    InvalidFraction,
    UnknownTank(TankId),
    DuplicateTank(TankId),
    SameTankTransfer(TankId),
    DuplicateReceiptInput(ReferenceKind),
    DuplicateSegregationClass(SegClassId),
    DuplicateSegregationRoute {
        source: SegClassId,
        destination: SegClassId,
    },
    UnknownSegregationClass(SegClassId),
    ForbiddenSegregation {
        source: SegClassId,
        destination: SegClassId,
    },
    OriginsRequired(TankId),
    OriginsForbidden(TankId),
    MaximumMassExceeded {
        tank: TankId,
        actual_fg: u128,
        maximum_fg: u128,
    },
    BelowWithdrawalFloor {
        tank: TankId,
        remaining_fg: u128,
        minimum_fg: u128,
    },
    /// Positive actual movement is unavailable until an explicit recovery.
    /// No numeric refusal is assigned to this provisional physical condition.
    OutOfService(TankId),
    TimeWentBackwards {
        tank: TankId,
        previous: SimTimeNs,
        at: SimTimeNs,
    },
    GenerationOverflow(TankId),
    Overflow,
    Inventory(InventoryError),
    Origin(OriginError),
    Coverage(CoverageError),
    NoRelease(TankId),
    ReleaseRejected(CoverageVerdict),
    ModeledQuality(QualityError),
    ModeledOffSpecification(ElementQualityReport),
}

impl TankError {
    /// Coverage failures stay typed verdicts; the authority layer owns 403.
    /// Unregistered conditions receive no invented refusal code here.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::MaximumMassExceeded { .. } | Self::BelowWithdrawalFloor { .. } => Some(111),
            Self::ForbiddenSegregation { .. } => Some(116),
            Self::InvalidEnvelope(_)
            | Self::InvalidFraction
            | Self::UnknownTank(_)
            | Self::DuplicateTank(_)
            | Self::SameTankTransfer(_)
            | Self::DuplicateReceiptInput(_)
            | Self::DuplicateSegregationClass(_)
            | Self::DuplicateSegregationRoute { .. }
            | Self::UnknownSegregationClass(_)
            | Self::OriginsRequired(_)
            | Self::OriginsForbidden(_) => Some(902),
            Self::GenerationOverflow(_)
            | Self::Overflow
            | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Origin(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Inventory(_) | Self::Origin(_) | Self::ModeledQuality(_) => "forl-stream",
            _ => "forl-tankage",
        }
    }
}

impl std::fmt::Display for TankError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TankError {}

/// The injected allocator's original error and receipts remain generic. A
/// caller can relay its native refusal without a balance dependency here.
#[derive(Debug, PartialEq, Eq)]
pub enum MovementError<E> {
    Tank(TankError),
    Split(SplitError<E>),
    OriginSplit(OriginSplitError<E>),
}

impl<E> From<TankError> for MovementError<E> {
    fn from(error: TankError) -> Self {
        Self::Tank(error)
    }
}

impl<E: std::fmt::Debug> std::fmt::Display for MovementError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl<E: std::fmt::Debug> std::error::Error for MovementError<E> {}
