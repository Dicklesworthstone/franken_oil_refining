//! `registries/oracles.toml` (BD-093; plan §54.7, §64.7): the known answers that FORL's code is held to, where each comes
//! from, who checked it, and at which gate and arm it is used.
//!
//! Load-time rules, each named by its lint id:
//! - `oracles/duplicate-id`: a second row of this id, or a row for the whole of an oracle that is split into parts;
//! - `oracles/unchecked`: a row above `Estimated` without the checks that its bucket asks for. The last three buckets ask
//!   for two, by different people and against different sources, one of them looked up, and for nothing left open;
//! - `oracles/nothing-to-run`: an `Executable` row that has no case, or one that is still open;
//! - `oracles/no-input`: a case with answers and no inputs, or the reverse;
//! - `oracles/tolerance`: a tolerance narrower than half a unit of an answer's last digit, a relative one of a zero, or
//!   `exact` where nobody worked the answer out;
//! - `oracles/dual-scope`, `oracles/duplicate-admission`: a second admission for a gate's arm;
//! - `oracles/receipt`: a receipt that the row's status does not reach;
//! - `oracles/phase`: a phase that is not the one of the first gate that uses the oracle.
//!
//! [`admit_oracles`] holds the rows to the milestones. Whether a gate has the arm that a row names is L-PRED's question.

use super::gates::{GatePhase, arm, key, phase};
use super::workspace::MilestonesRows;
use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::Digest32;
use std::collections::BTreeMap;

pub struct Oracles;

const NAME: &str = "oracles";

/// How ready an oracle was when the plan sorted them (§64.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OracleBucket {
    Ready,
    Licensed,
    M0M1,
    M2M4,
    M4M6,
}

impl OracleBucket {
    pub const ALL: [(&'static str, Self); 5] = [
        ("ready", Self::Ready),
        ("licensed", Self::Licensed),
        ("m0-m1", Self::M0M1),
        ("m2-m4", Self::M2M4),
        ("m4-m6", Self::M4M6),
    ];

    /// How many checks a row of this bucket needs before it is more than an estimate.
    pub const fn checks(self) -> usize {
        match self {
            Self::Ready | Self::Licensed => 1,
            Self::M0M1 | Self::M2M4 | Self::M4M6 => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OracleStatus {
    Estimated,
    /// Its source was checked.
    SourceVerified,
    /// Its source was checked, and inputs and answers stand here for code to run against.
    Executable,
}

/// What a gate may use an oracle for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OracleScope {
    SourceOnly,
    Executable,
}

/// The gate run that used the oracle: its name, and the digest of its record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleReceipt {
    pub id: String,
    pub digest: Digest32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleAdmission {
    pub gate: String,
    /// `None` for a gate without arms.
    pub arm: Option<String>,
    pub phase: GatePhase,
    pub scope: OracleScope,
    pub receipt: Option<OracleReceipt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleCheck {
    /// Read in a text. Otherwise worked out again.
    pub looked_up: bool,
    pub against: String,
    pub by: String,
}

/// A number as its source prints it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OracleNumber {
    /// `digits × 10^power`.
    Printed { digits: i128, power: i32 },
    /// An exact fraction.
    Ratio(i64, i64),
}

impl OracleNumber {
    pub fn parse(text: &str) -> Option<Self> {
        if let Some((num, den)) = text.split_once('/') {
            let den: i64 = den.parse().ok().filter(|d| *d > 0)?;
            return Some(Self::Ratio(num.parse().ok()?, den));
        }
        let (body, power) = match text.split_once('e') {
            Some((body, power)) => (body, power.parse::<i16>().ok()?),
            None => (text, 0),
        };
        let (whole, part) = body.split_once('.').unwrap_or((body, ""));
        let plain = whole.strip_prefix('-').unwrap_or(whole);
        let figures = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        let sound = !plain.is_empty() && figures(plain) && figures(part);
        if !sound || body.ends_with('.') || body.len() > 32 || power.unsigned_abs() > 200 {
            return None;
        }
        Some(Self::Printed {
            digits: format!("{whole}{part}").parse().ok()?,
            power: i32::from(power) - part.len() as i32,
        })
    }

    pub fn value(self) -> f64 {
        match self {
            Self::Printed { digits, power } => decimal(digits, power),
            Self::Ratio(num, den) => num as f64 / den as f64,
        }
    }

    /// Half a unit of the last digit. A ratio has none.
    pub fn half_unit(self) -> Option<f64> {
        match self {
            Self::Printed { power, .. } => Some(decimal(5, power - 1)),
            Self::Ratio(..) => None,
        }
    }
}

fn decimal(digits: i128, power: i32) -> f64 {
    let text = format!("{digits}e{power}");
    text.parse()
        .expect("digits and a power of ten are a number")
}

/// One or more numbers and then their unit: `91 128 174 degF`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleQuantity {
    pub numbers: Vec<OracleNumber>,
    pub unit: String,
}

impl OracleQuantity {
    fn parse(text: &str) -> Option<Self> {
        let mut words = text.split(' ').peekable();
        let mut numbers = Vec::new();
        while let Some(n) = words.peek().and_then(|w| OracleNumber::parse(w)) {
            numbers.push(n);
            words.next();
        }
        let unit = words.collect::<Vec<_>>().join(" ");
        (!numbers.is_empty()).then_some(Self { numbers, unit })
    }
}

/// How far a result may lie from the answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OracleTolerance {
    /// Half a unit of the answer's last digit.
    AsPrinted,
    Exact,
    Absolute(f64),
    Relative(f64),
}

impl OracleTolerance {
    fn parse(text: &str) -> Option<Self> {
        let size = |s: &str| OracleNumber::parse(s).map(OracleNumber::value);
        match (text, text.strip_suffix(" relative")) {
            ("as printed", _) => Some(Self::AsPrinted),
            ("exact", _) => Some(Self::Exact),
            (_, Some(part)) => size(part).filter(|t| *t > 0.0).map(Self::Relative),
            (_, None) => size(text).filter(|t| *t > 0.0).map(Self::Absolute),
        }
    }

