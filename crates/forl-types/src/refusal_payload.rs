//! §41.8 "refusals that teach": the payload a surface returns for a refusal, as S0 plain data with no serde.
//!
//! A [`RefusalPayload`] names its registry row (code, key, optional subcase, exit), the triggering fact, a typed
//! [`Fix`] and the [`NextAction`]s an agent may take next. Its JSON form is rendered and parsed here with a minimal,
//! strict [`JsonValue`]; its canonical form is a [`CanonicalRecord`].
//!
//! There are two levels of checking:
//! - Construction and parsing check the payload on its own: the code and exit spellings, snake-case keys, bounded
//!   sizes, and `registry_row` agreeing with `code` and `subcase` (§41.8).
//! - [`RefusalPayload::check_registered`] resolves the code, key, subcase and exit against a catalogue. The four §41.8
//!   payloads all parse at WK0, but 401 and 311 have no row yet, so only 112 and 510 pass that check.
//!
//! [`RefusalPayload::from_refusal`] builds a payload from an emitted [`Refusal`] and keeps its fix to the registered
//! remedy. A host remedy (`FixKind::None { why }`) becomes `Fix::None` with the same text. Any other remedy needs its
//! route, which the caller passes: the refusing verb's retry call, a registered verb, or the human act's role.
//! `registries/fix_routes.toml` (BD-196) will supply those routes; INV-SG-3 checks them, not this type.
//!
//! Each BD-029 typed error converts with `RefusalPayload::try_from(&error)` (`TryFrom`, not `From`: an
//! unregistered error, or a remedy that needs a route, is refused rather than given a guessed code or fix).
//!
//! Provisional, because the plan does not fix them: the JSON spelling of `Fix::None` (`{"why":…}`); omitting an
//! empty `next_actions` and the derived `registry_row` from the rendering (a parsed `registry_row` is checked); the
//! grammars of verb names (snake case) and of human-act and role names (printable text); and the schema name
//! `forl.refusal_payload.v1`.
//!
//! Two readings the lead should confirm. BD-031 describes `JsonValue` objects with sorted keys, but §41.8's 112
//! payload lists `grade` before `as_of` in its `args` and must re-render byte-identically, so objects keep their
//! member order and refuse duplicate names. BD-031 also says the conversion keeps the raiser, but §41.8's payload
//! has no raiser field; the raiser stays on the [`Refusal`].

use crate::refusal::snake_key;
use crate::{
    CanonicalRecord, DecodeError, DecodeErrorKind, Decoder, DescriptorDecodeError, DigestMismatch,
    Encoder, EnvelopeError, ExitCode, FixKind, GradeTokenError, IdDecodeError, IdError, Refusal,
    RefusalAdapterError, RefusalCatalogue, RefusalCode, RegistryError, RegistryErrorKind,
    RegistryRef, RightsDecodeError, TimeDecodeError, TimeRefusal,
};
use std::fmt::{self, Write as _};
use std::str::FromStr;

const JSON_MAX_BYTES: usize = 1024 * 1024;
const JSON_MAX_DEPTH: usize = 64;
const MAX_WHAT: usize = 1024 * 1024;
const MAX_TEXT: usize = 4096;
const MAX_NAME: usize = 256;
const MAX_ACTIONS: usize = 64;

/// A JSON value, for action arguments and the payload's wire form. Objects keep their members in document order,
/// and member names are unique. A number keeps its literal text, which the parser checked against RFC 8259.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// Why a JSON text was refused, and the byte offset where the parser stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub what: &'static str,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid JSON at byte {}: {}", self.offset, self.what)
    }
}
impl std::error::Error for JsonError {}

impl JsonValue {
    /// Parse one JSON value (RFC 8259): no comments, no trailing commas, no duplicate member names, no lone
    /// surrogates, at most 1 MiB and 64 levels of nesting.
    pub fn parse(text: &str) -> Result<Self, JsonError> {
        if text.len() > JSON_MAX_BYTES {
            return Err(JsonError {
                offset: JSON_MAX_BYTES,
                what: "the document exceeds 1 MiB",
            });
        }
        let mut p = Parser {
            s: text,
            b: text.as_bytes(),
            i: 0,
        };
        p.ws();
        let value = p.value(0)?;
        p.ws();
        if p.i != p.b.len() {
            return Err(p.err("trailing characters after the value"));
        }
        Ok(value)
    }

