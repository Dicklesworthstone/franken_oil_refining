//! Actual material/energy ports and independent audits for wastewater recovery.
#[path = "wastewater/fixture.rs"]
mod fixture;

use fixture::*;
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_stream::{ComponentLayout, StreamInventory, TraceAccount};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricError, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::wastewater::{
    WastewaterKernel, WastewaterKernelError, WastewaterOperation,
};
use forl_unitops::network::{
    Digest32, EnergyCard, EnthalpyReferenceId, FlowEnthalpyPort, FormationEnthalpy, KernelOutput,
    MolecularModel, NetworkKernelError, ProcessStream, ResidualEnthalpy, SensibleEnthalpy,
    SimTimeNs, TotalEnthalpy, UnitCardId, UnitCardRef, UnitId, UnitKernel,
};
use forl_unitops::wastewater::{
    WastewaterAccount, WastewaterCard, WastewaterContact, WastewaterError, WastewaterSpecification,
};
use std::collections::BTreeMap;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of(
        "wastewater-test",
        b"synthetic-energy-reference",
    ))
}

fn source() -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l1:wastewater-test@0.1.0").unwrap(),
            digest: Digest32::of("wastewater-test", b"source-card"),
        },
        reference(),
        0,
    )
    .unwrap()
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

fn operation() -> WastewaterOperation {
    WastewaterOperation {
        temperature_k: 300.0,
        pressure_pa: 100_000.0,
        heat_duty_j: [-4_000_000, 0],
    }
}

fn caloric(layout: &ComponentLayout, with_salt: bool) -> CaloricPackage {
    let coefficients = CaloricCard::new(
        reference(),
        CaloricCoefficients {
            reference_temperature_k: 300.0,
            liquid_reference_j_per_kg: -200_000.0,
            vaporization_at_reference_j_per_kg: 100_000.0,
            liquid_cp_j_per_kg_k: 1000.0,
            vapor_cp_j_per_kg_k: 1000.0,
        },
        CaloricDomain {
            minimum_temperature_k: 250.0,
            maximum_temperature_k: 500.0,
            minimum_pressure_pa: 10_000.0,
            maximum_pressure_pa: 1_000_000.0,
        },
    )
    .unwrap();
    let mut traces = BTreeMap::from([(TraceAccount::Mercury, coefficients)]);
    if with_salt {
        traces.insert(TraceAccount::SodiumChloride, coefficients);
    }
    CaloricPackage::new(
        layout,
        reference(),
        layout
            .slots()
            .iter()
            .map(|(ix, _)| (*ix, coefficients))
            .collect(),
        traces,
    )
    .unwrap()
}

struct ThermalFixture {
    material: Fixture,
    caloric: CaloricPackage,
}

impl ThermalFixture {
    fn new() -> Self {
        let material = Fixture::new();
        let caloric = caloric(&material.layout, true);
        Self { material, caloric }
    }

    fn streams(&self, temperature_k: f64) -> [ProcessStream; 2] {
        self.material.feeds(1_000_000).map(|inventory| {
            let enthalpy = self
                .caloric
                .evaluate(
                    &self.material.layout,
                    &inventory,
                    &self.material.weights,
                    temperature_k,
                    100_000.0,
                    CaloricPhase::Liquid,
                )
                .unwrap()
                .enthalpy;
            ProcessStream {
                inventory,
                enthalpy,
            }
        })
    }

    fn kernel(
        &self,
        spec: WastewaterSpecification,
        operation: WastewaterOperation,
    ) -> WastewaterKernel<'_> {
        WastewaterKernel::new(
            &self.material.layout,
            source(),
            WastewaterCard::new(&self.material.layout, &self.material.weights, spec).unwrap(),
            2,
            &self.material.weights,
            &self.caloric,
            operation,
        )
        .unwrap()
    }
}

