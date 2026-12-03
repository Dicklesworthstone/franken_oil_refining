use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::wastewater::{WastewaterAccount, WastewaterSpecification};
use std::collections::BTreeMap;

pub const WATER: ComponentIx = ComponentIx(0);
pub const OIL: ComponentIx = ComponentIx(1);
pub const AMMONIA: ComponentIx = ComponentIx(2);
pub const BENZENE: ComponentIx = ComponentIx(3);
pub const H2S: ComponentIx = ComponentIx(4);

pub struct Fixture {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
}

impl Fixture {
    pub fn new() -> Self {
        let reference = DependencyRef {
            kind: ReferenceKind::parse("synthetic-wastewater").unwrap(),
            digest: Digest32::of("wastewater-test", b"material-edition"),
        };
        let species = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("fixture-liquid").unwrap(),
        };
        let layout = ComponentLayout::new(
            reference.clone(),
            vec![
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (
                    OIL,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("oil-cut").unwrap(),
                        characterization: reference,
                    },
                ),
                (AMMONIA, species("NH3", vec![(1, 3), (7, 1)])),
                (BENZENE, species("C6H6", vec![(1, 6), (6, 6)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("wastewater-test", b"integer-weights"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
                (80, 200_000_000),
            ],
        )
        .unwrap();
        Self { layout, weights }
    }

    pub fn specification(&self) -> WastewaterSpecification {
        use WastewaterAccount::{Component, FreeTrace};
        WastewaterSpecification {
            characterization: Some(Digest32::of("wastewater-test", b"invented-recovery-data")),
            water: WATER,
            recoveries: BTreeMap::from([
                (Component(WATER), [1, 0, 0]),
                (Component(OIL), [1, 9, 0]),
                (Component(AMMONIA), [1, 0, 3]),
                (Component(BENZENE), [1, 0, 4]),
                (Component(H2S), [1, 0, 0]),
                (FreeTrace(TraceAccount::SodiumChloride), [1, 0, 0]),
                (FreeTrace(TraceAccount::Mercury), [1, 0, 9]),
            ]),
            temperature_k: 300.0,
            pressure_pa: 100_000.0,
            maximum_feed_mass_fg: 1_000_000_000_000_000_000_000,
            maximum_removed_mass_fg: None,
        }
    }

    /// Two actual inventories with independently chosen whole-material columns.
    /// At scale=1 the total is 60.0215 mg on the synthetic integer mass edition.
    pub fn feeds(&self, scale: i64) -> [StreamInventory; 2] {
        [
            StreamInventory::new(
                &self.layout,
                [
                    (WATER, species_amount(1000 * scale, 0)),
                    (
                        OIL,
                        MaterialAmount::Attributed {
                            bulk_umol: [1000 * scale, 2000 * scale, 0, 0, 0, 0, 0],
                            ash_ug: 100 * scale,
                        },
                    ),
                    (BENZENE, species_amount(100 * scale, 0)),
                ],
                [
                    (TraceAccount::OrganicChlorine(OIL), 100 * scale),
                    (TraceAccount::SodiumChloride, 1000 * scale),
                    (TraceAccount::Mercury, 100 * scale),
                ],
            )
            .unwrap(),
            StreamInventory::new(
                &self.layout,
                [
                    (WATER, species_amount(1000 * scale, 0)),
                    (AMMONIA, species_amount(100 * scale, 0)),
                    (H2S, species_amount(10 * scale, 0)),
                ],
                [],
            )
            .unwrap(),
        ]
    }
}

pub fn species_amount(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

pub fn nmol(stream: &StreamInventory, component: ComponentIx) -> i128 {
    match stream.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("expected a molecular component"),
    }
}
