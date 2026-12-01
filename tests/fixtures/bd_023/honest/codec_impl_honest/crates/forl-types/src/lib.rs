//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub trait CanonicalEncode {
    fn encode(&self) -> Vec<u8>;
}
