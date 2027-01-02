//! `forl-src` (S1, Fenceline). Plan §60.3: `SourceCatalogRow`, vintages, the `LicenceObligation` records and licence catalogue, the obligation-aware rights derivation (`RightsOps`: `derive`, `publishable_public`; §49.3), and the WK0 archive.
//!
//! Implemented (BD-035, partial): the licence tiers, redistribution rights, obligations and their catalogue; lane
//! admission; `RightsOps` over `forl_types::RightsLabel`; and the affirmative-use layer (`UseGrant`, `use_decision`,
//! the quarantine-capture default, the 514 terms check), raising 508, 509, 513 and 514; the source catalogue
//! (`SourceCatalogRow` from `registries/sources.toml`, 508 `UncataloguedSource`); and the WK0 archive types
//! (`ArchiveSnapshot` from `registries/archive_snapshots.toml`); and source vintages, recorded through forl-store only
//! for catalogued sources and labelled with their catalogue rights; and §49.2's typed cadence, lag, history and access
//! declarations. `CONTRACT.md` has the detail.
#![forbid(unsafe_code)]

mod archive;
mod catalogue;
mod grant;
mod ids;
mod licence;
mod rights;
mod schedule;
mod vintage;

pub use archive::{
    ArchiveError, ArchivePart, ArchiveRegister, ArchiveSnapshot, ArchiveSnapshotId, ArchiveSource,
    ArchivedFile, PartStatus, SnapshotStatus, StoreLocator, parse_utc_instant,
};
pub use catalogue::{
    CATALOGUE_TIERS, CatalogueChanged, CatalogueError, Consumer, Priority, RIGHT_CODES,
    SourceCatalog, SourceCatalogRow, SourceFamily, SourceHealth, VerificationMethod,
    VerificationStamp,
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
    Audience, Confidentiality, DerivationKind, PublicRelease, PublicationVerdict, ReleaseInput,
    ReleaseUse, RightsOps, RightsRefusal,
};
pub use schedule::{
    AccessDeclaration, AccessProtocol, Cadence, CadenceKind, HistoryStart, LagBound, PublicationLag,
};
pub use vintage::{VintageError, VintageKind};

/// The forl-types items this crate's public API takes and returns, for a caller whose §60.3 row has no edge of its
/// own to forl-types. forl-ingest's row names only `src`, `store` and `claim`. forl-store re-exports forl-registry's
/// items for the same reason. `QuadTemporalStamp`, `TimeAxis` and `StampError` build the `AxisStamp` that
/// [`SourceCatalog::append_vintage`] takes.
pub use forl_types::{
    AxisStamp, CalendarId, CaptureAvailability, CaptureAvailabilityBasis, CaptureFetch, CaptureLag,
    CaptureProvenance, Digest32, Encoder, FORECAST_LEDGER_SCHEMA, ForecastEntry,
    INGEST_CAPTURE_SCHEMA, IngestCaptureRecord, JsonValue, QuadTemporalStamp, Refusal,
    RefusalAdapterError, RightsLabel, SchemaId, SimDurationNs, SourceId, StampError,
    StoredForecast, TenantId, TimeAxis, UtcInstant, VintageId, WorkUnits,
};

/// The raise site forl-src's refusals carry (`raised_by` in `registries/refusals.toml`).
pub(crate) const RAISED_BY: &str = "forl-src";
