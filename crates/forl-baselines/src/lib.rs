#![forbid(unsafe_code)]
//! The players that every other player of a plant is measured against, and the most that anybody could have earned with the same settings.
//!
//! A plant is whatever implements [`terms::Site`]. The players read a [`terms::Morning`] and answer with [`terms::Move`]s. How both travel between a
//! world and its seat is the caller's business.

pub mod cast;
pub mod ceiling;
pub mod foil;
pub mod headroom;
pub mod planner;
mod problem;
pub mod terms;
