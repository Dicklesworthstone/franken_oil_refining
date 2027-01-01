//! Canonical bytes for every gym-contract type (C0; forl-types `Encoder`, BLAKE3 via `Digest32`).
//!
//! Each value writes exactly one length-delimited field. A record writes its type name, then each field's name and
//! value in declaration order, so a reordered or renamed field changes the bytes and every digest over them. An enum
//! writes its variant name, then the variant's payload.

use forl_qty::Rational;
use forl_types::{
    AccessClass, C1Float, CanonicalRecord, ClockDecl, ClockName, DesignId, Digest32, Encoder,
    PartyId, PassportId, SeatId, SeatScope, SimDurationNs, SimTimeNs, TagId, UnitId, WorkUnits,
    WorldId, WorldIndex,
};
use std::collections::{BTreeMap, BTreeSet};

/// A value with one canonical encoding.
pub trait Canon {
    /// Writes this value as one field of `e`.
    fn canon(&self, e: &mut Encoder);

    /// The value's canonical bytes (one field).
    fn canonical_bytes(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        self.canon(&mut e);
        e.into_bytes()
    }
}

/// Writes one nested field built by `f`.
pub(crate) fn nested(e: &mut Encoder, f: impl FnOnce(&mut Encoder)) {
    let mut inner = Encoder::new();
    f(&mut inner);
    e.field(&inner.into_bytes());
}

/// Writes an enum variant: its name, then its payload fields.
pub(crate) fn variant(e: &mut Encoder, name: &str, f: impl FnOnce(&mut Encoder)) {
    nested(e, |inner| {
        inner.field(name.as_bytes());
        f(inner);
    });
}

macro_rules! canon_be {
    ($($t:ty),*) => {$(
        impl Canon for $t {
            fn canon(&self, e: &mut Encoder) {
                e.field(&self.to_be_bytes());
            }
        }
    )*};
}
canon_be!(u8, u16, u32, u64, i64, i128, u128);

impl Canon for bool {
    fn canon(&self, e: &mut Encoder) {
        e.field(&[u8::from(*self)]);
    }
}

impl Canon for String {
    fn canon(&self, e: &mut Encoder) {
        e.field(self.as_bytes());
    }
}

impl Canon for Rational {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            self.num().canon(inner);
            self.den().get().canon(inner);
        });
    }
}

impl Canon for C1Float {
    fn canon(&self, e: &mut Encoder) {
        self.encode(e);
    }
}

impl Canon for Digest32 {
    fn canon(&self, e: &mut Encoder) {
        e.field(self.as_bytes());
    }
}

impl Canon for SimTimeNs {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

impl Canon for SimDurationNs {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

impl Canon for WorkUnits {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

impl<T: Canon> Canon for Vec<T> {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            (self.len() as u64).canon(inner);
            for item in self {
                item.canon(inner);
            }
        });
    }
}

impl<T: Canon> Canon for BTreeSet<T> {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            (self.len() as u64).canon(inner);
            for item in self {
                item.canon(inner);
            }
        });
    }
}

impl<K: Canon, V: Canon> Canon for BTreeMap<K, V> {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            (self.len() as u64).canon(inner);
            for (k, v) in self {
                k.canon(inner);
                v.canon(inner);
            }
        });
    }
}

impl<T: Canon> Canon for Option<T> {
    fn canon(&self, e: &mut Encoder) {
        match self {
            None => variant(e, "None", |_| {}),
            Some(v) => variant(e, "Some", |inner| v.canon(inner)),
        }
    }
}

impl<A: Canon, B: Canon> Canon for (A, B) {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            self.0.canon(inner);
            self.1.canon(inner);
        });
    }
}

macro_rules! canon_text_id {
    ($($t:ty),*) => {$(
        impl Canon for $t {
            fn canon(&self, e: &mut Encoder) {
                e.field(self.as_str().as_bytes());
            }
        }
    )*};
}
canon_text_id!(
    SeatId, ClockName, UnitId, PassportId, DesignId, WorldId, TagId, PartyId
);

