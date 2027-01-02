//! What a refusal of the lifted code is called in FORL.
//!
//! The lifted files say `RefusalCode::NonIdentifiableAttribution104`, and 104 is the mining project's number. Nobody outside sees it: [`RefusalCode::forl`] is the
//! one table between the two, and whatever a refusal prints or carries comes from it. Comments in the lifted files still name the mining codes.

use forl_types::RegistryError;
use std::fmt;

/// The names that the lifted code uses, and two that it did not need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalCode {
    /// A period that fails the test for gross errors at its closing.
    Conservation101,
    /// A balance across a tank whose change of stock nobody measured.
    SupportMismatch102,
    /// A grade that somebody wants to reconcile as if it were a mass.
    NonAdditiveAverage103,
    /// Causes that the measurements cannot tell apart.
    NonIdentifiableAttribution104,
    /// A factor without the version of its definition, or an input that says too little.
    UndeclaredUnitBasisOrTz107,
    /// A factor as a plug, or a number outside its range.
    OutsidePhysicalDomain109,
    /// Too few balances.
    NoClaimInDomain201,
    /// Arithmetic that cannot prove itself.
    NumericalCertificateFailed207,
    /// A certificate that somebody changed.
    DigestMismatch505,
    /// More work than was declared.
    BudgetExhausted,
    /// No work declared.
    BudgetUndeclared,
}

impl RefusalCode {
    pub const ALL: [Self; 11] = [
        Self::Conservation101,
        Self::SupportMismatch102,
        Self::NonAdditiveAverage103,
        Self::NonIdentifiableAttribution104,
        Self::UndeclaredUnitBasisOrTz107,
        Self::OutsidePhysicalDomain109,
        Self::NoClaimInDomain201,
        Self::NumericalCertificateFailed207,
        Self::DigestMismatch505,
        Self::BudgetExhausted,
        Self::BudgetUndeclared,
    ];

    /// FORL's code (plan section 27.9).
    pub const fn forl(self) -> u16 {
        match self {
            Self::Conservation101 => 210,
            Self::SupportMismatch102 | Self::NoClaimInDomain201 => 201,
            Self::NonAdditiveAverage103 => 114,
            Self::NonIdentifiableAttribution104 => 205,
            Self::UndeclaredUnitBasisOrTz107 => 506,
            Self::OutsidePhysicalDomain109 => 115,
            Self::NumericalCertificateFailed207 => 107,
            Self::DigestMismatch505 => 505,
            Self::BudgetExhausted => 903,
            Self::BudgetUndeclared => 919,
        }
    }

    /// The code as it is printed.
    pub fn as_str(self) -> String {
        format!("FORL-REF-{}", self.forl())
    }
}

/// Why the lifted code would not go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// As it is printed.
    pub code: String,
    pub what: String,
    kind: RefusalCode,
}

impl Refusal {
    pub fn new(kind: RefusalCode, what: impl Into<String>) -> Self {
        Self {
            code: kind.as_str(),
            what: what.into(),
            kind,
        }
    }

    pub const fn kind(&self) -> RefusalCode {
        self.kind
    }

    /// With the exit, the class and the remedy that the catalogue gives it.
    pub fn registered(&self) -> Result<forl_types::Refusal, RegistryError> {
        forl_types::Refusal::new(self.kind.forl(), None, "forl-recon", self.what.clone())
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.what)
    }
}

impl std::error::Error for Refusal {}
