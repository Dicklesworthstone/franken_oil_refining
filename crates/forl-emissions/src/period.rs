//! Complete physical accounting periods with explicit interval coverage.
//!
//! An accounting timestamp alone cannot prove that an entire period was
//! observed. These types keep the producer's actual half-open intervals and
//! refuse a missing interval rather than interpreting missing time as zero.

use crate::{
    Digest32, EmissionError, EmissionWindow, PhysicalEmissions, SimTimeNs, SourceEmissions,
    SourceRef,
};
use forl_types::Encoder;
use std::collections::BTreeMap;

#[derive(Debug, Eq, PartialEq)]
pub enum PeriodError {
    InvalidWindow {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    /// Interval amounts use their opening boundary as the accounting timestamp.
    TimestampMismatch {
        start: SimTimeNs,
        at: SimTimeNs,
    },
    /// The amount cannot be divided without a supplied temporal profile.
    PartialInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    /// This half-open portion of the requested period has no accounting entry.
    Gap {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    Overlap {
        previous_end: SimTimeNs,
        next_start: SimTimeNs,
    },
    /// Includes context changes and checked-arithmetic failures in the sum.
    Emission(EmissionError),
}

/// An immutable physical amount integrated over exactly [start, end).
///
/// The composer supplies the interval and its converged execution receipt.
/// Binding a digest does not authenticate that receipt or reconstruct a time
/// profile. The opening timestamp must match the physical projection's `at`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmissionInterval {
    start: SimTimeNs,
    end: SimTimeNs,
    physical: PhysicalEmissions,
    execution: Digest32,
    digest: Digest32,
}

impl EmissionInterval {
    pub fn new(
        start: SimTimeNs,
        end: SimTimeNs,
        physical: PhysicalEmissions,
        execution: Digest32,
    ) -> Result<Self, PeriodError> {
        if start >= end {
            return Err(PeriodError::InvalidWindow { start, end });
        }
        if physical.at() != start {
            return Err(PeriodError::TimestampMismatch {
                start,
                at: physical.at(),
            });
        }
        let mut encoded = Encoder::new();
        encoded.field(&start.0.to_le_bytes());
        encoded.field(&end.0.to_le_bytes());
        encoded.field(physical.digest().as_bytes());
        encoded.field(execution.as_bytes());
        Ok(Self {
            start,
            end,
            physical,
            execution,
            digest: Digest32::of(
                "forl.emissions.interval.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }

    pub fn start(&self) -> SimTimeNs {
        self.start
    }

    pub fn end(&self) -> SimTimeNs {
        self.end
    }

    pub fn physical(&self) -> &PhysicalEmissions {
        &self.physical
    }

    pub fn execution_digest(&self) -> Digest32 {
        self.execution
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// Exact amounts over a fully covered period, distinct from a timestamp sum.
/// Every selected interval appears once, without a gap, overlap or partial step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmissionPeriod {
    summary: EmissionWindow,
    intervals: Vec<Digest32>,
    digest: Digest32,
}

impl EmissionPeriod {
    /// Integrate complete amounts; interval duration never multiplies them.
    ///
    /// Inputs may arrive in any order. Intervals ending at `start` or starting
    /// at `end` are outside this query. A straddling interval refuses: refine
    /// the physical step rather than inventing its within-step distribution.
    /// An empty query result is missing coverage, not evidence of zero flow.
    pub fn integrate<'a>(
        start: SimTimeNs,
        end: SimTimeNs,
        observations: impl IntoIterator<Item = &'a EmissionInterval>,
    ) -> Result<Self, PeriodError> {
        if start >= end {
            return Err(PeriodError::InvalidWindow { start, end });
        }
        let mut selected: Vec<_> = observations
            .into_iter()
            .filter(|interval| interval.start < end && start < interval.end)
            .collect();
        selected.sort_by_key(|interval| (interval.start, interval.end));

        let mut expected = start;
        for interval in &selected {
            if interval.start < start || interval.end > end {
                return Err(PeriodError::PartialInterval {
                    start: interval.start,
                    end: interval.end,
                });
            }
            if interval.start < expected {
                return Err(PeriodError::Overlap {
                    previous_end: expected,
                    next_start: interval.start,
                });
            }
            if interval.start > expected {
                return Err(PeriodError::Gap {
                    start: expected,
                    end: interval.start,
                });
            }
            expected = interval.end;
        }
        if expected != end {
            return Err(PeriodError::Gap {
                start: expected,
                end,
            });
        }

        // Reuse the original physical aggregation, including context identity,
        // per-source attribution, unreported elements and checked i128 sums.
        let summary = EmissionWindow::integrate(
            start,
            end,
            selected.iter().map(|interval| interval.physical()),
        )
        .map_err(PeriodError::Emission)?;
        let intervals: Vec<_> = selected.iter().map(|interval| interval.digest()).collect();
        let mut encoded = Encoder::new();
        encoded.field(summary.digest().as_bytes());
        encoded.field(&(intervals.len() as u64).to_le_bytes());
        for interval in &intervals {
            encoded.field(interval.as_bytes());
        }
        Ok(Self {
            summary,
            intervals,
            digest: Digest32::of(
                "forl.emissions.period.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }

    pub fn start(&self) -> SimTimeNs {
        self.summary.start()
    }

    pub fn end(&self) -> SimTimeNs {
        self.summary.end()
    }

    pub fn steps(&self) -> usize {
        self.intervals.len()
    }

    pub fn sources(&self) -> &BTreeMap<SourceRef, SourceEmissions> {
        self.summary.sources()
    }

    pub fn total(&self) -> &SourceEmissions {
        self.summary.total()
    }

    /// The selected interval receipts in canonical chronological order.
    pub fn interval_digests(&self) -> &[Digest32] {
        &self.intervals
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}
