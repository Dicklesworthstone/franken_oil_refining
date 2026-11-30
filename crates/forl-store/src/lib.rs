//! Durable content-addressed storage for the §62.3 append path.
#![forbid(unsafe_code)]

mod cas;

pub use cas::{BlobStore, CasError, CasRef};
