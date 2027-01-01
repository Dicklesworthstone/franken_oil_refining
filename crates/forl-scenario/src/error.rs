use crate::name::{HazardFamily, SetId};
use crate::path::PathError;
use crate::tilt::TiltError;
use forl_gym_contract::{Refusal, RefusalAdapterError, Stop};
use std::fmt;

/// Why there is no set or no estimate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScenarioError {
    /// A stressed set tilts one hazard family.
    TwoFamilies {
        set: SetId,
        families: Box<[HazardFamily; 2]>,
    },
    /// The arms cannot be compared in this way.
    Unpaired {
        detail: &'static str,
    },
    /// A stressed set without a tilt, or with two for one family.
    NotOneTilt,
    /// A set of hidden gaps that hides nothing, or not by design.
    NothingHidden,
    /// Only a natural set gives plain frequencies, and only a stressed one has weights.
    WrongFamily,
    /// No episodes, or an outcome that is no number.
    Outcomes,
    Tilt(TiltError),
    /// The job's budget is used up, or somebody stopped it. The ledger of `forl-runtime` has its refusal (903).
    Stopped(Stop),
}

impl ScenarioError {
    /// The registered refusal of this error (§60.9). An error that has no row there says so.
    pub fn refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        let subcase = match self {
            Self::TwoFamilies { .. } => Some("two_family_tilt"),
            Self::Unpaired { .. } => None,
            _ => {
                return Err(RefusalAdapterError::Unregistered {
                    kind: "ScenarioError",
                    what: self.to_string(),
                });
            }
        };
        Ok(Refusal::new(
            715,
            subcase,
            "forl-scenario",
            self.to_string(),
        )?)
    }
}

impl From<TiltError> for ScenarioError {
    fn from(error: TiltError) -> Self {
        Self::Tilt(error)
    }
}

impl From<PathError> for ScenarioError {
    fn from(error: PathError) -> Self {
        Self::Tilt(error.into())
    }
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TwoFamilies { set, families } => {
                let [first, second] = &**families;
                write!(f, "{set} tilts two hazard families, {first} and {second}")
            }
            Self::Unpaired { detail } => write!(f, "no paired comparison: {detail}"),
            Self::Tilt(error) => error.fmt(f),
            other => write!(f, "no scenario set or estimate: {other:?}"),
        }
    }
}

impl std::error::Error for ScenarioError {}
