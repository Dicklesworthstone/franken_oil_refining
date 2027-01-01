//! INV-WAR-19 (§44.11, BD-158.3): what has to reach its owner reaches them, however much else asks for attention.
//!
//! A stop-work, a revocation, an expiry or a statutory deadline is an [`ObligationItem`] in the [`ObligationQueue`].
//!
//! - **Never ranked.** Items stand by deadline and then by name. An item has no field for a value, so nothing goes before it for its worth.
//! - **Three states.** *Admitted*: its record is durable. *Shown*: its owner can see it, whatever the wake budget. *Acknowledged*: the answer is
//!   durable as well. Only the last one discharges an item.
//! - **Deadlines.** An item without an answer goes to the on-call role at its deadline, and at once if nobody holds the owner's role.
//! - **Overflow holds the work, never the items.** A scope declares how many open items it bears. Above that every new move there is refused (411
//!   `obligation_queue_overflow`), and the decision classes that the items name fall back. A scope that declared nothing bears none. An item is
//!   admitted all the same.
//! - **One way in.** The queue changes only by [`ObligationRecord`]s that the host has made durable, each with its place in the log. Whoever starts
//!   again after a crash applies the same records and has the same queue. This crate writes nothing itself.
//!
//! An item of a simulated season and one of the real site do not mix:
//!
//! ```compile_fail,E0308
//! use forl_types::{SimTimeNs, UtcInstant};
//! fn mix(item: &mut forl_warrant::ObligationItem<SimTimeNs>, when: UtcInstant) {
//!     item.deadline = when;
//! }
//! ```
//!
//! On its own axis the same line compiles:
//!
//! ```
//! use forl_types::UtcInstant;
//! fn set(item: &mut forl_warrant::ObligationItem<UtcInstant>, when: UtcInstant) {
//!     item.deadline = when;
//! }
//! ```

use forl_types::{
    AxisInstant, DecodeError, Decoder, Digest32, Encoder, KeyToken, Refusal, SeatId, SeatScope,
    SimTimeNs, SiteUid, UtcInstant,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The subcase of 411 for a move in a scope with too many open obligations.
pub const OBLIGATION_OVERFLOW: &str = "obligation_queue_overflow";
const RECORD: &str = "forl.warrant.obligation-record.v1";

/// A time axis as the records name it.
pub trait ObligationAxis: AxisInstant {
    const AXIS: &'static str;
    fn to_record(self) -> i64;
    fn from_record(ns: i64) -> Self;
}

impl ObligationAxis for SimTimeNs {
    const AXIS: &'static str = "sim";
    fn to_record(self) -> i64 {
        self.0
    }
    fn from_record(ns: i64) -> Self {
        Self(ns)
    }
}

impl ObligationAxis for UtcInstant {
    const AXIS: &'static str = "utc";
    fn to_record(self) -> i64 {
        self.0
    }
    fn from_record(ns: i64) -> Self {
        Self(ns)
    }
}

macro_rules! text {
    ($(#[$doc:meta])* $name:ident, $parse:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub struct $name(String);

        impl $name {
            pub fn parse(text: &str) -> Option<Self> {
                let fits: fn(&str) -> bool = $parse;
                fits(text).then(|| Self(text.to_owned()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

fn token(text: &str) -> bool {
    KeyToken::parse(text).is_ok()
}

fn line(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= 512 && !text.chars().any(char::is_control)
}

text!(
    /// The name of one obligation. It never comes back for another one.
    ObligationId,
    token
);
text!(
    /// The fallback that a registry declares for a decision class in a scope.
    SafeFallbackRef,
    token
);
text!(
    /// Where the owner finds what they have to deal with: one line that a command takes.
    Cursor,
    line
);
text!(
    /// The provision that sets a deadline, as it is cited.
    StatuteRef,
    line
);

/// Who has to answer: a seat in a season, a role at the real site.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OwnerRef {
    Seat(SeatId),
    Role(KeyToken),
}

impl fmt::Display for OwnerRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Seat(seat) => write!(f, "seat {seat}"),
            Self::Role(role) => write!(f, "role {role}"),
        }
    }
}

/// What has happened. None of these competes with an economic card.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObligationKind {
    StopWork,
    GrantRevoked,
    PolicyRevoked,
    DeploymentSuperseded,
    WitnessExpired,
    OrderExpiring,
    OrderExpired,
    OrderFallbackFired { infeasible: bool },
    CardInvalidated,
    ObligationDue(StatuteRef),
}

impl ObligationKind {
    /// The name in a record, and what the kind says beside it.
    fn told(&self) -> (&'static str, &str) {
        match self {
            Self::StopWork => ("stop_work", ""),
            Self::GrantRevoked => ("grant_revoked", ""),
            Self::PolicyRevoked => ("policy_revoked", ""),
            Self::DeploymentSuperseded => ("deployment_superseded", ""),
            Self::WitnessExpired => ("witness_expired", ""),
            Self::OrderExpiring => ("order_expiring", ""),
            Self::OrderExpired => ("order_expired", ""),
            Self::OrderFallbackFired { infeasible: false } => ("order_fallback_fired", ""),
            Self::OrderFallbackFired { infeasible: true } => ("order_fallback_fired", "infeasible"),
            Self::CardInvalidated => ("card_invalidated", ""),
            Self::ObligationDue(statute) => ("obligation_due", statute.as_str()),
        }
    }

    fn of(name: &str, more: &str) -> Option<Self> {
        Some(match (name, more) {
            ("stop_work", "") => Self::StopWork,
            ("grant_revoked", "") => Self::GrantRevoked,
            ("policy_revoked", "") => Self::PolicyRevoked,
            ("deployment_superseded", "") => Self::DeploymentSuperseded,
            ("witness_expired", "") => Self::WitnessExpired,
            ("order_expiring", "") => Self::OrderExpiring,
            ("order_expired", "") => Self::OrderExpired,
            ("order_fallback_fired", "") => Self::OrderFallbackFired { infeasible: false },
            ("order_fallback_fired", "infeasible") => Self::OrderFallbackFired { infeasible: true },
            ("card_invalidated", "") => Self::CardInvalidated,
            ("obligation_due", statute) => Self::ObligationDue(StatuteRef::parse(statute)?),
            _ => return None,
        })
    }

    pub fn name(&self) -> &'static str {
        self.told().0
    }
}

/// Who gets an item that its owner has not answered.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EscalationRule {
    pub on_call: OwnerRef,
}

/// The decision classes that fall back while the scope has too many open items. None named: every class that the scope has a fallback for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConstrainRule {
    pub classes: BTreeSet<String>,
}

