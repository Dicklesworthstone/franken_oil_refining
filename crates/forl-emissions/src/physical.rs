use crate::{
    AtomicWeights, AttributionPlan, ComponentKind, ComponentLayout, Digest32, ElementInventory,
    EmissionError, MaterialAmount, OutletId, Pollutant, SimTimeNs, SourceRef, StreamInventory,
    add_elements, encode_elements, rounded_grams,
};
use forl_types::Encoder;
use std::collections::BTreeMap;

/// A final-outlet molecular amount and its exact derived mass. The physical
/// species-ledger method is intrinsic to this type; no reporting factor applies.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EmissionRecord {
    amount_nmol: i128,
    mass_fg: i128,
}

impl EmissionRecord {
    pub fn amount_nmol(&self) -> i128 {
        self.amount_nmol
    }

    pub fn mass_fg(&self) -> i128 {
        self.mass_fg
    }

    /// Nearest gram, ties to even, computed once from this aggregate.
    pub fn rounded_grams(&self) -> i128 {
        rounded_grams(self.mass_fg)
    }

    fn checked_add(&mut self, other: &Self) -> Result<(), EmissionError> {
        self.amount_nmol = self
            .amount_nmol
            .checked_add(other.amount_nmol)
            .ok_or(EmissionError::ArithmeticOverflow)?;
        self.mass_fg = self
            .mass_fg
            .checked_add(other.mass_fg)
            .ok_or(EmissionError::ArithmeticOverflow)?;
        Ok(())
    }
}

/// Every atom at a source is attributed, even if its chemical form is outside
/// this slice's five molecular records. No carbon becomes CO2 slack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceEmissions {
    records: BTreeMap<Pollutant, EmissionRecord>,
    elements: ElementInventory,
    unreported_elements: ElementInventory,
    mass_fg: i128,
    unreported_mass_fg: i128,
}

impl Default for SourceEmissions {
    fn default() -> Self {
        Self {
            records: Pollutant::ALL
                .into_iter()
                .map(|pollutant| (pollutant, EmissionRecord::default()))
                .collect(),
            elements: ElementInventory::default(),
            unreported_elements: ElementInventory::default(),
            mass_fg: 0,
            unreported_mass_fg: 0,
        }
    }
}

impl SourceEmissions {
    pub fn records(&self) -> &BTreeMap<Pollutant, EmissionRecord> {
        &self.records
    }

    /// Every projected source has all five records, including explicit zeros.
    pub fn pollutant(&self, pollutant: Pollutant) -> Option<&EmissionRecord> {
        self.records.get(&pollutant)
    }

    pub fn elements(&self) -> &ElementInventory {
        &self.elements
    }

    /// Includes water, oxygen, inert gas, traces and unclassified C/S carriers.
    pub fn unreported_elements(&self) -> &ElementInventory {
        &self.unreported_elements
    }

    pub fn mass_fg(&self) -> i128 {
        self.mass_fg
    }

    pub fn unreported_mass_fg(&self) -> i128 {
        self.unreported_mass_fg
    }

    pub(crate) fn checked_add(&mut self, other: &Self) -> Result<(), EmissionError> {
        add_elements(&mut self.elements, &other.elements)?;
        add_elements(&mut self.unreported_elements, &other.unreported_elements)?;
        self.mass_fg = self
            .mass_fg
            .checked_add(other.mass_fg)
            .ok_or(EmissionError::ArithmeticOverflow)?;
        self.unreported_mass_fg = self
            .unreported_mass_fg
            .checked_add(other.unreported_mass_fg)
            .ok_or(EmissionError::ArithmeticOverflow)?;
        for (&pollutant, record) in &other.records {
            self.records
                .entry(pollutant)
                .or_default()
                .checked_add(record)?;
        }
        Ok(())
    }

    pub(crate) fn encode_into(&self, encoded: &mut Encoder) {
        encode_elements(&self.elements, encoded);
        encode_elements(&self.unreported_elements, encoded);
        encoded.field(&self.mass_fg.to_le_bytes());
        encoded.field(&self.unreported_mass_fg.to_le_bytes());
        encoded.field(&(self.records.len() as u64).to_le_bytes());
        for (pollutant, record) in &self.records {
            encoded.field(pollutant.as_str().as_bytes());
            encoded.field(&record.amount_nmol.to_le_bytes());
            encoded.field(&record.mass_fg.to_le_bytes());
        }
    }
}

/// Exact physical amounts assigned to one declared accounting timestamp.
/// Inputs are inventories integrated over a step, never rates. Timestamp and
/// inventory values are caller-supplied; this kernel never samples a clock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalEmissions {
    at: SimTimeNs,
    graph: Digest32,
    routes: Digest32,
    layout: Digest32,
    weights: Digest32,
    inputs: Digest32,
    sources: BTreeMap<SourceRef, SourceEmissions>,
    total: SourceEmissions,
    digest: Digest32,
}

