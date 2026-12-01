//! Explicit H2S/COS screens on the actual LPG product. These are acid-gas limits,
//! not a certificate for unmodeled vapor pressure, water or other LPG properties.
use super::{GasPlantError, MolarBasis, material};
use forl_stream::{AtomicWeights, ComponentIx, ComponentLayout, MaterialAmount, StreamInventory};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct AcidGasLimits {
    pub hydrogen_sulfide: ComponentIx,
    pub carbonyl_sulfide: ComponentIx,
    pub maximum_h2s_mole_fraction: f64,
    pub maximum_cos_mole_fraction: f64,
}

#[derive(Debug)]
pub struct AcidGasScreen {
    pub product_amount_nmol: u128,
    pub h2s_mole_fraction: f64,
    pub cos_mole_fraction: f64,
    pub h2s_passed: bool,
    pub cos_passed: bool,
}

impl AcidGasScreen {
    pub fn passed(&self) -> bool {
        self.h2s_passed && self.cos_passed
    }
}

/// Every active product component needs a molar basis. Empty products cannot pass
/// a product specification. H2S and COS identities are checked against layout formulas.
pub fn screen_lpg_acid_gas(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    product: &StreamInventory,
    bindings: &BTreeMap<ComponentIx, MolarBasis>,
    limits: AcidGasLimits,
) -> Result<AcidGasScreen, GasPlantError> {
    use GasPlantError::*;
    material::check_layout(layout, product)?;
    for limit in [
        limits.maximum_h2s_mole_fraction,
        limits.maximum_cos_mole_fraction,
    ] {
        if !limit.is_finite() || !(0.0..=1.0).contains(&limit) {
            return Err(InvalidOperatingPoint);
        }
    }
    for (component, expected) in [
        (limits.hydrogen_sulfide, &[(1, 2), (16, 1)][..]),
        (limits.carbonyl_sulfide, &[(6, 1), (8, 1), (16, 1)][..]),
    ] {
        let formula = layout
            .bind_species(component)
            .map_err(|_| InvalidAcidGasBinding(component))?;
        if formula.atoms.as_ref() != expected {
            return Err(InvalidAcidGasBinding(component));
        }
    }
    let mut total = 0u128;
    for component in material::active_components(product) {
        let basis = *bindings.get(&component).ok_or(MissingBinding(component))?;
        total += u128::from(material::amount_nmol(
            layout, weights, product, component, basis,
        )?);
    }
    if total == 0 {
        return Err(EmptyProduct);
    }
    let fraction = |component| match product.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            (i128::from(*umol) * 1000 + i128::from(*carry_nmol)) as f64 / total as f64
        }
        _ => 0.0,
    };
    let h2s = fraction(limits.hydrogen_sulfide);
    let cos = fraction(limits.carbonyl_sulfide);
    Ok(AcidGasScreen {
        product_amount_nmol: total,
        h2s_mole_fraction: h2s,
        cos_mole_fraction: cos,
        h2s_passed: h2s <= limits.maximum_h2s_mole_fraction,
        cos_passed: cos <= limits.maximum_cos_mole_fraction,
    })
}
