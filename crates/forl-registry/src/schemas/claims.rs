//! `forl-claims.json` (schema owner BD-086; plan §65.2): the claim rows. A row states one quantity in one context for one
//! build, and names the gates that must be live and green before anybody may cite it.
//!
//! The file is JSON at the repository's root, not a `registries/*.toml`, so it is no entry of [`crate::SCHEMAS`]. It is
//! read by the same strict reader: an unknown field, a missing one or a word outside its list is a 902
//! `registry_load_rejected` that names the row. `null` counts as absent. An empty list of rows loads.
//!
//! What a row leaves out is not asserted: without `eligibility` it may be cited nowhere. A gate's planted defect and
//! honest control stand in the row only where the gate register does not already hold them.

use super::gates::{arm, key};
use crate::RegistryError;
use crate::error::{ErrorKind, ErrorRecord};
use crate::read::{Obj, R, invariant};
use crate::toml::{Table, Value};
use forl_types::{DeterminismClass, Digest32, HostScope, JsonValue, LaneTag};
use std::collections::BTreeSet;

const NAME: &str = "forl-claims";

/// §64.2's four kinds of claim. A row that only control gates hold (integrity, admission, data, program) states no
/// number and has no kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VvClaimKind {
    Parity,
    KnownAnswers,
    ReconciliationPlausibility,
    Performance,
}

impl VvClaimKind {
    pub const ALL: [(&'static str, Self); 4] = [
        ("Parity", Self::Parity),
        ("KnownAnswers", Self::KnownAnswers),
        (
            "ReconciliationPlausibility",
            Self::ReconciliationPlausibility,
        ),
        ("Performance", Self::Performance),
    ];

    pub fn parse(text: &str) -> Option<Self> {
        let found = Self::ALL.iter().find(|(name, _)| *name == text);
        found.map(|(_, kind)| *kind)
    }
}

/// How exact the quantity is by its nature (§65.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exactness {
    Exact,
    Consistent,
    Structural,
    Estimated,
}

/// How much of the code that a row speaks of exists. It is kept apart from what the gates found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImplStatus {
    Unimplemented,
    Partial,
    Implemented,
}

/// A gate that a row binds, and what is on record for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimGate {
    pub gate: String,
    pub arm: Option<String>,
    /// A defect that the gate must catch. `None` where the register's own row names it.
    pub planted: Option<String>,
    /// A sound case that the gate must let through. `None` where the register's own row names it.
    pub honest: Option<String>,
    /// The digest of the gate's record, of its liveness run and of its run in `gate_runs.toml`.
    pub record: Option<Digest32>,
    pub liveness: Option<Digest32>,
    pub run: Option<Digest32>,
}

/// Where a row may be cited, once it is green.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Eligibility {
    pub lanes: Vec<LaneTag>,
    /// Whether it may say something about a named site.
    pub site_claims: bool,
}

/// One claim row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimRow {
    pub qoi: String,
    pub context: String,
    pub kind: Option<VvClaimKind>,
    pub build: String,
    pub parent: Option<Digest32>,
    pub owner_crates: Vec<String>,
    pub exactness: Exactness,
    pub determinism: DeterminismClass,
    pub host_scope: HostScope,
    pub implementation: ImplStatus,
    pub mandatory_gates: Vec<String>,
    pub gates: Vec<ClaimGate>,
    pub eligibility: Eligibility,
    /// The sentence that may be said once the row is green.
    pub wording: String,
    pub corpus_refs: Vec<String>,
    pub superseded_by: Option<Digest32>,
    /// The row's address: the digest of its compact JSON.
    pub digest: Digest32,
}

impl ClaimRow {
    /// The kind's word, or `None` for a row that states no number.
    pub fn kind_name(&self) -> Option<&'static str> {
        let found = VvClaimKind::ALL.iter().find(|(_, k)| Some(*k) == self.kind);
        found.map(|(name, _)| *name)
    }

    /// The row's key as one line: quantity, context, kind and build.
    pub fn key(&self) -> String {
        let kind = self.kind_name().unwrap_or("control");
        format!("{} | {} | {kind} | {}", self.qoi, self.context, self.build)
    }
}

fn syntax(detail: impl Into<String>) -> RegistryError {
    RegistryError::from(ErrorRecord {
        registry: NAME,
        kind: ErrorKind::Syntax { line: 0, col: 0 },
        row: "-".into(),
        path: "-".into(),
        detail: detail.into(),
    })
}

fn value(json: &JsonValue) -> R<Option<Value>> {
    Ok(Some(match json {
        JsonValue::Null => return Ok(None),
        JsonValue::Bool(b) => Value::Boolean(*b),
        JsonValue::String(s) => Value::String(s.clone()),
        JsonValue::Number(n) => Value::Integer(
            n.parse()
                .map_err(|_| syntax(format!("{n} is not a whole number")))?,
        ),
        JsonValue::Array(items) => {
            let mut out = Vec::new();
            for item in items {
                out.push(value(item)?.ok_or_else(|| syntax("a null inside a list"))?);
            }
            Value::Array(out)
        }
        JsonValue::Object(members) => {
            let mut out = Table::new();
            for (name, member) in members {
                if let Some(v) = value(member)? {
                    out.insert(name.clone(), v);
                }
            }
            Value::Table(out)
        }
    }))
}

