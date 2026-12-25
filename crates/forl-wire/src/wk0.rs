//! Receipts written before this crate existed (§62.6; P1 ruling S1 G02-12).
//!
//! `xtask receipt write` and BD-028's script print a receipt as one line of JSON: the fields of `forl.receipt.v1` between
//! those of the `receipt` log profile (§72.3). A compile job has no catalogue, no calendars and no battery, and those
//! lines say so with `null`. `forl.receipt.v1` refuses an input that is merely missing, so such a line does not validate.
//! [`read_wk0_receipt`] names what it lacks and builds the receipt that supersedes it. The original is never edited: the
//! new receipt carries its digest among the run's artifacts, under [`SUPERSEDED`].
//!
//! Nothing is made up. What the original does not say is written as "none declared" or as the weakest claim there is,
//! and each such field is named in [`Wk0Reading::lacking`]. A line without a budget cannot be superseded at all.

use crate::budget::{JobBudgetDecl, RetryPolicyDecl, ScratchQuotaDecl};
use crate::error::WireError;
use crate::receipt::{
    BuildProfile, GitRev, RECEIPT_SCHEMA, ReproducibilityReceipt, RunResult, RunnerNeutralRun,
    VerificationOrigin, declared_none, no_determinism_claim,
};
use forl_types::{DecodeError, DecodeErrorKind, Digest32, HostScope, JsonValue, WorkUnits};
use std::collections::{BTreeMap, BTreeSet};

/// The artifact under which a superseding receipt cites the plain BLAKE3 of the original file.
pub const SUPERSEDED: &str = "superseded:forl.receipt.v1";

/// The §62.6 fields. Each is read below, so all must stand in the line, if only as `null`.
const RECEIPT_KEYS: [&str; 18] = [
    "battery_or_case",
    "calendars",
    "catalogue",
    "determinism",
    "fa_bundle",
    "gate_eligible",
    "gate_runs",
    "lane",
    "output",
    "profile",
    "run",
    "rustc_version",
    "schema",
    "scope",
    "stack_lock",
    "target_triple",
    "transcript_or_input_root",
    "verified_by",
];
/// The log profile's own fields. The superseding receipt does not repeat them.
const LOG_KEYS: [&str; 12] = [
    "bead",
    "fsleaf",
    "inputs",
    "job_budget",
    "lockfile_blake3",
    "log_profile",
    "notes",
    "outputs",
    "stack_lock_parts",
    "tool_versions",
    "toolchain",
    "ts_utc",
];
const RUN_KEYS: [&str; 8] = [
    "artifacts",
    "dependency_closure",
    "host",
    "job_budget",
    "job_manifest",
    "result",
    "source_commit",
    "toolchain",
];
const BUDGET_KEYS: [&str; 10] = [
    "cores",
    "mem_bytes",
    "mem_gb",
    "poll_quota",
    "priority",
    "retries",
    "scratch",
    "wall_min",
    "wall_ns",
    "work",
];

/// One field that the original leaves out, and what the superseding receipt says there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lacking {
    pub field: &'static str,
    pub written: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wk0Reading {
    /// Plain BLAKE3 of the original's bytes, as `b3sum` prints it.
    pub original: Digest32,
    /// Empty if the original validates as it stands.
    pub lacking: Vec<Lacking>,
    pub receipt: ReproducibilityReceipt,
}

/// Reads the bytes of one WK0 receipt file: one line of JSON.
pub fn read_wk0_receipt(file: &[u8]) -> Result<Wk0Reading, WireError> {
    let text = std::str::from_utf8(file).map_err(|_| refuse("schema", "not UTF-8"))?;
    let json = JsonValue::parse(text.trim_end()).map_err(|e| refuse("schema", e.what))?;
    let mut reading = Reading {
        lacking: Vec::new(),
    };
    let top = Object::of("schema", &json)?;
    if top.text("schema")? != RECEIPT_SCHEMA {
        return Err(refuse("schema", top.text("schema")?));
    }
    top.has_only(&[&RECEIPT_KEYS[..], &LOG_KEYS[..]].concat())?;
    for field in ["fa_bundle", "gate_eligible", "lane", "scope"] {
        if *top.value(field)? != JsonValue::Null {
            return Err(refuse(field, "a WK0 receipt has none"));
        }
    }
    if *top.value("gate_runs")? != JsonValue::Array(Vec::new()) {
        return Err(refuse("gate_runs", "a WK0 receipt has none"));
    }

    let original = Digest32::of_content(file);
    let run = reading.run(&top, original)?;
    let determinism = top.object("determinism")?;
    determinism.has_only(&["class", "host_scope", "worker_invariance"])?;
    for field in ["class", "worker_invariance"] {
        if *determinism.value(field)? != JsonValue::Null {
            return Err(refuse("determinism", "a WK0 receipt claims none"));
        }
    }
    reading.lacks("determinism.class", "C4Uncontrolled: no claim");
    reading.lacks("determinism.worker_invariance", "untested");
    let determinism =
        no_determinism_claim(run.dependency_closure, host(&determinism, "host_scope")?)?;
    let receipt = ReproducibilityReceipt {
        lane: None,
        gate_eligible: BTreeSet::new(),
        target_triple: top.text("target_triple")?.to_owned(),
        rustc_version: top.text("rustc_version")?.to_owned(),
        profile: top.word("profile", BuildProfile::parse)?,
        stack_lock: top.digest("stack_lock")?,
        catalogue: reading.input(&top, "catalogue")?,
        calendars: reading.input(&top, "calendars")?,
        battery_or_case: reading.input(&top, "battery_or_case")?,
        transcript_or_input_root: top.digest("transcript_or_input_root")?,
        determinism,
        scope: None,
        verified_by: match top.text("verified_by")? {
            "LocalSelfVerified" => VerificationOrigin::LocalSelfVerified,
            other => return Err(refuse("verified_by", other)),
        },
        output: top.digest("output")?,
        fa_bundle: None,
        run,
        gate_runs: BTreeSet::new(),
    };
    receipt.validate()?;
    Ok(Wk0Reading {
        original,
        lacking: reading.lacking,
        receipt,
    })
}

