//! L-7: a file that was lifted from a sister repository says in its first line where it comes from, as `registries/lifts.toml` has it, and no file says so without a
//! row there (BD-176.1). Whether a file is still the one of the other repository but for its declared changes is a test of the crate that holds it.

use crate::unsafe_lint::{Finding, Report};
use forl_registry::{RegistrySchema, schemas::Lifts};
use std::collections::BTreeSet;
use std::path::Path;

pub const REGISTRY: &str = "registries/lifts.toml";
const SAYS: &str = "//! Lifted from ";

pub fn lint(root: &Path) -> Report {
    let mut report = Report::default();
    let at = |file: &str, line: usize, detail: String| Finding {
        krate: file.split('/').nth(1).unwrap_or_default().to_owned(),
        file: file.to_owned(),
        line,
        rule: "L-7",
        detail,
    };
    let bytes = match std::fs::read(root.join(REGISTRY)) {
        Ok(bytes) => bytes,
        Err(e) => {
            report.unreadable.push(at(REGISTRY, 0, e.to_string()));
            return report;
        }
    };
    let rows = match Lifts::parse(&bytes) {
        Ok(rows) => rows,
        Err(e) => {
            report.unparseable.push(at(REGISTRY, 0, e.to_string()));
            return report;
        }
    };
    let mut known = BTreeSet::new();
    for row in rows.files {
        let says = format!("{}, `{}` ({})", row.origin, row.path, row.licence);
        // The tests of a file may stand in one of their own, and that one comes from the same origin.
        for file in [Some(row.file), row.tests].into_iter().flatten() {
            match std::fs::read_to_string(root.join(&file)) {
                Err(e) => report.unreadable.push(at(&file, 0, e.to_string())),
                Ok(text) if !text.lines().take(3).any(|line| line.contains(&says)) => {
                    let what = format!("its head does not say that it comes from {says}");
                    report.findings.push(at(&file, 1, what));
                }
                Ok(_) => {}
            }
            known.insert(file);
        }
    }
    for path in crate::tree::listed_files(root).0 {
        let file = path.strip_prefix(root).unwrap_or(&path).to_string_lossy();
        if !file.ends_with(".rs") || known.contains(file.as_ref()) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if text.starts_with(SAYS) {
            let what = format!("it says that it was lifted, and {REGISTRY} has no row for it");
            report.findings.push(at(&file, 1, what));
        }
    }
    report
}
