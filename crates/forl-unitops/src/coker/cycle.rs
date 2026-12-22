//! Exact, analytically positioned delayed-coker drum cycles.
//!
//! Every duration and drum offset is supplied. A drum's phase is evaluated
//! from the declared epoch, so observation boundaries do not restart its
//! residence time. Intervals are half-open: an interval ending at a switch
//! still belongs to the old phase, and the next interval uses the new phase.
//! Coke is retained through `Cut` and becomes available at its end (`Head`).
//! This module schedules no events and moves no material; a native adapter
//! must split physics at these boundaries and retain the actual drum stocks.

use super::{DrumCycleSchedule, DrumPhase};
use forl_types::{SimDurationNs, SimTimeNs};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CycleError {
    InvalidPhaseDuration {
        phase: DrumPhase,
        duration: SimDurationNs,
    },
    CycleDurationOverflow,
    InvalidDrumCount {
        count: usize,
    },
    /// The two drums of this zero-based pair would fill simultaneously.
    OverlappingFill {
        pair: usize,
    },
    UnknownDrum {
        drum: usize,
    },
    InvalidInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    /// Integrated feed must be divided by the host at this earlier edge.
    CrossedBoundary {
        at: SimTimeNs,
    },
    /// All following boundaries lie beyond the representable clock domain.
    BoundaryOverflow {
        after: SimTimeNs,
    },
}

impl std::fmt::Display for CycleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPhaseDuration { phase, duration } => {
                write!(
                    f,
                    "coker {phase:?} duration must be positive, got {} ns",
                    duration.0
                )
            }
            Self::CycleDurationOverflow => {
                write!(f, "coker cycle duration exceeds i64 nanoseconds")
            }
            Self::InvalidDrumCount { count } => {
                write!(
                    f,
                    "coker bank needs one to three drum pairs, got {count} drums"
                )
            }
            Self::OverlappingFill { pair } => {
                write!(f, "coker drum pair {pair} has overlapping Fill intervals")
            }
            Self::UnknownDrum { drum } => write!(f, "coker bank has no drum {drum}"),
            Self::InvalidInterval { start, end } => {
                write!(
                    f,
                    "coker interval must advance time: {}..{} ns",
                    start.0, end.0
                )
            }
            Self::CrossedBoundary { at } => {
                write!(f, "coker interval crosses phase boundary at {} ns", at.0)
            }
            Self::BoundaryOverflow { after } => {
                write!(
                    f,
                    "next coker boundary after {} ns is not representable",
                    after.0
                )
            }
        }
    }
}

impl std::error::Error for CycleError {}

/// The nine supplied phase durations, in [`DrumPhase::SEQUENCE`] order.
/// The positive sum is itself a representable fixed nanosecond period.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrumTiming {
    durations: [SimDurationNs; 9],
    starts: [i64; 9],
    period: SimDurationNs,
}

impl DrumTiming {
    pub fn new(durations: [SimDurationNs; 9]) -> Result<Self, CycleError> {
        let mut starts = [0; 9];
        let mut total = 0_i64;
        for (index, duration) in durations.iter().enumerate() {
            if duration.0 <= 0 {
                return Err(CycleError::InvalidPhaseDuration {
                    phase: DrumPhase::SEQUENCE[index],
                    duration: *duration,
                });
            }
            starts[index] = total;
            total = total
                .checked_add(duration.0)
                .ok_or(CycleError::CycleDurationOverflow)?;
        }
        Ok(Self {
            durations,
            starts,
            period: SimDurationNs(total),
        })
    }

    /// Copy the legacy card's supplied phase durations. Its clock metadata and
    /// drum count do not determine a bank's epoch or offsets; supply those to
    /// [`DrumBankCycle::new`]. Even a manually edited schedule is revalidated.
    pub fn from_schedule(schedule: &DrumCycleSchedule) -> Result<Self, CycleError> {
        Self::new(std::array::from_fn(|index| {
            SimDurationNs(schedule.phase_duration_ns(DrumPhase::SEQUENCE[index]))
        }))
    }

    pub fn durations(&self) -> &[SimDurationNs; 9] {
        &self.durations
    }
    pub fn period(&self) -> SimDurationNs {
        self.period
    }
    pub fn duration(&self, phase: DrumPhase) -> SimDurationNs {
        self.durations[phase_index(phase)]
    }

    fn position(&self, elapsed: i128) -> DrumPosition {
        // The positive validated period bounds this remainder to i64.
        let within_cycle = elapsed.rem_euclid(i128::from(self.period.0)) as i64;
        let mut index = 0;
        while index + 1 < self.starts.len() && within_cycle >= self.starts[index + 1] {
            index += 1;
        }
        let elapsed = within_cycle - self.starts[index];
        DrumPosition {
            phase: DrumPhase::SEQUENCE[index],
            elapsed: SimDurationNs(elapsed),
            remaining: SimDurationNs(self.durations[index].0 - elapsed),
        }
    }
}

fn phase_index(phase: DrumPhase) -> usize {
    match phase {
        DrumPhase::Fill => 0,
        DrumPhase::SteamOut => 1,
        DrumPhase::Quench => 2,
        DrumPhase::Drain => 3,
        DrumPhase::Unhead => 4,
        DrumPhase::Cut => 5,
        DrumPhase::Head => 6,
        DrumPhase::Test => 7,
        DrumPhase::WarmUp => 8,
    }
}

/// The phase beginning at or before the queried instant. At an exact phase
/// edge `elapsed` is zero for the new phase; `remaining` is always positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrumPosition {
    pub phase: DrumPhase,
    pub elapsed: SimDurationNs,
    pub remaining: SimDurationNs,
}