    /// The compact rendering: no whitespace between tokens, members in their stored order, and only `"`, `\` and
    /// control characters escaped.
    pub fn render(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Number(n) => out.push_str(n),
            Self::String(s) => write_string(out, s),
            Self::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Self::Object(members) => {
                out.push('{');
                for (i, (name, value)) in members.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(out, name);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }

    /// An object's member by name.
    pub fn get(&self, name: &str) -> Option<&JsonValue> {
        match self {
            Self::Object(members) => members.iter().find(|(n, _)| n == name).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }
}

fn write_string(out: &mut String, s: &str) {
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
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn err(&self, what: &'static str) -> JsonError {
        JsonError {
            offset: self.i,
            what,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn literal(&mut self, word: &str, value: JsonValue) -> Result<JsonValue, JsonError> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(value)
        } else {
            Err(self.err("expected a value"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        if depth >= JSON_MAX_DEPTH {
            return Err(self.err("nesting deeper than 64 levels"));
        }
        match self.peek() {
            Some(b'n') => self.literal("null", JsonValue::Null),
            Some(b't') => self.literal("true", JsonValue::Bool(true)),
            Some(b'f') => self.literal("false", JsonValue::Bool(false)),
            Some(b'"') => self.string().map(JsonValue::String),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b'[') => {
                self.i += 1;
                self.ws();
                let mut items = Vec::new();
                if self.peek() == Some(b']') {
                    self.i += 1;
                    return Ok(JsonValue::Array(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.peek() {
                        Some(b',') => {
                            self.i += 1;
                            self.ws();
                        }
                        Some(b']') => {
                            self.i += 1;
                            return Ok(JsonValue::Array(items));
                        }
                        _ => return Err(self.err("expected `,` or `]`")),
                    }
                }
            }
            Some(b'{') => {
                self.i += 1;
                self.ws();
                let mut members: Vec<(String, JsonValue)> = Vec::new();
                if self.peek() == Some(b'}') {
                    self.i += 1;
                    return Ok(JsonValue::Object(members));
                }
                loop {
                    if self.peek() != Some(b'"') {
                        return Err(self.err("expected a member name"));
                    }
                    let at = self.i;
                    let name = self.string()?;
                    if members.iter().any(|(n, _)| *n == name) {
                        return Err(JsonError {
                            offset: at,
                            what: "duplicate member name",
                        });
                    }
                    self.ws();
                    if self.peek() != Some(b':') {
                        return Err(self.err("expected `:`"));
                    }
                    self.i += 1;
                    self.ws();
                    let value = self.value(depth + 1)?;
                    members.push((name, value));
                    self.ws();
                    match self.peek() {
                        Some(b',') => {
                            self.i += 1;
                            self.ws();
                        }
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(JsonValue::Object(members));
                        }
                        _ => return Err(self.err("expected `,` or `}`")),
                    }
                }
            }
            _ => Err(self.err("expected a value")),
        }
    }

    fn digits(&mut self) -> Result<(), JsonError> {
        let start = self.i;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        if self.i == start {
            Err(self.err("invalid number"))
        } else {
            Ok(())
        }
    }

    fn number(&mut self) -> Result<JsonValue, JsonError> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        match self.peek() {
            Some(b'0') => self.i += 1,
            Some(b'1'..=b'9') => self.digits()?,
            _ => return Err(self.err("invalid number")),
        }
        if self.peek() == Some(b'.') {
            self.i += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.i += 1;
            }
            self.digits()?;
        }
        Ok(JsonValue::Number(self.s[start..self.i].to_owned()))
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let Some(h) = self.b.get(self.i..self.i + 4) else {
            return Err(self.err("truncated \\u escape"));
        };
        if !h.iter().all(u8::is_ascii_hexdigit) {
            return Err(self.err("invalid \\u escape"));
        }
        let value = u32::from_str_radix(&self.s[self.i..self.i + 4], 16)
            .map_err(|_| self.err("invalid \\u escape"))?;
        self.i += 4;
        Ok(value)
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.i += 1;
        let mut out = String::new();
        loop {
            let start = self.i;
            // Stop only at ASCII bytes, so `self.i` stays on a character boundary.
            while let Some(b) = self.peek() {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.i += 1;
            }
            out.push_str(&self.s[start..self.i]);
            match self.peek() {
                None => return Err(self.err("unterminated string")),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let simple = match self.peek() {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => {
                            self.i += 1;
                            let at = self.i;
                            let hi = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&hi) {
                                if !self.b[self.i..].starts_with(b"\\u") {
                                    return Err(JsonError {
                                        offset: at,
                                        what: "unpaired surrogate",
                                    });
                                }
                                self.i += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(JsonError {
                                        offset: at,
                                        what: "unpaired surrogate",
                                    });
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else if (0xDC00..0xE000).contains(&hi) {
                                return Err(JsonError {
                                    offset: at,
                                    what: "unpaired surrogate",
                                });
                            } else {
                                hi
                            };
                            let c = char::from_u32(code).ok_or(JsonError {
                                offset: at,
                                what: "invalid \\u escape",
                            })?;
                            out.push(c);
                            continue;
                        }
                        _ => return Err(self.err("invalid escape")),
                    };
                    self.i += 1;
                    out.push(simple);
                }
                Some(_) => return Err(self.err("unescaped control character in a string")),
            }
        }
    }
}

/// Why a payload, action or fix was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadError {
    /// The JSON text itself.
    Json(JsonError),
    /// The canonical frame.
    Codec(DecodeError),
    /// A code, exit or registry reference spelling, or a catalogue lookup.
    Registry(RegistryError),
    /// A field breaks its rule.
    Invalid {
        field: &'static str,
        why: &'static str,
    },
    /// A JSON object has a member the payload does not define.
    UnknownMember { object: &'static str, name: String },
    /// The payload disagrees with the catalogue row, or `registry_row` with `code` and `subcase`.
    RowMismatch {
        field: &'static str,
        payload: String,
        expected: String,
    },
    /// The registered remedy needs a route (a retry or registered verb call, or a human act's role) that was not
    /// supplied.
    FixNeedsRoute { kind: &'static str },
    /// The supplied fix does not carry out the registered remedy.
    FixMismatch {
        registered: &'static str,
        why: &'static str,
    },
    /// A typed error has no registered refusal, or carries metadata the catalogue contradicts.
    Adapter(RefusalAdapterError),
}

impl fmt::Display for PayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => e.fmt(f),
            Self::Codec(e) => e.fmt(f),
            Self::Registry(e) => e.fmt(f),
            Self::Invalid { field, why } => write!(f, "`{field}` {why}"),
            Self::UnknownMember { object, name } => write!(f, "{object} has no member {name:?}"),
            Self::RowMismatch {
                field,
                payload,
                expected,
            } => write!(
                f,
                "`{field}` is {payload:?}; the registry gives {expected:?}"
            ),
            Self::FixNeedsRoute { kind } => write!(
                f,
                "the registered remedy `{kind}` needs a route (a verb call or a human act's role)"
            ),
            Self::FixMismatch { registered, why } => {
                write!(
                    f,
                    "the fix does not carry out the registered `{registered}`: {why}"
                )
            }
            Self::Adapter(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for PayloadError {}

/// A typed foundation error's payload: its refusal ([`Refusal::try_from`]), then [`RefusalPayload::from_refusal`]
/// with no route. An error whose registered remedy is a host remedy converts on its own (112, 902 and 505 at
/// WK0); one whose remedy needs a route (511's `SupplyInput`) is refused with [`PayloadError::FixNeedsRoute`]
/// until BD-196.3's routes exist, and the caller builds it with `from_refusal`.
macro_rules! payload_from_typed_error {
    ($($error:ty),* $(,)?) => {$(
        impl TryFrom<&$error> for RefusalPayload {
            type Error = PayloadError;
            fn try_from(error: &$error) -> Result<Self, Self::Error> {
                let refusal = Refusal::try_from(error).map_err(PayloadError::Adapter)?;
                Self::from_refusal(&refusal, None, Vec::new(), Vec::new())
            }
        }
    )*};
}

payload_from_typed_error!(
    IdError,
    GradeTokenError,
    DecodeError,
    DigestMismatch,
    TimeRefusal,
    IdDecodeError,
    RightsDecodeError,
    DescriptorDecodeError,
    TimeDecodeError,
);

impl<'a, E> TryFrom<&'a EnvelopeError<E>> for RefusalPayload
where
    Refusal: TryFrom<&'a E, Error = RefusalAdapterError>,
{
    type Error = PayloadError;
    fn try_from(error: &'a EnvelopeError<E>) -> Result<Self, Self::Error> {
        // Named in full: the where-bound would otherwise select `TryFrom<&E>` for this call.
        let refusal = <Refusal as TryFrom<&'a EnvelopeError<E>>>::try_from(error)
            .map_err(PayloadError::Adapter)?;
        Self::from_refusal(&refusal, None, Vec::new(), Vec::new())
    }
}

impl From<JsonError> for PayloadError {
    fn from(e: JsonError) -> Self {
        Self::Json(e)
    }
}
impl From<RegistryError> for PayloadError {
    fn from(e: RegistryError) -> Self {
        Self::Registry(e)
    }
}

fn printable(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}

fn text(s: &str, max: usize, field: &'static str) -> Result<(), PayloadError> {
    if printable(s, max) {
        Ok(())
    } else {
        Err(PayloadError::Invalid {
            field,
            why: "must be printable text without control characters, within its length bound",
        })
    }
}

/// A verb invocation: the verb, its arguments (a JSON object, validated against the verb's `input_schema` by the
/// verb registry), and the CLI line rendered from its `cli_path` (§41.8; R2-agy_1-07).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionCall {
    verb: String,
    args: JsonValue,
    cli: String,
}

impl ActionCall {
    pub fn new(verb: &str, args: JsonValue, cli: &str) -> Result<Self, PayloadError> {
        if !(snake_key(verb) && verb.len() <= 64) {
            return Err(PayloadError::Invalid {
                field: "verb",
                why: "must be a snake_case verb name of at most 64 bytes",
            });
        }
        if !matches!(args, JsonValue::Object(_)) {
            return Err(PayloadError::Invalid {
                field: "args",
                why: "must be a JSON object",
            });
        }
        text(cli, MAX_TEXT, "cli")?;
        Ok(Self {
            verb: verb.to_owned(),
            args,
            cli: cli.to_owned(),
        })
    }
    pub fn verb(&self) -> &str {
        &self.verb
    }
    pub fn args(&self) -> &JsonValue {
        &self.args
    }
    pub fn cli(&self) -> &str {
        &self.cli
    }

    fn members(&self) -> Vec<(String, JsonValue)> {
        vec![
            ("verb".into(), JsonValue::String(self.verb.clone())),
            ("args".into(), self.args.clone()),
            ("cli".into(), JsonValue::String(self.cli.clone())),
        ]
    }
}

/// A next step an agent may take, and why. Its JSON is flat: `verb`, `args`, `cli`, `why`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextAction {
    call: ActionCall,
    why: String,
}

impl NextAction {
    pub fn new(call: ActionCall, why: &str) -> Result<Self, PayloadError> {
        text(why, MAX_TEXT, "why")?;
        Ok(Self {
            call,
            why: why.to_owned(),
        })
    }
    pub fn call(&self) -> &ActionCall {
        &self.call
    }
    pub fn why(&self) -> &str {
        &self.why
    }

    fn to_value(&self) -> JsonValue {
        let mut members = self.call.members();
        members.push(("why".into(), JsonValue::String(self.why.clone())));
        JsonValue::Object(members)
    }

    fn from_value(v: &JsonValue) -> Result<Self, PayloadError> {
        let m = Members::of(v, "next action", &["verb", "args", "cli", "why"])?;
        let call = ActionCall::new(m.str("verb")?, m.req("args")?.clone(), m.str("cli")?)?;
        Self::new(call, m.str("why")?)
    }
}

/// The remedy a payload offers: a verb call, a registered human act and the role that performs it, or a declared
/// host or manifest remedy (§41.8; "Clamp" is never a fix).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fix {
    Verb(ActionCall),
    HumanAct { act: String, role: String },
    None { why: String },
}

impl Fix {
    fn check(&self) -> Result<(), PayloadError> {
        match self {
            Self::Verb(_) => Ok(()),
            Self::HumanAct { act, role } => {
                text(act, MAX_NAME, "human_act")?;
                text(role, MAX_NAME, "role")
            }
            Self::None { why } => text(why, MAX_TEXT, "why"),
        }
    }