/// The durable record that holds the answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AckRef {
    /// Its place in the log.
    pub seq: u64,
    pub record: Digest32,
}

/// Something that its owner has to deal with by a deadline (§44.11). It has no value, and so no rank.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObligationItem<T: AxisInstant> {
    pub id: ObligationId,
    pub kind: ObligationKind,
    pub scope: SeatScope,
    pub owner: OwnerRef,
    pub deadline: T,
    pub cursor: Cursor,
    pub escalation: EscalationRule,
    pub on_overflow: ConstrainRule,
    /// The queue fills this in. An item that comes with an answer is refused.
    pub acked: Option<AckRef>,
}

/// Why an item went to the on-call role.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Escalation {
    Deadline,
    /// Nobody held the owner's role.
    Vacant,
}

/// The answer to one item. [`ObligationQueue::answer`] prepares it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Acknowledgment<T: AxisInstant> {
    pub item: ObligationId,
    /// [`ObligationRecord::digest`] of the admission: what the answer was given to.
    pub content: Digest32,
    pub by: OwnerRef,
    /// How the item came to the on-call role. None if the owner answers.
    pub after: Option<Escalation>,
    pub at: T,
}

/// What a host appends to its log. Nothing else changes a queue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObligationRecord<T: AxisInstant> {
    Admitted(ObligationItem<T>),
    Acknowledged(Acknowledgment<T>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecordError {
    Encoding(DecodeError),
    /// A field that the encoder never writes like that.
    Field(&'static str),
}

impl From<DecodeError> for RecordError {
    fn from(error: DecodeError) -> Self {
        Self::Encoding(error)
    }
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encoding(error) => write!(f, "{error:?}"),
            Self::Field(name) => write!(f, "the field `{name}` is none of an obligation record"),
        }
    }
}

impl std::error::Error for RecordError {}

