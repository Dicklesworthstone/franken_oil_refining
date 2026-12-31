//! One encoding for a capacity (plan §50.2, §57.4; EDR C07; BD-043.2).
//!
//! [`CapacityDenominator`] alone says which day is meant. The unit is always the barrel a day, counted in millionths, and
//! there is none for a barrel per stream day. [`DatedCapacityTuple`] is the published form, with a column for each day.

use crate::exact::{Amount, ExactUnit, MicroBblPerDay};
use crate::unit::{PermitRef, QtyError, QtyLaw};
use forl_types::{DecodeErrorKind, Decoder, Encoder, KeyToken, SimTimeNs, UtcInstant};

/// Domain tag of an encoded [`Capacity`] (§62.3).
pub const CAPACITY_DOMAIN: &str = "forl.qty.capacity.v1";

/// Capacity denominator (§57.4): a day on which the unit runs, or any day of the year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CapacityDenominator {
    StreamDay,
    CalendarDay,
}

impl CapacityDenominator {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::StreamDay => "stream_day",
            Self::CalendarDay => "calendar_day",
        }
    }
}

/// Capacity status (§57.4).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CapacityStatus {
    Nameplate,
    Permitted { permit: PermitRef },
    Operable,
    Demonstrated,
}

impl CapacityStatus {
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Nameplate => "nameplate",
            Self::Permitted { .. } => "permitted",
            Self::Operable => "operable",
            Self::Demonstrated => "demonstrated",
        }
    }
}

/// Unit capacity basis (§57.4). `Demonstrated` requires the window in which the unit did it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityBasis {
    per: CapacityDenominator,
    status: CapacityStatus,
    window: Option<(SimTimeNs, SimTimeNs)>,
}

impl CapacityBasis {
    pub fn new(
        per: CapacityDenominator,
        status: CapacityStatus,
        window: Option<(SimTimeNs, SimTimeNs)>,
    ) -> Result<Self, QtyError> {
        if matches!(status, CapacityStatus::Demonstrated) && window.is_none() {
            return Err(QtyError::InvalidDomain {
                field: "CapacityBasis.window",
                detail: "Demonstrated capacity must carry an explicit time window",
            });
        }
        if let Some((start, end)) = window
            && end <= start
        {
            return Err(QtyError::InvalidDomain {
                field: "CapacityBasis.window",
                detail: "window end must be strictly after start",
            });
        }
        Ok(Self {
            per,
            status,
            window,
        })
    }

    #[must_use]
    pub const fn per(&self) -> CapacityDenominator {
        self.per
    }

    #[must_use]
    pub const fn status(&self) -> &CapacityStatus {
        &self.status
    }

    #[must_use]
    pub const fn window(&self) -> Option<(SimTimeNs, SimTimeNs)> {
        self.window
    }
}

/// What a unit can run in a day, and which day and proof stand behind the number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capacity {
    per_day: Amount<MicroBblPerDay>,
    basis: CapacityBasis,
}

impl Capacity {
    pub fn new(per_day: Amount<MicroBblPerDay>, basis: CapacityBasis) -> Result<Self, QtyError> {
        if per_day.value() < 0 {
            return Err(QtyError::InvalidDomain {
                field: "Capacity.per_day",
                detail: "a capacity is not negative",
            });
        }
        Ok(Self { per_day, basis })
    }

    #[must_use]
    pub const fn per_day(&self) -> Amount<MicroBblPerDay> {
        self.per_day
    }

    #[must_use]
    pub const fn basis(&self) -> &CapacityBasis {
        &self.basis
    }

