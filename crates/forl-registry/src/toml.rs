//! A strict, total reader for TOML 1.0, bytes in and a canonical value tree out.
//!
//! The registries are TOML (§60.7), and `forl-registry` is S0: std plus `forl-types`, no IO, no serde (FE-02). This
//! reader is the crate's one parser. It is total: every input, including invalid UTF-8, deep nesting and overflowing
//! numbers, returns a [`Table`] or a [`TomlError`] naming the line and column, and never panics. Tables are
//! `BTreeMap`s, so the same bytes give the same value on every host (L-8).
//!
//! It implements TOML 1.0: comments; bare, quoted and dotted keys; `[table]` and `[[array.of.tables]]` headers; inline
//! tables; arrays; basic, literal and multi-line strings with every escape; decimal, hex, octal and binary integers;
//! floats including `inf` and `nan`; booleans; and offset, local date-time, local date and local time values. It
//! enforces the 1.0 definition rules: no duplicate key, no table defined twice, no header over a table that dotted
//! keys defined, no extension of an inline table, and no `[[ ]]` over a static array.
//!
//! [`render`] writes a table back as canonical TOML (every value inline, keys in byte order), which parses to the
//! same value: the round-trip property the registry tests check.

use std::collections::BTreeMap;
use std::fmt;

/// A table: keys in canonical (byte) order.
pub type Table = BTreeMap<String, Value>;

/// A TOML value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Datetime(Datetime),
    Array(Vec<Value>),
    Table(Table),
}

impl Value {
    /// The TOML type name, for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::String(_) => "string",
            Value::Integer(_) => "integer",
            Value::Float(_) => "float",
            Value::Boolean(_) => "boolean",
            Value::Datetime(_) => "datetime",
            Value::Array(_) => "array",
            Value::Table(_) => "table",
        }
    }
}

/// Which of TOML's four date-time forms a [`Datetime`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DatetimeKind {
    OffsetDateTime,
    LocalDateTime,
    LocalDate,
    LocalTime,
}

/// A validated date-time, kept in its canonical spelling: `T` as the separator, `Z` for a zero offset written as
/// `z`, and the source's fractional seconds unchanged.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Datetime {
    pub kind: DatetimeKind,
    pub text: String,
}

impl fmt::Display for Datetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// A parse failure at a 1-based line and column (columns count characters).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TomlError {
    pub line: u32,
    pub col: u32,
    pub msg: String,
}

impl fmt::Display for TomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for TomlError {}

/// The deepest nesting of arrays and inline tables accepted; deeper input is an error, not a stack overflow.
pub const MAX_DEPTH: usize = 64;

/// Parse a TOML document.
pub fn parse(bytes: &[u8]) -> Result<Table, TomlError> {
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => {
            let (line, col) = line_col_of_byte(bytes, e.valid_up_to());
            return Err(TomlError {
                line,
                col,
                msg: "invalid UTF-8".into(),
            });
        }
    };
    let mut p = Parser {
        chars: text.chars().collect(),
        pos: 0,
        line: 1,
        col: 1,
    };
    let mut root = Node::table(Kind::Header);
    p.document(&mut root)?;
    Ok(root.into_table())
}

fn line_col_of_byte(bytes: &[u8], at: usize) -> (u32, u32) {
    let before = &bytes[..at.min(bytes.len())];
    let line = 1 + before.iter().filter(|b| **b == b'\n').count();
    let start = before
        .iter()
        .rposition(|b| *b == b'\n')
        .map_or(0, |i| i + 1);
    let col = 1 + String::from_utf8_lossy(&before[start..]).chars().count();
    (sat(line), sat(col))
}

fn sat(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------------------------------------------------
// The definition tree: values plus how each table came to exist, for TOML 1.0's definition rules.
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// Created on the way to a deeper header, e.g. `a` by `[a.b]`: a later `[a]` may still define it once.
    Implicit,
    /// Defined by a `[header]` (or an element of `[[header]]`, or the root).
    Header,
    /// Defined by dotted keys: a header may pass through it but never name it.
    Dotted,
    /// An inline table: closed to every later addition.
    Inline,
}

#[derive(Debug)]
enum Node {
    Leaf(Value),
    Table(Kind, BTreeMap<String, Node>),
    /// An array of tables from `[[header]]`.
    Aot(Vec<BTreeMap<String, Node>>),
}

impl Node {
    fn table(kind: Kind) -> Node {
        Node::Table(kind, BTreeMap::new())
    }

    fn into_value(self) -> Value {
        match self {
            Node::Leaf(v) => v,
            Node::Table(_, m) => Value::Table(map_value(m)),
            Node::Aot(v) => {
                Value::Array(v.into_iter().map(|m| Value::Table(map_value(m))).collect())
            }
        }
    }

