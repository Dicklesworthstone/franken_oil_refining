//! Real inventory and integer-energy checks for weather-sensitive cooling.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_unitops::cooling_water::{
    CoolingWaterCard, CoolingWaterOperation, CoolingWaterParameters,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::cooling_water::{
    CoolingWaterKernel, CoolingWaterKernelError, CoolingWaterSettings,
};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const OIL: ComponentIx = ComponentIx(0);
const WATER: ComponentIx = ComponentIx(1);

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of(
        "network-cooling-test",
        b"formation-reference-v1",
    ))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:cooling-water:l1:synthetic@0.1.0").unwrap(),
            digest: Digest32::of("network-cooling-test", b"source"),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn parameters() -> CoolingWaterParameters {
    CoolingWaterParameters {
        area_m2: 36.0,
        clean_u_w_per_m2_k: 71.0,
        wet_bulb_temperature_k: [280.0, 340.0],
        approach_k: 5.0,
        process_temperature_k: [280.0, 600.0],
        maximum_return_temperature_k: 450.0,
        maximum_transfer_w: 1_000_000,
    }
}

fn settings() -> CoolingWaterSettings {
    CoolingWaterSettings {
        operation: CoolingWaterOperation {
            wet_bulb_temperature_k: 295.0,
            fouling_resistance_m2_k_per_w: 0.0,
            interval_seconds: 1,
        },
        water_component: WATER,
        process_phase: CaloricPhase::Liquid,
        process_pressure_pa: 150_000.0,
        cooling_water_pressure_pa: 150_000.0,
        requested_heat_j: 300_000,
        temperature_iterations: 64,
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        Self::with_water_cp(4000.0)
    }

    fn with_water_cp(water_cp: f64) -> Self {
        Self::with_water_properties(water_cp, -10_000_000.0)
    }

    fn with_water_properties(water_cp: f64, water_formation: f64) -> Self {
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("network-cooling-test", b"layout"),
            },
            vec![
                (OIL, species("C10H22", vec![(1, 22), (6, 10)])),
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("network-cooling-test", b"integer-weights"),
            &[(1, 1_000_000), (6, 12_000_000), (8, 16_000_000)],
        )
        .unwrap();
        let caloric = CaloricPackage::new(
            &layout,
            reference(),
            [(OIL, 2000.0, -1000.0), (WATER, water_cp, water_formation)]
                .into_iter()
                .map(|(ix, cp, formation)| {
                    (
                        ix,
                        CaloricCard::new(
                            reference(),
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: formation,
                                vaporization_at_reference_j_per_kg: 0.0,
                                liquid_cp_j_per_kg_k: cp,
                                vapor_cp_j_per_kg_k: cp,
                            },
                            CaloricDomain {
                                minimum_temperature_k: 280.0,
                                maximum_temperature_k: 600.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 200_000.0,
                            },
                        )
                        .unwrap(),
                    )
                })
                .collect(),
            BTreeMap::new(),
        )
        .unwrap();
        Self {
            layout,
            weights,
            caloric,
        }
    }

    fn kernel(&self, p: CoolingWaterParameters, s: CoolingWaterSettings) -> CoolingWaterKernel<'_> {
        CoolingWaterKernel::new(
            &self.layout,
            source(),
            CoolingWaterCard::new(p).unwrap(),
            &self.weights,
            &self.caloric,
            s,
        )
        .unwrap()
    }

    fn stream(&self, rows: &[(ComponentIx, i64, i16)], temperature: f64) -> ProcessStream {
        let inventory = StreamInventory::new(
            &self.layout,
            rows.iter()
                .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol })),
            [],
        )
        .unwrap();
        let enthalpy = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                temperature,
                150_000.0,
                CaloricPhase::Liquid,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn inputs(&self, water_umol: i64, supply_k: f64) -> [ProcessStream; 2] {
        [
            self.stream(&[(OIL, 9_000_000, 0)], 500.0),
            self.stream(&[(WATER, water_umol, 0)], supply_k),
        ]
    }

    fn audit(
        &self,
        kernel: &CoolingWaterKernel<'_>,
        inputs: &[ProcessStream],
        output: &KernelOutput,
    ) -> Result<UnitStepReceipt, UnitStepError> {
        let material_in: Vec<_> = inputs
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let material_out: Vec<_> = output
            .outlets
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let energy_in: Vec<&dyn FlowEnthalpyPort> = inputs
            .iter()
            .map(|stream| stream as &dyn FlowEnthalpyPort)
            .collect();
        let energy_out: Vec<&dyn FlowEnthalpyPort> = output
            .outlets
            .iter()
            .map(|stream| stream as &dyn FlowEnthalpyPort)
            .collect();
        audit_unit_step(UnitStep {
            key: &ScheduledStep {
                unit: UnitId::parse("cooling-test/HEADER-1").unwrap(),
                step: SimTimeNs(0),
            },
            rung: kernel.spec().rung,
            card: &kernel.spec().card,
            layout: &self.layout,
            weights: &self.weights,
            materials: StepMaterials {
                inflows: &material_in,
                outflows: &material_out,
                ..Default::default()
            },
            model: kernel.molecular_model(output),
            energy: EnergyStep {
                inlets: &energy_in,
                outlets: &energy_out,
                heat_into_unit_j: output.heat_into_unit_j,
                shaft_work_by_unit_j: output.shaft_work_by_unit_j,
                ..Default::default()
            },
        })
    }
}