fn refuse(field: &'static str, seen: &str) -> WireError {
    WireError::Decode {
        frame: RECEIPT_SCHEMA,
        field,
        seen: Some(seen.chars().take(80).collect()),
        error: DecodeError {
            kind: DecodeErrorKind::InvalidValue,
            schema: RECEIPT_SCHEMA,
            field: 0,
            offset: 0,
        },
    }
}

const fn missing(field: &'static str) -> WireError {
    WireError::Missing {
        frame: RECEIPT_SCHEMA,
        field,
    }
}

struct Object<'a> {
    at: &'static str,
    members: &'a [(String, JsonValue)],
}

impl<'a> Object<'a> {
    fn of(at: &'static str, value: &'a JsonValue) -> Result<Self, WireError> {
        match value {
            JsonValue::Object(members) => Ok(Self { at, members }),
            JsonValue::Null => Err(missing(at)),
            _ => Err(refuse(at, "no object")),
        }
    }

    fn find(&self, key: &str) -> Option<&'a JsonValue> {
        self.members
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    fn value(&self, key: &'static str) -> Result<&'a JsonValue, WireError> {
        self.find(key).ok_or(missing(key))
    }

    fn has_only(&self, keys: &[&str]) -> Result<(), WireError> {
        match self
            .members
            .iter()
            .find(|(name, _)| !keys.contains(&name.as_str()))
        {
            Some((unknown, _)) => Err(refuse(self.at, unknown)),
            None => Ok(()),
        }
    }

    fn object(&self, key: &'static str) -> Result<Self, WireError> {
        Self::of(key, self.value(key)?)
    }

    fn text(&self, key: &'static str) -> Result<&'a str, WireError> {
        match self.value(key)? {
            JsonValue::String(text) => Ok(text),
            JsonValue::Null => Err(missing(key)),
            _ => Err(refuse(key, "no text")),
        }
    }

    fn word<T>(&self, key: &'static str, parse: fn(&str) -> Option<T>) -> Result<T, WireError> {
        let text = self.text(key)?;
        parse(text).ok_or_else(|| refuse(key, text))
    }

    fn digest(&self, key: &'static str) -> Result<Digest32, WireError> {
        let text = self.text(key)?;
        text.parse().map_err(|_| refuse(key, text))
    }

    /// A whole number, if the line has one there.
    fn whole<T: TryFrom<u64>>(&self, key: &'static str) -> Result<Option<T>, WireError> {
        self.scaled(key, 1)
    }

    /// A decimal such as `4.0` times `unit`, if the line has one there. It must come out whole.
    fn scaled<T: TryFrom<u64>>(
        &self,
        key: &'static str,
        unit: u64,
    ) -> Result<Option<T>, WireError> {
        let text = match self.find(key) {
            None | Some(JsonValue::Null) => return Ok(None),
            Some(JsonValue::Number(text)) => text,
            Some(_) => return Err(refuse(key, "no number")),
        };
        exact_product(text, unit)
            .and_then(|n| T::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| refuse(key, text))
    }
}

/// `text` times `unit`, in whole numbers only: `None` for a sign, an exponent, a remainder or an overflow.
fn exact_product(text: &str, unit: u64) -> Option<u64> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits: u64 = format!("{whole}{part}").parse().ok()?;
    let below = 10u64.checked_pow(u32::try_from(part.len()).ok()?)?;
    let product = u128::from(digits) * u128::from(unit);
    let below = u128::from(below);
    (whole.starts_with(|c: char| c.is_ascii_digit()) && product.is_multiple_of(below))
        .then(|| u64::try_from(product / below).ok())
        .flatten()
}

/// The host of a WK0 receipt is always the one machine that it ran on.
fn host(of: &Object<'_>, key: &'static str) -> Result<HostScope, WireError> {
    let host = of.object(key)?;
    host.has_only(&["label", "scope", "triple"])?;
    match host.text("scope")? {
        "native" => Ok(HostScope::OneHost),
        other => Err(refuse(key, other)),
    }
}

struct Reading {
    lacking: Vec<Lacking>,
}

impl Reading {
    fn lacks(&mut self, field: &'static str, written: &'static str) {
        self.lacking.push(Lacking { field, written });
    }

