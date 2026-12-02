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
/// forl-src only `types` and `store`): the installed phase, and the source catalogue's schema and rows (BD-035).
pub use forl_registry::Milestone;
pub use forl_registry::schemas::{SourceRecord, Sources, SourcesRows};