fn encode_scope(out: &mut Encoder, scope: &SeatScope) {
    let (place, site) = match scope {
        SeatScope::Site(site) => ("site", site.as_str()),
        SeatScope::Company => ("company", ""),
    };
    out.field(place.as_bytes());
    out.field(site.as_bytes());
}

fn encode_owner(out: &mut Encoder, owner: &OwnerRef) {
    let (kind, name) = match owner {
        OwnerRef::Seat(seat) => ("seat", seat.as_str()),
        OwnerRef::Role(role) => ("role", role.as_str()),
    };
    out.field(kind.as_bytes());
    out.field(name.as_bytes());
}

fn word<'a>(fields: &mut Decoder<'a>, name: &'static str) -> Result<&'a str, RecordError> {
    std::str::from_utf8(fields.field()?).map_err(|_| RecordError::Field(name))
}

fn parsed<V>(
    fields: &mut Decoder<'_>,
    name: &'static str,
    parse: impl FnOnce(&str) -> Option<V>,
) -> Result<V, RecordError> {
    parse(word(fields, name)?).ok_or(RecordError::Field(name))
}

fn decode_owner(fields: &mut Decoder<'_>, name: &'static str) -> Result<OwnerRef, RecordError> {
    let owner = match (word(fields, name)?, word(fields, name)?) {
        ("seat", seat) => SeatId::parse(seat).ok().map(OwnerRef::Seat),
        ("role", role) => KeyToken::parse(role).ok().map(OwnerRef::Role),
        _ => None,
    };
    owner.ok_or(RecordError::Field(name))
}

impl<T: ObligationAxis> ObligationRecord<T> {
    /// The one sequence of bytes for this record. An admission says nothing of an answer.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(T::AXIS.as_bytes());
        match self {
            Self::Admitted(item) => {
                // No `..` in this pattern: whoever adds a field has to say here whether it is kept.
                let ObligationItem {
                    id,
                    kind,
                    scope,
                    owner,
                    deadline,
                    cursor,
                    escalation: EscalationRule { on_call },
                    on_overflow: ConstrainRule { classes },
                    acked: _,
                } = item;
                let (name, more) = kind.told();
                out.field(b"admitted");
                for text in [id.as_str(), name, more] {
                    out.field(text.as_bytes());
                }
                encode_scope(&mut out, scope);
                encode_owner(&mut out, owner);
                out.field(&deadline.to_record().to_le_bytes());
                out.field(cursor.as_str().as_bytes());
                encode_owner(&mut out, on_call);
                out.field(&(classes.len() as u64).to_le_bytes());
                for class in classes {
                    out.field(class.as_bytes());
                }
            }
            Self::Acknowledged(answer) => {
                let Acknowledgment {
                    item,
                    content,
                    by,
                    after,
                    at,
                } = answer;
                out.field(b"acknowledged");
                out.field(item.as_str().as_bytes());
                out.field(content.as_bytes());
                encode_owner(&mut out, by);
                out.field(match after {
                    None => b"",
                    Some(Escalation::Deadline) => b"deadline",
                    Some(Escalation::Vacant) => b"vacant",
                });
                out.field(&at.to_record().to_le_bytes());
            }
        }
        out.into_bytes()
    }

    /// The record with these bytes, if the encoder writes exactly these for it.
    pub fn decode(bytes: &[u8]) -> Result<Self, RecordError> {
        let mut fields = Decoder::new(RECORD, bytes);
        if word(&mut fields, "axis")? != T::AXIS {
            return Err(RecordError::Field("axis"));
        }
        let record = match word(&mut fields, "record")? {
            "admitted" => {
                let id = parsed(&mut fields, "id", ObligationId::parse)?;
                let name = word(&mut fields, "kind")?;
                let kind = parsed(&mut fields, "kind", |more| ObligationKind::of(name, more))?;
                let scope = match (word(&mut fields, "scope")?, word(&mut fields, "scope")?) {
                    ("company", "") => Some(SeatScope::Company),
                    ("site", site) => SiteUid::parse(site).ok().map(SeatScope::Site),
                    _ => None,
                };
                let scope = scope.ok_or(RecordError::Field("scope"))?;
                let owner = decode_owner(&mut fields, "owner")?;
                let deadline = T::from_record(i64::from_le_bytes(fields.fixed()?));
                let cursor = parsed(&mut fields, "cursor", Cursor::parse)?;
                let on_call = decode_owner(&mut fields, "on_call")?;
                let mut classes = BTreeSet::new();
                for _ in 0..u64::from_le_bytes(fields.fixed()?) {
                    classes.insert(word(&mut fields, "classes")?.to_owned());
                }
                Self::Admitted(ObligationItem {
                    id,
                    kind,
                    scope,
                    owner,
                    deadline,
                    cursor,
                    escalation: EscalationRule { on_call },
                    on_overflow: ConstrainRule { classes },
                    acked: None,
                })
            }
            "acknowledged" => Self::Acknowledged(Acknowledgment {
                item: parsed(&mut fields, "item", ObligationId::parse)?,
                content: Digest32::from_bytes(fields.fixed()?),
                by: decode_owner(&mut fields, "by")?,
                after: parsed(&mut fields, "after", |after| match after {
                    "" => Some(None),
                    "deadline" => Some(Some(Escalation::Deadline)),
                    "vacant" => Some(Some(Escalation::Vacant)),
                    _ => None,
                })?,
                at: T::from_record(i64::from_le_bytes(fields.fixed()?)),
            }),
            _ => return Err(RecordError::Field("record")),
        };
        fields.finish()?;
        // A class that stood there twice or out of order reads the same and is another sequence of bytes.
        if record.encode() != bytes {
            return Err(RecordError::Field("classes"));
        }
        Ok(record)
    }

    pub fn digest(&self) -> Digest32 {
        Digest32::of(RECORD, &self.encode())
    }
}

