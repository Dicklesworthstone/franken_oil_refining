//! Where the sulfur of a delayed coker's feed goes: into coke, liquid and gas (RC-33.56).
//!
//! The University of Tulsa coked eight vacuum residues in its pilot plant and measured the sulfur of every product. Its final report shows the shares as
//! charts, and `scripts/plant/read_coker_charts.py` reads them from the drawing. [`SULFUR`] is the average of the eight.
//!
//! **Nothing here foretells one residue.** Neither the feed's carbon residue nor the project's own lines of 2002 order the eight, whose coke holds
//! between 15 and 49 in 100 of the sulfur. Whoever uses [`SULFUR`] shows [`SCATTER`] with it. `tests/coker_residues.rs` has the forecasts that failed.

/// In 100 of the sulfur that the feed brings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SulfurShares {
    pub coke: f64,
    pub liquid: f64,
    /// With the little that the pilot plant's water held.
    pub gas: f64,
}

/// The average of eight residues, each the average of its 5 to 26 runs at 900 and 930 °F and at 15 and 40 psig, brought to a sum of 100.
/// numbers: published (Volk and Wisecarver 2005, charts on pp. 250 to 256)
pub const SULFUR: SulfurShares = SulfurShares {
    coke: 30.68,
    liquid: 38.66,
    gas: 30.66,
};

/// How far the eight lie from their average, as a standard deviation. numbers: published (Volk and Wisecarver 2005, charts on pp. 250 to 256)
pub const SCATTER: SulfurShares = SulfurShares {
    coke: 9.9,
    liquid: 5.8,
    gas: 5.9,
};

/// What the average of seven misses the eighth by, as a root mean square over the three products and all eight.
/// numbers: published (Volk and Wisecarver 2005, charts on pp. 250 to 256)
pub const MISS: f64 = 8.5;
