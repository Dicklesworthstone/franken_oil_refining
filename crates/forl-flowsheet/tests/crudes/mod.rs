//! What the refinery knows of its crudes lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests that take it in from here.
// Each test binary uses its own part.
#![allow(dead_code)]

#[path = "../../../forl-archetype/src/site/crudes.rs"]
mod moved;

use super::{crude, plant, vacuum};
pub use moved::*;
