//! The strict table reader every schema parses through: typed getters, field paths for errors, and refusal of any key
//! the schema did not consume.

use crate::error::{ErrorKind, ErrorRecord, RegistryError};
use crate::ids::{self, IdKind};
use crate::toml::{self, Table, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type R<T> = Result<T, RegistryError>;

/// Parse a registry's bytes into a TOML table, mapping a syntax error to [`ErrorKind::Syntax`].
pub(crate) fn document(registry: &'static str, bytes: &[u8]) -> R<Table> {
    toml::parse(bytes).map_err(|e| {
        RegistryError::from(ErrorRecord {
            registry,
            kind: ErrorKind::Syntax {
                line: e.line,
                col: e.col,
            },
            row: "-".into(),
            path: "-".into(),
            detail: e.msg,
        })
    })
}

/// One TOML table being read by a schema. Every getter marks its key used; [`Obj::finish`] refuses the rest.
pub(crate) struct Obj<'a> {
    registry: &'static str,
    t: &'a Table,
    path: String,
    row: String,
    used: BTreeSet<&'a str>,
}

impl<'a> Obj<'a> {
    pub(crate) fn root(registry: &'static str, t: &'a Table) -> Self {
        Obj {
            registry,
            t,
            path: String::new(),
            row: "-".into(),
            used: BTreeSet::new(),
        }
    }

    fn sub(&self, k: &str) -> String {
        if self.path.is_empty() {
            k.to_string()
        } else {
            format!("{}.{k}", self.path)
        }
    }

    pub(crate) fn error(
        &self,
        kind: ErrorKind,
        path: String,
        detail: impl Into<String>,
    ) -> RegistryError {
        let path = if path.is_empty() { "-".into() } else { path };
        RegistryError::from(ErrorRecord {
            registry: self.registry,
            kind,
            row: self.row.clone(),
            path,
            detail: detail.into(),
        })
    }

    /// An error about key `k` of this table.
    pub(crate) fn fail<T>(&self, kind: ErrorKind, k: &str, detail: impl Into<String>) -> R<T> {
        Err(self.error(kind, self.sub(k), detail))
    }

    /// A failed load-time invariant on this table's row.
    pub(crate) fn invariant(
        &self,
        rule: &'static str,
        k: &str,
        detail: impl Into<String>,
    ) -> RegistryError {
        let path = if k.is_empty() {
            self.path.clone()
        } else {
            self.sub(k)
        };
        self.error(ErrorKind::Invariant { rule }, path, detail)
    }