/// What a scope declares before it gets its first item.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScopeRule {
    /// How many open items it bears. In a season this is the seat's attention budget.
    pub bound: usize,
    /// Each decision class with what it falls back to.
    pub fallbacks: BTreeMap<String, SafeFallbackRef>,
}

/// What the host has to do now.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueueEffect {
    /// Put the item before its owner, whatever the wake budget.
    Show { item: ObligationId, to: OwnerRef },
    /// Put it before the on-call role as well.
    Escalate {
        item: ObligationId,
        to: OwnerRef,
        why: Escalation,
    },
    /// The class falls back. Without a declared fallback it stands still.
    Constrain {
        scope: SeatScope,
        class: String,
        fallback: Option<SafeFallbackRef>,
    },
    /// The class may follow its policy again.
    Release { scope: SeatScope, class: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObligationState<T> {
    /// Its record is durable. Nobody has seen it yet.
    Admitted,
    /// Its owner can see it. It is as open as before.
    Shown { since: T },
    /// The answer is durable.
    Acknowledged(AckRef),
}

/// Why a record or a time does not fit the queue, which is then as it was.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueueError {
    /// The log goes forward only.
    OutOfOrder {
        last: u64,
        seq: u64,
    },
    TimeRunsBack,
    /// The name belongs to another item.
    NameTaken(ObligationId),
    /// An item was to be admitted with its answer.
    Answered(ObligationId),
    Unknown(ObligationId),
    /// The answer was given to something else of that name.
    OtherContent(ObligationId),
    /// Neither its owner nor, once it has gone there, the on-call role.
    NotTheirs(ObligationId, OwnerRef),
    DeclaredTwice(SeatScope),
}

impl fmt::Display for QueueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfOrder { last, seq } => {
                write!(f, "record {seq} comes after record {last}")
            }
            Self::TimeRunsBack => f.write_str("the time lies before the last one"),
            Self::NameTaken(id) => write!(f, "another obligation is called `{id}`"),
            Self::Answered(id) => write!(f, "`{id}` came with an answer"),
            Self::Unknown(id) => write!(f, "there is no obligation `{id}`"),
            Self::OtherContent(id) => {
                write!(f, "the answer is to another content than that of `{id}`")
            }
            Self::NotTheirs(id, who) => write!(f, "`{id}` is not for the {who} to answer"),
            Self::DeclaredTwice(scope) => write!(f, "{scope:?} is declared twice"),
        }
    }
}

impl std::error::Error for QueueError {}

/// None is the company.
type Place = Option<SiteUid>;

fn place(scope: &SeatScope) -> Place {
    match scope {
        SeatScope::Site(site) => Some(site.clone()),
        SeatScope::Company => None,
    }
}

