//! §11.1 `ClaimState` (10 variants), §9.6 `KnowledgeState` (5 channel variants),
//! projection rules, and NL-5 non-upgrading state conjunction (BD-046, BD-047).

use crate::evidence::ClaimError;
use forl_types::AxisStamp;

/// Full epistemic state carried on a claim (§11.1; all 10 normative variants).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimState<T> {
    Known(T),
    Estimated(T),
    Pending { expected_at: Option<AxisStamp> },
    Unknown,
    Conflicted,
    Stale { value: T, age_ns: u64 },
    NotObservable,
    Redacted { reason: String },
    Indeterminate,
    NotApplicable,
}

/// Raw channel knowledge state (§9.6; 5 variants — never carries `Conflicted` or `NotApplicable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KnowledgeState<T> {
    Known { value: T, estimated: bool },
    Pending { expected_at: Option<AxisStamp> },
    Unknown,
    Stale { value: T, age_ns: u64 },
    Redacted { reason: String },
}

impl<T: Clone> ClaimState<T> {
    /// Project a `ClaimState` onto a raw channel `KnowledgeState` per §11.1 verbatim:
    /// - `Known` / `Estimated` -> `KnowledgeState::Known`
    /// - `Pending` -> `Pending`
    /// - `Unknown` / `NotObservable` / `Indeterminate` -> `Unknown`
    /// - `Stale` -> `Stale`
    /// - `Redacted` -> `Redacted`
    /// - `Conflicted` / `NotApplicable` -> refused (only arise from FORL reconciliation).
    pub fn project_to_channel(&self) -> Result<KnowledgeState<T>, ClaimError> {
        match self {
            Self::Known(v) => Ok(KnowledgeState::Known {
                value: v.clone(),
                estimated: false,
            }),
            Self::Estimated(v) => Ok(KnowledgeState::Known {
                value: v.clone(),
                estimated: true,
            }),
            Self::Pending { expected_at } => Ok(KnowledgeState::Pending {
                expected_at: expected_at.clone(),
            }),
            Self::Unknown | Self::NotObservable | Self::Indeterminate => {
                Ok(KnowledgeState::Unknown)
            }
            Self::Stale { value, age_ns } => Ok(KnowledgeState::Stale {
                value: value.clone(),
                age_ns: *age_ns,
            }),
            Self::Redacted { reason } => Ok(KnowledgeState::Redacted {
                reason: reason.clone(),
            }),
            Self::Conflicted => Err(ClaimError::NotChannelRepresentable {
                state: "Conflicted",
            }),
            Self::NotApplicable => Err(ClaimError::NotChannelRepresentable {
                state: "NotApplicable",
            }),
        }
    }

    /// Coarse epistemic tag for NL-5 conjunction without moving payload values.
    #[must_use]
    pub const fn tag(&self) -> EpistemicTag {
        match self {
            Self::Known(_) => EpistemicTag::Known,
            Self::Estimated(_) => EpistemicTag::Estimated,
            Self::Pending { .. } => EpistemicTag::Pending,
            Self::Unknown => EpistemicTag::Unknown,
            Self::Conflicted => EpistemicTag::Conflicted,
            Self::Stale { .. } => EpistemicTag::Stale,
            Self::NotObservable => EpistemicTag::NotObservable,
            Self::Redacted { .. } => EpistemicTag::Redacted,
            Self::Indeterminate => EpistemicTag::Indeterminate,
            Self::NotApplicable => EpistemicTag::NotApplicable,
        }
    }
}

/// Tag-only summary of a [`ClaimState`] for NL-5 conjunction checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EpistemicTag {
    Known,
    Estimated,
    Stale,
    Pending,
    Unknown,
    NotObservable,
    Indeterminate,
    Conflicted,
    Redacted,
    NotApplicable,
}

impl EpistemicTag {
    pub const ALL: [Self; 10] = [
        Self::Known,
        Self::Estimated,
        Self::Stale,
        Self::Pending,
        Self::Unknown,
        Self::NotObservable,
        Self::Indeterminate,
        Self::Conflicted,
        Self::Redacted,
        Self::NotApplicable,
    ];

    /// Canonical stable string tag used in durable claim digests (never Rust `Debug`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Known => "Known",
            Self::Estimated => "Estimated",
            Self::Stale => "Stale",
            Self::Pending => "Pending",
            Self::Unknown => "Unknown",
            Self::NotObservable => "NotObservable",
            Self::Indeterminate => "Indeterminate",
            Self::Conflicted => "Conflicted",
            Self::Redacted => "Redacted",
            Self::NotApplicable => "NotApplicable",
        }
    }

    /// Severity rank: higher severity dominates under NL-5 conjunction so knowledge
    /// states NEVER upgrade (`Pending ∧ Known = Pending`; `Redacted` stays redacted;
    /// `NotObservable` never becomes Known/false).
    const fn rank(self) -> u8 {
        match self {
            Self::Known => 0,
            Self::Estimated => 1,
            Self::Stale => 2,
            Self::Pending => 3,
            Self::Unknown => 4,
            Self::NotObservable => 5,
            Self::Indeterminate => 6,
            Self::Conflicted => 7,
            Self::NotApplicable => 8,
            Self::Redacted => 9,
        }
    }
}

/// NL-5: conjoin epistemic tags across parent claims; never upgrades a weaker state.
#[must_use]
pub fn conjoin_epistemic(tags: &[EpistemicTag]) -> EpistemicTag {
    tags.iter()
        .copied()
        .max_by_key(|t| t.rank())
        .unwrap_or(EpistemicTag::Unknown)
}
