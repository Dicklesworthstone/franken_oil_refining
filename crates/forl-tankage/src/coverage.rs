//! Quantity coverage for one tank quality generation and effective specification.
//!
//! This is the physical check primitive used by a release owner. Constructing
//! coverage does not issue a certificate, authorize a product lift or assert a
//! quality result. Refusal 403 belongs to the release/CoA consumer; this module
//! returns typed verdicts and never manufactures that refusal.

use forl_types::{Digest32, Encoder, TankId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoverageError {
    ExceedsStock { covered_fg: u128, stock_fg: u128 },
}

impl std::fmt::Display for CoverageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CoverageError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoverageVerdict {
    Covered {
        remaining_fg: u128,
    },
    WrongTank {
        released: TankId,
        current: TankId,
    },
    StaleGeneration {
        released: u64,
        current: u64,
    },
    SpecMismatch {
        released_spec_digest: Digest32,
        effective_spec_digest: Digest32,
    },
    CoverageExhausted {
        requested_fg: u128,
        remaining_fg: u128,
    },
}

/// Coverage is bound to an exact tank, generation and specification. A physical
/// transaction checks a staged copy and publishes coverage and stock together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseCoverage {
    tank: TankId,
    generation: u64,
    spec_digest: Digest32,
    remaining_fg: u128,
}

impl ReleaseCoverage {
    pub fn new(
        tank: TankId,
        generation: u64,
        spec_digest: Digest32,
        covered_fg: u128,
        stock_fg: u128,
    ) -> Result<Self, CoverageError> {
        if covered_fg > stock_fg {
            return Err(CoverageError::ExceedsStock {
                covered_fg,
                stock_fg,
            });
        }
        Ok(Self {
            tank,
            generation,
            spec_digest,
            remaining_fg: covered_fg,
        })
    }

    pub fn tank(&self) -> &TankId {
        &self.tank
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn spec_digest(&self) -> Digest32 {
        self.spec_digest
    }

    pub fn remaining_fg(&self) -> u128 {
        self.remaining_fg
    }

    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        let Self {
            tank,
            generation,
            spec_digest,
            remaining_fg,
        } = self;
        bytes.field(&tank.encode());
        bytes.field(&generation.to_le_bytes());
        bytes.field(spec_digest.as_bytes());
        bytes.field(&remaining_fg.to_le_bytes());
        Digest32::of(
            "forl.tank-release-coverage.provisional.v1",
            &bytes.into_bytes(),
        )
    }

    /// A pure preflight. The caller supplies the actual apportioned draw mass,
    /// not an unrounded requested fraction of the opening inventory.
    pub fn check(
        &self,
        tank: &TankId,
        generation: u64,
        effective_spec: Digest32,
        requested_fg: u128,
    ) -> CoverageVerdict {
        if tank != &self.tank {
            return CoverageVerdict::WrongTank {
                released: self.tank.clone(),
                current: tank.clone(),
            };
        }
        if generation != self.generation {
            return CoverageVerdict::StaleGeneration {
                released: self.generation,
                current: generation,
            };
        }
        if effective_spec != self.spec_digest {
            return CoverageVerdict::SpecMismatch {
                released_spec_digest: self.spec_digest,
                effective_spec_digest: effective_spec,
            };
        }
        if requested_fg > self.remaining_fg {
            return CoverageVerdict::CoverageExhausted {
                requested_fg,
                remaining_fg: self.remaining_fg,
            };
        }
        CoverageVerdict::Covered {
            remaining_fg: self.remaining_fg - requested_fg,
        }
    }

    /// Check and spend in one exclusive operation. Rejected checks change no
    /// field. A farm must stage this together with the physical withdrawal so
    /// a later destination, heel or segregation refusal cannot spend coverage.
    pub fn consume(
        &mut self,
        tank: &TankId,
        generation: u64,
        effective_spec: Digest32,
        requested_fg: u128,
    ) -> CoverageVerdict {
        let verdict = self.check(tank, generation, effective_spec, requested_fg);
        if let CoverageVerdict::Covered { remaining_fg } = &verdict {
            self.remaining_fg = *remaining_fg;
        }
        verdict
    }

    /// An ordinary physical draw also spends the released quantity that leaves
    /// the well-mixed stock, even when that draw did not demand a release. It
    /// cannot make coverage negative and does not renew a stale generation.
    pub(crate) fn reduce_for_draw(&mut self, withdrawn_fg: u128) {
        self.remaining_fg = self.remaining_fg.saturating_sub(withdrawn_fg);
    }

    pub(crate) fn limit_to_stock(&mut self, stock_fg: u128) {
        self.remaining_fg = self.remaining_fg.min(stock_fg);
    }
}
