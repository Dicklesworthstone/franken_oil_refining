//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn kelvin(t: fs_qty::Temperature) -> f64 {
    t.value()
}
