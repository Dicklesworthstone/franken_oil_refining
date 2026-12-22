//! Synthetic stoichiometry and caloric data, without refinery calibration.
use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::*;
use forl_unitops::l0::{
    ConversionChannel, DeltaBaseFraction, L0ConversionCard, L0Mode, L0Variable,
};
use std::collections::BTreeMap;

pub const H2: ComponentIx = ComponentIx(0);
pub const N2: ComponentIx = ComponentIx(1);
pub const HEAVY: ComponentIx = ComponentIx(2);
pub const NAPHTHA: ComponentIx = ComponentIx(3);
pub const DISTILLATE: ComponentIx = ComponentIx(4);
pub const TEMPERATURE_K: f64 = 650.0;
pub const PRESSURE_PA: f64 = 15_000_000.0;
pub const NITROGEN_UMOL: i64 = 10_000;
pub const NITROGEN_CARRY_NMOL: i16 = 499;
pub const HYDROGEN_CARRY_NMOL: i16 = -37;

const DATA: [(ComponentIx, f64, f64); 5] = [
    (H2, 0.0, 14_000.0),
    (N2, 0.0, 1000.0),
    (HEAVY, 0.0, 2000.0),
    (NAPHTHA, -100_000.0, 2000.0),
    (DISTILLATE, -50_000.0, 2000.0),
];

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub reference: EnthalpyReferenceId,
    pub caloric: CaloricPackage,
}

impl Materials {
    pub fn new() -> Self {
        Self::with_extra_cuts(0)
    }

