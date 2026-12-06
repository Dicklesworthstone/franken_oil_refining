use std::fmt;
use forl_gym_contract::observation_types::TimeRefusal;

/// Trusted-ingestion failures carry no hidden value, timestamp, key or row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmissionError {
    DuplicateChannel,
    UnknownChannel,
    WrongWorld,
    InvalidObservation,
    RetroactiveRecord,
    DuplicateObservation,
    SampleIdentityMismatch,
    RevisionOrderMismatch,
    DuplicateNotice,
    InvalidNotice,
    NonMonotonicAdvance,
}

impl fmt::Display for AdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::DuplicateChannel => "duplicate observation channel",
            Self::UnknownChannel => "observation channel is not registered",
            Self::WrongWorld => "observation input belongs to another world",
            Self::InvalidObservation => "invalid observation chronology",
            Self::RetroactiveRecord => "record would change a sealed observation boundary",
            Self::DuplicateObservation => "observation identity is already occupied",
            Self::SampleIdentityMismatch => "revisions disagree on physical sample identity",
            Self::RevisionOrderMismatch => "revision chronology disagrees with revision order",
            Self::DuplicateNotice => "schedule notice identity is already occupied",
            Self::InvalidNotice => "invalid schedule notice chronology",
            Self::NonMonotonicAdvance => "observation time cannot move backwards",
        };
        f.write_str(message)
    }
}

impl std::error::Error for AdmissionError {}

/// Actor-facing errors are intentionally independent of private observations.
/// An absent exact observation, an unreleased one and a forged citation all
/// produce the same ObservationUnavailable response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObserveError {
    AccessDenied,
    WrongWorld,
    BoundaryNotReleased,
    QueryBeforeStart,
    QueryBeyondCursor,
    ObservationUnavailable,
}

impl ObserveError {
    pub const fn code(self) -> u16 {
        match self {
            Self::AccessDenied => 703,
            Self::WrongWorld => TimeRefusal::CODE,
            _ => 510,
        }
    }

    pub const fn refusal_code(self) -> Option<u16> {
        Some(self.code())
    }

    pub const fn subcase(self) -> Option<&'static str> {
        match self {
            Self::AccessDenied => None,
            Self::WrongWorld => Some(TimeRefusal::AsOfCrossWorld.subcase()),
            Self::ObservationUnavailable => Some("observation"),
            _ => Some("gym_read"),
        }
    }

    pub const fn exit_code(self) -> u8 {
        match self {
            Self::AccessDenied => 7,
            Self::WrongWorld => TimeRefusal::EXIT,
            _ => 3,
        }
    }

    pub const fn raised_by(self) -> &'static str {
        match self {
            Self::WrongWorld => TimeRefusal::RAISER,
            _ => "forl-observe",
        }
    }
}

impl fmt::Display for ObserveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccessDenied => {
                f.write_str("FORL-REF-703 read_outside_access_class")
            }
            Self::WrongWorld => fmt::Display::fmt(&TimeRefusal::AsOfCrossWorld, f),
            Self::ObservationUnavailable => {
                f.write_str("FORL-REF-510 lookahead_violation: observation")
            }
            _ => f.write_str("FORL-REF-510 lookahead_violation: gym_read"),
        }
    }
}

impl std::error::Error for ObserveError {}
