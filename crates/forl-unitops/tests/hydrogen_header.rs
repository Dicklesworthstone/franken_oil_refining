//! Independent synthetic hydrogen-header material and energy witnesses.
use forl_stream::energy::EnthalpyReferenceId;
use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{
    DependencyRef, Digest32, PassportId, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};
use forl_unitops::hydrogen_header::*;
use forl_unitops::network::hydrogen::{HydrogenHeaderKernel, HydrogenHeaderKernelError};
use forl_unitops::network::{
    EnergyCard, FlowEnthalpyPort, FormationEnthalpy, KernelOutput, ProcessStream, ResidualEnthalpy,
    SensibleEnthalpy, TotalEnthalpy, UnitKernel,
};
use std::collections::BTreeSet;

const H2: ComponentIx = ComponentIx(0);
const CH4: ComponentIx = ComponentIx(1);
const N2: ComponentIx = ComponentIx(2);
const O2: ComponentIx = ComponentIx(3);
const H2_COPY: ComponentIx = ComponentIx(4);

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-hydrogen").unwrap(),
        digest: Digest32::of("hydrogen-header-fixture", b"layout"),
    };
    let species = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    ComponentLayout::new(
        revision,
        vec![
            (H2, species("H2", vec![(1, 2)])),
            (CH4, species("CH4", vec![(1, 4), (6, 1)])),
            (N2, species("N2", vec![(7, 2)])),
            (O2, species("O2", vec![(8, 2)])),
            (H2_COPY, species("H2", vec![(1, 2)])),
        ],
    )
    .unwrap()
}

fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-H2-1-{name}")).unwrap()
}

fn unit(kind: &str) -> UnitId {
    UnitId::parse(&format!("test/{kind}-1")).unwrap()
}

fn purity(numerator: u32, denominator: u32) -> HydrogenPurity {
    HydrogenPurity {
        numerator,
        denominator,
    }
}

fn specification() -> HydrogenHeaderSpecification {
    HydrogenHeaderSpecification {
        hydrogen: H2,
        admitted_species: BTreeSet::from([H2, CH4, N2]),
        pressure_pa: 100_000,
        split_denominator: 10,
        availability_passport: passport("available"),
        sources: vec![
            HydrogenSource {
                unit: unit("PSA"),
                maximum_hydrogen_nmol: 2_000_000,
                pressure_pa: 200_000,
                capacity_passport: passport("psa-capacity"),
                pressure_passport: passport("psa-pressure"),
            },
            HydrogenSource {
                unit: unit("SMR"),
                maximum_hydrogen_nmol: 2_000_000,
                pressure_pa: 200_000,
                capacity_passport: passport("smr-capacity"),
                pressure_passport: passport("smr-pressure"),
            },
        ],
        consumers: vec![
            HydrogenConsumer {
                unit: unit("HT"),
                minimum_purity: purity(4, 5),
                minimum_pressure_pa: 100_000,
                purity_passport: passport("ht-purity"),
                pressure_passport: passport("ht-pressure"),
            },
            HydrogenConsumer {
                unit: unit("TGTU"),
                minimum_purity: purity(4, 5),
                minimum_pressure_pa: 100_000,
                purity_passport: passport("tgtu-purity"),
                pressure_passport: passport("tgtu-pressure"),
            },
        ],
    }
}

fn gas(layout: &ComponentLayout, rows: &[(ComponentIx, i64, i16)]) -> StreamInventory {
    StreamInventory::new(
        layout,
        rows.iter()
            .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol })),
        [],
    )
    .unwrap()
}

fn empty(layout: &ComponentLayout) -> StreamInventory {
    gas(layout, &[])
}

fn nmol(inventory: &StreamInventory, ix: ComponentIx) -> i128 {
    match inventory.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("molecular fixture"),
    }
}

fn atoms(inventory: &StreamInventory) -> [i128; 4] {
    [
        nmol(inventory, CH4),
        2 * nmol(inventory, H2) + 4 * nmol(inventory, CH4) + 2 * nmol(inventory, H2_COPY),
        2 * nmol(inventory, N2),
        2 * nmol(inventory, O2),
    ]
}

