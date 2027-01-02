//! When a source is expected to publish next (§49.4). Data only: who watches it and what follows from a late release is
//! G-DATA-CADENCE-01's business (BD-316). An observation is never `Pending`, so an expected release stands here and nowhere else.

use forl_src::{Cadence, CalendarId, SimDurationNs, SourceHealth, SourceId, UtcInstant};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IngestSchedule {
    pub source: SourceId,
    pub cadence: Cadence,
    /// The calendar whose holidays move the release.
    pub calendar: CalendarId,
    pub expected_next: UtcInstant,
    /// How long after `expected_next` a release is not late yet.
    pub grace: SimDurationNs,
    pub health: SourceHealth,
}

impl IngestSchedule {
    /// The last instant at which the release is not late.
    #[must_use]
    pub const fn due(&self) -> UtcInstant {
        UtcInstant(self.expected_next.0.saturating_add(self.grace.0))
    }

    #[must_use]
    pub const fn is_late(&self, at: UtcInstant) -> bool {
        at.0 > self.due().0
    }
}
