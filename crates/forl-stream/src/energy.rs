//! Read-only projection of energy ports for consumers below the thermo bridge.
//! The referenced definition and conversion of source data belong to §55.3.

use forl_types::Digest32;

/// Digest of the declared reference definition (including the formation table,
/// compound and element phase conventions, reference T/P and HHV/LHV choice).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnthalpyReferenceId(pub Digest32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyReferenceMismatch {
    pub expected: EnthalpyReferenceId,
    pub actual: EnthalpyReferenceId,
}

impl EnergyReferenceMismatch {
    pub const CODE: u16 = 924;
    pub const SUBCASE: &'static str = "energy_reference_mismatch";
}

/// Extensive total flow enthalpy for the complete step, in joules. An adapter
/// must check the source reference before returning a number on the requested
/// reference. An untransformed foreign datum propagates a reference mismatch.
pub trait FlowEnthalpyPort {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch>;
}

/// Internal energy of stored material at an instant, in joules, on the
/// requested reference. In an unsteady control volume the inventory is U,
/// while enthalpy H carried by a material stream includes its flow work.
pub trait StoredEnergyPort {
    fn stored_energy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch>;
}
