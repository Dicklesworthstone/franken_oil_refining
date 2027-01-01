#![forbid(unsafe_code)]
//! Which gate holds which claim, and what a run of a gate settles (plan §64 to §66; BD-086). [`selection`] is the rule by
//! which G-SUB-RESOLVE is judged (BD-281), and [`oracles`] says what a run settles about a known answer (BD-093). [`plan`] reads the
//! plan's beads, and [`import`] says what a tracker lacks of them (BD-036.1). `inv_war_3`, built with `vv-m1`, holds the types of a season apart
//! from authority at the real site (BD-158).
//!
//! The rows come from `forl-registry`: the gates and their predicates, the runs on record and the claims. This crate holds
//! them against each other. It reads no file, and it runs no gate: a gate passes by its own run.

pub mod claims;
pub mod import;
#[cfg(feature = "vv-m1")]
pub mod inv_war_3;
pub mod lpred;
pub mod odds;
pub mod oracles;
pub mod plan;
pub mod readiness;
pub mod runs;
pub mod selection;

/// One thing that is wrong: the rule that says so, the row it is about, and what was found there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub lint_id: &'static str,
    pub row: String,
    pub detail: String,
}

impl Fault {
    pub(crate) fn new(lint_id: &'static str, row: &str, detail: impl Into<String>) -> Self {
        Self {
            lint_id,
            row: row.to_string(),
            detail: detail.into(),
        }
    }
}
