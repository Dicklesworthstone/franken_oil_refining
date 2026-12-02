//! Synthetic one-stage amine fixtures with independent transfer and energy
//! answers. These exercise integration, not refinery calibration or admission.
use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::amine::{AmineKernel, AmineKernelError, AmineOperation};
use forl_flowsheet::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::amine::{AmineCard, AmineSpecification, LoadingLimit};
use std::collections::{BTreeMap, BTreeSet};

const H2: ComponentIx = ComponentIx(0);
const N2: ComponentIx = ComponentIx(1);
const H2S: ComponentIx = ComponentIx(2);
const CO2: ComponentIx = ComponentIx(3);
const MEA: ComponentIx = ComponentIx(4);
const WATER: ComponentIx = ComponentIx(5);
const UMOL_PER_MOL: i64 = 1_000_000;
const NMOL_PER_MOL: i128 = 1_000_000_000;

fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("amine-test/{name}-1")).unwrap()
}

fn port(index: usize) -> Port {
    Port::new(id("ABSORBER"), index)
}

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

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    reference: EnthalpyReferenceId,
    caloric: CaloricPackage,
}

impl Fixture {
    fn new() -> Self {
        let source = DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: Digest32::of("amine-network-fixture", b"material-v1"),
        };
        let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            source.clone(),
            vec![
                (H2, species("H2", vec![(1, 2)])),
                (N2, species("N2", vec![(7, 2)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (MEA, species("MEA", vec![(1, 7), (6, 2), (7, 1), (8, 1)])),
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            source.digest,
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_000_000),
            ],
        )
        .unwrap();
        let reference = EnthalpyReferenceId(Digest32::of(
            "amine-network-fixture",
            b"zero-liquid-datum-100-kj-per-kg-vapor",
        ));
        let caloric = CaloricPackage::new(
            &layout,
            reference,
            layout
                .slots()
                .iter()
                .map(|(component, _)| {
                    (
                        *component,
                        CaloricCard::new(
                            reference,
                            CaloricCoefficients {
                                reference_temperature_k: 300.0,
                                liquid_reference_j_per_kg: 0.0,
                                vaporization_at_reference_j_per_kg: 100_000.0,
                                liquid_cp_j_per_kg_k: 1_000.0,
                                vapor_cp_j_per_kg_k: 1_000.0,
                            },
                            CaloricDomain {
                                minimum_temperature_k: 250.0,
                                maximum_temperature_k: 400.0,
                                minimum_pressure_pa: 100_000.0,
                                maximum_pressure_pa: 10_000_000.0,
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
            reference,
            caloric,
        }
    }

    fn energy_card(&self) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse("card:amine:l1:network-regression@0.1.0").unwrap(),
                digest: Digest32::of("amine-network-fixture", b"unit-source"),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    fn kernel(&self, maximum_loading: LoadingLimit) -> AmineKernel<'_> {
        let card = AmineCard::new(
            &self.layout,
            AmineSpecification {
                temperature_k: 300.0,
                pressure_pa: 1_000_000.0,
                amine: MEA,
                acid_equilibria: BTreeMap::from([(H2S, 1.0), (CO2, 1.0)]),
                gas_carriers: BTreeSet::from([H2, N2]),
                liquid_carriers: BTreeSet::from([WATER]),
                theoretical_stages: 1,
                maximum_loading,
            },
        )
        .unwrap();
        AmineKernel::new(
            &self.layout,
            self.energy_card(),
            card,
            &self.weights,
            &self.caloric,
            AmineOperation {
                temperature_k: 300.0,
                pressure_pa: 1_000_000.0,
                heat_duty_j: [-10_000_000, 10_000_000],
            },
        )
        .unwrap()
    }

    fn stream(&self, rows: &[(ComponentIx, i64, i16)], phase: CaloricPhase) -> ProcessStream {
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
                300.0,
                1_000_000.0,
                phase,
            )
            .unwrap()
            .enthalpy;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn inputs(&self, gas_h2s_mol: i64, gas_co2_mol: i64, lean_h2s_mol: i64) -> Vec<ProcessStream> {
        vec![
            self.stream(
                &[
                    (H2, 800 * UMOL_PER_MOL, 0),
                    (N2, 200 * UMOL_PER_MOL, 0),
                    (H2S, gas_h2s_mol * UMOL_PER_MOL, 0),
                    (CO2, gas_co2_mol * UMOL_PER_MOL, 0),
                ],
                CaloricPhase::Vapor,
            ),
            self.stream(
                &[
                    (MEA, 1_000 * UMOL_PER_MOL, 0),
                    (WATER, 2_000 * UMOL_PER_MOL, 0),
                    (H2S, lean_h2s_mol * UMOL_PER_MOL, 0),
                ],
                CaloricPhase::Liquid,
            ),
        ]
    }

    fn graph(&self, kernel: &dyn UnitKernel<Error = AmineKernelError>) -> FlowsheetGraph {
        FlowsheetGraph::new(GraphSpec {
            site: id("SITE"),
            closure_card: UnitCardRef {
                id: UnitCardId::parse("card:site:l0:amine-boundary@0.1.0").unwrap(),
                digest: Digest32::of("amine-network-fixture", b"site-boundary"),
            },
            reference: self.reference,
            units: vec![UnitNode {
                id: id("ABSORBER"),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            }],
            links: Vec::new(),
            feeds: vec![port(0), port(1)],
            products: vec![port(0), port(1)],
        })
        .unwrap()
    }

    fn run(
        &self,
        graph: &FlowsheetGraph,
        kernel: &dyn UnitKernel<Error = AmineKernelError>,
        inputs: &[ProcessStream],
        state: &FlowsheetState,
    ) -> Result<FlowsheetResult, RunError<AmineKernelError>> {
        graph.run(
            StepContext {
                step: SimTimeNs(3_600_000_000_000),
                layout: &self.layout,
                weights: &self.weights,
                feeds: &BTreeMap::from([
                    (port(0), inputs[0].clone()),
                    (port(1), inputs[1].clone()),
                ]),
                max_passes: 1,
                meter: &mut Meter(1),
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0,
                    max_cumulative_abs_residual_j: 0,
                },
            },
            state,
            &BTreeMap::from([(id("ABSORBER"), kernel)]),
        )
    }
}

fn nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1_000 + i128::from(*carry_nmol)
        }
        Some(_) => panic!("the synthetic fixture contains only defined species"),
    }
}