fn joules(stream: &ProcessStream) -> i64 {
    stream.flow_enthalpy_on(reference()).unwrap()
}

#[test]
fn actual_water_receives_exact_process_heat_with_formation_offsets_preserved() {
    let f = Fixture::new();
    let kernel = f.kernel(parameters(), settings());
    let inputs = f.inputs(35_500_000, 300.0);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    // 9 mol C10H22 = 1.278 kg at Cp=2000; 35.5 mol H2O = .639 kg
    // at Cp=4000. Each capacity is 2556 J/K, UA=36*71=2556 W/K.
    // NTU=1, epsilon=1/2: Q=.5*2556*(500-300)=255600 J.
    assert_eq!(run.report.process_heat_capacity_j_per_k, 2556.0);
    assert_eq!(run.report.water_heat_capacity_j_per_k, 2556.0);
    assert_eq!(run.report.transferred_heat_j, 255_600);
    assert_eq!(run.report.unserved_heat_j, 44_400);
    // The exchanger holds it back, and nothing else does.
    let can = &run.report.capacity;
    let expected = [
        ("exchanger-duty", 255_600),
        ("water-return", can.water_return_limit_j),
        ("process-outlet", can.process_temperature_limit_j),
        ("rated-duty", can.rated_limit_j),
    ];
    for (told, (name, most)) in run.output.limits.iter().zip(expected) {
        assert_eq!((told.name, told.value()), (name, 255_600.0));
        assert_eq!(told.supported(), [0.0, most as f64]);
        assert_eq!(told.room() > 0.0, name != "exchanger-duty", "{told:?}");
    }
    assert_eq!(run.output.limits.len(), 4);
    assert_eq!(run.report.process_outlet_temperature_k, 400.0);
    assert_eq!(run.report.water_return_temperature_k, 400.0);
    assert_eq!(joules(&inputs[0]), 509_922);
    assert_eq!(joules(&inputs[1]), -6_390_000);
    assert_eq!(joules(&run.output.outlets[0]), 254_322);
    assert_eq!(joules(&run.output.outlets[1]), -6_134_400);
    assert_eq!(run.output.heat_into_unit_j, 0);
    assert_eq!(run.output.shaft_work_by_unit_j, 0);
    for index in 0..2 {
        assert_eq!(run.output.outlets[index].inventory, inputs[index].inventory);
    }
    assert_eq!(
        f.audit(&kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
}

#[test]
fn hot_weather_reduces_real_cooling_and_warm_recycle_cannot_be_reset() {
    let f = Fixture::new();
    let s = CoolingWaterSettings {
        operation: CoolingWaterOperation {
            wet_bulb_temperature_k: 315.0,
            ..settings().operation
        },
        ..settings()
    };
    let kernel = f.kernel(parameters(), s);
    let inputs = f.inputs(35_500_000, 320.0);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.report.transferred_heat_j, 230_040);
    assert_eq!(run.report.unserved_heat_j, 69_960);
    assert_eq!(run.report.process_outlet_temperature_k, 410.0);
    assert_eq!(run.report.water_return_temperature_k, 410.0);
    f.audit(&kernel, &inputs, &run.output).unwrap();
    let wrong_supply = f.inputs(35_500_000, 300.0);
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &wrong_supply, &[]),
        Err(CoolingWaterKernelError::SupplyEnthalpyMismatch { .. })
    ));
    let recycled = [inputs[0].clone(), run.output.outlets[1].clone()];
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &recycled, &[]),
        Err(CoolingWaterKernelError::SupplyEnthalpyMismatch { .. })
    ));
}