fn scope(place: &Place) -> SeatScope {
    place.clone().map_or(SeatScope::Company, SeatScope::Site)
}

/// The company holds every site, and one site never holds another.
fn overlap(one: &SeatScope, other: &SeatScope) -> bool {
    one == other || [one, other].contains(&&SeatScope::Company)
}

/// The subcase of 411 if one of these scopes overlaps with one that overflows.
pub(crate) fn overflow_at(
    overflowing: &[SeatScope],
    scopes: [&SeatScope; 2],
) -> Option<&'static str> {
    let reached = |over| scopes.iter().any(|scope| overlap(over, scope));
    overflowing
        .iter()
        .any(reached)
        .then_some(OBLIGATION_OVERFLOW)
}

#[derive(Clone, Debug)]
struct Entry<T: AxisInstant> {
    item: ObligationItem<T>,
    content: Digest32,
    shown: Option<T>,
    escalated: Option<Escalation>,
}

/// The open items of a scope, counted.
#[derive(Clone, Debug, Default)]
struct Load {
    open: usize,
    /// Of these, the ones that name no class and mean them all.
    for_all: usize,
    classes: BTreeMap<String, usize>,
}

/// An open item's place in the queue.
pub type QueuePlace<T> = (T, ObligationId);

/// The obligations of a season or a site (§44.11). Open items stand by deadline and then by name.
#[derive(Clone, Debug)]
pub struct ObligationQueue<T: AxisInstant> {
    rules: BTreeMap<Place, ScopeRule>,
    vacant: BTreeSet<OwnerRef>,
    open: BTreeMap<QueuePlace<T>, Entry<T>>,
    /// Where an open item stands.
    due: BTreeMap<ObligationId, T>,
    done: BTreeMap<ObligationId, Entry<T>>,
    load: BTreeMap<Place, Load>,
    now: Option<T>,
    last: Option<u64>,
}

impl<T: ObligationAxis> ObligationQueue<T> {
    pub fn new(
        rules: impl IntoIterator<Item = (SeatScope, ScopeRule)>,
    ) -> Result<Self, QueueError> {
        let mut declared = BTreeMap::new();
        for (scope, rule) in rules {
            if declared.insert(place(&scope), rule).is_some() {
                return Err(QueueError::DeclaredTwice(scope));
            }
        }
        Ok(Self {
            rules: declared,
            vacant: BTreeSet::new(),
            open: BTreeMap::new(),
            due: BTreeMap::new(),
            done: BTreeMap::new(),
            load: BTreeMap::new(),
            now: None,
            last: None,
        })
    }

    /// Takes a record that is durable, at its place in the log. The same admission or a second answer to an item changes nothing.
    pub fn apply(
        &mut self,
        seq: u64,
        record: &ObligationRecord<T>,
    ) -> Result<Vec<QueueEffect>, QueueError> {
        if let Some(last) = self.last.filter(|last| *last >= seq) {
            return Err(QueueError::OutOfOrder { last, seq });
        }
        let effects = match record {
            ObligationRecord::Admitted(item) => self.admit(item, record.digest())?,
            ObligationRecord::Acknowledged(answer) => {
                let record = record.digest();
                self.discharge(answer, AckRef { seq, record })?
            }
        };
        self.last = Some(seq);
        Ok(effects)
    }

    fn admit(
        &mut self,
        item: &ObligationItem<T>,
        content: Digest32,
    ) -> Result<Vec<QueueEffect>, QueueError> {
        if item.acked.is_some() {
            return Err(QueueError::Answered(item.id.clone()));
        }
        if let Some(known) = self.entry(&item.id) {
            return match known.content == content {
                true => Ok(Vec::new()),
                false => Err(QueueError::NameTaken(item.id.clone())),
            };
        }
        let (at, id) = (place(&item.scope), item.id.clone());
        let before = self.constrained(&at);
        let load = self.load.entry(at.clone()).or_default();
        load.open += 1;
        load.for_all += usize::from(item.on_overflow.classes.is_empty());
        for class in &item.on_overflow.classes {
            *load.classes.entry(class.clone()).or_default() += 1;
        }
        let mut entry = Entry {
            item: item.clone(),
            content,
            shown: None,
            escalated: None,
        };
        let mut effects = vec![QueueEffect::Show {
            item: id.clone(),
            to: item.owner.clone(),
        }];
        let late = self.now.is_some_and(|now| now >= item.deadline);
        if self.vacant.contains(&item.owner) {
            effects.push(escalate(&mut entry, Escalation::Vacant));
        } else if late {
            effects.push(escalate(&mut entry, Escalation::Deadline));
        }
        self.due.insert(id.clone(), item.deadline);
        self.open.insert((item.deadline, id), entry);
        effects.extend(self.changed(&at, &before));
        Ok(effects)
    }