    fn into_table(self) -> Table {
        match self {
            Node::Table(_, m) => map_value(m),
            other => {
                let mut t = Table::new();
                t.insert(String::new(), other.into_value());
                t
            }
        }
    }
}

fn map_value(m: BTreeMap<String, Node>) -> Table {
    m.into_iter().map(|(k, n)| (k, n.into_value())).collect()
}

/// Convert an inline table or array literal into a closed node.
fn freeze(v: Value) -> Node {
    match v {
        Value::Table(t) => Node::Table(
            Kind::Inline,
            t.into_iter().map(|(k, v)| (k, freeze(v))).collect(),
        ),
        other => Node::Leaf(other),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The parser.
// ---------------------------------------------------------------------------------------------------------------------

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: u32,
    col: u32,
}

type R<T> = Result<T, TomlError>;

impl Parser {
    fn err<T>(&self, msg: impl Into<String>) -> R<T> {
        Err(TomlError {
            line: self.line,
            col: self.col,
            msg: msg.into(),
        })
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, k: usize) -> Option<char> {
        self.chars.get(self.pos + k).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line = self.line.saturating_add(1);
            self.col = 1;
        } else {
            self.col = self.col.saturating_add(1);
        }
        Some(c)
    }

    fn starts_with(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.peek_at(i) == Some(c))
    }

    fn eat(&mut self, s: &str) -> bool {
        if self.starts_with(s) {
            for _ in s.chars() {
                self.bump();
            }
            true
        } else {
            false
        }
    }

    fn expect(&mut self, c: char) -> R<()> {
        if self.peek() == Some(c) {
            self.bump();
            Ok(())
        } else {
            self.err(format!("expected `{c}`, found {}", self.describe()))
        }
    }

    fn describe(&self) -> String {
        match self.peek() {
            None => "end of input".into(),
            Some('\n') => "a newline".into(),
            Some(c) if c.is_control() => format!("control character U+{:04X}", c as u32),
            Some(c) => format!("`{c}`"),
        }
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.bump();
        }
    }

    /// A comment, if one starts here: `#` to the end of the line. Control characters other than tab are refused.
    fn comment(&mut self) -> R<()> {
        if self.peek() != Some('#') {
            return Ok(());
        }
        self.bump();
        while let Some(c) = self.peek() {
            if c == '\n' || (c == '\r' && self.peek_at(1) == Some('\n')) {
                break;
            }
            if is_forbidden_control(c) {
                return self.err(format!("control character U+{:04X} in a comment", c as u32));
            }
            self.bump();
        }
        Ok(())
    }

    /// The end of a line: optional whitespace and comment, then a newline or the end of input.
    fn line_end(&mut self) -> R<()> {
        self.ws();
        self.comment()?;
        if self.eat("\r\n") || self.eat("\n") || self.peek().is_none() {
            Ok(())
        } else {
            self.err(format!(
                "expected the end of the line, found {}",
                self.describe()
            ))
        }
    }

    /// Whitespace, comments and newlines, as allowed inside an array.
    fn ws_comments_newlines(&mut self) -> R<()> {
        loop {
            self.ws();
            self.comment()?;
            if !(self.eat("\r\n") || self.eat("\n")) {
                return Ok(());
            }
        }
    }

    fn document(&mut self, root: &mut Node) -> R<()> {
        // The path of the table that key/value lines currently write into; empty is the root.
        let mut current: Vec<String> = Vec::new();
        loop {
            self.ws();
            match self.peek() {
                None => return Ok(()),
                Some('#') => self.line_end()?,
                Some('\n') => {
                    self.bump();
                }
                Some('\r') if self.peek_at(1) == Some('\n') => {
                    self.bump();
                    self.bump();
                }
                Some('[') => {
                    let aot = self.starts_with("[[");
                    self.bump();
                    if aot {
                        self.bump();
                    }
                    self.ws();
                    let key = self.key()?;
                    self.ws();
                    if aot {
                        if !self.eat("]]") {
                            return self.err(format!("expected `]]`, found {}", self.describe()));
                        }
                        define_aot(root, &key).map_err(|m| self.at(m))?;
                    } else {
                        self.expect(']')?;
                        define_table(root, &key).map_err(|m| self.at(m))?;
                    }
                    self.line_end()?;
                    current = key;
                }
                Some(_) => {
                    let (key, value) = self.keyval(0)?;
                    let table = locate(root, &current).map_err(|m| self.at(m))?;
                    insert_dotted(table, &key, freeze(value)).map_err(|m| self.at(m))?;
                    self.line_end()?;
                }
            }
        }
    }

    fn at(&self, msg: String) -> TomlError {
        TomlError {
            line: self.line,
            col: self.col,
            msg,
        }
    }

    /// `key = value`.
    fn keyval(&mut self, depth: usize) -> R<(Vec<String>, Value)> {
        let key = self.key()?;
        self.ws();
        self.expect('=')?;
        self.ws();
        let value = self.value(depth)?;
        Ok((key, value))
    }

    /// A simple or dotted key.
    fn key(&mut self) -> R<Vec<String>> {
        let mut parts = vec![self.simple_key()?];
        loop {
            let save = (self.pos, self.line, self.col);
            self.ws();
            if self.peek() == Some('.') {
                if parts.len() >= MAX_DEPTH {
                    return self.err(format!("a key with more than {MAX_DEPTH} parts"));
                }
                self.bump();
                self.ws();
                parts.push(self.simple_key()?);
            } else {
                (self.pos, self.line, self.col) = save;
                return Ok(parts);
            }
        }
    }

    fn simple_key(&mut self) -> R<String> {
        match self.peek() {
            Some('"') => {
                if self.starts_with("\"\"\"") {
                    return self.err("a multi-line string cannot be a key");
                }
                self.basic_string()
            }
            Some('\'') => {
                if self.starts_with("'''") {
                    return self.err("a multi-line string cannot be a key");
                }
                self.literal_string()
            }
            Some(c) if is_bare(c) => {
                let mut s = String::new();
                while let Some(c) = self.peek().filter(|c| is_bare(*c)) {
                    s.push(c);
                    self.bump();
                }
                Ok(s)
            }
            _ => self.err(format!("expected a key, found {}", self.describe())),
        }
    }

    fn value(&mut self, depth: usize) -> R<Value> {
        if depth > MAX_DEPTH {
            return self.err(format!("nesting deeper than {MAX_DEPTH}"));
        }
        match self.peek() {
            Some('"') => {
                if self.starts_with("\"\"\"") {
                    self.ml_basic_string().map(Value::String)
                } else {
                    self.basic_string().map(Value::String)
                }
            }
            Some('\'') => {
                if self.starts_with("'''") {
                    self.ml_literal_string().map(Value::String)
                } else {
                    self.literal_string().map(Value::String)
                }
            }
            Some('[') => self.array(depth + 1),
            Some('{') => self.inline_table(depth + 1),
            Some('t') if self.starts_with("true") && !self.peek_at(4).is_some_and(is_bare) => {
                self.eat("true");
                Ok(Value::Boolean(true))
            }
            Some('f') if self.starts_with("false") && !self.peek_at(5).is_some_and(is_bare) => {
                self.eat("false");
                Ok(Value::Boolean(false))
            }
            Some(c) if c.is_ascii_digit() || matches!(c, '+' | '-' | 'i' | 'n') => {
                self.number_or_datetime()
            }
            _ => self.err(format!("expected a value, found {}", self.describe())),
        }
    }

    fn array(&mut self, depth: usize) -> R<Value> {
        self.expect('[')?;
        let mut out = Vec::new();
        loop {
            self.ws_comments_newlines()?;
            if self.peek() == Some(']') {
                self.bump();
                return Ok(Value::Array(out));
            }
            out.push(self.value(depth)?);
            self.ws_comments_newlines()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(']') => {
                    self.bump();
                    return Ok(Value::Array(out));
                }
                _ => {
                    return self.err(format!(
                        "expected `,` or `]` in an array, found {}",
                        self.describe()
                    ));
                }
            }
        }
    }

    fn inline_table(&mut self, depth: usize) -> R<Value> {
        self.expect('{')?;
        let mut node = Node::table(Kind::Header);
        self.ws();
        if self.peek() == Some('}') {
            self.bump();
            return Ok(node.into_value());
        }
        loop {
            self.ws();
            let (key, value) = self.keyval(depth)?;
            insert_dotted(&mut node, &key, freeze(value)).map_err(|m| self.at(m))?;
            self.ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some('}') => {
                    self.bump();
                    return Ok(node.into_value());
                }
                _ => {
                    return self.err(format!(
                        "expected `,` or `}}` in an inline table (one line, no trailing comma), found {}",
                        self.describe()
                    ));
                }
            }
        }
    }

    fn basic_string(&mut self) -> R<String> {
        self.expect('"')?;
        let mut s = String::new();
        loop {
            match self.peek() {
                None => return self.err("unterminated string"),
                Some('"') => {
                    self.bump();
                    return Ok(s);
                }
                Some('\\') => {
                    self.bump();
                    s.push(self.escape()?);
                }
                Some(c) if c == '\n' || c == '\r' => {
                    return self.err("newline in a single-line string");
                }
                Some(c) if is_forbidden_control(c) => {
                    return self.err(format!("control character U+{:04X} in a string", c as u32));
                }
                Some(c) => {
                    s.push(c);
                    self.bump();
                }
            }
        }
    }

    fn escape(&mut self) -> R<char> {
        let c = match self.bump() {
            Some('b') => '\u{8}',
            Some('t') => '\t',
            Some('n') => '\n',
            Some('f') => '\u{c}',
            Some('r') => '\r',
            Some('"') => '"',
            Some('\\') => '\\',
            Some('u') => return self.unicode_escape(4),
            Some('U') => return self.unicode_escape(8),
            Some(c) => return self.err(format!("invalid escape `\\{c}`")),
            None => return self.err("unterminated escape"),
        };
        Ok(c)
    }

    fn unicode_escape(&mut self, n: usize) -> R<char> {
        let mut v: u32 = 0;
        for _ in 0..n {
            match self.peek().and_then(|c| c.to_digit(16)) {
                Some(d) => {
                    v = v * 16 + d;
                    self.bump();
                }
                None => return self.err(format!("a \\u escape needs {n} hex digits")),
            }
        }
        match char::from_u32(v) {
            Some(c) => Ok(c),
            None => self.err(format!("U+{v:X} is not a Unicode scalar value")),
        }
    }

    fn ml_basic_string(&mut self) -> R<String> {
        self.eat("\"\"\"");
        // A newline right after the opening delimiter is trimmed.
        if !self.eat("\r\n") {
            self.eat("\n");
        }
        let mut s = String::new();
        loop {
            match self.peek() {
                None => return self.err("unterminated multi-line string"),
                Some('"') if self.starts_with("\"\"\"") => {
                    // Up to two quotes may sit right before the closing delimiter.
                    let mut quotes = 0;
                    while self.peek_at(quotes) == Some('"') {
                        quotes += 1;
                    }
                    if quotes > 5 {
                        return self.err("too many quotes at the end of a multi-line string");
                    }
                    for _ in 0..quotes - 3 {
                        s.push('"');
                    }
                    for _ in 0..quotes {
                        self.bump();
                    }
                    return Ok(s);
                }
                Some('\\') => {
                    self.bump();
                    // A line-ending backslash trims the newline and all following whitespace.
                    let save = (self.pos, self.line, self.col);
                    self.ws();
                    if matches!(self.peek(), Some('\n')) || self.starts_with("\r\n") {
                        loop {
                            self.ws();
                            if !(self.eat("\r\n") || self.eat("\n")) {
                                break;
                            }
                        }
                    } else {
                        (self.pos, self.line, self.col) = save;
                        s.push(self.escape()?);
                    }
                }
                Some('\r') if self.peek_at(1) == Some('\n') => {
                    self.bump();
                    self.bump();
                    s.push('\n');
                }
                Some('\n') => {
                    self.bump();
                    s.push('\n');
                }
                Some(c) if is_forbidden_control(c) => {
                    return self.err(format!("control character U+{:04X} in a string", c as u32));
                }
                Some(c) => {
                    s.push(c);
                    self.bump();
                }
            }
        }
    }

    fn literal_string(&mut self) -> R<String> {
        self.expect('\'')?;
        let mut s = String::new();
        loop {
            match self.peek() {
                None => return self.err("unterminated string"),
                Some('\'') => {
                    self.bump();
                    return Ok(s);
                }
                Some(c) if c == '\n' || c == '\r' => {
                    return self.err("newline in a single-line string");
                }
                Some(c) if is_forbidden_control(c) => {
                    return self.err(format!("control character U+{:04X} in a string", c as u32));
                }
                Some(c) => {
                    s.push(c);
                    self.bump();
                }
            }
        }
    }

    fn ml_literal_string(&mut self) -> R<String> {
        self.eat("'''");
        if !self.eat("\r\n") {
            self.eat("\n");
        }
        let mut s = String::new();
        loop {
            match self.peek() {
                None => return self.err("unterminated multi-line string"),
                Some('\'') if self.starts_with("'''") => {
                    let mut quotes = 0;
                    while self.peek_at(quotes) == Some('\'') {
                        quotes += 1;
                    }
                    if quotes > 5 {
                        return self.err("too many quotes at the end of a multi-line string");
                    }
                    for _ in 0..quotes - 3 {
                        s.push('\'');
                    }
                    for _ in 0..quotes {
                        self.bump();
                    }
                    return Ok(s);
                }
                Some('\r') if self.peek_at(1) == Some('\n') => {
                    self.bump();
                    self.bump();
                    s.push('\n');
                }
                Some('\n') => {
                    self.bump();
                    s.push('\n');
                }
                Some(c) if is_forbidden_control(c) => {
                    return self.err(format!("control character U+{:04X} in a string", c as u32));
                }
                Some(c) => {
                    s.push(c);
                    self.bump();
                }
            }
        }
    }

    /// Numbers, booleans aside, and date-times share a first character; read the token, then classify it.
    fn number_or_datetime(&mut self) -> R<Value> {
        let (line, col) = (self.line, self.col);
        let mut tok = String::new();
        while let Some(c) = self.peek() {
            let take = c.is_ascii_alphanumeric()
                || matches!(c, '+' | '-' | '_' | '.' | ':')
                // A space joins a date to its time only between `YYYY-MM-DD` and a digit.
                || (c == ' ' && is_full_date(&tok) && self.peek_at(1).is_some_and(|d| d.is_ascii_digit()));
            if !take {
                break;
            }
            tok.push(c);
            self.bump();
        }
        let fail = |msg: String| TomlError { line, col, msg };
        if let Some(dt) = datetime(&tok) {
            return dt.map(Value::Datetime).map_err(fail);
        }
        if let Some(i) = integer(&tok) {
            return i.map(Value::Integer).map_err(fail);
        }
        float(&tok).map(Value::Float).map_err(fail)
    }
}

