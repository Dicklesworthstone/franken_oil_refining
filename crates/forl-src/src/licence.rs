//! Licence tiers, redistribution rights, the licence obligations and their catalogue, and lane admission (§49.3,
//! §49.8 (g), Appendix I).
//!
//! The catalogue is a closed grammar over `LicenceObligationId`, so a `RightsLabel` resolves without global state
//! and an id outside it fails closed. The codes are Appendix I's, plus `nr` and `nf` for the two obligations a tier
//! implies (§49.3: "a REF row carries `NoFit`, a TIER-C row `NoRawRedistribution` and `NoDerivedRedistribution`"):
//!
//! | Obligation | Id |
//! |---|---|
//! | `Attribution(NoticeId)` | `at:<notice>` |
//! | `ShareAlike(LicenceId)` | `sa:<licence>` |
//! | `NonCommercial` | `nc` |
//! | `NoRawRedistribution` | `nr` |
//! | `NoDerivedRedistribution` | `nd` |
//! | `NoFit` | `nf` |
//! | `ThirdPartyValues(OwnerId)` | `3p:<owner>` |
//! | `CopyrightNoOpenLicence` | `cp` |
//! | `TermsUnverified` | `tu` |
//! | `StatutoryAccessLimit(StatuteRef)` | `sl:<statute>` |
//! | `KeyRequired(KeyRef)` | `k:<key>` |

use crate::ids::{KeyRef, LicenceId, NoticeId, OwnerId, StatuteRef};
use forl_types::{LicenceObligationId, RightsLabel, SourceId};
use std::{collections::BTreeSet, fmt};

/// The FE-23 classes (DR-X1-17 split). A tier routes a row to a lane; it is never the whole rights state.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LicenceTier {
    TierA,
    TierBAttribution,
    TierBShareAlike,
    TierCInternalCalibrationOnly,
    ReferenceOnlyNoDerivedFit,
    TierD,
}

impl LicenceTier {
    pub const ALL: [Self; 6] = [
        Self::TierA,
        Self::TierBAttribution,
        Self::TierBShareAlike,
        Self::TierCInternalCalibrationOnly,
        Self::ReferenceOnlyNoDerivedFit,
        Self::TierD,
    ];

    /// The Appendix I spelling.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TierA => "A",
            Self::TierBAttribution => "B-at",
            Self::TierBShareAlike => "B-sa",
            Self::TierCInternalCalibrationOnly => "C",
            Self::ReferenceOnlyNoDerivedFit => "REF",
            Self::TierD => "D",
        }
    }

    /// The obligations the tier itself puts in a row's label: `NoFit` for REF; `NoRawRedistribution` and
    /// `NoDerivedRedistribution` for TIER-C, which anything fitted from the row then inherits (§49.3 rule 2).
    pub fn implied_obligations(self) -> Vec<LicenceObligation> {
        match self {
            Self::TierCInternalCalibrationOnly => vec![
                LicenceObligation::NoRawRedistribution,
                LicenceObligation::NoDerivedRedistribution,
            ],
            Self::ReferenceOnlyNoDerivedFit => vec![LicenceObligation::NoFit],
            _ => Vec::new(),
        }
    }
}

/// R1 §4.6 redistribution rights.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RedistributionRight {
    RedistributableWithAttribution,
    FetchAtRunOnlyNoBundle,
    ShareAlikeIsolatedStore,
    InternalMetricsOnlyNoBytes,
    ReferenceOnlyNoDerivedFit,
    PrivateNoEgress,
}

impl RedistributionRight {
    pub const ALL: [Self; 6] = [
        Self::RedistributableWithAttribution,
        Self::FetchAtRunOnlyNoBundle,
        Self::ShareAlikeIsolatedStore,
        Self::InternalMetricsOnlyNoBytes,
        Self::ReferenceOnlyNoDerivedFit,
        Self::PrivateNoEgress,
    ];
}

/// One record per `LicenceObligationId` (§49.3). Licences are independent obligations, not a ladder.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LicenceObligation {
    Attribution(NoticeId),
    ShareAlike(LicenceId),
    NonCommercial,
    NoRawRedistribution,
    NoDerivedRedistribution,
    NoFit,
    ThirdPartyValues(OwnerId),
    CopyrightNoOpenLicence,
    TermsUnverified,
    StatutoryAccessLimit(StatuteRef),
    KeyRequired(KeyRef),
}

