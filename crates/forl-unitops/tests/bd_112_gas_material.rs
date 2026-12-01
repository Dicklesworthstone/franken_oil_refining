use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::fug::{KeyRecoverySpec, UnderwoodOptions};
use forl_unitops::gas_plant::column::{ColumnBinding, ColumnOperation, column_inventory};
use forl_unitops::gas_plant::quality::{AcidGasLimits, screen_lpg_acid_gas};
use forl_unitops::gas_plant::{
    AbsorberBinding, AbsorberOperation, GasPlantError, MolarBasis, Outlet, absorb_inventory,
    check_gas_capacity,
};
use std::collections::BTreeMap;

const PROPANE: ComponentIx = ComponentIx(0);
const BUTANE: ComponentIx = ComponentIx(1);
const H2S: ComponentIx = ComponentIx(2);
const COS: ComponentIx = ComponentIx(3);
const LEAN: ComponentIx = ComponentIx(4);
const CUT: ComponentIx = ComponentIx(5);

fn reference() -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("synthetic-gas-plant").unwrap(),
        digest: Digest32::of("fixture", b"gas-plant-material-v1"),
    }
}

fn context() -> (ComponentLayout, AtomicWeights) {
    let species = |name, atoms: Vec<_>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture-phase").unwrap(),
    };
    let cut = |name| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: reference(),
    };
    let layout = ComponentLayout::new(
        reference(),
        vec![
            (PROPANE, species("C3H8", vec![(1, 8), (6, 3)])),
            (BUTANE, species("C4H10", vec![(1, 10), (6, 4)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
            (COS, species("COS", vec![(6, 1), (8, 1), (16, 1)])),
            (LEAN, cut("nonvolatile-lean-oil")),
            (CUT, cut("gas-entrained-cut")),
        ],
    )
    .unwrap();
    // Synthetic integer weights for an independently calculable mass basis.
    let weights = AtomicWeights::new(
        reference().digest,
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
            (33, 75_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn molecule(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}
fn oil(carbon: i64, hydrogen: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
        ash_ug: 0,
    }
}
fn gas_bindings() -> BTreeMap<ComponentIx, AbsorberBinding> {
    BTreeMap::from([
        (
            PROPANE,
            AbsorberBinding {
                molar_basis: MolarBasis::Defined,
                equilibrium_k: 0.5,
            },
        ),
        (
            BUTANE,
            AbsorberBinding {
                molar_basis: MolarBasis::Defined,
                equilibrium_k: 0.25,
            },
        ),
    ])
}
fn lean_bindings() -> BTreeMap<ComponentIx, MolarBasis> {
    BTreeMap::from([(
        LEAN,
        MolarBasis::Attributed {
            molar_mass_fg_per_nmol: 140_000_000,
        },
    )])
}
fn operation() -> AbsorberOperation {
    AbsorberOperation {
        theoretical_stages: 5,
        recovery_denominator: 1_000_000_000,
    }
}
fn binary_feed(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(
        layout,
        [
            (PROPANE, molecule(1_000_000, 0)),
            (BUTANE, molecule(1_000_000, 0)),
        ],
        [],
    )
    .unwrap()
}
fn lean_feed(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(layout, [(LEAN, oil(10_000_000, 20_000_000))], []).unwrap()
}

#[test]
fn absorber_uses_actual_molar_stocks_and_retains_the_lean_solvent() {
    let (layout, weights) = context();
    let gas = binary_feed(&layout);
    let lean = lean_feed(&layout);
    let result = absorb_inventory(
        &layout,
        &weights,
        &gas,
        &lean,
        &gas_bindings(),
        &lean_bindings(),
        &BTreeMap::new(),
        operation(),
    )
    .unwrap();
    assert_eq!(result.gas_amount_nmol, 2_000_000_000);
    assert_eq!(result.lean_amount_nmol, 1_000_000_000);
    assert!((result.recoveries[0].absorbed_fraction - 5.0 / 6.0).abs() < 2e-15);
    assert!((result.recoveries[1].absorbed_fraction - 62.0 / 63.0).abs() < 2e-15);
    assert_eq!(result.rich_liquid.rows()[&LEAN], lean.rows()[&LEAN]);
    assert!(!result.receipts.is_empty());
    assert_eq!(
        StreamInventory::mix(&layout, &[result.residue_gas, result.rich_liquid]).unwrap(),
        StreamInventory::mix(&layout, &[gas, lean]).unwrap(),
    );
}

#[test]
fn zero_phase_flows_and_zero_stages_do_not_create_transfers_even_at_zero_k() {
    let (layout, weights) = context();
    let gas = binary_feed(&layout);
    let lean = lean_feed(&layout);
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let bindings: BTreeMap<_, _> = gas_bindings()
        .into_iter()
        .map(|(ix, mut b)| {
            b.equilibrium_k = 0.0;
            (ix, b)
        })
        .collect();
    for (input_lean, stages) in [(&empty, 5), (&lean, 0)] {
        let result = absorb_inventory(
            &layout,
            &weights,
            &gas,
            input_lean,
            &bindings,
            &lean_bindings(),
            &BTreeMap::new(),
            AbsorberOperation {
                theoretical_stages: stages,
                ..operation()
            },
        )
        .unwrap();
        assert_eq!(result.residue_gas, gas);
        assert_eq!(&result.rich_liquid, input_lean);
    }
    let zero_gas = absorb_inventory(
        &layout,
        &weights,
        &empty,
        &lean,
        &BTreeMap::new(),
        &lean_bindings(),
        &BTreeMap::new(),
        operation(),
    )
    .unwrap();
    assert_eq!(zero_gas.rich_liquid, lean);
    assert_eq!(zero_gas.residue_gas, empty);
    let complete = absorb_inventory(
        &layout,
        &weights,
        &gas,
        &lean,
        &bindings,
        &lean_bindings(),
        &BTreeMap::new(),
        operation(),
    )
    .unwrap();
    assert_eq!(complete.residue_gas, empty);
    assert_eq!(
        complete.rich_liquid,
        StreamInventory::mix(&layout, &[gas, lean]).unwrap()
    );
}

#[test]
fn gas_carries_pseudo_elements_ash_and_chlorine_recombine_exactly() {
    let (layout, weights) = context();
    let mut bindings = gas_bindings();
    bindings.insert(
        CUT,
        AbsorberBinding {
            molar_basis: MolarBasis::Attributed {
                molar_mass_fg_per_nmol: 200_000_000,
            },
            equilibrium_k: 0.1,
        },
    );
    let routes = BTreeMap::from([
        (TraceAccount::SodiumChloride, Outlet::Bottoms),
        (TraceAccount::Arsenic, Outlet::Overhead),
    ]);
    for seed in 1..64 {
        let gas = StreamInventory::new(
            &layout,
            [
                (PROPANE, molecule(5 * seed, -(seed as i16))),
                (BUTANE, molecule(7 * seed, (2 * seed) as i16)),
                (
                    CUT,
                    MaterialAmount::Attributed {
                        bulk_umol: [101 * seed, 199 * seed, 3 * seed, seed, 2 * seed, seed, seed],
                        ash_ug: seed,
                    },
                ),
            ],
            [
                (TraceAccount::OrganicChlorine(CUT), 31 * seed),
                (TraceAccount::SodiumChloride, 29 * seed),
                (TraceAccount::Arsenic, seed),
            ],
        )
        .unwrap();
        let lean = lean_feed(&layout);
        let result = absorb_inventory(
            &layout,
            &weights,
            &gas,
            &lean,
            &bindings,
            &lean_bindings(),
            &routes,
            AbsorberOperation {
                recovery_denominator: if seed % 2 == 0 { 7 } else { u64::MAX },
                ..operation()
            },
        )
        .unwrap();
        assert_eq!(
            result.rich_liquid.traces()[&TraceAccount::SodiumChloride],
            29 * seed
        );
        assert_eq!(result.residue_gas.traces()[&TraceAccount::Arsenic], seed);
        assert_eq!(
            StreamInventory::mix(&layout, &[result.residue_gas, result.rich_liquid]).unwrap(),
            StreamInventory::mix(&layout, &[gas, lean]).unwrap(),
        );
    }
}

#[test]
fn loaded_solvent_missing_models_and_unrouted_traces_are_refused() {
    let (layout, weights) = context();
    let gas = binary_feed(&layout);
    assert!(matches!(
        absorb_inventory(
            &layout,
            &weights,
            &gas,
            &gas,
            &gas_bindings(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            operation()
        ),
        Err(GasPlantError::LoadedLeanSolvent(_))
    ));
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    assert!(matches!(
        absorb_inventory(
            &layout,
            &weights,
            &gas,
            &empty,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            operation()
        ),
        Err(GasPlantError::MissingBinding(PROPANE))
    ));
    let trace = StreamInventory::new(&layout, [], [(TraceAccount::Arsenic, 1)]).unwrap();
    assert!(matches!(
        absorb_inventory(
            &layout,
            &weights,
            &trace,
            &empty,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            operation()
        ),
        Err(GasPlantError::MissingTraceRoute(TraceAccount::Arsenic))
    ));
    let wrong_basis = BTreeMap::from([(LEAN, MolarBasis::Defined)]);
    assert!(matches!(
        absorb_inventory(
            &layout,
            &weights,
            &gas,
            &lean_feed(&layout),
            &gas_bindings(),
            &wrong_basis,
            &BTreeMap::new(),
            operation()
        ),
        Err(GasPlantError::WrongStockKind(LEAN))
    ));
}

fn column_operation(stages: f64) -> ColumnOperation {
    ColumnOperation {
        keys: KeyRecoverySpec {
            light_key: PROPANE,
            heavy_key: BUTANE,
            light_to_distillate: 0.95,
            heavy_to_distillate: 0.05,
        },
        reflux_ratio: 1.65,
        installed_theoretical_stages: stages,
        underwood: UnderwoodOptions {
            feed_liquid_fraction: 1.0,
            root_tolerance: 1e-13,
            iteration_budget: 60,
        },
        recovery_denominator: 20,
    }
}
fn column_bindings() -> BTreeMap<ComponentIx, ColumnBinding> {
    BTreeMap::from([
        (
            PROPANE,
            ColumnBinding::Volatile {
                molar_basis: MolarBasis::Defined,
                relative_volatility: 2.5,
            },
        ),
        (
            BUTANE,
            ColumnBinding::Volatile {
                molar_basis: MolarBasis::Defined,
                relative_volatility: 1.0,
            },
        ),
        (LEAN, ColumnBinding::Bypass(Outlet::Bottoms)),
    ])
}

#[test]
fn fug_separation_routes_actual_stock_and_rejects_insufficient_installed_stages() {
    let (layout, weights) = context();
    let feed = binary_feed(&layout);
    let before = feed.digest();
    let result = column_inventory(
        &layout,
        &weights,
        &feed,
        &column_bindings(),
        &BTreeMap::new(),
        column_operation(13.0),
    )
    .unwrap();
    assert!((result.design.as_ref().unwrap().required_stages - 12.603405578563443).abs() < 1e-10);
    assert_eq!(result.distillate.rows()[&PROPANE], molecule(950_000, 0));
    assert_eq!(result.distillate.rows()[&BUTANE], molecule(50_000, 0));
    assert_eq!(
        StreamInventory::mix(&layout, &[result.distillate, result.bottoms]).unwrap(),
        feed
    );
    assert!(matches!(
        column_inventory(
            &layout,
            &weights,
            &feed,
            &column_bindings(),
            &BTreeMap::new(),
            column_operation(12.0)
        ),
        Err(GasPlantError::InsufficientStages { .. })
    ));
    assert_eq!(feed.digest(), before);
}

#[test]
fn bypass_phases_and_bound_chlorine_stay_in_their_declared_product() {
    let (layout, weights) = context();
    let lean = StreamInventory::new(
        &layout,
        [(LEAN, oil(101, 199))],
        [(TraceAccount::OrganicChlorine(LEAN), 17)],
    )
    .unwrap();
    let feed = StreamInventory::mix(&layout, &[binary_feed(&layout), lean.clone()]).unwrap();
    let result = column_inventory(
        &layout,
        &weights,
        &feed,
        &column_bindings(),
        &BTreeMap::new(),
        column_operation(13.0),
    )
    .unwrap();
    assert_eq!(result.bottoms.rows()[&LEAN], lean.rows()[&LEAN]);
    assert_eq!(result.bottoms.traces(), lean.traces());
    assert_eq!(
        StreamInventory::mix(&layout, &[result.distillate, result.bottoms]).unwrap(),
        feed
    );
    let no_flow = column_inventory(
        &layout,
        &weights,
        &lean,
        &column_bindings(),
        &BTreeMap::new(),
        column_operation(0.0),
    )
    .unwrap();
    assert!(no_flow.design.is_none());
    assert_eq!(no_flow.bottoms, lean);
}

fn limits() -> AcidGasLimits {
    AcidGasLimits {
        hydrogen_sulfide: H2S,
        carbonyl_sulfide: COS,
        maximum_h2s_mole_fraction: 1e-6,
        maximum_cos_mole_fraction: 0.5e-9,
    }
}

#[test]
fn lpg_acid_gas_screens_use_actual_molecular_carries_and_do_not_pass_empty_products() {
    let (layout, weights) = context();
    let product = StreamInventory::new(
        &layout,
        [
            (PROPANE, molecule(999_999, -1)),
            (H2S, molecule(1, 0)),
            (COS, molecule(0, 1)),
        ],
        [],
    )
    .unwrap();
    let bindings = BTreeMap::from([
        (PROPANE, MolarBasis::Defined),
        (H2S, MolarBasis::Defined),
        (COS, MolarBasis::Defined),
    ]);
    let result = screen_lpg_acid_gas(&layout, &weights, &product, &bindings, limits()).unwrap();
    assert_eq!(result.product_amount_nmol, 1_000_000_000);
    assert_eq!(result.h2s_mole_fraction, 1e-6);
    assert_eq!(result.cos_mole_fraction, 1e-9);
    assert!(result.h2s_passed);
    assert!(!result.cos_passed);
    assert!(!result.passed());
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    assert!(matches!(
        screen_lpg_acid_gas(&layout, &weights, &empty, &bindings, limits()),
        Err(GasPlantError::EmptyProduct)
    ));
    assert!(matches!(
        screen_lpg_acid_gas(
            &layout,
            &weights,
            &product,
            &bindings,
            AcidGasLimits {
                hydrogen_sulfide: PROPANE,
                ..limits()
            }
        ),
        Err(GasPlantError::InvalidAcidGasBinding(PROPANE))
    ));
}

#[test]
fn gas_handling_capacity_is_applied_to_interval_molar_flow() {
    assert_eq!(check_gas_capacity(2_000_000_000, 2.0, 1.0).unwrap(), 1.0);
    assert!(matches!(
        check_gas_capacity(2_000_000_000, 1.0, 1.9),
        Err(GasPlantError::CapacityExceeded { .. })
    ));
    assert!(matches!(
        check_gas_capacity(0, 0.0, 1.0),
        Err(GasPlantError::InvalidOperatingPoint)
    ));
}

#[test]
fn free_traces_bypass_with_gas_when_no_contact_is_possible() {
    let (layout, weights) = context();
    let trace = StreamInventory::new(&layout, [], [(TraceAccount::Arsenic, 17)]).unwrap();
    let gas = StreamInventory::mix(&layout, &[binary_feed(&layout), trace.clone()]).unwrap();
    let lean = lean_feed(&layout);
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let routes = BTreeMap::from([(TraceAccount::Arsenic, Outlet::Bottoms)]);
    for (input_gas, input_lean, stages) in [(&gas, &empty, 5), (&gas, &lean, 0), (&trace, &lean, 5)]
    {
        let result = absorb_inventory(
            &layout,
            &weights,
            input_gas,
            input_lean,
            &gas_bindings(),
            &lean_bindings(),
            &routes,
            AbsorberOperation {
                theoretical_stages: stages,
                ..operation()
            },
        )
        .unwrap();
        assert!(!result.contact_active);
        assert_eq!(&result.residue_gas, input_gas);
        assert_eq!(&result.rich_liquid, input_lean);
    }
}
