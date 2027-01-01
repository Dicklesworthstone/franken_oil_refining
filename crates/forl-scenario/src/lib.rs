//! `forl-scenario` (E, codename Shakedown; BD-148): what worlds a season is drawn from, and what a stressed set says of natural ones.
//!
//! - [`ScenarioSet`]: the families NF, ST, MS, HC and FOIL (§34). A stressed set tilts one hazard family.
//! - [`Tilt`]: the exact weight of a path (§25.6) for each of the six kinds of law, and the effective sample size known before a run.
//! - [`SetDraws`]: the draws of a design's seed block, which nobody can print.
//! - [`Sample`], [`WeightedEstimate`] and [`paired`]: estimates with their [`SamplingLawReceipt`] (§38.6).
#![forbid(unsafe_code)]

mod draws;
mod error;
mod estimate;
mod name;
mod path;
mod sets;
mod tilt;

pub use draws::{Draws, SetDraws};
pub use error::ScenarioError;
pub use estimate::{
    Arm, ArmWeightRelation, CensoringDecl, Doubt, EstimatorChoice, LEAST_ESS, Mean, NORMALIZED,
    NaturalEstimate, PairedEstimate, Reading, Sample, SamplingLaw, SamplingLawReceipt, SupportDecl,
    TailDecl, VarianceMethod, WeightedEstimate, common_measure, paired,
};
pub use name::{HazardFamily, SetId};
pub use path::{PathError, Span, Watched, expected_failures};
pub use sets::{Family, Foil, ScenarioSet, Wave};
pub use tilt::{Tilt, TiltError};