impl LicenceObligation {
    /// The id prefix: Appendix I's code, or `nr`/`nf` for the tier-implied obligations.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Attribution(_) => "at",
            Self::ShareAlike(_) => "sa",
            Self::NonCommercial => "nc",
            Self::NoRawRedistribution => "nr",
            Self::NoDerivedRedistribution => "nd",
            Self::NoFit => "nf",
            Self::ThirdPartyValues(_) => "3p",
            Self::CopyrightNoOpenLicence => "cp",
            Self::TermsUnverified => "tu",
            Self::StatutoryAccessLimit(_) => "sl",
            Self::KeyRequired(_) => "k",
        }
    }

    fn payload(&self) -> Option<&str> {
        match self {
            Self::Attribution(notice) => Some(notice.as_str()),
            Self::ShareAlike(licence) => Some(licence.as_str()),
            Self::ThirdPartyValues(owner) => Some(owner.as_str()),
            Self::StatutoryAccessLimit(statute) => Some(statute.as_str()),
            Self::KeyRequired(key) => Some(key.as_str()),
            _ => None,
        }
    }

    /// The canonical id a `RightsLabel` carries.
    pub fn id(&self) -> LicenceObligationId {
        let text = match self.payload() {
            Some(payload) => format!("{}:{payload}", self.code()),
            None => self.code().to_owned(),
        };
        // A code is alphanumeric at both ends and a payload is a registry token, so the join is a registry token.
        LicenceObligationId::parse(&text)
            .expect("an obligation id is a registry token by construction")
    }

    /// Resolve an id against the catalogue. `resolve(&o.id()) == Ok(o)` for every obligation; nothing else resolves.
    pub fn resolve(id: &LicenceObligationId) -> Result<Self, UnknownObligation> {
        let text = id.as_str();
        let unknown = || UnknownObligation { id: id.clone() };
        let (code, payload) = match text.split_once(':') {
            Some((code, payload)) => (code, Some(payload)),
            None => (text, None),
        };
        Ok(match (code, payload) {
            ("at", Some(p)) => Self::Attribution(NoticeId::parse(p).map_err(|_| unknown())?),
            ("sa", Some(p)) => Self::ShareAlike(LicenceId::parse(p).map_err(|_| unknown())?),
            ("3p", Some(p)) => Self::ThirdPartyValues(OwnerId::parse(p).map_err(|_| unknown())?),
            ("sl", Some(p)) => {
                Self::StatutoryAccessLimit(StatuteRef::parse(p).map_err(|_| unknown())?)
            }
            ("k", Some(p)) => Self::KeyRequired(KeyRef::parse(p).map_err(|_| unknown())?),
            ("nc", None) => Self::NonCommercial,
            ("nr", None) => Self::NoRawRedistribution,
            ("nd", None) => Self::NoDerivedRedistribution,
            ("nf", None) => Self::NoFit,
            ("cp", None) => Self::CopyrightNoOpenLicence,
            ("tu", None) => Self::TermsUnverified,
            _ => return Err(unknown()),
        })
    }

    /// §49.8 (g): a blocking obligation (`tu`, `3p`, `nc`, `cp`, `sl`, `nd`) keeps a publishable tier's row internal.
    pub const fn is_blocking(&self) -> bool {
        matches!(
            self,
            Self::TermsUnverified
                | Self::ThirdPartyValues(_)
                | Self::NonCommercial
                | Self::CopyrightNoOpenLicence
                | Self::StatutoryAccessLimit(_)
                | Self::NoDerivedRedistribution
        )
    }

    /// The obligations a pack or another redistribution may carry (LANE-PUB-A): `Attribution` and `KeyRequired`.
    pub const fn redistributable(&self) -> bool {
        matches!(self, Self::Attribution(_) | Self::KeyRequired(_))
    }
}

impl fmt::Display for LicenceObligation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.payload() {
            Some(payload) => write!(f, "{}:{payload}", self.code()),
            None => f.write_str(self.code()),
        }
    }
}

/// An obligation id outside the catalogue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnknownObligation {
    pub id: LicenceObligationId,
}

impl fmt::Display for UnknownObligation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "licence obligation {} is not in the forl-src catalogue (at:, sa:, nc, nr, nd, nf, 3p:, cp, tu, sl:, k:)",
            self.id
        )
    }
}

impl std::error::Error for UnknownObligation {}

/// The §49.3 lanes a source row can be admitted to. LANE-SYNTH holds synthetic truth, never a catalogue row.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Lane {
    PubA,
    PubB,
    CalC,
    Pilot,
}

impl Lane {
    pub const fn name(self) -> &'static str {
        match self {
            Self::PubA => "LANE-PUB-A",
            Self::PubB => "LANE-PUB-B",
            Self::CalC => "LANE-CAL-C",
            Self::Pilot => "LANE-PILOT",
        }
    }
}

/// Lane admission reads the tier and the obligations (§49.8 (g)). A publishable tier carrying a blocking obligation
/// is LANE-CAL-C until the obligation clears; the tier itself is not demoted.
pub fn admit(tier: LicenceTier, obligations: &BTreeSet<LicenceObligation>) -> Lane {
    let blocked = obligations.iter().any(LicenceObligation::is_blocking);
    match tier {
        LicenceTier::TierD => Lane::Pilot,
        LicenceTier::TierA if !blocked => Lane::PubA,
        LicenceTier::TierBAttribution | LicenceTier::TierBShareAlike if !blocked => Lane::PubB,
        _ => Lane::CalC,
    }
}

/// A catalogue row's rights cell (Appendix I's `tier/right {obligations}`) for one source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceRights {
    pub source: SourceId,
    pub tier: LicenceTier,
    pub redistribution: RedistributionRight,
    pub obligations: BTreeSet<LicenceObligation>,
}

impl SourceRights {
    /// The label data from this row carries: its obligations, those its tier implies, and its source.
    pub fn label(&self) -> RightsLabel {
        let licences = self
            .obligations
            .iter()
            .cloned()
            .chain(self.tier.implied_obligations())
            .map(|obligation| obligation.id())
            .collect();
        RightsLabel {
            tenants: BTreeSet::new(),
            walls: BTreeSet::new(),
            licences,
            sources: BTreeSet::from([self.source.clone()]),
        }
    }

    pub fn lane(&self) -> Lane {
        admit(self.tier, &self.obligations)
    }
}
