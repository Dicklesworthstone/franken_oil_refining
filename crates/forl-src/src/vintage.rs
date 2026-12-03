//! Source vintages through the catalogue (BD-035; §49.6, §49.9; INV-DATA-06). forl-store keeps vintage records
//! append-only and replays them as-of (BD-034.2); this is where a vintage meets the catalogue.
//! [`SourceCatalog::append_vintage`] records a vintage only for a catalogued source and labels it with that source's
//! catalogue rights, so every later use of the bytes starts from the row's obligations: a `tu` row's vintage carries
//! `tu`, and `use_decision` keeps it in quarantine.

use crate::{RightsRefusal, SourceCatalog};
use forl_store::{Anchor, Journal, StoreError, Vintage};
use forl_types::{AxisStamp, Refusal, RefusalAdapterError, SourceId};
use std::fmt;

/// Epistemic provenance of a source vintage payload (§49.6; BD-035/BD-062).
///
/// - [`VintageKind::ObservedPayload`]: exact raw bytes captured at the vintage's real publication instant.
/// - [`VintageKind::ReconstructedLatest`]: a historical series reconstructed from a later revision table
///   where point-in-time releases were not preserved; never silently promoted to point-in-time observed.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum VintageKind {
    ObservedPayload,
    ReconstructedLatest,
}

impl VintageKind {
    #[must_use]
    pub const fn is_point_in_time_observed(self) -> bool {
        matches!(self, Self::ObservedPayload)
    }
}

/// Why a vintage was not recorded.
#[derive(Debug)]
pub enum VintageError {
    /// 508 `UncataloguedSource`: the source has no catalogue row.
    Rights(RightsRefusal),
    /// The row is Appendix I's "— (no data)": it has no rights to label a vintage with, so none is recorded.
    NoData { source: SourceId },
    /// forl-store's refusal, relayed: 502 for a stale anchor, 506 for a payload missing from CAS, 505 for a damaged one.
    Store(StoreError),
}

impl VintageError {
    /// The registered refusal: forl-src's 508, or forl-store's code relayed (`None` when forl-store's own adapter has
    /// no mapping for the error). A vintage of a no-data row is a defect, not a code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RefusalAdapterError> {
        match self {
            Self::Rights(refusal) => refusal.to_refusal().map(Some),
            Self::NoData { source } => Err(RefusalAdapterError::Unregistered {
                kind: "vintage_without_rights",
                what: format!(
                    "{source} is a no-data catalogue row, with no rights to label a vintage with"
                ),
            }),
            Self::Store(error) => error.to_refusal(),
        }
    }
}

impl fmt::Display for VintageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rights(refusal) => refusal.fmt(f),
            Self::NoData { source } => {
                write!(
                    f,
                    "{source} is a no-data catalogue row; no vintage is recorded"
                )
            }
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for VintageError {}

impl SourceCatalog {
    /// Append `vintage` to `journal` at `expected`, labelled with the source's catalogue rights (`SourceRights::label`:
    /// its obligations, those its tier implies, and the source). The catalogue is checked first, so an uncatalogued
    /// source refuses 508 and a no-data row refuses, and in both cases nothing is appended. The append itself is
    /// forl-store's: it never overwrites an earlier vintage, and it refuses a payload missing from CAS.
    pub fn append_vintage(
        &self,
        journal: &mut Journal,
        expected: Anchor,
        vintage: &Vintage,
        stamp: AxisStamp,
    ) -> Result<Anchor, VintageError> {
        let row = self.row(&vintage.source).map_err(VintageError::Rights)?;
        let rights = row.rights().ok_or_else(|| VintageError::NoData {
            source: vintage.source.clone(),
        })?;
        journal
            .append_vintage(expected, vintage, stamp, rights.label())
            .map_err(VintageError::Store)
    }
}
