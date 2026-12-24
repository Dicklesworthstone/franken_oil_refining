//! Independent exact answers for attribution, species masses and time windows.
use forl_emissions::*;
use forl_stream::TraceAccount;
use forl_types::{DependencyRef, SpeciesToken};
use std::collections::BTreeMap;

#[path = "bd_121/periods.rs"]
mod periods;

const CO2: ComponentIx = ComponentIx(0);
const CO: ComponentIx = ComponentIx(1);
const CH4: ComponentIx = ComponentIx(2);
const SO2: ComponentIx = ComponentIx(3);
const H2S: ComponentIx = ComponentIx(4);
const N2: ComponentIx = ComponentIx(5);
const WATER: ComponentIx = ComponentIx(6);
const OTHER: ComponentIx = ComponentIx(7);
const CO2_SECOND_STATE: ComponentIx = ComponentIx(8);
const PSEUDO: ComponentIx = ComponentIx(9);
const FG_PER_G: i128 = 1_000_000_000_000_000;

fn digest(text: &str) -> Digest32 {
    Digest32::of("emissions-test", text.as_bytes())
}

fn unit(kind: &str, n: u16) -> UnitId {
    UnitId::parse(&format!("SITE-000001/{kind}-{n}")).unwrap()
}

fn outlet(kind: &str, n: u16, port: u16) -> OutletId {
    OutletId {
        unit: unit(kind, n),
        port,
    }
}

fn air(outlet: OutletId, class: SourceClass) -> OutletRoute {
    let source = SourceRef {
        unit: outlet.unit.clone(),
        class,
        stack: None,
    };
    OutletRoute {
        outlet,
        destination: OutletDestination::Air(source),
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    flare: OutletId,
    plan: AttributionPlan,
}

impl Fixture {
    fn new() -> Self {
        let species = |token, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(token).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("synthetic").unwrap(),
        };
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: digest("layout"),
            },
            vec![
                (CO2, species("CO2", vec![(6, 1), (8, 2)])),
                (CO, species("CO", vec![(6, 1), (8, 1)])),
                (CH4, species("CH4", vec![(1, 4), (6, 1)])),
                (SO2, species("SO2", vec![(8, 2), (16, 1)])),
                (H2S, species("H2S", vec![(1, 2), (16, 1)])),
                (N2, species("N2", vec![(7, 2)])),
                (WATER, species("H2O", vec![(1, 2), (8, 1)])),
                (
                    OTHER,
                    ComponentKind::AttributedLump {
                        class: ReferenceKind::parse("uncharacterized-stack-solids").unwrap(),
                        card: DependencyRef {
                            kind: ReferenceKind::parse("synthetic").unwrap(),
                            digest: digest("solids"),
                        },
                    },
                ),
                (
                    CO2_SECOND_STATE,
                    species("CO2-other-phase", vec![(6, 1), (8, 2)]),
                ),
                (
                    PSEUDO,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("heavy-cut").unwrap(),
                        characterization: DependencyRef {
                            kind: ReferenceKind::parse("synthetic").unwrap(),
                            digest: digest("pseudo"),
                        },
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            digest("illustrative-weights"),
            &[
                (1, 1_008_000),
                (6, 12_010_000),
                (7, 14_000_000),
                (8, 16_000_000),
                (16, 32_060_000),
                (17, 35_450_000),
            ],
        )
        .unwrap();
        let flare = outlet("FLARE", 1, 0);
        let plan = AttributionPlan::new(
            digest("physical-graph"),
            [air(flare.clone(), SourceClass::Flare)],
        )
        .unwrap();
        Self {
            layout,
            weights,
            flare,
            plan,
        }
    }

    fn inventory(&self, rows: &[(ComponentIx, i64, i16)]) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            rows.iter().map(|&(component, umol, carry_nmol)| {
                (component, MaterialAmount::Species { umol, carry_nmol })
            }),
            [],
        )
        .unwrap()
    }

    fn run(&self, at: i64, inventory: StreamInventory) -> PhysicalEmissions {
        PhysicalEmissions::evaluate(
            &self.plan,
            &self.layout,
            &self.weights,
            SimTimeNs(at),
            &BTreeMap::from([(self.flare.clone(), inventory)]),
        )
        .unwrap()
    }
}