fn assert_closed(inputs: &[StreamInventory], run: &HydrogenHeaderProducts) {
    let products: Vec<_> = run
        .deliveries
        .iter()
        .chain(std::iter::once(&run.surplus))
        .chain(run.unused_sources.iter())
        .collect();
    for ix in [H2, CH4, N2, O2, H2_COPY] {
        assert_eq!(
            inputs.iter().map(|s| nmol(s, ix)).sum::<i128>(),
            products.iter().map(|s| nmol(s, ix)).sum::<i128>(),
            "species {ix:?}",
        );
    }
    for column in 0..4 {
        assert_eq!(
            inputs.iter().map(|s| atoms(s)[column]).sum::<i128>(),
            products.iter().map(|s| atoms(s)[column]).sum::<i128>(),
        );
    }
    for (delivery, report) in run.deliveries.iter().zip(&run.consumers) {
        assert_eq!(nmol(delivery, H2) as u128, report.delivered.hydrogen_nmol);
        assert_eq!(
            report.delivered.hydrogen_nmol + report.unserved_hydrogen_nmol,
            report.requested_hydrogen_nmol + report.excess_hydrogen_nmol,
        );
    }
}

fn nominal_inputs(layout: &ComponentLayout) -> [StreamInventory; 2] {
    [
        gas(layout, &[(H2, 80, 0), (CH4, 20, 0)]),
        gas(layout, &[(H2, 90, 0), (N2, 10, 0)]),
    ]
}

#[test]
fn exact_mixing_routes_real_hydrogen_and_impurities_to_multiple_consumers() {
    let layout = layout();
    let header = HydrogenHeaderCard::new(&layout, specification()).unwrap();
    let inputs = nominal_inputs(&layout);
    let run = header.run(&layout, &inputs, &[85_000, 34_000]).unwrap();
    assert_eq!(
        run.mixed_composition,
        HydrogenComposition {
            hydrogen_nmol: 170_000,
            total_nmol: 200_000,
        },
    );
    assert_eq!(
        [
            nmol(&run.deliveries[0], H2),
            nmol(&run.deliveries[0], CH4),
            nmol(&run.deliveries[0], N2),
        ],
        [85_000, 10_000, 5_000],
    );
    assert_eq!(
        [
            nmol(&run.deliveries[1], H2),
            nmol(&run.deliveries[1], CH4),
            nmol(&run.deliveries[1], N2),
        ],
        [34_000, 4_000, 2_000],
    );
    assert_eq!(nmol(&run.surplus, H2), 51_000);
    assert_eq!(run.consumers[0].selected_parts, 5);
    assert_eq!(run.consumers[1].selected_parts, 4);
    assert!(
        run.consumers
            .iter()
            .all(|r| r.status == HydrogenDeliveryStatus::Met)
    );
    assert!(!run.receipts.is_empty());
    assert_closed(&inputs, &run);
}

#[test]
fn shortage_within_rated_capacity_reduces_real_delivery_without_a_refusal() {
    let layout = layout();
    let mut spec = specification();
    for consumer in &mut spec.consumers {
        consumer.minimum_purity = purity(1, 2);
    }
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    let inputs = [gas(&layout, &[(H2, 3, 0), (CH4, 1, 0)]), empty(&layout)];
    let run = header.run(&layout, &inputs, &[4_000, 4_000]).unwrap();
    assert_eq!(nmol(&run.deliveries[0], H2), 3_000);
    assert_eq!(nmol(&run.deliveries[1], H2), 0);
    assert_eq!(run.consumers[0].unserved_hydrogen_nmol, 1_000);
    assert_eq!(run.consumers[1].unserved_hydrogen_nmol, 4_000);
    assert!(
        run.consumers
            .iter()
            .all(|r| r.status == HydrogenDeliveryStatus::SupplyLimited)
    );
    assert_eq!(
        run.consumers[1].binding_passport,
        Some(passport("available"))
    );
    assert_closed(&inputs, &run);
}

#[test]
fn requests_above_nameplates_and_actual_source_overload_refuse_111() {
    let layout = layout();
    let mut spec = specification();
    spec.sources[0].maximum_hydrogen_nmol = 3_000;
    spec.sources[1].maximum_hydrogen_nmol = 2_000;
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    header.validate_requests(&[3_000, 2_000]).unwrap();
    let error = header.validate_requests(&[3_000, 2_001]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(
        error,
        HydrogenHeaderError::RequestCapacityExceeded {
            maximum_nmol: 5_000,
            ..
        },
    ));
    let inputs = [gas(&layout, &[(H2, 3, 1)]), empty(&layout)];
    let error = header.run(&layout, &inputs, &[0, 0]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(
        error,
        HydrogenHeaderError::SourceCapacityExceeded {
            actual_nmol: 3_001,
            ..
        },
    ));
}

