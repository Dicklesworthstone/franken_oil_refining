//! Provisional single-writer journal and durable content-addressed bodies (§62.3).
#![forbid(unsafe_code)]

mod bodies;
mod cas;
mod checkpoint;
mod cut;
mod error;
mod frame;
mod journal;
mod migration;
mod mmr;
mod projection;
mod record;
mod refusal;
mod registry;
mod repair;
mod segments;
mod snapshot;
#[cfg(feature = "fsqlite")]
mod sql;
mod steps;
mod sweep;
mod taint;
mod vintage;
mod writer;

pub use bodies::{LockEvent, MIGRATION_SCHEMA, VINTAGE_SCHEMA, Vintage};
pub use cas::{BlobStore, CasError, CasRef};
pub use cut::{ConsistentCutWitness, CoupledEvent, CutRecordRef, LogId};
pub use error::StoreError;
pub use journal::Journal;
pub use migration::{
    LockedSchema, MigrationLock, REGISTRY_LOCK_RULINGS, SchemaStatus, record_layouts,
};
pub use mmr::{
    CHECKPOINT_DOMAIN, Checkpoint, MMR_LEAF_DOMAIN, MMR_NODE_DOMAIN, MMR_ROOT_DOMAIN,
    MmrAccumulator, MmrProof, ProofStep, SEGMENT_HEADER_DOMAIN, SegmentHeader, SiblingSide,
};
pub use projection::{IndexedRecord, MEMINDEX_DIGEST, MemIndex, Projection, ProjectionMismatch};
pub use record::{Anchor, Body, Entry, INLINE_LIMIT, LogRecord, Metadata};
pub use registry::{
    LoadedRegistry, RegistryLoad, RegistryLoadError, installed_phase, load_all, load_named,
    load_registry, read_registry_file,
};
#[cfg(feature = "fsqlite")]
pub use sql::{ProjectionKey, SqlProjection};
#[doc(hidden)]
pub use steps::Step;
pub use sweep::{SWEEP_SCHEMA, Sweep};
pub use taint::{FieldKind, RECORD_SCHEMAS, RecordSchema, contains_secret_marker, forbidden_field};
pub use vintage::{VintageIndex, VintageRecord};
pub use writer::{WriteError, Writer, write_job};

/// What an S1 caller needs to load a registry through this crate without its own edge to forl-registry (§60.3 gives
/// forl-src only `types` and `store`): the installed phase, the source catalogue's schema and rows (BD-035), and the
/// WK0 archive register's in [`archive_rows`].
pub use forl_registry::Milestone;
pub use forl_registry::schemas::{SourceRecord, Sources, SourcesRows};

/// The tokens `forl-registry`'s `sources` parser accepts, and its obligation-id check. forl-src decodes the same sets;
/// BD-035's `sources_parser_token_parity` test holds the two halves of the decode together (P3 C02). A module,
/// because the names are generic.
pub mod source_tokens {
    pub use forl_registry::schemas::{
        BARE_CODES, CONSUMERS, FAMILIES, HEALTH, METHODS, PAYLOAD_CODES, RIGHTS, TIERS,
        obligation_id_ok,
    };
}

/// The WK0 archive register's schema and parsed rows (`registries/archive_snapshots.toml`; BD-002 owns the schema),
/// which forl-src types as `ArchiveSnapshot`s (BD-035). A module, because the row types' names are generic.
pub mod archive_rows {
    pub use forl_registry::schemas::{
        ArchiveSnapshots, ArchiveSnapshotsRows, Budget, Designation, FileEntry, OpenData03, Part,
        PartStatus, Snapshot, SnapshotStatus, Store,
    };
    /// The value type of the capture tool's unvalidated extra keys.
    pub use forl_registry::toml::Value;
}
