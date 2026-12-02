//! `forl-src` (S1, Fenceline). Plan §60.3: `SourceCatalogRow`, vintages, the `LicenceObligation` records and licence catalogue, the obligation-aware rights derivation (`RightsOps`: `derive`, `publishable_public`; §49.3), and the WK0 archive.
//!
//! Implemented (BD-035, partial): the licence tiers, redistribution rights, obligations and their catalogue; lane
//! admission; `RightsOps` over `forl_types::RightsLabel`; and the affirmative-use layer (`UseGrant`, `use_decision`,
//! the quarantine-capture default, the 514 terms check), raising 508, 509, 513 and 514; and the source catalogue
//! (`SourceCatalogRow` from `registries/sources.toml`, 508 `UncataloguedSource`). Not yet implemented: source
//! vintages, the WK0 archive types, and §49.2's typed cadence, lag and access fields. `CONTRACT.md` has the detail.
#![forbid(unsafe_code)]

mod catalogue;
mod grant;
mod ids;
mod licence;
mod rights;

pub use catalogue::{
    CatalogueError, Consumer, Priority, SourceCatalog, SourceCatalogRow, SourceFamily,
    SourceHealth, VerificationMethod, VerificationStamp,
};
pub use grant::{
    ArtifactScope, ArtifactType, GrantBasis, GrantContext, GrantError, GrantSpec, Grantee,
    Revocability, Revocation, TermsChanged, Territories, UseAction, UseDecision, UseGrant,
    UsePurpose, UseRefusal, UseRequest, VintageRange, check_terms, decide, use_decision,
};
pub use ids::{
    KeyRef, LicenceId, NoticeId, OwnerId, SeriesId, StatuteRef, TerritoryId, TokenError, UseGrantId,
};
pub use licence::{
    Lane, LicenceObligation, LicenceTier, RedistributionRight, SourceRights, UnknownObligation,
    admit,
};
pub use rights::{
    Audience, Confidentiality, DerivationKind, PublicRelease, PublicationVerdict, RightsOps,
    RightsRefusal,
};

/// The raise site forl-src's refusals carry (`raised_by` in `registries/refusals.toml`).
pub(crate) const RAISED_BY: &str = "forl-src";
