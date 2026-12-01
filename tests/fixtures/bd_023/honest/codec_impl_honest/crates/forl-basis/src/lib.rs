//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub struct Rec(pub u8);

impl forl_types::CanonicalEncode for Rec {
    fn encode(&self) -> Vec<u8> {
        vec![self.0]
    }
}
