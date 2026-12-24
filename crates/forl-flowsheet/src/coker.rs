//! Where the sulfur of a delayed coker's feed goes: into coke, liquid and gas (RC-33.55).
//!
//! The University of Tulsa coked residues in a laboratory reactor and printed, for two of them, one straight line per product in temperature, pressure and
//! space velocity (Volk et al. 2002, Table 32, p. 111 of the PDF). [`sulfur_2002`] is the average of the two, brought to a sum of 100.
//! Under the table the report calls the third variable the feed's sulfur in wt%. With that the liquid would get more sulfur than the feed holds.
//! It is the space velocity, which stands in the same place in the report's lines for the yields.
//!
//! **Do not trust it for another residue.** Held against two residues in another pilot plant it gives the liquids 52 in 100 of the sulfur where 32 and 33 were
//! measured, and even the nearer of its two feeds gives 43 (`tests/coker_runs.rs`). The sulfur of the coke came out within 11 in 100.

use forl_unitops::coker::{VOLK_2002_DRUM_BARG, VOLK_2002_OUTLET_K};
use forl_unitops::network::published::ModelError;

const BAR_PER_PSI: f64 = 0.068_947_572_931_683_6; // numbers: exact
/// 1/min, at which the authors carry their yields to industrial cokers. numbers: published (Volk et al. 2002)
const VELOCITY: f64 = 0.0085;

/// In 100 of the sulfur that the feed brings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SulfurShares {
    pub coke: f64,
    pub liquid: f64,
    pub gas: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SulfurSplit {
    pub average: SulfurShares,
    /// The report's Fluid 5, with 2.62 wt% of sulfur and 15.6 of carbon residue, and its Fluid 1, with 5.51 and 28.5. numbers: published (Volk et al. 2002)
    pub fluids: [SulfurShares; 2],
}

/// A residue of the report: a·T(°F) + b·P(psig) + c·velocity(1/min) + d for coke, liquid and gas.
struct Fluid {
    lines: [[f64; 4]; 3],
    /// °F, the coldest and the hottest run.
    outlet: [f64; 2],
}

// numbers: published (Volk et al. 2002, Table 32)
const FLUIDS: [Fluid; 2] = [
    Fluid {
        lines: [
            [-0.041_765, 0.105_642, -586.479, 71.4037],
            [0.098_058_5, -0.141_395, 1321.503, -38.9963],
            [-0.056_293_1, 0.035_753, -735.024, 67.5925],
        ],
        outlet: [900.0, 950.0],
    },
    Fluid {
        lines: [
            [-0.129_35, 0.056_319, -188.1295, 156.4702],
            [0.352_964, -0.072_662, 1560.32, -297.1409],
            [-0.223_613, 0.016_343, -1372.195, 240.6707],
        ],
        outlet: [910.0, 950.0],
    },
];

/// The shares at a furnace outlet and at a pressure at the top of the drum, over the range of
/// [`volk_2002_yields`](forl_unitops::coker::volk_2002_yields). Fluid 1 was not coked below 910 °F: there it counts as at 910.
/// numbers: published (Volk et al. 2002)
pub fn sulfur_2002(outlet_k: f64, drum_pressure_barg: f64) -> Result<SulfurSplit, ModelError> {
    for (variable, value, supported) in [
        ("furnace outlet, K", outlet_k, VOLK_2002_OUTLET_K),
        (
            "drum pressure, bar gauge",
            drum_pressure_barg,
            VOLK_2002_DRUM_BARG,
        ),
    ] {
        if !(supported[0]..=supported[1]).contains(&value) {
            return Err(ModelError::OutsideRange {
                variable,
                value,
                supported,
            });
        }
    }
    let fahrenheit = (outlet_k - 273.15) * 1.8 + 32.0; // numbers: exact
    let psig = drum_pressure_barg / BAR_PER_PSI;
    let fluids = FLUIDS.map(|fluid| {
        let outlet = fahrenheit.clamp(fluid.outlet[0], fluid.outlet[1]);
        let [coke, liquid, gas] = fluid
            .lines
            .map(|[a, b, c, d]| a * outlet + b * psig + c * VELOCITY + d);
        let all = (coke + liquid + gas) / 100.0;
        SulfurShares {
            coke: coke / all,
            liquid: liquid / all,
            gas: gas / all,
        }
    });
    let mean = |of: fn(&SulfurShares) -> f64| (of(&fluids[0]) + of(&fluids[1])) / 2.0;
    Ok(SulfurSplit {
        average: SulfurShares {
            coke: mean(|s| s.coke),
            liquid: mean(|s| s.liquid),
            gas: mean(|s| s.gas),
        },
        fluids,
    })
}