    fn discharge(
        &mut self,
        answer: &Acknowledgment<T>,
        ack: AckRef,
    ) -> Result<Vec<QueueEffect>, QueueError> {
        let id = &answer.item;
        let known = self
            .entry(id)
            .ok_or_else(|| QueueError::Unknown(id.clone()))?;
        if known.content != answer.content {
            return Err(QueueError::OtherContent(id.clone()));
        }
        let item = &known.item;
        // Whether the role was vacant stands nowhere but in the answer, and a replay has to come to the same queue.
        let theirs = match answer.after {
            None => answer.by == item.owner,
            Some(Escalation::Vacant) => answer.by == item.escalation.on_call,
            Some(Escalation::Deadline) => {
                answer.by == item.escalation.on_call && answer.at >= item.deadline
            }
        };
        if !theirs {
            return Err(QueueError::NotTheirs(id.clone(), answer.by.clone()));
        }
        let Some(due) = self.due.remove(id) else {
            return Ok(Vec::new());
        };
        let mut entry = self
            .open
            .remove(&(due, id.clone()))
            .expect("an item that is due is open");
        let at = place(&entry.item.scope);
        let before = self.constrained(&at);
        let load = self
            .load
            .get_mut(&at)
            .expect("an open item has been counted");
        load.open -= 1;
        load.for_all -= usize::from(entry.item.on_overflow.classes.is_empty());
        for class in &entry.item.on_overflow.classes {
            let count = load
                .classes
                .get_mut(class)
                .expect("its class has been counted");
            *count -= 1;
            if *count == 0 {
                load.classes.remove(class);
            }
        }
        entry.item.acked = Some(ack);
        self.done.insert(id.clone(), entry);
        Ok(self.changed(&at, &before))
    }

    /// The answer as a record. Once the host has appended it and synced the log, it goes into [`Self::apply`]; until then the item is open.
    pub fn answer(
        &self,
        id: &ObligationId,
        by: &OwnerRef,
        at: T,
    ) -> Result<ObligationRecord<T>, QueueError> {
        let known = self
            .entry(id)
            .ok_or_else(|| QueueError::Unknown(id.clone()))?;
        let after = match known.escalated {
            _ if *by == known.item.owner => None,
            Some(why) if *by == known.item.escalation.on_call => Some(why),
            _ => return Err(QueueError::NotTheirs(id.clone(), by.clone())),
        };
        Ok(ObligationRecord::Acknowledged(Acknowledgment {
            item: id.clone(),
            content: known.content,
            by: by.clone(),
            after,
            at,
        }))
    }

    /// The host has put the item before its owner. This is not durable: after a crash it is shown again.
    pub fn shown(&mut self, id: &ObligationId, at: T) -> Result<(), QueueError> {
        let Some(due) = self.due.get(id) else {
            return match self.done.contains_key(id) {
                true => Ok(()),
                false => Err(QueueError::Unknown(id.clone())),
            };
        };
        let entry = self.open.get_mut(&(*due, id.clone()));
        let entry = entry.expect("an item that is due is open");
        entry.shown.get_or_insert(at);
        Ok(())
    }

    /// It is `now`. Every open item whose deadline has come goes to its on-call role, once.
    pub fn tick(&mut self, now: T) -> Result<Vec<QueueEffect>, QueueError> {
        if self.now.is_some_and(|before| before > now) {
            return Err(QueueError::TimeRunsBack);
        }
        self.now = Some(now);
        let due = self
            .open
            .iter_mut()
            .take_while(|((deadline, _), _)| *deadline <= now);
        Ok(due
            .filter(|(_, entry)| entry.escalated.is_none())
            .map(|(_, entry)| escalate(entry, Escalation::Deadline))
            .collect())
    }

