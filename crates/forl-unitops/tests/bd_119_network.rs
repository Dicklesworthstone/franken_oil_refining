use forl_balance::ApportionmentError;
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_thermo_bridge::{EnthalpyError, EnthalpyPartitionError};
use forl_unitops::network::*;

fn reference(label: &[u8]) -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("network-test-reference", label))
}

fn total(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .unwrap()
}

fn card(reference: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l0:network-fixture@1.0.0").unwrap(),
            digest: Digest32::of("network-test-card", b"nonreactive"),
        },
        reference,
        0,
    )
    .unwrap()
}

fn layout(label: &[u8]) -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("network-test-layout", label),
    };
    ComponentLayout::new(
        revision.clone(),
        vec![
            (
                ComponentIx(0),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("CH4").unwrap(),
                    atoms: vec![(1, 4), (6, 1)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            ),
            (
                ComponentIx(1),
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("synthetic-cut").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("network-test-weights", b"integer-fixture"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (16, 32_000_000),
            (11, 23_000_000),
            (17, 35_000_000),
        ],
    )
    .unwrap()
}

fn feed(layout: &ComponentLayout, reference: EnthalpyReferenceId, joules: i64) -> ProcessStream {
    let carbon = (1_i64 << 54) - 1;
    ProcessStream {
        inventory: StreamInventory::new(
            layout,
            [
                (
                    ComponentIx(0),
                    MaterialAmount::Species {
                        umol: 9,
                        carry_nmol: -333,
                    },
                ),
                (
                    ComponentIx(1),
                    MaterialAmount::Attributed {
                        bulk_umol: [carbon, 2 * carbon, 77, 0, 0, 0, 0],
                        ash_ug: 3,
                    },
                ),
            ],
            [
                (TraceAccount::OrganicChlorine(ComponentIx(1)), 1),
                (TraceAccount::SodiumChloride, 17),
            ],
        )
        .unwrap(),
        enthalpy: total(reference, joules),
    }
}

// An independent molecular and first-law audit, separate from the adapter's
// own generation logic. All test atoms have explicit fixture weights.
fn audit<K: UnitKernel>(
    layout: &ComponentLayout,
    kernel: &K,
    inputs: &[ProcessStream],
    output: &KernelOutput,
) {
    let in_material: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
    let out_material: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let in_energy: Vec<&dyn FlowEnthalpyPort> =
        inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
    let out_energy: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    let key = ScheduledStep {
        unit: UnitId::parse("SITE-TEST/HEADER-1").unwrap(),
        step: SimTimeNs(0),
    };
    let atom_weights = weights();
    let receipt = audit_unit_step(UnitStep {
        key: &key,
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout,
        weights: &atom_weights,
        materials: StepMaterials {
            inflows: &in_material,
            outflows: &out_material,
            ..Default::default()
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &in_energy,
            outlets: &out_energy,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
            ..Default::default()
        },
    })
    .unwrap();
    assert_eq!(receipt.energy().residual_j, 0);
}

#[test]
fn splitter_and_mixer_preserve_atoms_species_signed_carries_traces_and_energy() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let input = feed(&layout, r, -17);
    let split = ExactSplitter::new(card(r), vec![1, 1]).unwrap();
    let separated = split
        .evaluate(&layout, std::slice::from_ref(&input), &[])
        .unwrap();
    assert_eq!(split.spec().rung, Rung::L0);
    assert_eq!(
        separated.outlets[0].inventory.rows()[&ComponentIx(1)],
        MaterialAmount::Attributed {
            bulk_umol: [
                9_007_199_254_740_992,
                18_014_398_509_481_983,
                39,
                0,
                0,
                0,
                0
            ],
            ash_ug: 2,
        }
    );
    assert_eq!(separated.outlets[0].flow_enthalpy_on(r).unwrap(), -9);
    assert_eq!(separated.outlets[1].flow_enthalpy_on(r).unwrap(), -8);
    assert_eq!(separated.apportionment_receipts.last().unwrap().total, -17);
    audit(&layout, &split, std::slice::from_ref(&input), &separated);

    let mixer = Mixer::new(card(r), 2).unwrap();
    let recombined = mixer.evaluate(&layout, &separated.outlets, &[]).unwrap();
    assert_eq!(recombined.outlets, vec![input]);
    audit(&layout, &mixer, &separated.outlets, &recombined);
}

#[test]
fn signed_energy_limits_and_zero_weight_outlet_recombine_exactly() {
    let layout = layout(b"base");
    let r = reference(b"one");
    for joules in [i64::MIN, -17, -1, 0, 1, 17, i64::MAX] {
        let input = feed(&layout, r, joules);
        let splitter = ExactSplitter::new(card(r), vec![2, 0, 3]).unwrap();
        let output = splitter
            .evaluate(&layout, std::slice::from_ref(&input), &[])
            .unwrap();
        assert!(output.outlets[1].inventory.rows().is_empty());
        assert!(output.outlets[1].inventory.traces().is_empty());
        assert_eq!(output.outlets[1].flow_enthalpy_on(r).unwrap(), 0);
        let mixer = Mixer::new(card(r), 3).unwrap();
        let rejoined = mixer.evaluate(&layout, &output.outlets, &[]).unwrap();
        assert_eq!(rejoined.outlets, vec![input]);
        audit(&layout, &splitter, &[feed(&layout, r, joules)], &output);
    }
}

#[test]
fn invalid_weights_relay_the_balance_apportionment_refusal() {
    let r = reference(b"one");
    for (weights, expected) in [
        (vec![], ApportionmentError::ZeroDenominator),
        (vec![0, 0], ApportionmentError::ZeroDenominator),
        (vec![u64::MAX, 1], ApportionmentError::DenominatorOverflow),
    ] {
        let error = ExactSplitter::new(card(r), weights).err().unwrap();
        assert_eq!(error.refusal_code(), Some(102));
        assert_eq!(error.raised_by(), "forl-balance");
        assert_eq!(error.subcase(), Some("apportionment_domain_exceeded"));
        assert_eq!(error, NetworkKernelError::Apportionment(expected));
    }
}

#[test]
fn card_identity_binds_actual_split_weights_and_mixer_port_count() {
    let r = reference(b"one");
    let left = ExactSplitter::new(card(r), vec![1, 2]).unwrap();
    let same = ExactSplitter::new(card(r), vec![1, 2]).unwrap();
    let changed = ExactSplitter::new(card(r), vec![2, 1]).unwrap();
    assert_eq!(left.spec(), same.spec());
    assert_ne!(left.spec(), changed.spec());
    assert_ne!(
        Mixer::new(card(r), 1).unwrap().spec(),
        Mixer::new(card(r), 2).unwrap().spec()
    );
}

#[test]
fn dry_header_and_split_do_not_create_inventory_or_energy() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let header = Mixer::new(card(r), 0).unwrap();
    let dry = header.evaluate(&layout, &[], &[]).unwrap();
    assert!(dry.outlets[0].inventory.rows().is_empty());
    assert!(dry.outlets[0].inventory.traces().is_empty());
    assert_eq!(dry.outlets[0].flow_enthalpy_on(r).unwrap(), 0);
    audit(&layout, &header, &[], &dry);
    let split = ExactSplitter::new(card(r), vec![1, 1]).unwrap();
    let outputs = split.evaluate(&layout, &dry.outlets, &[]).unwrap();
    assert_eq!(outputs.outlets, vec![dry.outlets[0].clone(); 2]);
    audit(&layout, &split, &dry.outlets, &outputs);
}

