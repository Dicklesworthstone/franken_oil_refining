#![forbid(unsafe_code)]
//! Netback: what a refinery has agreed with others, as data (plan §29; BD-138.1).
//!
//! A [`Contract`] is read from a file, and a term that its family needs or cannot have is refused there. A [`Leg`] prices a delivery exactly, from the [`Facts`] and
//! from the quotes that are known by then. [`worth`] says what it is worth to one side that it may choose. `CONTRACT.md` says what holds.

mod offer;
mod option;
mod price;
mod read;
mod terms;
mod write;

pub use offer::{Draw, FORMAT as OFFER_FORMAT, Offer, OfferScript};
pub use option::*;
pub use price::*;
pub use read::{ContractError, FORMAT};
pub use terms::*;
