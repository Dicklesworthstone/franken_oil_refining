//! BD-023 fixture crate.
#![forbid(unsafe_code)]
use forl_claim::ExactValue as Cents;

pub fn paid() -> Cents {
    Cents::from_int(5_i64)
}
