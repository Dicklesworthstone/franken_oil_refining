//! Synthetic wet acid gas and finite dry air, followed by real oxidation extents.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_unitops::network::claus_air::{AirTrimError, AirTrimKernel, AirTrimRun, AirTrimSpecies};
use forl_unitops::network::*;
use forl_unitops::oxidation::{
    OxidationCard, OxidationDomain, OxidationError, OxidationFuel, OxidationSpecies,
    OxidationTarget,
};

const H2S: ComponentIx = ComponentIx(0);
const SO2: ComponentIx = ComponentIx(1);
const N2: ComponentIx = ComponentIx(2);
const O2: ComponentIx = ComponentIx(3);
const WATER: ComponentIx = ComponentIx(4);
const NH3: ComponentIx = ComponentIx(5);
const ROLES: AirTrimSpecies = AirTrimSpecies {
    hydrogen_sulfide: H2S,
    ammonia: NH3,
    water: WATER,
    oxygen: O2,
    nitrogen: N2,
};

fn layout(revision: &[u8]) -> ComponentLayout {
    let gas = |name, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("claus-air-layout", revision),
        },
        vec![
            (H2S, gas("H2S", &[(1, 2), (16, 1)])),
            (SO2, gas("SO2", &[(8, 2), (16, 1)])),
            (N2, gas("N2", &[(7, 2)])),
            (O2, gas("O2", &[(8, 2)])),
            (WATER, gas("H2O", &[(1, 2), (8, 1)])),
            (NH3, gas("NH3", &[(1, 3), (7, 1)])),
            (ComponentIx(6), gas("S", &[(16, 1)])),
            (ComponentIx(7), gas("H2", &[(1, 2)])),
            (ComponentIx(8), gas("CO", &[(6, 1), (8, 1)])),
            (ComponentIx(9), gas("CO2", &[(6, 1), (8, 2)])),
            (ComponentIx(10), gas("CH4", &[(1, 4), (6, 1)])),
        ],
    )
    .unwrap()
}

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("claus-air-test", b"datum"))
}

fn card(id: &str) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(id).unwrap(),
        digest: Digest32::of("claus-air-test", id.as_bytes()),
    }
}

fn source() -> EnergyCard {
    EnergyCard::new(card("card:sru:l0:air-trim@0.1.0"), reference(), 0).unwrap()
}

fn furnace(layout: &ComponentLayout) -> OxidationCard {
    use OxidationFuel::*;
    OxidationCard::new(
        card("card:oxidation:l1:air-trim@0.1.0"),
        layout,
        OxidationSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            sulfur: ComponentIx(6),
            oxygen: O2,
            water: WATER,
            hydrogen: ComponentIx(7),
            carbon_monoxide: ComponentIx(8),
            carbon_dioxide: ComponentIx(9),
            methane: ComponentIx(10),
            nitrogen: N2,
            ammonia: Some(NH3),
        },
        [],
        [
            Ammonia,
            HydrogenSulfide,
            Sulfur,
            Hydrogen,
            CarbonMonoxide,
            Methane,
        ]
        .into_iter()
        .map(|fuel| OxidationTarget {
            fuel,
            numerator: 1,
            denominator: 1,
        })
        .collect(),
        OxidationDomain {
            temperature_k: [500.0, 2000.0],
            ammonia_destruction_temperature_k: 1523.15,
            maximum_feed_nmol: Some(105_000),
        },
    )
    .unwrap()
}

fn stream(
    layout: &ComponentLayout,
    rows: &[(ComponentIx, i64, i16)],
    joules: i64,
) -> ProcessStream {
    let rows = rows
        .iter()
        .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol }));
    ProcessStream {
        inventory: StreamInventory::new(layout, rows, []).unwrap(),
        enthalpy: TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference(), joules),
            SensibleEnthalpy::on_reference(reference(), 0),
            ResidualEnthalpy::on_reference(reference(), 0),
            reference(),
        )
        .unwrap(),
    }
}

fn wet_gas(layout: &ComponentLayout) -> ProcessStream {
    stream(layout, &[(H2S, 18, 0), (NH3, 8, 0), (WATER, 4, 0)], -300)
}