fn is_bare(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// TOML 1.0's forbidden controls: U+0000–U+0008, U+000A–U+001F and U+007F (callers handle the newline). C1 controls
/// (U+0080–U+009F) are ordinary characters in TOML, so `char::is_control` is too wide here.
fn is_forbidden_control(c: char) -> bool {
    (c <= '\u{1f}' && c != '\t' && c != '\n') || c == '\u{7f}'
}

// ---------------------------------------------------------------------------------------------------------------------
// Definition rules.
// ---------------------------------------------------------------------------------------------------------------------

/// The table a header path names, for key/value lines that follow it. The path was defined by its header.
fn locate<'a>(root: &'a mut Node, path: &[String]) -> Result<&'a mut Node, String> {
    let mut node = root;
    for k in path {
        node = match node {
            Node::Table(_, m) => m
                .get_mut(k)
                .ok_or_else(|| format!("table `{k}` vanished"))?,
            Node::Aot(v) => {
                let last = v
                    .last_mut()
                    .ok_or_else(|| "empty array of tables".to_string())?;
                last.get_mut(k)
                    .ok_or_else(|| format!("table `{k}` vanished"))?
            }
            Node::Leaf(_) => return Err(format!("`{k}` is not a table")),
        };
    }
    Ok(node)
}

/// Step from a node into the table named `k`, creating an implicit table when it is missing. Headers may pass
/// through implicit, header and dotted tables and the last element of an array of tables; never an inline table or a
/// value.
fn step_header<'a>(node: &'a mut Node, k: &str, whole: &[String]) -> Result<&'a mut Node, String> {
    let map = table_map(node, whole)?;
    let child = map
        .entry(k.to_string())
        .or_insert_with(|| Node::table(Kind::Implicit));
    match child {
        Node::Table(Kind::Inline, _) => Err(format!("`{}` extends an inline table", dotted(whole))),
        Node::Leaf(v) => Err(format!(
            "`{}` passes through `{k}`, which is a {}",
            dotted(whole),
            v.type_name()
        )),
        _ => Ok(child),
    }
}

