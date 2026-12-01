//! BD-001's Day-1 owner-ruling checker (`scripts/owner/owner_rulings.py`, `check`), compiled.
//!
//! [`check`] applies the standalone checker's rules in its order and returns the same rejections: row, field, rule,
//! kind and, for the inputs the checker accepts, detail text. It reads no file: the registry bytes, the plan's Part X
//! text (for the §69.2 R1 aliases), repository files (ADRs, evidence links) and the bead map come in through
//! [`Inputs`]. Where the checker's Python semantics decide a verdict, they are kept: `bool` counts as an integer for a
//! queue rank, iterating a string yields its characters, membership in a string is a substring test, `\d` matches every
//! Unicode decimal digit, `$` also matches before a final newline, and `str.strip` removes Python's whitespace.
//!
//! Known differences, none of which changes a verdict on a registry the checker can read:
//! - where the checker raises an exception (a `[[ruling]]` entry that is not a table, a TOML date-time in a ruling
//!   row, an `alias` that is an integer), this lint returns a typed rejection instead of crashing;
//! - the detail text of `toml_unparsable` is this crate's TOML error, not `tomllib`'s, and a value's `repr` in detail
//!   text treats unassigned code points as printable;
//! - an owner default containing a character that can compose with the one before it (NFC quick check `Maybe`) is
//!   reported `default_not_canonical` even when it is in NFC: deciding needs composition data this crate does not
//!   carry, so the lint fails closed.

use crate::nfc::{self, QuickCheck};
use crate::nfc_tables::{PY_DECIMAL, PY_SPACE};
use crate::toml::{self, Table, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

macro_rules! rule_ids {
    ($($r:literal),* $(,)?) => { [$(($r, concat!("owner_rulings/", $r))),*] };
}

/// The registry schema the checker reads.
pub const SCHEMA: &str = "forl.owner_rulings.v1";
/// The domain prefix of a row digest.
pub const ROW_DOMAIN: &str = "forl.owner_rulings.row.v1\n";
const BLOCKERS: [&str; 6] = [
    "OPEN-OWN-02",
    "OPEN-OWN-04",
    "OPEN-OWN-15",
    "OPEN-OWN-17",
    "OPEN-OWN-18",
    "OPEN-OWN-19",
];
const OWNER_ROUTED: [&str; 4] = ["OPEN-DATA-03", "OPEN-DEL-01", "OPEN-DEL-03", "OPEN-SEC-01"];
const SUPERSEDED_REQUIRED: [&str; 1] = ["OPEN-SEC-02"];
const LEAD_ROW: &str = "OPEN-R1-04";
const STATUSES: [&str; 3] = ["Default", "Ruled", "Superseded"];
const REQUIRED: [&str; 17] = [
    "id",
    "alias",
    "owner_role",
    "decider",
    "question",
    "options",
    "deciding_evidence",
    "default",
    "default_digest",
    "status",
    "decide_by",
    "recommendation",
    "cost_of_default",
    "reversible",
    "blocks",
    "durable_output_blocker",
    "row_digest",
];
const TEXT_FIELDS: [&str; 8] = [
    "owner_role",
    "decider",
    "question",
    "deciding_evidence",
    "default",
    "recommendation",
    "cost_of_default",
    "reversible",
];

/// A rejection's class, which sets the exit code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Schema,
    Input,
    Integrity,
}

impl Kind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Schema => "schema",
            Kind::Input => "input",
            Kind::Integrity => "integrity",
        }
    }
}

/// One rejection, as the checker records it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rejection {
    pub row: String,
    pub field: String,
    pub rule: String,
    pub detail: String,
    pub kind: Kind,
}

/// The checker's verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub rejections: Vec<Rejection>,
}

impl Verdict {
    /// 8 on any integrity rejection, else 5 on any input rejection, else 3 on any rejection, else 0.
    pub fn exit_code(&self) -> u8 {
        let kinds: BTreeSet<Kind> = self.rejections.iter().map(|r| r.kind).collect();
        if kinds.contains(&Kind::Integrity) {
            8
        } else if kinds.contains(&Kind::Input) {
            5
        } else if kinds.is_empty() {
            0
        } else {
            3
        }
    }

    fn add(&mut self, row: &str, field: &str, rule: &str, detail: impl Into<String>, kind: Kind) {
        self.rejections.push(Rejection {
            row: row.into(),
            field: field.into(),
            rule: rule.into(),
            detail: detail.into(),
            kind,
        });
    }
}

/// What the checker reads besides the registry.
pub struct Inputs<'a> {
    /// The plan's Part X text, or the full detail of `plan_unreadable` when it could not be read.
    pub plan: Result<&'a str, String>,
    /// The plan's path as the checker names it (`planning/plan_parts/13_partX.md`), for `plan_unreadable`.
    pub plan_path: &'a str,
    /// A repository file's bytes by its path relative to the root, `None` when no such file exists.
    pub repo_file: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    /// The tracker's bead ids (`--bead-map`), the reason the map could not be read, or `None` when none is given.
    pub bead_map: Option<Result<BTreeSet<String>, String>>,
}

// ---------------------------------------------------------------------------------------------------------------------
// Python semantics.
// ---------------------------------------------------------------------------------------------------------------------