fn audited(layout: &ComponentLayout, trim: u16, inputs: [ProcessStream; 2]) -> AirTrimRun {
    let kernel = AirTrimKernel::new(layout, source(), ROLES, trim).unwrap();
    let run = kernel.evaluate_with_report(layout, &inputs, &[]).unwrap();
    let output = &run.output;
    assert_eq!(kernel.evaluate(layout, &inputs, &[]).unwrap(), *output);
    assert_eq!(output.outlets.len(), 2);
    assert!(output.sinks.is_empty() && output.closing_holdup.is_empty());
    assert!(output.reaction_extents.is_empty() && output.trace_extents_nmol.is_empty());
    assert_eq!(
        (output.heat_into_unit_j, output.shaft_work_by_unit_j),
        (0, 0)
    );
    let weights = AtomicWeights::new(
        Digest32::of("claus-air-weights", b"integers"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap();
    let inflows = inputs.each_ref().map(|s| s.inventory.clone());
    let outflows: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let receipt = audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("sulfur-test/TRIM-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout,
        weights: &weights,
        materials: StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
            ..Default::default()
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &[&inputs[0], &inputs[1]],
            outlets: &[&output.outlets[0], &output.outlets[1]],
            ..Default::default()
        },
    })
    .unwrap();
    assert_eq!(receipt.energy().residual_j, 0);
    run
}

