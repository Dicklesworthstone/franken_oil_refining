//! Physical capacity changes preserve the admitted network and its history.

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    AdvanceError, CapacityRate, EnvelopeTransition, EnvelopeTransitionError, FeedCapacityRate,
    FeedFloor, FeedFloorRate, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Link,
    Port, RateEnvelopes, RunError, SequenceContextKind, SequenceError, SequenceStep, StepContext,
    UnitNode, UtilityCapacity, UtilityCapacityRate, UtilityKind,
};
use std::collections::BTreeMap;

fn id(number: u8) -> UnitId {
    UnitId::parse(&format!("capacity/UNIT-{number}")).unwrap()
}
fn port(number: u8) -> Port {
    Port::new(id(number), 0)
}
fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-HCU-1-{name}")).unwrap()
}
fn card(reference: EnthalpyReferenceId, name: &str, tolerance: i64) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(&format!("card:capacity:l0:{name}@0.1.0")).unwrap(),
            digest: Digest32::of("capacity-test.card", name.as_bytes()),
        },
        reference,
        tolerance,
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

struct HeatedHold {
    spec: KernelSpec,
}
impl UnitKernel for HeatedHold {
    type Error = ();
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn evaluate(
        &self,
        _: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        let reference = self.spec.card.reference();
        let mut output = KernelOutput::transfer(vec![ProcessStream {
            inventory: opening[0].inventory.clone(),
            enthalpy: total(
                reference,
                opening[0].stored_energy_on(reference).unwrap() + 10,
            ),
        }]);
        output.closing_holdup.push(ProcessHoldup {
            inventory: inputs[0].inventory.clone(),
            energy: StoredInternalEnergy::from_total_enthalpy(inputs[0].enthalpy, 0).unwrap(),
        });
        output.heat_into_unit_j = 10;
        Ok(output)
    }
}
struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, amount: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(amount.0).ok_or(Stop::Budget)?;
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
    kernel: HeatedHold,
}
impl Fixture {
    fn new() -> Self {
        let reference = EnthalpyReferenceId(Digest32::of("capacity-test", b"reference"));
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("capacity-test", b"layout"),
            },
            vec![(
                ComponentIx(0),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2").unwrap(),
                    atoms: vec![(1, 2)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            )],
        )
        .unwrap();
        Self {
            layout,
            weights: AtomicWeights::new(
                Digest32::of("capacity-test", b"weights"),
                &[(1, 1_000_000)],
            )
            .unwrap(),
            reference,
            kernel: HeatedHold {
                spec: KernelSpec {
                    card: card(reference, "heated-hold", 0),
                    rung: Rung::L0,
                    inlet_count: 1,
                    outlet_count: 1,
                    holdup_count: 1,
                    sink_count: 0,
                },
            },
        }
    }
    fn spec(&self, maximum: Option<i128>) -> GraphSpec {
        GraphSpec {
            site: UnitId::parse("capacity/SITE-1").unwrap(),
            reference: self.reference,
            closure_card: card(self.reference, "closure", 0).unit_card().clone(),
            units: [1, 2]
                .into_iter()
                .map(|number| UnitNode {
                    id: id(number),
                    spec: self.kernel.spec.clone(),
                    max_feed_mass_fg: maximum,
                })
                .collect(),
            links: vec![Link {
                outlet: port(1),
                inlet: port(2),
                tear: false,
            }],
            feeds: vec![port(1)],
            products: vec![port(2)],
        }
    }
    fn graph(&self) -> FlowsheetGraph {
        FlowsheetGraph::new(self.spec(None)).unwrap()
    }
    fn stream(&self) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(
                &self.layout,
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
            enthalpy: total(self.reference, 100),
        }
    }
    fn sequence(&self, graph: &FlowsheetGraph) -> FlowsheetSequence {
        let initial = FlowsheetState {
            holdups: [1, 2]
                .into_iter()
                .map(|number| {
                    let seed = self.stream();
                    (
                        id(number),
                        vec![ProcessHoldup {
                            inventory: seed.inventory,
                            energy: StoredInternalEnergy::from_total_enthalpy(seed.enthalpy, 0)
                                .unwrap(),
                        }],
                    )
                })
                .collect(),
            tears: BTreeMap::new(),
        };
        FlowsheetSequence::new(graph, &self.layout, &self.weights, SimTimeNs(0), initial, 0)
            .unwrap()
    }
    fn advance(
        &self,
        sequence: &mut FlowsheetSequence,
        graph: &FlowsheetGraph,
        end: i64,
        meter: &mut Meter,
    ) -> Result<SequenceStep, AdvanceError<()>> {
        let feeds = BTreeMap::from([(port(1), self.stream())]);
        let kernels = [1, 2]
            .into_iter()
            .map(|number| (id(number), &self.kernel as &dyn UnitKernel<Error = ()>))
            .collect();
        let start = sequence.end();
        sequence.advance(
            graph,
            SimTimeNs(end),
            StepContext {
                step: start,
                layout: &self.layout,
                weights: &self.weights,
                feeds: &feeds,
                max_passes: 1,
                meter,
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0,
                    max_cumulative_abs_residual_j: 0,
                },
            },
            &kernels,
        )
    }
}
fn heat_rate(graph: FlowsheetGraph, amount: i128) -> FlowsheetGraph {
    graph
        .with_rate_envelopes(RateEnvelopes {
            utility_capacities: vec![UtilityCapacityRate {
                passport: passport("heat"),
                kind: UtilityKind::Heating,
                units: vec![id(1), id(2)],
                maximum_energy: CapacityRate::new(amount, 10, SimTimeNs(0)).unwrap(),
            }],
            ..RateEnvelopes::default()
        })
        .unwrap()
}
fn request(sequence: &FlowsheetSequence, decision: &[u8]) -> EnvelopeTransition {
    EnvelopeTransition {
        at: sequence.end(),
        expected_sequence: sequence.digest(),
        expected_graph: sequence.graph_digest(),
        decision: Digest32::of("capacity-test.decision", decision),
    }
}

