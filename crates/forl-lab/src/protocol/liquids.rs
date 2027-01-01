//! The liquids that a sample's components are. Their cards are the caller's, because this crate reads no file.

use crate::error::LabError;
use crate::lab::Sample;
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::AtomicWeights;
use std::collections::BTreeMap;

/// One component as a liquid at 15 °C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Liquid {
    pub g_per_mol: f64,
    pub kg_m3: f64,
    /// Its own vapour pressure at 0 °C and at 37.8 °C.
    pub kpa: [f64; 2],
    /// From where to where it boils, in °C. Twice the same for a single substance.
    pub boils_c: [f64; 2],
}

/// The liquids of a stream's components, and the weights that make masses of its atoms.
pub struct Liquids {
    layout: ComponentLayout,
    weights: AtomicWeights,
    of: BTreeMap<ComponentIx, Liquid>,
}

/// How much of a liquid there is, in mol and in cm³.
pub(super) struct Stock {
    pub liquid: Liquid,
    pub mol: f64,
    pub cm3: f64,
}

fn wrong(what: String) -> LabError {
    LabError::Model {
        card: "the components' liquids".into(),
        what,
    }
}

impl Liquids {
    pub fn new(
        layout: ComponentLayout,
        weights: AtomicWeights,
        of: BTreeMap<ComponentIx, Liquid>,
    ) -> Result<Self, LabError> {
        for (ix, liquid) in &of {
            let ([cold, warm], [from, to]) = (liquid.kpa, liquid.boils_c);
            let counts = [liquid.g_per_mol, liquid.kg_m3, cold];
            let sound = counts.iter().all(|n| n.is_finite() && *n > 0.0)
                && (cold < warm && warm.is_finite())
                && (from.is_finite() && from <= to && to.is_finite());
            if !sound {
                return Err(wrong(format!("slot {} is no liquid: {liquid:?}", ix.0)));
            }
        }
        Ok(Self {
            layout,
            weights,
            of,
        })
    }

    /// What the sample holds. A component without a card is asked for, and an empty sample is no sample.
    pub(super) fn of(&self, sample: &Sample<'_>) -> Result<Vec<Stock>, LabError> {
        let missing = |input| LabError::Missing {
            of: sample.id.as_str().into(),
            input,
        };
        let masses = sample.material.cut_masses_fg(&self.layout, &self.weights);
        let masses = masses.map_err(|error| wrong(format!("{error:?}")))?;
        let mut all = Vec::with_capacity(masses.len());
        for (ix, mass) in masses {
            if mass == 0 {
                continue;
            }
            let liquid = self.of.get(&ix).copied();
            let liquid = liquid.ok_or_else(|| missing("liquid of a component"))?;
            let gram = mass as f64 * 1e-15;
            all.push(Stock {
                liquid,
                mol: gram / liquid.g_per_mol,
                cm3: gram / liquid.kg_m3 * 1e3,
            });
        }
        if all.is_empty() {
            return Err(missing("material"));
        }
        Ok(all)
    }

    /// Atoms of oxygen for each atom of carbon.
    pub(super) fn oxygen_per_carbon(&self, sample: &Sample<'_>) -> Result<f64, LabError> {
        let elements = sample.material.elements(&self.layout);
        let atoms = elements.map_err(|error| wrong(format!("{error:?}")))?;
        let [carbon, oxygen] = [6, 8].map(|z: usize| atoms.atoms_nmol[z] as f64);
        Ok(oxygen / carbon.max(1.0))
    }
}
