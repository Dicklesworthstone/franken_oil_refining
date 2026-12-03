//! Supplied incompressible-solid caloric law for actual stored material.
//!
//! Constant density and heat capacity are explicit approximations over a
//! declared box. This is suitable for a characterized catalyst-coke inventory;
//! it does not relabel flowing enthalpy as stored internal energy.

use crate::caloric::{CaloricDomain, CaloricError};
use crate::{
    EnthalpyReferenceId, FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy,
    StoredInternalEnergy, TotalEnthalpy,
};
use forl_stream::energy::StoredEnergyPort;
use forl_stream::{AtomicWeights, ComponentLayout, StreamInventory};

#[derive(Clone, Copy, Debug)]
pub struct SolidCaloricCoefficients {
    pub reference_temperature_k: f64,
    pub reference_pressure_pa: f64,
    /// Specific enthalpy already transformed to the declared formation basis.
    pub reference_enthalpy_j_per_kg: f64,
    pub heat_capacity_j_per_kg_k: f64,
    pub density_kg_per_m3: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct SolidCaloricCard {
    reference: EnthalpyReferenceId,
    coefficients: SolidCaloricCoefficients,
    domain: CaloricDomain,
}

#[derive(Clone, Copy, Debug)]
pub struct SolidCaloricEvaluation {
    pub mass_fg: u128,
    pub enthalpy: TotalEnthalpy,
    pub internal_energy: StoredInternalEnergy,
    pub pressure_volume_j: u64,
    pub heat_capacity_j_per_k: f64,
    pub unrounded_internal_energy_j: f64,
    pub rounding_residual_j: f64,
}

fn joules(value: f64) -> Result<i64, CaloricError> {
    let rounded = value.round_ties_even();
    if rounded.is_finite() && rounded >= i64::MIN as f64 && rounded < -(i64::MIN as f64) {
        Ok(rounded as i64)
    } else {
        Err(CaloricError::ArithmeticOverflow)
    }
}

impl SolidCaloricCard {
    pub fn new(
        reference: EnthalpyReferenceId,
        coefficients: SolidCaloricCoefficients,
        domain: CaloricDomain,
    ) -> Result<Self, CaloricError> {
        let d = domain;
        if ![
            d.minimum_temperature_k,
            d.maximum_temperature_k,
            d.minimum_pressure_pa,
            d.maximum_pressure_pa,
        ]
        .into_iter()
        .all(|value| value.is_finite() && value > 0.0)
            || d.minimum_temperature_k > d.maximum_temperature_k
            || d.minimum_pressure_pa > d.maximum_pressure_pa
        {
            return Err(CaloricError::InvalidDomain);
        }
        let c = coefficients;
        if !c.reference_temperature_k.is_finite()
            || !(d.minimum_temperature_k..=d.maximum_temperature_k)
                .contains(&c.reference_temperature_k)
            || !c.reference_pressure_pa.is_finite()
            || !(d.minimum_pressure_pa..=d.maximum_pressure_pa).contains(&c.reference_pressure_pa)
            || !c.reference_enthalpy_j_per_kg.is_finite()
            || !c.heat_capacity_j_per_kg_k.is_finite()
            || c.heat_capacity_j_per_kg_k <= 0.0
            || !c.density_kg_per_m3.is_finite()
            || c.density_kg_per_m3 <= 0.0
        {
            return Err(CaloricError::InvalidCoefficients);
        }
        for temperature in [d.minimum_temperature_k, d.maximum_temperature_k] {
            let sensible = c.heat_capacity_j_per_kg_k * (temperature - c.reference_temperature_k);
            let u = c.reference_enthalpy_j_per_kg + sensible
                - c.reference_pressure_pa / c.density_kg_per_m3;
            if !sensible.is_finite()
                || !u.is_finite()
                || !(u + d.maximum_pressure_pa / c.density_kg_per_m3).is_finite()
            {
                return Err(CaloricError::InvalidCoefficients);
            }
        }
        Ok(Self {
            reference,
            coefficients,
            domain,
        })
    }

    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }
    pub fn coefficients(&self) -> SolidCaloricCoefficients {
        self.coefficients
    }
    pub fn domain(&self) -> CaloricDomain {
        self.domain
    }