#[test]
fn mixed_co_co2_stack_44_01_not_88_02() {
    let f = Fixture::new();
    // One kmol of each molecule, not two kmol of CO2.
    let report = f.run(
        0,
        f.inventory(&[(CO2, 1_000_000_000, 0), (CO, 1_000_000_000, 0)]),
    );
    let co2 = report.total().pollutant(Pollutant::Co2).unwrap();
    let co = report.total().pollutant(Pollutant::Co).unwrap();
    assert_eq!(co2.amount_nmol(), 1_000_000_000_000);
    assert_eq!(co2.mass_fg(), 44_010 * FG_PER_G);
    assert_eq!(co2.rounded_grams(), 44_010);
    assert_eq!(co.mass_fg(), 28_010 * FG_PER_G);
    assert_eq!(report.total().elements().atoms_nmol[6], 2_000_000_000_000);
    assert_eq!(report.total().elements().atoms_nmol[8], 3_000_000_000_000);
    assert_eq!(
        report.total().unreported_elements(),
        &ElementInventory::default()
    );
    assert_eq!(report.total().mass_fg(), 72_020 * FG_PER_G);
}

#[test]
fn partial_burn_keeps_unburned_sulfur_and_unknown_solids_separate() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(
        &f.layout,
        [
            (
                SO2,
                MaterialAmount::Species {
                    umol: 980_000,
                    carry_nmol: 0,
                },
            ),
            (
                H2S,
                MaterialAmount::Species {
                    umol: 20_000,
                    carry_nmol: 0,
                },
            ),
            (
                CH4,
                MaterialAmount::Species {
                    umol: 100_000,
                    carry_nmol: 0,
                },
            ),
            (
                OTHER,
                MaterialAmount::Attributed {
                    bulk_umol: [70_000, 30_000, 12_000, 0, 0, 0, 0],
                    ash_ug: 9,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let report = f.run(0, inventory);
    let total = report.total();
    assert_eq!(
        total.pollutant(Pollutant::So2).unwrap().amount_nmol(),
        980_000_000
    );
    assert_eq!(
        total.pollutant(Pollutant::So2).unwrap().mass_fg(),
        62_778_800_000_000_000
    );
    assert_eq!(
        total.pollutant(Pollutant::H2s).unwrap().mass_fg(),
        681_520_000_000_000
    );
    assert_eq!(total.pollutant(Pollutant::Co2).unwrap().mass_fg(), 0);
    assert_eq!(total.elements().atoms_nmol[16], 1_012_000_000);
    assert_eq!(total.unreported_elements().atoms_nmol[16], 12_000_000);
    assert_eq!(total.unreported_elements().atoms_nmol[6], 70_000_000);
    assert_eq!(total.unreported_elements().ash_ug, 9);
    assert_eq!(
        total.mass_fg(),
        total.unreported_mass_fg()
            + total
                .records()
                .values()
                .map(EmissionRecord::mass_fg)
                .sum::<i128>()
    );
}

#[test]
fn carries_and_bound_trace_are_never_added_to_a_molecule_mass() {
    let f = Fixture::new();
    let inventory = StreamInventory::new(
        &f.layout,
        [(
            CH4,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: -997,
            },
        )],
        [(TraceAccount::OrganicChlorine(PSEUDO), 5)],
    )
    .unwrap();
    let report = f.run(0, inventory);
    let methane = report.total().pollutant(Pollutant::Ch4).unwrap();
    assert_eq!(methane.amount_nmol(), 3);
    assert_eq!(methane.mass_fg(), 48_126_000);
    assert_eq!(report.total().elements().atoms_nmol[17], 5);
    assert_eq!(report.total().unreported_elements().atoms_nmol[17], 5);
    assert_eq!(report.total().unreported_mass_fg(), 177_250_000);
    assert_eq!(report.total().mass_fg(), 225_376_000);
}

#[test]
fn all_defined_slots_of_a_pollutant_are_counted() {
    let f = Fixture::new();
    let report = f.run(
        0,
        f.inventory(&[(CO2, 1_000_000, 0), (CO2_SECOND_STATE, 2_000_000, 0)]),
    );
    assert_eq!(
        report
            .total()
            .pollutant(Pollutant::Co2)
            .unwrap()
            .amount_nmol(),
        3_000_000_000
    );
    assert_eq!(
        report.total().pollutant(Pollutant::Co2).unwrap().mass_fg(),
        132_030_000_000_000_000
    );
}

#[test]
fn fcc_co_boiler_and_psa_furnace_transfers_are_counted_at_the_final_stack_only() {
    let f = Fixture::new();
    let fcc = outlet("FCC", 1, 0);
    let psa = outlet("PSA", 1, 1);
    let header = outlet("HEADER", 1, 0);
    let stack = outlet("HEADER", 2, 0);
    let plan = AttributionPlan::new(
        digest("transfer-chain"),
        [
            OutletRoute {
                outlet: fcc.clone(),
                destination: OutletDestination::Internal(stack.clone()),
            },
            OutletRoute {
                outlet: psa.clone(),
                destination: OutletDestination::Internal(header.clone()),
            },
            OutletRoute {
                outlet: header,
                destination: OutletDestination::Internal(stack.clone()),
            },
            air(stack.clone(), SourceClass::StationaryCombustion),
        ],
    )
    .unwrap();
    assert_eq!(
        plan.source_for(&fcc).unwrap(),
        plan.source_for(&psa).unwrap()
    );
    assert_eq!(plan.source_for(&fcc).unwrap().unwrap().unit, stack.unit);
    let inventory = f.inventory(&[(CO2, 3_000_000, 0), (SO2, 5_000, 0)]);
    let mut outlets = BTreeMap::from([(stack.clone(), inventory.clone())]);
    let report =
        PhysicalEmissions::evaluate(&plan, &f.layout, &f.weights, SimTimeNs(0), &outlets).unwrap();
    assert_eq!(report.sources().len(), 1);
    assert_eq!(
        report.total().pollutant(Pollutant::Co2).unwrap().mass_fg(),
        132_030_000_000_000_000
    );
    // A planted caller counts upstream tail gas a second time. It must fail.
    outlets.insert(psa.clone(), inventory);
    assert_eq!(
        PhysicalEmissions::evaluate(&plan, &f.layout, &f.weights, SimTimeNs(0), &outlets),
        Err(EmissionError::UnexpectedAirOutlet(psa))
    );
}

#[test]
fn duplicate_route_cannot_send_one_outlet_to_two_stacks() {
    let source = outlet("PSA", 1, 1);
    let a = outlet("FLARE", 1, 0);
    let b = outlet("FLARE", 2, 0);
    assert_eq!(
        AttributionPlan::new(
            digest("double-count"),
            [
                OutletRoute {
                    outlet: source.clone(),
                    destination: OutletDestination::Internal(a.clone())
                },
                OutletRoute {
                    outlet: source.clone(),
                    destination: OutletDestination::Internal(b.clone())
                },
                air(a, SourceClass::Flare),
                air(b, SourceClass::Flare),
            ]
        ),
        Err(EmissionError::DuplicateOutlet(source))
    );
}

#[test]
fn cycles_missing_routes_and_mislabeled_owners_refuse() {
    let a = outlet("HEADER", 1, 0);
    let b = outlet("HEADER", 2, 0);
    assert_eq!(
        AttributionPlan::new(
            digest("missing"),
            [OutletRoute {
                outlet: a.clone(),
                destination: OutletDestination::Internal(b.clone()),
            }]
        ),
        Err(EmissionError::MissingRoute(b.clone()))
    );
    let cycle = AttributionPlan::new(
        digest("cycle"),
        [
            OutletRoute {
                outlet: a.clone(),
                destination: OutletDestination::Internal(b.clone()),
            },
            OutletRoute {
                outlet: b.clone(),
                destination: OutletDestination::Internal(a.clone()),
            },
        ],
    );
    assert_eq!(
        cycle,
        Err(EmissionError::RouteCycle(vec![a.clone(), b.clone()]))
    );
    let source = SourceRef {
        unit: b.unit,
        class: SourceClass::Flare,
        stack: None,
    };
    assert_eq!(
        AttributionPlan::new(
            digest("mismatch"),
            [OutletRoute {
                outlet: a.clone(),
                destination: OutletDestination::Air(source.clone()),
            }]
        ),
        Err(EmissionError::SourceOwnerMismatch { outlet: a, source })
    );
}

#[test]
fn one_stack_key_cannot_acquire_conflicting_owners() {
    let first = SourceRef {
        unit: unit("FLARE", 1),
        class: SourceClass::Flare,
        stack: Some(ReferenceKind::parse("SITE-000001-stack-1").unwrap()),
    };
    let second = SourceRef {
        unit: unit("FLARE", 2),
        ..first.clone()
    };
    let result = AttributionPlan::new(
        digest("stack-conflict"),
        [
            OutletRoute {
                outlet: outlet("FLARE", 1, 0),
                destination: OutletDestination::Air(first.clone()),
            },
            OutletRoute {
                outlet: outlet("FLARE", 2, 0),
                destination: OutletDestination::Air(second.clone()),
            },
        ],
    );
    assert_eq!(
        result,
        Err(EmissionError::StackOwnerConflict {
            stack: first.stack.clone().unwrap(),
            first,
            second,
        })
    );
}

#[test]
fn final_air_inputs_must_be_complete_and_exclusive() {
    let f = Fixture::new();
    assert_eq!(
        PhysicalEmissions::evaluate(
            &f.plan,
            &f.layout,
            &f.weights,
            SimTimeNs(0),
            &BTreeMap::new()
        ),
        Err(EmissionError::MissingAirOutlet(f.flare.clone()))
    );
    let product = outlet("PSA", 1, 0);
    let plan = AttributionPlan::new(
        digest("product"),
        [OutletRoute {
            outlet: product.clone(),
            destination: OutletDestination::NonAir,
        }],
    )
    .unwrap();
    assert_eq!(plan.source_for(&product).unwrap(), None);
    let empty =
        PhysicalEmissions::evaluate(&plan, &f.layout, &f.weights, SimTimeNs(0), &BTreeMap::new())
            .unwrap();
    assert_eq!(empty.total().mass_fg(), 0);
    assert_eq!(
        empty.total().pollutant(Pollutant::Co2).unwrap().mass_fg(),
        0
    );
    assert_eq!(
        PhysicalEmissions::evaluate(
            &plan,
            &f.layout,
            &f.weights,
            SimTimeNs(0),
            &BTreeMap::from([(product.clone(), f.inventory(&[(CH4, 1_000_000, 0)])),])
        ),
        Err(EmissionError::UnexpectedAirOutlet(product))
    );
}

#[test]
fn exact_window_preserves_subgram_mass_and_separates_flare_from_sru() {
    let f = Fixture::new();
    let sru = outlet("SRU", 1, 0);
    let plan = AttributionPlan::new(
        digest("two-sources"),
        [
            air(f.flare.clone(), SourceClass::Flare),
            air(sru.clone(), SourceClass::SruTailGas),
        ],
    )
    .unwrap();
    let run = |at| {
        PhysicalEmissions::evaluate(
            &plan,
            &f.layout,
            &f.weights,
            SimTimeNs(at),
            &BTreeMap::from([
                (f.flare.clone(), f.inventory(&[(SO2, 5_000, 0)])),
                (sru.clone(), f.inventory(&[(SO2, 1_000_000, 0)])),
            ]),
        )
        .unwrap()
    };
    let a = run(10);
    let b = run(11);
    let boundary = run(12);
    let prior = run(9);
    let first_source = plan.source_for(&f.flare).unwrap().unwrap();
    assert_eq!(
        a.sources()[first_source]
            .pollutant(Pollutant::So2)
            .unwrap()
            .rounded_grams(),
        0
    );
    let window =
        EmissionWindow::integrate(SimTimeNs(10), SimTimeNs(12), [&boundary, &prior, &b, &a])
            .unwrap();
    let flare = window.sources()[first_source]
        .pollutant(Pollutant::So2)
        .unwrap();
    assert_eq!(window.steps(), 2);
    assert_eq!(flare.amount_nmol(), 10_000_000);
    assert_eq!(flare.mass_fg(), 640_600_000_000_000);
    assert_eq!(flare.rounded_grams(), 1);
    let sru_source = plan.source_for(&sru).unwrap().unwrap();
    assert_eq!(
        window.sources()[sru_source]
            .pollutant(Pollutant::So2)
            .unwrap()
            .mass_fg(),
        128_120_000_000_000_000
    );
    let reverse = EmissionWindow::integrate(SimTimeNs(10), SimTimeNs(12), [&a, &b]).unwrap();
    assert_eq!(window.digest(), reverse.digest());
    let next = EmissionWindow::integrate(SimTimeNs(12), SimTimeNs(13), [&a, &boundary]).unwrap();
    assert_eq!(next.steps(), 1);
    assert_eq!(
        next.sources()[first_source]
            .pollutant(Pollutant::So2)
            .unwrap()
            .amount_nmol(),
        5_000_000
    );
}

#[test]
fn window_threshold_equality_and_one_more_micromole_stay_distinct() {
    let f = Fixture::new();
    let a = f.run(0, f.inventory(&[(SO2, 5_000, 0)]));
    let b = f.run(1, f.inventory(&[(SO2, 5_000, 0)]));
    let c = f.run(2, f.inventory(&[(SO2, 1, 0)]));
    let equality = EmissionWindow::integrate(SimTimeNs(0), SimTimeNs(2), [&a, &b, &c]).unwrap();
    let exceedance = EmissionWindow::integrate(SimTimeNs(0), SimTimeNs(3), [&a, &b, &c]).unwrap();
    let threshold_fg = 640_600_000_000_000;
    assert_eq!(
        equality
            .total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .mass_fg(),
        threshold_fg
    );
    assert_eq!(
        exceedance
            .total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .mass_fg(),
        threshold_fg + 64_060_000_000
    );
}

#[test]
fn windows_reject_duplicate_steps_and_changed_weight_or_route_context() {
    let f = Fixture::new();
    let a = f.run(0, f.inventory(&[(CO2, 1_000_000, 0)]));
    assert_eq!(
        EmissionWindow::integrate(SimTimeNs(0), SimTimeNs(2), [&a, &a]),
        Err(EmissionError::DuplicateStep(SimTimeNs(0)))
    );
    let changed = AtomicWeights::new(
        digest("illustrative-weights"),
        &[(6, 12_011_000), (8, 16_000_000)],
    )
    .unwrap();
    let b = PhysicalEmissions::evaluate(
        &f.plan,
        &f.layout,
        &changed,
        SimTimeNs(1),
        &BTreeMap::from([(f.flare.clone(), f.inventory(&[(CO2, 1_000_000, 0)]))]),
    )
    .unwrap();
    assert_eq!(
        EmissionWindow::integrate(SimTimeNs(0), SimTimeNs(2), [&a, &b]),
        Err(EmissionError::WindowContextMismatch(SimTimeNs(1)))
    );
    assert_eq!(
        EmissionWindow::integrate(SimTimeNs(2), SimTimeNs(2), [&a]),
        Err(EmissionError::InvalidWindow {
            start: SimTimeNs(2),
            end: SimTimeNs(2)
        })
    );
    let empty = EmissionWindow::integrate(SimTimeNs(3), SimTimeNs(4), [&a]).unwrap();
    assert_eq!(
        empty.total().pollutant(Pollutant::Co2).unwrap().mass_fg(),
        0
    );
}

#[test]
fn route_order_is_canonical_but_graph_inputs_and_weights_bind_receipts() {
    let f = Fixture::new();
    let upstream = outlet("PSA", 1, 1);
    let routes = [
        air(f.flare.clone(), SourceClass::Flare),
        OutletRoute {
            outlet: upstream,
            destination: OutletDestination::Internal(f.flare.clone()),
        },
    ];
    let a = AttributionPlan::new(digest("graph"), routes.clone()).unwrap();
    let b = AttributionPlan::new(digest("graph"), routes.into_iter().rev()).unwrap();
    assert_eq!(a.digest(), b.digest());
    let inventory = f.inventory(&[(CO2, 1_000_000, 0)]);
    let before = inventory.digest();
    let outlets = BTreeMap::from([(f.flare.clone(), inventory)]);
    let run = |at, weights: &AtomicWeights| {
        PhysicalEmissions::evaluate(&a, &f.layout, weights, SimTimeNs(at), &outlets).unwrap()
    };
    let first = run(0, &f.weights);
    assert_eq!(first, run(0, &f.weights));
    assert_ne!(first.digest(), run(1, &f.weights).digest());
    assert_eq!(outlets[&f.flare].digest(), before);
    let same_label_new_values = AtomicWeights::new(
        digest("illustrative-weights"),
        &[(6, 12_000_000), (8, 16_000_000)],
    )
    .unwrap();
    let other = run(0, &same_label_new_values);
    assert_ne!(first.weights_digest(), other.weights_digest());
    assert_ne!(first.digest(), other.digest());
}

#[test]
fn missing_weights_and_arithmetic_overflow_fail_without_mutating_inputs() {
    let f = Fixture::new();
    let outlets = BTreeMap::from([(f.flare.clone(), f.inventory(&[(SO2, 1_000_000, 0)]))]);
    let missing = AtomicWeights::new(digest("incomplete"), &[(8, 16_000_000)]).unwrap();
    assert_eq!(
        PhysicalEmissions::evaluate(&f.plan, &f.layout, &missing, SimTimeNs(0), &outlets),
        Err(EmissionError::Inventory {
            outlet: f.flare.clone(),
            source: InventoryError::MissingWeight(16)
        })
    );
    let huge = AtomicWeights::new(digest("overflow"), &[(6, i64::MAX), (8, i64::MAX)]).unwrap();
    let too_large = BTreeMap::from([(f.flare.clone(), f.inventory(&[(CO2, i64::MAX, 0)]))]);
    let before = too_large[&f.flare].digest();
    assert_eq!(
        PhysicalEmissions::evaluate(&f.plan, &f.layout, &huge, SimTimeNs(0), &too_large),
        Err(EmissionError::Inventory {
            outlet: f.flare.clone(),
            source: InventoryError::Overflow
        })
    );
    assert_eq!(too_large[&f.flare].digest(), before);
}

#[test]
fn rounding_is_nearest_ties_even_only_at_the_requested_aggregate() {
    let f = Fixture::new();
    // Synthetic 50 g/mol SO2 gives exact half-gram ties at 10,000 umol.
    let weights =
        AtomicWeights::new(digest("tie-weights"), &[(8, 16_000_000), (16, 18_000_000)]).unwrap();
    let run = |at, amount| {
        PhysicalEmissions::evaluate(
            &f.plan,
            &f.layout,
            &weights,
            SimTimeNs(at),
            &BTreeMap::from([(f.flare.clone(), f.inventory(&[(SO2, amount, 0)]))]),
        )
        .unwrap()
    };
    let half = run(0, 10_000);
    let three_halves = run(1, 30_000);
    assert_eq!(
        half.total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .rounded_grams(),
        0
    );
    assert_eq!(
        three_halves
            .total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .rounded_grams(),
        2
    );
    let total =
        EmissionWindow::integrate(SimTimeNs(0), SimTimeNs(2), [&half, &three_halves]).unwrap();
    assert_eq!(
        total.total().pollutant(Pollutant::So2).unwrap().mass_fg(),
        2 * FG_PER_G
    );
}

/// The µmol in this many standard cubic feet a day, at 849.5 scf/kmol (68 °F).
fn from_scf(scf: i64) -> i64 {
    scf * 10_000_000_000 / 8_495
}

/// Tonnes of one pollutant in all the air of a report. One tonne is 1e21 fg.
fn tonnes(report: &PhysicalEmissions, pollutant: Pollutant) -> f64 {
    report.total().pollutant(pollutant).unwrap().mass_fg() as f64 / 1e21
}

#[test]
fn a_day_of_fuel_gas_with_100_ppm_of_hydrogen_sulfide_gives_151_kilograms_of_so2() {
    let f = Fixture::new();
    // Of 20 million scf 2000 are H2S: 2000 / 849.5 = 2.354 kmol, and every molecule burns to one of SO2.
    let burned = from_scf(20_000_000 / 10_000);
    let report = f.run(0, f.inventory(&[(SO2, burned, 0)]));
    let record = report.total().pollutant(Pollutant::So2).unwrap();
    assert_eq!(
        format!("{:.3}", record.amount_nmol() as f64 / 1e12),
        "2.354"
    );
    // 2.354 * 64.06.
    let kilograms = 1_000.0 * tonnes(&report, Pollutant::So2);
    assert_eq!(format!("{kilograms:.0}"), "151");
}

#[test]
fn a_day_of_flared_gas_gives_50_8_tonnes_of_co2_and_0_30_tonnes_of_methane() {
    let f = Fixture::new();
    // A million scf of 80 % CH4, 10 % C2H6 and 10 % H2 are 1177.2 kmol with 0.8 + 2 * 0.1 = 1 carbon atom a molecule.
    let gas = from_scf(1_000_000);
    assert_eq!(format!("{:.1}", gas as f64 / 1e9), "1177.2");
    // 98 % of the carbon leaves as CO2, and 2 % of the methane as methane.
    let burned = gas / 100 * 98;
    let slip = gas / 1_000 * 16;
    let report = f.run(0, f.inventory(&[(CO2, burned, 0), (CH4, slip, 0)]));
    // 0.98 * 1177.2 * 44.01 / 1000 and 0.02 * 0.8 * 1177.2 * 16.04 / 1000.
    assert_eq!(format!("{:.1}", tonnes(&report, Pollutant::Co2)), "50.8");
    assert_eq!(format!("{:.2}", tonnes(&report, Pollutant::Ch4)), "0.30");
}