    /// The table itself, for a check over the row's raw value (a row digest).
    pub(crate) fn raw(&self) -> &'a Table {
        self.t
    }

    pub(crate) fn set_row(&mut self, row: impl Into<String>) {
        self.row = row.into();
    }

    fn take(&mut self, k: &str) -> Option<&'a Value> {
        let (key, v) = self.t.get_key_value(k)?;
        self.used.insert(key.as_str());
        Some(v)
    }

    pub(crate) fn has(&self, k: &str) -> bool {
        self.t.contains_key(k)
    }

    pub(crate) fn value(&mut self, k: &str) -> R<&'a Value> {
        match self.take(k) {
            Some(v) => Ok(v),
            None => self.fail(ErrorKind::MissingField, k, ""),
        }
    }

    pub(crate) fn opt_value(&mut self, k: &str) -> Option<&'a Value> {
        self.take(k)
    }

    fn wrong<T>(&self, path: String, expected: &'static str, v: &Value) -> R<T> {
        Err(self.error(
            ErrorKind::WrongType {
                expected,
                found: v.type_name(),
            },
            path,
            "",
        ))
    }

    fn as_str(&self, path: String, v: &'a Value) -> R<String> {
        match v {
            Value::String(s) => Ok(s.clone()),
            other => self.wrong(path, "string", other),
        }
    }

    pub(crate) fn str(&mut self, k: &str) -> R<String> {
        let v = self.value(k)?;
        self.as_str(self.sub(k), v)
    }

    pub(crate) fn opt_str(&mut self, k: &str) -> R<Option<String>> {
        match self.take(k) {
            Some(v) => self.as_str(self.sub(k), v).map(Some),
            None => Ok(None),
        }
    }

    /// A string that must not be empty or only whitespace.
    pub(crate) fn text(&mut self, k: &str) -> R<String> {
        let s = self.str(k)?;
        if s.trim().is_empty() {
            return self.fail(ErrorKind::MissingField, k, "empty text");
        }
        Ok(s)
    }

    pub(crate) fn int(&mut self, k: &str) -> R<i64> {
        match self.value(k)? {
            Value::Integer(i) => Ok(*i),
            other => self.wrong(self.sub(k), "integer", other),
        }
    }

    /// A non-negative integer that fits `T`.
    pub(crate) fn uint<T: TryFrom<i64>>(&mut self, k: &str) -> R<T> {
        let i = self.int(k)?;
        T::try_from(i)
            .or_else(|_| self.fail(ErrorKind::BadValue, k, format!("{i} is out of range")))
    }

    pub(crate) fn opt_uint<T: TryFrom<i64>>(&mut self, k: &str) -> R<Option<T>> {
        if self.has(k) {
            self.uint(k).map(Some)
        } else {
            Ok(None)
        }
    }

    pub(crate) fn bool(&mut self, k: &str) -> R<bool> {
        match self.value(k)? {
            Value::Boolean(b) => Ok(*b),
            other => self.wrong(self.sub(k), "boolean", other),
        }
    }

    pub(crate) fn opt_bool(&mut self, k: &str) -> R<Option<bool>> {
        if self.has(k) {
            self.bool(k).map(Some)
        } else {
            Ok(None)
        }
    }

    /// A float. An integer is refused: a registry that means a float writes one (`16.0`).
    pub(crate) fn float(&mut self, k: &str) -> R<f64> {
        match self.value(k)? {
            Value::Float(f) if f.is_finite() => Ok(*f),
            Value::Float(f) => self.fail(ErrorKind::BadValue, k, format!("{f} is not finite")),
            other => self.wrong(self.sub(k), "float", other),
        }
    }

    pub(crate) fn opt_float(&mut self, k: &str) -> R<Option<f64>> {
        if self.has(k) {
            self.float(k).map(Some)
        } else {
            Ok(None)
        }
    }

    fn array(&mut self, k: &str) -> R<&'a Vec<Value>> {
        match self.value(k)? {
            Value::Array(a) => Ok(a),
            other => self.wrong(self.sub(k), "array", other),
        }
    }

    pub(crate) fn strs(&mut self, k: &str) -> R<Vec<String>> {
        let a = self.array(k)?;
        a.iter()
            .enumerate()
            .map(|(i, v)| self.as_str(format!("{}[{i}]", self.sub(k)), v))
            .collect()
    }

    pub(crate) fn opt_strs(&mut self, k: &str) -> R<Option<Vec<String>>> {
        if self.has(k) {
            self.strs(k).map(Some)
        } else {
            Ok(None)
        }
    }

    pub(crate) fn ints(&mut self, k: &str) -> R<Vec<i64>> {
        let a = self.array(k)?;
        a.iter()
            .enumerate()
            .map(|(i, v)| match v {
                Value::Integer(n) => Ok(*n),
                other => self.wrong(format!("{}[{i}]", self.sub(k)), "integer", other),
            })
            .collect()
    }

    /// An array of arrays of strings (a list of argv vectors).
    pub(crate) fn str_lists(&mut self, k: &str) -> R<Vec<Vec<String>>> {
        let a = self.array(k)?;
        let mut out = Vec::with_capacity(a.len());
        for (i, v) in a.iter().enumerate() {
            let p = format!("{}[{i}]", self.sub(k));
            match v {
                Value::Array(inner) => out.push(
                    inner
                        .iter()
                        .enumerate()
                        .map(|(j, s)| self.as_str(format!("{p}[{j}]"), s))
                        .collect::<R<Vec<_>>>()?,
                ),
                other => return self.wrong(p, "array", other),
            }
        }
        Ok(out)
    }

    pub(crate) fn table(&mut self, k: &str) -> R<Obj<'a>> {
        match self.value(k)? {
            Value::Table(t) => Ok(Obj {
                registry: self.registry,
                t,
                path: self.sub(k),
                row: self.row.clone(),
                used: BTreeSet::new(),
            }),
            other => self.wrong(self.sub(k), "table", other),
        }
    }

    /// An array of tables. Elements of a top-level array are rows, labelled `<key>[n]` until the parser reads their
    /// id; elements of a nested array keep their parent's row.
    pub(crate) fn tables(&mut self, k: &str) -> R<Vec<Obj<'a>>> {
        let top = self.row == "-";
        let base = self.sub(k);
        let a = self.array(k)?;
        let mut out = Vec::with_capacity(a.len());
        for (i, v) in a.iter().enumerate() {
            let path = format!("{base}[{i}]");
            match v {
                Value::Table(t) => out.push(Obj {
                    registry: self.registry,
                    t,
                    row: if top { path.clone() } else { self.row.clone() },
                    path,
                    used: BTreeSet::new(),
                }),
                other => return self.wrong(path, "table", other),
            }
        }
        Ok(out)
    }

    pub(crate) fn opt_tables(&mut self, k: &str) -> R<Vec<Obj<'a>>> {
        if self.has(k) {
            self.tables(k)
        } else {
            Ok(Vec::new())
        }
    }

    /// A table whose keys are free (names) and whose values are strings.
    pub(crate) fn map_str(&mut self, k: &str) -> R<BTreeMap<String, String>> {
        let base = self.sub(k);
        match self.value(k)? {
            Value::Table(t) => t
                .iter()
                .map(|(key, v)| Ok((key.clone(), self.as_str(format!("{base}.{key}"), v)?)))
                .collect(),
            other => self.wrong(base, "table", other),
        }
    }

    /// A table whose keys are free (names) and whose values are arrays of strings.
    pub(crate) fn map_strs(&mut self, k: &str) -> R<BTreeMap<String, Vec<String>>> {
        let mut t = self.table(k)?;
        let keys: Vec<&'a String> = t.t.keys().collect();
        let mut out = BTreeMap::new();
        for key in keys {
            out.insert(key.clone(), t.strs(key)?);
        }
        t.finish()?;
        Ok(out)
    }

    /// One of a fixed vocabulary of strings.
    pub(crate) fn pick<T: Copy>(&mut self, k: &str, options: &[(&str, T)]) -> R<T> {
        let s = self.str(k)?;
        match options.iter().find(|(name, _)| *name == s) {
            Some((_, t)) => Ok(*t),
            None => {
                let names: Vec<&str> = options.iter().map(|(n, _)| *n).collect();
                self.fail(
                    ErrorKind::BadValue,
                    k,
                    format!("{s:?} is not one of {}", names.join(", ")),
                )
            }
        }
    }

    /// An id field, checked against its §60.9 production.
    pub(crate) fn id(&mut self, k: &str, kind: IdKind) -> R<String> {
        let v = self.value(k)?;
        self.id_value(self.sub(k), v, kind)
    }

    pub(crate) fn opt_id(&mut self, k: &str, kind: IdKind) -> R<Option<String>> {
        if self.has(k) {
            self.id(k, kind).map(Some)
        } else {
            Ok(None)
        }
    }

    pub(crate) fn ids(&mut self, k: &str, kind: IdKind) -> R<Vec<String>> {
        let base = self.sub(k);
        let a = self.array(k)?;
        a.iter()
            .enumerate()
            .map(|(i, v)| self.id_value(format!("{base}[{i}]"), v, kind))
            .collect()
    }

    pub(crate) fn opt_ids(&mut self, k: &str, kind: IdKind) -> R<Vec<String>> {
        if self.has(k) {
            self.ids(k, kind)
        } else {
            Ok(Vec::new())
        }
    }

    fn id_value(&self, path: String, v: &Value, kind: IdKind) -> R<String> {
        match v {
            Value::String(s) => match ids::check(kind, s) {
                Ok(()) => Ok(s.clone()),
                Err(why) => Err(self.error(ErrorKind::BadId, path, format!("{s:?}: {why}"))),
            },
            // A spreadsheet number never becomes an id (strict-string parse, FORL-REF-511's rule).
            Value::Integer(_) | Value::Float(_) => Err(self.error(
                ErrorKind::BadId,
                path,
                format!("a {} where a {} id belongs", v.type_name(), kind.name()),
            )),
            other => self.wrong(path, "string", other),
        }
    }

    /// `blake3:<64 lowercase hex>`.
    pub(crate) fn digest(&mut self, k: &str) -> R<forl_types::Digest32> {
        let s = self.str(k)?;
        parse_digest(&s).ok_or_else(|| {
            self.error(
                ErrorKind::BadValue,
                self.sub(k),
                format!("{s:?} is not blake3:<64 hex>"),
            )
        })
    }

    /// A string version field that must equal `expected`.
    pub(crate) fn schema(&mut self, k: &str, expected: &str) -> R<()> {
        match self.value(k)? {
            Value::String(s) if s == expected => Ok(()),
            v => self.fail(
                ErrorKind::SchemaVersion {
                    found: render_scalar(v),
                    expected: expected.into(),
                },
                k,
                "",
            ),
        }
    }

    /// An integer version field that must equal `expected`.
    pub(crate) fn version(&mut self, k: &str, expected: i64) -> R<()> {
        match self.value(k)? {
            Value::Integer(i) if *i == expected => Ok(()),
            v => self.fail(
                ErrorKind::SchemaVersion {
                    found: render_scalar(v),
                    expected: expected.to_string(),
                },
                k,
                "",
            ),
        }
    }

    /// Every key not yet read, for a schema's declared open map. Marks them read.
    pub(crate) fn rest(&mut self) -> BTreeMap<String, Value> {
        let mut out = BTreeMap::new();
        for (k, v) in self.t {
            if !self.used.contains(k.as_str()) {
                out.insert(k.clone(), v.clone());
            }
        }
        for k in out.keys() {
            if let Some((key, _)) = self.t.get_key_value(k.as_str()) {
                self.used.insert(key.as_str());
            }
        }
        out
    }

    /// Refuse every key the schema did not read.
    pub(crate) fn finish(self) -> R<()> {
        match self.t.keys().find(|k| !self.used.contains(k.as_str())) {
            Some(k) => self.fail(
                ErrorKind::UnknownField,
                k,
                "the schema defines no such field",
            ),
            None => Ok(()),
        }
    }
}

