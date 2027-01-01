//! Real gases: equilibrium, enthalpy and reaction constants, evaluated by FrankenSim's `fs-thermochem`.
//!
//! The data are the 53 species of GRI-Mech 3.0 with their NASA polynomials, as published with Cantera 3.2.0 and carried by
//! FrankenSim. Everything here is an ideal gas: no solid carbon, no liquid water, no sulfur species, no real-gas
//! departure. A caller near any of those needs another model.

use forl_basis::{ComponentIx, ComponentLayout, LayoutError};
use forl_qty::det;
use forl_qty::fs_boundary::{Amount, Pressure, Temperature};
use fs_thermochem::equilibrium::IdealGasReactionEquilibriumV1;
use fs_thermochem::equilibrium::composition::{
    CompositionEquilibriumErrorV1, EquilibriumSolveV1, IdealGasEquilibriumV1,
};
use fs_thermochem::kinetics::gri30::{
    Gri30Calorics, MAXIMUM_TEMPERATURE_K, MINIMUM_TEMPERATURE_K, cantera_gri30,
};
use fs_thermochem::{ReactionId, SpeciesId, StoichiometricMatrix, verify_conservation};
use std::fmt;

/// The elements of GRI-Mech 3.0 and their atomic numbers.
const GRI_ELEMENTS: [(&str, u8); 5] = [("H", 1), ("C", 6), ("N", 7), ("O", 8), ("Ar", 18)];
/// Pressure of the standard state behind every constant this module returns: one atmosphere.
pub const REFERENCE_PRESSURE_PA: f64 = 101_325.0;

#[derive(Clone, Debug, PartialEq)]
pub enum GasError {
    /// A temperature the source polynomials do not cover, or a pressure that is not positive.
    OutsideDomain {
        variable: &'static str,
        value: f64,
        supported: [f64; 2],
    },
    UnknownSpecies(String),
    /// A cut or a lump was to be a molecule.
    Layout(LayoutError),
    /// The layout has a molecule there with other atoms than this gas.
    OtherAtoms(String),
    NoConvergence {
        iterations: usize,
    },
    /// Any other refusal of FrankenSim's, in its own words. An unbalanced reaction ends here.
    Refused(String),
}

impl GasError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideDomain { .. } => Some(106),
            Self::NoConvergence { .. } => Some(107),
            Self::Layout(error) => error.refusal_code(),
            Self::UnknownSpecies(_) | Self::OtherAtoms(_) | Self::Refused(_) => None,
        }
    }
}

impl fmt::Display for GasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideDomain {
                variable,
                value,
                supported: [low, high],
            } => write!(f, "{variable} {value} outside [{low}, {high}]"),
            Self::UnknownSpecies(name) => write!(f, "no gas data for {name}"),
            Self::Layout(error) => write!(f, "no molecule: {error:?}"),
            Self::OtherAtoms(name) => write!(f, "the slot has other atoms than {name}"),
            Self::NoConvergence { iterations } => {
                write!(
                    f,
                    "gas equilibrium did not close in {iterations} iterations"
                )
            }
            Self::Refused(reason) => write!(f, "fs-thermochem: {reason}"),
        }
    }
}

impl std::error::Error for GasError {}

pub(crate) fn refused(error: impl fmt::Display) -> GasError {
    GasError::Refused(error.to_string())
}

impl From<CompositionEquilibriumErrorV1> for GasError {
    fn from(error: CompositionEquilibriumErrorV1) -> Self {
        match error {
            CompositionEquilibriumErrorV1::UnknownFeedSpecies(id) => {
                Self::UnknownSpecies(id.as_str().to_owned())
            }
            CompositionEquilibriumErrorV1::NoConvergence { iterations, .. } => {
                Self::NoConvergence { iterations }
            }
            other => refused(other),
        }
    }
}

pub(crate) fn within(
    variable: &'static str,
    value: f64,
    supported: [f64; 2],
) -> Result<f64, GasError> {
    if (supported[0]..=supported[1]).contains(&value) {
        Ok(value)
    } else {
        Err(GasError::OutsideDomain {
            variable,
            value,
            supported,
        })
    }
}

fn temperature(kelvin: f64) -> Result<Temperature, GasError> {
    let covered = [MINIMUM_TEMPERATURE_K, MAXIMUM_TEMPERATURE_K];
    within("temperature_k", kelvin, covered).map(Temperature::new)
}

fn moles(gas: &[(&str, f64)]) -> Result<Vec<(SpeciesId, Amount)>, GasError> {
    gas.iter()
        .map(|&(name, mol)| Ok((SpeciesId::new(name).map_err(refused)?, Amount::new(mol))))
        .collect()
}

/// A gas at chemical equilibrium.
#[derive(Clone, Debug, PartialEq)]
pub struct GasState {
    /// Species and moles, in FrankenSim's order.
    pub species: Vec<(String, f64)>,
    /// Enthalpy with heats of formation included, on the reference of [`GasData::enthalpy_j`].
    pub enthalpy_j: f64,
}

impl GasState {
    /// Moles of one species; zero when the elements fed cannot form it or it has no data.
    pub fn mol(&self, species: &str) -> f64 {
        self.species
            .iter()
            .find(|(name, _)| name == species)
            .map_or(0.0, |(_, mol)| *mol)
    }
}