impl PhysicalEmissions {
    pub fn evaluate(
        plan: &AttributionPlan,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        at: SimTimeNs,
        outlets: &BTreeMap<OutletId, StreamInventory>,
    ) -> Result<Self, EmissionError> {
        for outlet in plan.air_outlets().keys() {
            if !outlets.contains_key(outlet) {
                return Err(EmissionError::MissingAirOutlet(outlet.clone()));
            }
        }
        for outlet in outlets.keys() {
            if !plan.air_outlets().contains_key(outlet) {
                return Err(EmissionError::UnexpectedAirOutlet(outlet.clone()));
            }
        }

        let mut sources: BTreeMap<SourceRef, SourceEmissions> = BTreeMap::new();
        let mut input_record = Encoder::new();
        input_record.field(&(outlets.len() as u64).to_le_bytes());
        for (outlet, inventory) in outlets {
            let inventory_error = |source| EmissionError::Inventory {
                outlet: outlet.clone(),
                source,
            };
            let elements = inventory.elements(layout).map_err(&inventory_error)?;
            let mass_fg = weights.mass_fg(&elements).map_err(&inventory_error)?;
            let mut reported_elements = ElementInventory::default();
            let mut records: BTreeMap<Pollutant, EmissionRecord> = Pollutant::ALL
                .into_iter()
                .map(|pollutant| (pollutant, EmissionRecord::default()))
                .collect();

            for (&component, &amount) in inventory.rows() {
                let MaterialAmount::Species { umol, carry_nmol } = amount else {
                    continue;
                };
                let index = layout
                    .slots()
                    .binary_search_by_key(&component, |(ix, _)| *ix)
                    .map_err(|_| {
                        inventory_error(crate::InventoryError::UnknownComponent(component))
                    })?;
                let ComponentKind::DefinedSpecies { atoms, .. } = &layout.slots()[index].1 else {
                    return Err(inventory_error(crate::InventoryError::ComponentKind(
                        component,
                    )));
                };
                let Some(pollutant) = Pollutant::from_formula(atoms) else {
                    continue;
                };

                // Project the molecule alone through the ledger owner. All
                // separately carried traces stay explicitly unreported.
                let molecular = StreamInventory::new(layout, [(component, amount)], [])
                    .map_err(&inventory_error)?;
                let molecular_elements = molecular.elements(layout).map_err(&inventory_error)?;
                let mass_fg = weights
                    .mass_fg(&molecular_elements)
                    .map_err(&inventory_error)?;
                add_elements(&mut reported_elements, &molecular_elements)?;
                records
                    .entry(pollutant)
                    .or_default()
                    .checked_add(&EmissionRecord {
                        amount_nmol: i128::from(umol) * 1000 + i128::from(carry_nmol),
                        mass_fg,
                    })?;
            }

            let mut unreported_elements = elements.clone();
            for (rest, reported) in unreported_elements
                .atoms_nmol
                .iter_mut()
                .zip(&reported_elements.atoms_nmol)
            {
                *rest = rest
                    .checked_sub(*reported)
                    .filter(|value| *value >= 0)
                    .ok_or(EmissionError::ArithmeticOverflow)?;
            }
            let unreported_mass_fg = weights
                .mass_fg(&unreported_elements)
                .map_err(&inventory_error)?;
            let row = SourceEmissions {
                records,
                elements,
                unreported_elements,
                mass_fg,
                unreported_mass_fg,
            };
            let source = plan
                .air_outlets()
                .get(outlet)
                .ok_or_else(|| EmissionError::UnexpectedAirOutlet(outlet.clone()))?;
            sources
                .entry(source.clone())
                .or_default()
                .checked_add(&row)?;
            outlet.encode_into(&mut input_record);
            input_record.field(inventory.digest().as_bytes());
        }

        let mut total = SourceEmissions::default();
        let inputs = Digest32::of(
            "forl.emissions.inputs.provisional.v1",
            &input_record.into_bytes(),
        );
        let mut encoded = Encoder::new();
        encoded.field(&at.0.to_le_bytes());
        encoded.field(plan.graph_digest().as_bytes());
        encoded.field(plan.digest().as_bytes());
        encoded.field(layout.digest().as_bytes());
        encoded.field(weights.digest().as_bytes());
        encoded.field(inputs.as_bytes());
        encoded.field(&(sources.len() as u64).to_le_bytes());
        for (source, emission) in &sources {
            total.checked_add(emission)?;
            source.encode_into(&mut encoded);
            emission.encode_into(&mut encoded);
        }
        Ok(Self {
            at,
            graph: plan.graph_digest(),
            routes: plan.digest(),
            layout: layout.digest(),
            weights: weights.digest(),
            inputs,
            sources,
            total,
            digest: Digest32::of(
                "forl.emissions.physical.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }

    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn graph_digest(&self) -> Digest32 {
        self.graph
    }
    pub fn routes_digest(&self) -> Digest32 {
        self.routes
    }
    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }
    pub fn weights_digest(&self) -> Digest32 {
        self.weights
    }
    pub fn inputs_digest(&self) -> Digest32 {
        self.inputs
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn sources(&self) -> &BTreeMap<SourceRef, SourceEmissions> {
        &self.sources
    }

    /// Includes every final-air atom, including unreported chemical forms.
    pub fn total(&self) -> &SourceEmissions {
        &self.total
    }

    pub(crate) fn context(&self) -> [Digest32; 4] {
        [self.graph, self.routes, self.layout, self.weights]
    }
}
