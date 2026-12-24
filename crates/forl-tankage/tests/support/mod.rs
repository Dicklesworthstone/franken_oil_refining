#![allow(
    dead_code,
    reason = "each test that includes this module uses its own part of it"
)]

use forl_stream::origin::{OriginBudget, OriginId, OriginVec, TauRet};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SegClassId, SpeciesToken, TankId};

pub const WATER: ComponentIx = ComponentIx(3);
pub const RESIDUE: ComponentIx = ComponentIx(8);
pub const FULL_MASS: u128 = 449_399_000_000;
pub const RETAINED_MASS: u128 = 262_764_000_000;
pub const DRAWN_MASS: u128 = 186_635_000_000;

pub struct Fixture {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
}

impl Fixture {
    pub fn new() -> Self {
        let revision = DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("tankage-fixture", b"heterogeneous-v1"),
        };
        let layout = ComponentLayout::new(
            revision.clone(),
            vec![
                (
                    WATER,
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse("H2O").unwrap(),
                        standard_state: ReferenceKind::parse("liquid").unwrap(),
                        atoms: vec![(1, 2), (8, 1)].into(),
                    },
                ),
                (
                    RESIDUE,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("resid").unwrap(),
                        characterization: revision,
                    },
                ),
            ],
        )
        .unwrap();
        // Deliberately simple declared weights make every fg expectation below
        // independently checkable. These are a synthetic edition, not a table claim.
        let weights = AtomicWeights::new(
            Digest32::of("tankage-fixture", b"integer-atomic-weights-v1"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (12, 24_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        Self { layout, weights }
    }

    /// The same layout with weights made up so that one nanomole of mercury weighs one femtogram, the least that a mass can be.
    pub fn with_the_lightest_grain() -> Self {
        let edition = Digest32::of("tankage-fixture", b"lightest-grain-v1");
        Self {
            weights: AtomicWeights::new(edition, &[(80, 1)]).unwrap(),
            ..Self::new()
        }
    }

    pub fn mercury(&self, nmol: i64) -> StreamInventory {
        StreamInventory::new(&self.layout, [], [(TraceAccount::Mercury, nmol)]).unwrap()
    }

    pub fn empty(&self) -> StreamInventory {
        StreamInventory::new(&self.layout, [], []).unwrap()
    }

    pub fn water(&self, umol: i64, carry_nmol: i16) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [(WATER, MaterialAmount::Species { umol, carry_nmol })],
            [],
        )
        .unwrap()
    }

    pub fn heterogeneous(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    WATER,
                    MaterialAmount::Species {
                        umol: 1,
                        carry_nmol: -600,
                    },
                ),
                (
                    RESIDUE,
                    MaterialAmount::Attributed {
                        bulk_umol: [11, 23, 3, 5, 7, 0, 0],
                        ash_ug: 9,
                    },
                ),
            ],
            [
                (TraceAccount::OrganicChlorine(RESIDUE), 3),
                (TraceAccount::MagnesiumChloride, 1),
            ],
        )
        .unwrap()
    }

    pub fn retained_half(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    WATER,
                    MaterialAmount::Species {
                        umol: 1,
                        carry_nmol: -800,
                    },
                ),
                (
                    RESIDUE,
                    MaterialAmount::Attributed {
                        bulk_umol: [6, 12, 2, 3, 4, 0, 0],
                        ash_ug: 5,
                    },
                ),
            ],
            [
                (TraceAccount::OrganicChlorine(RESIDUE), 2),
                (TraceAccount::MagnesiumChloride, 1),
            ],
        )
        .unwrap()
    }

    pub fn drawn_half(&self) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    WATER,
                    MaterialAmount::Species {
                        umol: 0,
                        carry_nmol: 200,
                    },
                ),
                (
                    RESIDUE,
                    MaterialAmount::Attributed {
                        bulk_umol: [5, 11, 1, 2, 3, 0, 0],
                        ash_ug: 4,
                    },
                ),
            ],
            [(TraceAccount::OrganicChlorine(RESIDUE), 1)],
        )
        .unwrap()
    }

    pub fn ten_origins(&self) -> OriginVec {
        let origins: Vec<_> = (1..=10)
            .map(|tag| OriginVec::single(origin(tag), 44_939_900_000).unwrap())
            .collect();
        OriginVec::merge_n_ary(
            &origins.iter().collect::<Vec<_>>(),
            TauRet::new(1, 100).unwrap(),
            OriginBudget { max_entries: 16 },
        )
        .unwrap()
    }
}

pub fn origin(tag: u8) -> OriginId {
    OriginId {
        source: Digest32::from_bytes([tag; 32]),
        card: Digest32::from_bytes([tag + 32; 32]),
    }
}

pub fn tank(number: u8) -> TankId {
    TankId::parse(&format!("fixture/TK-{number}")).unwrap()
}

pub fn class(name: &str) -> SegClassId {
    SegClassId::parse(name).unwrap()
}
