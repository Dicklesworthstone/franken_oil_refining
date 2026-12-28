//! The vacuum tower as it is asked lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests that take it in from here.
// Each test binary uses its own part.
#![allow(dead_code)]

#[path = "../../../forl-archetype/src/site/vacuum.rs"]
mod moved;

use super::plant;
pub use moved::*;