#[test]
fn low_source_pressure_cannot_become_compressed_header_supply() {
    let layout = layout();
    let mut spec = specification();
    spec.sources[0].pressure_pa = 99_999;
    spec.consumers[1].minimum_pressure_pa = 100_001;
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    let inputs = [
        gas(&layout, &[(H2, 30, -1), (CH4, 5, 1)]),
        gas(&layout, &[(H2, 20, 0)]),
    ];
    let run = header.run(&layout, &inputs, &[10_000, 5_000]).unwrap();
    assert_eq!(run.unused_sources[0], inputs[0]);
    assert_eq!(
        run.sources[0].binding_passport,
        Some(passport("psa-pressure"))
    );
    assert_eq!(nmol(&run.deliveries[0], H2), 10_000);
    assert_eq!(nmol(&run.deliveries[1], H2), 0);
    assert_eq!(
        run.consumers[1].status,
        HydrogenDeliveryStatus::PressureLimited
    );
    assert_eq!(
        run.consumers[1].binding_passport,
        Some(passport("tgtu-pressure"))
    );
    assert_eq!(nmol(&run.surplus, H2), 10_000);
    assert_closed(&inputs, &run);
}

#[test]
fn purity_rejection_leaves_gas_for_a_compatible_later_consumer() {
    let layout = layout();
    let mut spec = specification();
    spec.consumers[0].minimum_purity = purity(9, 10);
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    let inputs = nominal_inputs(&layout);
    let run = header.run(&layout, &inputs, &[10_000, 85_000]).unwrap();
    assert_eq!(
        run.consumers[0].status,
        HydrogenDeliveryStatus::PurityLimited
    );
    assert_eq!(
        run.consumers[0].binding_passport,
        Some(passport("ht-purity"))
    );
    assert_eq!(run.consumers[0].unserved_hydrogen_nmol, 10_000);
    assert_eq!(nmol(&run.deliveries[0], H2), 0);
    assert_eq!(nmol(&run.deliveries[1], H2), 85_000);
    assert_closed(&inputs, &run);
}

#[test]
fn finite_grain_draw_is_rechecked_for_actual_purity() {
    let layout = layout();
    let mut spec = specification();
    spec.consumers[1].minimum_purity = purity(7, 10);
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    let inputs = [
        gas(&layout, &[(H2, 0, 10), (CH4, 0, 1), (N2, 0, 1)]),
        empty(&layout),
    ];
    let run = header.run(&layout, &inputs, &[6, 6]).unwrap();
    // All stocks are at nmol grain. Parent is 10/12 H2; the minimum 6/10 draw
    // is 6 H2 + 1 CH4 + 1 N2, below the first consumer's 80% minimum.
    assert!(run.mixed_composition.meets(purity(4, 5)).unwrap());
    assert_eq!(
        run.consumers[0].status,
        HydrogenDeliveryStatus::PurityLimited
    );
    assert_eq!(run.consumers[0].selected_parts, 0);
    assert_eq!(run.consumers[1].selected_parts, 6);
    assert_eq!(
        run.consumers[1].delivered,
        HydrogenComposition {
            hydrogen_nmol: 6,
            total_nmol: 8
        },
    );
    assert_eq!(nmol(&run.surplus, H2), 4);
    assert_closed(&inputs, &run);
}

#[test]
fn signed_carries_decide_exact_purity_and_capacity_boundaries() {
    let layout = layout();
    let mut spec = specification();
    spec.consumers[0].minimum_purity = purity(1, 2);
    spec.consumers[1].minimum_purity = purity(999, 2000);
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    let inputs = [gas(&layout, &[(H2, 1, -1), (CH4, 1, 1)]), empty(&layout)];
    let run = header.run(&layout, &inputs, &[999, 999]).unwrap();
    assert_eq!(
        run.mixed_composition,
        HydrogenComposition {
            hydrogen_nmol: 999,
            total_nmol: 2000
        },
    );
    assert_eq!(
        run.consumers[0].status,
        HydrogenDeliveryStatus::PurityLimited
    );
    assert_eq!(run.consumers[1].status, HydrogenDeliveryStatus::Met);
    assert_eq!(nmol(&run.deliveries[1], H2), 999);
    assert_eq!(nmol(&run.deliveries[1], CH4), 1001);
    assert_closed(&inputs, &run);
}

