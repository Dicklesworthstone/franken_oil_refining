//! BD-031 planted fixture for `xtask lint refusals`. Never compiled: the lint reads it with `syn`.
//!
//! A trailing `// FINDING <rule>` or `// NOTE <rule>` marks the line where the lint must report that rule;
//! `xtask/tests/bd_031.rs` requires the reported findings and notes to equal the marked set exactly.
//! A line marked `// CLEAN` must produce nothing.

use forl_types::Refusal;

/// FORL-REF-995 in a doc comment is not a site.
pub fn sites(code: u16) {
    let _ = Refusal::new(958, None, "forl-store", String::new()); // FINDING unregistered_code
    let _ = Refusal::new(507, None, "forl-store", String::new()); // FINDING reissued_code
    let _ = Refusal::new(505, Some("freeze_without_ruling"), "forl-store", String::new()); // FINDING unregistered_subcase
    let _ = Refusal::new(502, None, "forl-src", String::new()); // FINDING raiser_not_enclosing_crate FINDING unregistered_raiser
    let _ = Refusal::new(code, None, "forl-store", String::new()); // NOTE unresolved_code
    let _ = Refusal::new(304, Some("freeze_without_ruling"), "forl-store", String::new()); // CLEAN
    let _ = "FORL-REF-604 is back"; // FINDING reissued_code
    // BD-029: forl-types' own subcases raised from a crate outside their owner set.
    let _ = Refusal::new(511, Some("strict_string_parse"), "forl-store", String::new()); // FINDING unregistered_raiser
    let _ = Refusal::new(902, Some("canonical_decode_rejected"), "forl-store", String::new()); // FINDING unregistered_raiser
    let _ = Refusal::new(505, Some("derived_id_mismatch"), "forl-store", String::new()); // FINDING unregistered_raiser
    let _ = "FORL-REF-604"; // CLEAN: the exact alias spelling, read for compatibility
}

pub enum PlantedError {
    Store,
    Sub,
    Foreign(u8),
    Gone,
    Relay(Inner),
}

impl PlantedError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Store => Some(505),
            Self::Sub => Some(304),
            Self::Foreign(_) => Some(102),
            Self::Gone => Some(708), // FINDING reissued_code
            Self::Relay(e) => e.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Store => Some("mid_log_corruption"),
            Self::Sub => Some("derived_id_mismatch"), // FINDING unregistered_subcase
            Self::Relay(e) => e.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Foreign(_) => "forl-unitops", // FINDING unregistered_raiser
            Self::Relay(e) => e.raised_by(),
            _ => "forl-store",
        }
    }
}

impl core::fmt::Display for PlantedError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "FORL-REF-994 {}", 1) // FINDING unregistered_code
    }
}

pub struct ForeignMismatch;

impl ForeignMismatch {
    pub const CODE: u16 = 924;
    pub const SUBCASE: &'static str = "energy_reference_mismatch";
    pub const RAISED_BY: &'static str = "forl-stream"; // NOTE relay_raiser_not_enclosing_crate FINDING unregistered_raiser
}

pub struct Unknown;

impl Unknown {
    pub const CODE: u16 = 993; // FINDING unregistered_code
}

pub struct Imbalance;

impl Imbalance {
    pub fn refusal_code(&self) -> Option<u16> { Some(102) } // FINDING unregistered_raiser
}

pub enum Wrapped {
    Stale,
}

impl Wrapped {
    pub fn code(&self) -> u16 {
        match self {
            Self::Stale => 502,
        }
    }

    pub fn to_refusal(&self) -> Refusal {
        Refusal::new(self.code(), None, "forl-src", String::new()) // FINDING raiser_not_enclosing_crate FINDING unregistered_raiser
    }
}

#[cfg(test)]
mod tests {
    fn planted() {
        let _ = super::Refusal::new(999, None, "forl-store", String::new()); // CLEAN: test code
    }
}

#[cfg(test)]
mod planted_tests;

#[test]
fn top_level_test() {
    let _ = Refusal::new(996, None, "forl-store", String::new()); // CLEAN: test code
}
