//! Declared synthetic reaction and calorics for the drum-scheduling example.
//! C2H6 -> CH4 + H2 + C is an exact bookkeeping example, not coker kinetics.

use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::*;
use forl_unitops::l0::{ConversionChannel, DeltaBaseFraction, L0ConversionCard, L0Mode};
use std::collections::BTreeMap;

pub const FEED: ComponentIx = ComponentIx(0);
pub const METHANE: ComponentIx = ComponentIx(1);
pub const HYDROGEN: ComponentIx = ComponentIx(2);
pub const COKE: ComponentIx = ComponentIx(3);
pub const TEMPERATURE_K: f64 = 600.0;
pub const PRESSURE_PA: f64 = 200_000.0;

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub caloric: CaloricPackage,
}

impl Materials {
    pub fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("forl.coker-campaign.material.v1", b"C2H6-to-CH4-H2-C"),
        };
        let molecule = |name, phase, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            standard_state: ReferenceKind::parse(phase).unwrap(), atoms: atoms.into(),
        };
        let layout = ComponentLayout::new(revision.clone(), vec![
            (FEED, molecule("C2H6", "gas", vec![(1, 6), (6, 2)])),
            (METHANE, molecule("CH4", "gas", vec![(1, 4), (6, 1)])),
            (HYDROGEN, molecule("H2", "gas", vec![(1, 2)])),
            (COKE, molecule("C", "solid", vec![(6, 1)])),
        ]).unwrap();
        let weights = AtomicWeights::new(revision.digest, &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
        // All values are disclosed synthetic fixed-state accounting data.
        // Equal heat capacities and zero latent terms make the phase choice
        // numerically neutral; no flash or solid-phase property fit is claimed.
        let data = [(FEED, 0.0_f64), (METHANE, -50_000.0), (HYDROGEN, 0.0), (COKE, 0.0)];
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(weights.digest().as_bytes());
        bytes.field(&1000.0_f64.to_bits().to_le_bytes());
        bytes.field(&300.0_f64.to_bits().to_le_bytes());
        for (component, datum) in data {
            bytes.field(&component.0.to_le_bytes());
            bytes.field(&datum.to_bits().to_le_bytes());
        }
        let reference = EnthalpyReferenceId(Digest32::of("forl.coker-campaign.reference.v1", &bytes.into_bytes()));
        let caloric = CaloricPackage::new(&layout, reference, data.into_iter().map(|(component, datum)| {
            (component, CaloricCard::new(reference, CaloricCoefficients {
                reference_temperature_k: 300.0, liquid_reference_j_per_kg: datum,
                vaporization_at_reference_j_per_kg: 0.0,
                liquid_cp_j_per_kg_k: 1000.0, vapor_cp_j_per_kg_k: 1000.0,
            }, CaloricDomain {
                minimum_temperature_k: 250.0, maximum_temperature_k: 700.0,
                minimum_pressure_pa: 100_000.0, maximum_pressure_pa: 1_000_000.0,
            }).unwrap())
        }).collect(), BTreeMap::new()).unwrap();
        Self { layout, weights, reference, caloric }
    }

    pub fn card(&self, label: &str) -> EnergyCard {
        let mut bytes = Encoder::new();
        bytes.field(label.as_bytes());
        bytes.field(&self.caloric.identity_bytes());
        bytes.field(self.weights.digest().as_bytes());
        bytes.field(&TEMPERATURE_K.to_bits().to_le_bytes());
        bytes.field(&PRESSURE_PA.to_bits().to_le_bytes());
        bytes.field(b"condensed-coke-pv=0");
        EnergyCard::new(UnitCardRef {
            id: UnitCardId::parse(&format!("card:coker:l0:{label}@0.1.0")).unwrap(),
            digest: Digest32::of("forl.coker-campaign.card.v1", &bytes.into_bytes()),
        }, self.reference, 0).unwrap()
    }

    pub fn feed(&self, umol: i64) -> StreamInventory {
        StreamInventory::new(&self.layout,
            [(FEED, MaterialAmount::Species { umol, carry_nmol: 0 })], []).unwrap()
    }

    pub fn enthalpy(&self, inventory: &StreamInventory, temperature_k: f64) -> Result<TotalEnthalpy, CaloricError> {
        self.caloric.evaluate(&self.layout, inventory, &self.weights,
            temperature_k, PRESSURE_PA, CaloricPhase::Liquid).map(|value| value.enthalpy)
    }

    pub fn reaction(&self, card: UnitCardRef) -> L0ConversionCard {
        let coordinates = vec![FEED, METHANE, HYDROGEN, COKE].into_iter()
            .map(ReactionCoordinate::Species).collect();
        let reactions = AttributedReactionCard::admit_in_layout(card, &self.layout,
            coordinates, vec![ReactionColumn { index: 0, coefficients: vec![-1, 1, 1, 1].into() }]).unwrap();
        L0ConversionCard::new(&self.layout, reactions, vec![], vec![L0Mode {
            name: "synthetic".into(), conversions: BTreeMap::from([(0, DeltaBaseFraction {
                base: 1.0, slopes: BTreeMap::new(),
            })]),
        }], vec![ConversionChannel { reaction: 0, driver: ReactionCoordinate::Species(FEED) }],
            vec![], 1_000_000).unwrap()
    }
}

impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}