    fn to_value(&self) -> JsonValue {
        JsonValue::Object(match self {
            Self::Verb(call) => call.members(),
            Self::HumanAct { act, role } => vec![
                ("human_act".into(), JsonValue::String(act.clone())),
                ("role".into(), JsonValue::String(role.clone())),
            ],
            Self::None { why } => vec![("why".into(), JsonValue::String(why.clone()))],
        })
    }

    fn from_value(v: &JsonValue) -> Result<Self, PayloadError> {
        let names = Members::names(v, "fix")?;
        let fix = if names.contains(&"verb") {
            let m = Members::of(v, "fix", &["verb", "args", "cli"])?;
            Self::Verb(ActionCall::new(
                m.str("verb")?,
                m.req("args")?.clone(),
                m.str("cli")?,
            )?)
        } else if names.contains(&"human_act") {
            let m = Members::of(v, "fix", &["human_act", "role"])?;
            Self::HumanAct {
                act: m.str("human_act")?.to_owned(),
                role: m.str("role")?.to_owned(),
            }
        } else {
            let m = Members::of(v, "fix", &["why"])?;
            Self::None {
                why: m.str("why")?.to_owned(),
            }
        };
        fix.check()?;
        Ok(fix)
    }
}

/// An object's members, with every name checked against the allowed set.
struct Members<'v> {
    members: &'v [(String, JsonValue)],
}