impl Canon for WorldIndex {
    fn canon(&self, e: &mut Encoder) {
        e.field(&self.encode());
    }
}

impl Canon for ClockDecl {
    fn canon(&self, e: &mut Encoder) {
        e.field(&CanonicalRecord::encode(self));
    }
}

impl Canon for AccessClass {
    fn canon(&self, e: &mut Encoder) {
        e.field(&self.encode());
    }
}

impl Canon for SeatScope {
    fn canon(&self, e: &mut Encoder) {
        e.field(&self.encode());
    }
}

/// Defines a record whose fields are all public, with its canonical encoding and its field list (`FIELDS`, in
/// declaration order, for the plan-field goldens).
macro_rules! record {
    ($(#[$m:meta])* pub struct $name:ident { $($(#[$fm:meta])* pub $f:ident : $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name { $($(#[$fm])* pub $f: $t),* }

        impl $name {
            /// Field names in declaration order (the canonical order).
            pub const FIELDS: &'static [&'static str] = &[$(stringify!($f)),*];
        }

        impl $crate::canon::Canon for $name {
            fn canon(&self, e: &mut forl_types::Encoder) {
                $crate::canon::nested(e, |inner| {
                    inner.field(stringify!($name).as_bytes());
                    $(
                        inner.field(stringify!($f).as_bytes());
                        $crate::canon::Canon::canon(&self.$f, inner);
                    )*
                });
            }
        }
    };
}
pub(crate) use record;

/// Defines a validated text token newtype (registry-token characters: ASCII alphanumerics and `-_.:/`, starting and
/// ending alphanumeric).
macro_rules! token {
    ($($(#[$m:meta])* $name:ident),* $(,)?) => {$(
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Parses a token; `None` when it is empty or has a character outside the token set.
            pub fn parse(text: &str) -> Option<Self> {
                $crate::canon::is_token(text).then(|| Self(text.to_owned()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl $crate::canon::Canon for $name {
            fn canon(&self, e: &mut forl_types::Encoder) {
                e.field(self.0.as_bytes());
            }
        }
    )*};
}
pub(crate) use token;

/// Defines a digest-backed reference newtype: a type whose home is above K1 (or is a registry row) enters this crate
/// only as the digest of its canonical record, so the crate keeps its `types, qty, claim` dependencies.
macro_rules! digest_ref {
    ($($(#[$m:meta])* $name:ident),* $(,)?) => {$(
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub forl_types::Digest32);

        impl $crate::canon::Canon for $name {
            fn canon(&self, e: &mut forl_types::Encoder) {
                e.field(self.0.as_bytes());
            }
        }
    )*};
}
pub(crate) use digest_ref;

pub(crate) fn is_token(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphanumeric())
        && text.ends_with(|c: char| c.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:/".contains(&b))
}

/// An opaque, versioned payload over canonical bytes. A variant payload whose content belongs to another bead (an
/// info purchase, a planner-model delta, a handoff body, typed card arguments) is carried as this, so `AgentMove` is
/// closed at M1 without an edge to the E crates; the owner defines the content through a reserved-field rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opaque {
    pub schema: String,
    pub version: u32,
    pub bytes: Vec<u8>,
}

impl Canon for Opaque {
    fn canon(&self, e: &mut Encoder) {
        nested(e, |inner| {
            inner.field(self.schema.as_bytes());
            self.version.canon(inner);
            inner.field(&self.bytes);
        });
    }
}

/// Defines opaque payload newtypes over [`Opaque`].
macro_rules! opaque {
    ($($(#[$m:meta])* $name:ident),* $(,)?) => {$(
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name(pub $crate::canon::Opaque);

        impl $crate::canon::Canon for $name {
            fn canon(&self, e: &mut forl_types::Encoder) {
                self.0.canon(e);
            }
        }
    )*};
}
pub(crate) use opaque;
