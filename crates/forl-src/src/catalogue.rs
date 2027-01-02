//! The source catalogue (§49.2; BD-035): one [`SourceCatalogRow`] per `SRC:<id>`, decoded from
//! `registries/sources.toml`, which is its only writer.
//!
//! forl-registry parses the file (bytes in, typed rows out, 902 on any rejected row) and forl-store reads it (506 on a
//! missing file); this module types the rights columns and answers lookups. A source with no row is 508, reason
//! `UncataloguedSource` (INV-DATA-06). forl-src never raises 902: a rejected file is forl-registry's refusal, relayed.
//!
//! Every RR5 CSV column is kept verbatim ([`SourceCatalogRow::csv`]). §49.2's typed cadence, lag, history and access
//! declarations are read out of that text by `schedule.rs`.

use crate::grant::{self, GrantBasis, GrantContext, GrantError, UseDecision, UseGrant, UseRequest};
use crate::ids::UseGrantId;
use crate::licence::{LicenceObligation, LicenceTier, RedistributionRight, SourceRights};
use crate::rights::RightsRefusal;
use forl_store::{
    Milestone, RegistryLoad, RegistryLoadError, SourceRecord, Sources, SourcesRows, load_registry,
};
use forl_types::{
    Digest32, LicenceObligationId, Refusal, RefusalAdapterError, SourceId, TenantId, UtcInstant,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

/// §49.2's source families, one per id prefix.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SourceFamily {
    Eia,
    FedOther,
    Epa,
    StateOrDistrict,
    Canada,
    Assay,
    Intl,
    Geo,
}

impl SourceFamily {
    pub const ALL: [Self; 8] = [
        Self::Eia,
        Self::FedOther,
        Self::Epa,
        Self::StateOrDistrict,
        Self::Canada,
        Self::Assay,
        Self::Intl,
        Self::Geo,
    ];

    /// The registry spelling.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eia => "Eia",
            Self::FedOther => "FedOther",
            Self::Epa => "Epa",
            Self::StateOrDistrict => "StateOrDistrict",
            Self::Canada => "Canada",
            Self::Assay => "Assay",
            Self::Intl => "Intl",
            Self::Geo => "Geo",
        }
    }

    /// The id prefix the family owns (`SRC:EIA-01`).
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Eia => "EIA",
            Self::FedOther => "FED",
            Self::Epa => "EPA",
            Self::StateOrDistrict => "ST",
            Self::Canada => "CA",
            Self::Assay => "ASY",
            Self::Intl => "INT",
            Self::Geo => "GEO",
        }
    }
}

/// §49.2's source health. `Gone { last_seen, mirror }` arrives with the first live fetch that finds a source gone;
/// the import never writes it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SourceHealth {
    Active,
    ActiveRedefined,
    Delayed,
    Suspended,
    Discontinued,
    Archived,
    Unknown,
}

impl SourceHealth {
    pub const ALL: [Self; 7] = [
        Self::Active,
        Self::ActiveRedefined,
        Self::Delayed,
        Self::Suspended,
        Self::Discontinued,
        Self::Archived,
        Self::Unknown,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::ActiveRedefined => "ActiveRedefined",
            Self::Delayed => "Delayed",
            Self::Suspended => "Suspended",
            Self::Discontinued => "Discontinued",
            Self::Archived => "Archived",
            Self::Unknown => "Unknown",
        }
    }
}

/// RR5 §0's verification methods.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum VerificationMethod {
    ApiCall,
    FetchedPage,
    SearchSnippet,
    MemoryUnverified,
}

impl VerificationMethod {
    pub const ALL: [Self; 4] = [
        Self::ApiCall,
        Self::FetchedPage,
        Self::SearchSnippet,
        Self::MemoryUnverified,
    ];

    /// The CSV spelling.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ApiCall => "api-call",
            Self::FetchedPage => "fetched-page",
            Self::SearchSnippet => "search-snippet",
            Self::MemoryUnverified => "memory-unverified",
        }
    }
}

/// The verification stamp, carried and never upgraded (§49.2). `verified_on` is `None` for a ·U row, which stays
/// unverified until `forl-ingest` fetches it live and writes a new stamp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerificationStamp {
    pub verified_on: Option<String>,
    pub method: VerificationMethod,
}

impl VerificationStamp {
    /// Appendix I's ·U: no verification date.
    pub fn is_unverified(&self) -> bool {
        self.verified_on.is_none()
    }
}

/// RR5 §0's priority: P0 the first-build ingest set, P1 the second wave, P2 context.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Priority {
    P0,
    P1,
    P2,
}

