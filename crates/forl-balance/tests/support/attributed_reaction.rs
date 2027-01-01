#![allow(
    dead_code,
    reason = "each test that includes this module uses its own part of it"
)]

use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef, UnitId,
};

pub const H2: ComponentIx = ComponentIx(0);
pub const H2S: ComponentIx = ComponentIx(1);
pub const OIL: ComponentIx = ComponentIx(2);
pub const NH3: ComponentIx = ComponentIx(3);
pub const OTHER: ComponentIx = ComponentIx(4);
pub const SOLID: ComponentIx = ComponentIx(5);

pub fn atom(component: ComponentIx, atomic_number: u8) -> ReactionCoordinate {
    ReactionCoordinate::AttributedElement {
        component,
        atomic_number,
    }
}
pub fn species(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

pub struct Fixture {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub card: UnitCardRef,
    pub unit: UnitId,
}

impl Fixture {
    pub fn new() -> Self {
        let source = DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("fixture", b"attributed-reactions"),
        };
        let defined = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("gas").unwrap(),
        };
        let pseudo = || ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse("oil-cut").unwrap(),
            characterization: source.clone(),
        };
        let layout = ComponentLayout::new(
            source.clone(),
            vec![
                (H2, defined("H2", vec![(1, 2)])),
                (H2S, defined("H2S", vec![(1, 2), (16, 1)])),
                (OIL, pseudo()),
                (NH3, defined("NH3", vec![(1, 3), (7, 1)])),
                (OTHER, pseudo()),
                (
                    SOLID,
                    ComponentKind::AttributedLump {
                        class: ReferenceKind::parse("solids").unwrap(),
                        card: source,
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            layout.digest(),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
                (23, 51_000_000),
                (28, 59_000_000),
                (80, 200_000_000),
            ],
        )
        .unwrap();
        Self {
            layout,
            weights,
            card: UnitCardRef {
                id: UnitCardId::parse("card:ht:l1:attributed-fixture@1.0.0").unwrap(),
                digest: Digest32::of("fixture.card", b"hdS"),
            },
            unit: UnitId::parse("fixture/HT-1").unwrap(),
        }
    }

    pub fn coordinates(&self) -> Vec<ReactionCoordinate> {
        vec![
            ReactionCoordinate::Species(H2),
            ReactionCoordinate::Species(H2S),
            atom(OIL, 1),
            atom(OIL, 16),
        ]
    }

    pub fn hds(&self, hydrogen_per_sulfur: i32) -> AttributedReactionCard {
        AttributedReactionCard::admit_in_layout(
            self.card.clone(),
            &self.layout,
            self.coordinates(),
            vec![ReactionColumn {
                index: 7,
                coefficients: vec![-hydrogen_per_sulfur, 1, 2 * hydrogen_per_sulfur - 2, -1].into(),
            }],
        )
        .unwrap()
    }

    pub fn feed(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (H2, species(100, 300)),
                (H2S, species(3, -250)),
                (NH3, species(7, -111)),
                (
                    OIL,
                    MaterialAmount::Attributed {
                        bulk_umol: [1_000, 2_000, 100, 11, 5, 2, 1],
                        ash_ug: 7,
                    },
                ),
                (
                    OTHER,
                    MaterialAmount::Attributed {
                        bulk_umol: [10, 20, 7, 0, 0, 0, 0],
                        ash_ug: 3,
                    },
                ),
                (
                    SOLID,
                    MaterialAmount::Attributed {
                        bulk_umol: [0; 7],
                        ash_ug: 19,
                    },
                ),
            ],
            [
                (TraceAccount::OrganicChlorine(OIL), 1_234),
                (TraceAccount::OrganicChlorine(OTHER), 345),
                (TraceAccount::SodiumChloride, 77),
                (TraceAccount::Mercury, 19),
            ],
        )
        .unwrap()
    }

    pub fn replace(
        &self,
        stream: &StreamInventory,
        component: ComponentIx,
        amount: MaterialAmount,
    ) -> StreamInventory {
        let mut rows = stream.rows().to_map();
        rows.insert(component, amount);
        StreamInventory::new(
            &self.layout,
            rows,
            stream.traces().iter().map(|(&k, &v)| (k, v)),
        )
        .unwrap()
    }
}
