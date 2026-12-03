use super::{BlendError, CharacterizedStock, physical_mass, source_fields, valid_viscosity};
use crate::{AtomicWeights, ComponentLayout, StreamInventory};
use forl_qty::det;
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind};

/// Refutas viscosity blending at one declared temperature. The supplied domain
/// is inclusive, in cSt. No temperature interpolation, density shortcut,
/// non-Newtonian correction or laboratory-method qualification is implied.
#[derive(Clone, Debug, PartialEq)]
pub struct RefutasCard {
    source: DependencyRef,
    temperature_mk: u32,
    domain: [f64; 2],
}

impl RefutasCard {
    pub fn new(
        source: DependencyRef,
        temperature_mk: u32,
        viscosity_domain_cst: [f64; 2],
    ) -> Result<Self, BlendError> {
        if temperature_mk == 0
            || !viscosity_domain_cst.into_iter().all(valid_viscosity)
            || viscosity_domain_cst[0] > viscosity_domain_cst[1]
        {
            return Err(BlendError::InvalidCard);
        }
        Ok(Self {
            source,
            temperature_mk,
            domain: viscosity_domain_cst,
        })
    }

    pub fn source(&self) -> &DependencyRef {
        &self.source
    }

    pub fn temperature_mk(&self) -> u32 {
        self.temperature_mk
    }

    pub fn viscosity_domain_cst(&self) -> [f64; 2] {
        self.domain
    }

    pub fn digest(&self) -> Digest32 {
        let mut encoded = Encoder::new();
        encoded.field(b"Refutas;mass-weighted;estimated;homogeneous-newtonian-oil");
        source_fields(&mut encoded, &self.source);
        encoded.field(&self.temperature_mk.to_le_bytes());
        for value in [14.534_f64, 10.975, 0.8, self.domain[0], self.domain[1]] {
            encoded.field(&value.to_bits().to_le_bytes());
        }
        Digest32::of(
            "forl.blend.refutas-card.provisional.v1",
            &encoded.into_bytes(),
        )
    }