impl<'v> Members<'v> {
    fn names(v: &'v JsonValue, object: &'static str) -> Result<Vec<&'v str>, PayloadError> {
        match v {
            JsonValue::Object(members) => Ok(members.iter().map(|(n, _)| n.as_str()).collect()),
            _ => Err(PayloadError::Invalid {
                field: object,
                why: "must be a JSON object",
            }),
        }
    }

    fn of(v: &'v JsonValue, object: &'static str, allowed: &[&str]) -> Result<Self, PayloadError> {
        let JsonValue::Object(members) = v else {
            return Err(PayloadError::Invalid {
                field: object,
                why: "must be a JSON object",
            });
        };
        if let Some((name, _)) = members.iter().find(|(n, _)| !allowed.contains(&n.as_str())) {
            return Err(PayloadError::UnknownMember {
                object,
                name: name.clone(),
            });
        }
        Ok(Self { members })
    }

    fn opt(&self, name: &'static str) -> Option<&'v JsonValue> {
        self.members.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    fn req(&self, name: &'static str) -> Result<&'v JsonValue, PayloadError> {
        self.opt(name).ok_or(PayloadError::Invalid {
            field: name,
            why: "is missing",
        })
    }

    fn str(&self, name: &'static str) -> Result<&'v str, PayloadError> {
        self.req(name)?.as_str().ok_or(PayloadError::Invalid {
            field: name,
            why: "must be a JSON string",
        })
    }

    fn actions(&self, name: &'static str) -> Result<Vec<NextAction>, PayloadError> {
        match self.opt(name) {
            None => Ok(Vec::new()),
            Some(JsonValue::Array(items)) => items.iter().map(NextAction::from_value).collect(),
            Some(_) => Err(PayloadError::Invalid {
                field: name,
                why: "must be a JSON array",
            }),
        }
    }
}

/// A §60.9 subcase key: snake case, at most 256 bytes, the grammar `RegistryRef` and the catalogue use.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubcaseKey(String);

impl SubcaseKey {
    pub fn new(key: &str) -> Result<Self, RegistryError> {
        if snake_key(key) {
            Ok(Self(key.to_owned()))
        } else {
            Err(RegistryError::new(
                RegistryErrorKind::InvalidReference,
                "subcase key is not snake case within 256 bytes",
            ))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SubcaseKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for SubcaseKey {
    type Err = RegistryError;
    fn from_str(key: &str) -> Result<Self, Self::Err> {
        Self::new(key)
    }
}

/// The parts of a payload, before validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayloadParts {
    pub code: RefusalCode,
    pub key: String,
    pub subcase: Option<SubcaseKey>,
    pub exit: u8,
    pub what: String,
    pub fix: Fix,
    pub alternatives: Vec<NextAction>,
    pub next_actions: Vec<NextAction>,
}

/// The §41.8 refusal payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalPayload {
    code: RefusalCode,
    key: String,
    subcase: Option<SubcaseKey>,
    exit: ExitCode,
    what: String,
    fix: Fix,
    alternatives: Vec<NextAction>,
    next_actions: Vec<NextAction>,
    registry_row: RegistryRef,
}

const PAYLOAD_MEMBERS: [&str; 9] = [
    "code",
    "key",
    "subcase",
    "exit",
    "what",
    "fix",
    "alternatives",
    "next_actions",
    "registry_row",
];

impl RefusalPayload {
    /// Validate the parts and derive `registry_row` from the code and subcase.
    pub fn new(p: PayloadParts) -> Result<Self, PayloadError> {
        if !snake_key(&p.key) {
            return Err(PayloadError::Invalid {
                field: "key",
                why: "must be a snake_case registry key",
            });
        }
        if p.exit == 0 {
            return Err(PayloadError::Invalid {
                field: "exit",
                why: "a refusal never exits 0",
            });
        }
        let exit = ExitCode::new(p.exit)?;
        // The same rule `RefusalCatalogue::resolve` applies to a refusal's diagnostic.
        if p.what.trim().is_empty() || p.what.len() > MAX_WHAT || p.what.contains('\0') {
            return Err(PayloadError::Invalid {
                field: "what",
                why: "must be non-blank, NUL-free and at most 1 MiB",
            });
        }
        p.fix.check()?;
        for (field, list) in [
            ("alternatives", &p.alternatives),
            ("next_actions", &p.next_actions),
        ] {
            if list.len() > MAX_ACTIONS {
                return Err(PayloadError::Invalid {
                    field,
                    why: "lists more than 64 actions",
                });
            }
        }
        let registry_row = RegistryRef::new(p.code, p.subcase.as_ref().map(|s| s.0.clone()))?;
        Ok(Self {
            code: p.code,
            key: p.key,
            subcase: p.subcase,
            exit,
            what: p.what,
            fix: p.fix,
            alternatives: p.alternatives,
            next_actions: p.next_actions,
            registry_row,
        })
    }

    /// The payload for an emitted refusal. With `fix` absent, a registered host remedy (`FixKind::None { why }`)
    /// becomes `Fix::None` with the same text; any other remedy needs its route. A supplied fix must carry out the
    /// registered remedy: `Fix::None` only for that host remedy and with its text, `Fix::HumanAct` only for the
    /// registered act, and `Fix::Verb` for any remedy that is neither.
    pub fn from_refusal(
        refusal: &Refusal,
        fix: Option<Fix>,
        alternatives: Vec<NextAction>,
        next_actions: Vec<NextAction>,
    ) -> Result<Self, PayloadError> {
        let registered = *refusal.fix();
        let mismatch = |why| PayloadError::FixMismatch {
            registered: registered.key(),
            why,
        };
        let fix = match (fix, registered) {
            (None, FixKind::None { why }) => Fix::None {
                why: why.to_owned(),
            },
            (None, other) => return Err(PayloadError::FixNeedsRoute { kind: other.key() }),
            (Some(Fix::None { why }), FixKind::None { why: host }) => {
                if why != host {
                    return Err(mismatch(
                        "the host remedy's text differs from the registry's",
                    ));
                }
                Fix::None { why }
            }
            (Some(Fix::None { .. }), _) => {
                return Err(mismatch("Fix::None is only for a registered host remedy"));
            }
            (
                Some(Fix::HumanAct { act, role }),
                FixKind::HumanAct {
                    act: registered_act,
                },
            ) => {
                if act != registered_act {
                    return Err(mismatch("the human act differs from the registered act"));
                }
                Fix::HumanAct { act, role }
            }
            (Some(Fix::HumanAct { .. }), _) => {
                return Err(mismatch("the registry names no human act for this refusal"));
            }
            (Some(Fix::Verb(_)), FixKind::None { .. } | FixKind::HumanAct { .. }) => {
                return Err(mismatch(
                    "the registered remedy is a host remedy or a human act, not a verb",
                ));
            }
            (Some(fix @ Fix::Verb(_)), _) => fix,
        };
        Self::new(PayloadParts {
            code: refusal.code(),
            key: refusal.key().to_owned(),
            subcase: refusal.subcase().map(SubcaseKey::new).transpose()?,
            exit: refusal.exit().value(),
            what: refusal.what().to_owned(),
            fix,
            alternatives,
            next_actions,
        })
    }

    pub const fn code(&self) -> RefusalCode {
        self.code
    }
    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn subcase(&self) -> Option<&str> {
        self.subcase.as_ref().map(SubcaseKey::as_str)
    }
    pub fn subcase_key(&self) -> Option<&SubcaseKey> {
        self.subcase.as_ref()
    }
    pub const fn exit(&self) -> ExitCode {
        self.exit
    }
    pub fn what(&self) -> &str {
        &self.what
    }
    pub fn fix(&self) -> &Fix {
        &self.fix
    }
    pub fn alternatives(&self) -> &[NextAction] {
        &self.alternatives
    }
    pub fn next_actions(&self) -> &[NextAction] {
        &self.next_actions
    }
    pub fn registry_row(&self) -> &RegistryRef {
        &self.registry_row
    }

    /// Resolve the payload against a catalogue: the code has an emittable row, the key is the row's, the subcase
    /// is registered under it, and the exit is the subcase's override or the row's.
    pub fn check_registered(&self, catalogue: &RefusalCatalogue) -> Result<(), PayloadError> {
        let code = self.code.value();
        let row = catalogue.emittable_row(self.code)?;
        if self.key != row.key {
            return Err(PayloadError::RowMismatch {
                field: "key",
                payload: self.key.clone(),
                expected: row.key.to_owned(),
            });
        }
        let exit = match &self.subcase {
            None => row.exit,
            Some(key) => {
                let sub = row
                    .subcases
                    .iter()
                    .find(|s| s.key == key.as_str())
                    .ok_or_else(|| {
                        RegistryError::at(
                            RegistryErrorKind::UnknownSubcase,
                            code,
                            "subcase is not registered under this code",
                        )
                    })?;
                sub.exit.unwrap_or(row.exit)
            }
        };
        if self.exit.value() != exit {
            return Err(PayloadError::RowMismatch {
                field: "exit",
                payload: self.exit.value().to_string(),
                expected: exit.to_string(),
            });
        }
        Ok(())
    }

    /// The JSON form, in this order: `code`, `key`, `subcase` (only when present), `exit`, `what`, `fix`,
    /// `alternatives` (always, possibly `[]`), and `next_actions` (only when non-empty). `registry_row` is derived,
    /// so it is not rendered.
    pub fn to_value(&self) -> JsonValue {
        let s = |v: &str| JsonValue::String(v.to_owned());
        let mut members = vec![
            ("code".to_owned(), s(&self.code.to_string())),
            ("key".to_owned(), s(&self.key)),
        ];
        if let Some(subcase) = &self.subcase {
            members.push(("subcase".to_owned(), s(subcase.as_str())));
        }
        members.push((
            "exit".to_owned(),
            JsonValue::Number(self.exit.value().to_string()),
        ));
        members.push(("what".to_owned(), s(&self.what)));
        members.push(("fix".to_owned(), self.fix.to_value()));
        members.push((
            "alternatives".to_owned(),
            JsonValue::Array(self.alternatives.iter().map(NextAction::to_value).collect()),
        ));
        if !self.next_actions.is_empty() {
            members.push((
                "next_actions".to_owned(),
                JsonValue::Array(self.next_actions.iter().map(NextAction::to_value).collect()),
            ));
        }
        JsonValue::Object(members)
    }

    pub fn to_json(&self) -> String {
        self.to_value().render()
    }

    /// Parse the JSON form. Members may come in any order; `subcase`, `alternatives`, `next_actions` and
    /// `registry_row` are optional, a `null` subcase is refused (an absent subcase is absent), and a present
    /// `registry_row` must agree with `code` and `subcase`.
    pub fn from_value(v: &JsonValue) -> Result<Self, PayloadError> {
        let m = Members::of(v, "payload", &PAYLOAD_MEMBERS)?;
        let code = RefusalCode::from_str(m.str("code")?)?;
        let subcase = match m.opt("subcase") {
            None => None,
            Some(JsonValue::String(s)) => Some(SubcaseKey::new(s)?),
            Some(_) => {
                return Err(PayloadError::Invalid {
                    field: "subcase",
                    why: "must be a JSON string, or absent when there is none",
                });
            }
        };
        let exit = match m.req("exit")? {
            JsonValue::Number(n)
                if !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()) =>
            {
                n.parse::<u8>().map_err(|_| PayloadError::Invalid {
                    field: "exit",
                    why: "must be an exit code",
                })?
            }
            _ => {
                return Err(PayloadError::Invalid {
                    field: "exit",
                    why: "must be a JSON integer",
                });
            }
        };
        let payload = Self::new(PayloadParts {
            code,
            key: m.str("key")?.to_owned(),
            subcase,
            exit,
            what: m.str("what")?.to_owned(),
            fix: Fix::from_value(m.req("fix")?)?,
            alternatives: m.actions("alternatives")?,
            next_actions: m.actions("next_actions")?,
        })?;
        if let Some(row) = m.opt("registry_row") {
            let text = row.as_str().ok_or(PayloadError::Invalid {
                field: "registry_row",
                why: "must be a JSON string",
            })?;
            let stated = RegistryRef::from_str(text)?;
            if stated != payload.registry_row {
                return Err(PayloadError::RowMismatch {
                    field: "registry_row",
                    payload: stated.to_string(),
                    expected: payload.registry_row.to_string(),
                });
            }
        }
        Ok(payload)
    }

    pub fn from_json(text: &str) -> Result<Self, PayloadError> {
        Self::from_value(&JsonValue::parse(text)?)
    }
}

impl CanonicalRecord for RefusalPayload {
    type Error = PayloadError;
    const SCHEMA: &'static str = "forl.refusal_payload.v1";

    /// A version byte, then the compact JSON form, which is unique for a payload.
    fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(&[1]);
        e.field(self.to_json().as_bytes());
        e.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let mut d = Decoder::new(Self::SCHEMA, bytes);
        if d.fixed::<1>().map_err(PayloadError::Codec)? != [1] {
            return Err(PayloadError::Codec(
                d.error(DecodeErrorKind::UnknownVersion),
            ));
        }
        let json = d.text().map_err(PayloadError::Codec)?;
        let noncanonical = d.error(DecodeErrorKind::InvalidValue);
        d.finish().map_err(PayloadError::Codec)?;
        let payload = Self::from_json(json)?;
        if payload.to_json() != json {
            return Err(PayloadError::Codec(noncanonical));
        }
        Ok(payload)
    }
}