#[test]
fn utility_trip_preserves_checkpoint_and_stays_effective_after_rejected_interval() {
    let f = Fixture::new();
    let available = heat_rate(f.graph(), 20);
    let outage = heat_rate(f.graph(), 0);
    let mut sequence = f.sequence(&available);
    f.advance(&mut sequence, &available, 10, &mut Meter(2))
        .unwrap();
    let before = sequence.clone();
    let operation = request(&sequence, b"steam-trip");
    let receipt = sequence
        .transition_envelopes(&available, &outage, operation.clone())
        .unwrap();
    assert_eq!(receipt.before_graph(), available.digest());
    assert_eq!(receipt.after_graph(), outage.digest());
    assert_eq!(receipt.kernels(), before.kernel_digest());
    assert_eq!(receipt.previous(), before.digest());
    assert_eq!(receipt.digest(), sequence.digest());
    assert_eq!(
        receipt.before_envelopes().rates().utility_capacities[0]
            .maximum_energy
            .amount_per_period(),
        20
    );
    assert_eq!(
        receipt.after_envelopes().rates().utility_capacities[0]
            .maximum_energy
            .amount_per_period(),
        0
    );
    assert_eq!(sequence.state(), before.state());
    assert_eq!(sequence.totals(), before.totals());
    assert_eq!(
        (sequence.start(), sequence.end(), sequence.steps()),
        (before.start(), before.end(), before.steps())
    );
    assert_eq!(
        sequence.maximum_cumulative_abs_residual_j(),
        before.maximum_cumulative_abs_residual_j()
    );
    let mut replay = before;
    assert_eq!(
        replay
            .transition_envelopes(&available, &outage, operation)
            .unwrap(),
        receipt
    );
    assert_eq!(replay, sequence);

    let tripped = sequence.clone();
    let mut meter = Meter(2);
    assert!(matches!(
        f.advance(&mut sequence, &available, 20, &mut meter),
        Err(AdvanceError::Sequence(SequenceError::ContextMismatch(
            SequenceContextKind::Graph
        )))
    ));
    assert_eq!(meter.0, 2);
    assert_eq!(sequence, tripped);
    assert!(matches!(
        f.advance(&mut sequence, &outage, 20, &mut meter),
        Err(AdvanceError::Run(RunError::UtilityCapacity {
            used_j: 20,
            maximum_j: 0,
            ..
        }))
    ));
    assert_eq!(meter.0, 0);
    assert_eq!(sequence, tripped);

    let restore = request(&sequence, b"steam-restored");
    sequence
        .transition_envelopes(&outage, &available, restore)
        .unwrap();
    let accepted = f
        .advance(&mut sequence, &available, 20, &mut Meter(2))
        .unwrap();
    assert_eq!(accepted.result.receipt.utilities[0].maximum_j, 20);
    assert_eq!(sequence.steps(), 2);
    assert_eq!(sequence.totals().energy.heat_into_plant_j, 40);
    assert_eq!(sequence.totals().energy.residual_j, 0);
}

