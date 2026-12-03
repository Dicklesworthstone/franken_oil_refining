//! Integer clocks and acknowledged deterministic event scheduling (BD-060).
//!
//! This pure foundation samples no wall clock and executes no effects. A world
//! settles physical intervals before acknowledging boundary events, staging a
//! clone when its effects and event consumption must publish atomically.
#![forbid(unsafe_code)]

mod order;
mod queue;
mod rate;
mod schedule;

pub use forl_types::{
    ClockDecl, ClockName, ClockPeriod, Digest32, EventKey, PriorityClass, SeatId,
    SimDurationNs, SimTimeNs, StableId, TimeRefusal,
};
pub use order::{PriorityError, PriorityOrder, WithinClass};
pub use queue::{EventQueue, QueueError, ScheduledEvent};
pub use rate::{IntegralRate, RateError};
pub use schedule::{ClockBoundary, ClockError, ClockSchedule, ClockSet};
