//! Where players meet FORL's refinery (RC-64): a made-up month with ships, tanks and prices, for a person, a program or an AI agent, and a proof of what nobody could
//! have passed.
//!
//! - [`month`] is that month: its plant, its rules, the managers that FORL sets against a player, and the program around them.
//!
//! The tests of the month stand in forl-world, which takes these files in by their path. So a module here names another one with `super`, never with `crate`.
//!
//! numbers: none (they stand in the modules)
#![forbid(unsafe_code)]

pub mod month;