#[test]
fn coarse_material_split_refuses_phantom_enthalpy_on_empty_leg() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let input = ProcessStream {
        inventory: StreamInventory::new(
            &layout,
            [(
                ComponentIx(0),
                MaterialAmount::Species {
                    umol: 1,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .unwrap(),
        enthalpy: total(r, 4),
    };
    let splitter = ExactSplitter::new(card(r), vec![1, 1]).unwrap();
    let error = splitter
        .evaluate(&layout, std::slice::from_ref(&input), &[])
        .unwrap_err();
    assert_eq!(error, NetworkKernelError::EnergyOnEmptyOutlet(1));
    assert_eq!(error.refusal_code(), Some(106));
    assert_eq!(input.flow_enthalpy_on(r).unwrap(), 4);
    assert_eq!(
        input.inventory.rows()[&ComponentIx(0)],
        MaterialAmount::Species {
            umol: 1,
            carry_nmol: 0,
        }
    );
}

#[test]
fn mixed_reference_ports_refuse_before_composition() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let foreign = feed(&layout, reference(b"two"), 11);
    let mixer = Mixer::new(card(r), 2).unwrap();
    let error = mixer
        .evaluate(&layout, &[feed(&layout, r, 7), foreign.clone()], &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.raised_by(), "forl-thermo-bridge");
    let splitter = ExactSplitter::new(card(r), vec![1, 1]).unwrap();
    let error = splitter.evaluate(&layout, &[foreign], &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
}

#[test]
fn adapters_reject_unexpected_ports_holdup_layout_and_rung() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let splitter = ExactSplitter::new(card(r), vec![1, 1]).unwrap();
    assert!(matches!(
        splitter.evaluate(&layout, &[], &[]),
        Err(NetworkKernelError::InputCount {
            role: InputRole::Inlet,
            expected: 1,
            actual: 0
        })
    ));
    let input = feed(&layout, r, 0);
    let holdup = ProcessHoldup {
        inventory: input.inventory.clone(),
        energy: StoredInternalEnergy::from_total_enthalpy(input.enthalpy, 0).unwrap(),
    };
    assert!(matches!(
        splitter.evaluate(&layout, std::slice::from_ref(&input), &[holdup]),
        Err(NetworkKernelError::InputCount {
            role: InputRole::OpeningHoldup,
            expected: 0,
            actual: 1
        })
    ));
    let foreign = feed(&self::layout(b"other"), r, 0);
    assert_eq!(
        splitter.evaluate(&layout, &[foreign], &[]).unwrap_err(),
        NetworkKernelError::Inventory(InventoryError::LayoutMismatch)
    );
    let bad = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l1:network-fixture@1.0.0").unwrap(),
            digest: Digest32::of("network-test-card", b"l1"),
        },
        r,
        0,
    )
    .unwrap();
    assert!(matches!(
        Mixer::new(bad, 1),
        Err(NetworkKernelError::RungMismatch)
    ));
}