/// Appendix I's FORL consumer codes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Consumer {
    Crosswalk,
    Archetype,
    Assay,
    AssayLayerA,
    AssayLayerB,
    AssayReference,
    Hindcast,
    ForecastLedger,
    CrudeValuationCard,
    Gazette,
    Emissions,
    Contango,
    Netback,
    Reliability,
    GeoSa,
    Workforce,
    PublicProduct,
    Context,
}

impl Consumer {
    pub const ALL: [Self; 18] = [
        Self::Crosswalk,
        Self::Archetype,
        Self::Assay,
        Self::AssayLayerA,
        Self::AssayLayerB,
        Self::AssayReference,
        Self::Hindcast,
        Self::ForecastLedger,
        Self::CrudeValuationCard,
        Self::Gazette,
        Self::Emissions,
        Self::Contango,
        Self::Netback,
        Self::Reliability,
        Self::GeoSa,
        Self::Workforce,
        Self::PublicProduct,
        Self::Context,
    ];

    /// The Appendix I code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Crosswalk => "XW",
            Self::Archetype => "AC",
            Self::Assay => "AS",
            Self::AssayLayerA => "AS(A)",
            Self::AssayLayerB => "AS(B)",
            Self::AssayReference => "AS(ref)",
            Self::Hindcast => "HC",
            Self::ForecastLedger => "FL",
            Self::CrudeValuationCard => "CVC",
            Self::Gazette => "GZ",
            Self::Emissions => "EM",
            Self::Contango => "CT",
            Self::Netback => "NB",
            Self::Reliability => "RL",
            Self::GeoSa => "GS",
            Self::Workforce => "WF",
            Self::PublicProduct => "PP",
            Self::Context => "CX",
        }
    }
}

/// The tiers a catalogue row can carry: Appendix I's. `TierD` is a tenant's own licensed data (LANE-PILOT, M2+), never
/// a catalogue row, and Appendix I's `none` (no data) decodes to no tier. `forl-registry`'s `sources` parser accepts
/// exactly these codes and `none`; BD-035's `sources_parser_token_parity` holds the two to the same set (P3 C02).
pub const CATALOGUE_TIERS: [LicenceTier; 5] = [
    LicenceTier::TierA,
    LicenceTier::TierBAttribution,
    LicenceTier::TierBShareAlike,
    LicenceTier::TierCInternalCalibrationOnly,
    LicenceTier::ReferenceOnlyNoDerivedFit,
];

/// The Appendix I right codes the catalogue decodes. `PrivateNoEgress` belongs to `TierD`, so no catalogue row has it.
pub const RIGHT_CODES: [(&str, RedistributionRight); 5] = [
    ("RA", RedistributionRight::RedistributableWithAttribution),
    ("FR", RedistributionRight::FetchAtRunOnlyNoBundle),
    ("SA", RedistributionRight::ShareAlikeIsolatedStore),
    ("IM", RedistributionRight::InternalMetricsOnlyNoBytes),
    ("RO", RedistributionRight::ReferenceOnlyNoDerivedFit),
];

/// One catalogue row (§49.2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceCatalogRow {
    pub source_id: SourceId,
    pub family: SourceFamily,
    pub health: SourceHealth,
    pub verification: VerificationStamp,
    pub priority: Priority,
    /// `None` is Appendix I's "— (no data)": the source publishes nothing FORL can use.
    pub tier: Option<LicenceTier>,
    /// `Some` exactly when `tier` is.
    pub redistribution: Option<RedistributionRight>,
    /// The row's own obligations (Appendix I's braces). Those its tier implies are added by [`Self::rights`].
    pub obligations: BTreeSet<LicenceObligation>,
    pub consumers: BTreeSet<Consumer>,
    /// Every other RR5 CSV column, verbatim, in CSV order.
    pub csv: Vec<(&'static str, String)>,
}

impl SourceCatalogRow {
    /// A copied CSV column by name (`publisher`, `licence_terms`, `frequency`, …).
    pub fn csv(&self, column: &str) -> Option<&str> {
        self.csv
            .iter()
            .find(|(name, _)| *name == column)
            .map(|(_, value)| value.as_str())
    }

    /// The row's rights for lane routing and labels, or `None` for a no-data row.
    pub fn rights(&self) -> Option<SourceRights> {
        Some(SourceRights {
            source: self.source_id.clone(),
            tier: self.tier?,
            redistribution: self.redistribution?,
            obligations: self.obligations.clone(),
        })
    }

    /// Whether the row carries `tu`: its terms are unverified, so it admits only quarantine capture (§49.3).
    pub fn terms_unverified(&self) -> bool {
        self.obligations
            .contains(&LicenceObligation::TermsUnverified)
    }
}

/// The loaded catalogue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceCatalog {
    content: Digest32,
    classifier: String,
    rows: BTreeMap<SourceId, SourceCatalogRow>,
}

