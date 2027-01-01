//! `registries/gate_runs.toml` (schema owner BD-086; plan §66.1, FE-41): the gate runs on record. The file only grows.
//!
//! A row holds the producer's record byte for byte, the file it was taken from and its BLAKE3. Every other field of a
//! [`GateRunRow`] is read out of the record, so nothing is written down twice. Refused at load, each a 902
//! `registry_load_rejected`: a record that is not the one its digest names (`gate_runs/record-digest`), a record that
//! names no gate, scope, configuration, input, start or commit (`gate_runs/record`), and a second row for a record
//! (`gate_runs/duplicate`).
//!
//! The week-0 producers wrote three shapes, and [`RunRecord::read`] reads them all. It guesses nothing: a record without
//! a verdict has none, and one without a predicate digest binds no predicate.

use super::gates::{is_arm, is_gate_key};
use crate::read::{Obj, R, document};
use crate::{Milestone, RegistrySchema};
use forl_types::{Digest32, JsonValue, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};

/// The schema of the gate runs.
pub struct GateRuns;

const NAME: &str = "gate_runs";

/// What a run found (§66.1). `NotTriggered` is recorded for one scope and says nothing about another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GateVerdict {
    Pass,
    Fail,
    Indeterminate,
    Pending,
    NotApplicable,
    NotTriggered,
}

impl GateVerdict {
    /// A verdict as the producers write it: `Pass` or `pass`, `NotApplicable` or `not_applicable`. A run that broke off
    /// (`error`) settled nothing.
    pub fn parse(text: &str) -> Option<Self> {
        let word: String = text.chars().filter(|c| *c != '_').collect();
        Some(match word.to_ascii_lowercase().as_str() {
            "pass" => Self::Pass,
            "fail" => Self::Fail,
            "indeterminate" | "error" => Self::Indeterminate,
            "pending" => Self::Pending,
            "notapplicable" => Self::NotApplicable,
            "nottriggered" => Self::NotTriggered,
            _ => return None,
        })
    }
}

/// What a gate's record says about its run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRecord {
    pub gate: String,
    pub arm: Option<String>,
    /// `None` when the record says that no predicate was registered at the time.
    pub predicate: Option<Digest32>,
    /// The digest that the record states for its scope, or the digest of the scope as it is written there.
    pub scope: Digest32,
    /// The same for the routed configuration, target and features.
    pub configuration: Digest32,
    /// Every digest that the record's inputs name.
    pub inputs: BTreeSet<Digest32>,
    pub started: UtcInstant,
    pub finished: Option<UtcInstant>,
    /// The commit that was judged: 40 lowercase hex digits.
    pub revision: String,
    pub verdict: Option<GateVerdict>,
}

/// One gate run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRunRow {
    /// The evidence file that the record was taken from, by its path in the repository.
    pub source: String,
    /// The BLAKE3 of the record's bytes. It is also the run's address.
    pub digest: Digest32,
    /// The record itself.
    pub record: String,
    pub run: RunRecord,
}

/// The runs in the order they were appended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GateRunRows {
    pub runs: Vec<GateRunRow>,
}

impl GateRunRows {
    /// The run whose record has this digest.
    pub fn get(&self, digest: Digest32) -> Option<&GateRunRow> {
        self.runs.iter().find(|r| r.digest == digest)
    }
}

fn plain(text: &str) -> Option<Digest32> {
    text.strip_prefix("blake3:").unwrap_or(text).parse().ok()
}

fn stated(tag: &'static str, value: &JsonValue) -> Digest32 {
    let said = value.get("digest").unwrap_or(value).as_str();
    said.and_then(plain)
        .unwrap_or_else(|| Digest32::of(tag, value.render().as_bytes()))
}

fn collect(value: &JsonValue, out: &mut BTreeSet<Digest32>) {
    match value {
        JsonValue::String(text) => out.extend(plain(text)),
        JsonValue::Array(items) => items.iter().for_each(|v| collect(v, out)),
        JsonValue::Object(members) => members.iter().for_each(|(_, v)| collect(v, out)),
        _ => {}
    }
}