    /// Nobody holds this role or seat any more. What waits for it goes to the on-call role at once.
    pub fn vacate(&mut self, owner: &OwnerRef) -> Vec<QueueEffect> {
        self.vacant.insert(owner.clone());
        self.open
            .values_mut()
            .filter(|entry| entry.item.owner == *owner && entry.escalated.is_none())
            .map(|entry| escalate(entry, Escalation::Vacant))
            .collect()
    }

    /// Somebody holds it again. What has gone to the on-call role stays there as well.
    pub fn fill(&mut self, owner: &OwnerRef) {
        self.vacant.remove(owner);
    }

    /// The queue that a log leaves behind, and what its host has to do first: show every open item, and hold back what is constrained. The next
    /// [`Self::tick`] gives each late item to its on-call role again.
    pub fn replay<'a>(
        rules: impl IntoIterator<Item = (SeatScope, ScopeRule)>,
        records: impl IntoIterator<Item = (u64, &'a ObligationRecord<T>)>,
    ) -> Result<(Self, Vec<QueueEffect>), QueueError>
    where
        T: 'a,
    {
        let mut queue = Self::new(rules)?;
        for (seq, record) in records {
            queue.apply(seq, record)?;
        }
        let show = queue.open.values().map(|entry| QueueEffect::Show {
            item: entry.item.id.clone(),
            to: entry.item.owner.clone(),
        });
        let mut effects: Vec<_> = show.collect();
        for at in queue.load.keys() {
            effects.extend(queue.changed(at, &BTreeSet::new()));
        }
        Ok((queue, effects))
    }

    fn entry(&self, id: &ObligationId) -> Option<&Entry<T>> {
        match self.due.get(id) {
            Some(due) => self.open.get(&(*due, id.clone())),
            None => self.done.get(id),
        }
    }

    pub fn item(&self, id: &ObligationId) -> Option<&ObligationItem<T>> {
        self.entry(id).map(|entry| &entry.item)
    }

    pub fn state(&self, id: &ObligationId) -> Option<ObligationState<T>> {
        let entry = self.entry(id)?;
        Some(match (entry.item.acked, entry.shown) {
            (Some(ack), _) => ObligationState::Acknowledged(ack),
            (None, Some(since)) => ObligationState::Shown { since },
            (None, None) => ObligationState::Admitted,
        })
    }

    /// Whether the item went to the on-call role, and why.
    pub fn escalated(&self, id: &ObligationId) -> Option<Escalation> {
        self.entry(id)?.escalated
    }

    /// Every open item, the most urgent first.
    pub fn open(&self) -> impl ExactSizeIterator<Item = &ObligationItem<T>> {
        self.open.values().map(|entry| &entry.item)
    }

    /// At most `most` open items from `from` on, and the place of the next one. A page that leaves something out says where it goes on.
    pub fn page(
        &self,
        from: Option<&QueuePlace<T>>,
        most: usize,
    ) -> (Vec<&ObligationItem<T>>, Option<QueuePlace<T>>) {
        use std::ops::Bound::{Included, Unbounded};
        let mut rest = self
            .open
            .range((from.map_or(Unbounded, Included), Unbounded));
        let page = rest.by_ref().take(most).map(|(_, entry)| &entry.item);
        let page = page.collect();
        (page, rest.next().map(|(place, _)| place.clone()))
    }

    fn overflows(&self, at: &Place) -> bool {
        let open = self.load.get(at).map_or(0, |load| load.open);
        open > self.rules.get(at).map_or(0, |rule| rule.bound)
    }

    /// The scopes that have more open items than they bear. `StopWorkState::overflowing` takes them, and then `check()` refuses what is new there.
    pub fn overflowing(&self) -> Vec<SeatScope> {
        let over = self.load.keys().filter(|at| self.overflows(at));
        over.map(scope).collect()
    }