#[test]
fn same_boundary_capacity_cycle_cannot_replay_an_old_decision() {
    let f = Fixture::new();
    let a = heat_rate(f.graph(), 20);
    let b = heat_rate(f.graph(), 10);
    let mut sequence = f.sequence(&a);
    let first = request(&sequence, b"derate");
    sequence
        .transition_envelopes(&a, &b, first.clone())
        .unwrap();
    let restore = request(&sequence, b"restore");
    sequence.transition_envelopes(&b, &a, restore).unwrap();
    let before = sequence.clone();
    assert!(matches!(
        sequence.transition_envelopes(&a, &b, first),
        Err(EnvelopeTransitionError::SequenceMismatch { .. })
    ));
    assert_eq!(sequence, before);
    assert_eq!(sequence.graph_digest(), a.digest());
    assert_eq!(sequence.steps(), 0);
}

#[test]
fn every_physical_envelope_kind_is_retained_in_the_transition_evidence() {
    let f = Fixture::new();
    let original = f.graph();
    let replacement = FlowsheetGraph::new(f.spec(Some(4_000_000_000)))
        .unwrap()
        .with_feed_floors(vec![FeedFloor {
            unit: id(1),
            passport: passport("floor"),
            inlets: vec![0],
            minimum_mass_fg: 1,
        }])
        .unwrap()
        .with_utility_capacities(vec![UtilityCapacity {
            passport: passport("heat-absolute"),
            kind: UtilityKind::Heating,
            units: vec![id(2), id(1)],
            maximum_j: 30,
        }])
        .unwrap()
        .with_rate_envelopes(RateEnvelopes {
            feed_capacities: vec![FeedCapacityRate {
                unit: id(1),
                maximum_mass: CapacityRate::new(3_000_000_000, 10, SimTimeNs(0)).unwrap(),
            }],
            feed_floors: vec![FeedFloorRate {
                unit: id(1),
                passport: passport("floor-rate"),
                inlets: vec![0],
                minimum_mass: CapacityRate::new(1, 10, SimTimeNs(0)).unwrap(),
            }],
            utility_capacities: vec![UtilityCapacityRate {
                passport: passport("heat-rate"),
                kind: UtilityKind::Heating,
                units: vec![id(1), id(2)],
                maximum_energy: CapacityRate::new(20, 10, SimTimeNs(0)).unwrap(),
            }],
        })
        .unwrap();
    let mut sequence = f.sequence(&original);
    let operation = request(&sequence, b"admit-explicit-envelopes");
    let receipt = sequence
        .transition_envelopes(&original, &replacement, operation)
        .unwrap();
    let evidence = receipt.after_envelopes();
    assert!(receipt.before_envelopes().feed_capacities().is_empty());
    assert_eq!(
        evidence.feed_capacities(),
        &BTreeMap::from([(id(1), 4_000_000_000), (id(2), 4_000_000_000)])
    );
    assert_eq!(evidence.feed_floors(), replacement.feed_floors());
    assert_eq!(
        evidence.utility_capacities(),
        replacement.utility_capacities()
    );
    assert_eq!(evidence.rates(), replacement.rate_envelopes());
    assert_ne!(evidence.digest(), receipt.before_envelopes().digest());
    assert_eq!(sequence.kernel_digest(), original.kernel_digest());
    f.advance(&mut sequence, &replacement, 10, &mut Meter(2))
        .unwrap();
}