#[test]
fn water_scarcity_absence_and_temperature_ceiling_reduce_delivery() {
    let f = Fixture::new();
    let kernel = f.kernel(parameters(), settings());
    let scarce = f.inputs(355_000, 300.0);
    let run = kernel
        .evaluate_with_report(&f.layout, &scarce, &[])
        .unwrap();
    assert_eq!(run.report.transferred_heat_j, 3834);
    assert_eq!(run.report.water_return_temperature_k, 450.0);
    assert!(run.report.water_return_limited);
    f.audit(&kernel, &scarce, &run.output).unwrap();
    let empty_water = f.inputs(0, 300.0);
    let empty = kernel
        .evaluate_with_report(&f.layout, &empty_water, &[])
        .unwrap();
    assert!(empty.report.capacity.no_cooling_water);
    assert_eq!(empty.report.transferred_heat_j, 0);
    assert_eq!(empty.output.outlets, empty_water);
    f.audit(&kernel, &empty_water, &empty.output).unwrap();
    let ceiling = f.kernel(
        CoolingWaterParameters {
            maximum_return_temperature_k: 350.0,
            ..parameters()
        },
        settings(),
    );
    let inputs = f.inputs(35_500_000, 300.0);
    let limited = ceiling
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(limited.report.transferred_heat_j, 127_800);
    assert_eq!(limited.report.water_return_temperature_k, 350.0);
    assert_eq!(limited.report.process_outlet_temperature_k, 450.0);
    f.audit(&ceiling, &inputs, &limited.output).unwrap();
}

#[test]
fn requested_duty_fouling_and_empty_process_remain_explicit() {
    let f = Fixture::new();
    let inputs = f.inputs(35_500_000, 300.0);
    let requested = f.kernel(
        parameters(),
        CoolingWaterSettings {
            requested_heat_j: 25_560,
            ..settings()
        },
    );
    let run = requested
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.report.transferred_heat_j, 25_560);
    assert_eq!(run.report.unserved_heat_j, 0);
    assert_eq!(run.report.process_outlet_temperature_k, 490.0);
    assert_eq!(run.report.water_return_temperature_k, 310.0);
    f.audit(&requested, &inputs, &run.output).unwrap();
    let dirty = f.kernel(
        parameters(),
        CoolingWaterSettings {
            operation: CoolingWaterOperation {
                fouling_resistance_m2_k_per_w: 1.0 / 71.0,
                ..settings().operation
            },
            ..settings()
        },
    );
    let fouled = dirty.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    assert_eq!(fouled.report.capacity.ua_w_per_k, 1278.0);
    assert_eq!(fouled.report.transferred_heat_j, 170_400);
    f.audit(&dirty, &inputs, &fouled.output).unwrap();
    let empty_process = [f.stream(&[], 500.0), inputs[1].clone()];
    let idle = requested
        .evaluate_with_report(&f.layout, &empty_process, &[])
        .unwrap();
    assert!(idle.report.capacity.no_process_flow);
    assert_eq!(idle.report.transferred_heat_j, 0);
    assert_eq!(idle.output.outlets, empty_process);
    f.audit(&requested, &empty_process, &idle.output).unwrap();
}

#[test]
fn signed_carries_and_repeat_runs_preserve_complete_material_and_energy() {
    let f = Fixture::new();
    let kernel = f.kernel(parameters(), settings());
    for carry in [-999, -1, 0, 1, 999] {
        let inputs = [
            f.stream(&[(OIL, 9_000_000, -carry)], 500.0),
            f.stream(&[(WATER, 35_500_000, carry)], 300.0),
        ];
        let one = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        let two = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(one.output, two.output);
        assert_eq!(one.report, two.report);
        assert_eq!(one.output.outlets[0].inventory, inputs[0].inventory);
        assert_eq!(one.output.outlets[1].inventory, inputs[1].inventory);
        assert!(one.report.transferred_heat_j <= settings().requested_heat_j);
        assert!(one.report.water_return_temperature_k <= parameters().maximum_return_temperature_k);
        f.audit(&kernel, &inputs, &one.output).unwrap();
    }
}

