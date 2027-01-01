//! From 365 results to a verdict on BET-06 (§3, §66.3).

/// The most that one problem may take, in the median and in the mean. All 365 then take at most 36.5 s.
pub const LIMIT_NS: u64 = 100_000_000;
pub const CASES: usize = 365;

/// One solve: how long it took from hand-off to status, and whether the check found it right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timed {
    pub wall_ns: u64,
    pub valid: bool,
}

/// The results of one solver.
#[derive(Clone, Debug)]
pub struct Matrix {
    pub solver: String,
    /// May production link it today? Clarabel may not while OPEN-OWN-17 is open.
    pub admitted: bool,
    pub results: Vec<Timed>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub solves: usize,
    /// Wrong answers, wrong statuses and refusals.
    pub misses: usize,
    pub median_ns: u64,
    pub mean_ns: f64,
}

impl Matrix {
    /// Over every solve, the missed ones with the time that they took. A solver that missed had needed at least that long, so
    /// both numbers are at most what a right answer to every problem would have taken.
    #[must_use]
    pub fn summary(&self) -> Summary {
        let mut all: Vec<u64> = self.results.iter().map(|r| r.wall_ns).collect();
        all.sort_unstable();
        let n = all.len();
        Summary {
            solves: n,
            misses: self.results.iter().filter(|r| !r.valid).count(),
            median_ns: all.get(n / 2).copied().unwrap_or(u64::MAX),
            mean_ns: all.iter().map(|&t| t as f64).sum::<f64>() / n.max(1) as f64,
        }
    }

    fn complete(&self) -> bool {
        self.results.len() == CASES
    }

    fn within(&self) -> bool {
        let all = self.summary();
        all.median_ns <= LIMIT_NS && all.mean_ns <= LIMIT_NS as f64
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// BET-06 holds on this solver: right every time, and fast enough in the median and in the mean.
    Holds { solver: String },
    /// Every admitted solver has run all problems, and each is over the limit in the median or in the mean. The dual simplex is
    /// pulled forward (FE-18).
    PulledForward,
    /// Nothing is shown: an admitted solver has not run all problems, or is fast enough and got some wrong.
    Open { why: String },
}

/// BET-06 is judged on the admitted solvers alone.
#[must_use]
pub fn judge(matrices: &[Matrix]) -> Verdict {
    let admitted: Vec<&Matrix> = matrices.iter().filter(|m| m.admitted).collect();
    let fit = |m: &&&Matrix| m.complete() && m.within() && m.summary().misses == 0;
    if let Some(best) = admitted
        .iter()
        .filter(fit)
        .min_by(|a, b| a.summary().mean_ns.total_cmp(&b.summary().mean_ns))
    {
        return Verdict::Holds {
            solver: best.solver.clone(),
        };
    }
    let open = |why: String| Verdict::Open { why };
    if admitted.is_empty() {
        return open("no admitted solver was timed".into());
    }
    if let Some(short) = admitted.iter().find(|m| !m.complete()) {
        return open(format!(
            "{} ran {} of {CASES} problems",
            short.solver,
            short.results.len()
        ));
    }
    if let Some(wrong) = admitted.iter().find(|m| m.within()) {
        return open(format!(
            "{} is fast enough and missed {}",
            wrong.solver,
            wrong.summary().misses
        ));
    }
    Verdict::PulledForward
}