/// The phase that operated throughout one accepted half-open interval and
/// the phase in effect at its endpoint. No interval can span an internal edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrumInterval {
    pub drum: usize,
    pub during: DrumPhase,
    pub after: DrumPhase,
    pub transitioned: bool,
}

impl DrumInterval {
    pub fn is_filling(&self) -> bool {
        self.during == DrumPhase::Fill
    }
    pub fn finishes_fill(&self) -> bool {
        self.transitioned && self.during == DrumPhase::Fill
    }
    /// This is the physical coke-release edge, not the beginning of cutting.
    pub fn finishes_cut(&self) -> bool {
        self.transitioned && self.during == DrumPhase::Cut
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrumBankInterval {
    pub start: SimTimeNs,
    pub end: SimTimeNs,
    pub drums: Vec<DrumInterval>,
}

/// One to three pairs with a shared supplied timing law. Consecutive drum
/// indices form a pair: (0, 1), (2, 3), (4, 5). Each offset is the beginning
/// of that drum's Fill relative to `anchor`, modulo the cycle period.
/// Offsets are normalized, including negative values, before storage.
///
/// Fill windows cannot overlap within a pair. A gap is permitted and means
/// neither drum can receive feed during that time. Different pairs may fill
/// or finish cutting simultaneously. The law is periodic in both directions;
/// a host resuming it supplies the actual opening stock in each drum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrumBankCycle {
    anchor: SimTimeNs,
    timing: DrumTiming,
    offsets: Vec<SimDurationNs>,
}

impl DrumBankCycle {
    pub fn new(
        anchor: SimTimeNs,
        timing: DrumTiming,
        offsets: Vec<SimDurationNs>,
    ) -> Result<Self, CycleError> {
        if !matches!(offsets.len(), 2 | 4 | 6) {
            return Err(CycleError::InvalidDrumCount {
                count: offsets.len(),
            });
        }
        let period = timing.period.0;
        let offsets: Vec<_> = offsets
            .into_iter()
            .map(|offset| SimDurationNs(offset.0.rem_euclid(period)))
            .collect();
        let fill = i128::from(timing.duration(DrumPhase::Fill).0);
        for (pair, drums) in offsets.as_chunks::<2>().0.iter().enumerate() {
            let separation =
                (i128::from(drums[1].0) - i128::from(drums[0].0)).rem_euclid(i128::from(period));
            if separation < fill || i128::from(period) - separation < fill {
                return Err(CycleError::OverlappingFill { pair });
            }
        }
        Ok(Self {
            anchor,
            timing,
            offsets,
        })
    }

    pub fn anchor(&self) -> SimTimeNs {
        self.anchor
    }
    pub fn timing(&self) -> &DrumTiming {
        &self.timing
    }
    pub fn offsets(&self) -> &[SimDurationNs] {
        &self.offsets
    }
    pub fn drum_count(&self) -> usize {
        self.offsets.len()
    }

    fn position_for_offset(&self, offset: SimDurationNs, at: SimTimeNs) -> DrumPosition {
        self.timing
            .position(i128::from(at.0) - i128::from(self.anchor.0) - i128::from(offset.0))
    }

    pub fn position_at(&self, drum: usize, at: SimTimeNs) -> Result<DrumPosition, CycleError> {
        let offset = self
            .offsets
            .get(drum)
            .ok_or(CycleError::UnknownDrum { drum })?;
        Ok(self.position_for_offset(*offset, at))
    }

    pub fn filling_drums_at(&self, at: SimTimeNs) -> Vec<usize> {
        self.offsets
            .iter()
            .enumerate()
            .filter_map(|(drum, offset)| {
                (self.position_for_offset(*offset, at).phase == DrumPhase::Fill).then_some(drum)
            })
            .collect()
    }

    fn next_boundary_wide(&self, after: SimTimeNs) -> i128 {
        // A validated bank has at least two drums. Each remaining duration
        // is positive and bounded by the validated period.
        let remaining = self
            .offsets
            .iter()
            .map(|offset| self.position_for_offset(*offset, after).remaining.0)
            .min()
            .expect("validated nonempty drum bank");
        i128::from(after.0) + i128::from(remaining)
    }

    /// Earliest phase edge strictly after `after`. An edge at `after` has
    /// already selected the new phase and is never returned again.
    pub fn next_boundary_after(&self, after: SimTimeNs) -> Result<SimTimeNs, CycleError> {
        i64::try_from(self.next_boundary_wide(after))
            .map(SimTimeNs)
            .map_err(|_| CycleError::BoundaryOverflow { after })
    }

    /// Describe one physics interval without mutation. Endpoints may coincide
    /// with a phase edge. An edge strictly inside the interval refuses before
    /// a caller can assign an indivisible feed to the wrong drum or phase.
    /// The last representable interval is valid even if its next edge is not.
    pub fn interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
    ) -> Result<DrumBankInterval, CycleError> {
        if end <= start {
            return Err(CycleError::InvalidInterval { start, end });
        }
        let next = self.next_boundary_wide(start);
        if next < i128::from(end.0) {
            // Strictly between two representable endpoints, hence in range.
            return Err(CycleError::CrossedBoundary {
                at: SimTimeNs(next as i64),
            });
        }
        let duration = i128::from(end.0) - i128::from(start.0);
        let drums = self
            .offsets
            .iter()
            .enumerate()
            .map(|(drum, offset)| {
                let before = self.position_for_offset(*offset, start);
                let after = self.position_for_offset(*offset, end);
                DrumInterval {
                    drum,
                    during: before.phase,
                    after: after.phase,
                    transitioned: duration == i128::from(before.remaining.0),
                }
            })
            .collect();
        Ok(DrumBankInterval { start, end, drums })
    }
}