fn in_ranges(c: char, ranges: &[(u32, u32)]) -> bool {
    let cp = c as u32;
    ranges
        .binary_search_by(|&(a, b)| {
            if b < cp {
                std::cmp::Ordering::Less
            } else if a > cp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

fn py_space(c: char) -> bool {
    in_ranges(c, PY_SPACE)
}

/// `\d` in a Python `str` pattern.
fn py_digit(c: char) -> bool {
    in_ranges(c, PY_DECIMAL)
}

fn py_strip(s: &str) -> &str {
    s.trim_matches(py_space)
}

/// `$` matches at the end or before a final newline.
fn dollar(s: &str) -> &str {
    s.strip_suffix('\n').unwrap_or(s)
}

/// Exactly `n` Python digits.
fn ndigits(s: &str, n: usize) -> bool {
    s.chars().count() == n && s.chars().all(py_digit)
}

fn some_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(py_digit)
}

/// `[A-Z][A-Z0-9]*-\d{2}` exactly.
fn token_dd(s: &str) -> bool {
    let Some((tok, d)) = s.split_once('-') else {
        return false;
    };
    tok.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && tok
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && ndigits(d, 2)
}

/// `^OPEN-(?:OWN-\d{2}|[A-Z][A-Z0-9]*-\d{2})$`.
fn id_re(s: &str) -> bool {
    dollar(s).strip_prefix("OPEN-").is_some_and(token_dd)
}

/// `^(?:OPEN-OWN-U\d{2}|OPEN-[A-Z][A-Z0-9]*-\d{2}|DR-\d{2}|DR-X\d+-\d+)$`.
fn alias_re(s: &str) -> bool {
    let s = dollar(s);
    s.strip_prefix("OPEN-OWN-U").is_some_and(|d| ndigits(d, 2))
        || s.strip_prefix("OPEN-").is_some_and(token_dd)
        || s.strip_prefix("DR-").is_some_and(|d| ndigits(d, 2))
        || s.strip_prefix("DR-X")
            .and_then(|r| r.split_once('-'))
            .is_some_and(|(a, b)| some_digits(a) && some_digits(b))
}

/// `^BD-\d{3}(?:\.\d+)?$`.
fn bead_re(s: &str) -> bool {
    dollar(s)
        .strip_prefix("BD-")
        .is_some_and(|t| match t.split_once('.') {
            Some((n, sub)) => ndigits(n, 3) && some_digits(sub),
            None => ndigits(t, 3),
        })
}

/// `^ADR-(\d{3})(?:[-_.].*)?\.md$` on a basename; the ADR number.
fn adr_re(name: &str) -> Option<u32> {
    let s = dollar(name);
    let rest = s.strip_prefix("ADR-")?;
    let digits: String = rest.chars().take(3).collect();
    if !ndigits(&digits, 3) {
        return None;
    }
    let tail = &rest[digits.len()..];
    let ok = tail == ".md"
        || (tail.ends_with(".md")
            && tail.len() > 3
            && matches!(tail.as_bytes()[0], b'-' | b'_' | b'.')
            && !tail[..tail.len() - 3].contains('\n'));
    if !ok {
        return None;
    }
    // int() of Python digits: every Nd digit has a decimal value.
    digits
        .chars()
        .try_fold(0u32, |acc, c| decimal_value(c).map(|d| acc * 10 + d))
}

/// The decimal value of an Nd character: Nd digits come in contiguous runs of ten, zero first.
fn decimal_value(c: char) -> Option<u32> {
    let cp = c as u32;
    PY_DECIMAL
        .iter()
        .find(|&&(a, b)| a <= cp && cp <= b)
        .map(|&(a, _)| (cp - a) % 10)
}

/// `^\d{3} [a-z_]+$`.
fn refusal_code_re(s: &str) -> bool {
    let s = dollar(s);
    let Some((n, name)) = s.split_once(' ') else {
        return false;
    };
    ndigits(n, 3) && !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

/// `[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}` anywhere in `s`.
fn has_email(s: &str) -> bool {
    let b = s.as_bytes();
    let label = |c: u8| c.is_ascii_alphanumeric() || c == b'-';
    for (at, _) in s.match_indices('@') {
        if at == 0 || !(b[at - 1].is_ascii_alphanumeric() || b"._%+-".contains(&b[at - 1])) {
            continue;
        }
        let dom: Vec<u8> = b[at + 1..]
            .iter()
            .copied()
            .take_while(|&c| label(c) || c == b'.')
            .collect();
        for i in 1..dom.len() {
            if dom[i] != b'.' {
                continue;
            }
            let head = &dom[..i];
            let labels_ok = !head.is_empty()
                && head[0] != b'.'
                && head[head.len() - 1] != b'.'
                && !head.windows(2).any(|w| w == b"..");
            let tld_ok = dom.len() > i + 2
                && dom[i + 1].is_ascii_alphabetic()
                && dom[i + 2].is_ascii_alphabetic();
            if labels_ok && tld_ok {
                return true;
            }
        }
    }
    false
}

/// Python truthiness.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Integer(i)) => *i != 0,
        Some(Value::Float(f)) => *f != 0.0,
        Some(Value::Boolean(b)) => *b,
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Table(t)) => !t.is_empty(),
        Some(Value::Datetime(_)) => true,
    }
}

/// `for x in (v or [])`: list elements, a string's characters, a table's keys.
fn py_iter(v: Option<&Value>) -> Vec<Value> {
    if !truthy(v) {
        return Vec::new();
    }
    match v {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::String(s)) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        Some(Value::Table(t)) => t.keys().map(|k| Value::String(k.clone())).collect(),
        _ => Vec::new(),
    }
}

/// `needle in (v or [])`.
fn py_in(needle: &str, v: Option<&Value>) -> bool {
    if !truthy(v) {
        return false;
    }
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .any(|x| matches!(x, Value::String(s) if s == needle)),
        Some(Value::String(s)) => s.contains(needle),
        Some(Value::Table(t)) => t.contains_key(needle),
        _ => false,
    }
}

/// `isinstance(v, int)`, where `bool` is an `int`.
fn py_int(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Integer(i)) => Some(*i),
        Some(Value::Boolean(b)) => Some(i64::from(*b)),
        _ => None,
    }
}

fn str_of(v: Option<&Value>) -> Option<&str> {
    match v {
        Some(Value::String(s)) => Some(s),
        _ => None,
    }
}

fn non_printable(c: char) -> bool {
    let cp = c as u32;
    c.is_control()
        || matches!(cp, 0xA0 | 0xAD | 0x1680 | 0x2000..=0x200F | 0x2028..=0x202F | 0x205F..=0x2064 | 0x2066..=0x206F)
        || matches!(cp, 0x3000 | 0xFEFF | 0xFFF9..=0xFFFB | 0xE000..=0xF8FF | 0xF0000..=0x10FFFF)
        || matches!(cp, 0x600..=0x605 | 0x61C | 0x6DD | 0x70F | 0x180E | 0xE0001 | 0xE0020..=0xE007F)
        || (cp & 0xFFFE) == 0xFFFE
}

/// Python's `repr` of a string.
fn repr_str(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(q);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == q => {
                out.push('\\');
                out.push(c);
            }
            c if non_printable(c) => {
                let cp = c as u32;
                let _ = if cp < 0x100 {
                    write!(out, "\\x{cp:02x}")
                } else if cp < 0x10000 {
                    write!(out, "\\u{cp:04x}")
                } else {
                    write!(out, "\\U{cp:08x}")
                };
            }
            c => out.push(c),
        }
    }
    out.push(q);
    out
}

