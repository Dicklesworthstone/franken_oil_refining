//! Explicit synthetic C7 P/N/A chemistry for independent reformer witnesses.
//! The supplied curves are accounting fixtures, not refinery calibration.

#![allow(
    dead_code,
    reason = "each test that includes this module uses its own part of it"
)]

use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementMassFractionLimit,
    ElementQualitySpec, MaterialAmount, StreamInventory,
};
use forl_types::{
    DependencyRef, Digest32, PassportId, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef,
};
use forl_unitops::reformer::{
    CatalystLaw, HydrogenCarbonBand, MonotoneSurface, PnaClass, ReactionKind, ReformerCard,
    ReformerChannel, ReformerConfig, ReformerGrid, Trend,
};
use std::collections::BTreeMap;

pub const P: ComponentIx = ComponentIx(0);
pub const N: ComponentIx = ComponentIx(1);
pub const A: ComponentIx = ComponentIx(2);
pub const H2: ComponentIx = ComponentIx(3);
pub const PROPANE: ComponentIx = ComponentIx(4);
pub const BUTANE: ComponentIx = ComponentIx(5);
pub const COKE: ComponentIx = ComponentIx(6);
pub const N2: ComponentIx = ComponentIx(7);

pub fn source(tag: &str) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:reformer:l1:synthetic-c7@0.1.0").unwrap(),
        digest: Digest32::of("reformer.fixture.card", tag.as_bytes()),
    }
}

pub fn context() -> (ComponentLayout, AtomicWeights) {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-c7-pna").unwrap(),
        digest: Digest32::of("reformer.fixture.layout", b"v1"),
    };
    let pseudo = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let molecule = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into_boxed_slice(),
        standard_state: ReferenceKind::parse("synthetic-gas").unwrap(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (P, pseudo("paraffin")),
            (N, pseudo("naphthene")),
            (A, pseudo("aromatic")),
            (H2, molecule("H2", vec![(1, 2)])),
            (PROPANE, molecule("C3H8", vec![(1, 8), (6, 3)])),
            (BUTANE, molecule("C4H10", vec![(1, 10), (6, 4)])),
            (
                COKE,
                ComponentKind::AttributedLump {
                    class: ReferenceKind::parse("hydrogen-bearing-coke").unwrap(),
                    card: revision.clone(),
                },
            ),
            (N2, molecule("N2", vec![(7, 2)])),
        ],
    )
    .unwrap();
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
    (layout, weights)
}

fn atom(component: ComponentIx, atomic_number: u8) -> ReactionCoordinate {
    ReactionCoordinate::AttributedElement {
        component,
        atomic_number,
    }
}