#[test]
fn nominal_air_destroys_ammonia_and_leaves_two_h2s_per_so2_at_furnace_capacity() {
    let l = layout(b"v1");
    let air = stream(&l, &[(O2, 30, 0), (N2, 120, 0)], 80);
    let run = audited(&l, 100, [wet_gas(&l), air.clone()]);
    assert_eq!((run.ammonia_oxygen_umol, run.sulfur_oxygen_umol), (6, 9));
    assert_eq!(
        (run.supplied_oxygen_umol, run.furnace_oxygen_umol),
        (30, 15)
    );
    let mixed = &run.output.outlets[0];
    assert_eq!(mixed.flow_enthalpy_on(reference()), Ok(-260));
    assert_eq!(
        run.output.outlets[1],
        stream(&l, &[(O2, 15, 0), (N2, 60, 0)], 40)
    );
    assert_eq!(run.output.apportionment_receipts.len(), 3);

    // 8 NH3 consume 6 O2 first. The remaining 9 O2 oxidize exactly 6 of 18 H2S.
    let furnace = furnace(&l);
    let burnt = furnace.run(&l, &mixed.inventory, 1600.0).unwrap();
    let expected = stream(
        &l,
        &[(H2S, 12, 0), (SO2, 6, 0), (WATER, 22, 0), (N2, 64, 0)],
        0,
    );
    assert_eq!(burnt.effluent, expected.inventory);
    assert_eq!(burnt.report.oxygen_consumed_nmol, 15_000);

    // One more nmol of water cannot be hidden in either a dry basis or the bypass.
    let wetter = stream(&l, &[(H2S, 18, 0), (NH3, 8, 0), (WATER, 4, 1)], -300);
    let run = audited(&l, 100, [wetter, air]);
    let error = furnace
        .run(&l, &run.output.outlets[0].inventory, 1600.0)
        .unwrap_err();
    assert_eq!(
        error,
        OxidationError::CapacityExceeded {
            actual_nmol: 105_001,
            maximum_nmol: 105_000,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn scarce_air_exposes_ammonia_slip_and_cannot_create_sulfur_dioxide() {
    let l = layout(b"v1");
    let air = stream(&l, &[(O2, 3, 0), (N2, 12, 0)], 9);
    let run = audited(&l, 100, [wet_gas(&l), air]);
    assert_eq!((run.ammonia_oxygen_umol, run.sulfur_oxygen_umol), (6, 9));
    assert_eq!((run.supplied_oxygen_umol, run.furnace_oxygen_umol), (3, 3));
    assert_eq!(run.output.outlets[1], stream(&l, &[], 0));
    let burnt = furnace(&l)
        .run(&l, &run.output.outlets[0].inventory, 1600.0)
        .unwrap();
    assert!(burnt.report.oxygen_limited);
    let expected = stream(
        &l,
        &[(H2S, 18, 0), (NH3, 4, 0), (WATER, 10, 0), (N2, 14, 0)],
        0,
    );
    assert_eq!(burnt.effluent, expected.inventory);

    for supply in [stream(&l, &[], 0), stream(&l, &[(N2, 12, -7)], -3)] {
        let run = audited(&l, 100, [wet_gas(&l), supply.clone()]);
        assert_eq!(run.furnace_oxygen_umol, 0);
        assert_eq!(run.output.outlets, [wet_gas(&l), supply]);
    }
}

#[test]
fn sulfur_trim_respects_whole_extents_and_never_scales_the_ammonia_budget() {
    let l = layout(b"v1");
    let air = stream(&l, &[(O2, 40, 0), (N2, 160, 200)], -40);
    for (trim, sulfur) in [(0, 0), (50, 3), (100, 9), (300, 27)] {
        let run = audited(&l, trim, [wet_gas(&l), air.clone()]);
        assert_eq!(run.ammonia_oxygen_umol, 6);
        assert_eq!(run.sulfur_oxygen_umol, sulfur);
        assert_eq!(run.furnace_oxygen_umol, 6 + sulfur);
    }
    // The signed carries put both fuels just below their next whole extent.
    let gas = stream(&l, &[(H2S, 12, -1), (NH3, 8, -1)], -5);
    let run = audited(&l, 100, [gas, air]);
    assert_eq!((run.ammonia_oxygen_umol, run.sulfur_oxygen_umol), (3, 3));
    assert_eq!(
        run.output.outlets[1],
        stream(&l, &[(O2, 34, 0), (N2, 136, 170)], -34)
    );
}

#[test]
fn invalid_roles_and_stale_layouts_cannot_reinterpret_the_air_budget() {
    let l = layout(b"v1");
    assert_eq!(
        AirTrimKernel::new(&l, source(), ROLES, 301).unwrap_err(),
        AirTrimError::InvalidTrim
    );
    let wrong = AirTrimSpecies {
        oxygen: SO2,
        ..ROLES
    };
    assert_eq!(
        AirTrimKernel::new(&l, source(), wrong, 100).unwrap_err(),
        AirTrimError::WrongSpecies(SO2)
    );
    let nominal = AirTrimKernel::new(&l, source(), ROLES, 100).unwrap();
    let rich = AirTrimKernel::new(&l, source(), ROLES, 101).unwrap();
    assert_ne!(nominal.spec().card, rich.spec().card);
    let other = layout(b"v2");
    assert_eq!(
        nominal.evaluate(&other, &[wet_gas(&other), stream(&other, &[], 0)], &[]),
        Err(AirTrimError::LayoutMismatch)
    );
}

#[test]
fn invalid_feeds_are_refused_before_any_material_can_be_routed() {
    let l = layout(b"v1");
    let kernel = AirTrimKernel::new(&l, source(), ROLES, 100).unwrap();
    let mut contaminated = wet_gas(&l);
    contaminated.inventory =
        StreamInventory::new(&l, [], [(TraceAccount::SodiumChloride, 1)]).unwrap();
    for (gas, air, expected) in [
        (
            stream(&l, &[(SO2, 1, 0)], 0),
            stream(&l, &[], 0),
            AirTrimError::UnexpectedComponent {
                inlet: 0,
                component: SO2,
            },
        ),
        (
            wet_gas(&l),
            stream(&l, &[(O2, 10, 0), (WATER, 1, 0)], 0),
            AirTrimError::UnexpectedComponent {
                inlet: 1,
                component: WATER,
            },
        ),
        (
            contaminated,
            stream(&l, &[], 0),
            AirTrimError::TraceInventory(0),
        ),
        (
            wet_gas(&l),
            stream(&l, &[(O2, 15, -1)], 0),
            AirTrimError::FractionalOxygen,
        ),
    ] {
        let error = kernel.evaluate(&l, &[gas, air], &[]).unwrap_err();
        assert_eq!(error, expected);
        assert_eq!(error.refusal_code(), Some(106));
    }
    assert_eq!(
        kernel.evaluate(&l, &[wet_gas(&l), stream(&l, &[], 1)], &[]),
        Err(AirTrimError::Network(
            NetworkKernelError::EnergyOnEmptyInlet(1)
        ))
    );
}
