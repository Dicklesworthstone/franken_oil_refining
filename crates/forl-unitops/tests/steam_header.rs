//! Supplied synthetic steam states; independent mass/enthalpy witnesses.
//! These tests do not certify an IF97 implementation or a water phase envelope.
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_unitops::network::steam::*;
use forl_unitops::network::*;

const WATER: ComponentIx = ComponentIx(0);
const N2: ComponentIx = ComponentIx(1);

fn unit(name: &str) -> UnitId {
    UnitId::parse(&format!("steam-test/{name}-1")).unwrap()
}
fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-ST-1-{name}")).unwrap()
}
fn digest(name: &str) -> Digest32 {
    Digest32::of("steam-test", name.as_bytes())
}
fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(digest("plant-datum"))
}
fn total(joules: i64, reference: EnthalpyReferenceId) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .unwrap()
}
fn energy() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:steam:l1:synthetic-header@0.1.0").unwrap(),
            digest: digest("source-card"),
        },
        reference(),
        0,
    )
    .unwrap()
}
fn specification() -> SteamHeaderSpecification {
    SteamHeaderSpecification {
        water: WATER,
        pressure_pa: 1_000_000,
        split_denominator: 1_000_000,
        availability_passport: passport("available"),
        sources: ["BOILER", "RECOVERY"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| SteamSource {
                unit: unit(name),
                maximum_water_nmol: 2_000_000_000,
                pressure_pa: if i == 0 { 4_000_000 } else { 2_000_000 },
                capacity_passport: passport(&format!("source-{i}-capacity")),
                pressure_passport: passport(&format!("source-{i}-pressure")),
            })
            .collect(),
        consumers: ["SWS", "AMINE"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| SteamConsumer {
                unit: unit(name),
                minimum_pressure_pa: 1_000_000,
                specific_enthalpy_j_per_kg: Some([2_000_000, 4_000_000]),
                pressure_passport: passport(&format!("consumer-{i}-pressure")),
                quality_passport: passport(&format!("consumer-{i}-quality")),
            })
            .collect(),
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
}
impl Fixture {
    fn new() -> Self {
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: digest("layout"),
            },
            vec![
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (N2, species("N2", vec![(7, 2)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            digest("weights"),
            &[(1, 1_000_000), (7, 14_000_000), (8, 16_000_000)],
        )
        .unwrap();
        Self { layout, weights }
    }
    fn kernel(&self, spec: SteamHeaderSpecification, requests: Vec<u128>) -> SteamHeaderKernel {
        SteamHeaderKernel::new(&self.layout, &self.weights, energy(), spec, requests).unwrap()
    }
    fn water(&self, umol: i64, carry: i16, joules: i64) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(
                &self.layout,
                [(
                    WATER,
                    MaterialAmount::Species {
                        umol,
                        carry_nmol: carry,
                    },
                )],
                [],
            )
            .unwrap(),
            enthalpy: total(joules, reference()),
        }
    }
    fn inputs(&self) -> [ProcessStream; 2] {
        // 1 mol water = 0.018 kg. Each supply has h=3 MJ/kg and H=54 kJ.
        [
            self.water(1_000_000, 0, 54_000),
            self.water(1_000_000, 0, 54_000),
        ]
    }
    fn audit(&self, kernel: &SteamHeaderKernel, inputs: &[ProcessStream], output: &KernelOutput) {
        let material_in: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
        let material_out: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
        let energy_in: Vec<&dyn FlowEnthalpyPort> =
            inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
        let energy_out: Vec<&dyn FlowEnthalpyPort> = output
            .outlets
            .iter()
            .map(|s| s as &dyn FlowEnthalpyPort)
            .collect();
        audit_unit_step(UnitStep {
            key: &ScheduledStep {
                unit: unit("HEADER"),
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
        .unwrap();
        assert_eq!(output.heat_into_unit_j, 0);
        assert_eq!(output.shaft_work_by_unit_j, 0);
        assert_eq!(
            inputs.iter().map(nmol).sum::<i128>(),
            output.outlets.iter().map(nmol).sum::<i128>()
        );
        assert_eq!(
            inputs.iter().map(joules).sum::<i64>(),
            output.outlets.iter().map(joules).sum::<i64>()
        );
    }
}
fn nmol(stream: &ProcessStream) -> i128 {
    match stream.inventory.rows().get(&WATER) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("molecular water expected"),
    }
}
fn joules(stream: &ProcessStream) -> i64 {
    stream.flow_enthalpy_on(reference()).unwrap()
}

#[test]
fn actual_supplies_mix_and_serve_priority_with_independent_energy_witness() {
    let f = Fixture::new();
    let kernel = f.kernel(specification(), vec![1_000_000_000, 500_000_000]);
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.mixed_water_nmol, 2_000_000_000);
    assert_eq!(run.mixed_enthalpy_j, 108_000);
    assert_eq!(
        run.output.outlets.iter().map(nmol).collect::<Vec<_>>(),
        [1_000_000_000, 500_000_000, 500_000_000, 0, 0]
    );
    assert_eq!(
        run.output.outlets.iter().map(joules).collect::<Vec<_>>(),
        [54_000, 27_000, 27_000, 0, 0]
    );
    assert!(
        run.consumers
            .iter()
            .all(|c| c.status == SteamDeliveryStatus::Met)
    );
    assert!(run.sources.iter().all(|s| s.admitted_to_header));
    assert_eq!(run.consumers[0].pressure_pa, 1_000_000);
    let told = run.output.limits.iter();
    let told = told.map(|one| (one.given().cloned(), one.value(), one.supported()));
    let expected = [0, 1].map(|i| {
        let (id, most) = (passport(&format!("source-{i}-capacity")), 2e9);
        (Some(id), nmol(&inputs[i]) as f64, [0.0, most])
    });
    assert!(told.eq(expected));
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn actual_shortage_within_ratings_delivers_only_real_stock() {
    let f = Fixture::new();
    let kernel = f.kernel(specification(), vec![1_000_000_000, 500_000_000]);
    let inputs = [f.water(500_000, 0, 27_000), f.water(0, 0, 0)];
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.consumers[0].delivered_water_nmol, 500_000_000);
    assert_eq!(run.consumers[0].unserved_water_nmol, 500_000_000);
    assert_eq!(run.consumers[1].delivered_water_nmol, 0);
    assert!(
        run.consumers
            .iter()
            .all(|c| c.status == SteamDeliveryStatus::SupplyLimited)
    );
    assert!(
        run.consumers
            .iter()
            .all(|c| c.binding_passport == Some(passport("available")))
    );
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn priority_order_changes_the_consumer_that_receives_scarce_steam() {
    let f = Fixture::new();
    let inputs = [f.water(1_000_000, 0, 54_000), f.water(0, 0, 0)];
    for reverse in [false, true] {
        let mut spec = specification();
        if reverse {
            spec.consumers.reverse();
        }
        let kernel = f.kernel(spec, vec![1_000_000_000, 1_000_000_000]);
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert_eq!(
            run.consumers[0].consumer,
            unit(if reverse { "AMINE" } else { "SWS" })
        );
        assert_eq!(run.consumers[0].delivered_water_nmol, 1_000_000_000);
        assert_eq!(run.consumers[1].delivered_water_nmol, 0);
        f.audit(&kernel, &inputs, &run.output);
    }
}

#[test]
fn a_low_pressure_source_is_preserved_on_its_own_unused_outlet() {
    let f = Fixture::new();
    let mut spec = specification();
    spec.sources[1].pressure_pa = 999_999;
    let kernel = f.kernel(spec, vec![1_000_000_000, 500_000_000]);
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert!(!run.sources[1].admitted_to_header);
    assert_eq!(
        run.sources[1].binding_passport,
        Some(passport("source-1-pressure"))
    );
    assert_eq!(run.output.outlets[4], inputs[1]);
    assert_eq!(run.consumers[1].status, SteamDeliveryStatus::SupplyLimited);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn consumer_pressure_is_not_created_by_a_lower_pressure_header() {
    let f = Fixture::new();
    let mut spec = specification();
    spec.consumers[0].minimum_pressure_pa = 1_000_001;
    let kernel = f.kernel(spec, vec![1_000_000_000, 500_000_000]);
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(
        run.consumers[0].status,
        SteamDeliveryStatus::PressureLimited
    );
    assert_eq!(
        run.consumers[0].binding_passport,
        Some(passport("consumer-0-pressure"))
    );
    assert_eq!(run.consumers[1].delivered_water_nmol, 500_000_000);
    assert_eq!(nmol(&run.output.outlets[2]), 1_500_000_000);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn all_sources_below_header_pressure_leave_no_hidden_steam() {
    let f = Fixture::new();
    let mut spec = specification();
    for source in &mut spec.sources {
        source.pressure_pa = 500_000;
    }
    let kernel = f.kernel(spec, vec![1_000_000_000, 500_000_000]);
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.mixed_water_nmol, 0);
    assert_eq!(run.mixed_enthalpy_j, 0);
    assert_eq!(&run.output.outlets[3..], &inputs);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn cold_or_overheated_water_cannot_satisfy_the_declared_steam_quality() {
    let f = Fixture::new();
    let kernel = f.kernel(specification(), vec![1_000_000_000, 500_000_000]);
    for energy in [0, 90_000] {
        let inputs = [f.water(1_000_000, 0, energy), f.water(1_000_000, 0, energy)];
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert!(
            run.consumers
                .iter()
                .all(|c| c.status == SteamDeliveryStatus::QualityLimited)
        );
        assert_eq!(nmol(&run.output.outlets[2]), 2_000_000_000);
        assert_eq!(joules(&run.output.outlets[2]), 2 * energy);
        f.audit(&kernel, &inputs, &run.output);
    }
}

#[test]
fn missing_quality_is_unresolved_and_does_not_consume_the_next_consumers_stock() {
    let f = Fixture::new();
    let mut spec = specification();
    spec.consumers[0].specific_enthalpy_j_per_kg = None;
    let kernel = f.kernel(spec, vec![1_000_000_000, 500_000_000]);
    let inputs = f.inputs();
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(
        run.consumers[0].status,
        SteamDeliveryStatus::QualityUnspecified
    );
    assert_eq!(
        run.consumers[0].binding_passport,
        Some(passport("consumer-0-quality"))
    );
    assert_eq!(run.consumers[1].delivered_water_nmol, 500_000_000);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn quality_envelope_boundaries_are_exact_and_allow_negative_plant_datums() {
    let f = Fixture::new();
    for sign in [-1, 1] {
        let mut spec = specification();
        for c in &mut spec.consumers {
            c.specific_enthalpy_j_per_kg = Some([sign * 3_000_000, sign * 3_000_000]);
        }
        let kernel = f.kernel(spec, vec![1_000_000_000, 500_000_000]);
        let inputs = [
            f.water(1_000_000, 0, sign * 54_000),
            f.water(1_000_000, 0, sign * 54_000),
        ];
        let run = kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap();
        assert!(
            run.consumers
                .iter()
                .all(|c| c.status == SteamDeliveryStatus::Met)
        );
        assert_eq!(joules(&run.output.outlets[0]), sign * 54_000);
        f.audit(&kernel, &inputs, &run.output);
    }
}

#[test]
fn finite_grain_delivery_quality_is_checked_after_energy_apportionment() {
    let f = Fixture::new();
    let mut spec = specification();
    spec.split_denominator = 2;
    for c in &mut spec.consumers {
        c.specific_enthalpy_j_per_kg = Some([27_777_777_777, 27_777_777_778]);
    }
    let kernel = f.kernel(spec, vec![1, 0]);
    // 2 nmol *18,000,000 fg/nmol and 1 J: h=27,777,777,777.777... J/kg.
    // A 1 nmol child receives an integral 0 or1 J, both outside the narrow band.
    let inputs = [f.water(0, 2, 1), f.water(0, 0, 0)];
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.consumers[0].status, SteamDeliveryStatus::QualityLimited);
    assert_eq!(run.output.outlets[2], inputs[0]);
    assert_eq!(run.consumers[1].status, SteamDeliveryStatus::NoDemand);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn coarse_grid_exhaustion_assigns_no_energy_to_empty_remaining_water() {
    let f = Fixture::new();
    let mut spec = specification();
    spec.split_denominator = 1;
    for c in &mut spec.consumers {
        c.specific_enthalpy_j_per_kg = Some([-1_000_000_000_000, 1_000_000_000_000]);
    }
    let kernel = f.kernel(spec, vec![1, 0]);
    let inputs = [f.water(0, 3, -7), f.water(0, 0, 0)];
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.consumers[0].delivered_water_nmol, 3);
    assert_eq!(run.consumers[0].excess_water_nmol, 2);
    assert_eq!(joules(&run.output.outlets[0]), -7);
    assert_eq!(nmol(&run.output.outlets[2]), 0);
    assert_eq!(joules(&run.output.outlets[2]), 0);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn request_and_actual_source_capacity_violations_name_their_passports() {
    let f = Fixture::new();
    let error = SteamHeaderKernel::new(
        &f.layout,
        &f.weights,
        energy(),
        specification(),
        vec![4_000_000_001, 0],
    )
    .err()
    .unwrap();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(
        matches!(error,SteamHeaderError::RequestCapacityExceeded {passport: p,..} if p==passport("available"))
    );
    let kernel = f.kernel(specification(), vec![0, 0]);
    let inputs = [f.water(2_000_001, 0, 0), f.water(0, 0, 0)];
    let error = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(
        matches!(error,SteamHeaderError::SourceCapacityExceeded {passport: p,..} if p==passport("source-0-capacity"))
    );
}

#[test]
fn impure_water_trace_pools_and_incompatible_energy_references_refuse() {
    let f = Fixture::new();
    let kernel = f.kernel(specification(), vec![0, 0]);
    let mut inputs = f.inputs();
    inputs[0].inventory = StreamInventory::new(
        &f.layout,
        [(
            N2,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap();
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &inputs, &[]),
        Err(SteamHeaderError::ImpureWater(N2))
    ));
    inputs[0].inventory = StreamInventory::new(
        &f.layout,
        [(
            WATER,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: 0,
            },
        )],
        [(TraceAccount::SodiumChloride, 1)],
    )
    .unwrap();
    assert!(matches!(
        kernel.evaluate_with_report(&f.layout, &inputs, &[]),
        Err(SteamHeaderError::TraceInventory)
    ));
    inputs = f.inputs();
    inputs[0].enthalpy = total(54_000, EnthalpyReferenceId(digest("wrong-datum")));
    assert_eq!(
        kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap_err()
            .refusal_code(),
        Some(924)
    );
    inputs[0] = f.water(0, 0, 1);
    assert_eq!(
        kernel
            .evaluate_with_report(&f.layout, &inputs, &[])
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
}

#[test]
fn signed_carries_remain_physical_and_never_round_missing_water_into_existence() {
    let f = Fixture::new();
    let mut spec = specification();
    for c in &mut spec.consumers {
        c.specific_enthalpy_j_per_kg = Some([0, 0]);
    }
    let kernel = f.kernel(spec, vec![1000, 0]);
    let inputs = [f.water(1, -1, 0), f.water(0, 0, 0)];
    let run = kernel
        .evaluate_with_report(&f.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.consumers[0].delivered_water_nmol, 999);
    assert_eq!(run.consumers[0].unserved_water_nmol, 1);
    assert_eq!(run.consumers[0].status, SteamDeliveryStatus::SupplyLimited);
    f.audit(&kernel, &inputs, &run.output);
}

#[test]
fn a_high_to_low_pressure_cascade_preserves_external_water_and_enthalpy() {
    let f = Fixture::new();
    let mut hp = specification();
    hp.pressure_pa = 2_000_000;
    let first = f.kernel(hp, vec![1_000_000_000, 0]);
    let inputs = f.inputs();
    let a = first.evaluate_with_report(&f.layout, &inputs, &[]).unwrap();
    let mut lp = specification();
    lp.sources[0].pressure_pa = a.consumers[0].pressure_pa;
    let second = f.kernel(lp, vec![500_000_000, 500_000_000]);
    let second_inputs = [a.output.outlets[0].clone(), f.water(0, 0, 0)];
    let b = second
        .evaluate_with_report(&f.layout, &second_inputs, &[])
        .unwrap();
    assert_eq!(
        b.output.outlets.iter().map(joules).collect::<Vec<_>>(),
        [27_000, 27_000, 0, 0, 0]
    );
    assert_eq!(b.consumers[0].pressure_pa, 1_000_000);
    let external: Vec<_> = a
        .output
        .outlets
        .iter()
        .skip(1)
        .chain(b.output.outlets.iter())
        .collect();
    assert_eq!(
        external.iter().map(|s| nmol(s)).sum::<i128>(),
        2_000_000_000
    );
    assert_eq!(external.iter().map(|s| joules(s)).sum::<i64>(), 108_000);
    f.audit(&first, &inputs, &a.output);
    f.audit(&second, &second_inputs, &b.output);
}

#[test]
fn every_delivery_condition_and_weight_identity_binds_the_kernel_card() {
    let f = Fixture::new();
    let baseline = f.kernel(specification(), vec![1_000_000_000, 500_000_000]);
    let base = baseline.spec().card.unit_card().clone();
    assert_eq!(
        base,
        *f.kernel(specification(), vec![1_000_000_000, 500_000_000])
            .spec()
            .card
            .unit_card()
    );
    let mut changes = Vec::new();
    let mut s = specification();
    s.pressure_pa += 1;
    changes.push(s);
    let mut s = specification();
    s.sources[0].pressure_pa += 1;
    changes.push(s);
    let mut s = specification();
    s.sources[0].maximum_water_nmol += 1;
    changes.push(s);
    let mut s = specification();
    s.consumers.reverse();
    changes.push(s);
    let mut s = specification();
    s.consumers[0].specific_enthalpy_j_per_kg = Some([2_000_001, 4_000_000]);
    changes.push(s);
    let mut s = specification();
    s.availability_passport = passport("other-availability");
    changes.push(s);
    let mut s = specification();
    s.split_denominator += 1;
    changes.push(s);
    for changed in changes {
        assert_ne!(
            base,
            *f.kernel(changed, vec![1_000_000_000, 500_000_000])
                .spec()
                .card
                .unit_card()
        );
    }
    assert_ne!(
        base,
        *f.kernel(specification(), vec![1_000_000_001, 500_000_000])
            .spec()
            .card
            .unit_card()
    );
    let weights = AtomicWeights::new(
        digest("another-weight-edition"),
        &[(1, 1_000_000), (8, 16_000_000)],
    )
    .unwrap();
    let changed = SteamHeaderKernel::new(
        &f.layout,
        &weights,
        energy(),
        specification(),
        vec![1_000_000_000, 500_000_000],
    )
    .unwrap();
    assert_ne!(base, *changed.spec().card.unit_card());
    let inputs = f.inputs();
    assert_eq!(
        baseline.evaluate(&f.layout, &inputs, &[]).unwrap(),
        baseline.evaluate(&f.layout, &inputs, &[]).unwrap()
    );
}

#[test]
fn malformed_pressure_quality_rosters_and_capacity_overflow_refuse_construction() {
    let f = Fixture::new();
    let mut cases = Vec::new();
    let mut s = specification();
    s.pressure_pa = 0;
    cases.push(s);
    let mut s = specification();
    s.split_denominator = 0;
    cases.push(s);
    let mut s = specification();
    s.sources[0].pressure_pa = 0;
    cases.push(s);
    let mut s = specification();
    s.consumers[0].specific_enthalpy_j_per_kg = Some([1, 0]);
    cases.push(s);
    let mut s = specification();
    s.consumers[1].unit = s.consumers[0].unit.clone();
    cases.push(s);
    let mut s = specification();
    s.sources[1].unit = s.sources[0].unit.clone();
    cases.push(s);
    for case in cases {
        assert!(matches!(
            SteamHeaderKernel::new(&f.layout, &f.weights, energy(), case, vec![0, 0]),
            Err(SteamHeaderError::InvalidSpecification)
        ));
    }
    let mut s = specification();
    s.water = N2;
    assert!(matches!(
        SteamHeaderKernel::new(&f.layout, &f.weights, energy(), s, vec![0, 0]),
        Err(SteamHeaderError::WrongWaterSpecies(N2))
    ));
    let mut s = specification();
    s.sources[0].capacity_passport = s.availability_passport.clone();
    assert!(matches!(
        SteamHeaderKernel::new(&f.layout, &f.weights, energy(), s, vec![0, 0]),
        Err(SteamHeaderError::DuplicatePassport(_))
    ));
    let mut s = specification();
    s.sources[0].maximum_water_nmol = u128::MAX;
    assert!(matches!(
        SteamHeaderKernel::new(&f.layout, &f.weights, energy(), s, vec![0, 0]),
        Err(SteamHeaderError::Overflow)
    ));
}