    /// May a new ordinary move start in this scope? Every exit that does not go through `check()` asks here.
    ///
    /// # Errors
    ///
    /// 411 `obligation_queue_overflow` if the scope has too many open items, or the company or one of its sites that it overlaps with.
    pub fn admits_move(&self, scope: &SeatScope) -> Result<(), Refusal> {
        let Some(over) = self.overflowing().into_iter().find(|o| overlap(o, scope)) else {
            return Ok(());
        };
        let at = place(&over);
        let open = self.load[&at].open;
        let bears = match self.rules.get(&at) {
            Some(rule) => format!("bears {}", rule.bound),
            None => "declares no bound, which is none".to_owned(),
        };
        let detail = format!("{over:?} has {open} open obligations and {bears}");
        let refusal = Refusal::new(411, Some(OBLIGATION_OVERFLOW), "forl-warrant", detail);
        Err(refusal.expect("411 obligation_queue_overflow is registered for forl-warrant"))
    }

    /// The classes that fall back in a scope now.
    fn constrained(&self, at: &Place) -> BTreeSet<String> {
        let Some(load) = self.load.get(at).filter(|_| self.overflows(at)) else {
            return BTreeSet::new();
        };
        let mut classes: BTreeSet<_> = load.classes.keys().cloned().collect();
        if let Some(rule) = self.rules.get(at).filter(|_| load.for_all > 0) {
            classes.extend(rule.fallbacks.keys().cloned());
        }
        classes
    }

    fn changed(&self, at: &Place, before: &BTreeSet<String>) -> Vec<QueueEffect> {
        let after = self.constrained(at);
        let fallbacks = self.rules.get(at).map(|rule| &rule.fallbacks);
        let constrain = after
            .difference(before)
            .map(|class| QueueEffect::Constrain {
                scope: scope(at),
                class: class.clone(),
                fallback: fallbacks.and_then(|declared| declared.get(class).cloned()),
            });
        let release = before.difference(&after).map(|class| QueueEffect::Release {
            scope: scope(at),
            class: class.clone(),
        });
        constrain.chain(release).collect()
    }
}

fn escalate<T: AxisInstant>(entry: &mut Entry<T>, why: Escalation) -> QueueEffect {
    entry.escalated = Some(why);
    QueueEffect::Escalate {
        item: entry.item.id.clone(),
        to: entry.item.escalation.on_call.clone(),
        why,
    }
}

/// Looks whether a fallback may be applied now: the same current envelope and feasibility check that any move passes (§35.5).
pub trait FallbackCheck {
    /// The digest of the check's receipt, or why the fallback may not be applied.
    fn passes(
        &self,
        scope: &SeatScope,
        class: &str,
        fallback: &SafeFallbackRef,
    ) -> Result<Digest32, String>;
}

/// What a decision class does in a scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Posture {
    /// What its policy says.
    Policy,
    Fallback {
        to: SafeFallbackRef,
        /// The receipt of the check that it passed.
        check: Digest32,
    },
    /// Nothing. The host admits an `OrderFallbackFired { infeasible: true }` if a check refused the fallback.
    Held { why: String },
}

/// The postures of all classes. A class that nothing was said of follows its policy.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Postures {
    held: BTreeMap<(Place, String), Posture>,
}

impl Postures {
    /// Does what the queue says: a constrained class falls back if the fallback passes its check, and stands still otherwise. Gives the new posture
    /// if the effect was for a class.
    pub fn follow(
        &mut self,
        effect: &QueueEffect,
        check: &dyn FallbackCheck,
    ) -> Option<(SeatScope, String, Posture)> {
        let (scope, class, posture) = match effect {
            QueueEffect::Constrain {
                scope,
                class,
                fallback,
            } => {
                let posture = match fallback {
                    None => Posture::Held {
                        why: "no fallback is declared".to_owned(),
                    },
                    Some(to) => match check.passes(scope, class, to) {
                        Ok(check) => Posture::Fallback {
                            to: to.clone(),
                            check,
                        },
                        Err(why) => Posture::Held { why },
                    },
                };
                (scope, class, posture)
            }
            QueueEffect::Release { scope, class } => (scope, class, Posture::Policy),
            QueueEffect::Show { .. } | QueueEffect::Escalate { .. } => return None,
        };
        let key = (place(scope), class.clone());
        match posture {
            Posture::Policy => self.held.remove(&key),
            _ => self.held.insert(key, posture.clone()),
        };
        Some((scope.clone(), class.clone(), posture))
    }

    pub fn of(&self, scope: &SeatScope, class: &str) -> &Posture {
        self.held
            .get(&(place(scope), class.to_owned()))
            .unwrap_or(&Posture::Policy)
    }
}