/// Why the catalogue did not load.
#[derive(Debug)]
pub enum CatalogueError {
    /// forl-store's 506 (missing or unreadable file) or forl-registry's 902, relayed with its raise site.
    Load(RegistryLoadError),
    /// The installed phase precedes WK0's catalogue. No rows exist, empty or otherwise.
    NotInstalled { installed: Milestone },
    /// forl-registry admitted a row this decode cannot type: a defect in one of the two crates, never a refusal code.
    Inconsistent { source: String, detail: String },
}

impl CatalogueError {
    /// The registered refusal: the relayed 506 or 902. The other variants are outcomes or defects, not codes.
    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        match self {
            Self::Load(error) => error.to_refusal(),
            Self::NotInstalled { installed } => Err(RefusalAdapterError::Unregistered {
                kind: "catalogue_not_installed",
                what: format!("the source catalogue is a WK0 registry; installed is {installed:?}"),
            }),
            Self::Inconsistent { source, detail } => Err(RefusalAdapterError::Unregistered {
                kind: "catalogue_decode_defect",
                what: format!("{source}: {detail}"),
            }),
        }
    }
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(error) => write!(f, "{error}"),
            Self::NotInstalled { installed } => {
                write!(f, "the source catalogue is not installed at {installed:?}")
            }
            Self::Inconsistent { source, detail } => write!(
                f,
                "{source}: forl-registry admitted a row forl-src cannot type: {detail}"
            ),
        }
    }
}

impl std::error::Error for CatalogueError {}

/// 915: a request was written for another `sources.toml` than the loaded one. Its rights may have been others.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CatalogueChanged {
    pub named: Digest32,
    pub loaded: Digest32,
}

impl CatalogueChanged {
    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        Ok(Refusal::new(915, None, crate::RAISED_BY, self.to_string())?)
    }
}

impl fmt::Display for CatalogueChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the request names the source catalogue {}, and {} is loaded",
            self.named, self.loaded
        )
    }
}

impl std::error::Error for CatalogueChanged {}

fn inconsistent(record: &SourceRecord, detail: impl Into<String>) -> CatalogueError {
    CatalogueError::Inconsistent {
        source: record.id.clone(),
        detail: detail.into(),
    }
}