    /// Mix the actual integer inventories and estimate viscosity from their
    /// complete masses, including traces, salts and ash. Unique input IDs fix
    /// summation order. Only the property evaluation converts mass to binary64;
    /// material conservation and the returned mass remain exact.
    pub fn blend(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        inputs: &[BlendInput<'_>],
    ) -> Result<BlendResult, BlendError> {
        let mut canonical: Vec<_> = inputs.iter().collect();
        canonical.sort_by(|a, b| a.id.cmp(&b.id));
        if let Some(pair) = canonical.windows(2).find(|pair| pair[0].id == pair[1].id) {
            return Err(BlendError::DuplicateInput(pair[0].id.clone()));
        }
        let mut total_mass_fg = 0_u128;
        let mut minimum = f64::INFINITY;
        let mut maximum = f64::NEG_INFINITY;
        for input in &canonical {
            let stock = input.stock;
            stock.check_binding(layout, weights, stock.inventory())?;
            if stock.temperature_mk() != self.temperature_mk {
                return Err(BlendError::TemperatureMismatch {
                    expected_mk: self.temperature_mk,
                    actual_mk: stock.temperature_mk(),
                });
            }
            let viscosity = stock.viscosity_cst();
            if viscosity < self.domain[0] || viscosity > self.domain[1] {
                return Err(BlendError::OutsideViscosityDomain {
                    value_cst: viscosity,
                    bounds_cst: self.domain,
                });
            }
            total_mass_fg = total_mass_fg
                .checked_add(stock.mass_fg())
                .ok_or(BlendError::Overflow)?;
            if stock.mass_fg() != 0 {
                minimum = minimum.min(viscosity);
                maximum = maximum.max(viscosity);
            }
        }
        if total_mass_fg == 0 {
            return Err(BlendError::EmptyBlend);
        }

        let viscosity_cst = if minimum == maximum {
            // Preserve a single stock or an equal-viscosity blend exactly.
            minimum
        } else {
            let mut sum = 0.0_f64;
            let mut correction = 0.0_f64;
            for input in &canonical {
                let stock = input.stock;
                if stock.mass_fg() == 0 {
                    continue;
                }
                let index = 14.534 * det::ln(det::ln(stock.viscosity_cst() + 0.8)) + 10.975;
                let term = (stock.mass_fg() as f64 / total_mass_fg as f64) * index;
                let next = sum + term;
                correction += if sum.abs() >= term.abs() {
                    (sum - next) + term
                } else {
                    (term - next) + sum
                };
                sum = next;
            }
            let index = sum + correction;
            let viscosity = det::exp(det::exp((index - 10.975) / 14.534)) - 0.8;
            if !index.is_finite() || !viscosity.is_finite() {
                return Err(BlendError::NonfiniteEvaluation);
            }
            // The exact monotone transform is bounded by the input viscosities.
            // Enforce that proven hull at floating endpoint-rounding boundaries.
            viscosity.clamp(minimum, maximum)
        };
        if !valid_viscosity(viscosity_cst) {
            return Err(BlendError::NonfiniteEvaluation);
        }

        let feeds: Vec<_> = canonical
            .iter()
            .map(|input| input.stock.inventory().clone())
            .collect();
        let inventory =
            StreamInventory::mix(layout, &feeds).map_err(BlendError::Inventory)?;
        if physical_mass(layout, weights, &inventory)? != total_mass_fg {
            return Err(BlendError::Overflow);
        }
        let quality = BlendQuality {
            inventory: inventory.digest(),
            layout: layout.digest(),
            weights: weights.digest(),
            model: self.digest(),
            temperature_mk: self.temperature_mk,
            viscosity_cst,
            total_mass_fg,
        };
        let mut encoded = Encoder::new();
        encoded.field(self.digest().as_bytes());
        encoded.field(quality.digest().as_bytes());
        encoded.field(&(canonical.len() as u64).to_le_bytes());
        for input in canonical {
            encoded.field(input.id.as_str().as_bytes());
            encoded.field(input.stock.digest().as_bytes());
        }
        let receipt = BlendReceipt {
            digest: Digest32::of(
                "forl.blend.refutas-receipt.provisional.v1",
                &encoded.into_bytes(),
            ),
        };
        let stock = CharacterizedStock::new(
            layout,
            weights,
            inventory,
            DependencyRef {
                kind: ReferenceKind::parse("derived-refutas-characterization")
                    .map_err(|_| BlendError::InvalidCard)?,
                digest: receipt.digest,
            },
            self.temperature_mk,
            viscosity_cst,
        )?;
        Ok(BlendResult {
            stock,
            quality,
            receipt,
        })
    }
}

#[derive(Clone, Debug)]
pub struct BlendInput<'a> {
    pub id: ReferenceKind,
    pub stock: &'a CharacterizedStock,
}

/// Estimated kinematic viscosity tied to one exact inventory and one model.
/// This is not a measured property passport, a CoA or product-release authority.
/// Use ElementQualitySpec separately for exact composition constraints.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendQuality {
    inventory: Digest32,
    layout: Digest32,
    weights: Digest32,
    model: Digest32,
    temperature_mk: u32,
    viscosity_cst: f64,
    total_mass_fg: u128,
}

impl BlendQuality {
    pub fn inventory_digest(&self) -> Digest32 {
        self.inventory
    }

    pub fn total_mass_fg(&self) -> u128 {
        self.total_mass_fg
    }

    pub fn viscosity_cst(&self) -> f64 {
        self.viscosity_cst
    }

    pub fn temperature_mk(&self) -> u32 {
        self.temperature_mk
    }

    pub fn digest(&self) -> Digest32 {
        let mut encoded = Encoder::new();
        encoded.field(b"estimated;no-laboratory-or-release-authority");
        for digest in [self.inventory, self.layout, self.weights, self.model] {
            encoded.field(digest.as_bytes());
        }
        encoded.field(&self.temperature_mk.to_le_bytes());
        encoded.field(&self.viscosity_cst.to_bits().to_le_bytes());
        encoded.field(&self.total_mass_fg.to_le_bytes());
        Digest32::of(
            "forl.blend.estimated-quality.provisional.v1",
            &encoded.into_bytes(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendReceipt {
    digest: Digest32,
}

impl BlendReceipt {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlendResult {
    pub stock: CharacterizedStock,
    pub quality: BlendQuality,
    pub receipt: BlendReceipt,
}
