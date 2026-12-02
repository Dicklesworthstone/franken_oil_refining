//! `registries/sources.toml` (schema owner BD-035; plan §49.1–§49.3, Appendix I): the source catalogue, one row per
//! `SRC:<id>`, written by `scripts/registry/import_sources.py` from the RR5 CSV and Appendix I's D10-v2 cells.
//!
//! The parse is strict, and every refusal is a 902 `registry_load_rejected` naming file, row and lint id:
//! - an unknown field, a missing field or an empty CSV cell;
//! - a schema version other than 1, or a classifier other than `D10-v2` (`SchemaVersion`);
//! - a bare R5 id (`EIA-06`) where `SRC:EIA-06` belongs (`BadId`), and any id outside §60.9's `SRC` production;
//! - a family that disagrees with the id's prefix (`sources/family-prefix`), a second row for an id
//!   (`sources/duplicate-row`), a row count other than `meta.rows` (`sources/row-count`);
//! - a tier without a redistribution right, or `none` with one (`sources/tier-right`);
//! - an obligation id outside forl-src's grammar (`BadValue`) or named twice (`sources/duplicate-obligation`), and an
//!   unknown or repeated consumer code (`BadValue`, `sources/duplicate-consumer`).
//!
//! The CSV columns stay text, copied verbatim; forl-src types the rights columns. The checks here are a superset of
//! what forl-src's decode needs, so a loaded catalogue always decodes.

use crate::ids::{self, IdKind};
use crate::read::{Obj, R, document, invariant, is_iso_date};
use crate::{ErrorKind, Milestone, RegistrySchema};
use std::collections::BTreeSet;

/// The source catalogue's schema.
pub struct Sources;

/// The classifier the rights columns follow (§49.3). A new classifier is a new schema decision, not a new row.
pub const SOURCES_CLASSIFIER: &str = "D10-v2";

/// The RR5 CSV columns, copied verbatim under their CSV names (the id excepted, which gains `SRC:`).
pub const CSV_TEXT_COLUMNS: [&str; 20] = [
    "jurisdiction",
    "publisher",
    "dataset_name",
    "form_or_series_id",
    "url",
    "api_or_download_route",
    "format",
    "granularity_entity",
    "granularity_geo",
    "frequency",
    "publication_lag",
    "history_start",
    "licence_terms",
    "status_2026",
    "key_fields",
    "what_it_answers",
    "what_it_cannot",
    "gym_use",
    "priority",
    "verified_on",
];

/// §49.2's `SourceFamily`, with the id prefix each one owns.
pub const FAMILIES: [(&str, &str); 8] = [
    ("Eia", "EIA"),
    ("FedOther", "FED"),
    ("Epa", "EPA"),
    ("StateOrDistrict", "ST"),
    ("Canada", "CA"),
    ("Assay", "ASY"),
    ("Intl", "INT"),
    ("Geo", "GEO"),
];

/// Appendix I's tiers (`none` is its "— (no data)").
pub const TIERS: [&str; 6] = ["A", "B-at", "B-sa", "C", "REF", "none"];
/// Appendix I's redistribution rights.
pub const RIGHTS: [&str; 5] = ["RA", "FR", "SA", "IM", "RO"];
/// §49.2's `SourceHealth` without `Gone`, which the import never writes (a Gone row needs `last_seen` and a mirror).
pub const HEALTH: [&str; 7] = [
    "Active",
    "ActiveRedefined",
    "Delayed",
    "Suspended",
    "Discontinued",
    "Archived",
    "Unknown",
];
/// RR5 §0's verification methods.
pub const METHODS: [&str; 4] = [
    "api-call",
    "fetched-page",
    "search-snippet",
    "memory-unverified",
];
/// Appendix I's FORL consumer codes.
pub const CONSUMERS: [&str; 18] = [
    "XW", "AC", "AS", "AS(A)", "AS(B)", "AS(ref)", "HC", "FL", "CVC", "GZ", "EM", "CT", "NB", "RL",
    "GS", "WF", "PP", "CX",
];
/// Obligation codes that carry a payload (`at:<notice>`), and those that never do.
pub const PAYLOAD_CODES: [&str; 5] = ["at", "sa", "3p", "sl", "k"];
pub const BARE_CODES: [&str; 6] = ["nc", "nr", "nd", "nf", "cp", "tu"];