    /// The same materials with `extra` more oil cuts, which take no part in the
    /// reactions. A plant of realistic width is made this way (RC-12.1).
    pub fn with_extra_cuts(extra: u32) -> Self {
        let extra: Vec<_> = (0..extra)
            .map(|k| {
                (
                    ComponentIx(DISTILLATE.0 + 1 + k),
                    format!("extra-cut-{k:03}"),
                )
            })
            .collect();
        let revision = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("forl.l0-conversion.fixture", b"material-v1"),
        };
        let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("gas").unwrap(),
        };
        let cut = |name| ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse(name).unwrap(),
            characterization: revision.clone(),
        };
        let mut slots = vec![
            (H2, molecule("H2", vec![(1, 2)])),
            (N2, molecule("N2", vec![(7, 2)])),
            (HEAVY, cut("heavy")),
            (NAPHTHA, cut("naphtha")),
            (DISTILLATE, cut("distillate")),
        ];
        slots.extend(extra.iter().map(|(ix, name)| (*ix, cut(name.as_str()))));
        let layout = ComponentLayout::new(revision.clone(), slots).unwrap();
        let data: Vec<_> = DATA
            .into_iter()
            .chain(extra.iter().map(|&(ix, _)| (ix, 0.0, 2000.0)))
            .collect();
        let weights = AtomicWeights::new(
            revision.digest,
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
                (23, 51_000_000),
                (28, 58_000_000),
                (80, 200_000_000),
            ],
        )
        .unwrap();
        let mut identity = Encoder::new();
        identity.field(layout.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        for &(component, datum, cp) in &data {
            identity.field(&component.0.to_le_bytes());
            identity.field(&datum.to_bits().to_le_bytes());
            identity.field(&cp.to_bits().to_le_bytes());
        }
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.l0-conversion.synthetic-reference",
            &identity.into_bytes(),
        ));
        let card = |datum, cp| {
            CaloricCard::new(
                reference,
                CaloricCoefficients {
                    reference_temperature_k: 300.0,
                    liquid_reference_j_per_kg: datum,
                    vaporization_at_reference_j_per_kg: 0.0,
                    liquid_cp_j_per_kg_k: cp,
                    vapor_cp_j_per_kg_k: cp,
                },
                CaloricDomain {
                    minimum_temperature_k: 250.0,
                    maximum_temperature_k: 750.0,
                    minimum_pressure_pa: 100_000.0,
                    maximum_pressure_pa: 20_000_000.0,
                },
            )
            .unwrap()
        };
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            data.into_iter()
                .map(|(component, datum, cp)| (component, card(datum, cp)))
                .collect(),
            BTreeMap::from([
                (TraceAccount::SodiumChloride, card(0.0, 2000.0)),
                (TraceAccount::Mercury, card(0.0, 2000.0)),
            ]),
        )
        .unwrap();
        Self {
            layout,
            weights,
            reference,
            caloric,
        }
    }

    pub fn card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(name).unwrap(),
                digest: Digest32::of("forl.l0-conversion.source", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    pub fn oil(&self, equivalents_umol: i64) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [(
                HEAVY,
                MaterialAmount::Attributed {
                    bulk_umol: [
                        24 * equivalents_umol,
                        50 * equivalents_umol,
                        1000,
                        2000,
                        3000,
                        17,
                        19,
                    ],
                    ash_ug: 29,
                },
            )],
            [
                (TraceAccount::OrganicChlorine(HEAVY), 11),
                (TraceAccount::SodiumChloride, 13),
                (TraceAccount::Mercury, 17),
            ],
        )
        .unwrap()
    }

    /// The cuts beyond the reacting ones, if the layout has any.
    pub fn extra_cuts(&self) -> impl Iterator<Item = ComponentIx> + '_ {
        let slots = self.layout.slots().iter();
        slots.map(|&(ix, _)| ix).filter(|&ix| ix > DISTILLATE)
    }

    /// Oil spread evenly over the heavy cut and every extra cut.
    pub fn wide_oil(&self, equivalents_umol: i64) -> StreamInventory {
        let row = MaterialAmount::Attributed {
            bulk_umol: [
                24 * equivalents_umol,
                50 * equivalents_umol,
                10,
                20,
                30,
                1,
                1,
            ],
            ash_ug: 1,
        };
        let cuts = std::iter::once(HEAVY).chain(self.extra_cuts());
        StreamInventory::new(&self.layout, cuts.map(|ix| (ix, row)), []).unwrap()
    }

    pub fn gas(&self, hydrogen_umol: i64) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    H2,
                    MaterialAmount::Species {
                        umol: hydrogen_umol,
                        carry_nmol: if hydrogen_umol == 0 {
                            0
                        } else {
                            HYDROGEN_CARRY_NMOL
                        },
                    },
                ),
                (
                    N2,
                    MaterialAmount::Species {
                        umol: NITROGEN_UMOL,
                        carry_nmol: NITROGEN_CARRY_NMOL,
                    },
                ),
            ],
            [],
        )
        .unwrap()
    }

    pub fn inlet(&self, inventory: StreamInventory, phase: CaloricPhase) -> ProcessStream {
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                300.0,
                PRESSURE_PA,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    pub fn reactor(&self, source: UnitCardRef) -> L0ConversionCard {
        let atom = |component, atomic_number| ReactionCoordinate::AttributedElement {
            component,
            atomic_number,
        };
        // These explicit synthetic atom vectors describe cracking/saturation:
        // C24H50 + 3 H2 -> 4 C6H14; C24H50 + H2 -> 2 C12H26.
        // Oil/product accounts remain attributed cuts, never named molecules.
        let reactions = AttributedReactionCard::admit_in_layout(
            source,
            &self.layout,
            vec![
                ReactionCoordinate::Species(H2),
                atom(HEAVY, 1),
                atom(HEAVY, 6),
                atom(NAPHTHA, 1),
                atom(NAPHTHA, 6),
                atom(DISTILLATE, 1),
                atom(DISTILLATE, 6),
            ],
            vec![
                ReactionColumn {
                    index: 0,
                    coefficients: vec![-3, -50, -24, 56, 24, 0, 0].into(),
                },
                ReactionColumn {
                    index: 1,
                    coefficients: vec![-1, -50, -24, 0, 0, 52, 24].into(),
                },
            ],
        )
        .unwrap();
        let fraction = |base| DeltaBaseFraction {
            base,
            slopes: BTreeMap::from([("severity".to_owned(), 0.1)]),
        };
        L0ConversionCard::new(
            &self.layout,
            reactions,
            vec![L0Variable {
                name: "severity".to_owned(),
                reference: 0.0,
                bounds: [0.0, 1.0],
            }],
            vec![
                L0Mode {
                    name: "naphtha".to_owned(),
                    conversions: BTreeMap::from([(0, fraction(0.5)), (1, fraction(0.25))]),
                },
                L0Mode {
                    name: "distillate".to_owned(),
                    conversions: BTreeMap::from([(0, fraction(0.25)), (1, fraction(0.5))]),
                },
            ],
            vec![
                ConversionChannel {
                    reaction: 0,
                    driver: atom(HEAVY, 6),
                },
                ConversionChannel {
                    reaction: 1,
                    driver: atom(HEAVY, 6),
                },
            ],
            vec![
                (HEAVY, [2.0, 2.2]),
                (NAPHTHA, [2.2, 2.5]),
                (DISTILLATE, [2.0, 2.3]),
            ],
            1_000_000,
        )
        .unwrap()
    }
}

impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}
