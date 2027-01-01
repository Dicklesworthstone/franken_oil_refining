//! What can stop a unit, and how near an interval came to it (BD-111; plan §16.2.7, §42.4).
//!
//! A kernel checks a value and reports it with the same [`LimitUse`], so what refuses a run is also what an accepted run tells
//! of. What a unit finds out only by solving, a column that runs dry or a fire that gives too little heat, is no range of a
//! value and refuses without one.

use super::published::ModelError;
use forl_types::{C1Float, PassportId, UnitId};

/// Where a limit comes from (§42.4).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Origin {
    Physical,
    Contract,
    Permit,
    /// The unit may well run beyond it. Its model was not set or tested there.
    ModelAssumption,
}

impl Origin {
    pub const ALL: [Self; 4] = [
        Self::Physical,
        Self::Contract,
        Self::Permit,
        Self::ModelAssumption,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Physical => "Physical",
            Self::Contract => "Contract",
            Self::Permit => "Permit",
            Self::ModelAssumption => "ModelAssumption",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum End {
    Low,
    High,
}

/// One value of a unit and the range that it has to stay in. A range without an end has an infinite one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LimitUse {
    /// The last part of the passport's id, unless the limit has an id of its own.
    pub name: &'static str,
    /// The value in words, with its unit.
    pub variable: &'static str,
    pub origin: Origin,
    value: C1Float,
    supported: [C1Float; 2],
    given: Option<PassportId>,
}

impl LimitUse {
    pub fn new(
        origin: Origin,
        name: &'static str,
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    ) -> Self {
        // A law whose range has no end writes the largest number.
        let end = |x: f64| if x.abs() == f64::MAX { x * 2.0 } else { x };
        Self {
            name,
            variable,
            origin,
            value: C1Float::new(value),
            supported: supported.map(|x| C1Float::new(end(x))),
            given: None,
        }
    }

    /// The site has named this limit already.
    pub fn with_passport(self, id: PassportId) -> Self {
        Self {
            given: Some(id),
            ..self
        }
    }

    /// The id that the site gave this limit.
    pub fn given(&self) -> Option<&PassportId> {
        self.given.as_ref()
    }

    /// The range for which a model was set or tested.
    pub fn of_model(
        name: &'static str,
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    ) -> Self {
        Self::new(Origin::ModelAssumption, name, variable, value, supported)
    }

    /// What a unit has a most of, such as a blower's air.
    pub fn at_most(name: &'static str, variable: &'static str, value: f64, most: f64) -> Self {
        Self::new(Origin::Physical, name, variable, value, [0.0, most])
    }

    /// The heat of an interval, between the most that the unit can give away and the most that it can take up. The smallest and
    /// the largest `i64` are no ends. `None` if it has none, and `None` if the two are one, because then the heat is prescribed.
    ///
    /// # Errors
    ///
    /// The two ends if the heat lies beyond one of them, for the refusal of the kernel. Whole joules are compared.
    pub fn heat_duty(joules: i64, allowed_j: [i64; 2]) -> Result<Option<Self>, [i64; 2]> {
        let [low, high] = allowed_j;
        if !(low..=high).contains(&joules) {
            return Err(allowed_j);
        }
        let (name, variable) = ("heat-duty", "heat into the unit (J)");
        let range = [
            if low == i64::MIN {
                f64::NEG_INFINITY
            } else {
                low as f64
            },
            if high == i64::MAX {
                f64::INFINITY
            } else {
                high as f64
            },
        ];
        let used = Self::new(Origin::Physical, name, variable, joules as f64, range);
        Ok((low < high && used.end().is_some()).then_some(used))
    }

    /// Of several values the one with the least room, such as the hottest or the coldest tray.
    pub fn nearest(
        origin: Origin,
        name: &'static str,
        variable: &'static str,
        values: impl IntoIterator<Item = f64>,
        supported: [f64; 2],
    ) -> Option<Self> {
        let all = values.into_iter();
        all.map(|value| Self::new(origin, name, variable, value, supported))
            .min_by(|a, b| a.room().total_cmp(&b.room()))
    }

    pub fn value(&self) -> f64 {
        self.value.value()
    }

    pub fn supported(&self) -> [f64; 2] {
        self.supported.map(C1Float::value)
    }

    /// The ends that can stop the unit. An end of zero only says which sign the quantity has.
    fn ends(&self) -> [f64; 2] {
        match self.supported() {
            [0.0, high] if high > 0.0 => [f64::NEG_INFINITY, high],
            [low, 0.0] if low < 0.0 => [low, f64::INFINITY],
            ends => ends,
        }
    }

    /// How far the value is from the nearer end: 1 in the middle of the range, 0 at an end, and less than 0 beyond it. If the
    /// range has one end, it is the distance from it as a share of that end, at most 1. An end of zero is none. `NaN` if the
    /// value is none.
    pub fn room(&self) -> f64 {
        let (value, [low, high]) = (self.value(), self.ends());
        let [below, above] = [value - low, high - value];
        let share = |gap: f64, whole: f64| match gap {
            // A range of one point, or an end at zero.
            0.0 => 0.0,
            _ if whole > 0.0 => (gap / whole).min(1.0),
            _ => gap.signum(),
        };
        match (low.is_finite(), high.is_finite()) {
            _ if value.is_nan() => f64::NAN,
            (true, true) => share(below.min(above), (high - low) / 2.0),
            (true, false) => share(below, low.abs()),
            (false, true) => share(above, high.abs()),
            (false, false) => 1.0,
        }
    }

    /// The end that is nearer, if there is one.
    pub fn end(&self) -> Option<End> {
        let (value, [low, high]) = (self.value(), self.ends());
        match (low.is_finite(), high.is_finite()) {
            (false, false) => None,
            (true, false) => Some(End::Low),
            (false, true) => Some(End::High),
            (true, true) if value - low < high - value => Some(End::Low),
            (true, true) => Some(End::High),
        }
    }

    /// The value may lie at an end of the range and not beyond it.
    pub fn holds(&self) -> bool {
        let [low, high] = self.supported();
        (low..=high).contains(&self.value())
    }

    /// # Errors
    ///
    /// 106 [`ModelError::OutsideRange`] if the value lies outside.
    pub fn check(self) -> Result<Self, ModelError> {
        if self.holds() {
            Ok(self)
        } else {
            Err(self.refusal())
        }
    }

    pub fn refusal(&self) -> ModelError {
        ModelError::OutsideRange {
            variable: self.variable,
            value: self.value(),
            supported: self.supported(),
        }
    }

    /// The id of this limit at that unit. `None` if it was given none and the unit's site has no number, because an id names one.
    pub fn passport(&self, unit: &UnitId) -> Option<PassportId> {
        if self.given.is_some() {
            return self.given.clone();
        }
        let (site, unit) = unit.as_str().split_once('/')?;
        PassportId::parse(&format!("PP-{site}-{unit}-{}", self.name)).ok()
    }
}

/// The first value that lies outside its range refuses. Otherwise all of them are the unit's report.
///
/// # Errors
///
/// As [`LimitUse::check`].
pub fn check_all(limits: impl IntoIterator<Item = LimitUse>) -> Result<Vec<LimitUse>, ModelError> {
    limits.into_iter().map(LimitUse::check).collect()
}
