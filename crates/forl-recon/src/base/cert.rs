//! What a certificate says of its inputs. Parts lifted from fmine-core@a99a6eccb5, `crates/fmine-core/src/cert.rs` (MIT with the OpenAI/Anthropic rider): these
//! two types. The envelope around a certificate belongs to mining's own verifier and stays there.

use crate::base::hash::Digest32;

/// Determinism class declared by a certified computation (plan §29.2, `PO-BED-9`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum DeterminismClass {
    /// Bit-identical across x86_64, aarch64, and wasm32 (`PO-NUM-2`).
    BitwisePortable = 1,
    /// Bit-identical on a pinned ISA / toolchain revision.
    DeterministicPerIsa = 2,
    /// Exact integer / rational arithmetic (bit-identical everywhere).
    Exact = 3,
    /// Seeded stochastic simulation (`Philox4x32-10` stream keyed by `seed_root`).
    StatisticalSeeded = 4,
}

impl DeterminismClass {
    /// Stable wire tag (`1..=4`).
    #[must_use]
    pub const fn tag(self) -> u8 {
        self as u8
    }

    /// Stable canonical string name matching plan §29.2.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BitwisePortable => "BitwisePortable",
            Self::DeterministicPerIsa => "DeterministicPerIsa",
            Self::Exact => "Exact",
            Self::StatisticalSeeded => "StatisticalSeeded",
        }
    }
}

/// One element of a certificate's content-addressed input closure (`role`, `locator`, `sha256`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InputDigest {
    /// Semantic role of the input (e.g. `"workbook"`, `"registry"`, `"block_model"`).
    pub role: String,
    /// Relative path, URI, or canonical locator for the input artifact.
    pub locator: String,
    /// SHA-256 digest of the input bytes.
    pub sha256: Digest32,
}

impl InputDigest {
    /// Construct a new [`InputDigest`].
    #[must_use]
    pub fn new(role: impl Into<String>, locator: impl Into<String>, sha256: Digest32) -> Self {
        Self {
            role: role.into(),
            locator: locator.into(),
            sha256,
        }
    }
}