    /// The one canonical C0 encoding (§62.3).
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(CAPACITY_DOMAIN.as_bytes());
        enc.field(&self.per_day.value().to_le_bytes());
        enc.field(MicroBblPerDay::UNIT_NAME.as_bytes());
        enc.field(self.basis.per.name().as_bytes());
        enc.field(self.basis.status.name().as_bytes());
        enc.field(match &self.basis.status {
            CapacityStatus::Permitted { permit } => permit.as_str().as_bytes(),
            _ => b"",
        });
        let window = self.basis.window.map_or(Vec::new(), |(start, end)| {
            [start.0.to_le_bytes(), end.0.to_le_bytes()].concat()
        });
        enc.field(&window);
        enc.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = Decoder::new(CAPACITY_DOMAIN, bytes);
        if d.text()? != CAPACITY_DOMAIN {
            return Err(d.error(DecodeErrorKind::UnknownVersion).into());
        }
        let per_day = Amount::new(i128::from_le_bytes(d.fixed()?));
        if d.text()? != MicroBblPerDay::UNIT_NAME {
            return Err(d.error(DecodeErrorKind::InvalidValue).into());
        }
        let per = match d.text()? {
            "stream_day" => CapacityDenominator::StreamDay,
            "calendar_day" => CapacityDenominator::CalendarDay,
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        let status = d.text()?;
        let permit = d.text()?;
        let status = match (status, permit) {
            ("nameplate", "") => CapacityStatus::Nameplate,
            ("operable", "") => CapacityStatus::Operable,
            ("demonstrated", "") => CapacityStatus::Demonstrated,
            ("permitted", permit) => CapacityStatus::Permitted {
                permit: PermitRef::parse(permit)
                    .map_err(|_| d.error(DecodeErrorKind::InvalidValue))?,
            },
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        let window = d.field()?;
        let bad = d.error(DecodeErrorKind::InvalidValue);
        let instant = |half: &[u8]| Some(SimTimeNs(i64::from_le_bytes(half.try_into().ok()?)));
        let window = match window.split_at_checked(8) {
            None if window.is_empty() => None,
            Some((start, end)) => match (instant(start), instant(end)) {
                (Some(start), Some(end)) => Some((start, end)),
                _ => return Err(bad.into()),
            },
            None => return Err(bad.into()),
        };
        d.finish()?;
        // A demonstrated capacity without its window, an empty window and a negative capacity are no capacity.
        CapacityBasis::new(per, status, window)
            .and_then(|basis| Self::new(per_day, basis))
            .map_err(|_| bad.into())
    }
}

/// A capacity as a source prints it (§50.2): a value for each kind of day that the source gives, never one number. It does
/// not hold what stands behind the number (nameplate, permit or demonstration), so whoever reads it has to say that.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedCapacityTuple {
    pub unit_kind: KeyToken,
    pub bcd: Option<Amount<MicroBblPerDay>>,
    pub bsd: Option<Amount<MicroBblPerDay>>,
    pub source_id: KeyToken,
    pub as_of: UtcInstant,
}

impl DatedCapacityTuple {
    /// The tuple in which `capacity` stands in the column of its own day.
    #[must_use]
    pub fn of(
        capacity: &Capacity,
        unit_kind: KeyToken,
        source_id: KeyToken,
        as_of: UtcInstant,
    ) -> Self {
        let on = |per| (capacity.basis.per == per).then_some(capacity.per_day);
        Self {
            unit_kind,
            bcd: on(CapacityDenominator::CalendarDay),
            bsd: on(CapacityDenominator::StreamDay),
            source_id,
            as_of,
        }
    }

    #[must_use]
    pub const fn column(&self, per: CapacityDenominator) -> Option<Amount<MicroBblPerDay>> {
        match per {
            CapacityDenominator::StreamDay => self.bsd,
            CapacityDenominator::CalendarDay => self.bcd,
        }
    }

    /// The capacity in the column that `basis` names. An empty column is refused (105) and never filled from the other.
    pub fn capacity(&self, basis: CapacityBasis) -> Result<Capacity, QtyError> {
        let Some(per_day) = self.column(basis.per) else {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: format!(
                    "{} gives no capacity of {} per {}",
                    self.source_id.as_str(),
                    self.unit_kind.as_str(),
                    basis.per.name()
                ),
            });
        };
        Capacity::new(per_day, basis)
    }
}
