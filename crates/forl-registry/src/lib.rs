//! `forl-registry` (S0, Piperack). Plan §60.3: parsers and lints, bytes in and typed values out, for
//! `registries/*.toml`, including typed `(TenantId, RegionId)` rows. BD-032.
//!
//! The contract every registry follows (FE-02): a parser takes the registry's bytes and returns its typed rows or a
//! [`RegistryError`]. It never reads a file (S1 `forl-store` and the CLI load bytes), never panics, never returns a
//! partial result, and refuses unknown fields. Id fields go through the §60.9 grammar ([`ids`]). Rows are held in
//! `BTreeMap`s or in file order, so the same bytes give the same value on every host (L-8). The S1/V loader relays a
//! rejection as 902 `registry_load_rejected` ([`RegistryError::refusal`]).
//!
//! A registry belongs to the phase of the slice that owns it. [`hydrate`] refuses a registry whose phase is not
//! installed with [`ErrorKind::NotInstalled`], before reading its bytes.
//!
//! [`owner_lint`] is BD-001's Day-1 owner-ruling checker compiled into this crate. It returns the standalone checker's
//! verdicts rule for rule; the files it consults (the plan, ADRs, evidence links) are passed in, not read. [`lgate`] holds
//! the gate register against the labels of the beads (BD-086).
#![forbid(unsafe_code)]

mod error;
pub mod ids;
pub mod lgate;
pub mod nfc;
mod nfc_tables;
pub mod owner_lint;
mod phase;
mod read;
pub mod schemas;
pub mod toml;

pub use error::{ErrorKind, ErrorRecord, REGISTRY_LOAD_REJECTED, RegistryError};
pub use phase::Milestone;

/// One registry's schema: its name (the stem of `registries/<NAME>.toml`), the schema version this parser reads, the
/// phase of the slice that owns it, the bead that owns the schema, and the parse.
pub trait RegistrySchema {
    const NAME: &'static str;
    const SCHEMA_VERSION: u32;
    const PHASE: Milestone;
    const OWNER: &'static str;
    type Rows: Clone + std::fmt::Debug + PartialEq;

    /// Bytes in, typed rows out.
    fn parse(bytes: &[u8]) -> Result<Self::Rows, RegistryError>;

    /// The number of rows parsed (every array-of-tables row the schema keeps), for logs and load reports.
    fn count(rows: &Self::Rows) -> usize;
}

/// Parse a registry if its phase is installed. A registry of a later phase is refused with
/// [`ErrorKind::NotInstalled`] without reading its bytes: no placeholder rows, no empty set.
pub fn hydrate<S: RegistrySchema>(
    installed: Milestone,
    bytes: &[u8],
) -> Result<S::Rows, RegistryError> {
    if !S::PHASE.reached(installed) {
        return Err(RegistryError::from(ErrorRecord {
            registry: S::NAME,
            kind: ErrorKind::NotInstalled {
                phase: S::PHASE,
                installed,
            },
            row: "-".into(),
            path: "-".into(),
            detail: format!("owned by {}", S::OWNER),
        }));
    }
    S::parse(bytes)
}

/// A schema in the table of every registry, for the CI lint, the fuzz harness and the loader's dispatch by name.
#[derive(Clone, Copy, Debug)]
pub struct SchemaInfo {
    pub name: &'static str,
    pub schema_version: u32,
    pub phase: Milestone,
    pub owner: &'static str,
    /// The typed parse, returning the row count.
    pub check: fn(&[u8]) -> Result<usize, RegistryError>,
}

fn check_as<S: RegistrySchema>(bytes: &[u8]) -> Result<usize, RegistryError> {
    S::parse(bytes).map(|rows| S::count(&rows))
}

/// The table of schemas. Adding a registry means adding it here, which puts it under the fuzz harness and the CI lint
/// (`xtask/tests/bd_032.rs` refuses a schema without a fuzz seed).
macro_rules! registries {
    ($($ty:ty),* $(,)?) => {
        /// Every registry schema this crate parses, in name order.
        pub const SCHEMAS: &[SchemaInfo] = &[$(SchemaInfo {
            name: <$ty as RegistrySchema>::NAME,
            schema_version: <$ty as RegistrySchema>::SCHEMA_VERSION,
            phase: <$ty as RegistrySchema>::PHASE,
            owner: <$ty as RegistrySchema>::OWNER,
            check: check_as::<$ty>,
        }),*];
    };
}

registries!(
    schemas::Aliases,
    schemas::ArchiveSnapshots,
    schemas::AtomicWeightTable,
    schemas::Calendars,
    schemas::ClosePolicy,
    schemas::Crates,
    schemas::DecisionClasses,
    schemas::DepsAllowlist,
    schemas::GateRuns,
    schemas::Gates,
    schemas::Goals,
    schemas::HumanActs,
    schemas::HumanBudget,
    schemas::Lifts,
    schemas::LocBudget,
    schemas::Milestones,
    schemas::OpenData02Rows,
    schemas::Oracles,
    schemas::OwnerRulings,
    schemas::PremiseAttribution,
    schemas::Priority,
    schemas::Refusals,
    schemas::Sources,
    schemas::Tenants,
    schemas::TestMethodTable,
    schemas::UnitCardTable,
    schemas::Units,
);

/// The schema named `name`, if this crate has one.
pub fn schema(name: &str) -> Option<&'static SchemaInfo> {
    SCHEMAS.iter().find(|s| s.name == name)
}

/// The one load check, by registry name: [`hydrate`]'s phase rule, then the typed parse. The S1/V loader and the CI
/// lint (`xtask lint registries`) both call this, so a planted file gets the same lint id from either. `Ok` is the
/// row count.
pub fn load(name: &str, installed: Milestone, bytes: &[u8]) -> Result<usize, RegistryError> {
    let s = schema(name).ok_or_else(|| no_schema(name))?;
    if !s.phase.reached(installed) {
        return Err(RegistryError::from(ErrorRecord {
            registry: s.name,
            kind: ErrorKind::NotInstalled {
                phase: s.phase,
                installed,
            },
            row: "-".into(),
            path: "-".into(),
            detail: format!("owned by {}", s.owner),
        }));
    }
    (s.check)(bytes)
}

fn no_schema(name: &str) -> RegistryError {
    RegistryError::from(ErrorRecord {
        registry: "unknown",
        kind: ErrorKind::BadValue,
        row: "-".into(),
        path: "-".into(),
        detail: format!("no schema named {name:?}"),
    })
}

/// The canonical rendering of a registry that passes its typed parse: its TOML value tree written back by
/// [`toml::render`]. Same bytes, same rendering; two files that differ only in key order or layout render alike.
pub fn canonical(name: &str, bytes: &[u8]) -> Result<String, RegistryError> {
    let s = schema(name).ok_or_else(|| no_schema(name))?;
    (s.check)(bytes)?;
    let t = read::document(s.name, bytes)?;
    Ok(toml::render(&t))
}