#[test]
fn unsupported_water_constituents_mixed_references_and_phantom_heat_refuse() {
    let f = Fixture::new();
    let kernel = f.kernel(parameters(), settings());
    let mut inputs = f.inputs(35_500_000, 300.0);
    inputs[1] = f.stream(&[(WATER, 35_500_000, 0), (OIL, 1, 0)], 300.0);
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &inputs, &[]),
        Err(CoolingWaterKernelError::UnexpectedWaterComponent(OIL))
    ));
    inputs = f.inputs(35_500_000, 300.0);
    let foreign = EnthalpyReferenceId(Digest32::of("network-cooling-test", b"foreign"));
    inputs[1].enthalpy = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(foreign, -6_390_000),
        SensibleEnthalpy::on_reference(foreign, 0),
        ResidualEnthalpy::on_reference(foreign, 0),
        foreign,
    )
    .unwrap();
    assert_eq!(
        kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap_err()
            .refusal_code(),
        Some(924)
    );
    inputs = f.inputs(0, 300.0);
    inputs[1].enthalpy = inputs[1].enthalpy.add_heat(1).unwrap();
    assert_eq!(
        kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
}

#[test]
fn independent_auditor_rejects_deleted_material_or_uncredited_heat() {
    let f = Fixture::new();
    let kernel = f.kernel(parameters(), settings());
    let inputs = f.inputs(35_500_000, 300.0);
    let honest = kernel.evaluate(&f.layout, &inputs, &[]).unwrap();
    f.audit(&kernel, &inputs, &honest).unwrap();
    let mut forged = honest.clone();
    forged.outlets[1].enthalpy = forged.outlets[1].enthalpy.add_heat(1).unwrap();
    assert!(f.audit(&kernel, &inputs, &forged).is_err());
    let mut lost = honest;
    lost.outlets[1].inventory = StreamInventory::new(&f.layout, [], []).unwrap();
    assert!(f.audit(&kernel, &inputs, &lost).is_err());
}

#[test]
fn caloric_rounding_ties_cannot_exceed_the_actual_water_return_energy_ceiling() {
    // One mol water weighs .018 kg. This deliberately coarse synthetic card
    // gives H(300 K)=1.5 J and H(301 K)=2.5 J: both ties round to 2 J.
    // Continuous Cp*deltaT permits one joule, but the actual port permits zero.
    let f = Fixture::with_water_properties(1.0 / 0.018, 1.5 / 0.018);
    let kernel = f.kernel(
        CoolingWaterParameters {
            wet_bulb_temperature_k: [295.0, 295.0],
            maximum_return_temperature_k: 301.0,
            ..parameters()
        },
        settings(),
    );
    let inputs = f.inputs(1_000_000, 300.0);
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(joules(&inputs[1]), 2);
    assert_eq!(run.report.water_heat_capacity_j_per_k, 1.0);
    assert_eq!(run.report.capacity.maximum_heat_j, 1);
    assert_eq!(run.report.maximum_heat_j, 0);
    assert_eq!(run.report.transferred_heat_j, 0);
    assert!(run.report.caloric_rounding_limited);
    assert_eq!(run.output.outlets, inputs);
    f.audit(&kernel, &inputs, &run.output).unwrap();
}

#[test]
fn weather_request_fouling_and_caloric_coefficients_are_bound_in_card_identity() {
    let f = Fixture::new();
    let original = f
        .kernel(parameters(), settings())
        .spec()
        .card
        .unit_card()
        .digest;
    assert_eq!(
        original,
        f.kernel(parameters(), settings())
            .spec()
            .card
            .unit_card()
            .digest
    );
    for s in [
        CoolingWaterSettings {
            requested_heat_j: 200_000,
            ..settings()
        },
        CoolingWaterSettings {
            operation: CoolingWaterOperation {
                wet_bulb_temperature_k: 305.0,
                ..settings().operation
            },
            ..settings()
        },
        CoolingWaterSettings {
            operation: CoolingWaterOperation {
                fouling_resistance_m2_k_per_w: 0.01,
                ..settings().operation
            },
            ..settings()
        },
    ] {
        assert_ne!(
            original,
            f.kernel(parameters(), s).spec().card.unit_card().digest
        );
    }
    let changed = Fixture::with_water_cp(4100.0);
    assert_ne!(
        original,
        changed
            .kernel(parameters(), settings())
            .spec()
            .card
            .unit_card()
            .digest
    );
}