fn check_external_species(inputs: &[ProcessStream], result: &FlowsheetResult) {
    for component in [H2, N2, H2S, CO2, MEA, WATER] {
        let incoming: i128 = inputs.iter().map(|stream| nmol(stream, component)).sum();
        let outgoing: i128 = result
            .products
            .values()
            .map(|stream| nmol(stream, component))
            .sum();
        assert_eq!(incoming, outgoing, "component {component:?}");
    }
    assert_eq!(nmol(&result.products[&port(0)], MEA), 0);
    assert_eq!(nmol(&result.products[&port(0)], WATER), 0);
    assert_eq!(nmol(&result.products[&port(1)], H2), 0);
    assert_eq!(nmol(&result.products[&port(1)], N2), 0);
    assert!(result.units[&id("ABSORBER")].sinks.is_empty());
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.energy.cumulative_abs_residual_j, 0);
}

#[test]
fn finite_stage_absorption_closes_species_and_signed_latent_heat_in_the_graph() {
    let f = Fixture::new();
    let kernel = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 2,
    });
    let inputs = f.inputs(100, 0, 0);
    let graph = f.graph(&kernel);
    let state = FlowsheetState::default();
    let result = f.run(&graph, &kernel, &inputs, &state).unwrap();

    // One stage, L = G_carrier and m = 1: half the entering solute transfers.
    // Gas composition uses the outlet total 1,050 mol, not the inlet 1,100 mol.
    assert_eq!(nmol(&result.products[&port(0)], H2S), 50 * NMOL_PER_MOL);
    assert_eq!(nmol(&result.products[&port(1)], H2S), 50 * NMOL_PER_MOL);
    let gas_total: i128 = [H2, N2, H2S, CO2]
        .into_iter()
        .map(|component| nmol(&result.products[&port(0)], component))
        .sum();
    assert_eq!(gas_total, 1_050 * NMOL_PER_MOL);
    // Fifty mol H2S at 34 g/mol condenses 1.7 kg at the synthetic 100 kJ/kg.
    assert_eq!(result.units[&id("ABSORBER")].heat_into_unit_j, -170_000);
    assert_eq!(result.receipt.energy.heat_into_plant_j, -170_000);
    check_external_species(&inputs, &result);
    assert_eq!(result.receipt.passes, 1);
    assert_eq!(result.state, state);

    let replay = f.run(&graph, &kernel, &inputs, &state).unwrap();
    assert_eq!(result.products, replay.products);
    assert_eq!(result.receipt.digest(), replay.receipt.digest());
}

#[test]
fn mixed_acid_gases_share_one_capacity_and_changing_it_moves_slip_and_card_identity() {
    let f = Fixture::new();
    let limited = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 20,
    });
    let relieved = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 10,
    });
    let inputs = f.inputs(100, 100, 0);
    let limited_graph = f.graph(&limited);
    let relieved_graph = f.graph(&relieved);
    let state = FlowsheetState::default();
    let first = f.run(&limited_graph, &limited, &inputs, &state).unwrap();
    let second = f.run(&relieved_graph, &relieved, &inputs, &state).unwrap();

    assert_eq!(limited_graph.digest(), relieved_graph.digest());
    assert_ne!(
        limited_graph.kernel_digest(),
        relieved_graph.kernel_digest()
    );
    for acid in [H2S, CO2] {
        assert_eq!(nmol(&first.products[&port(1)], acid), 25 * NMOL_PER_MOL);
        assert_eq!(nmol(&first.products[&port(0)], acid), 75 * NMOL_PER_MOL);
        assert_eq!(nmol(&second.products[&port(1)], acid), 50 * NMOL_PER_MOL);
        assert_eq!(nmol(&second.products[&port(0)], acid), 50 * NMOL_PER_MOL);
    }
    check_external_species(&inputs, &first);
    check_external_species(&inputs, &second);
    assert_ne!(first.receipt.digest(), second.receipt.digest());

    let error = f
        .run(&limited_graph, &relieved, &inputs, &state)
        .unwrap_err();
    assert!(matches!(error, RunError::KernelPinMismatch(_)));
    assert_eq!(error.refusal_code(), Some(106));
}

