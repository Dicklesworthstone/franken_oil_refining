//! Validated job declarations and cumulative work, retry, time and scratch accounting.
//! Runtime regions, Cx integration and seed/entropy bindings remain separate work.
#![forbid(unsafe_code)]

mod budget;
pub use budget::*;