#[test]
fn all_low_pressure_sources_stay_unused_and_zero_requests_do_not_draw() {
    let layout = layout();
    let mut spec = specification();
    for source in &mut spec.sources {
        source.pressure_pa = 99_999;
    }
    let header = HydrogenHeaderCard::new(&layout, spec).unwrap();
    let inputs = nominal_inputs(&layout);
    let run = header.run(&layout, &inputs, &[10_000, 0]).unwrap();
    assert_eq!(run.mixed_composition, HydrogenComposition::default());
    assert_eq!(run.unused_sources, inputs.to_vec());
    assert_eq!(
        run.consumers[0].status,
        HydrogenDeliveryStatus::SupplyLimited
    );
    assert_eq!(run.consumers[1].status, HydrogenDeliveryStatus::NoDemand);
    assert_closed(&inputs, &run);
    let inputs = [empty(&layout), empty(&layout)];
    let run = header.run(&layout, &inputs, &[0, 0]).unwrap();
    assert!(
        run.consumers
            .iter()
            .all(|r| r.status == HydrogenDeliveryStatus::NoDemand)
    );
    assert!(!run.mixed_composition.meets(purity(0, 1)).unwrap());
    assert_closed(&inputs, &run);
}

#[test]
fn duplicate_hydrogen_slots_and_undeclared_species_are_rejected() {
    let layout = layout();
    let mut spec = specification();
    spec.admitted_species.insert(H2_COPY);
    let error = HydrogenHeaderCard::new(&layout, spec).unwrap_err();
    assert_eq!(error, HydrogenHeaderError::WrongHydrogenSpecies(H2_COPY));
    let header = HydrogenHeaderCard::new(&layout, specification()).unwrap();
    let inputs = [gas(&layout, &[(O2, 1, 0)]), empty(&layout)];
    let error = header.run(&layout, &inputs, &[0, 0]).unwrap_err();
    assert_eq!(error, HydrogenHeaderError::UnexpectedComponent(O2));
    assert_eq!(error.refusal_code(), Some(106));
}

#[test]
fn invalid_configuration_and_wrong_shapes_fail_before_dispatch() {
    let layout = layout();
    let mut spec = specification();
    spec.split_denominator = 0;
    assert!(matches!(
        HydrogenHeaderCard::new(&layout, spec),
        Err(HydrogenHeaderError::InvalidSpecification),
    ));
    let mut spec = specification();
    spec.sources[1].unit = spec.sources[0].unit.clone();
    assert!(matches!(
        HydrogenHeaderCard::new(&layout, spec),
        Err(HydrogenHeaderError::InvalidSpecification),
    ));
    let mut spec = specification();
    spec.consumers[0].minimum_purity = purity(2, 1);
    assert!(matches!(
        HydrogenHeaderCard::new(&layout, spec),
        Err(HydrogenHeaderError::InvalidSpecification),
    ));
    let header = HydrogenHeaderCard::new(&layout, specification()).unwrap();
    assert!(matches!(
        header.validate_requests(&[1]),
        Err(HydrogenHeaderError::RequestCount { .. })
    ));
    assert!(matches!(
        header.run(&layout, &[], &[0, 0]),
        Err(HydrogenHeaderError::InputCount { .. })
    ));
    assert_eq!(
        header
            .validate_requests(&[u128::MAX, 1])
            .unwrap_err()
            .refusal_code(),
        Some(102)
    );
}

#[test]
fn capacities_pressure_purity_priority_and_passports_bind_identity() {
    let layout = layout();
    let original = specification();
    let baseline = HydrogenHeaderCard::new(&layout, original.clone())
        .unwrap()
        .configuration_digest();
    let mut variants = Vec::new();
    let mut v = original.clone();
    v.sources[0].maximum_hydrogen_nmol += 1;
    variants.push(v);
    let mut v = original.clone();
    v.sources[0].pressure_pa += 1;
    variants.push(v);
    let mut v = original.clone();
    v.pressure_pa += 1;
    variants.push(v);
    let mut v = original.clone();
    v.consumers[0].minimum_purity = purity(3, 4);
    variants.push(v);
    let mut v = original.clone();
    v.consumers.swap(0, 1);
    variants.push(v);
    let mut v = original.clone();
    v.availability_passport = passport("other-available");
    variants.push(v);
    let mut v = original.clone();
    v.split_denominator = 100;
    variants.push(v);
    for v in variants {
        assert_ne!(
            HydrogenHeaderCard::new(&layout, v)
                .unwrap()
                .configuration_digest(),
            baseline
        );
    }
}