    /// The width around one answer. `None` where the answer does not allow this tolerance.
    pub fn around(self, answer: OracleNumber) -> Option<f64> {
        let half = answer.half_unit();
        let width = match self {
            Self::AsPrinted => return half,
            Self::Exact => return Some(0.0),
            Self::Absolute(width) => width,
            Self::Relative(part) => part * answer.value().abs(),
        };
        (width > 0.0 && half.is_none_or(|half| half <= width)).then_some(width)
    }
}

/// Something that the code must show: answers for given inputs, or a property in words.
#[derive(Clone, Debug, PartialEq)]
pub enum OracleCase {
    Answers {
        about: Option<String>,
        inputs: BTreeMap<String, OracleQuantity>,
        answers: BTreeMap<String, OracleQuantity>,
        within: OracleTolerance,
    },
    Property(String),
}

impl OracleCase {
    fn within(&self) -> Option<OracleTolerance> {
        match self {
            Self::Answers { within, .. } => Some(*within),
            Self::Property(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OracleRow {
    pub id: String,
    pub name: String,
    pub bucket: OracleBucket,
    pub phase: GatePhase,
    pub status: OracleStatus,
    pub source: String,
    /// The crates whose code is compared.
    pub crates: Vec<String>,
    pub checks: Vec<OracleCheck>,
    /// What is still missing.
    pub open: Option<String>,
    pub note: Option<String>,
    pub cases: Vec<OracleCase>,
    pub admissions: Vec<OracleAdmission>,
}

impl OracleRow {
    /// What the row's oracle may be used for at this gate and arm.
    pub fn admission(&self, gate: &str, arm: Option<&str>) -> Option<&OracleAdmission> {
        let mut all = self.admissions.iter();
        all.find(|a| a.gate == gate && a.arm.as_deref() == arm)
    }

    /// The oracle's number, without the part: `ORC-23` for `ORC-23.1`.
    pub fn whole(&self) -> &str {
        self.id.split('.').next().unwrap_or(&self.id)
    }
}

/// The rows by id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OraclesRows {
    pub source: String,
    pub oracles: BTreeMap<String, OracleRow>,
}

/// `ORC-07`, or `ORC-23.1` for a part of an oracle.
pub fn is_oracle_id(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("ORC-") else {
        return false;
    };
    let (number, part) = rest.split_once('.').unwrap_or((rest, "1"));
    let figures = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    number.len() == 2 && figures(number) && part.len() == 1 && figures(part) && part != "0"
}

fn check(mut o: Obj<'_>) -> R<OracleCheck> {
    let row = OracleCheck {
        looked_up: o.pick("how", &[("looked up", true), ("worked out", false)])?,
        against: o.text("against")?,
        by: o.text("by")?,
    };
    o.finish()?;
    Ok(row)
}

fn receipt(o: &mut Obj<'_>, k: &str) -> R<OracleReceipt> {
    let mut r = o.table(k)?;
    let receipt = OracleReceipt {
        id: r.text("id")?,
        digest: r.digest("digest")?,
    };
    r.finish()?;
    Ok(receipt)
}

fn admission(mut o: Obj<'_>, status: OracleStatus) -> R<OracleAdmission> {
    let gate = key(&mut o, "gate")?;
    let arm = o.opt("arm", arm)?;
    let scopes = [
        ("SourceOnly", OracleScope::SourceOnly),
        ("Executable", OracleScope::Executable),
    ];
    let scope = o.pick("scope", &scopes)?;
    let receipt = o.opt("receipt", receipt)?;
    let least = match scope {
        OracleScope::SourceOnly => OracleStatus::SourceVerified,
        OracleScope::Executable => OracleStatus::Executable,
    };
    if receipt.is_some() && status < least {
        let what = format!("the row is {status:?}, and this use needs {least:?}");
        return Err(o.invariant("oracles/receipt", "receipt", what));
    }
    let phase = phase(&mut o, "phase")?;
    o.finish()?;
    Ok(OracleAdmission {
        gate,
        arm,
        phase,
        scope,
        receipt,
    })
}

fn quantities(o: &mut Obj<'_>, k: &str) -> R<BTreeMap<String, OracleQuantity>> {
    let mut out = BTreeMap::new();
    for (name, text) in o.opt(k, Obj::map_str)?.unwrap_or_default() {
        let Some(quantity) = OracleQuantity::parse(&text) else {
            let what = format!("{name}: {text:?} does not begin with a number");
            return o.bad(k, what);
        };
        out.insert(name, quantity);
    }
    Ok(out)
}

fn case(mut o: Obj<'_>, worked_out: bool) -> R<OracleCase> {
    if o.has("property") {
        let property = o.text("property")?;
        o.finish()?;
        return Ok(OracleCase::Property(property));
    }
    let about = o.opt("about", Obj::text)?;
    let inputs = quantities(&mut o, "inputs")?;
    let answers = quantities(&mut o, "answers")?;
    if inputs.is_empty() || answers.is_empty() {
        let what = "an answer needs the inputs that it belongs to, and inputs need an answer";
        return Err(o.invariant("oracles/no-input", "", what));
    }
    let text = o.str("within")?;
    let Some(within) = OracleTolerance::parse(&text) else {
        let what = format!("{text:?} is no tolerance");
        return o.bad("within", what);
    };
    if within == OracleTolerance::Exact && !worked_out {
        let what = "nobody worked the answer out, so its digits are only what was printed";
        return Err(o.invariant("oracles/tolerance", "within", what));
    }
    for (name, answer) in &answers {
        if answer.numbers.iter().any(|n| within.around(*n).is_none()) {
            let what = format!("{name} has too few digits for {text:?}, or it is a zero");
            return Err(o.invariant("oracles/tolerance", "within", what));
        }
    }
    o.finish()?;
    Ok(OracleCase::Answers {
        about,
        inputs,
        answers,
        within,
    })
}

fn oracle(mut o: Obj<'_>) -> R<OracleRow> {
    let id = o.str("id")?;
    if !is_oracle_id(&id) {
        return o.fail(ErrorKind::BadId, "id", format!("{id:?} is no oracle id"));
    }
    o.set_row(&id);
    let bucket = o.pick("bucket", &OracleBucket::ALL)?;
    let statuses = [
        ("Estimated", OracleStatus::Estimated),
        ("SourceVerified", OracleStatus::SourceVerified),
        ("Executable", OracleStatus::Executable),
    ];
    let status = o.pick("status", &statuses)?;
    let open = o.opt("open", Obj::text)?;
    let checks = o.tables("checks")?;
    let checks = checks.into_iter().map(check).collect::<R<Vec<_>>>()?;
    let worked_out = checks.iter().any(|c| !c.looked_up);
    let mut cases = Vec::new();
    for c in o.opt_tables("case")? {
        cases.push(case(c, worked_out)?);
    }
    // Two people have read two texts. Where every answer is exact, it follows from the problem, and working it out is as good as a second text.
    // An answer from measured constants is not: working that out again only shows that the first text was copied well.
    let mut within = cases.iter().filter_map(OracleCase::within).peekable();
    let derived = within.peek().is_some() && within.all(|w| w == OracleTolerance::Exact);
    let apart = |a: &OracleCheck, b: &OracleCheck| {
        a.by != b.by && a.against != b.against && a.looked_up && (b.looked_up || derived)
    };
    let enough = match bucket.checks() {
        1 => !checks.is_empty(),
        _ => open.is_none() && checks.iter().any(|a| checks.iter().any(|b| apart(a, b))),
    };
    if status > OracleStatus::Estimated && !enough {
        let what = format!(
            "{status:?} takes {} independent checks here, and nothing open where it is more than one",
            bucket.checks()
        );
        return Err(o.invariant("oracles/unchecked", "checks", what));
    }
    if status == OracleStatus::Executable && (cases.is_empty() || open.is_some()) {
        let what = "an Executable row has a case, and nothing about it is open";
        return Err(o.invariant("oracles/nothing-to-run", "status", what));
    }
    let mut admissions: Vec<OracleAdmission> = Vec::new();
    for a in o.tables("admissions")? {
        let new = admission(a, status)?;
        let same = |old: &&OracleAdmission| old.gate == new.gate && old.arm == new.arm;
        if let Some(old) = admissions.iter().find(same) {
            let (rule, what) = match old.scope == new.scope {
                true => ("oracles/duplicate-admission", "is twice there"),
                false => ("oracles/dual-scope", "is SourceOnly and Executable at once"),
            };
            let at = new.arm.as_deref().unwrap_or("no arm");
            let what = format!("{} at {} ({at}) {what}", id, new.gate);
            return Err(o.invariant(rule, "admissions", what));
        }
        admissions.push(new);
    }
    let first = phase(&mut o, "phase")?;
    let used = admissions.iter().map(|a| a.phase.ordinal()).min();
    if used.is_some_and(|used| used != first.ordinal()) {
        let what = "it is the phase of the first gate that uses the oracle";
        return Err(o.invariant("oracles/phase", "phase", what));
    }
    let crates = o.strs("crates")?;
    if crates.is_empty() {
        let what = "nobody could say from when on code can be compared";
        return Err(o.invariant("oracles/no-crate", "crates", what));
    }
    let row = OracleRow {
        name: o.text("name")?,
        source: o.text("source")?,
        crates,
        note: o.opt("note", Obj::text)?,
        phase: first,
        id,
        bucket,
        status,
        checks,
        open,
        cases,
        admissions,
    };
    o.finish()?;
    Ok(row)
}

/// The rows against the milestones (INV-VV-06): code can only be compared at a phase in which its crate exists.
pub fn admit_oracles(oracles: &OraclesRows, milestones: &MilestonesRows) -> R<()> {
    for row in oracles.oracles.values() {
        let runs = |a: &&OracleAdmission| a.scope == OracleScope::Executable;
        for a in row.admissions.iter().filter(runs) {
            let there = |krate: &String| {
                let mut all = milestones.milestones.values();
                all.any(|m| m.id.ordinal() <= a.phase.ordinal() && m.creates.contains(krate))
            };
            if let Some(krate) = row.crates.iter().find(|c| !there(c)) {
                let what = format!(
                    "{} runs it at {}, before {krate} exists",
                    a.gate,
                    a.phase.as_str()
                );
                let rule = "oracles/before-its-crate";
                return Err(invariant(NAME, rule, &row.id, "crates", what));
            }
        }
    }
    Ok(())
}

impl RegistrySchema for Oracles {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-093";
    type Rows = OraclesRows;

    fn parse(bytes: &[u8]) -> R<OraclesRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        root.version("schema_version", 1)?;
        let mut rows = OraclesRows {
            source: root.text("source")?,
            oracles: BTreeMap::new(),
        };
        for o in root.tables("oracle")? {
            let row = oracle(o)?;
            let clash = |old: &&OracleRow| {
                old.id == row.id
                    || (old.whole() == row.whole()
                        && (old.id == old.whole() || row.id == row.whole()))
            };
            if let Some(old) = rows.oracles.values().find(clash) {
                let what = format!("{} stands there already", old.id);
                return Err(invariant(NAME, "oracles/duplicate-id", &row.id, "id", what));
            }
            rows.oracles.insert(row.id.clone(), row);
        }
        root.finish()?;
        Ok(rows)
    }

    fn count(rows: &OraclesRows) -> usize {
        rows.oracles.len()
    }
}
