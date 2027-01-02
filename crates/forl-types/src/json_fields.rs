//! One JSON object, read strictly: a field that is read leaves it, and [`JsonFields::finish`] refuses the rest.

use crate::{JsonValue, UtcInstant};
use std::{collections::BTreeMap, fmt};

/// Why a JSON file cannot be read: the row, and what is wrong in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    pub row: String,
    pub what: String,
    /// The field that is not there, if that is what is wrong.
    pub lacks: Option<String>,
}

impl FieldError {
    pub fn new(row: impl Into<String>, what: impl Into<String>) -> Self {
        let (row, what, lacks) = (row.into(), what.into(), None);
        Self { row, what, lacks }
    }
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.row, self.what)
    }
}

impl std::error::Error for FieldError {}

type R<T> = Result<T, FieldError>;

pub struct JsonFields<'a> {
    row: String,
    left: BTreeMap<&'a str, &'a JsonValue>,
}

impl<'a> JsonFields<'a> {
    pub fn open(row: &str, json: &'a JsonValue) -> R<Self> {
        let JsonValue::Object(members) = json else {
            return Err(FieldError::new(row, "is no object"));
        };
        let left: BTreeMap<_, _> = members.iter().map(|(k, v)| (k.as_str(), v)).collect();
        if left.len() != members.len() {
            return Err(FieldError::new(row, "has a field twice"));
        }
        let row = row.into();
        Ok(Self { row, left })
    }

    /// The name that errors give this object.
    pub fn row(&self) -> &str {
        &self.row
    }

    /// From now on errors give it this name.
    pub fn rename(&mut self, row: &str) {
        self.row = row.into();
    }

    /// The fields that nobody has read yet.
    pub fn names(&self) -> Vec<&'a str> {
        self.left.keys().copied().collect()
    }

    pub fn fail<T>(&self, what: impl Into<String>) -> R<T> {
        Err(FieldError::new(&self.row, what))
    }

    /// The field, which stays where it is.
    pub fn peek(&self, k: &str) -> Option<&'a JsonValue> {
        self.left.get(k).copied()
    }

    pub fn need(&mut self, k: &str) -> R<&'a JsonValue> {
        match self.left.remove(k) {
            Some(value) => Ok(value),
            None => Err(FieldError {
                lacks: Some(k.into()),
                ..FieldError::new(&self.row, format!("has no `{k}`"))
            }),
        }
    }

    pub fn opt<T>(&mut self, k: &str, read: impl FnOnce(&mut Self, &str) -> R<T>) -> R<Option<T>> {
        self.left.contains_key(k).then(|| read(self, k)).transpose()
    }

    pub fn text(&mut self, k: &str) -> R<String> {
        match self.need(k)? {
            JsonValue::String(text) if !text.trim().is_empty() => Ok(text.clone()),
            _ => self.fail(format!("`{k}` is no text, or an empty one")),
        }
    }

    pub fn flag(&mut self, k: &str) -> R<bool> {
        match self.need(k)? {
            JsonValue::Bool(value) => Ok(*value),
            _ => self.fail(format!("`{k}` is neither true nor false")),
        }
    }

    /// A whole number from zero on.
    pub fn count(&mut self, k: &str) -> R<u64> {
        let number = match self.need(k)? {
            JsonValue::Number(text) => text.parse().ok(),
            _ => None,
        };
        match number {
            Some(number) => Ok(number),
            None => self.fail(format!("`{k}` is no whole number from zero on")),
        }
    }

    /// A finite number.
    pub fn real(&mut self, k: &str) -> R<f64> {
        let json = self.need(k)?;
        self.finite(k, json)
    }

    pub fn reals<const N: usize>(&mut self, k: &str) -> R<[f64; N]> {
        let json = self.need(k)?;
        self.row_of(k, json)
    }

    pub fn table<const N: usize, const M: usize>(&mut self, k: &str) -> R<[[f64; M]; N]> {
        let rows = self.list(k)?;
        let rows: R<Vec<[f64; M]>> = rows.iter().map(|row| self.row_of(k, row)).collect();
        match rows?.try_into() {
            Ok(table) => Ok(table),
            Err(_) => self.fail(format!("`{k}` has not {N} rows")),
        }
    }

    fn row_of<const N: usize>(&self, k: &str, json: &JsonValue) -> R<[f64; N]> {
        let JsonValue::Array(items) = json else {
            return self.fail(format!("`{k}` is no list of {N} numbers"));
        };
        let numbers: R<Vec<f64>> = items.iter().map(|item| self.finite(k, item)).collect();
        match numbers?.try_into() {
            Ok(numbers) => Ok(numbers),
            Err(_) => self.fail(format!("`{k}` is no list of {N} numbers")),
        }
    }

    fn finite(&self, k: &str, json: &JsonValue) -> R<f64> {
        let number = match json {
            JsonValue::Number(text) => text.parse::<f64>().ok(),
            _ => None,
        };
        match number.filter(|number| number.is_finite()) {
            Some(number) => Ok(number),
            None => self.fail(format!("`{k}` holds something that is no finite number")),
        }
    }

    /// `2026-07-01`, or a moment of that day as `2026-07-01T12:00:00Z`. A day begins at midnight UTC.
    pub fn day(&mut self, k: &str) -> R<UtcInstant> {
        let text = self.text(k)?;
        let midnight = format!("{text}T00:00:00Z");
        match UtcInstant::parse(&text).or_else(|| UtcInstant::parse(&midnight)) {
            Some(day) => Ok(day),
            None => self.fail(format!("`{k}` is {text:?}, which is no day")),
        }
    }

    pub fn list(&mut self, k: &str) -> R<&'a [JsonValue]> {
        match self.need(k)? {
            JsonValue::Array(items) => Ok(items),
            _ => self.fail(format!("`{k}` is no list")),
        }
    }

    /// What `read` makes of each object of a list. Without the field there are none.
    pub fn each<T>(&mut self, k: &str, read: impl Fn(JsonFields<'a>) -> R<T>) -> R<Vec<T>> {
        let items = self.opt(k, Self::list)?.unwrap_or_default();
        let rows = items.iter().enumerate();
        let rows = rows.map(|(n, item)| {
            JsonFields::open(&format!("{} {k}[{n}]", self.row), item).and_then(&read)
        });
        rows.collect()
    }

    pub fn texts(&mut self, k: &str) -> R<Vec<String>> {
        let items = self.opt(k, Self::list)?.unwrap_or_default();
        let texts: Option<Vec<_>> = items
            .iter()
            .map(|item| item.as_str().map(String::from))
            .collect();
        match texts {
            Some(texts) if texts.iter().all(|text| !text.is_empty()) => Ok(texts),
            _ => self.fail(format!("`{k}` holds something that is no text")),
        }
    }

    /// One of these words, as what it stands for.
    pub fn pick<T: Copy>(&mut self, k: &str, words: &[(&str, T)]) -> R<T> {
        let text = self.text(k)?;
        match words.iter().find(|(word, _)| *word == text) {
            Some((_, value)) => Ok(*value),
            None => self.fail(format!("`{k}` is {text:?}, a word that it cannot be")),
        }
    }

    pub fn finish(self) -> R<()> {
        match self.left.keys().next() {
            Some(k) => self.fail(format!("has `{k}`, which no row has")),
            None => Ok(()),
        }
    }
}