/// Species data and equilibrium solver. Building one parses 53 species and 325 reactions, so build it once.
#[derive(Clone, Debug)]
pub struct GasData(IdealGasEquilibriumV1);

impl GasData {
    pub fn gri30() -> Result<Self, GasError> {
        // Continuous: enthalpy must not jump where the two polynomials of a species meet.
        cantera_gri30(Gri30Calorics::ContinuousAt300K)
            .map(|mechanism| Self(mechanism.thermodynamics().clone()))
            .map_err(refused)
    }

    pub(crate) fn bank(&self) -> &IdealGasEquilibriumV1 {
        &self.0
    }

    /// [`Self::equilibrium`] of the material in some slots of a layout, each with the name of its gas here. A cut or a lump has no formula that a reactor
    /// could take apart, so it is refused with 917, and a gas with other atoms than its slot is refused too.
    pub fn equilibrium_of(
        &self,
        temperature_k: f64,
        pressure_pa: f64,
        layout: &ComponentLayout,
        feed: &[(ComponentIx, &str, f64)],
    ) -> Result<GasState, GasError> {
        let matrix = self.0.elemental_matrix();
        for &(slot, name, _) in feed {
            let atoms = layout.bind_species(slot).map_err(GasError::Layout)?.atoms;
            let species = SpeciesId::new(name).map_err(refused)?;
            if !matrix.species().contains(&species) {
                return Err(GasError::UnknownSpecies(name.to_owned()));
            }
            let here = |z: u8| atoms.iter().find(|row| row.0 == z).map_or(0, |row| row.1);
            let same = matrix.elements().iter().all(|element| {
                let there = matrix.count(element, &species);
                let z = GRI_ELEMENTS.iter().find(|row| row.0 == element.as_str());
                z.is_some_and(|row| there == Some(i128::from(here(row.1))))
            });
            let known = |z: u8| GRI_ELEMENTS.iter().any(|row| row.1 == z);
            if !same || !atoms.iter().all(|row| known(row.0)) {
                return Err(GasError::OtherAtoms(name.to_owned()));
            }
        }
        let feed: Vec<_> = feed.iter().map(|&(_, name, mol)| (name, mol)).collect();
        self.equilibrium(temperature_k, pressure_pa, &feed)
    }

    /// The gas of least Gibbs energy that `feed` (species, mol) can become at this temperature and pressure.
    pub fn equilibrium(
        &self,
        temperature_k: f64,
        pressure_pa: f64,
        feed: &[(&str, f64)],
    ) -> Result<GasState, GasError> {
        let pressure = within("pressure_pa", pressure_pa, [f64::MIN_POSITIVE, f64::MAX])?;
        let found = self.0.equilibrate_tp(
            temperature(temperature_k)?,
            Pressure::new(pressure),
            &moles(feed)?,
            EquilibriumSolveV1::default(),
            || false,
        )?;
        Ok(GasState {
            species: found
                .species()
                .iter()
                .map(|s| (s.species.as_str().to_owned(), s.amount.value()))
                .collect(),
            enthalpy_j: found.enthalpy().value(),
        })
    }

    /// Enthalpy of an unreacted gas, heats of formation included. Two calls differ by the heat a process needs.
    pub fn enthalpy_j(&self, temperature_k: f64, gas: &[(&str, f64)]) -> Result<f64, GasError> {
        Ok(self
            .0
            .feed_enthalpy(temperature(temperature_k)?, &moles(gas)?, || false)?
            .value())
    }

    /// Kp itself.
    pub fn constant(&self, temperature_k: f64, reaction: &[(&str, i128)]) -> Result<f64, GasError> {
        Ok(det::exp(self.log_k(temperature_k, reaction)?))
    }

    /// ln Kp of a reaction, activities in atmospheres. Coefficients are negative for what is consumed. FrankenSim proves
    /// that atoms balance before it evaluates anything.
    pub fn log_k(&self, temperature_k: f64, reaction: &[(&str, i128)]) -> Result<f64, GasError> {
        let temperature = temperature(temperature_k)?;
        let elemental = self.0.elemental_matrix();
        let mut column = vec![vec![0]; elemental.species().len()];
        let mut active = Vec::with_capacity(reaction.len());
        for &(name, coefficient) in reaction {
            let row = elemental
                .species()
                .iter()
                .position(|id| id.as_str() == name)
                .ok_or_else(|| GasError::UnknownSpecies(name.to_owned()))?;
            column[row][0] = coefficient;
            active.push(self.0.models()[row].clone());
        }
        let id = ReactionId::new("reaction").map_err(refused)?;
        let matrix =
            StoichiometricMatrix::new(elemental.species().to_vec(), vec![id.clone()], column)
                .map_err(refused)?;
        let balanced =
            verify_conservation(elemental, &matrix, self.0.charge_vector()).map_err(refused)?;
        IdealGasReactionEquilibriumV1::new(matrix, balanced, id, active)
            .and_then(|law| law.evaluate(temperature))
            .map(|found| found.log_equilibrium_constant().value())
            .map_err(refused)
    }
}