/// C7H14 -> C7H8 + 3H2; C7H16 -> C7H8 + 4H2;
/// C7H16 + H2 -> C3H8 + C4H10; C7H8 -> C7H2(coke) + 3H2.
pub fn reactions(layout: &ComponentLayout, card: UnitCardRef) -> AttributedReactionCard {
    use ReactionCoordinate::Species;
    let mut coordinates: Vec<_> = [H2, PROPANE, BUTANE]
        .into_iter()
        .map(Species)
        .chain(
            [P, N, A, COKE]
                .into_iter()
                .flat_map(|component| [atom(component, 1), atom(component, 6)]),
        )
        .collect();
    coordinates.sort();
    let columns = [
        vec![
            (atom(N, 6), -7),
            (atom(N, 1), -14),
            (atom(A, 6), 7),
            (atom(A, 1), 8),
            (Species(H2), 3),
        ],
        vec![
            (atom(P, 6), -7),
            (atom(P, 1), -16),
            (atom(A, 6), 7),
            (atom(A, 1), 8),
            (Species(H2), 4),
        ],
        vec![
            (atom(P, 6), -7),
            (atom(P, 1), -16),
            (Species(H2), -1),
            (Species(PROPANE), 1),
            (Species(BUTANE), 1),
        ],
        vec![
            (atom(A, 6), -7),
            (atom(A, 1), -8),
            (atom(COKE, 6), 7),
            (atom(COKE, 1), 2),
            (Species(H2), 3),
        ],
    ]
    .into_iter()
    .enumerate()
    .map(|(index, entries)| {
        let entries: BTreeMap<_, _> = entries.into_iter().collect();
        ReactionColumn {
            index: index as u32,
            coefficients: coordinates
                .iter()
                .map(|coordinate| entries.get(coordinate).copied().unwrap_or(0))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    })
    .collect();
    AttributedReactionCard::admit_in_layout(card, layout, coordinates, columns).unwrap()
}

pub fn constant(value: f64) -> MonotoneSurface {
    MonotoneSurface {
        values: vec![value; 4],
        ron_trend: Trend::Constant,
        feed_trend: Trend::Constant,
    }
}

pub fn configuration() -> ReformerConfig {
    ReformerConfig {
        hydrogen: H2,
        coke: COKE,
        feed_classes: [
            (P, PnaClass::Paraffin),
            (N, PnaClass::Naphthene),
            (A, PnaClass::Aromatic),
        ]
        .into_iter()
        .collect(),
        grid: ReformerGrid {
            ron: vec![95.0, 105.0],
            n_plus_2a: vec![0.0, 2.0],
        },
        channels: vec![
            ReformerChannel {
                reaction: 0,
                driver: N,
                kind: ReactionKind::NaphtheneDehydrogenation,
                fraction: constant(0.5),
            },
            ReformerChannel {
                reaction: 1,
                driver: P,
                kind: ReactionKind::ParaffinDehydrocyclization,
                fraction: constant(0.25),
            },
            ReformerChannel {
                reaction: 2,
                driver: P,
                kind: ReactionKind::Hydrocracking,
                fraction: constant(0.1),
            },
            ReformerChannel {
                reaction: 3,
                driver: A,
                kind: ReactionKind::CokeLaydown,
                fraction: constant(0.1),
            },
        ],
        base_wait_k: constant(750.0),
        catalyst: CatalystLaw {
            clean_catalyst_mass_fg: 100_000_000_000_000,
            fresh_activity: 1.0,
            deactivation_per_coke_mass_ratio: 4.0,
            minimum_activity: 0.1,
            maximum_coke_mass_fg: 20_000_000_000_000,
            wait_activity_coefficient_k: 100.0,
            maximum_wait_k: 790.0,
        },
        hydrogen_to_carbon: vec![
            HydrogenCarbonBand {
                component: P,
                minimum: [2, 1],
                maximum: [5, 2],
            },
            HydrogenCarbonBand {
                component: N,
                minimum: [2, 1],
                maximum: [2, 1],
            },
            HydrogenCarbonBand {
                component: A,
                minimum: [1, 1],
                maximum: [3, 2],
            },
            HydrogenCarbonBand {
                component: COKE,
                minimum: [1, 4],
                maximum: [1, 3],
            },
        ],
        feed_quality: ElementQualitySpec::new(vec![ElementMassFractionLimit {
            passport: PassportId::parse("PP-SITE-000001-REF-1-feed-sulfur").unwrap(),
            element: 16,
            maximum_numerator: 1,
            maximum_denominator: 2_000_000,
        }])
        .unwrap(),
        denominator: 1_000_000,
    }
}

pub fn card(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    config: ReformerConfig,
) -> ReformerCard {
    ReformerCard::new(layout, weights, reactions(layout, source("v1")), config).unwrap()
}

pub fn attributed(carbon: i64, hydrogen: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
        ash_ug: 0,
    }
}

pub fn feed(
    layout: &ComponentLayout,
    paraffin: i64,
    naphthene: i64,
    aromatic: i64,
) -> StreamInventory {
    StreamInventory::new(
        layout,
        [
            (P, attributed(7 * paraffin, 16 * paraffin)),
            (N, attributed(7 * naphthene, 14 * naphthene)),
            (A, attributed(7 * aromatic, 8 * aromatic)),
        ],
        [],
    )
    .unwrap()
}

pub fn gas(layout: &ComponentLayout, hydrogen: i64, carry_nmol: i16) -> StreamInventory {
    StreamInventory::new(
        layout,
        [(
            H2,
            MaterialAmount::Species {
                umol: hydrogen,
                carry_nmol,
            },
        )],
        [],
    )
    .unwrap()
}

pub fn empty(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(layout, [], []).unwrap()
}

pub fn component_atoms(inventory: &StreamInventory, component: ComponentIx) -> [i64; 7] {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => *bulk_umol,
        None => [0; 7],
        _ => panic!("attributed test component expected"),
    }
}

pub fn species_nmol(inventory: &StreamInventory, component: ComponentIx) -> i128 {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined test species expected"),
    }
}

/// Independent C/H projection from the fixture's explicit formulas. It does
/// not ask the production reaction card or balance auditor for its answer.
pub fn carbon_hydrogen_nmol(inventory: &StreamInventory) -> (i128, i128) {
    let mut carbon = 0;
    let mut hydrogen = 0;
    for (&component, &amount) in inventory.rows() {
        match amount {
            MaterialAmount::Attributed { bulk_umol, .. } => {
                carbon += i128::from(bulk_umol[0]) * 1000;
                hydrogen += i128::from(bulk_umol[1]) * 1000;
            }
            MaterialAmount::Species { umol, carry_nmol } => {
                let amount = i128::from(umol) * 1000 + i128::from(carry_nmol);
                let (c, h) = match component {
                    H2 => (0, 2),
                    PROPANE => (3, 8),
                    BUTANE => (4, 10),
                    N2 => (0, 0),
                    _ => panic!("unknown fixture molecule"),
                };
                carbon += amount * c;
                hydrogen += amount * h;
            }
        }
    }
    (carbon, hydrogen)
}
