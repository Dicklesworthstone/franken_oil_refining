//! Real PH adapters must satisfy the independent plant numerical budget even
//! when every unit is individually within its card's declared acceptance band.
use forl_balance::plant_energy::{PlantEnergyBudget, PlantEnergyError};
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext, UnitNode,
    network::*,
};
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::thermal::{
    PhFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError,
};
use forl_unitops::separation::{FlashBinding, PhaseOutlet};
use std::collections::BTreeMap;

struct Meter(u64);

impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

fn id(index: u32) -> UnitId {
    UnitId::parse(&format!("thermal-test/FLASH-{index}")).unwrap()
}

fn port(unit: u32, index: usize) -> Port {
    Port::new(id(unit), index)
}

#[test]
fn composed_ph_residuals_require_an_independent_plant_allowance() {
    let source = DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: Digest32::of("fixture", b"thermal-network-material"),
    };
    let component = ComponentIx(0);
    let layout = ComponentLayout::new(
        source.clone(),
        vec![(
            component,
            ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse("fixture.light").unwrap(),
                atoms: vec![(1, 14), (6, 6)].into(),
                standard_state: ReferenceKind::parse("fixture").unwrap(),
            },
        )],
    )
    .unwrap();
    let weights =
        AtomicWeights::new(source.digest, &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
    let reference = EnthalpyReferenceId(Digest32::of("fixture", b"thermal-network-reference"));
    let caloric = CaloricPackage::new(
        &layout,
        reference,
        BTreeMap::from([(
            component,
            CaloricCard::new(
                reference,
                CaloricCoefficients {
                    reference_temperature_k: 300.0,
                    liquid_reference_j_per_kg: -2_000_000.0,
                    vaporization_at_reference_j_per_kg: 300_000.0,
                    liquid_cp_j_per_kg_k: 2500.0,
                    vapor_cp_j_per_kg_k: 2500.0,
                },
                CaloricDomain {
                    minimum_temperature_k: 300.0,
                    maximum_temperature_k: 400.0,
                    minimum_pressure_pa: 1_000.0,
                    maximum_pressure_pa: 1_000_000.0,
                },
            )
            .unwrap(),
        )]),
        BTreeMap::new(),
    )
    .unwrap();
    let inventory = StreamInventory::new(
        &layout,
        [(
            component,
            MaterialAmount::Species {
                umol: 1_000_000,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap();
    let inlet = ProcessStream {
        enthalpy: caloric
            .evaluate(
                &layout,
                &inventory,
                &weights,
                300.0,
                100_000.0,
                CaloricPhase::Liquid,
            )
            .unwrap()
            .enthalpy,
        inventory,
    };
    let inlet_j = inlet.flow_enthalpy_on(reference).unwrap();
    let card = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:test:l1:ph-budget@0.1.0").unwrap(),
            digest: Digest32::of("fixture", b"thermal-network-unit"),
        },
        reference,
        3,
    )
    .unwrap();
    let model = || ThermalFlashModel {
        weights: &weights,
        caloric: &caloric,
        bindings: BTreeMap::from([(
            component,
            FlashBinding::Bypass(PhaseOutlet::Liquid),
        )]),
        free_traces: BTreeMap::new(),
    };
    let settings = PhFlashSettings {
        heat_into_unit_j: 1,
        pressure_pa: 100_000.0,
        minimum_temperature_k: 300.0,
        maximum_temperature_k: 400.0,
        saturation_temperature_tolerance_k: 1e-9,
        enthalpy_tolerance_j: 3,
        iterations: 16,
        beta_tolerance: 1e-12,
        flash_iterations: 48,
        recovery_denominator: 1_000_000,
    };
    let first = ThermalFlashKernel::ph(card.clone(), &layout, model(), settings).unwrap();
    let second = ThermalFlashKernel::ph(card, &layout, model(), settings).unwrap();
    let graph = FlowsheetGraph::new(GraphSpec {
        site: UnitId::parse("thermal-test/SITE-1").unwrap(),
        closure_card: UnitCardRef {
            id: UnitCardId::parse("card:site:l0:thermal-closure@0.1.0").unwrap(),
            digest: Digest32::of("fixture", b"thermal-network-closure"),
        },
        reference,
        units: vec![
            UnitNode {
                id: id(1),
                spec: first.spec().clone(),
                max_feed_mass_fg: None,
            },
            UnitNode {
                id: id(2),
                spec: second.spec().clone(),
                max_feed_mass_fg: None,
            },
        ],
        links: vec![Link {
            outlet: port(1, 0),
            inlet: port(2, 0),
            tear: false,
        }],
        feeds: vec![port(1, 0)],
        // Every empty vapor outlet still belongs explicitly to the boundary.
        products: vec![port(1, 1), port(2, 0), port(2, 1)],
    })
    .unwrap();
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ThermalKernelError>> =
        BTreeMap::from([
            (id(1), &first as &dyn UnitKernel<Error = ThermalKernelError>),
            (id(2), &second as &dyn UnitKernel<Error = ThermalKernelError>),
        ]);
    let feeds = BTreeMap::from([(port(1, 0), inlet.clone())]);
    let state = FlowsheetState::default();
    let before = state.clone();
    let run = |budget| {
        graph.run(
            StepContext {
                step: SimTimeNs(1),
                layout: &layout,
                weights: &weights,
                feeds: &feeds,
                max_passes: 1,
                meter: &mut Meter(2),
                energy_budget: budget,
            },
            &state,
            &kernels,
        )
    };

    // Each PH solve accepts its unchanged lower endpoint with a +1 J residual.
    // A permissive local 3 J band cannot supply either plant allowance.
    for budget in [
        PlantEnergyBudget {
            max_abs_residual_j: 0,
            max_cumulative_abs_residual_j: 0,
        },
        PlantEnergyBudget {
            max_abs_residual_j: 1,
            max_cumulative_abs_residual_j: 2,
        },
        PlantEnergyBudget {
            max_abs_residual_j: 2,
            max_cumulative_abs_residual_j: 1,
        },
    ] {
        let error = run(budget).unwrap_err();
        assert_eq!(error.refusal_code(), Some(103));
        assert!(matches!(
            error,
            RunError::PlantEnergy(PlantEnergyError::OutsideBudget {
                residual_j: 2,
                cumulative_abs_residual_j: 2,
                budget: actual,
            }) if actual == budget
        ));
        assert_eq!(state, before);
    }

    let budget = PlantEnergyBudget {
        max_abs_residual_j: 2,
        max_cumulative_abs_residual_j: 2,
    };
    let result = run(budget).unwrap();
    assert_eq!(result.receipt.passes, 1);
    assert_eq!(result.receipt.energy.residual_j, 2);
    assert_eq!(result.receipt.energy.cumulative_abs_residual_j, 2);
    assert_eq!(result.receipt.energy.budget, budget);
    assert_eq!(result.receipt.energy.heat_into_plant_j, 2);
    assert_eq!(result.receipt.energy.boundary_inlet_j, i128::from(inlet_j));
    assert_eq!(result.receipt.energy.boundary_outlet_j, i128::from(inlet_j));
    assert_eq!(result.products[&port(2, 0)], inlet);
    for index in [1, 2] {
        let unit = id(index);
        assert_eq!(result.units[&unit].heat_into_unit_j, 1);
        assert_eq!(result.receipt.units[&unit].energy().residual_j, 1);
        assert_eq!(result.receipt.units[&unit].energy().max_abs_residual_j, 3);
        assert_eq!(result.receipt.energy.units[&unit].residual_j, 1);
        let vapor = &result.products[&port(index, 1)];
        assert!(vapor.inventory.rows().is_empty() && vapor.inventory.traces().is_empty());
        assert_eq!(vapor.flow_enthalpy_on(reference).unwrap(), 0);
    }
    assert_eq!(result.state, before);
    assert_eq!(state, before);
}