/// The map that new keys go into: a table's own map, or the last element of an array of tables.
fn table_map<'a>(
    node: &'a mut Node,
    whole: &[String],
) -> Result<&'a mut BTreeMap<String, Node>, String> {
    match node {
        Node::Table(_, m) => Ok(m),
        Node::Aot(v) => v
            .last_mut()
            .ok_or_else(|| format!("`{}`: empty array of tables", dotted(whole))),
        Node::Leaf(v) => Err(format!(
            "`{}` passes through a {}",
            dotted(whole),
            v.type_name()
        )),
    }
}

fn define_table(root: &mut Node, key: &[String]) -> Result<(), String> {
    let (last, prefix) = key.split_last().ok_or("empty table header")?;
    let mut node = root;
    for k in prefix {
        node = step_header(node, k, key)?;
    }
    let map = table_map(node, key)?;
    match map.get_mut(last.as_str()) {
        None => {
            map.insert(last.clone(), Node::table(Kind::Header));
            Ok(())
        }
        Some(Node::Table(kind @ Kind::Implicit, _)) => {
            *kind = Kind::Header;
            Ok(())
        }
        Some(Node::Table(Kind::Header, _)) => {
            Err(format!("table `{}` is defined twice", dotted(key)))
        }
        Some(Node::Table(Kind::Dotted, _)) => Err(format!(
            "table `{}` was already defined by dotted keys",
            dotted(key)
        )),
        Some(Node::Table(Kind::Inline, _)) => {
            Err(format!("`{}` redefines an inline table", dotted(key)))
        }
        Some(Node::Aot(_)) => Err(format!(
            "`{}` is an array of tables, not a table",
            dotted(key)
        )),
        Some(Node::Leaf(v)) => Err(format!("`{}` is already a {}", dotted(key), v.type_name())),
    }
}