fn audit(
    f: &ThermalFixture,
    kernel: &WastewaterKernel<'_>,
    inputs: &[ProcessStream],
    output: &KernelOutput,
) -> Result<UnitStepReceipt, UnitStepError> {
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
            unit: UnitId::parse("wastewater-test/WWT-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &f.material.layout,
        weights: &f.material.weights,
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

#[test]
fn actual_cooled_products_close_with_an_independently_known_signed_duty() {
    let f = ThermalFixture::new();
    let inputs = f.streams(350.0);
    let kernel = f.kernel(f.material.specification(), operation());
    let run = kernel
        .evaluate_with_report(&f.material.layout, &inputs, &[])
        .unwrap();
    // 60.0215 kg cooled by 50 K at a synthetic 1000 J/(kg K).
    assert_eq!(run.output.heat_into_unit_j, -3_001_075);
    assert_eq!(
        run.output
            .outlets
            .iter()
            .map(|s| s.flow_enthalpy_on(reference()).unwrap())
            .collect::<Vec<_>>(),
        vec![-7_959_070, -2_538_630, -1_506_600]
    );
    assert_eq!(
        inputs
            .iter()
            .map(|s| s.flow_enthalpy_on(reference()).unwrap())
            .sum::<i64>(),
        -9_003_225
    );
    assert_eq!(
        nmol(&run.output.outlets[0].inventory, AMMONIA),
        25_000_000_000
    );
    assert_eq!(
        nmol(&run.output.outlets[2].inventory, AMMONIA),
        75_000_000_000
    );
    assert_eq!(run.output.apportionment_receipts, run.products.receipts);
    assert_eq!(
        audit(&f, &kernel, &inputs, &run.output)
            .unwrap()
            .energy()
            .residual_j,
        0
    );
    assert!(matches!(
        kernel.molecular_model(&run.output),
        MolecularModel::Transfer
    ));
    assert_eq!(
        kernel.evaluate(&f.material.layout, &inputs, &[]).unwrap(),
        run.output
    );
}

#[test]
fn less_treatment_changes_actual_effluent_and_source_identity_without_inventing_reaction_heat() {
    let f = ThermalFixture::new();
    let inputs = f.streams(350.0);
    let original = f.kernel(f.material.specification(), operation());
    let mut spec = f.material.specification();
    spec.recoveries
        .insert(WastewaterAccount::Component(AMMONIA), [1, 0, 0]);
    let bypass = f.kernel(spec, operation());
    let before = original.evaluate(&f.material.layout, &inputs, &[]).unwrap();
    let after = bypass.evaluate(&f.material.layout, &inputs, &[]).unwrap();
    assert_ne!(
        original.spec().card.unit_card().digest,
        bypass.spec().card.unit_card().digest
    );
    assert_eq!(nmol(&after.outlets[0].inventory, AMMONIA), 100_000_000_000);
    assert_eq!(nmol(&after.outlets[2].inventory, AMMONIA), 0);
    assert_ne!(
        before.outlets[0].inventory.digest(),
        after.outlets[0].inventory.digest()
    );
    assert_eq!(before.heat_into_unit_j, after.heat_into_unit_j);
    audit(&f, &bypass, &inputs, &after).unwrap();
}

#[test]
fn cooling_capacity_is_inclusive_and_a_one_joule_shortage_refuses() {
    let f = ThermalFixture::new();
    let inputs = f.streams(350.0);
    let mut op = operation();
    op.heat_duty_j = [-3_001_075, -3_001_075];
    let kernel = f.kernel(f.material.specification(), op);
    assert_eq!(
        kernel
            .evaluate(&f.material.layout, &inputs, &[])
            .unwrap()
            .heat_into_unit_j,
        -3_001_075
    );
    op.heat_duty_j = [-3_001_074, 0];
    let error = f
        .kernel(f.material.specification(), op)
        .evaluate(&f.material.layout, &inputs, &[])
        .unwrap_err();
    assert_eq!(
        error,
        WastewaterKernelError::DutyOutsideRange {
            required_j: -3_001_075,
            allowed_j: [-3_001_074, 0]
        }
    );
    assert_eq!(error.refusal_code(), Some(106));
    assert_ne!(
        kernel.spec().card.unit_card().digest,
        f.kernel(f.material.specification(), op)
            .spec()
            .card
            .unit_card()
            .digest
    );
}

#[test]
fn dry_ports_have_zero_heat_and_nonzero_inlet_energy_is_refused() {
    let f = ThermalFixture::new();
    let empty = StreamInventory::new(&f.material.layout, [], []).unwrap();
    let mut inputs = [
        ProcessStream {
            inventory: empty.clone(),
            enthalpy: total(reference(), 0),
        },
        ProcessStream {
            inventory: empty,
            enthalpy: total(reference(), 0),
        },
    ];
    let kernel = f.kernel(f.material.specification(), operation());
    let run = kernel
        .evaluate_with_report(&f.material.layout, &inputs, &[])
        .unwrap();
    assert_eq!(run.products.report.contact, WastewaterContact::NoFeed);
    assert_eq!(run.output.heat_into_unit_j, 0);
    for outlet in &run.output.outlets {
        assert!(outlet.inventory.rows().is_empty());
        assert!(outlet.inventory.traces().is_empty());
        assert_eq!(outlet.flow_enthalpy_on(reference()).unwrap(), 0);
    }
    audit(&f, &kernel, &inputs, &run.output).unwrap();
    inputs[1].enthalpy = total(reference(), 1);
    assert!(matches!(
        kernel.evaluate(&f.material.layout, &inputs, &[]),
        Err(WastewaterKernelError::Network(
            NetworkKernelError::EnergyOnEmptyInlet(1)
        ))
    ));
}

#[test]
fn missing_trace_energy_and_foreign_reference_fail_closed() {
    let f = ThermalFixture::new();
    let inputs = f.streams(350.0);
    let missing_salt = caloric(&f.material.layout, false);
    let card = WastewaterCard::new(
        &f.material.layout,
        &f.material.weights,
        f.material.specification(),
    )
    .unwrap();
    let kernel = WastewaterKernel::new(
        &f.material.layout,
        source(),
        card,
        2,
        &f.material.weights,
        &missing_salt,
        operation(),
    )
    .unwrap();
    let error = kernel
        .evaluate(&f.material.layout, &inputs, &[])
        .unwrap_err();
    assert_eq!(
        error,
        WastewaterKernelError::Caloric(CaloricError::MissingTrace(TraceAccount::SodiumChloride))
    );
    assert_eq!(error.raised_by(), "forl-thermo-bridge");
    let kernel = f.kernel(f.material.specification(), operation());
    let mut mismatched = inputs;
    mismatched[0].enthalpy = total(
        EnthalpyReferenceId(Digest32::of("wastewater-test", b"foreign")),
        0,
    );
    let error = kernel
        .evaluate(&f.material.layout, &mismatched, &[])
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some("energy_reference_mismatch"));
}

#[test]
fn an_overloaded_treatment_propagates_the_native_capacity_refusal() {
    let f = ThermalFixture::new();
    let inputs = f.streams(350.0);
    let mut spec = f.material.specification();
    spec.maximum_feed_mass_fg = 60_021_499_999_999_999_999;
    let error = f
        .kernel(spec, operation())
        .evaluate(&f.material.layout, &inputs, &[])
        .unwrap_err();
    assert_eq!(
        error,
        WastewaterKernelError::Treatment(WastewaterError::FeedCapacityExceeded {
            actual_fg: 60_021_500_000_000_000_000,
            maximum_fg: 60_021_499_999_999_999_999,
        })
    );
    assert_eq!(error.refusal_code(), Some(111));
    assert_eq!(error.raised_by(), "forl-unitops");
}

#[test]
fn independent_audit_rejects_forged_material_or_missing_cooling() {
    let f = ThermalFixture::new();
    let inputs = f.streams(350.0);
    let kernel = f.kernel(f.material.specification(), operation());
    let honest = kernel.evaluate(&f.material.layout, &inputs, &[]).unwrap();
    audit(&f, &kernel, &inputs, &honest).unwrap();
    let mut missing_cooling = honest.clone();
    missing_cooling.heat_into_unit_j = 0;
    assert!(audit(&f, &kernel, &inputs, &missing_cooling).is_err());
    let mut disappearing_contaminants = honest;
    disappearing_contaminants.outlets[2].inventory =
        StreamInventory::new(&f.material.layout, [], []).unwrap();
    assert!(audit(&f, &kernel, &inputs, &disappearing_contaminants).is_err());
}

#[test]
fn port_roster_and_characterized_point_are_required() {
    let f = ThermalFixture::new();
    let card = || {
        WastewaterCard::new(
            &f.material.layout,
            &f.material.weights,
            f.material.specification(),
        )
        .unwrap()
    };
    let mut op = operation();
    op.temperature_k += 1.0;
    assert!(matches!(
        WastewaterKernel::new(
            &f.material.layout,
            source(),
            card(),
            2,
            &f.material.weights,
            &f.caloric,
            op
        ),
        Err(WastewaterKernelError::UncharacterizedOperatingPoint)
    ));
    assert!(matches!(
        WastewaterKernel::new(
            &f.material.layout,
            source(),
            card(),
            0,
            &f.material.weights,
            &f.caloric,
            operation()
        ),
        Err(WastewaterKernelError::InvalidOperation)
    ));
    let kernel = f.kernel(f.material.specification(), operation());
    assert!(matches!(
        kernel.evaluate(&f.material.layout, &f.streams(350.0)[..1], &[]),
        Err(WastewaterKernelError::Network(
            NetworkKernelError::InputCount { .. }
        ))
    ));
}