#[test]
fn mixing_checks_extensive_energy_overflow_without_wrapping() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let mixer = Mixer::new(card(r), 2).unwrap();
    let input = feed(&layout, r, i64::MAX);
    assert_eq!(
        mixer
            .evaluate(&layout, &[input.clone(), input], &[])
            .unwrap_err(),
        NetworkKernelError::Enthalpy(EnthalpyError::Overflow)
    );
}

#[test]
fn function_adapter_keeps_original_error_type() {
    #[derive(Debug, Eq, PartialEq)]
    enum ExistingError {
        NoAdmittedPoint,
    }
    let r = reference(b"one");
    let kernel = FnKernel::new(
        Mixer::new(card(r), 1).unwrap().spec().clone(),
        |_: &ComponentLayout,
         _: &[ProcessStream],
         _: &[ProcessHoldup]|
         -> Result<KernelOutput, ExistingError> { Err(ExistingError::NoAdmittedPoint) },
    )
    .unwrap();
    let layout = layout(b"base");
    assert_eq!(
        kernel.evaluate(&layout, &[feed(&layout, r, 0)], &[]),
        Err(ExistingError::NoAdmittedPoint)
    );
}

#[test]
fn complete_enthalpy_partition_preserves_reference_and_rejects_new_energy() {
    let r = reference(b"one");
    for joules in [-7, 7] {
        let shares = if joules < 0 { [-4, -3] } else { [4, 3] };
        let parts = total(r, joules).partition(&shares).unwrap();
        assert_eq!(parts[0].flow_enthalpy_on(r).unwrap(), shares[0]);
        assert_eq!(parts[1].flow_enthalpy_on(r).unwrap(), shares[1]);
        assert_eq!(TotalEnthalpy::sum(r, &parts).unwrap(), total(r, joules));
        assert!(parts[0].flow_enthalpy_on(reference(b"other")).is_err());
    }
    assert_eq!(
        total(r, 7).partition(&[3, 3]),
        Err(EnthalpyPartitionError::NonConserving {
            expected_j: 7,
            actual_j: 6
        })
    );
    assert_eq!(
        total(r, 7).partition(&[8, -1]),
        Err(EnthalpyPartitionError::OppositeSign {
            index: 1,
            joules: -1
        })
    );
    assert_eq!(
        total(r, 0).partition(&[1, -1]),
        Err(EnthalpyPartitionError::OppositeSign {
            index: 0,
            joules: 1
        })
    );
}

#[test]
fn empty_inlet_with_phantom_energy_refuses_in_both_standalone_kernels() {
    let layout = layout(b"base");
    let r = reference(b"one");
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let phantom = ProcessStream {
        inventory: empty.clone(),
        enthalpy: total(r, 17),
    };
    let genuine = feed(&layout, r, 3);
    let mixer = Mixer::new(card(r), 2).unwrap();
    assert_eq!(
        mixer
            .evaluate(&layout, &[genuine.clone(), phantom.clone()], &[])
            .unwrap_err(),
        NetworkKernelError::EnergyOnEmptyInlet(1)
    );
    assert_eq!(
        mixer
            .evaluate(&layout, &[phantom.clone(), genuine], &[])
            .unwrap_err(),
        NetworkKernelError::EnergyOnEmptyInlet(0)
    );
    let splitter = ExactSplitter::new(card(r), vec![1, 1]).unwrap();
    let error = splitter.evaluate(&layout, &[phantom], &[]).unwrap_err();
    assert_eq!(error, NetworkKernelError::EnergyOnEmptyInlet(0));
    assert_eq!(error.refusal_code(), Some(103));
    // Empty material with genuinely zero energy remains a valid transfer.
    let zero = ProcessStream {
        inventory: empty,
        enthalpy: total(r, 0),
    };
    let result = splitter
        .evaluate(&layout, std::slice::from_ref(&zero), &[])
        .unwrap();
    assert_eq!(result.outlets, vec![zero; 2]);
}