    pub fn identity_bytes(&self) -> Vec<u8> {
        let mut bytes = b"forl.solid-caloric.provisional.v1".to_vec();
        bytes.extend_from_slice(self.reference.0.as_bytes());
        let c = self.coefficients;
        let d = self.domain;
        for value in [
            c.reference_temperature_k,
            c.reference_pressure_pa,
            c.reference_enthalpy_j_per_kg,
            c.heat_capacity_j_per_kg_k,
            c.density_kg_per_m3,
            d.minimum_temperature_k,
            d.maximum_temperature_k,
            d.minimum_pressure_pa,
            d.maximum_pressure_pa,
        ] {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
        bytes
    }

    /// h = h_ref + cp (T - T_ref) + (P - P_ref) / rho; u = h - P/rho.
    /// Actual complete mass includes molecular carries, traces and ash. The
    /// reference and current PV terms are each quantized once; the same current
    /// PV enters H and U, preserving pressure-independent U at integer grain.
    pub fn evaluate(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        weights: &AtomicWeights,
        temperature_k: f64,
        pressure_pa: f64,
    ) -> Result<SolidCaloricEvaluation, CaloricError> {
        let d = self.domain;
        if !(d.minimum_temperature_k..=d.maximum_temperature_k).contains(&temperature_k)
            || !(d.minimum_pressure_pa..=d.maximum_pressure_pa).contains(&pressure_pa)
        {
            return Err(CaloricError::OutsideDomain);
        }
        let elements = inventory
            .elements(layout)
            .map_err(CaloricError::Inventory)?;
        let mass_fg = u128::try_from(
            weights
                .mass_fg(&elements)
                .map_err(CaloricError::Inventory)?,
        )
        .map_err(|_| CaloricError::ArithmeticOverflow)?;
        let mass_kg = mass_fg as f64 / 1e18;
        let c = self.coefficients;
        let formation = mass_kg * c.reference_enthalpy_j_per_kg;
        let heat_capacity_j_per_k = mass_kg * c.heat_capacity_j_per_kg_k;
        let sensible = heat_capacity_j_per_k * (temperature_k - c.reference_temperature_k);
        let volume_m3 = mass_kg / c.density_kg_per_m3;
        let reference_pv = volume_m3 * c.reference_pressure_pa;
        let pressure_volume_j = u64::try_from(joules(volume_m3 * pressure_pa)?)
            .map_err(|_| CaloricError::ArithmeticOverflow)?;
        let reference_pv_j = joules(reference_pv)?;
        let correction_j =
            i64::try_from(i128::from(pressure_volume_j) - i128::from(reference_pv_j))
                .map_err(|_| CaloricError::ArithmeticOverflow)?;
        let enthalpy = TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(self.reference, joules(formation)?),
            SensibleEnthalpy::on_reference(self.reference, joules(sensible)?),
            ResidualEnthalpy::on_reference(self.reference, correction_j),
            self.reference,
        )
        .map_err(CaloricError::Enthalpy)?;
        let internal_energy =
            StoredInternalEnergy::from_total_enthalpy(enthalpy, pressure_volume_j)
                .map_err(CaloricError::Enthalpy)?;
        let unrounded_internal_energy_j = formation + sensible - reference_pv;
        if !heat_capacity_j_per_k.is_finite() || !unrounded_internal_energy_j.is_finite() {
            return Err(CaloricError::ArithmeticOverflow);
        }
        let stored_j = internal_energy
            .stored_energy_on(self.reference)
            .map_err(CaloricError::Reference)?;
        Ok(SolidCaloricEvaluation {
            mass_fg,
            enthalpy,
            internal_energy,
            pressure_volume_j,
            heat_capacity_j_per_k,
            unrounded_internal_energy_j,
            rounding_residual_j: stored_j as f64 - unrounded_internal_energy_j,
        })
    }
}