#[test]
fn varied_grains_priorities_and_pressure_shortages_conserve_every_species() {
    let layout = layout();
    let mut seed = 0x3141_5926_5358_9793u64;
    for case in 0..128u32 {
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 100 + 1) as i64
        };
        let inputs = [
            gas(
                &layout,
                &[(H2, next(), -1), (CH4, next(), 1), (N2, next(), 0)],
            ),
            gas(
                &layout,
                &[(H2, next(), 1), (CH4, next(), -1), (N2, next(), 0)],
            ),
        ];
        let mut spec = specification();
        spec.split_denominator = [1, 7, 1000, 1_000_000][case as usize % 4];
        spec.consumers[0].minimum_purity = purity(case % 11, 10);
        spec.consumers[1].minimum_purity = purity((case + 4) % 11, 10);
        if case % 5 == 0 {
            spec.sources[0].pressure_pa = 99_999;
        }
        if case % 7 == 0 {
            spec.sources[1].pressure_pa = 99_999;
        }
        if case % 6 == 0 {
            spec.consumers[1].minimum_pressure_pa = 100_001;
        }
        let header = HydrogenHeaderCard::new(&layout, spec.clone()).unwrap();
        let requests = [u128::from(case % 9) * 10_000, u128::from(case % 7) * 15_000];
        let run = header.run(&layout, &inputs, &requests).unwrap();
        assert_closed(&inputs, &run);
        for (delivery, consumer) in run.consumers.iter().zip(&spec.consumers) {
            if delivery.delivered.total_nmol != 0 {
                assert!(delivery.delivered.meets(consumer.minimum_purity).unwrap());
                assert!(spec.pressure_pa >= consumer.minimum_pressure_pa);
            }
        }
    }
}

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of(
        "hydrogen-header-fixture",
        b"synthetic-enthalpy",
    ))
}

fn raw(inventory: StreamInventory, joules: i64, reference: EnthalpyReferenceId) -> ProcessStream {
    ProcessStream {
        inventory,
        enthalpy: TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, joules),
            SensibleEnthalpy::on_reference(reference, 0),
            ResidualEnthalpy::on_reference(reference, 0),
            reference,
        )
        .unwrap(),
    }
}

