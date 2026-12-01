//! Typed extensive enthalpy terms on a declared §55.3 formation reference.
//! An adapter supplies the resolved reference digest and step-integrated
//! energies. Evaluating or transforming a source datum requires a separate
//! property package and its admitted transform.
#![forbid(unsafe_code)]

pub use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId};
use forl_stream::energy::{FlowEnthalpyPort, StoredEnergyPort};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Term {
    reference: EnthalpyReferenceId,
    joules: i64,
}

impl Term {
    fn on(self, expected: EnthalpyReferenceId) -> Result<i64, EnergyReferenceMismatch> {
        if self.reference == expected {
            Ok(self.joules)
        } else {
            Err(EnergyReferenceMismatch {
                expected,
                actual: self.reference,
            })
        }
    }
}

macro_rules! enthalpy_term {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name(Term);

        impl $name {
            pub fn on_reference(reference: EnthalpyReferenceId, joules: i64) -> Self {
                Self(Term { reference, joules })
            }
        }
    };
}

enthalpy_term!(
    /// Reference-state formation enthalpy for the material.
    FormationEnthalpy
);
enthalpy_term!(
    /// Sensible change from the declared reference state.
    SensibleEnthalpy
);
enthalpy_term!(
    /// Latent and nonideal departures; included once in the total.
    ResidualEnthalpy
);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnthalpyError {
    Reference(EnergyReferenceMismatch),
    Overflow,
}

impl From<EnergyReferenceMismatch> for EnthalpyError {
    fn from(error: EnergyReferenceMismatch) -> Self {
        Self::Reference(error)
    }
}

/// A single composition of the three thermochemical terms. Its only portable
/// flow value is the sum on the requested reference.
///
/// ```compile_fail
/// use forl_thermo_bridge::{ResidualEnthalpy, TotalEnthalpy};
/// fn double_count(total: TotalEnthalpy, latent: ResidualEnthalpy) -> TotalEnthalpy {
///     total + latent
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TotalEnthalpy(Term);

impl TotalEnthalpy {
    /// Combine complete stream enthalpies on one reference, without adding
    /// sensible or latent terms a second time.
    pub fn sum(reference: EnthalpyReferenceId, terms: &[Self]) -> Result<Self, EnthalpyError> {
        let mut total = 0i128;
        for term in terms {
            total = total
                .checked_add(i128::from(term.0.on(reference)?))
                .ok_or(EnthalpyError::Overflow)?;
        }
        let joules = i64::try_from(total).map_err(|_| EnthalpyError::Overflow)?;
        Ok(Self(Term { reference, joules }))
    }

    pub fn compose(
        formation: FormationEnthalpy,
        sensible: SensibleEnthalpy,
        residual: ResidualEnthalpy,
        reference: EnthalpyReferenceId,
    ) -> Result<Self, EnthalpyError> {
        let total = i128::from(formation.0.on(reference)?)
            + i128::from(sensible.0.on(reference)?)
            + i128::from(residual.0.on(reference)?);
        let joules = i64::try_from(total).map_err(|_| EnthalpyError::Overflow)?;
        Ok(Self(Term { reference, joules }))
    }
}

impl FlowEnthalpyPort for TotalEnthalpy {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        self.0.on(reference)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StoredInternalEnergy(Term);

impl StoredInternalEnergy {
    /// U = H − PV for the same inventory, pressure and volume.
    pub fn from_total_enthalpy(
        enthalpy: TotalEnthalpy,
        pressure_volume_j: u64,
    ) -> Result<Self, EnthalpyError> {
        let energy = i128::from(enthalpy.0.joules) - i128::from(pressure_volume_j);
        let joules = i64::try_from(energy).map_err(|_| EnthalpyError::Overflow)?;
        Ok(Self(Term {
            reference: enthalpy.0.reference,
            joules,
        }))
    }
}

impl StoredEnergyPort for StoredInternalEnergy {
    fn stored_energy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        self.0.on(reference)
    }
}

pub mod vapor_pressure;

pub mod flash;

pub mod caloric;
