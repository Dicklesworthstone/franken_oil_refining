//! What the two measurements mean (plan §25.8 and §66.3, FE-03, BET-02). They are never folded into one.

/// Simulated hours in a refinery-year.
pub const HOURS_A_YEAR: f64 = 8760.0;
/// Refinery-years for a core-hour: what the plan claims, and below what it falls back to a coarser world.
pub const CLAIMED: f64 = 300.0;
pub const FALLBACK: f64 = 30.0;
/// 64 forks of 30 days on 8 cores in so many seconds.
pub const FORKS: u32 = 64;
pub const FORK_DAYS: u32 = 30;
pub const FORK_CORES: u32 = 8;
pub const FORKS_WITHIN_S: f64 = 5.0;

/// Refinery-years that a core simulates in an hour, if `cores` of them took `wall_s` for so many hours of the refinery.
pub fn rate(hours: u64, wall_s: f64, cores: u32) -> f64 {
    hours as f64 / HOURS_A_YEAR / (wall_s / 3600.0 * f64::from(cores))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateReadout {
    /// The claim of 300 holds.
    Holds,
    /// Neither passed nor falsified. Planning counts on 100.
    Interim,
    /// Too slow, but nobody has tried to make it faster yet. It decides nothing.
    NotYet,
    /// Too slow after one optimization cycle: BD-095 opens, and every claim that needs 300 stays unclaimed.
    Fallback,
}

pub fn rate_readout(rate: f64, optimized: bool) -> RateReadout {
    match (rate, optimized) {
        (CLAIMED.., _) => RateReadout::Holds,
        (FALLBACK.., _) => RateReadout::Interim,
        (_, false) => RateReadout::NotYet,
        (_, true) => RateReadout::Fallback,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Clock {
    /// The market moves once a day, and the world stops wherever something happens in between.
    #[default]
    Day,
    Hour,
}

/// How the forks were run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forks {
    pub clock: Clock,
    /// Whether the world stops between two mornings where a ship comes or a tank runs full.
    pub zooms: bool,
    pub cores: u32,
    pub wall_s: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ForkReadout {
    Within,
    Beyond,
    NotReportable(&'static str),
}

impl std::fmt::Display for ForkReadout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Within => f.write_str("Within"),
            Self::Beyond => f.write_str("Beyond"),
            Self::NotReportable(why) => write!(f, "NotReportable: {why}"),
        }
    }
}

pub fn fork_readout(run: Forks) -> ForkReadout {
    match run {
        Forks { cores, .. } if cores < FORK_CORES => {
            ForkReadout::NotReportable("fewer than 8 cores")
        }
        Forks {
            clock: Clock::Hour, ..
        } => ForkReadout::NotReportable("not on the Day clock"),
        Forks { zooms: false, .. } => ForkReadout::NotReportable("without event zoom"),
        Forks {
            wall_s: ..=FORKS_WITHIN_S,
            ..
        } => ForkReadout::Within,
        _ => ForkReadout::Beyond,
    }
}