/// One catalogue row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRecord {
    /// `SRC:<FAMILY>-<NN>`.
    pub id: String,
    /// One of [`FAMILIES`], agreeing with the id's prefix.
    pub family: String,
    /// The CSV's other columns, in [`CSV_TEXT_COLUMNS`] order, verbatim and never empty.
    pub csv: Vec<(&'static str, String)>,
    pub verification_method: String,
    pub health: String,
    pub tier: String,
    /// `None` exactly when the tier is `none`.
    pub redistribution: Option<String>,
    /// forl-src obligation ids, in file order.
    pub obligations: Vec<String>,
    pub consumers: Vec<String>,
}

impl SourceRecord {
    /// A copied CSV column by name.
    pub fn csv(&self, column: &str) -> Option<&str> {
        self.csv
            .iter()
            .find(|(name, _)| *name == column)
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourcesRows {
    pub bead: String,
    pub classifier: String,
    /// Where the CSV columns and the rights cells were imported from.
    pub csv: String,
    pub rights: String,
    /// The rows in file order (the CSV's order); ids are unique.
    pub sources: Vec<SourceRecord>,
}

const NAME: &str = "sources";

/// forl-src's registry-token grammar for obligation payloads: ASCII alphanumerics and `-_.:`, alphanumeric at both ends.
fn token(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.ends_with(|c: char| c.is_ascii_alphanumeric())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

/// Whether `id` is an obligation id forl-src resolves: a bare code, or a payload code with a token payload.
pub fn obligation_id_ok(id: &str) -> bool {
    match id.split_once(':') {
        Some((code, payload)) => PAYLOAD_CODES.contains(&code) && token(payload),
        None => BARE_CODES.contains(&id),
    }
}

fn row(o: &mut Obj<'_>) -> R<SourceRecord> {
    let id = o.str("id")?;
    o.set_row(id.clone());
    if !id.starts_with("SRC:") {
        return o.fail(
            ErrorKind::BadId,
            "id",
            format!("{id:?} is a bare R5 id; the catalogue writes SRC:{id}"),
        );
    }
    if let Err(why) = ids::check(IdKind::Source, &id) {
        return o.fail(ErrorKind::BadId, "id", format!("{id:?}: {why}"));
    }
    let family = o.str("family")?;
    let Some((_, prefix)) = FAMILIES.iter().find(|(name, _)| *name == family) else {
        return o.fail(
            ErrorKind::BadValue,
            "family",
            format!("{family:?} is not a SourceFamily"),
        );
    };
    if id["SRC:".len()..].split('-').next() != Some(*prefix) {
        return Err(o.invariant(
            "sources/family-prefix",
            "family",
            format!("{family} owns the prefix {prefix}, not {id}"),
        ));
    }
    let mut csv = Vec::with_capacity(CSV_TEXT_COLUMNS.len());
    for column in CSV_TEXT_COLUMNS {
        csv.push((column, o.text(column)?));
    }
    let verified_on = &csv[CSV_TEXT_COLUMNS.len() - 1].1;
    if verified_on != "unverified" && !is_iso_date(verified_on) {
        return o.fail(
            ErrorKind::BadValue,
            "verified_on",
            format!("{verified_on:?} is neither a date nor \"unverified\""),
        );
    }
    let priority = &csv[CSV_TEXT_COLUMNS.len() - 2].1;
    if !["P0", "P1", "P2"].contains(&priority.as_str()) {
        return o.fail(
            ErrorKind::BadValue,
            "priority",
            format!("{priority:?} is not P0, P1 or P2"),
        );
    }
    let verification_method = one_of(o, "verification_method", &METHODS)?;
    let health = one_of(o, "health", &HEALTH)?;
    let tier = one_of(o, "tier", &TIERS)?;
    let redistribution = match o.opt_str("redistribution")? {
        Some(right) if RIGHTS.contains(&right.as_str()) => Some(right),
        Some(right) => {
            return o.fail(
                ErrorKind::BadValue,
                "redistribution",
                format!("{right:?} is not one of {}", RIGHTS.join(", ")),
            );
        }
        None => None,
    };
    if (tier == "none") != redistribution.is_none() {
        return Err(o.invariant(
            "sources/tier-right",
            "redistribution",
            format!("tier {tier} with redistribution {redistribution:?}: a right exactly when there is a tier"),
        ));
    }
    let obligations = o.strs("obligations")?;
    let mut seen = BTreeSet::new();
    for (i, obligation) in obligations.iter().enumerate() {
        if !obligation_id_ok(obligation) {
            return o.fail(
                ErrorKind::BadValue,
                &format!("obligations[{i}]"),
                format!("{obligation:?} is not an obligation id (a bare code or <code>:<token>)"),
            );
        }
        if !seen.insert(obligation.as_str()) {
            return Err(o.invariant(
                "sources/duplicate-obligation",
                &format!("obligations[{i}]"),
                format!("{obligation} is named twice"),
            ));
        }
    }
    let consumers = o.strs("consumers")?;
    let mut seen = BTreeSet::new();
    for (i, consumer) in consumers.iter().enumerate() {
        if !CONSUMERS.contains(&consumer.as_str()) {
            return o.fail(
                ErrorKind::BadValue,
                &format!("consumers[{i}]"),
                format!("{consumer:?} is not an Appendix I consumer code"),
            );
        }
        if !seen.insert(consumer.as_str()) {
            return Err(o.invariant(
                "sources/duplicate-consumer",
                &format!("consumers[{i}]"),
                format!("{consumer} is named twice"),
            ));
        }
    }
    Ok(SourceRecord {
        id,
        family,
        csv,
        verification_method,
        health,
        tier,
        redistribution,
        obligations,
        consumers,
    })
}

fn one_of(o: &mut Obj<'_>, k: &str, options: &[&str]) -> R<String> {
    let s = o.str(k)?;
    if options.contains(&s.as_str()) {
        Ok(s)
    } else {
        o.fail(
            ErrorKind::BadValue,
            k,
            format!("{s:?} is not one of {}", options.join(", ")),
        )
    }
}

impl RegistrySchema for Sources {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-035";
    type Rows = SourcesRows;

    fn count(rows: &SourcesRows) -> usize {
        rows.sources.len()
    }

    fn parse(bytes: &[u8]) -> R<SourcesRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        let mut m = root.table("meta")?;
        m.version("version", 1)?;
        let bead = m.id("bead", IdKind::Bead)?;
        m.schema("classifier", SOURCES_CLASSIFIER)?;
        let csv = m.text("csv")?;
        let rights = m.text("rights")?;
        let declared: usize = m.uint("rows")?;
        m.finish()?;
        let mut sources = Vec::new();
        let mut ids = BTreeSet::new();
        for mut o in root.tables("source")? {
            let record = row(&mut o)?;
            o.finish()?;
            if !ids.insert(record.id.clone()) {
                return Err(invariant(
                    NAME,
                    "sources/duplicate-row",
                    &record.id,
                    "id",
                    "a second row for this source",
                ));
            }
            sources.push(record);
        }
        root.finish()?;
        if sources.len() != declared {
            return Err(invariant(
                NAME,
                "sources/row-count",
                "-",
                "meta.rows",
                format!(
                    "meta.rows is {declared}, the file has {} rows",
                    sources.len()
                ),
            ));
        }
        Ok(SourcesRows {
            bead,
            classifier: SOURCES_CLASSIFIER.to_owned(),
            csv,
            rights,
            sources,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &str = "[meta]\nversion = 1\nbead = \"BD-035\"\nclassifier = \"D10-v2\"\ncsv = \"c\"\nrights = \"r\"\n";

    fn source(id: &str, family: &str, extra: &str) -> String {
        let mut s = format!("\n[[source]]\nid = \"{id}\"\nfamily = \"{family}\"\n");
        for column in CSV_TEXT_COLUMNS {
            let value = match column {
                "priority" => "P0",
                "verified_on" => "2026-11-27",
                _ => "text",
            };
            s.push_str(&format!("{column} = \"{value}\"\n"));
        }
        s.push_str("verification_method = \"api-call\"\nhealth = \"Active\"\n");
        if !extra.contains("tier =") {
            s.push_str("tier = \"A\"\nredistribution = \"RA\"\n");
        }
        if !extra.contains("obligations =") {
            s.push_str(&format!("obligations = [\"at:{id}\"]\n"));
        }
        if !extra.contains("consumers =") {
            s.push_str("consumers = [\"AC\"]\n");
        }
        s.push_str(extra);
        s
    }

    fn doc(rows: usize, body: &str) -> Vec<u8> {
        format!("{META}rows = {rows}\n{body}").into_bytes()
    }

    fn rule(bytes: &[u8]) -> String {
        let e = Sources::parse(bytes).unwrap_err();
        match &e.kind {
            ErrorKind::Invariant { rule } => (*rule).to_owned(),
            other => format!("{other:?}"),
        }
    }

    #[test]
    fn a_minimal_catalogue_parses() {
        let rows = Sources::parse(&doc(1, &source("SRC:EIA-01", "Eia", ""))).unwrap();
        assert_eq!(rows.sources.len(), 1);
        assert_eq!(rows.sources[0].csv("verified_on"), Some("2026-11-27"));
        assert_eq!(rows.sources[0].obligations, ["at:SRC:EIA-01"]);
    }

    #[test]
    fn each_row_rule_has_its_lint_id() {
        let two = format!(
            "{}{}",
            source("SRC:EIA-01", "Eia", ""),
            source("SRC:EIA-01", "Eia", "")
        );
        assert_eq!(rule(&doc(2, &two)), "sources/duplicate-row");
        assert_eq!(
            rule(&doc(2, &source("SRC:EIA-01", "Eia", ""))),
            "sources/row-count"
        );
        assert_eq!(
            rule(&doc(1, &source("SRC:EPA-01", "Eia", ""))),
            "sources/family-prefix"
        );
        assert_eq!(
            rule(&doc(
                1,
                &source(
                    "SRC:EIA-01",
                    "Eia",
                    "tier = \"none\"\nredistribution = \"RA\"\n"
                )
            )),
            "sources/tier-right"
        );
        assert_eq!(
            rule(&doc(1, &source("SRC:EIA-01", "Eia", "tier = \"A\"\n"))),
            "sources/tier-right"
        );
        assert_eq!(
            rule(&doc(
                1,
                &source("SRC:EIA-01", "Eia", "obligations = [\"tu\", \"tu\"]\n")
            )),
            "sources/duplicate-obligation"
        );
        assert_eq!(
            rule(&doc(
                1,
                &source("SRC:EIA-01", "Eia", "consumers = [\"AC\", \"AC\"]\n")
            )),
            "sources/duplicate-consumer"
        );
    }

    #[test]
    fn bad_values_ids_fields_and_versions_are_typed() {
        let kind = |bytes: &[u8]| Sources::parse(bytes).unwrap_err().kind.clone();
        assert_eq!(
            kind(&doc(1, &source("EIA-01", "Eia", ""))),
            ErrorKind::BadId
        );
        assert_eq!(
            kind(&doc(1, &source("SRC:EIA-1", "Eia", ""))),
            ErrorKind::BadId
        );
        assert_eq!(
            kind(&doc(1, &source("SRC:EIA-01", "Eia", "zz_unknown = 1\n"))),
            ErrorKind::UnknownField
        );
        let v2 = format!(
            "{}rows = 1\n{}",
            META.replace("version = 1", "version = 2"),
            source("SRC:EIA-01", "Eia", "")
        );
        assert!(matches!(
            kind(v2.as_bytes()),
            ErrorKind::SchemaVersion { .. }
        ));
        let d9 = format!(
            "{}rows = 1\n{}",
            META.replace("D10-v2", "D10-v1"),
            source("SRC:EIA-01", "Eia", "")
        );
        assert!(matches!(
            kind(d9.as_bytes()),
            ErrorKind::SchemaVersion { .. }
        ));
        for bad in ["\"at\"", "\"tu:x\"", "\"zz\"", "\"at:-x\"", "\"sa:a b\""] {
            let extra = format!("obligations = [{bad}]\n");
            assert_eq!(
                kind(&doc(1, &source("SRC:EIA-01", "Eia", &extra))),
                ErrorKind::BadValue,
                "{bad}"
            );
        }
        let extra = "consumers = [\"ZZ\"]\n";
        assert_eq!(
            kind(&doc(1, &source("SRC:EIA-01", "Eia", extra))),
            ErrorKind::BadValue
        );
        let unverified =
            source("SRC:EIA-01", "Eia", "").replace("\"2026-11-27\"", "\"unverified\"");
        assert!(Sources::parse(&doc(1, &unverified)).is_ok());
        let undated = source("SRC:EIA-01", "Eia", "").replace("\"2026-11-27\"", "\"recently\"");
        assert_eq!(kind(&doc(1, &undated)), ErrorKind::BadValue);
        let empty = source("SRC:EIA-01", "Eia", "").replace("url = \"text\"", "url = \" \"");
        assert_eq!(kind(&doc(1, &empty)), ErrorKind::MissingField);
    }
}
