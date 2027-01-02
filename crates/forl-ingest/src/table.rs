//! Schema-versioned table parsing (§49.4 parse step; INV-DATA-02). A parser declares its id (`name@version`) and its
//! columns. The bytes must be UTF-8 RFC 4180 CSV whose header names only declared columns and every required one.
//! Anything else refuses 902, and no other parser is tried. Every cell is kept as its exact text. Identifier columns
//! are checked against their shape as they are read (511).

use crate::IngestError;
use crate::id::{Cell, ExternalId, IdShape};
use forl_src::Digest32;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A parser's identity, printed `name@version`. A change to what a parser accepts or emits is a new version.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ParserId {
    pub name: &'static str,
    pub version: &'static str,
}

impl fmt::Display for ParserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.name, self.version)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColumnKind {
    Text,
    Id(IdShape),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Column {
    pub name: &'static str,
    pub kind: ColumnKind,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableSchema {
    pub parser: ParserId,
    pub columns: Vec<Column>,
}

/// One data record: its 1-based number (the header excluded), each present cell's text and each identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    number: usize,
    cells: BTreeMap<&'static str, String>,
    ids: BTreeMap<&'static str, ExternalId>,
}

impl Record {
    pub fn number(&self) -> usize {
        self.number
    }

    /// The cell's exact text, or `None` when the column is absent from this table.
    pub fn text(&self, column: &str) -> Option<&str> {
        self.cells.get(column).map(String::as_str)
    }

    /// The identifier in an identifier column, or `None` when the column is absent or is not an identifier column.
    pub fn id(&self, column: &str) -> Option<&ExternalId> {
        self.ids.get(column)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Table {
    parser: ParserId,
    bytes: Digest32,
    declared: Vec<&'static str>,
    present: Vec<&'static str>,
    records: Vec<Record>,
}

impl Table {
    pub fn parser(&self) -> ParserId {
        self.parser
    }

    /// The plain BLAKE3 of the bytes this table was parsed from, so its values can be tied to exactly one payload.
    pub fn bytes(&self) -> Digest32 {
        self.bytes
    }

    /// Every column the schema declares, in schema order.
    pub fn declared(&self) -> &[&'static str] {
        &self.declared
    }

    /// The columns this input's header carries, in header order.
    pub fn present(&self) -> &[&'static str] {
        &self.present
    }

    pub fn records(&self) -> &[Record] {
        &self.records
    }
}

impl TableSchema {
    /// Parse `bytes` as this schema's CSV: 902 on a format or header outside the schema, 511 on an identifier cell
    /// that is not strict text.
    pub fn parse_csv(&self, bytes: &[u8]) -> Result<Table, IngestError> {
        let text = std::str::from_utf8(bytes).map_err(|e| {
            self.unsupported(format!(
                "the bytes are not UTF-8 (first invalid byte at offset {})",
                e.valid_up_to()
            ))
        })?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut rows = scan_csv(text)
            .map_err(|d| self.unsupported(d))?
            .into_iter()
            .map(|r| r.fields);
        let header = rows
            .next()
            .ok_or_else(|| self.unsupported("there is no header record".into()))?;
        let mut present: Vec<&Column> = Vec::with_capacity(header.len());
        let mut seen = BTreeSet::new();
        let mut from = 0;
        for name in &header {
            let at = self
                .columns
                .iter()
                .position(|c| c.name == name)
                .ok_or_else(|| self.unsupported(format!("unknown column `{name}`")))?;
            let column = &self.columns[at];
            if !seen.insert(column.name) {
                return Err(self.unsupported(format!("column `{name}` appears twice")));
            }
            if at < from {
                return Err(self.unsupported(format!("column `{name}` has moved")));
            }
            from = at;
            present.push(column);
        }
        if let Some(missing) = self
            .columns
            .iter()
            .find(|c| c.required && !seen.contains(c.name))
        {
            return Err(self.unsupported(format!("required column `{}` is missing", missing.name)));
        }
        let mut records = Vec::new();
        for (index, row) in rows.enumerate() {
            let number = index + 1;
            if row.len() != present.len() {
                return Err(self.unsupported(format!(
                    "record {number} has {} fields; the header has {}",
                    row.len(),
                    present.len()
                )));
            }
            let mut cells = BTreeMap::new();
            let mut ids = BTreeMap::new();
            for (column, text) in present.iter().zip(row) {
                if let ColumnKind::Id(shape) = column.kind {
                    let id = shape.parse(Cell::Text(&text)).map_err(|e| {
                        IngestError::IdentifierNotStrict {
                            column: column.name.to_owned(),
                            record: number,
                            cell: e.cell,
                            detail: e.detail,
                        }
                    })?;
                    ids.insert(column.name, id);
                }
                cells.insert(column.name, text);
            }
            records.push(Record { number, cells, ids });
        }
        Ok(Table {
            parser: self.parser,
            bytes: Digest32::of_content(bytes),
            declared: self.columns.iter().map(|c| c.name).collect(),
            present: present.iter().map(|c| c.name).collect(),
            records,
        })
    }

    fn unsupported(&self, detail: String) -> IngestError {
        IngestError::SchemaUnsupported {
            parser: self.parser,
            detail,
        }
    }
}

/// One CSV record: its fields and the byte range it occupies in the text, line break included, so a record can be
/// copied byte for byte (the holdout seal splits tables this way).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CsvRecord {
    pub(crate) fields: Vec<String>,
    pub(crate) span: std::ops::Range<usize>,
}

/// RFC 4180 records: fields split on `,`, records on LF or CRLF, `"` quoting with `""` as an escaped quote, line
/// breaks allowed inside quotes. A quote inside an unquoted field, text after a closing quote, a bare CR and an
/// unterminated quote are errors. A final line break is optional.
pub(crate) fn scan_csv(text: &str) -> Result<Vec<CsvRecord>, String> {
    let mut out = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut chars = text.char_indices().peekable();
    let mut line = 1usize;
    let mut quoted = false;
    let mut closed = false;
    let mut at_start = true;
    let mut start = 0usize;
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|&(_, n)| n);
        if quoted {
            match c {
                '"' if next == Some('"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => {
                    quoted = false;
                    closed = true;
                }
                '\n' => {
                    line += 1;
                    field.push(c);
                }
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if at_start => {
                quoted = true;
                at_start = false;
            }
            '"' => return Err(format!("line {line}: a quote inside an unquoted field")),
            ',' => {
                record.push(std::mem::take(&mut field));
                at_start = true;
                closed = false;
            }
            '\r' if next == Some('\n') => {}
            '\r' => {
                return Err(format!(
                    "line {line}: a carriage return without a line feed"
                ));
            }
            '\n' => {
                record.push(std::mem::take(&mut field));
                out.push(CsvRecord {
                    fields: std::mem::take(&mut record),
                    span: start..at + 1,
                });
                start = at + 1;
                line += 1;
                at_start = true;
                closed = false;
            }
            _ if closed => return Err(format!("line {line}: text after a closing quote")),
            _ => {
                field.push(c);
                at_start = false;
            }
        }
    }
    if quoted {
        return Err(format!("line {line}: an unterminated quoted field"));
    }
    if !(at_start && record.is_empty()) {
        record.push(field);
        out.push(CsvRecord {
            fields: record,
            span: start..text.len(),
        });
    }
    Ok(out)
}
