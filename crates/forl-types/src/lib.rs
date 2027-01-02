//! Shared record framing, content identity, validated identifiers and rights labels.
//! Encodings are provisional pending the durable-schema registry lock.
#![forbid(unsafe_code)]

mod codec;
mod digest;
#[cfg(feature = "digest-probe")]
mod digest_probe;
mod envelope;
pub use codec::*;
pub use digest::*;
#[cfg(feature = "digest-probe")]
pub use digest_probe::*;
pub use envelope::*;

#[cfg(feature = "domain-types")]
mod ids;
#[cfg(feature = "domain-types")]
pub use ids::*;
#[cfg(feature = "domain-types")]
mod descriptors;
#[cfg(feature = "domain-types")]
pub use descriptors::*;
#[cfg(feature = "domain-types")]
mod forecast_entry;
#[cfg(feature = "domain-types")]
pub use forecast_entry::*;
#[cfg(feature = "domain-types")]
mod ingest_capture;
#[cfg(feature = "domain-types")]
pub use ingest_capture::*;
#[cfg(feature = "domain-types")]
mod rights;
#[cfg(feature = "domain-types")]
pub use rights::*;

#[cfg(feature = "domain-types")]
pub mod time;
#[cfg(feature = "domain-types")]
pub use time::*;

#[cfg(feature = "domain-types")]
mod civil;
#[cfg(feature = "domain-types")]
pub use civil::*;

#[cfg(feature = "domain-types")]
mod world_index;
#[cfg(feature = "domain-types")]
pub use world_index::*;

#[cfg(feature = "domain-types")]
mod event;
#[cfg(feature = "domain-types")]
pub use event::*;

#[cfg(feature = "domain-types")]
mod history;
#[cfg(feature = "domain-types")]
pub use history::*;

#[cfg(feature = "domain-types")]
mod refusal;
#[cfg(feature = "domain-types")]
pub use refusal::*;

#[cfg(feature = "domain-types")]
mod refusal_catalogue_generated;

#[cfg(feature = "domain-types")]
mod json_fields;
#[cfg(feature = "domain-types")]
pub use json_fields::*;

#[cfg(feature = "domain-types")]
mod refusal_payload;
#[cfg(feature = "domain-types")]
pub use refusal_payload::*;

#[cfg(feature = "domain-types")]
mod refusal_adapters;
#[cfg(feature = "domain-types")]
pub use refusal_adapters::*;
