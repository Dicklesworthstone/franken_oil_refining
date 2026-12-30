use forl_types::{
    CalendarId, CalendarRuleId, ClockDecl, ClockName, ClockPeriod, Digest32, Encoder, SimTimeNs,
    TimeRefusal,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClockError {
    ExpectedFixed,
    ExpectedCivil,
    CivilPhaseUnsupported,
    EmptyCalendar,
    UnorderedCalendar,
    CalendarBeforeCoverage,
    DuplicateClock(ClockName),
    DuplicateCalendar(CalendarId),
    /// No row of this calendar has this period.
    CalendarRowMissing {
        calendar: CalendarId,
        period: String,
    },
    /// A clock's rule that names no calendar's division.
    UnknownRule(CalendarRuleId),
    /// A clock that would decide more often than the physics below it moves (§13.11).
    FinerThanPhysics {
        clock: ClockName,
        physics: ClockName,
    },
    BeforeCalendarCoverage {
        clock: ClockName,
        at: SimTimeNs,
        start: SimTimeNs,
    },
    CalendarExhausted {
        clock: ClockName,
        at: SimTimeNs,
        last: SimTimeNs,
    },
    ReversedWindow {
        now: SimTimeNs,
        stop: SimTimeNs,
    },
    Time(TimeRefusal),
}

impl ClockError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Time(_) | Self::FinerThanPhysics { .. } => Some(109),
            Self::BeforeCalendarCoverage { .. }
            | Self::CalendarExhausted { .. }
            | Self::CalendarRowMissing { .. }
            | Self::UnknownRule(_) => Some(506),
            Self::ReversedWindow { .. } => None,
            // Local constructors are not the registry loader and cannot raise
            // its schema-owned 902. Keep their typed errors without a new code.
            _ => None,
        }
    }
}

impl std::fmt::Display for ClockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ClockError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CivilBoundaries {
    coverage_start: SimTimeNs,
    boundaries: Vec<SimTimeNs>,
}

/// One fixed recurrence or an explicitly supplied, content-pinned civil table.
/// Civil times are already effective absolute simulation instants. This slice
/// does not generate months, convert time zones or consult host calendar data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockSchedule {
    declaration: ClockDecl,
    civil: Option<CivilBoundaries>,
    digest: Digest32,
}

impl ClockSchedule {
    pub fn fixed(declaration: ClockDecl) -> Result<Self, ClockError> {
        if !matches!(declaration.period(), ClockPeriod::FixedNs(_)) {
            return Err(ClockError::ExpectedFixed);
        }
        let digest = Digest32::of("forl.fixed_clock.v1", &declaration.encode());
        Ok(Self {
            declaration,
            civil: None,
            digest,
        })
    }