fn define_aot(root: &mut Node, key: &[String]) -> Result<(), String> {
    let (last, prefix) = key.split_last().ok_or("empty table header")?;
    let mut node = root;
    for k in prefix {
        node = step_header(node, k, key)?;
    }
    let map = table_map(node, key)?;
    match map.get_mut(last.as_str()) {
        None => {
            map.insert(last.clone(), Node::Aot(vec![BTreeMap::new()]));
            Ok(())
        }
        Some(Node::Aot(v)) => {
            v.push(BTreeMap::new());
            Ok(())
        }
        Some(Node::Leaf(Value::Array(_))) => {
            Err(format!("`{}` appends to a static array", dotted(key)))
        }
        Some(Node::Leaf(v)) => Err(format!("`{}` is already a {}", dotted(key), v.type_name())),
        Some(Node::Table(..)) => Err(format!("`{}` is already a table", dotted(key))),
    }
}

/// Insert `key = value` into a table, creating dotted tables for a dotted key. A dotted key may only pass through
/// tables that dotted keys created.
fn insert_dotted(table: &mut Node, key: &[String], value: Node) -> Result<(), String> {
    let (last, prefix) = key.split_last().ok_or("empty key")?;
    let mut node = table;
    for k in prefix {
        let map = table_map(node, key)?;
        let child = map
            .entry(k.clone())
            .or_insert_with(|| Node::table(Kind::Dotted));
        match child {
            Node::Table(Kind::Dotted, _) => {}
            Node::Table(..) | Node::Aot(_) => {
                return Err(format!(
                    "dotted key `{}` extends `{k}`, which is already defined",
                    dotted(key)
                ));
            }
            Node::Leaf(v) => {
                return Err(format!(
                    "dotted key `{}` passes through a {}",
                    dotted(key),
                    v.type_name()
                ));
            }
        }
        node = child;
    }
    let map = table_map(node, key)?;
    if map.contains_key(last.as_str()) {
        return Err(format!("key `{}` is defined twice", dotted(key)));
    }
    map.insert(last.clone(), value);
    Ok(())
}

