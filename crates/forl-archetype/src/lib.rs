//! FORL's refinery: crude comes in, products, heat and power go out, and every atom and joule on the way is counted (RC-57).
//!
//! - [`site`] is the refinery in one hour. [`site::run`] settles its usual hour, [`site::run_in`] another hour of the same plant.
//! - [`state`] writes a whole day as the table that the 3D scene draws, every stream and every tray.
//! - [`year`] sends the usual hour through a year of weather.
//! - [`choice`] sums an hour up in some fifty numbers, for Leona crude or a mixture with Merey.
//! - [`air`] counts what an hour sends up the chimneys.
//! - [`limits`] says what holds the refinery back in an hour.
//! - [`trip`] puts the boilers' fire out and says who has to give up its steam, and how soon.
//! - [`sulfur_trip`] stops one of the two sulfur trains and says how far the crude has to come down.
//! - [`flare`] holds what its flare gets against the rule that it burns well.
//! - [`worth`] says what a barrel of Merey is worth here beside one of Leona, at forty years of real prices.
//!
//! Most units were held against a printed plant, and `docs/twin.md` says how well, and which were not. The whole is invented: no plant was found that prints its crude and
//! what every one of its units made of it. The numbers of the plants come from `tests/fixtures/plant`, each with its source.
//!
//! The tests and examples of forl-flowsheet and forl-unitops take these files in by their path, because a dependency on this crate would close a circle.
//! So a module here names another one with `super`, never with `crate`.
//!
//! numbers: none (they stand in the modules)
#![forbid(unsafe_code)]

pub mod air;
pub mod choice;
pub mod flare;
pub mod limits;
pub mod planner;
pub mod site;
pub mod state;
pub mod sulfur_trip;
pub mod trip;
pub mod worth;
pub mod year;

/// Asks the same of many at once, and gives the answers in the order of the questions.
///
/// A library of this layer starts no threads (L-3). Whoever calls it brings them, as `forl` does, or asks one after another.
pub trait Crew {
    fn each<S: Sync, T: Send>(&self, all: &[S], of: impl Fn(&S) -> T + Sync) -> Vec<T>;
}
