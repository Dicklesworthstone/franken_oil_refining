//! What a simulated world is really like, sealed from whoever plays in it (BD-142, first slice; plan §24.2).
//!
//! A gym can only measure whether an agent learns something if the agent cannot read it. [`SealedTruth`] holds the hidden part of a world. It has
//! no getter, no `Debug` and no serialization. Who wants to read it needs a [`TruthReadCap`] for the same world, and only a crate that switches on
//! the feature `trusted-reader` can issue one. Every other read is refused with 314.
//!
//! What may be told is the [`commitment`](SealedTruth::commitment): a digest that shows afterwards that the truth was not changed. On the public
//! lane the seed is known, so anybody can draw the same truth again. The seal protects against reading by accident and by a careless
//! interface. It is no sandbox: a player that must not know has to run in another process.
//!
//! The payload cannot be reached, a credential cannot be made by hand, copied or printed, and a seal can be neither printed nor written as a record:
//!
//! ```compile_fail,E0616
//! fn peek(truth: &forl_truth::SealedTruth<forl_truth::Theta>) -> usize {
//!     truth.payload.len()
//! }
//! ```
//!
//! ```compile_fail,E0451
//! fn forge(world: forl_gym_contract::Digest32) -> forl_truth::TruthReadCap {
//!     forl_truth::TruthReadCap { world, reader: forl_truth::Reader::Runner }
//! }
//! ```
//!
//! ```compile_fail,E0277
//! fn needs_clone<T: Clone>() {}
//! needs_clone::<forl_truth::TruthReadCap>();
//! ```
//!
//! ```compile_fail,E0277
//! fn needs_debug<T: std::fmt::Debug>() {}
//! needs_debug::<forl_truth::TruthReadCap>();
//! ```
//!
//! ```compile_fail,E0277
//! fn needs_debug<T: std::fmt::Debug>() {}
//! needs_debug::<forl_truth::SealedTruth<forl_truth::Theta>>();
//! ```
//!
//! ```compile_fail,E0277
//! fn needs_record<T: forl_gym_contract::CanonicalRecord>() {}
//! needs_record::<forl_truth::SealedTruth<forl_truth::Theta>>();
//! ```
#![forbid(unsafe_code)]

mod theta;

pub use theta::{Theta, ThetaError};

use forl_gym_contract::{CanonicalRecord, Digest32, Encoder};
use std::fmt;

/// Who may hold a credential.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    /// The trusted runner, which moves the world.
    Runner,
    /// The instruments, which show a part of it with their errors.
    Instruments,
}

/// Opens the seals of one world for one reader. It lives as long as the crate that issued it keeps it, and cannot be copied.
#[cfg_attr(
    not(feature = "trusted-reader"),
    doc = "\nWithout the feature `trusted-reader` nobody can issue one:\n",
    doc = "```compile_fail,E0599",
    doc = "let world = forl_gym_contract::Digest32::of(\"any\", b\"world\");",
    doc = "forl_truth::TruthReadCap::issue(world, forl_truth::Reader::Runner);",
    doc = "```"
)]
pub struct TruthReadCap {
    world: Digest32,
    reader: Reader,
}

#[cfg(any(test, feature = "trusted-reader"))]
impl TruthReadCap {
    pub const fn issue(world: Digest32, reader: Reader) -> Self {
        Self { world, reader }
    }
}

/// The hidden part of one world.
pub struct SealedTruth<T> {
    payload: T,
    world: Digest32,
    readers: &'static [Reader],
    commitment: Digest32,
}

impl<T: CanonicalRecord> SealedTruth<T> {
    /// Seals the truth of a world for these readers. Whoever calls this has the payload already, so sealing needs no credential.
    pub fn seal(world: Digest32, readers: &'static [Reader], payload: T) -> Self {
        let mut out = Encoder::new();
        out.field(world.as_bytes());
        out.field(T::SCHEMA.as_bytes());
        out.field(&payload.encode());
        Self {
            commitment: Digest32::of("forl.sealed-truth.v1", &out.into_bytes()),
            payload,
            world,
            readers,
        }
    }
}

impl<T> SealedTruth<T> {
    /// Digest of the world and the payload. For evaluators: of a truth with few possible values it can be guessed by trying them.
    pub const fn commitment(&self) -> Digest32 {
        self.commitment
    }

    /// Lets the holder of the right credential look at the truth. Whatever `read` returns has left the seal: the holder answers for it.
    pub fn with_payload<R>(
        &self,
        cap: Option<&TruthReadCap>,
        read: impl FnOnce(&T) -> R,
    ) -> Result<R, SealedTruthAccess> {
        match cap {
            Some(cap) if cap.world == self.world && self.readers.contains(&cap.reader) => {
                Ok(read(&self.payload))
            }
            _ => Err(SealedTruthAccess),
        }
    }
}

/// 314 `sealed_truth_access`. It does not say what was wrong with the credential, because that is news about the world too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealedTruthAccess;

impl SealedTruthAccess {
    pub const fn code(self) -> u16 {
        314
    }
}

impl fmt::Display for SealedTruthAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FORL-REF-314 sealed_truth_access: this world's truth is sealed; read what its instruments show"
        )
    }
}

impl std::error::Error for SealedTruthAccess {}

/// Only here can a test issue a credential without the feature. All other tests are in `tests/bd_142.rs`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_credential_of_this_world_and_of_an_admitted_reader_opens_a_seal() {
        let world = |name: &str| Digest32::of("forl.bd-142.world.v1", name.as_bytes());
        let payload = Theta::new([("gravity", 0.91)]).unwrap();
        let sealed = SealedTruth::seal(world("one"), &[Reader::Runner], payload);
        let read = |cap: Option<&TruthReadCap>| sealed.with_payload(cap, |t| t.get("gravity"));
        let right = TruthReadCap::issue(world("one"), Reader::Runner);
        assert_eq!(read(Some(&right)), Ok(Some(0.91)));

        let elsewhere = TruthReadCap::issue(world("two"), Reader::Runner);
        let instruments = TruthReadCap::issue(world("one"), Reader::Instruments);
        for wrong in [None, Some(&elsewhere), Some(&instruments)] {
            assert_eq!(read(wrong), Err(SealedTruthAccess));
        }
    }
}