fn dotted(key: &[String]) -> String {
    key.iter()
        .map(|k| {
            if !k.is_empty() && k.chars().all(is_bare) {
                k.clone()
            } else {
                format!("{k:?}")
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

// ---------------------------------------------------------------------------------------------------------------------
// Scalars.
// ---------------------------------------------------------------------------------------------------------------------

/// Digits with single underscores between them (TOML's `_` rule), for the given radix.
fn digits_ok(s: &str, radix: u32) -> bool {
    !s.is_empty()
        && !s.starts_with('_')
        && !s.ends_with('_')
        && !s.contains("__")
        && s.chars().all(|c| c == '_' || c.is_digit(radix))
}

fn integer(tok: &str) -> Option<Result<i64, String>> {
    let bad = || Some(Err(format!("`{tok}` is not a valid integer")));
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(rest) = tok.strip_prefix(prefix) {
            if !digits_ok(rest, radix) {
                return bad();
            }
            let clean: String = rest.chars().filter(|c| *c != '_').collect();
            return Some(
                i64::from_str_radix(&clean, radix)
                    .map_err(|_| format!("`{tok}` does not fit in a 64-bit integer")),
            );
        }
    }
    let (neg, body) = match tok.as_bytes().first() {
        Some(b'+') => (false, &tok[1..]),
        Some(b'-') => (true, &tok[1..]),
        _ => (false, tok),
    };
    if !body.chars().all(|c| c.is_ascii_digit() || c == '_') || body.is_empty() {
        return None; // not an integer token: maybe a float
    }
    if !digits_ok(body, 10) || (body.len() > 1 && body.starts_with('0')) {
        return bad();
    }
    let clean: String = body.chars().filter(|c| *c != '_').collect();
    let signed = if neg { format!("-{clean}") } else { clean };
    Some(
        signed
            .parse::<i64>()
            .map_err(|_| format!("`{tok}` does not fit in a 64-bit integer")),
    )
}

fn float(tok: &str) -> Result<f64, String> {
    let bad = || format!("`{tok}` is not a valid number");
    let (sign, body) = match tok.as_bytes().first() {
        Some(b'+') => ("", &tok[1..]),
        Some(b'-') => ("-", &tok[1..]),
        _ => ("", tok),
    };
    match body {
        "inf" => {
            return Ok(if sign == "-" {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            });
        }
        "nan" => return Ok(f64::NAN),
        _ => {}
    }
    // int-part [frac] [exp], with at least one of frac or exp.
    let (mantissa, exp) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let (int_part, frac) = match mantissa.find('.') {
        Some(i) => (&mantissa[..i], Some(&mantissa[i + 1..])),
        None => (mantissa, None),
    };
    if frac.is_none() && exp.is_none() {
        return Err(bad());
    }
    if !digits_ok(int_part, 10) || (int_part.len() > 1 && int_part.starts_with('0')) {
        return Err(bad());
    }
    if let Some(f) = frac
        && !digits_ok(f, 10)
    {
        return Err(bad());
    }
    if let Some(e) = exp {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        if !digits_ok(e, 10) {
            return Err(bad());
        }
    }
    let clean: String = body.chars().filter(|c| *c != '_').collect();
    format!("{sign}{clean}").parse::<f64>().map_err(|_| bad())
}

fn is_full_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn num(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn valid_date(s: &str) -> Result<(), String> {
    let (y, m, d) = (num(&s[0..4]), num(&s[5..7]), num(&s[8..10]));
    let (Some(y), Some(m), Some(d)) = (y, m, d) else {
        return Err(format!("`{s}` is not a date"));
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(format!("`{s}`: month {m} does not exist")),
    };
    if d == 0 || d > days {
        return Err(format!("`{s}`: day {d} does not exist in that month"));
    }
    Ok(())
}

/// `HH:MM:SS[.frac]`; returns the length consumed.
fn valid_time(s: &str) -> Result<usize, String> {
    let b = s.as_bytes();
    if b.len() < 8 || b[2] != b':' || b[5] != b':' {
        return Err(format!("`{s}` is not a time (HH:MM:SS)"));
    }
    let (h, mi, se) = (num(&s[0..2]), num(&s[3..5]), num(&s[6..8]));
    let (Some(h), Some(mi), Some(se)) = (h, mi, se) else {
        return Err(format!("`{s}` is not a time"));
    };
    if h > 23 || mi > 59 || se > 60 {
        return Err(format!("`{s}` is out of range"));
    }
    let mut n = 8;
    if b.get(8) == Some(&b'.') {
        let frac = b[9..].iter().take_while(|c| c.is_ascii_digit()).count();
        if frac == 0 {
            return Err(format!("`{s}`: a fractional second needs digits"));
        }
        n = 9 + frac;
    }
    Ok(n)
}

/// A date-time token, or `None` when the token is not date-shaped (so it is a number).
fn datetime(tok: &str) -> Option<Result<Datetime, String>> {
    let date_shaped = tok.len() >= 10 && is_full_date(&tok[..10]);
    let time_shaped = tok.len() >= 3
        && tok.as_bytes()[2] == b':'
        && tok.as_bytes()[..2].iter().all(u8::is_ascii_digit);
    if !date_shaped && !time_shaped {
        return None;
    }
    Some((|| {
        if time_shaped {
            let n = valid_time(tok)?;
            if n != tok.len() {
                return Err(format!("`{tok}` is not a local time"));
            }
            return Ok(Datetime {
                kind: DatetimeKind::LocalTime,
                text: tok.to_string(),
            });
        }
        valid_date(&tok[..10])?;
        if tok.len() == 10 {
            return Ok(Datetime {
                kind: DatetimeKind::LocalDate,
                text: tok.to_string(),
            });
        }
        let sep = tok.as_bytes()[10];
        if !matches!(sep, b'T' | b't' | b' ') {
            return Err(format!("`{tok}` is not a date-time"));
        }
        let rest = &tok[11..];
        let n = valid_time(rest)?;
        let offset = &rest[n..];
        let mut text = format!("{}T{}", &tok[..10], &rest[..n]);
        if offset.is_empty() {
            return Ok(Datetime {
                kind: DatetimeKind::LocalDateTime,
                text,
            });
        }
        if offset == "Z" || offset == "z" {
            text.push('Z');
        } else {
            let b = offset.as_bytes();
            let ok = b.len() == 6
                && matches!(b[0], b'+' | b'-')
                && b[3] == b':'
                && num(&offset[1..3]).is_some_and(|h| h <= 23)
                && num(&offset[4..6]).is_some_and(|m| m <= 59);
            if !ok {
                return Err(format!("`{tok}` has an invalid offset"));
            }
            text.push_str(offset);
        }
        Ok(Datetime {
            kind: DatetimeKind::OffsetDateTime,
            text,
        })
    })())
}

// ---------------------------------------------------------------------------------------------------------------------
// Canonical rendering.
// ---------------------------------------------------------------------------------------------------------------------

/// Render a table as canonical TOML: one `key = value` line per top-level key in byte order, every nested table and
/// array inline. `parse(render(t))` equals `t` for every table `parse` returns, NaN aside (NaN is not equal to itself).
pub fn render(t: &Table) -> String {
    let mut out = String::new();
    for (k, v) in t {
        render_key(&mut out, k);
        out.push_str(" = ");
        render_value(&mut out, v);
        out.push('\n');
    }
    out
}

fn render_key(out: &mut String, k: &str) {
    if !k.is_empty() && k.chars().all(is_bare) {
        out.push_str(k);
    } else {
        render_string(out, k);
    }
}

fn render_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if is_forbidden_control(c) => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn render_value(out: &mut String, v: &Value) {
    match v {
        Value::String(s) => render_string(out, s),
        Value::Integer(i) => out.push_str(&i.to_string()),
        Value::Float(f) if f.is_nan() => out.push_str("nan"),
        Value::Float(f) if f.is_infinite() => out.push_str(if *f > 0.0 { "inf" } else { "-inf" }),
        // `{:?}` is Rust's shortest round-trip form, always with a `.` or an exponent: a valid TOML float.
        Value::Float(f) => out.push_str(&format!("{f:?}")),
        Value::Boolean(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Datetime(d) => out.push_str(&d.text),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                render_value(out, x);
            }
            out.push(']');
        }
        Value::Table(t) => {
            out.push('{');
            for (i, (k, x)) in t.iter().enumerate() {
                out.push_str(if i > 0 { ", " } else { " " });
                render_key(out, k);
                out.push_str(" = ");
                render_value(out, x);
            }
            out.push_str(if t.is_empty() { "}" } else { " }" });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> Table {
        parse(s.as_bytes()).unwrap_or_else(|e| panic!("{s:?}: {e}"))
    }

    fn bad(s: &str) -> TomlError {
        parse(s.as_bytes()).expect_err(s)
    }

    #[test]
    fn scalars() {
        let t = ok(
            "a = 1\nb = 0x1F\nc = 1_000\nd = 3.5e2\ne = true\nf = 'x\\y'\ng = \"\\u00e9\\n\"\nh = 0o17\ni = -inf\n",
        );
        assert_eq!(t["a"], Value::Integer(1));
        assert_eq!(t["b"], Value::Integer(31));
        bad("b = -0x1F\n");
        bad("b = 0x\n");
        bad("b = 1__0\n");
        assert_eq!(t["c"], Value::Integer(1000));
        assert_eq!(t["d"], Value::Float(350.0));
        assert_eq!(t["e"], Value::Boolean(true));
        assert_eq!(t["f"], Value::String("x\\y".into()));
        assert_eq!(t["g"], Value::String("é\n".into()));
        assert_eq!(t["h"], Value::Integer(15));
        assert_eq!(t["i"], Value::Float(f64::NEG_INFINITY));
    }

    #[test]
    fn definition_rules() {
        let t = ok("[a.b]\nx = 1\n[a]\ny = 2\n[[c]]\nz = 1\n[[c]]\nz = 2\n[c.d]\nw = 3\n");
        let Value::Array(c) = &t["c"] else { panic!() };
        assert_eq!(c.len(), 2);
        bad("[a]\n[a]\n");
        bad("[a]\nb.c = 1\n[a.b]\n");
        bad("a = {b = 1}\n[a.c]\n");
        bad("a = [1]\n[[a]]\n");
        bad("a = 1\na = 2\n");
        bad("[a.b]\n[a]\nb = 1\n");
        ok(
            "[fruit]\napple.color = 'red'\napple.taste.sweet = true\n[fruit.apple.texture]\nsmooth = true\n",
        );
    }

    #[test]
    fn errors_are_typed() {
        assert_eq!(bad("a = \"x").line, 1);
        assert_eq!(bad("\n\nb = 01\n").line, 3);
        bad("a = 9223372036854775808\n");
        bad("a = 2026-02-30\n");
        bad("a = {b = 1,}\n");
        assert!(parse(&[b'a', b'=', 0xff]).is_err());
        let deep = "a = ".to_string() + &"[".repeat(200) + &"]".repeat(200);
        bad(&deep);
        // C0 controls other than tab, and DEL, are refused; C1 controls are ordinary characters (TOML 1.0).
        bad("a = \"x\u{1}\"\n");
        bad("a = 'x\u{7f}'\n");
        bad("a = 1 # \u{0}\n");
        assert_eq!(
            ok("a = \"\u{87}\" # \u{85}\nb = '''\u{9f}'''\n")["a"],
            Value::String("\u{87}".into())
        );
    }

    #[test]
    fn render_round_trips() {
        let src = "[a]\nx = 1.5e300\ny = [1, {z = \"q\\u0001\\\"\"}]\n\"k k\" = -0.0\n[[b]]\nc = 2026-12-01T00:00:00Z\n[[b]]\n";
        let t = ok(src);
        assert_eq!(ok(&render(&t)), t);
        let long = (0..70)
            .map(|i| format!("k{i}"))
            .collect::<Vec<_>>()
            .join(".")
            + " = 1\n";
        bad(&long);
    }

    #[test]
    fn datetimes() {
        let t = ok(
            "a = 2026-12-01T10:00:00z\nb = 2026-12-01 10:00:00.5\nc = 2026-12-01\nd = 07:32:00\n",
        );
        assert_eq!(
            t["a"],
            Value::Datetime(Datetime {
                kind: DatetimeKind::OffsetDateTime,
                text: "2026-12-01T10:00:00Z".into()
            })
        );
        assert_eq!(
            t["b"],
            Value::Datetime(Datetime {
                kind: DatetimeKind::LocalDateTime,
                text: "2026-12-01T10:00:00.5".into()
            })
        );
        assert_eq!(
            t["c"],
            Value::Datetime(Datetime {
                kind: DatetimeKind::LocalDate,
                text: "2026-12-01".into()
            })
        );
    }
}
