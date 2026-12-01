//! Milestones, for phase-aware hydration (§60.4, §70.2).

/// A FORL milestone. M2-PILOT and M2-PUBLIC are exclusive branches at the same ordinal; M3 and later include both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Milestone {
    Wk0,
    M0,
    M1,
    M2Pilot,
    M2Public,
    M3,
    M4,
    M5,
    M6,
}

impl Milestone {
    pub const ALL: [Milestone; 9] = [
        Milestone::Wk0,
        Milestone::M0,
        Milestone::M1,
        Milestone::M2Pilot,
        Milestone::M2Public,
        Milestone::M3,
        Milestone::M4,
        Milestone::M5,
        Milestone::M6,
    ];

    /// The plan's spelling (`WK0`, `M0`, …, `M2-PILOT`, `M2-PUBLIC`, …). Aliases (`M2-Pilot`, `M2′`) are not accepted:
    /// registries use the canonical form.
    pub fn parse(s: &str) -> Option<Milestone> {
        Milestone::ALL.into_iter().find(|m| m.as_str() == s)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Milestone::Wk0 => "WK0",
            Milestone::M0 => "M0",
            Milestone::M1 => "M1",
            Milestone::M2Pilot => "M2-PILOT",
            Milestone::M2Public => "M2-PUBLIC",
            Milestone::M3 => "M3",
            Milestone::M4 => "M4",
            Milestone::M5 => "M5",
            Milestone::M6 => "M6",
        }
    }

    /// The §70.2 ordinal: WK0 0, M0 1, M1 2, both M2 branches 3, M3 4 … M6 7.
    pub const fn ordinal(self) -> u8 {
        match self {
            Milestone::Wk0 => 0,
            Milestone::M0 => 1,
            Milestone::M1 => 2,
            Milestone::M2Pilot | Milestone::M2Public => 3,
            Milestone::M3 => 4,
            Milestone::M4 => 5,
            Milestone::M5 => 6,
            Milestone::M6 => 7,
        }
    }

    /// Whether a slice of phase `self` is installed when the workspace stands at `installed`. The M2 branches exclude
    /// each other.
    pub fn reached(self, installed: Milestone) -> bool {
        if self.ordinal() == installed.ordinal() {
            self == installed
        } else {
            self.ordinal() < installed.ordinal()
        }
    }
}