    /// Supply every effective boundary after coverage_start through the final
    /// listed boundary. The source pin and the complete actual table are hashed.
    /// Missing coverage refuses; it never turns into an invented monthly period.
    /// A nonzero civil phase is refused because these instants are already final.
    pub fn civil(
        declaration: ClockDecl,
        source_digest: Digest32,
        coverage_start: SimTimeNs,
        boundaries: Vec<SimTimeNs>,
    ) -> Result<Self, ClockError> {
        if !matches!(declaration.period(), ClockPeriod::Civil(_)) {
            return Err(ClockError::ExpectedCivil);
        }
        if declaration.phase().0 != 0 {
            return Err(ClockError::CivilPhaseUnsupported);
        }
        if boundaries.is_empty() {
            return Err(ClockError::EmptyCalendar);
        }
        if boundaries[0] <= coverage_start {
            return Err(ClockError::CalendarBeforeCoverage);
        }
        if boundaries.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(ClockError::UnorderedCalendar);
        }
        let mut out = Encoder::new();
        out.field(&declaration.encode());
        out.field(source_digest.as_bytes());
        out.field(&coverage_start.0.to_le_bytes());
        out.field(&(boundaries.len() as u64).to_le_bytes());
        for boundary in &boundaries {
            out.field(&boundary.0.to_le_bytes());
        }
        let digest = Digest32::of("forl.civil_clock.v1", &out.into_bytes());
        Ok(Self {
            declaration,
            civil: Some(CivilBoundaries {
                coverage_start,
                boundaries,
            }),
            digest,
        })
    }

    pub fn declaration(&self) -> &ClockDecl {
        &self.declaration
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// Strictly later than now. A fixed recurrence that leaves the representable
    /// time axis refuses 109. Use next_through to stop before that recurrence.
    pub fn next_after(&self, now: SimTimeNs) -> Result<SimTimeNs, ClockError> {
        match &self.civil {
            None => i64::try_from(self.next_fixed(now))
                .map(SimTimeNs)
                .map_err(|_| ClockError::Time(TimeRefusal::SimTimeOverflow)),
            Some(civil) => {
                self.check_civil_point(civil, now)?;
                let index = civil
                    .boundaries
                    .partition_point(|boundary| *boundary <= now);
                civil
                    .boundaries
                    .get(index)
                    .copied()
                    .ok_or_else(|| self.exhausted(civil, now))
            }
        }
    }

    /// First boundary in (now, stop]. A next fixed boundary beyond i64::MAX
    /// does not prevent a representable shorter run. A civil table ending before
    /// an attempted advance is not treated as an empty calendar.
    pub fn next_through(
        &self,
        now: SimTimeNs,
        stop: SimTimeNs,
    ) -> Result<Option<SimTimeNs>, ClockError> {
        if stop < now {
            return Err(ClockError::ReversedWindow { now, stop });
        }
        if stop == now {
            return Ok(None);
        }
        match &self.civil {
            None => {
                let next = self.next_fixed(now);
                if next > i128::from(stop.0) {
                    Ok(None)
                } else {
                    i64::try_from(next)
                        .map(SimTimeNs)
                        .map(Some)
                        .map_err(|_| ClockError::Time(TimeRefusal::SimTimeOverflow))
                }
            }
            Some(_) => {
                let next = self.next_after(now)?;
                Ok((next <= stop).then_some(next))
            }
        }
    }

    /// Whether this exact instant is a declared boundary. Civil coverage includes
    /// its closing boundary; querying outside that finite domain refuses.
    pub fn at(&self, at: SimTimeNs) -> Result<bool, ClockError> {
        match &self.civil {
            None => {
                let ClockPeriod::FixedNs(period) = self.declaration.period() else {
                    unreachable!("a non-civil schedule has a fixed declaration")
                };
                Ok((i128::from(at.0) - i128::from(self.declaration.phase().0))
                    .rem_euclid(i128::from(period.get()))
                    == 0)
            }
            Some(civil) => {
                self.check_civil_point(civil, at)?;
                Ok(civil.boundaries.binary_search(&at).is_ok())
            }
        }
    }

    // The subtraction can exceed i64 even when the answer is representable.
    // i128 Euclidean division gives the preceding occurrence before epoch zero
    // correctly; truncation toward zero would skip a negative-time boundary.
    fn next_fixed(&self, now: SimTimeNs) -> i128 {
        let ClockPeriod::FixedNs(period) = self.declaration.period() else {
            unreachable!("only fixed schedules call next_fixed")
        };
        let period = i128::from(period.get());
        let phase = i128::from(self.declaration.phase().0);
        phase + ((i128::from(now.0) - phase).div_euclid(period) + 1) * period
    }

    fn check_civil_point(&self, civil: &CivilBoundaries, at: SimTimeNs) -> Result<(), ClockError> {
        if at < civil.coverage_start {
            return Err(ClockError::BeforeCalendarCoverage {
                clock: self.declaration.name().clone(),
                at,
                start: civil.coverage_start,
            });
        }
        if at > *civil.boundaries.last().expect("a calendar is nonempty") {
            return Err(self.exhausted(civil, at));
        }
        Ok(())
    }

    fn exhausted(&self, civil: &CivilBoundaries, at: SimTimeNs) -> ClockError {
        ClockError::CalendarExhausted {
            clock: self.declaration.name().clone(),
            at,
            last: *civil.boundaries.last().expect("a calendar is nonempty"),
        }
    }
}

/// All clocks tied at the earliest next boundary, in canonical ClockName order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockBoundary {
    pub at: SimTimeNs,
    pub clocks: Vec<ClockName>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockSet {
    clocks: BTreeMap<ClockName, ClockSchedule>,
    digest: Digest32,
}

impl ClockSet {
    pub fn new(schedules: Vec<ClockSchedule>) -> Result<Self, ClockError> {
        let mut clocks = BTreeMap::new();
        for schedule in schedules {
            let name = schedule.declaration().name().clone();
            if clocks.insert(name.clone(), schedule).is_some() {
                return Err(ClockError::DuplicateClock(name));
            }
        }
        let mut out = Encoder::new();
        out.field(&(clocks.len() as u64).to_le_bytes());
        for (name, schedule) in &clocks {
            out.field(name.as_str().as_bytes());
            out.field(schedule.digest().as_bytes());
        }
        Ok(Self {
            clocks,
            digest: Digest32::of("forl.clock_set.v1", &out.into_bytes()),
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn next_after(&self, now: SimTimeNs) -> Result<Option<ClockBoundary>, ClockError> {
        let mut result = None;
        for (name, clock) in &self.clocks {
            include(&mut result, name, clock.next_after(now)?);
        }
        Ok(result)
    }

    pub fn next_through(
        &self,
        now: SimTimeNs,
        stop: SimTimeNs,
    ) -> Result<Option<ClockBoundary>, ClockError> {
        if stop < now {
            return Err(ClockError::ReversedWindow { now, stop });
        }
        let mut result = None;
        for (name, clock) in &self.clocks {
            if let Some(next) = clock.next_through(now, stop)? {
                include(&mut result, name, next);
            }
        }
        Ok(result)
    }

    pub fn at(&self, at: SimTimeNs) -> Result<Vec<ClockName>, ClockError> {
        let mut result = Vec::new();
        for (name, clock) in &self.clocks {
            if clock.at(at)? {
                result.push(name.clone());
            }
        }
        Ok(result)
    }
}

fn include(result: &mut Option<ClockBoundary>, name: &ClockName, at: SimTimeNs) {
    match result {
        Some(current) if current.at < at => {}
        Some(current) if current.at == at => current.clocks.push(name.clone()),
        _ => {
            *result = Some(ClockBoundary {
                at,
                clocks: vec![name.clone()],
            })
        }
    }
}