fn pick<T: Copy>(
    record: &SourceRecord,
    field: &str,
    value: &str,
    options: impl IntoIterator<Item = (&'static str, T)>,
) -> Result<T, CatalogueError> {
    options
        .into_iter()
        .find(|(name, _)| *name == value)
        .map(|(_, t)| t)
        .ok_or_else(|| inconsistent(record, format!("{field} {value:?}")))
}

fn decode(record: &SourceRecord) -> Result<SourceCatalogRow, CatalogueError> {
    let source_id =
        SourceId::parse(&record.id).map_err(|e| inconsistent(record, format!("id: {e}")))?;
    let family = pick(
        record,
        "family",
        &record.family,
        SourceFamily::ALL.map(|f| (f.name(), f)),
    )?;
    let health = pick(
        record,
        "health",
        &record.health,
        SourceHealth::ALL.map(|h| (h.name(), h)),
    )?;
    let method = pick(
        record,
        "verification_method",
        &record.verification_method,
        VerificationMethod::ALL.map(|m| (m.name(), m)),
    )?;
    let column = |name: &str| {
        record
            .csv(name)
            .ok_or_else(|| inconsistent(record, format!("no {name} column")))
    };
    let verified_on = match column("verified_on")? {
        "unverified" => None,
        date => Some(date.to_owned()),
    };
    let priority = pick(
        record,
        "priority",
        column("priority")?,
        [
            ("P0", Priority::P0),
            ("P1", Priority::P1),
            ("P2", Priority::P2),
        ],
    )?;
    let tier = match record.tier.as_str() {
        "none" => None,
        code => Some(pick(
            record,
            "tier",
            code,
            CATALOGUE_TIERS.map(|t| (t.code(), t)),
        )?),
    };
    let redistribution = match &record.redistribution {
        Some(code) => Some(pick(record, "redistribution", code, RIGHT_CODES)?),
        None => None,
    };
    if tier.is_some() != redistribution.is_some() {
        return Err(inconsistent(
            record,
            "a tier without a right, or a right without a tier",
        ));
    }
    let mut obligations = BTreeSet::new();
    for id in &record.obligations {
        let parsed = LicenceObligationId::parse(id)
            .map_err(|e| inconsistent(record, format!("obligation {id}: {e}")))?;
        let obligation = LicenceObligation::resolve(&parsed)
            .map_err(|_| inconsistent(record, format!("obligation {id} does not resolve")))?;
        obligations.insert(obligation);
    }
    let consumers = record
        .consumers
        .iter()
        .map(|code| {
            pick(
                record,
                "consumer",
                code,
                Consumer::ALL.map(|c| (c.code(), c)),
            )
        })
        .collect::<Result<_, _>>()?;
    Ok(SourceCatalogRow {
        source_id,
        family,
        health,
        verification: VerificationStamp {
            verified_on,
            method,
        },
        priority,
        tier,
        redistribution,
        obligations,
        consumers,
        csv: record.csv.clone(),
    })
}

impl SourceCatalog {
    /// Load `<registries>/sources.toml` through forl-store at the installed phase.
    pub fn load(registries: &Path, installed: Milestone) -> Result<Self, CatalogueError> {
        match load_registry::<Sources>(registries, installed).map_err(CatalogueError::Load)? {
            RegistryLoad::Loaded(loaded) => Self::from_rows(&loaded.rows, loaded.content),
            RegistryLoad::NotInstalled { installed, .. } => {
                Err(CatalogueError::NotInstalled { installed })
            }
        }
    }

    /// Type rows forl-registry has already parsed; `content` is the digest of the bytes they came from.
    pub fn from_rows(rows: &SourcesRows, content: Digest32) -> Result<Self, CatalogueError> {
        let mut out = BTreeMap::new();
        for record in &rows.sources {
            let row = decode(record)?;
            if out.insert(row.source_id.clone(), row).is_some() {
                return Err(inconsistent(record, "a second row for this source"));
            }
        }
        Ok(Self {
            content,
            classifier: rows.classifier.clone(),
            rows: out,
        })
    }

    /// The row for `source`, or 508 `UncataloguedSource`: a source with no row is never fetched (INV-DATA-06).
    pub fn row(&self, source: &SourceId) -> Result<&SourceCatalogRow, RightsRefusal> {
        self.rows
            .get(source)
            .ok_or_else(|| RightsRefusal::UncataloguedSource {
                source: source.clone(),
            })
    }

    /// §49.3 use rule 2's default for every row with unknown terms (`tu`): a quarantine-capture grant, `Fetch` and
    /// `Retain` of the whole source with basis `QuarantineCapture`, to the quarantine store's rights-review principal and
    /// never to an analysis tenant (lead decision P3-L4). Each grant's id is `quarantine:<source id>`, in id order.
    /// A row with known terms gets none: its use needs an affirmative grant from evidence (BD-375 records the P0 rows').
    pub fn quarantine_capture_grants(
        &self,
        rights_review_principal: &TenantId,
        valid_from: UtcInstant,
    ) -> Result<Vec<UseGrant>, GrantError> {
        self.iter()
            .filter(|row| row.terms_unverified())
            .map(|row| {
                let id = UseGrantId::parse(&format!("quarantine:{}", row.source_id)).expect(
                    "a source id prefixed with `quarantine:` is a registry token by construction",
                );
                UseGrant::quarantine_capture(
                    id,
                    rights_review_principal.clone(),
                    row.source_id.clone(),
                    valid_from,
                )
            })
            .collect()
    }

    /// Decide one act on a source of this catalogue (§49.3 use rules 1, 2 and 6). Whether anybody has verified the source's terms is for its
    /// row to say and not for a grant: while nobody has, quarantine capture is all that counts, whatever else somebody wrote. Once somebody
    /// has, quarantine capture ends. Whoever uses a catalogued source asks here; [`grant::decide`] sees no row.
    pub fn decide(
        &self,
        grants: &[UseGrant],
        request: &UseRequest<'_>,
        context: &GrantContext<'_>,
    ) -> Result<UseDecision, RightsRefusal> {
        let unverified = self.row(request.source)?.terms_unverified();
        let counts =
            |grant: &&UseGrant| (grant.spec().basis == GrantBasis::QuarantineCapture) == unverified;
        let counting: Vec<UseGrant> = grants.iter().filter(counts).cloned().collect();
        Ok(grant::decide(&counting, request, context))
    }

    /// Rows in id order.
    pub fn iter(&self) -> impl Iterator<Item = &SourceCatalogRow> {
        self.rows.values()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// BLAKE3 of the `sources.toml` bytes the catalogue came from.
    pub fn content(&self) -> Digest32 {
        self.content
    }

    /// 915 unless `named` is the catalogue that is loaded.
    pub fn require(&self, named: Digest32) -> Result<(), CatalogueChanged> {
        if named == self.content {
            Ok(())
        } else {
            Err(CatalogueChanged {
                named,
                loaded: self.content,
            })
        }
    }

    /// The rights classifier (`D10-v2`).
    pub fn classifier(&self) -> &str {
        &self.classifier
    }
}
