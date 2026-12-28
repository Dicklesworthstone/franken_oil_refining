//! What the plants printed lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests that take it in from here.
// Each test binary uses its own part.
#![allow(dead_code)]

#[path = "../../../forl-archetype/src/site/refinery/plant.rs"]
mod moved;

pub use moved::*;