#[test]
fn capacity_transition_refuses_topology_kernels_and_closure_changes_without_mutation() {
    let f = Fixture::new();
    let current = heat_rate(f.graph(), 20);
    let mut wrong_site = f.spec(None);
    wrong_site.site = UnitId::parse("capacity/OTHER-1").unwrap();
    let mut wrong_closure = f.spec(None);
    wrong_closure.closure_card = card(f.reference, "different-closure", 0)
        .unit_card()
        .clone();
    let mut rewired = f.spec(None);
    rewired.links = vec![Link {
        outlet: port(2),
        inlet: port(1),
        tear: false,
    }];
    rewired.feeds = vec![port(2)];
    rewired.products = vec![port(1)];
    let mut extra_unit = f.spec(None);
    extra_unit.units.push(UnitNode {
        id: id(3),
        spec: f.kernel.spec.clone(),
        max_feed_mass_fg: None,
    });
    extra_unit.links.push(Link {
        outlet: port(2),
        inlet: port(3),
        tear: false,
    });
    extra_unit.products = vec![port(3)];
    let mut changed_card = f.spec(None);
    changed_card.units[0].spec.card = card(f.reference, "other-model", 0);
    let mut changed_tolerance = f.spec(None);
    changed_tolerance.units[0].spec.card = card(f.reference, "heated-hold", 1);
    let cases = [
        (wrong_site, EnvelopeTransitionError::SiteChange),
        (wrong_closure, EnvelopeTransitionError::ClosureCardChange),
        (rewired, EnvelopeTransitionError::ConnectionChange),
        (extra_unit, EnvelopeTransitionError::UnitRosterChange),
        (
            changed_card,
            EnvelopeTransitionError::UnitSpecificationChange(id(1)),
        ),
        (
            changed_tolerance,
            EnvelopeTransitionError::UnitSpecificationChange(id(1)),
        ),
    ];
    for (spec, expected) in cases {
        let replacement = heat_rate(FlowsheetGraph::new(spec).unwrap(), 10);
        let mut sequence = f.sequence(&current);
        let before = sequence.clone();
        let operation = request(&sequence, b"cannot-smuggle-other-changes");
        assert_eq!(
            sequence
                .transition_envelopes(&current, &replacement, operation)
                .unwrap_err(),
            expected
        );
        assert_eq!(sequence, before);
    }
}

#[test]
fn explicit_boundary_graph_and_sequence_pins_are_required_and_decisions_bind_identity() {
    let f = Fixture::new();
    let current = heat_rate(f.graph(), 20);
    let replacement = heat_rate(f.graph(), 10);
    let original = f.sequence(&current);
    let valid = request(&original, b"decision-a");
    let mut wrong_time = valid.clone();
    wrong_time.at = SimTimeNs(1);
    let mut wrong_sequence = valid.clone();
    wrong_sequence.expected_sequence = Digest32::of("capacity-test", b"stale-sequence");
    let mut wrong_graph = valid.clone();
    wrong_graph.expected_graph = replacement.digest();
    for operation in [wrong_time, wrong_sequence, wrong_graph] {
        let mut sequence = original.clone();
        assert!(
            sequence
                .transition_envelopes(&current, &replacement, operation)
                .is_err()
        );
        assert_eq!(sequence, original);
    }
    let mut sequence = original.clone();
    assert!(matches!(
        sequence.transition_envelopes(&replacement, &current, valid.clone()),
        Err(EnvelopeTransitionError::CurrentContextMismatch(
            SequenceContextKind::Graph
        ))
    ));
    assert_eq!(sequence, original);
    assert_eq!(
        sequence
            .transition_envelopes(&current, &current, valid.clone())
            .unwrap_err(),
        EnvelopeTransitionError::NoEnvelopeChanges
    );
    assert_eq!(sequence, original);
    let a = sequence
        .transition_envelopes(&current, &replacement, valid)
        .unwrap();
    let mut other = original;
    let operation = request(&other, b"decision-b");
    let b = other
        .transition_envelopes(&current, &replacement, operation)
        .unwrap();
    assert_eq!(a.after_graph(), b.after_graph());
    assert_eq!(sequence.state(), other.state());
    assert_ne!(a.digest(), b.digest());
}
