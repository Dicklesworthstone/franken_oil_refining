//! Provisional single-writer journal and durable content-addressed bodies (§62.3).
#![forbid(unsafe_code)]

mod cas;
mod cut;
mod error;
mod frame;
mod journal;
mod record;
mod refusal;
mod registry;
mod repair;
mod snapshot;

pub use cas::{BlobStore, CasError, CasRef};
pub use cut::{ConsistentCutWitness, CoupledEvent, CutRecordRef, LogId};
pub use error::StoreError;
pub use journal::Journal;
pub use record::{Anchor, Body, Entry, INLINE_LIMIT, LogRecord, Metadata};
pub use registry::{
    LoadedRegistry, RegistryLoad, RegistryLoadError, installed_phase, load_all, load_named,
    load_registry,
};

/// What an S1 caller needs to load a registry through this crate without its own edge to forl-registry (§60.3 gives
/// forl-src only `types` and `store`): the installed phase, the source catalogue's schema and rows (BD-035), and the
/// WK0 archive register's in [`archive_rows`].
pub use forl_registry::Milestone;
pub use forl_registry::schemas::{SourceRecord, Sources, SourcesRows};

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