fn energy_card() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l1:hydrogen@0.1.0").unwrap(),
            digest: Digest32::of("hydrogen-header-fixture", b"source-card"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn kernel(
    layout: &ComponentLayout,
    spec: HydrogenHeaderSpecification,
    requests: Vec<u128>,
) -> HydrogenHeaderKernel {
    HydrogenHeaderKernel::new(
        layout,
        energy_card(),
        HydrogenHeaderCard::new(layout, spec).unwrap(),
        requests,
    )
    .unwrap()
}

fn assert_network_closed(inputs: &[ProcessStream], output: &KernelOutput) {
    for component in [H2, CH4, N2, O2, H2_COPY] {
        assert_eq!(
            inputs
                .iter()
                .map(|s| nmol(&s.inventory, component))
                .sum::<i128>(),
            output
                .outlets
                .iter()
                .map(|s| nmol(&s.inventory, component))
                .sum::<i128>(),
        );
    }
    let input_j: i128 = inputs
        .iter()
        .map(|s| i128::from(s.flow_enthalpy_on(reference()).unwrap()))
        .sum();
    let output_j: i128 = output
        .outlets
        .iter()
        .map(|s| i128::from(s.flow_enthalpy_on(reference()).unwrap()))
        .sum();
    assert_eq!(input_j, output_j);
    assert_eq!(output.heat_into_unit_j, 0);
    assert_eq!(output.shaft_work_by_unit_j, 0);
    for outlet in &output.outlets {
        if outlet.inventory.rows().is_empty() {
            assert_eq!(outlet.flow_enthalpy_on(reference()).unwrap(), 0);
        }
    }
}

#[test]
fn adapter_preserves_signed_energy_and_all_material_with_repeatable_receipts() {
    let layout = layout();
    let header = kernel(&layout, specification(), vec![85_000, 34_000]);
    let material = nominal_inputs(&layout);
    let inputs = [
        raw(material[0].clone(), -101, reference()),
        raw(material[1].clone(), 1, reference()),
    ];
    let run = header.evaluate_with_report(&layout, &inputs, &[]).unwrap();
    assert_eq!(run.output.outlets.len(), 5);
    assert_eq!(
        run.output
            .outlets
            .iter()
            .map(|s| s.flow_enthalpy_on(reference()).unwrap())
            .collect::<Vec<_>>(),
        vec![-50, -20, -30, 0, 0],
    );
    assert_network_closed(&inputs, &run.output);
    assert_eq!(header.evaluate(&layout, &inputs, &[]).unwrap(), run.output);
}

#[test]
fn unused_low_pressure_source_retains_its_own_energy() {
    let layout = layout();
    let mut spec = specification();
    spec.sources[0].pressure_pa = 99_999;
    spec.consumers[1].minimum_pressure_pa = 100_001;
    let header = kernel(&layout, spec, vec![10_000, 5_000]);
    let inputs = [
        raw(gas(&layout, &[(H2, 30, -1), (CH4, 5, 1)]), -17, reference()),
        raw(gas(&layout, &[(H2, 20, 0)]), 23, reference()),
    ];
    let run = header.evaluate_with_report(&layout, &inputs, &[]).unwrap();
    assert_eq!(run.output.outlets[3], inputs[0]);
    assert_eq!(
        run.output.outlets[1].flow_enthalpy_on(reference()).unwrap(),
        0
    );
    assert_network_closed(&inputs, &run.output);
}

#[test]
fn coarse_grid_draw_leaves_no_energy_on_empty_remainder() {
    let layout = layout();
    let mut spec = specification();
    spec.split_denominator = 1;
    let header = kernel(&layout, spec, vec![1, 0]);
    let inputs = [
        raw(gas(&layout, &[(H2, 0, 3)]), -7, reference()),
        raw(empty(&layout), 0, reference()),
    ];
    let run = header.evaluate_with_report(&layout, &inputs, &[]).unwrap();
    // The fraction grid permits zero or a complete draw: one requested nmol
    // receives all three actual nmol and their existing extensive energy.
    assert_eq!(run.products.consumers[0].excess_hydrogen_nmol, 2);
    assert_eq!(
        run.output.outlets[0].flow_enthalpy_on(reference()).unwrap(),
        -7
    );
    assert_eq!(
        run.output.outlets[2].flow_enthalpy_on(reference()).unwrap(),
        0
    );
    assert_network_closed(&inputs, &run.output);
}

#[test]
fn adapter_rejects_mixed_energy_references_and_phantom_input_heat() {
    let layout = layout();
    let header = kernel(&layout, specification(), vec![0, 0]);
    let bad = [
        raw(empty(&layout), 1, reference()),
        raw(empty(&layout), 0, reference()),
    ];
    let error = header.evaluate(&layout, &bad, &[]).unwrap_err();
    assert!(matches!(error, HydrogenHeaderKernelError::Network(_)));
    assert_eq!(error.refusal_code(), Some(103));
    let foreign = EnthalpyReferenceId(Digest32::of("hydrogen-header-fixture", b"other-reference"));
    let bad = [
        raw(gas(&layout, &[(H2, 10, 0)]), 5, foreign),
        raw(empty(&layout), 0, reference()),
    ];
    let error = header.evaluate(&layout, &bad, &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
}

#[test]
fn adapter_card_identity_binds_requests_and_pressure_assumptions() {
    let layout = layout();
    let a = kernel(&layout, specification(), vec![85_000, 34_000]);
    let b = kernel(&layout, specification(), vec![84_000, 34_000]);
    let mut spec = specification();
    spec.sources[0].pressure_pa += 1;
    let c = kernel(&layout, spec, vec![85_000, 34_000]);
    assert_ne!(
        a.spec().card.unit_card().digest,
        b.spec().card.unit_card().digest
    );
    assert_ne!(
        a.spec().card.unit_card().digest,
        c.spec().card.unit_card().digest
    );
}
