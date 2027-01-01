//! `xtask lint gates`: L-GATE is `forl-registry`'s (BD-086); this file hands it the tracker.

use crate::close_lint::Issue;
pub use forl_registry::lgate::{Finding, Labelled, Report, aliases, check, resolve};
use serde_json::{Value, json};

impl Labelled for Issue {
    fn bead(&self) -> &str {
        &self.bead
    }

    fn labels(&self) -> &[String] {
        &self.labels
    }
}

/// An L-GATE finding as a line of JSON.
pub fn finding_json(f: &Finding) -> Value {
    json!({"kind": "finding", "rule": "L-GATE", "lint_id": f.lint_id, "gate": f.gate, "arm": f.arm,
           "beads": f.beads, "due": f.due, "detail": f.detail})
}