/// Python's `repr` of a float.
fn repr_float(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let e = format!("{f:e}");
    let (mant, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let exp: i32 = exp.parse().unwrap_or(0);
    let decpt = exp + 1;
    let n = digits.len() as i32;
    let body = if decpt <= -4 || decpt > 16 {
        let (first, rest) = digits.split_at(1);
        let m = if rest.is_empty() {
            first.to_string()
        } else {
            format!("{first}.{rest}")
        };
        let x = decpt - 1;
        format!("{m}e{}{:02}", if x < 0 { '-' } else { '+' }, x.abs())
    } else if decpt <= 0 {
        format!("0.{}{digits}", "0".repeat((-decpt) as usize))
    } else if decpt >= n {
        format!("{digits}{}.0", "0".repeat((decpt - n) as usize))
    } else {
        let (a, b) = digits.split_at(decpt as usize);
        format!("{a}.{b}")
    };
    if neg { format!("-{body}") } else { body }
}

/// Python's `repr` of a value (`None` for a missing key).
fn repr(v: Option<&Value>) -> String {
    match v {
        None => "None".into(),
        Some(Value::String(s)) => repr_str(s),
        Some(Value::Integer(i)) => i.to_string(),
        Some(Value::Float(f)) => repr_float(*f),
        Some(Value::Boolean(b)) => if *b { "True" } else { "False" }.into(),
        Some(Value::Datetime(d)) => repr_str(&d.text),
        Some(Value::Array(a)) => {
            format!(
                "[{}]",
                a.iter()
                    .map(|x| repr(Some(x)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        Some(Value::Table(t)) => format!(
            "{{{}}}",
            t.iter()
                .map(|(k, x)| format!("{}: {}", repr_str(k), repr(Some(x))))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Python's `str` of a value in an f-string.
fn py_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        other => repr(other),
    }
}

/// `datetime.date.fromisoformat` (Python 3.11+): `YYYY-MM-DD`, `YYYYMMDD`, `YYYY-Www[-D]` and `YYYYWww[D]`.
fn iso_date_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<u32> {
        let p = s.get(r)?;
        if p.bytes().all(|c| c.is_ascii_digit()) {
            p.parse().ok()
        } else {
            None
        }
    };
    let leap = |y: u32| (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
    let ymd = |y: u32, m: u32, d: u32| -> bool {
        let days = match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap(y) => 29,
            2 => 28,
            _ => return false,
        };
        y >= 1 && (1..=days).contains(&d)
    };
    // Day of week of 1 January, Monday = 1 (Zeller-style for the Gregorian calendar).
    let jan1 = |y: u32| -> u32 {
        let y = y - 1;
        (1 + 5 * (y % 4) + 4 * (y % 100) + 6 * (y % 400)) % 7
    };
    let week = |y: u32, w: u32, d: u32| -> bool {
        // A year has 53 ISO weeks when 1 January is a Thursday, or a Wednesday in a leap year.
        let j = jan1(y);
        let weeks = if j == 4 || (j == 3 && leap(y)) {
            53
        } else {
            52
        };
        y >= 1 && (1..=weeks).contains(&w) && (1..=7).contains(&d)
    };
    match b.len() {
        10 if b[4] == b'-' && b[7] == b'-' => {
            matches!((num(0..4), num(5..7), num(8..10)), (Some(y), Some(m), Some(d)) if ymd(y, m, d))
        }
        10 if b[4] == b'-' && b[5] == b'W' && b[8] == b'-' => {
            matches!((num(0..4), num(6..8), num(9..10)), (Some(y), Some(w), Some(d)) if week(y, w, d))
        }
        8 if b[4] == b'-' && b[5] == b'W' => {
            matches!((num(0..4), num(6..8)), (Some(y), Some(w)) if week(y, w, 1))
        }
        8 if b[4] == b'W' => {
            matches!((num(0..4), num(5..7), num(7..8)), (Some(y), Some(w), Some(d)) if week(y, w, d))
        }
        8 => {
            matches!((num(0..4), num(4..6), num(6..8)), (Some(y), Some(m), Some(d)) if ymd(y, m, d))
        }
        7 if b[4] == b'W' => matches!((num(0..4), num(5..7)), (Some(y), Some(w)) if week(y, w, 1)),
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Digests.
// ---------------------------------------------------------------------------------------------------------------------

/// `"blake3:" + b3sum(bytes)`.
pub fn b3(bytes: &[u8]) -> String {
    format!("blake3:{}", forl_types::Digest32::of_content(bytes))
}

fn json_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False)`. A TOML date-time, which `json` cannot
/// encode, is written as a string.
fn json(out: &mut String, v: &Value) {
    match v {
        Value::String(s) => json_string(out, s),
        Value::Integer(i) => out.push_str(&i.to_string()),
        Value::Float(f) if f.is_nan() => out.push_str("NaN"),
        Value::Float(f) if f.is_infinite() => {
            out.push_str(if *f > 0.0 { "Infinity" } else { "-Infinity" })
        }
        Value::Float(f) => out.push_str(&repr_float(*f)),
        Value::Boolean(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Datetime(d) => json_string(out, &d.text),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                json(out, x);
            }
            out.push(']');
        }
        Value::Table(t) => {
            out.push('{');
            for (i, (k, x)) in t.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                json_string(out, k);
                out.push(':');
                json(out, x);
            }
            out.push('}');
        }
    }
}

/// A row's canonical JSON, without its `row_digest`.
pub fn canonical_row(row: &Table) -> String {
    let mut body = row.clone();
    body.remove("row_digest");
    let mut out = String::new();
    json(&mut out, &Value::Table(body));
    out
}

/// `blake3:` over [`ROW_DOMAIN`] and the row's canonical JSON.
pub fn row_digest(row: &Table) -> String {
    b3(format!("{ROW_DOMAIN}{}", canonical_row(row)).as_bytes())
}

/// The digest a default's text is bound to.
pub fn default_digest(text: &str) -> String {
    b3(text.as_bytes())
}

// ---------------------------------------------------------------------------------------------------------------------
// The §69.2 tables in the plan.
// ---------------------------------------------------------------------------------------------------------------------

/// `str.splitlines()`.
fn splitlines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let brk = matches!(
            c,
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if brk {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && it.peek().is_some_and(|&(_, n)| n == '\n') {
                it.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// One markdown table row's cells: split on `|` that is neither escaped nor inside backticks.
fn cells(line: &str) -> Vec<String> {
    let s = py_strip(line);
    let chars: Vec<char> = s.chars().collect();
    let (mut out, mut cur, mut tick, mut i) = (Vec::new(), String::new(), false, 0);
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && chars.get(i + 1) == Some(&'|') {
            cur.push('|');
            i += 2;
            continue;
        }
        if c == '`' {
            tick = !tick;
        }
        if c == '|' && !tick {
            out.push(py_strip(&cur).to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
        i += 1;
    }
    out.push(py_strip(&cur).to_string());
    if s.starts_with('|') && s.ends_with('|') {
        // out[1:-1]
        if out.len() >= 2 {
            out[1..out.len() - 1].to_vec()
        } else {
            Vec::new()
        }
    } else {
        out
    }
}

fn plan_table(
    section: &str,
    first: &str,
    second: &str,
) -> Result<Vec<BTreeMap<String, String>>, String> {
    let lines = splitlines(section);
    for (k, line) in lines.iter().enumerate() {
        let c = if line.starts_with('|') {
            cells(line)
        } else {
            Vec::new()
        };
        if c.len() > 1 && c[0] == first && c[1] == second {
            let mut rows = Vec::new();
            for l2 in lines.iter().skip(k + 2) {
                if !l2.starts_with('|') {
                    break;
                }
                rows.push(c.iter().cloned().zip(cells(l2)).collect());
            }
            return Ok(rows);
        }
    }
    // str(KeyError(msg)) is repr(msg).
    Err(repr_str(&format!(
        "table with header {} | {} not found",
        repr_str(first),
        repr_str(second)
    )))
}

/// The alias ids in a §69.2 "R1 alias" cell, in order, deduplicated. `OPEN-OWN-U03, -U11` expands the short form.
fn parse_aliases(cell: &str) -> Vec<String> {
    let cell = cell.replace("**", "");
    let ch: Vec<char> = cell.chars().collect();
    let at = |i: usize, p: &str| {
        p.chars()
            .enumerate()
            .all(|(k, c)| ch.get(i + k) == Some(&c))
    };
    let digits_at =
        |i: usize, n: usize| (0..n).all(|k| ch.get(i + k).is_some_and(|c| py_digit(*c)));
    let run_digits = |i: usize| {
        ch[i.min(ch.len())..]
            .iter()
            .take_while(|c| py_digit(**c))
            .count()
    };
    let mut out: Vec<String> = Vec::new();
    let push = |a: String, out: &mut Vec<String>| {
        if !out.contains(&a) {
            out.push(a);
        }
    };
    let mut i = 0;
    while i < ch.len() {
        // OPEN-OWN-U\d{2}(?:\s*,\s*-U\d{2})*
        if at(i, "OPEN-OWN-U") && digits_at(i + 10, 2) {
            let first: String = ch[i..i + 12].iter().collect();
            push(first, &mut out);
            let mut j = i + 12;
            loop {
                let mut k = j;
                while ch.get(k).is_some_and(|c| py_space(*c)) {
                    k += 1;
                }
                if ch.get(k) != Some(&',') {
                    break;
                }
                k += 1;
                while ch.get(k).is_some_and(|c| py_space(*c)) {
                    k += 1;
                }
                if at(k, "-U") && digits_at(k + 2, 2) {
                    let short: String = ch[k..k + 4].iter().collect();
                    push(format!("OPEN-OWN{short}"), &mut out);
                    j = k + 4;
                } else {
                    break;
                }
            }
            i = j;
            continue;
        }
        // OPEN-[A-Z][A-Z0-9]*-\d{2}
        if at(i, "OPEN-") && ch.get(i + 5).is_some_and(char::is_ascii_uppercase) {
            let mut k = i + 6;
            while ch
                .get(k)
                .is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                k += 1;
            }
            if ch.get(k) == Some(&'-') && digits_at(k + 1, 2) {
                push(ch[i..k + 3].iter().collect(), &mut out);
                i = k + 3;
                continue;
            }
        }
        // DR-X\d+-\d+
        if at(i, "DR-X") {
            let a = run_digits(i + 4);
            if a > 0 && ch.get(i + 4 + a) == Some(&'-') {
                let b = run_digits(i + 5 + a);
                if b > 0 {
                    push(ch[i..i + 5 + a + b].iter().collect(), &mut out);
                    i += 5 + a + b;
                    continue;
                }
            }
        }
        // DR-\d{2}
        if at(i, "DR-") && digits_at(i + 3, 2) {
            push(ch[i..i + 5].iter().collect(), &mut out);
            i += 5;
            continue;
        }
        i += 1;
    }
    out
}

/// The R1 aliases §69.2's item table lists, by row id. `Err` is the checker's `plan_unreadable` reason.
pub fn r1_aliases(plan: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let start = "### 69.2 The owner-ruling packet";
    let i = plan.find(start).ok_or("substring not found")?;
    let j = plan[i..]
        .find("### 69.3")
        .map(|j| i + j)
        .ok_or("substring not found")?;
    let section = &plan[i..j];
    plan_table(section, "Ruling", "Decider")?;
    let items = plan_table(section, "ID", "R1 alias")?;
    let mut out = BTreeMap::new();
    for row in items {
        let id = row.get("ID").ok_or("'ID'")?;
        let cell = row.get("R1 alias").ok_or("'R1 alias'")?;
        out.insert(id.clone(), parse_aliases(cell));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------
// The checker.
// ---------------------------------------------------------------------------------------------------------------------

fn strings<'v>(v: &'v Value, out: &mut Vec<&'v str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Table(t) => t.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

/// Run the Day-1 checker. `registry` is the registry's bytes, or the path to report when it is missing.
pub fn check(registry: Result<&[u8], String>, inputs: &Inputs<'_>) -> Verdict {
    let mut v = Verdict {
        rejections: Vec::new(),
    };
    let bytes = match registry {
        Ok(b) => b,
        Err(path) => {
            v.add("-", "-", "registry_missing", path, Kind::Input);
            return v;
        }
    };
    let reg = match toml::parse(bytes) {
        Ok(t) => t,
        Err(e) => {
            v.add("-", "-", "toml_unparsable", e.to_string(), Kind::Schema);
            return v;
        }
    };
    let r1 = match inputs.plan {
        Ok(text) => match r1_aliases(text) {
            Ok(m) => m,
            Err(e) => {
                v.add(
                    "-",
                    "-",
                    "plan_unreadable",
                    format!("{}: {e}", inputs.plan_path),
                    Kind::Input,
                );
                BTreeMap::new()
            }
        },
        Err(ref e) => {
            v.add("-", "-", "plan_unreadable", e.clone(), Kind::Input);
            BTreeMap::new()
        }
    };
    let beads = match &inputs.bead_map {
        None => None,
        Some(Ok(set)) => Some(set),
        Some(Err(e)) => {
            v.add("-", "-", "bead_map_unreadable", e.clone(), Kind::Input);
            None
        }
    };

    lint_rows(&reg, Some(&r1), Some(inputs.repo_file), beads, &mut v);
    v
}

/// A file the lint consults, by its path relative to the repository root.
pub type RepoFile<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;

/// The checker's rules over a parsed registry. `r1` (the plan's §69.2 R1 aliases), `repo_file` (ADR files and
/// evidence links) and `beads` (the bead map) are the checker's inputs; a rule that needs one that is `None` is skipped.
/// The typed parse ([`crate::schemas::OwnerRulings`]) runs this with none of them, so its 902 rejections carry these
/// rules' ids.
pub(crate) fn lint_rows(
    reg: &Table,
    r1: Option<&BTreeMap<String, Vec<String>>>,
    repo_file: Option<RepoFile<'_>>,
    beads: Option<&BTreeSet<String>>,
    v: &mut Verdict,
) {
    let head = match reg.get("registry") {
        Some(Value::Table(t)) => Some(t),
        _ => None,
    };
    if head.is_none_or(|h| str_of(h.get("schema")) != Some(SCHEMA)) {
        v.add(
            "-",
            "registry.schema",
            "schema_unsupported",
            format!("expected {SCHEMA}"),
            Kind::Schema,
        );
    }
    let rows: &Vec<Value> = match reg.get("ruling") {
        Some(Value::Array(a)) if !a.is_empty() => a,
        _ => {
            v.add(
                "-",
                "ruling",
                "no_rows",
                "the registry holds no [[ruling]] rows",
                Kind::Schema,
            );
            return;
        }
    };
    if let Some(h) = head {
        let declared = h.get("row_count");
        let n = rows.len() as i64;
        let equal = match declared {
            Some(Value::Integer(i)) => *i == n,
            Some(Value::Boolean(b)) => i64::from(*b) == n,
            Some(Value::Float(f)) => *f == n as f64,
            _ => false,
        };
        if !equal {
            v.add(
                "-",
                "registry.row_count",
                "row_count_mismatch",
                format!("declared {}, found {}", repr(declared), rows.len()),
                Kind::Schema,
            );
        }
    }

    let tables: Vec<Option<&Table>> = rows
        .iter()
        .map(|r| {
            if let Value::Table(t) = r {
                Some(t)
            } else {
                None
            }
        })
        .collect();
    let mut seen_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut seen_alias: BTreeMap<String, String> = BTreeMap::new();
    for (idx, row) in tables.iter().enumerate() {
        let Some(row) = row else {
            v.add(
                &format!("<row {}>", idx + 1),
                "-",
                "field_type",
                "a [[ruling]] entry is not a table",
                Kind::Schema,
            );
            continue;
        };
        let id = str_of(row.get("id"));
        let rid = id.map_or_else(|| format!("<row {}>", idx + 1), str::to_string);
        let rid = rid.as_str();
        for f in REQUIRED {
            let missing = match row.get(f) {
                None => true,
                Some(Value::String(s)) => py_strip(s).is_empty(),
                Some(_) => false,
            };
            if missing {
                v.add(
                    rid,
                    f,
                    "field_missing",
                    format!("required field {} is missing or empty", repr_str(f)),
                    Kind::Schema,
                );
            }
        }
        for f in TEXT_FIELDS {
            if row.get(f).is_some_and(|x| !matches!(x, Value::String(_))) {
                v.add(rid, f, "field_type", "must be a string", Kind::Schema);
            }
        }
        if let Some(o) = row.get("options") {
            let ok = matches!(o, Value::Array(a) if !a.is_empty()
                && a.iter().all(|x| matches!(x, Value::String(s) if !py_strip(s).is_empty())));
            if !ok {
                v.add(
                    rid,
                    "options",
                    "field_missing",
                    "options must be a non-empty list of non-empty strings",
                    Kind::Schema,
                );
            }
        }
        if let Some(a) = row.get("alias")
            && !matches!(a, Value::Array(x) if x.iter().all(|e| matches!(e, Value::String(_))))
        {
            v.add(
                rid,
                "alias",
                "field_type",
                "alias must be a list of strings",
                Kind::Schema,
            );
        }
        if row
            .get("durable_output_blocker")
            .is_some_and(|x| !matches!(x, Value::Boolean(_)))
        {
            v.add(
                rid,
                "durable_output_blocker",
                "field_type",
                "must be true or false",
                Kind::Schema,
            );
        }
        if let Some(id) = id {
            if !id_re(id) {
                v.add(
                    rid,
                    "id",
                    "id_unparsable",
                    "expected OPEN-OWN-<NN>, OPEN-<AREA>-<NN> or OPEN-<TOKEN>-<NN>",
                    Kind::Schema,
                );
            }
            if seen_ids.contains_key(id) || seen_alias.contains_key(id) {
                let other = seen_ids
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| format!("alias of {}", seen_alias[id]));
                v.add(
                    rid,
                    "id",
                    "duplicate_id",
                    format!("also row {other}"),
                    Kind::Schema,
                );
            }
            seen_ids
                .entry(id.to_string())
                .or_insert_with(|| rid.to_string());
        }
        for a in py_iter(row.get("alias")) {
            let Value::String(a) = a else { continue };
            if !alias_re(&a) {
                v.add(
                    rid,
                    "alias",
                    "alias_unparsable",
                    format!(
                        "{}: expected OPEN-OWN-U<NN> or another OPEN/DR id",
                        repr_str(&a)
                    ),
                    Kind::Schema,
                );
            }
            if seen_ids.contains_key(&a) || seen_alias.contains_key(&a) {
                let other = seen_ids
                    .get(&a)
                    .cloned()
                    .unwrap_or_else(|| format!("an alias of {}", seen_alias[&a]));
                v.add(
                    rid,
                    "alias",
                    "duplicate_id",
                    format!("{a} is already {other}"),
                    Kind::Schema,
                );
            }
            seen_alias
                .entry(a.clone())
                .or_insert_with(|| rid.to_string());
        }
        if let Some(id) = id
            && let Some(listed) = r1.and_then(|m| m.get(id))
        {
            let missing: Vec<&str> = listed
                .iter()
                .filter(|a| !py_in(a, row.get("alias")))
                .map(String::as_str)
                .collect();
            if !missing.is_empty() {
                v.add(
                    rid,
                    "alias",
                    "r1_alias_missing",
                    format!("§69.2 lists {}", missing.join(", ")),
                    Kind::Schema,
                );
            }
        }
        if let Some(d) = str_of(row.get("default"))
            && !d.is_empty()
        {
            if nfc::quick_check(d) != QuickCheck::Yes || d != py_strip(d) {
                v.add(
                    rid,
                    "default",
                    "default_not_canonical",
                    "the default must be NFC with no surrounding space",
                    Kind::Schema,
                );
            } else if str_of(row.get("default_digest")) != Some(default_digest(d).as_str()) {
                v.add(
                    rid,
                    "default_digest",
                    "default_digest_mismatch",
                    format!(
                        "recorded {}, bytes give {}",
                        py_str(row.get("default_digest")),
                        default_digest(d)
                    ),
                    Kind::Integrity,
                );
            }
        }
        let st = row.get("status");
        let st_s = str_of(st);
        if !st_s.is_some_and(|s| STATUSES.contains(&s)) {
            v.add(
                rid,
                "status",
                "status_unknown",
                format!("{}: expected one of {}", repr(st), STATUSES.join(", ")),
                Kind::Schema,
            );
        }
        if st_s == Some("Ruled") {
            match str_of(row.get("adr")).filter(|a| !a.is_empty()) {
                None => v.add(
                    rid,
                    "adr",
                    "ruled_without_adr",
                    "status Ruled names no ADR file (§69.1 lint)",
                    Kind::Schema,
                ),
                Some(adr) => {
                    if adr_re(basename(adr)).is_none_or(|n| n < 30) {
                        v.add(
                            rid,
                            "adr",
                            "adr_unparsable",
                            format!("{adr}: expected ADR-<NNN>[-slug].md numbered from ADR-030"),
                            Kind::Schema,
                        );
                    } else if let Some(repo_file) = repo_file {
                        match repo_file(adr) {
                            None => v.add(
                                rid,
                                "adr",
                                "ruled_without_adr",
                                format!("status Ruled but the ADR file {adr} does not exist (§69.1 lint)"),
                                Kind::Schema,
                            ),
                            Some(b) => {
                                let text = String::from_utf8_lossy(&b);
                                if !id.is_some_and(|i| text.contains(i)) {
                                    v.add(rid, "adr", "adr_does_not_name_row", format!("{adr} does not name {}", py_str(row.get("id"))), Kind::Schema);
                                }
                            }
                        }
                    }
                }
            }
        } else if row.contains_key("adr") {
            v.add(
                rid,
                "adr",
                "adr_without_ruling",
                format!("an ADR is named but the status is {}", repr(st)),
                Kind::Schema,
            );
        }
        if st_s == Some("Superseded") {
            match row.get("evidence") {
                Some(Value::Array(ev)) if !ev.is_empty() => {
                    for link in ev {
                        let ok = match (link, repo_file) {
                            (Value::String(l), Some(f)) => {
                                f(l.split('#').next().unwrap_or(l)).is_some()
                            }
                            (Value::String(_), None) => true,
                            _ => false,
                        };
                        if !ok {
                            v.add(
                                rid,
                                "evidence",
                                "evidence_link_broken",
                                format!("{} names no file in the repository", repr(Some(link))),
                                Kind::Schema,
                            );
                        }
                    }
                }
                _ => v.add(
                    rid,
                    "evidence",
                    "superseded_without_evidence",
                    "a Superseded record needs an evidence link",
                    Kind::Schema,
                ),
            }
        }
        if st_s == Some("Default") && str_of(row.get("in_force")) != Some("until ADR") {
            v.add(
                rid,
                "in_force",
                "default_not_marked",
                "a Default row is marked in_force = \"until ADR\"",
                Kind::Schema,
            );
        }
        let db = row.get("decide_by");
        match db {
            Some(Value::Table(d)) => {
                if !matches!(d.get("bead"), Some(Value::Array(a)) if a.iter().all(|x| matches!(x, Value::String(_))))
                {
                    v.add(
                        rid,
                        "decide_by.bead",
                        "field_type",
                        "a list of bead ids",
                        Kind::Schema,
                    );
                }
                if !str_of(d.get("text")).is_some_and(|t| !py_strip(t).is_empty()) {
                    v.add(
                        rid,
                        "decide_by.text",
                        "field_missing",
                        "the plan's decide-by wording",
                        Kind::Schema,
                    );
                }
                if let Some(date) = d.get("date")
                    && !str_of(Some(date)).is_some_and(iso_date_ok)
                {
                    v.add(
                        rid,
                        "decide_by.date",
                        "date_unparsable",
                        repr(Some(date)),
                        Kind::Schema,
                    );
                }
            }
            Some(_) => v.add(
                rid,
                "decide_by",
                "field_type",
                "decide_by must be a table {bead, text, date?}",
                Kind::Schema,
            ),
            None => {}
        }
        let bl = row.get("blocks");
        match bl {
            Some(Value::Table(b)) => {
                for k in ["beads", "artifact_classes", "refusal_codes"] {
                    if !matches!(b.get(k), Some(Value::Array(a)) if a.iter().all(|x| matches!(x, Value::String(_))))
                    {
                        v.add(
                            rid,
                            &format!("blocks.{k}"),
                            "field_missing",
                            "a list (empty only for a Superseded record)",
                            Kind::Schema,
                        );
                    }
                }
                if st_s != Some("Superseded")
                    && matches!(b.get("artifact_classes"), Some(Value::Array(a)) if a.is_empty())
                {
                    v.add(
                        rid,
                        "blocks.artifact_classes",
                        "field_missing",
                        "a live row names what it holds back",
                        Kind::Schema,
                    );
                }
                for code in py_iter(b.get("refusal_codes")) {
                    if let Value::String(c) = &code
                        && !refusal_code_re(c)
                    {
                        v.add(
                            rid,
                            "blocks.refusal_codes",
                            "refusal_code_unparsable",
                            format!("{}: expected '<NNN> <name>'", repr_str(c)),
                            Kind::Schema,
                        );
                    }
                }
            }
            Some(_) => v.add(
                rid,
                "blocks",
                "field_type",
                "blocks must be a table {beads, artifact_classes, refusal_codes}",
                Kind::Schema,
            ),
            None => {}
        }
        let mut bead_refs: Vec<Value> = Vec::new();
        if let Some(Value::Table(d)) = db {
            bead_refs.extend(py_iter(d.get("bead")));
        }
        if let Some(Value::Table(b)) = bl {
            bead_refs.extend(py_iter(b.get("beads")));
        }
        bead_refs.extend(py_iter(row.get("read_by")));
        for b in &bead_refs {
            match b {
                Value::String(s) if bead_re(s) => {
                    if beads.is_some_and(|set| !set.contains(s)) {
                        v.add(
                            rid,
                            "beads",
                            "bead_unknown",
                            format!("{s} is not in the bead map"),
                            Kind::Schema,
                        );
                    }
                }
                other => v.add(
                    rid,
                    "beads",
                    "bead_id_unparsable",
                    repr(Some(other)),
                    Kind::Schema,
                ),
            }
        }
        let mut all = Vec::new();
        for x in row.values() {
            strings(x, &mut all);
        }
        if all.iter().any(|s| has_email(s)) {
            v.add(
                rid,
                "-",
                "personal_data",
                "an e-mail address; rows name roles only",
                Kind::Schema,
            );
        }
        if let Some(recorded) = str_of(row.get("row_digest")) {
            let computed = row_digest(row);
            if recorded != computed {
                v.add(
                    rid,
                    "row_digest",
                    "row_digest_mismatch",
                    format!("recorded {recorded}, bytes give {computed}"),
                    Kind::Integrity,
                );
            }
        }
    }

    let mut by_id: BTreeMap<&str, &Table> = BTreeMap::new();
    for t in tables.iter().flatten() {
        if let Some(id) = str_of(t.get("id")) {
            by_id.insert(id, t);
        }
    }
    let own_ids: Vec<String> = (1..=21).map(|n| format!("OPEN-OWN-{n:02}")).collect();
    for oid in &own_ids {
        if !by_id.contains_key(oid.as_str()) {
            v.add(
                oid,
                "id",
                "own_row_missing",
                "every OPEN-OWN-01..21 row exists exactly once (spine §6; FE-24)",
                Kind::Schema,
            );
        }
    }
    for t in tables.iter().flatten() {
        if let Some(id) = str_of(t.get("id"))
            && id.starts_with("OPEN-OWN-")
            && !own_ids.iter().any(|o| o == id)
            && id_re(id)
        {
            v.add(
                id,
                "id",
                "own_row_unknown",
                "the plan defines OPEN-OWN-01..21 only",
                Kind::Schema,
            );
        }
    }
    for oid in OWNER_ROUTED
        .iter()
        .chain(SUPERSEDED_REQUIRED.iter())
        .chain([LEAD_ROW].iter())
    {
        if !by_id.contains_key(oid) {
            v.add(
                oid,
                "id",
                "owner_routed_row_missing",
                "an owner-routed row (§69.2, §70.16, §63.9, §62.1) is absent",
                Kind::Schema,
            );
        }
    }
    if let Some(d3) = by_id.get("OPEN-DATA-03")
        && !py_in("OPEN-DEL-02", d3.get("alias"))
    {
        v.add(
            "OPEN-DATA-03",
            "alias",
            "alias_missing",
            "one row keyed OPEN-DATA-03 with alias OPEN-DEL-02 (P1 S1 G01-11)",
            Kind::Schema,
        );
    }
    for t in tables.iter().flatten() {
        let (Some(rid), Some(Value::Boolean(flag))) =
            (str_of(t.get("id")), t.get("durable_output_blocker"))
        else {
            continue;
        };
        let blocker = BLOCKERS.contains(&rid);
        if blocker && !flag {
            v.add(
                rid,
                "durable_output_blocker",
                "blocker_flag_missing",
                "a §69.4 durable-output blocker",
                Kind::Schema,
            );
        }
        if !blocker && *flag {
            v.add(
                rid,
                "durable_output_blocker",
                "blocker_flag_wrong",
                "only OPEN-OWN-02, -04, -15, -17, -18 and -19 block durable output (§69.4; FE-17)",
                Kind::Schema,
            );
        }
    }
    if let Some(s2) = by_id.get("OPEN-SEC-02")
        && str_of(s2.get("status")) != Some("Superseded")
    {
        v.add(
            "OPEN-SEC-02",
            "status",
            "superseded_required",
            "resolved by evidence (R2): status Superseded",
            Kind::Schema,
        );
    }
    let r104: Vec<&Table> = tables
        .iter()
        .flatten()
        .copied()
        .filter(|t| str_of(t.get("id")) == Some(LEAD_ROW))
        .collect();
    if let [row] = r104.as_slice() {
        if str_of(row.get("owner_role")) != Some("lead") {
            v.add(
                LEAD_ROW,
                "owner_role",
                "open_r1_04_role",
                "OPEN-R1-04 is ratified by the lead role (P1 S1 G01-Q9)",
                Kind::Schema,
            );
        }
        if !matches!(str_of(row.get("status")), Some("Default" | "Ruled")) {
            v.add(
                LEAD_ROW,
                "status",
                "open_r1_04_status",
                "Default, or Ruled with its ADR file",
                Kind::Schema,
            );
        }
        let got: BTreeSet<String> = match row.get("blocks") {
            Some(Value::Table(b)) => py_iter(b.get("beads"))
                .into_iter()
                .filter_map(|x| {
                    if let Value::String(s) = x {
                        Some(s)
                    } else {
                        None
                    }
                })
                .collect(),
            _ => BTreeSet::new(),
        };
        if !(got.contains("BD-059") && got.contains("BD-282")) {
            v.add(
                LEAD_ROW,
                "blocks.beads",
                "open_r1_04_blocks",
                "blocks names BD-059 and BD-282 (P3R-R1 row 40)",
                Kind::Schema,
            );
        }
    }
    for t in tables.iter().flatten() {
        if str_of(t.get("owner_role")) == Some("lead") && str_of(t.get("id")) != Some(LEAD_ROW) {
            let row = t
                .get("id")
                .map_or_else(|| "-".to_string(), |x| py_str(Some(x)));
            v.add(
                &row,
                "owner_role",
                "lead_row_unexpected",
                "only OPEN-R1-04 is lead-ratified here",
                Kind::Schema,
            );
        }
    }
    let queue: Vec<&Table> = tables
        .iter()
        .flatten()
        .copied()
        .filter(|t| str_of(t.get("packet_section")) == Some("queue"))
        .collect();
    let mut ranks: Vec<i64> = queue
        .iter()
        .filter_map(|t| py_int(t.get("queue_rank")))
        .collect();
    ranks.sort_unstable();
    let expected: Vec<i64> = (1..=queue.len() as i64).collect();
    if ranks != expected {
        let shown = ranks
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        v.add(
            "-",
            "queue_rank",
            "queue_rank_invalid",
            format!("ranks [{shown}] are not 1..{}", queue.len()),
            Kind::Schema,
        );
    } else {
        let mut ordered = queue.clone();
        ordered.sort_by_key(|t| py_int(t.get("queue_rank")).unwrap_or(0));
        let dated: Vec<bool> = ordered
            .iter()
            .map(|t| matches!(t.get("decide_by"), Some(Value::Table(d)) if d.contains_key("date")))
            .collect();
        if dated.windows(2).any(|w| !w[0] && w[1]) {
            v.add(
                "-",
                "queue_rank",
                "dated_asks_not_first",
                "date-bound asks come first (§69.2)",
                Kind::Schema,
            );
        }
        if let Some(first) = ordered.first()
            && str_of(first.get("id")) != Some("OPEN-DATA-03")
        {
            let row = first
                .get("id")
                .map_or_else(|| "-".to_string(), |x| py_str(Some(x)));
            v.add(
                &row,
                "queue_rank",
                "queue_head",
                "OPEN-DATA-03 heads the queue (§69.2)",
                Kind::Schema,
            );
        }
    }
    for t in tables.iter().flatten() {
        let sec = t.get("packet_section");
        let want = if str_of(t.get("status")) == Some("Superseded") {
            "superseded"
        } else if str_of(t.get("owner_role")) == Some("lead") {
            "lead"
        } else {
            "queue"
        };
        if str_of(sec) != Some(want) {
            let row = t
                .get("id")
                .map_or_else(|| "-".to_string(), |x| py_str(Some(x)));
            v.add(
                &row,
                "packet_section",
                "packet_section_wrong",
                format!("{}, expected {}", repr(sec), repr_str(want)),
                Kind::Schema,
            );
        }
    }
}

/// Every rule [`check`] can raise, with the lint id the typed parse reports it under (`owner_rulings/<rule>`).
pub const RULES: &[(&str, &str)] = &rule_ids![
    "registry_missing",
    "toml_unparsable",
    "plan_unreadable",
    "bead_map_unreadable",
    "schema_unsupported",
    "no_rows",
    "row_count_mismatch",
    "field_missing",
    "field_type",
    "id_unparsable",
    "duplicate_id",
    "alias_unparsable",
    "r1_alias_missing",
    "default_not_canonical",
    "default_digest_mismatch",
    "status_unknown",
    "ruled_without_adr",
    "adr_unparsable",
    "adr_does_not_name_row",
    "adr_without_ruling",
    "evidence_link_broken",
    "superseded_without_evidence",
    "default_not_marked",
    "date_unparsable",
    "refusal_code_unparsable",
    "bead_unknown",
    "bead_id_unparsable",
    "personal_data",
    "row_digest_mismatch",
    "own_row_missing",
    "own_row_unknown",
    "owner_routed_row_missing",
    "alias_missing",
    "blocker_flag_missing",
    "blocker_flag_wrong",
    "superseded_required",
    "open_r1_04_role",
    "open_r1_04_status",
    "open_r1_04_blocks",
    "lead_row_unexpected",
    "queue_rank_invalid",
    "dated_asks_not_first",
    "queue_head",
    "packet_section_wrong",
];

/// The typed parse's lint id for a checker rule.
pub(crate) fn lint_id(rule: &str) -> &'static str {
    RULES
        .iter()
        .find(|(r, _)| *r == rule)
        .map_or("owner_rulings/unlisted-rule", |(_, id)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_is_listed() {
        // Every `v.add(...)` call in the checker names one of RULES among its string literals.
        let src = include_str!("owner_lint.rs");
        let body = &src[..src.find("pub const RULES").unwrap()];
        let mut calls = 0;
        for (i, _) in body.match_indices("v.add(") {
            let call = &body[i..i + body[i..].find("Kind::").unwrap()];
            let lits: Vec<&str> = call.split('"').skip(1).step_by(2).collect();
            assert!(
                lits.iter().any(|l| RULES.iter().any(|(r, _)| r == l)),
                "a rejection names no listed rule: {call}"
            );
            calls += 1;
        }
        assert!(calls >= 40, "found only {calls} rejection sites");
        assert_eq!(
            lint_id("ruled_without_adr"),
            "owner_rulings/ruled_without_adr"
        );
    }

    #[test]
    fn python_semantics() {
        assert_eq!(repr_float(1e16), "1e+16");
        assert_eq!(repr_float(1e15), "1000000000000000.0");
        assert_eq!(repr_float(0.0001), "0.0001");
        assert_eq!(repr_float(0.00001), "1e-05");
        assert_eq!(repr_float(-0.0), "-0.0");
        assert_eq!(repr_float(16.0), "16.0");
        assert_eq!(repr_float(1.5e300), "1.5e+300");
        assert_eq!(repr_str("it's"), "\"it's\"");
        assert_eq!(repr_str("both'\""), "'both\\'\"'");
        assert_eq!(repr_str("x\u{a0}y\u{200b}"), "'x\\xa0y\\u200b'");
        assert!(iso_date_ok("2026-12-15") && iso_date_ok("20261215") && iso_date_ok("2020-W53-1"));
        assert!(iso_date_ok("2021-W01") && iso_date_ok("2021W011"));
        assert!(
            !iso_date_ok("2021-W53-1") && !iso_date_ok("2021-12") && !iso_date_ok("2021-W01-0")
        );
        assert!(bead_re("BD-001\n") && bead_re("BD-\u{660}\u{660}\u{661}") && !bead_re("BD-01"));
        assert!(
            has_email("write to a.b@example.org today") && !has_email("a@b") && !has_email("x@.co")
        );
        assert!(!has_email("a@b..co") && has_email("a@b.c.co1"));
        assert_eq!(adr_re("ADR-030-crate-prefix.md"), Some(30));
        assert_eq!(adr_re("ADR-030.md"), Some(30));
        assert_eq!(adr_re("ADR-30.md"), None);
        assert_eq!(
            parse_aliases("**OPEN-OWN-U03**, -U11; DR-X3-12 and DR-07 (C008)"),
            vec!["OPEN-OWN-U03", "OPEN-OWN-U11", "DR-X3-12", "DR-07"]
        );
        assert_eq!(cells("| a | `b|c` | d\\|e |"), vec!["a", "`b|c`", "d|e"]);
        assert_eq!(splitlines("a\r\nb\rc\u{2028}d\n"), vec!["a", "b", "c", "d"]);
    }
}