impl RunRecord {
    /// Read a gate run's JSON record. The error names the member at fault.
    pub fn read(text: &str) -> Result<Self, (&'static str, String)> {
        let root = JsonValue::parse(text).map_err(|e| ("record", e.to_string()))?;
        let member = |k: &'static str| match root.get(k) {
            None | Some(JsonValue::Null) => None,
            some => some,
        };
        let need = |k: &'static str| member(k).ok_or((k, "the record has none".to_string()));
        let word = |k: &'static str| match member(k) {
            None => Ok(None),
            Some(JsonValue::String(s)) => Ok(Some(s.as_str())),
            Some(_) => Err((k, "is no text".to_string())),
        };
        let gate = word("gate")?.unwrap_or_default().to_string();
        if !is_gate_key(&gate) {
            return Err(("gate", format!("{gate:?} is not a gate key")));
        }
        let arm = word("arm")?.map(str::to_string);
        if let Some(a) = arm.as_deref().filter(|a| !is_arm(a)) {
            return Err(("arm", format!("{a:?} is not an arm id")));
        }
        let predicate = word("predicate_digest")?
            .map(|d| plain(d).ok_or(("predicate_digest", format!("{d:?} is no digest"))))
            .transpose()?;
        let mut inputs = BTreeSet::new();
        collect(need("inputs")?, &mut inputs);
        if inputs.is_empty() {
            return Err(("inputs", "names no digest".into()));
        }
        let window = need("window")?;
        let at = |names: [&str; 2]| {
            let said = names.iter().find_map(|n| window.get(n)?.as_str());
            said.map(|t| UtcInstant::parse(t).ok_or(("window", format!("{t:?} is no UTC time"))))
                .transpose()
        };
        let started = at(["started_utc", "first_capture_utc"])?
            .ok_or(("window", "does not say when the run began".to_string()))?;
        let finished = at(["finished_utc", "run_utc"])?;
        if finished.is_some_and(|end| end < started) {
            return Err(("window", "ends before it begins".into()));
        }
        let revision = word("revision")?.unwrap_or_default().to_string();
        let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        if revision.len() != 40 || !revision.bytes().all(hex) {
            return Err(("revision", format!("{revision:?} is not a full commit id")));
        }
        let verdict = word("verdict")?
            .map(|v| GateVerdict::parse(v).ok_or(("verdict", format!("{v:?} is no verdict"))))
            .transpose()?;
        Ok(Self {
            gate,
            arm,
            predicate,
            scope: stated("forl.gate-run.scope.v1", need("scope")?),
            configuration: stated("forl.gate-run.configuration.v1", need("configuration")?),
            inputs,
            started,
            finished,
            revision,
            verdict,
        })
    }
}

impl RegistrySchema for GateRuns {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    /// The first runs are week 0's.
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-086";
    type Rows = GateRunRows;

    fn parse(bytes: &[u8]) -> R<GateRunRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        root.version("schema_version", 1)?;
        let mut rows = GateRunRows::default();
        let mut seen: BTreeMap<Digest32, String> = BTreeMap::new();
        for mut o in root.opt_tables("run")? {
            let source = o.text("source")?;
            o.set_row(source.clone());
            let digest = o.digest("digest")?;
            let record = o.text("record")?;
            let actual = Digest32::of_content(record.as_bytes());
            if actual != digest {
                let what = format!("the row says {digest}, and the record's BLAKE3 is {actual}");
                return Err(o.invariant("gate_runs/record-digest", "digest", what));
            }
            let run = RunRecord::read(&record).map_err(|(member, why)| {
                o.invariant("gate_runs/record", "record", format!("`{member}` {why}"))
            })?;
            if let Some(first) = seen.insert(digest, source.clone()) {
                let what = format!("{first} already holds this record");
                return Err(o.invariant("gate_runs/duplicate", "digest", what));
            }
            o.finish()?;
            rows.runs.push(GateRunRow {
                source,
                digest,
                record,
                run,
            });
        }
        root.finish()?;
        Ok(rows)
    }

    fn count(rows: &GateRunRows) -> usize {
        rows.runs.len()
    }
}