    fn input(&mut self, top: &Object<'_>, key: &'static str) -> Result<Digest32, WireError> {
        if *top.value(key)? == JsonValue::Null {
            self.lacks(key, "declared none");
            return Ok(declared_none(key));
        }
        top.digest(key)
    }

    fn run(&mut self, top: &Object<'_>, original: Digest32) -> Result<RunnerNeutralRun, WireError> {
        let run = top.object("run")?;
        run.has_only(&RUN_KEYS)?;
        if top.value("job_budget")? != run.value("job_budget")? {
            return Err(refuse(
                "job_budget",
                "the line and its run declare two budgets",
            ));
        }
        let JsonValue::Array(listed) = run.value("artifacts")? else {
            return Err(refuse("artifacts", "no list"));
        };
        let mut artifacts = BTreeMap::from([(SUPERSEDED.to_owned(), original)]);
        for artifact in listed {
            let JsonValue::Array(pair) = artifact else {
                return Err(refuse("artifacts", "no pair"));
            };
            let [JsonValue::String(name), JsonValue::String(digest)] = &pair[..] else {
                return Err(refuse("artifacts", "no pair of texts"));
            };
            let digest = digest.parse().map_err(|_| refuse("artifacts", digest))?;
            if artifacts.insert(name.clone(), digest).is_some() {
                return Err(refuse("artifacts", name));
            }
        }
        let result = run.object("result")?;
        result.has_only(&["failed_step", "status"])?;
        Ok(RunnerNeutralRun {
            source_commit: run.word("source_commit", GitRev::parse)?,
            job_manifest: run.digest("job_manifest")?,
            dependency_closure: run.digest("dependency_closure")?,
            toolchain: run.digest("toolchain")?,
            host: host(&run, "host")?,
            result: result.word("status", RunResult::parse)?,
            artifacts,
            job_budget: self.budget(&run.object("job_budget")?)?,
        })
    }

    /// BD-021's lines declare cores, gigabytes and minutes. The rest of §58.5's budget is new since BD-033; the zeros
    /// that stand for it say that nothing was declared.
    fn budget(&mut self, b: &Object<'_>) -> Result<JobBudgetDecl, WireError> {
        b.has_only(&BUDGET_KEYS)?;
        let mem_bytes = self.converted(
            b.whole("mem_bytes")?,
            b.scaled("mem_gb", 1 << 30)?,
            Lacking {
                field: "job_budget.mem_bytes",
                written: "mem_gb in bytes",
            },
        )?;
        let wall_ns = self.converted(
            b.whole("wall_ns")?,
            b.scaled("wall_min", 60_000_000_000)?,
            Lacking {
                field: "job_budget.wall_ns",
                written: "wall_min in nanoseconds",
            },
        )?;
        let (retries, scratch) = (b.find("retries"), b.find("scratch"));
        let max_attempts = match retries {
            Some(retries) => Object::of("retries", retries)?.whole("max_attempts")?,
            None => None,
        };
        let (mut build_ssd, mut big_scratch) = (None, None);
        if let Some(scratch) = scratch {
            let scratch = Object::of("scratch", scratch)?;
            build_ssd = scratch.whole("build_ssd_bytes")?;
            big_scratch = scratch.whole("big_scratch_bytes")?;
        }
        Ok(JobBudgetDecl {
            cores: b.whole("cores")?.ok_or(missing("job_budget.cores"))?,
            mem_bytes,
            wall_ns,
            work: WorkUnits(self.declared(b.whole("work")?, "job_budget.work", 0)),
            poll_quota: self.declared(b.whole("poll_quota")?, "job_budget.poll_quota", 0),
            priority: self.declared(b.whole("priority")?, "job_budget.priority", 0),
            retries: RetryPolicyDecl {
                max_attempts: self.declared(max_attempts, "job_budget.retries", 1),
            },
            scratch: ScratchQuotaDecl {
                build_ssd_bytes: self.declared(build_ssd, "job_budget.scratch.build_ssd", 0),
                big_scratch_bytes: self.declared(big_scratch, "job_budget.scratch.big_scratch", 0),
            },
        })
    }

    fn declared<T: Copy>(&mut self, said: Option<T>, field: &'static str, otherwise: T) -> T {
        said.unwrap_or_else(|| {
            self.lacks(
                field,
                if field == "job_budget.retries" {
                    "not declared: one attempt"
                } else {
                    "not declared: 0"
                },
            );
            otherwise
        })
    }

    /// The exact field, or the older one in its unit. Where both stand, they must agree.
    fn converted(
        &mut self,
        exact: Option<u64>,
        older: Option<u64>,
        lack: Lacking,
    ) -> Result<u64, WireError> {
        match (exact, older) {
            (Some(exact), Some(older)) if exact != older => {
                Err(refuse(lack.field, "two amounts that differ"))
            }
            (Some(exact), _) => Ok(exact),
            (None, Some(older)) => {
                self.lacking.push(lack);
                Ok(older)
            }
            (None, None) => Err(missing(lack.field)),
        }
    }
}
