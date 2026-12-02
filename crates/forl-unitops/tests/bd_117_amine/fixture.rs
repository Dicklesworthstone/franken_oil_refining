use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::amine::{AmineSpecification, LoadingLimit};
use std::collections::{BTreeMap, BTreeSet};

pub const H2: ComponentIx = ComponentIx(0);
pub const N2: ComponentIx = ComponentIx(1);
pub const H2S: ComponentIx = ComponentIx(2);
pub const CO2: ComponentIx = ComponentIx(3);
pub const MEA: ComponentIx = ComponentIx(4);
pub const WATER: ComponentIx = ComponentIx(5);

pub fn layout() -> ComponentLayout {
    let species = |name, atoms: Vec<_>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic-amine-state").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic-amine-layout").unwrap(),
            digest: Digest32::of("amine-fixture", b"molecular-v1"),
        },
        vec![
            (H2, species("H2", vec![(1, 2)])),
            (N2, species("N2", vec![(7, 2)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (CO2, species("CO2", vec![(6, 1), (8, 2)])),
            (MEA, species("C2H7NO", vec![(1, 7), (6, 2), (7, 1), (8, 1)])),
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
        ],
    )
    .unwrap()
}

pub fn specification(capacity: LoadingLimit) -> AmineSpecification {
    AmineSpecification {
        amine: MEA,
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        acid_equilibria: BTreeMap::from([(H2S, 1.0), (CO2, 1.0)]),
        gas_carriers: BTreeSet::from([H2, N2]),
        liquid_carriers: BTreeSet::from([WATER]),
        theoretical_stages: 1,
        maximum_loading: capacity,
    }
}

pub fn species(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

pub fn mol(moles: i64) -> MaterialAmount {
    species(moles * 1_000_000, 0)
}

pub fn inventory(
    layout: &ComponentLayout,
    rows: impl IntoIterator<Item = (ComponentIx, MaterialAmount)>,
) -> StreamInventory {
    StreamInventory::new(layout, rows, []).unwrap()
}

pub fn nmol(inventory: &StreamInventory, component: ComponentIx) -> i128 {
    match inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        _ => panic!("molecular fixture"),
    }
}

pub fn assert_closed(
    layout: &ComponentLayout,
    gas: &StreamInventory,
    lean: &StreamInventory,
    sweet: &StreamInventory,
    rich: &StreamInventory,
) {
    let input = StreamInventory::mix(layout, &[gas.clone(), lean.clone()]).unwrap();
    let output = StreamInventory::mix(layout, &[sweet.clone(), rich.clone()]).unwrap();
    assert_eq!(
        input, output,
        "complete species, signed carries and traces must recombine"
    );
    assert_eq!(
        input.elements(layout).unwrap(),
        output.elements(layout).unwrap()
    );
}
