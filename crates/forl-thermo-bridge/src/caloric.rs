//! Characterized L1 caloric state functions for liquid and vapor (§16.4, §55.3).
//! A card built by [`CaloricCard::new`] supplies a transformed liquid enthalpy
//! datum, two heat capacities and a latent heat at the same anchor. One built by
//! [`CaloricCard::from_records`] carries published records instead, one for each
//! phase that has any. Evaluation is pressure independent inside the declared
//! pressure interval. Each material outlet is evaluated after its
//! exact phase split, so native material quantities determine its enthalpy.

use crate::records::HeatRecord;
use crate::{
    EnergyReferenceMismatch, EnthalpyError, EnthalpyReferenceId, FormationEnthalpy,
    ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy,
};
use forl_stream::{
    AtomicWeights, BULK_ELEMENTS, ComponentIx, ComponentKind, ComponentLayout, InventoryError,
    MaterialAmount, StreamInventory, TraceAccount,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaloricPhase {
    Liquid,
    Vapor,
}

#[derive(Clone, Copy, Debug)]
pub struct CaloricDomain {
    pub minimum_temperature_k: f64,
    pub maximum_temperature_k: f64,
    pub minimum_pressure_pa: f64,
    pub maximum_pressure_pa: f64,
}

impl CaloricDomain {
    fn check(&self) -> Result<(), CaloricError> {
        if self.minimum_temperature_k.is_finite()
            && self.maximum_temperature_k.is_finite()
            && self.minimum_temperature_k > 0.0
            && self.minimum_temperature_k <= self.maximum_temperature_k
            && self.minimum_pressure_pa.is_finite()
            && self.maximum_pressure_pa.is_finite()
            && self.minimum_pressure_pa > 0.0
            && self.minimum_pressure_pa <= self.maximum_pressure_pa
        {
            Ok(())
        } else {
            Err(CaloricError::InvalidDomain)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CaloricCoefficients {
    pub reference_temperature_k: f64,
    /// Liquid enthalpy at the anchor, already transformed to the network's
    /// declared formation reference. The bridge never infers this offset.
    pub liquid_reference_j_per_kg: f64,
    pub vaporization_at_reference_j_per_kg: f64,
    pub liquid_cp_j_per_kg_k: f64,
    pub vapor_cp_j_per_kg_k: f64,
}

/// Published enthalpies of one component. A phase without a record is refused.
#[derive(Clone, Copy, Debug)]
pub struct CaloricRecords {
    /// The mass that a record's mole stands for, on the network's atomic weights.
    pub kg_per_mol: f64,
    pub liquid: Option<HeatRecord>,
    pub vapor: Option<HeatRecord>,
}

// A card is `Copy` and a package holds a few dozen, so the size of the larger law does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug)]
enum Law {
    Affine(CaloricCoefficients),
    Records(CaloricRecords),
}

#[derive(Clone, Copy, Debug)]
pub struct CaloricCard {
    reference: EnthalpyReferenceId,
    law: Law,
    domain: CaloricDomain,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpecificCaloric {
    pub total_j_per_kg: f64,
    pub heat_capacity_j_per_kg_k: f64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CaloricError {
    InvalidDomain,
    InvalidCoefficients,
    InvalidState,
    OutsideDomain,
    UnknownComponent(ComponentIx),
    MissingComponent(ComponentIx),
    MissingTrace(TraceAccount),
    /// The card has no record of this phase.
    MissingPhase(CaloricPhase),
    /// The component holds this element, and nobody said what heat it brings.
    MissingElement(ComponentIx, u8),
    BoundTraceCard(ComponentIx),
    Reference(EnergyReferenceMismatch),
    Inventory(InventoryError),
    Enthalpy(EnthalpyError),
    ArithmeticOverflow,
    /// The search for a temperature ran out of tries.
    NoConvergence,
}

impl CaloricError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OutsideDomain | Self::MissingPhase(_) => Some(106),
            Self::Reference(_) => Some(EnergyReferenceMismatch::CODE),
            Self::ArithmeticOverflow | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::NoConvergence => Some(107),
            Self::Enthalpy(EnthalpyError::Reference(_)) => Some(EnergyReferenceMismatch::CODE),
            Self::Inventory(error) => error.refusal_code(),
            _ => None,
        }
    }
}

impl CaloricCard {
    pub fn new(
        reference: EnthalpyReferenceId,
        coefficients: CaloricCoefficients,
        domain: CaloricDomain,
    ) -> Result<Self, CaloricError> {
        domain.check()?;
        let c = coefficients;
        if !(c.reference_temperature_k.is_finite()
            && (domain.minimum_temperature_k..=domain.maximum_temperature_k)
                .contains(&c.reference_temperature_k)
            && c.liquid_reference_j_per_kg.is_finite()
            && c.vaporization_at_reference_j_per_kg.is_finite()
            && c.vaporization_at_reference_j_per_kg >= 0.0
            && c.liquid_cp_j_per_kg_k.is_finite()
            && c.liquid_cp_j_per_kg_k > 0.0
            && c.vapor_cp_j_per_kg_k.is_finite()
            && c.vapor_cp_j_per_kg_k > 0.0)
        {
            return Err(CaloricError::InvalidCoefficients);
        }
        // Kirchhoff's relation. Different phase heat capacities imply a
        // temperature-dependent latent heat; its affine law must remain
        // physical over the entire admitted interval.
        for temperature in [domain.minimum_temperature_k, domain.maximum_temperature_k] {
            let latent = c.vaporization_at_reference_j_per_kg
                + (c.vapor_cp_j_per_kg_k - c.liquid_cp_j_per_kg_k)
                    * (temperature - c.reference_temperature_k);
            if !latent.is_finite() || latent < 0.0 {
                return Err(CaloricError::InvalidCoefficients);
            }
        }
        Ok(Self {
            reference,
            law: Law::Affine(coefficients),
            domain,
        })
    }

    /// Published records in place of coefficients. Each phase keeps its own
    /// range of temperature; the card's domain spans them.
    pub fn from_records(
        reference: EnthalpyReferenceId,
        records: CaloricRecords,
        [minimum_pressure_pa, maximum_pressure_pa]: [f64; 2],
    ) -> Result<Self, CaloricError> {
        if !(records.kg_per_mol.is_finite() && records.kg_per_mol > 0.0) {
            return Err(CaloricError::InvalidCoefficients);
        }
        let ranges = || {
            [records.liquid, records.vapor]
                .into_iter()
                .flatten()
                .map(|r| r.range_k())
        };
        let domain = CaloricDomain {
            minimum_temperature_k: ranges().map(|r| r[0]).fold(f64::INFINITY, f64::min),
            maximum_temperature_k: ranges().map(|r| r[1]).fold(0.0, f64::max),
            minimum_pressure_pa,
            maximum_pressure_pa,
        };
        domain.check()?;
        Ok(Self {
            reference,
            law: Law::Records(records),
            domain,
        })
    }

    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }

    pub fn domain(&self) -> CaloricDomain {
        self.domain
    }

    /// Canonical bytes for pinning the actual property law and its valid box.
    /// References alone do not identify numerical coefficients. The consumer
    /// hashes these bytes in its own card identity; this is not qualification.
    pub fn identity_bytes(&self) -> Vec<u8> {
        let d = self.domain;
        let c = match &self.law {
            Law::Affine(coefficients) => coefficients,
            Law::Records(records) => {
                let mut bytes = b"forl.caloric-card.records.v1".to_vec();
                bytes.extend_from_slice(self.reference.0.as_bytes());
                for value in [
                    records.kg_per_mol,
                    d.minimum_pressure_pa,
                    d.maximum_pressure_pa,
                ] {
                    bytes.extend_from_slice(&value.to_bits().to_le_bytes());
                }
                for record in [records.liquid, records.vapor] {
                    let numbers: Vec<_> = record.iter().flat_map(HeatRecord::numbers).collect();
                    bytes.extend_from_slice(&(numbers.len() as u64).to_le_bytes());
                    for number in numbers {
                        bytes.extend_from_slice(&number.to_bits().to_le_bytes());
                    }
                }
                return bytes;
            }
        };
        let mut bytes = b"forl.caloric-card.provisional.v1".to_vec();
        bytes.extend_from_slice(self.reference.0.as_bytes());
        for value in [
            c.reference_temperature_k,
            c.liquid_reference_j_per_kg,
            c.vaporization_at_reference_j_per_kg,
            c.liquid_cp_j_per_kg_k,
            c.vapor_cp_j_per_kg_k,
            d.minimum_temperature_k,
            d.maximum_temperature_k,
            d.minimum_pressure_pa,
            d.maximum_pressure_pa,
        ] {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
        bytes
    }

    fn terms(
        &self,
        temperature_k: f64,
        pressure_pa: f64,
        phase: CaloricPhase,
    ) -> Result<([f64; 3], f64), CaloricError> {
        if !(self.domain.minimum_temperature_k..=self.domain.maximum_temperature_k)
            .contains(&temperature_k)
            || !(self.domain.minimum_pressure_pa..=self.domain.maximum_pressure_pa)
                .contains(&pressure_pa)
        {
            return Err(CaloricError::OutsideDomain);
        }
        let (terms, cp) = match &self.law {
            Law::Affine(c) => {
                let (cp, latent) = match phase {
                    CaloricPhase::Liquid => (c.liquid_cp_j_per_kg_k, 0.0),
                    CaloricPhase::Vapor => {
                        (c.vapor_cp_j_per_kg_k, c.vaporization_at_reference_j_per_kg)
                    }
                };
                let sensible = cp * (temperature_k - c.reference_temperature_k);
                ([c.liquid_reference_j_per_kg, sensible, latent], cp)
            }
            Law::Records(r) => {
                let record = match phase {
                    CaloricPhase::Liquid => r.liquid,
                    CaloricPhase::Vapor => r.vapor,
                }
                .ok_or(CaloricError::MissingPhase(phase))?;
                // As above, the first term belongs to the liquid where there is one and the last is what boiling adds.
                let formation = record.formation();
                let base = r.liquid.map_or(formation, |liquid| liquid.formation());
                let per_kg = |joules: f64| joules / r.kg_per_mol;
                let sensible = record.enthalpy(temperature_k)? - formation;
                (
                    [base, sensible, formation - base].map(per_kg),
                    per_kg(record.heat_capacity(temperature_k)?),
                )
            }
        };
        if terms.iter().any(|term| !term.is_finite()) {
            return Err(CaloricError::ArithmeticOverflow);
        }
        Ok((terms, cp))
    }

    /// h_L = h_L,ref + cp_L (T−Tref), h_V = h_L,ref + λ_ref + cp_V (T−Tref).
    /// The resulting latent heat is λ_ref + (cp_V−cp_L)(T−Tref).
    pub fn evaluate(
        &self,
        temperature_k: f64,
        pressure_pa: f64,
        phase: CaloricPhase,
    ) -> Result<SpecificCaloric, CaloricError> {
        let (terms, heat_capacity_j_per_kg_k) = self.terms(temperature_k, pressure_pa, phase)?;
        let mut total = Sum::default();
        for term in terms {
            total.add(term);
        }
        let total_j_per_kg = total.value()?;
        Ok(SpecificCaloric {
            total_j_per_kg,
            heat_capacity_j_per_kg_k,
        })
    }
}

#[derive(Default)]
struct Sum {
    sum: f64,
    correction: f64,
}

impl Sum {
    fn add(&mut self, value: f64) {
        let next = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - next) + value
        } else {
            (value - next) + self.sum
        };
        self.sum = next;
    }

    fn value(&self) -> Result<f64, CaloricError> {
        let total = self.sum + self.correction;
        if total.is_finite() {
            Ok(total)
        } else {
            Err(CaloricError::ArithmeticOverflow)
        }
    }
}

fn joules(value: f64) -> Result<i64, CaloricError> {
    let rounded = value.round_ties_even();
    // i64::MAX is not exactly representable in binary64. Check the exclusive
    // upper endpoint before converting, so a saturating cast cannot pass.
    if rounded.is_finite() && rounded >= i64::MIN as f64 && rounded < -(i64::MIN as f64) {
        Ok(rounded as i64)
    } else {
        Err(CaloricError::ArithmeticOverflow)
    }
}

#[derive(Debug)]
pub struct CaloricEvaluation {
    pub enthalpy: TotalEnthalpy,
    /// dH/dT for this exact inventory at fixed composition and phase, J/K.
    pub heat_capacity_j_per_k: f64,
    /// Floating property-model result before quantization to the energy port.
    pub unrounded_j: f64,
    /// Signed port energy minus the property-model result, J.
    pub rounding_residual_j: f64,
}

#[derive(Debug)]
pub struct CaloricPackage {
    layout: [u8; 32],
    reference: EnthalpyReferenceId,
    components: BTreeMap<ComponentIx, CaloricCard>,
    free_traces: BTreeMap<TraceAccount, CaloricCard>,
    /// J per mole of each of [`BULK_ELEMENTS`] that a cut holds.
    bound: BTreeMap<ComponentIx, [Option<f64>; BULK_ELEMENTS.len()]>,
}

impl CaloricPackage {
    pub fn new(
        layout: &ComponentLayout,
        reference: EnthalpyReferenceId,
        components: BTreeMap<ComponentIx, CaloricCard>,
        free_traces: BTreeMap<TraceAccount, CaloricCard>,
    ) -> Result<Self, CaloricError> {
        for &ix in components.keys() {
            if layout
                .slots()
                .binary_search_by_key(&ix, |slot| slot.0)
                .is_err()
            {
                return Err(CaloricError::UnknownComponent(ix));
            }
        }
        for &trace in free_traces.keys() {
            if let TraceAccount::OrganicChlorine(ix) = trace {
                return Err(CaloricError::BoundTraceCard(ix));
            }
        }
        for card in components.values().chain(free_traces.values()) {
            if card.reference != reference {
                return Err(CaloricError::Reference(EnergyReferenceMismatch {
                    expected: reference,
                    actual: card.reference,
                }));
            }
        }
        Ok(Self {
            layout: *layout.digest().as_bytes(),
            reference,
            components,
            free_traces,
            bound: BTreeMap::new(),
        })
    }

    /// Give a cut its heat of formation by the elements it holds, on top of its
    /// card. A card is per kilogram, so on its own it would put the heat of a
    /// reaction that trades sulfur for hydrogen at the ratio of their masses.
    /// An element that is present and not listed is refused.
    pub fn with_bound_elements(
        mut self,
        layout: &ComponentLayout,
        component: ComponentIx,
        joules_per_mol: &[(u8, f64)],
    ) -> Result<Self, CaloricError> {
        if *layout.digest().as_bytes() != self.layout {
            return Err(CaloricError::Inventory(InventoryError::LayoutMismatch));
        }
        match layout.slots().iter().find(|slot| slot.0 == component) {
            None => return Err(CaloricError::UnknownComponent(component)),
            Some((_, ComponentKind::DefinedSpecies { .. })) => {
                return Err(CaloricError::Inventory(InventoryError::ComponentKind(
                    component,
                )));
            }
            Some(_) => {}
        }
        let mut row = [None; BULK_ELEMENTS.len()];
        for &(z, joules) in joules_per_mol {
            match BULK_ELEMENTS.iter().position(|&e| e == z) {
                Some(i) if joules.is_finite() && row[i].is_none() => row[i] = Some(joules),
                _ => return Err(CaloricError::InvalidCoefficients),
            }
        }
        self.bound.insert(component, row);
        Ok(self)
    }

    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }

    /// Canonical identity of the complete package, including unused but
    /// declared cards. Map insertion order never changes the result.
    pub fn identity_bytes(&self) -> Vec<u8> {
        let mut bytes = b"forl.caloric-package.provisional.v1".to_vec();
        bytes.extend_from_slice(&self.layout);
        bytes.extend_from_slice(self.reference.0.as_bytes());
        bytes.extend_from_slice(&(self.components.len() as u64).to_le_bytes());
        for (component, card) in &self.components {
            bytes.extend_from_slice(&component.0.to_le_bytes());
            let identity = card.identity_bytes();
            bytes.extend_from_slice(&(identity.len() as u64).to_le_bytes());
            bytes.extend_from_slice(&identity);
        }
        bytes.extend_from_slice(&(self.free_traces.len() as u64).to_le_bytes());
        for (trace, card) in &self.free_traces {
            let tag: u8 = match trace {
                TraceAccount::OrganicChlorine(_) => {
                    unreachable!("bound traces rejected at admission")
                }
                TraceAccount::HydrogenChloride => 1,
                TraceAccount::Mercury => 2,
                TraceAccount::Arsenic => 3,
                TraceAccount::Silicon => 4,
                TraceAccount::Sodium => 5,
                TraceAccount::Iron => 6,
                TraceAccount::SodiumChloride => 7,
                TraceAccount::MagnesiumChloride => 8,
                TraceAccount::CalciumChloride => 9,
                TraceAccount::SodiumHydroxide => 10,
                TraceAccount::MagnesiumHydroxide => 11,
                TraceAccount::CalciumHydroxide => 12,
                TraceAccount::AmmoniumChloride => 13,
            };
            bytes.push(tag);
            let identity = card.identity_bytes();
            bytes.extend_from_slice(&(identity.len() as u64).to_le_bytes());
            bytes.extend_from_slice(&identity);
        }
        for (component, row) in &self.bound {
            bytes.extend_from_slice(b"bound");
            bytes.extend_from_slice(&component.0.to_le_bytes());
            for joules in row {
                // No admitted value is NaN, so it can stand for an element that is not listed.
                let value = joules.unwrap_or(f64::NAN);
                bytes.extend_from_slice(&value.to_bits().to_le_bytes());
            }
        }
        bytes
    }

    /// Evaluate every occupied material account. An attributed component's
    /// card covers its complete characterized mass, including ash and bound
    /// chlorine. Free trace accounts require their own explicit cards.
    pub fn evaluate(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        weights: &AtomicWeights,
        temperature_k: f64,
        pressure_pa: f64,
        phase: CaloricPhase,
    ) -> Result<CaloricEvaluation, CaloricError> {
        self.evaluate_mixed(
            layout,
            inventory,
            weights,
            temperature_k,
            pressure_pa,
            |_| phase,
        )
    }

    /// The same for a stream of liquid and vapor in one pipe, at one temperature.
    /// `phase` is asked with `None` for the free traces.
    pub fn evaluate_mixed(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        weights: &AtomicWeights,
        temperature_k: f64,
        pressure_pa: f64,
        phase: impl Fn(Option<ComponentIx>) -> CaloricPhase,
    ) -> Result<CaloricEvaluation, CaloricError> {
        if *layout.digest().as_bytes() != self.layout
            || inventory.layout_digest() != layout.digest()
        {
            return Err(CaloricError::Inventory(InventoryError::LayoutMismatch));
        }
        if !(temperature_k.is_finite()
            && temperature_k > 0.0
            && pressure_pa.is_finite()
            && pressure_pa > 0.0)
        {
            return Err(CaloricError::InvalidState);
        }
        let mut terms: [Sum; 3] = std::array::from_fn(|_| Sum::default());
        let mut capacity = Sum::default();
        let mut add =
            |card: &CaloricCard, mass_fg: i128, phase: CaloricPhase| -> Result<(), CaloricError> {
                let mass_kg = mass_fg as f64 / 1_000_000_000_000_000_000.0;
                let (specific, cp) = card.terms(temperature_k, pressure_pa, phase)?;
                for (total, h) in terms.iter_mut().zip(specific) {
                    total.add(mass_kg * h);
                }
                capacity.add(mass_kg * cp);
                Ok(())
            };
        for (component, mass) in inventory
            .cut_masses_fg(layout, weights)
            .map_err(CaloricError::Inventory)?
        {
            let card = self
                .components
                .get(&component)
                .ok_or(CaloricError::MissingComponent(component))?;
            add(card, mass, phase(Some(component)))?;
        }
        for (&trace, &amount) in inventory.traces() {
            if matches!(trace, TraceAccount::OrganicChlorine(_)) {
                continue;
            }
            let card = self
                .free_traces
                .get(&trace)
                .ok_or(CaloricError::MissingTrace(trace))?;
            let stock = StreamInventory::new(layout, [], [(trace, amount)])
                .map_err(CaloricError::Inventory)?;
            let elements = stock.elements(layout).map_err(CaloricError::Inventory)?;
            add(
                card,
                weights
                    .mass_fg(&elements)
                    .map_err(CaloricError::Inventory)?,
                phase(None),
            )?;
        }
        for (&component, row) in &self.bound {
            let Some(MaterialAmount::Attributed { bulk_umol, .. }) =
                inventory.rows().get(&component)
            else {
                continue;
            };
            for ((&umol, joules), z) in bulk_umol.iter().zip(row).zip(BULK_ELEMENTS) {
                if umol != 0 {
                    let joules = joules.ok_or(CaloricError::MissingElement(component, z))?;
                    terms[0].add(umol as f64 / 1e6 * joules);
                }
            }
        }
        let mut total = Sum::default();
        for term in &terms {
            total.add(term.value()?);
        }
        let unrounded_j = total.value()?;
        let rounded = joules(unrounded_j)?;
        let formation = joules(terms[0].value()?)?;
        let residual = joules(terms[2].value()?)?;
        // Round the total once. Absorb sub-joule term-allocation differences
        // in the sensible term so composing the three typed terms preserves it.
        let sensible =
            i64::try_from(i128::from(rounded) - i128::from(formation) - i128::from(residual))
                .map_err(|_| CaloricError::ArithmeticOverflow)?;
        let reference = self.reference;
        let enthalpy = TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, formation),
            SensibleEnthalpy::on_reference(reference, sensible),
            ResidualEnthalpy::on_reference(reference, residual),
            reference,
        )
        .map_err(CaloricError::Enthalpy)?;
        Ok(CaloricEvaluation {
            enthalpy,
            heat_capacity_j_per_k: capacity.value()?,
            unrounded_j,
            rounding_residual_j: rounded as f64 - unrounded_j,
        })
    }

    /// The temperature inside `range_k` at which a stream holds this enthalpy.
    /// Enthalpy rises with temperature, so there is at most one. A stream that
    /// is hotter or colder than the range is refused.
    #[allow(clippy::too_many_arguments)]
    pub fn temperature(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        weights: &AtomicWeights,
        enthalpy_j: f64,
        pressure_pa: f64,
        range_k: [f64; 2],
        phase: impl Fn(Option<ComponentIx>) -> CaloricPhase,
    ) -> Result<f64, CaloricError> {
        let excess = |kelvin: f64| {
            self.evaluate_mixed(layout, inventory, weights, kelvin, pressure_pa, &phase)
                .map(|found| (found.unrounded_j - enthalpy_j, found.heat_capacity_j_per_k))
        };
        let [mut low, mut high] = range_k;
        if !(excess(low)?.0 <= 0.0 && excess(high)?.0 >= 0.0) {
            return Err(CaloricError::OutsideDomain);
        }
        let mut kelvin = 0.5 * (low + high);
        // Newton's step where it stays between the two bounds, else their middle. A bound may already be the answer, so a
        // step onto it counts as between. Only a short Newton step ends the search: its error is the square of a small
        // number, while the middle of two close bounds is off by up to half their distance.
        for _ in 0..64 {
            let (over, capacity) = excess(kelvin)?;
            if over > 0.0 {
                high = kelvin;
            } else {
                low = kelvin;
            }
            let newton = kelvin - over / capacity;
            if (newton - kelvin).abs() <= 1e-10 * kelvin {
                return Ok(newton.clamp(low, high));
            }
            kelvin = if (low..=high).contains(&newton) {
                newton
            } else {
                0.5 * (low + high)
            };
        }
        Err(CaloricError::NoConvergence)
    }
}