#[test]
fn loaded_lean_solvent_can_release_acid_to_a_clean_gas_without_inventing_material() {
    let f = Fixture::new();
    let kernel = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 2,
    });
    let inputs = f.inputs(0, 0, 100);
    let result = f
        .run(
            &f.graph(&kernel),
            &kernel,
            &inputs,
            &FlowsheetState::default(),
        )
        .unwrap();

    assert_eq!(nmol(&result.products[&port(0)], H2S), 50 * NMOL_PER_MOL);
    assert_eq!(nmol(&result.products[&port(1)], H2S), 50 * NMOL_PER_MOL);
    assert_eq!(result.units[&id("ABSORBER")].heat_into_unit_j, 170_000);
    check_external_species(&inputs, &result);
}

#[test]
fn signed_species_carries_remain_inside_the_external_material_boundary() {
    let f = Fixture::new();
    let kernel = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 2,
    });
    let graph = f.graph(&kernel);
    for carry_nmol in [-999, -1, 1, 999] {
        let mut inputs = f.inputs(0, 0, 0);
        inputs[0] = f.stream(
            &[
                (H2, 800 * UMOL_PER_MOL, 0),
                (N2, 200 * UMOL_PER_MOL, 0),
                (H2S, 100, carry_nmol),
            ],
            CaloricPhase::Vapor,
        );
        let result = f
            .run(&graph, &kernel, &inputs, &FlowsheetState::default())
            .unwrap();
        check_external_species(&inputs, &result);
        let gas = nmol(&result.products[&port(0)], H2S);
        let liquid = nmol(&result.products[&port(1)], H2S);
        assert!(gas > 0 && liquid > 0);
        // Uptake settles down to whole micromoles and retains the signed
        // carry in the source phase. The two phase totals can consequently
        // differ by less than two micromoles around an ideal half split.
        assert_eq!(liquid % 1_000, 0);
        assert!(gas >= liquid && gas - liquid < 2_000);
    }
}

#[test]
fn wrong_solvent_energy_reference_refuses_before_any_state_is_returned() {
    let f = Fixture::new();
    let kernel = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 2,
    });
    let mut inputs = f.inputs(100, 0, 0);
    let foreign = EnthalpyReferenceId(Digest32::of("amine-network-fixture", b"wrong-reference"));
    inputs[1].enthalpy = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(foreign, 0),
        SensibleEnthalpy::on_reference(foreign, 0),
        ResidualEnthalpy::on_reference(foreign, 0),
        foreign,
    )
    .unwrap();
    let state = FlowsheetState::default();
    let before = state.clone();
    let error = f
        .run(&f.graph(&kernel), &kernel, &inputs, &state)
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(state, before);
    let error = kernel.evaluate(&f.layout, &inputs, &[]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
}

#[test]
fn independent_audit_rejects_an_undeclared_acid_gas_sink() {
    let f = Fixture::new();
    let kernel = f.kernel(LoadingLimit {
        acid_parts: 1,
        amine_parts: 2,
    });
    let inputs = f.inputs(100, 0, 0);
    let defective = FnKernel::new(
        kernel.spec().clone(),
        |layout: &ComponentLayout, inputs: &[ProcessStream], holdup: &[ProcessHoldup]| {
            let mut output = kernel.evaluate(layout, inputs, holdup)?;
            // Plant the old failure mode: gas slip reflects removal, while the
            // solvent does not receive the corresponding acid-gas inventory.
            let rich = &output.outlets[1].inventory;
            output.outlets[1].inventory = StreamInventory::new(
                layout,
                rich.rows()
                    .iter()
                    .filter(|(component, _)| **component != H2S)
                    .map(|(&component, &amount)| (component, amount)),
                rich.traces()
                    .iter()
                    .map(|(&account, &amount)| (account, amount)),
            )
            .unwrap();
            Ok::<_, AmineKernelError>(output)
        },
    )
    .unwrap();
    let state = FlowsheetState::default();
    let before = state.clone();
    let error = f
        .run(&f.graph(&defective), &defective, &inputs, &state)
        .unwrap_err();
    assert!(matches!(error, RunError::UnitAudit { .. }));
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(state, before);
}
