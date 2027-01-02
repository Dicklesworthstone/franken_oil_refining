//! Rules as dated data: what the renewable fuel law costs a refinery (BD-139, a first slice; plan sections 30.2 and 30.4), and what its flare has to keep
//! (BD-118.1).
//!
//! A number in a rule is never just a number here. An [`Edition`] says what was published, on which day, from which day on it governs and where it stands in
//! print. Who asks says what day it is, and gets the edition that was public by then, or a refusal. Nothing is ever taken as zero because it is missing.
//!
//! [`gazette`] holds the rules of many programs, who is bound by which, and what stands against them (BD-139.1; sections 30.1 to 30.3).
#![forbid(unsafe_code)]

mod edition;
pub mod flares;
pub mod gazette;
pub mod rfs;

pub use edition::{BookError, Edition, RuleError, Rulebook, Status, day};
