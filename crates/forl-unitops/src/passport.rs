//! A limit with its owner, its evidence and the day on which someone last looked (plan §42.4; BD-111).
//!
//! A [`LimitUse`](crate::network::limits::LimitUse) is what a unit met in one interval. A passport is what a plan, a card and a
//! handoff cite, and it outlives the interval.

pub use crate::network::limits::Origin;
use forl_gym_contract::canon::Canon;
use forl_gym_contract::{DualRange, KnowledgeRef, ModelRef, SeatRole};
use forl_qty::{BasisTag, Capacity, Dim, QtyError, Quantity};
use forl_types::{Encoder, PassportId, SimDurationNs, SimTimeNs};

/// The value of a limit with its unit and its basis. It is kept as the bytes that forl-qty writes, because one passport may hold
/// any dimension and a generic type only one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Value(Vec<u8>);

impl Value {
    /// # Errors
    ///
    /// As [`Capacity::decode`].
    pub fn capacity(&self) -> Result<Capacity, QtyError> {
        Capacity::decode(&self.0)
    }
}

impl<D: Dim, B: BasisTag> From<&Quantity<D, B>> for Value {
    fn from(quantity: &Quantity<D, B>) -> Self {
        Self(quantity.encode())
    }
}

/// Barrels a day, which say whether any day is meant or one on which the unit runs, and what stands behind the number.
impl From<&Capacity> for Value {
    fn from(capacity: &Capacity) -> Self {
        Self(capacity.encode())
    }
}

/// The value from one instant until another, such as no sulfur plant during its turnaround.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HorizonSegment {
    pub start: SimTimeNs,
    /// The first instant after it.
    pub end: SimTimeNs,
    pub value: Value,
    pub evidence: KnowledgeRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstraintPassport {
    /// `PP-<site>-<unit>-<name>`.
    pub id: PassportId,
    pub origin: Origin,
    /// The seat that has to keep it true.
    pub owner: SeatRole,
    pub value: Value,
    /// How the value changes ahead. Nothing fills it before M4.
    pub schedule: Option<Vec<HorizonSegment>>,
    /// What last confirmed it.
    pub evidence: KnowledgeRef,
    pub verified_at: SimTimeNs,
    /// How old the confirmation may become.
    pub staleness_budget_ns: SimDurationNs,
    pub consumers: Vec<ModelRef>,
    pub dual: Option<DualRange>,
}

impl ConstraintPassport {
    /// The fields in the order of their bytes.
    pub const FIELDS: [&'static str; 10] = [
        "id",
        "origin",
        "owner",
        "value",
        "schedule",
        "evidence",
        "verified_at",
        "staleness_budget_ns",
        "consumers",
        "dual",
    ];

    /// Is the confirmation older than it may become? One that lies ahead confirms nothing yet.
    #[must_use]
    pub fn is_stale(&self, now: SimTimeNs) -> bool {
        let age = i128::from(now.0) - i128::from(self.verified_at.0);
        !(0..=i128::from(self.staleness_budget_ns.0)).contains(&age)
    }

    /// The value at an instant and what confirms it: of the segment that holds it, or else the passport's own.
    #[must_use]
    pub fn at(&self, now: SimTimeNs) -> (&Value, KnowledgeRef) {
        let segments = self.schedule.iter().flatten();
        let mut holding = segments.filter(|one| (one.start..one.end).contains(&now));
        holding.next().map_or((&self.value, self.evidence), |one| {
            (&one.value, one.evidence)
        })
    }
}

impl Canon for Value {
    fn canon(&self, e: &mut Encoder) {
        e.field(&self.0);
    }
}

impl Canon for Origin {
    fn canon(&self, e: &mut Encoder) {
        e.field(self.as_str().as_bytes());
    }
}

/// A record writes its name, then each field's name and value.
fn record(e: &mut Encoder, name: &str, fields: &[(&str, &dyn Canon)]) {
    let mut inner = Encoder::new();
    inner.field(name.as_bytes());
    for (name, value) in fields {
        inner.field(name.as_bytes());
        value.canon(&mut inner);
    }
    e.field(&inner.into_bytes());
}

impl Canon for HorizonSegment {
    fn canon(&self, e: &mut Encoder) {
        let fields: [(&str, &dyn Canon); 4] = [
            ("start", &self.start),
            ("end", &self.end),
            ("value", &self.value),
            ("evidence", &self.evidence),
        ];
        record(e, "HorizonSegment", &fields);
    }
}

impl Canon for ConstraintPassport {
    fn canon(&self, e: &mut Encoder) {
        let values: [&dyn Canon; 10] = [
            &self.id,
            &self.origin,
            &self.owner,
            &self.value,
            &self.schedule,
            &self.evidence,
            &self.verified_at,
            &self.staleness_budget_ns,
            &self.consumers,
            &self.dual,
        ];
        let fields: Vec<_> = Self::FIELDS.into_iter().zip(values).collect();
        record(e, "ConstraintPassport", &fields);
    }
}