/// A load-time invariant over rows, raised after their tables have been read.
pub(crate) fn invariant(
    registry: &'static str,
    rule: &'static str,
    row: &str,
    path: &str,
    detail: impl Into<String>,
) -> RegistryError {
    RegistryError::from(ErrorRecord {
        registry,
        kind: ErrorKind::Invariant { rule },
        row: row.into(),
        path: path.into(),
        detail: detail.into(),
    })
}

/// `blake3:<64 lowercase hex>` to a digest.
pub(crate) fn parse_digest(s: &str) -> Option<forl_types::Digest32> {
    let hex = s.strip_prefix("blake3:")?;
    if hex.len() != 64 {
        return None;
    }
    hex.parse().ok()
}

fn render_scalar(v: &Value) -> String {
    match v {
        Value::String(s) => format!("{s:?}"),
        Value::Integer(i) => i.to_string(),
        other => other.type_name().to_string(),
    }
}

/// A `YYYY-MM-DD` calendar date written as a string.
pub(crate) fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| -> Option<u32> {
        let p = &s[r];
        if p.bytes().all(|c| c.is_ascii_digit()) {
            p.parse().ok()
        } else {
            None
        }
    };
    let (Some(y), Some(m), Some(d)) = (num(0..4), num(5..7), num(8..10)) else {
        return false;
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d)
}

/// A `YYYY-MM-DDTHH:MM:SSZ` UTC instant written as a string.
pub(crate) fn is_utc_instant(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 20
        && s.is_ascii()
        && is_iso_date(&s[..10])
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b[19] == b'Z'
        && [11, 12, 14, 15, 17, 18]
            .iter()
            .all(|&i| b[i].is_ascii_digit())
        && s[11..13].parse::<u32>().is_ok_and(|h| h < 24)
        && s[14..16].parse::<u32>().is_ok_and(|m| m < 60)
        && s[17..19].parse::<u32>().is_ok_and(|x| x <= 60)
}
