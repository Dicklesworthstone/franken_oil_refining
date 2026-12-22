//! The six gases of a steam reformer, from FrankenSim: heat content, free energy, viscosity, conductivity and diffusivity.
//!
//! Heat and free energy are the polynomials of [`crate::gas`]. The rest is the kinetic theory of dilute gases
//! (`fs-thermochem::transport::kinetic`): Chapman and Enskog's first approximation, the collision integrals of Neufeld,
//! Janzen and Aziz (1972), Wilke's mixing rule for viscosity and an Eucken estimate of conductivity. Nothing in it is
//! fitted to a reformer.
//!
//! The theory takes every molecule as round and nonpolar, and steam is neither. `tests/reforming.rs` holds each gas against
//! NASA's fits of measured values.

use crate::gas::{GasData, GasError, refused, within};
use forl_qty::fs_boundary::{Length, Pressure, Temperature};
use fs_thermochem::equilibrium::composition::IdealGasEquilibriumV1;
use fs_thermochem::transport::kinetic::{
    KineticGasTransportV1, KineticTransportDomainV1, LennardJonesSpeciesV1,
};
use fs_thermochem::{ChargeVector, ElementalMatrix, SpeciesId};

/// The order of every [`PerGas`]. It is also FrankenSim's.
pub const GASES: [&str; 6] = ["CH4", "CO", "CO2", "H2", "H2O", "N2"];
pub type PerGas = [f64; GASES.len()];

/// Collision diameter in ångström and well depth in kelvin: `gri30.yaml` of Cantera 3.2.0, the file FrankenSim names as the
/// source of its polynomials.
const COLLISIONS: [[f64; 2]; GASES.len()] = [
    [3.746, 141.4],
    [3.65, 98.1],
    [3.763, 244.0],
    [2.92, 38.0],
    [2.605, 572.4],
    [3.621, 97.53],
];

pub const TEMPERATURE_RANGE_K: [f64; 2] = [500.0, 1400.0];
/// The theory is one of dilute gases and says nothing about the crowding of molecules at pressure.
pub const PRESSURE_RANGE_PA: [f64; 2] = [1.0e5, 5.0e6];

/// Per mole, heats of formation included, at a pressure of [`crate::gas::REFERENCE_PRESSURE_PA`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caloric {
    pub heat_capacity_j_k: PerGas,
    pub enthalpy_j: PerGas,
    pub gibbs_j: PerGas,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transport {
    /// Of the mixture, in Pa s and W/(m K).
    pub viscosity: f64,
    pub conductivity: f64,
    /// Of each gas alone.
    pub pure_viscosity: PerGas,
    pub pure_conductivity: PerGas,
    /// Of each pair, in m²/s. Zero on the diagonal.
    pub diffusivity: [PerGas; GASES.len()],
}

#[derive(Clone, Debug)]
pub struct ReformingGas(KineticGasTransportV1);

impl ReformingGas {
    pub fn new(gas: &GasData) -> Result<Self, GasError> {
        let bank = gas.bank();
        let known = bank.elemental_matrix();
        let mut ids = Vec::new();
        let mut models = Vec::new();
        let mut atoms = vec![Vec::new(); known.row_count()];
        let mut collisions = Vec::new();
        for (name, [diameter, depth]) in GASES.into_iter().zip(COLLISIONS) {
            let id = SpeciesId::new(name).map_err(refused)?;
            let column = known
                .species()
                .iter()
                .position(|species| *species == id)
                .ok_or_else(|| GasError::UnknownSpecies(name.to_owned()))?;
            for (row, atoms) in atoms.iter_mut().enumerate() {
                atoms.push(known.get(row, column).unwrap_or(0));
            }
            models.push(bank.models()[column].clone());
            collisions.push(
                LennardJonesSpeciesV1::new(
                    id.clone(),
                    Length::new(diameter * 1e-10),
                    Temperature::new(depth),
                )
                .map_err(refused)?,
            );
            ids.push(id);
        }
        let (elements, atoms) = known
            .elements()
            .iter()
            .cloned()
            .zip(atoms)
            .filter(|(_, row)| row.iter().any(|count| *count > 0))
            .unzip();
        let elemental = ElementalMatrix::new(elements, ids.clone(), atoms).map_err(refused)?;
        let charges = ChargeVector::new(ids, vec![0; GASES.len()]).map_err(refused)?;
        let six = IdealGasEquilibriumV1::new(elemental, charges, models)?;
        let [minimum_temperature_k, maximum_temperature_k] = TEMPERATURE_RANGE_K;
        let [minimum_pressure_pa, maximum_pressure_pa] = PRESSURE_RANGE_PA;
        let domain = KineticTransportDomainV1 {
            minimum_temperature_k,
            maximum_temperature_k,
            minimum_pressure_pa,
            maximum_pressure_pa,
        };
        KineticGasTransportV1::new(six, "forl-reforming-gas", 1, collisions, domain, || false)
            .map(Self)
            .map_err(refused)
    }

    /// Kilograms per mole.
    pub fn molar_mass(&self) -> PerGas {
        let models = self.0.thermodynamics().models();
        std::array::from_fn(|i| models[i].molar_mass().value())
    }

    pub fn caloric(&self, kelvin: f64) -> Result<Caloric, GasError> {
        let kelvin = Temperature::new(within("temperature_k", kelvin, TEMPERATURE_RANGE_K)?);
        let mut found = Caloric {
            heat_capacity_j_k: [0.0; GASES.len()],
            enthalpy_j: [0.0; GASES.len()],
            gibbs_j: [0.0; GASES.len()],
        };
        for (i, model) in self.0.thermodynamics().models().iter().enumerate() {
            let at = model.evaluate_properties(kelvin).map_err(refused)?;
            found.heat_capacity_j_k[i] = at.cp().value();
            found.enthalpy_j[i] = at.h().value();
            found.gibbs_j[i] = at.g().value();
        }
        Ok(found)
    }

    /// `moles` in any unit: only their ratios count. A solver's small step below zero counts as none.
    pub fn transport(
        &self,
        kelvin: f64,
        pascal: f64,
        moles: &PerGas,
    ) -> Result<Transport, GasError> {
        let kelvin = within("temperature_k", kelvin, TEMPERATURE_RANGE_K)?;
        let pascal = within("pressure_pa", pascal, PRESSURE_RANGE_PA)?;
        let moles = moles.map(|mol| mol.max(0.0));
        let total: f64 = moles.iter().sum();
        let mut buffer = self.0.workspace().map_err(refused)?;
        let found = self
            .0
            .evaluate(
                Temperature::new(kelvin),
                Pressure::new(pascal),
                &moles.map(|mol| mol / total),
                &mut buffer,
                || false,
            )
            .map_err(refused)?;
        let pairs = found.binary_diffusivities();
        Ok(Transport {
            viscosity: found.dynamic_viscosity().value(),
            conductivity: found.thermal_conductivity().value(),
            pure_viscosity: std::array::from_fn(|i| found.pure_viscosities()[i]),
            pure_conductivity: std::array::from_fn(|i| found.pure_conductivities()[i]),
            diffusivity: std::array::from_fn(|i| {
                std::array::from_fn(|j| pairs[i * GASES.len() + j])
            }),
        })
    }
}
