//! One uptake sets the amine absorber's slip and its rich loading, and the absorber names the pinch that stops it.

use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::amine::{
    AcidGasTransfer, AmineCard, AmineLimit, AmineProducts, AmineSpecification, LoadingLimit,
};
use std::collections::{BTreeMap, BTreeSet};

const H2: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const MEA: ComponentIx = ComponentIx(2);
/// One kmol in µmol.
const KMOL: i64 = 1_000_000_000;

fn layout() -> ComponentLayout {
    let state = ReferenceKind::parse("fixture").unwrap();
    let species = |name, atoms: Vec<_>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: state.clone(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: state.clone(),
            digest: Digest32::of("amine-pinch-fixture", b"layout"),
        },
        vec![
            (H2, species("H2", vec![(1, 2)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (MEA, species("C2H7NO", vec![(1, 7), (6, 2), (7, 1), (8, 1)])),
        ],
    )
    .unwrap()
}

/// This much H2S in `carrier`: hydrogen or amine.
fn mixture(layout: &ComponentLayout, carrier: (ComponentIx, i64), acid: i64) -> StreamInventory {
    let rows = [carrier, (H2S, acid)].map(|(component, umol)| {
        let amount = MaterialAmount::Species {
            umol,
            carry_nmol: 0,
        };
        (component, amount)
    });
    StreamInventory::new(layout, rows, []).unwrap()
}

/// `slope` is the carrier-free gas ratio over the loading that it is in equilibrium with.
fn absorb(
    layout: &ComponentLayout,
    [gas, lean]: [&StreamInventory; 2],
    slope: f64,
    theoretical_stages: u16,
    [acid_parts, amine_parts]: [u64; 2],
) -> AmineProducts {
    let specification = AmineSpecification {
        amine: MEA,
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        acid_equilibria: BTreeMap::from([(H2S, slope)]),
        gas_carriers: BTreeSet::from([H2]),
        liquid_carriers: BTreeSet::new(),
        theoretical_stages,
        maximum_loading: LoadingLimit {
            acid_parts,
            amine_parts,
        },
    };
    let card = AmineCard::new(layout, specification).unwrap();
    card.run(layout, gas, lean).unwrap()
}

/// Sulfur atoms of the first two streams that are in neither of the last two.
fn lost_sulfur_nmol(
    layout: &ComponentLayout,
    fed: [&StreamInventory; 2],
    made: [&StreamInventory; 2],
) -> i128 {
    let sulfur = |streams: [&StreamInventory; 2]| -> i128 {
        streams
            .into_iter()
            .map(|stream| stream.elements(layout).unwrap().atoms_nmol[16])
            .sum()
    };
    sulfur(fed) - sulfur(made)
}

/// The planted pairing: the outlet gas comes from a removal of 99 %, and the pickup from the room that the loading leaves.
fn paired(gas_acid: i64, lean_acid: i64, amine: i64) -> [i64; 2] {
    let removed = gas_acid / 100 * 99;
    let room = amine / 100 * 45 - lean_acid;
    [gas_acid - removed, lean_acid + removed.min(room)]
}

#[test]
fn a_slip_and_a_pickup_from_two_formulas_lose_sulfur() {
    let layout = layout();
    let (carrier, amine) = ((H2, 980 * KMOL), (MEA, 40 * KMOL));
    let (gas_acid, lean_acid) = (20 * KMOL, 2 * KMOL / 5);
    let gas = mixture(&layout, carrier, gas_acid);
    let lean = mixture(&layout, amine, lean_acid);

    let [slip, rich_acid] = paired(gas_acid, lean_acid, amine.1);
    // 1 % of 20 kmol leaves with the gas, and 40 * 0.45 = 18 kmol with the amine.
    assert_eq!([slip, rich_acid], [KMOL / 5, 18 * KMOL]);
    let planted = [
        mixture(&layout, carrier, slip),
        mixture(&layout, amine, rich_acid),
    ];
    // 20.4 - 0.2 - 18 = 2.2 kmol.
    assert_eq!(
        lost_sulfur_nmol(&layout, [&gas, &lean], planted.each_ref()),
        2_200_000_000_000
    );

    // The card on the same streams, with stages enough that only the loading limits it.
    let run = absorb(&layout, [&gas, &lean], 0.0001, 4, [45, 100]);
    let made = [&run.sweet_gas, &run.rich_solvent];
    assert_eq!(lost_sulfur_nmol(&layout, [&gas, &lean], made), 0);
    assert_eq!(run.rich_solvent, planted[1]);
    // What the pairing loses stays in the gas: 0.2 + 2.2 = 2.4 kmol.
    assert_eq!(run.sweet_gas, mixture(&layout, carrier, 12 * KMOL / 5));
    assert_eq!(run.transfers[0].limit, AmineLimit::SharedLoadingCapacity);
}

#[test]
fn the_pinch_that_binds_is_reported_whichever_way_the_acid_moves() {
    const MOL: i64 = 1_000_000;
    let layout = layout();
    // 1000 mol of hydrogen meet 1000 mol of amine, so that ratio and loading are both the acid in mol / 1000.
    for (slope, gas_acid, lean_acid, moved, pinch) in [
        // The gas leaves at 0.5 * 10 = 5 mol, in equilibrium with the lean amine: 100 - 5.
        (0.5, 100, 10, 95, AmineLimit::LeanEndPinch),
        // The amine leaves at 100 / 2 = 50 mol, in equilibrium with the sour gas: 50 - 10.
        (2.0, 100, 10, 40, AmineLimit::RichEndPinch),
        // Clean gas strips the amine until it holds 0.5 * 100 = 50 mol itself.
        (0.5, 0, 100, -50, AmineLimit::LeanEndPinch),
        // Nearly clean gas strips the amine down to 10 / 2 = 5 mol.
        (2.0, 10, 100, -95, AmineLimit::RichEndPinch),
    ] {
        let gas = mixture(&layout, (H2, 1000 * MOL), gas_acid * MOL);
        let lean = mixture(&layout, (MEA, 1000 * MOL), lean_acid * MOL);
        let run = |stages| absorb(&layout, [&gas, &lean], slope, stages, [1, 1]);
        // How far each end is from equilibrium, as a carrier-free gas ratio.
        let driving = |transfer: &AcidGasTransfer| {
            let leaves = transfer.outlet_gas_nmol as f64 / 1e12;
            let enters = transfer.inlet_gas_nmol as f64 / 1e12;
            [
                (leaves - slope * transfer.lean_loading).abs(),
                (enters - slope * transfer.rich_loading).abs(),
            ]
        };

        let many = run(200);
        let transfer = &many.transfers[0];
        assert_eq!(transfer.limit, pinch, "{slope} {gas_acid} {lean_acid}");
        assert_eq!(transfer.transferred_nmol, i128::from(moved) * 1_000_000_000);
        let [lean_end, rich_end] = driving(transfer);
        let (closed, open) = match pinch {
            AmineLimit::LeanEndPinch => (lean_end, rich_end),
            _ => (rich_end, lean_end),
        };
        assert!(closed < 1e-12 && open > 0.01, "{lean_end} {rich_end}");
        let made = [&many.sweet_gas, &many.rich_solvent];
        assert_eq!(lost_sulfur_nmol(&layout, [&gas, &lean], made), 0);

        // One stage reaches neither pinch, and then the stages are the limit.
        let one = run(1);
        assert_eq!(one.transfers[0].limit, AmineLimit::FiniteStages);
        assert!(
            driving(&one.transfers[0])
                .into_iter()
                .all(|left| left > 0.01)
        );
    }
}