fn gate(mut o: Obj) -> R<ClaimGate> {
    let gate = ClaimGate {
        gate: key(&mut o, "gate")?,
        arm: o.opt("arm", arm)?,
        planted: o.opt("planted", Obj::text)?,
        honest: o.opt("honest", Obj::text)?,
        record: o.opt("record", Obj::digest)?,
        liveness: o.opt("liveness", Obj::digest)?,
        run: o.opt("run", Obj::digest)?,
    };
    o.finish()?;
    Ok(gate)
}

fn eligibility(o: &mut Obj, k: &str) -> R<Eligibility> {
    let known = [
        ("PublicObserved", LaneTag::PublicObserved),
        ("ArchetypeSimulated", LaneTag::ArchetypeSimulated),
        ("SyntheticTruth", LaneTag::SyntheticTruth),
        ("PilotObserved", LaneTag::PilotObserved),
    ];
    let mut e = o.table(k)?;
    let mut lanes = Vec::new();
    for (i, lane) in e.strs("lanes")?.iter().enumerate() {
        match known.iter().find(|(name, _)| name == lane) {
            Some((_, tag)) => lanes.push(*tag),
            None => return e.bad("lanes", format!("entry {i}: {lane:?} is no lane")),
        }
    }
    let site_claims = e.bool("site_claims")?;
    e.finish()?;
    Ok(Eligibility { lanes, site_claims })
}

fn row(mut o: Obj, digest: Digest32) -> R<ClaimRow> {
    let qoi = o.text("qoi")?;
    o.set_row(qoi.clone());
    let row = ClaimRow {
        qoi,
        context: o.text("context")?,
        kind: o.opt("kind", |o, k| o.pick(k, &VvClaimKind::ALL))?,
        build: o.text("build")?,
        parent: o.opt("parent", Obj::digest)?,
        owner_crates: o.strs("owner_crates")?,
        exactness: o.pick(
            "exactness",
            &[
                ("XExact", Exactness::Exact),
                ("XConsist", Exactness::Consistent),
                ("XStruct", Exactness::Structural),
                ("XEst", Exactness::Estimated),
            ],
        )?,
        determinism: o.pick(
            "determinism",
            &[
                ("C0ExactCrossIsa", DeterminismClass::C0ExactCrossIsa),
                ("C1SameIsaWorkerInv", DeterminismClass::C1SameIsaWorkerInv),
                ("C2FixedSchedule", DeterminismClass::C2FixedSchedule),
                ("C3Statistical", DeterminismClass::C3Statistical),
                ("C4Uncontrolled", DeterminismClass::C4Uncontrolled),
            ],
        )?,
        host_scope: o.pick(
            "host_scope",
            &[HostScope::OneHost, HostScope::SameIsa, HostScope::CrossIsa].map(|h| (h.as_str(), h)),
        )?,
        implementation: o.pick(
            "implementation",
            &[
                ("Unimplemented", ImplStatus::Unimplemented),
                ("Partial", ImplStatus::Partial),
                ("Implemented", ImplStatus::Implemented),
            ],
        )?,
        mandatory_gates: o.strs("mandatory_gates")?,
        gates: o.tables("gates")?.into_iter().map(gate).collect::<R<_>>()?,
        eligibility: o.opt("eligibility", eligibility)?.unwrap_or_default(),
        wording: o.text("wording")?,
        corpus_refs: o.opt_strs("corpus_refs")?.unwrap_or_default(),
        superseded_by: o.opt("superseded_by", Obj::digest)?,
        digest,
    };
    if row.owner_crates.is_empty() {
        let what = "a row has an owner";
        return o.fail(ErrorKind::MissingField, "owner_crates", what);
    }
    let bound = |m: &&String| row.gates.iter().any(|g| g.gate == **m);
    if let Some(free) = row.mandatory_gates.iter().find(|m| !bound(m)) {
        let what = format!("{free} is not among the row's gates");
        return Err(o.invariant("claims/mandatory-unbound", "mandatory_gates", what));
    }
    if row.mandatory_gates.is_empty() {
        let what = "a row that no gate holds could never be refused";
        return Err(o.invariant("claims/no-gate", "mandatory_gates", what));
    }
    o.finish()?;
    Ok(row)
}

/// Read `forl-claims.json`: the rows in file order. Two rows with one key are refused.
pub fn read_claims(bytes: &[u8]) -> Result<Vec<ClaimRow>, RegistryError> {
    let text = std::str::from_utf8(bytes).map_err(|e| syntax(e.to_string()))?;
    let json = JsonValue::parse(text).map_err(|e| syntax(e.to_string()))?;
    let Some(Value::Table(table)) = value(&json)? else {
        return Err(syntax("the file is not one JSON object"));
    };
    let mut root = Obj::root(NAME, &table);
    root.version("schema_version", 1)?;
    let addresses = match json.get("rows") {
        Some(JsonValue::Array(rows)) => rows
            .iter()
            .map(|r| Digest32::of("forl.claim-row.v1", r.render().as_bytes()))
            .collect(),
        _ => Vec::new(),
    };
    let mut out: Vec<ClaimRow> = Vec::new();
    let mut keys = BTreeSet::new();
    for (o, digest) in root.opt_tables("rows")?.into_iter().zip(addresses) {
        let row = row(o, digest)?;
        if !keys.insert(row.key()) {
            let what = format!("a second row for {}", row.key());
            return Err(invariant(NAME, "claims/duplicate-key", &row.qoi, "-", what));
        }
        out.push(row);
    }
    root.finish()?;
    Ok(out)
}
