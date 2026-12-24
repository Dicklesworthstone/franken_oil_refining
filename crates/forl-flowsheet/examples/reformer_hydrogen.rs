//! Endogenous reformer hydrogen feeding a constrained HDS consumer.
//!
//! Each interval charges actual naphtha and sour oil, retaining catalyst coke
//! and its internal energy between intervals. The reformer's gas is the sole
//! hydrogen source: changing supplied RON severity can raise product sulfur.
//! All chemistry, response surfaces, kinetics and calorics are synthetic.
//! This fixture has an explicit empty recycle-gas inlet; it does not impose an
//! industrial H2/hydrocarbon circulation requirement or model regeneration.
//!
//! numbers: invented
#[path = "reformer_hydrogen/material.rs"]
pub mod material;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::hydrogen::{HydrogenHeaderKernel, HydrogenHeaderKernelError};
use forl_flowsheet::network::hydrotreater::HydrotreaterKernelError;
use forl_flowsheet::network::reformer::{ReformerKernel, ReformerKernelError};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    AdvanceError, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Link, Port,
    RunError, SequenceStep, StepContext, UnitNode, UtilityCapacity, UtilityKind,
};
use forl_unitops::hydrogen_header::{
    HydrogenConsumer, HydrogenHeaderCard, HydrogenHeaderSpecification, HydrogenPurity,
    HydrogenSource,
};
use forl_unitops::reformer::ReformerReport;
use material::Materials;
pub use material::{A, BUTANE, COKE, H2, H2S, N, N2, OIL, P, PRESSURE_PA, PROPANE};
use std::collections::{BTreeMap, BTreeSet};

pub const INTERVAL_NS: i64 = 3_600_000_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub ron_target: f64,
    /// Shared positive reactor heat, integrated over each explicit interval.
    pub available_heat_j: i128,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            ron_target: 100.0,
            available_heat_j: 2_000_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidOperation,
    Reformer(ReformerKernelError),
    Header(HydrogenHeaderKernelError),
    Hydrotreater(HydrotreaterKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::Reformer(error) => error.refusal_code(),
            Self::Header(error) => error.refusal_code(),
            Self::Hydrotreater(error) => error.refusal_code(),
        }
    }
}

#[derive(Debug)]
pub struct IntervalResult {
    pub step: SequenceStep,
    /// Pure diagnostic evaluation of the same inputs and opening coke. The
    /// report is returned only after the graph independently audits the step.
    pub reformer: ReformerReport,
}

#[derive(Debug)]
pub struct CaseResult {
    pub sequence: FlowsheetSequence,
    pub intervals: Vec<IntervalResult>,
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("reformer/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}

fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-REF-1-{name}")).unwrap()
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

/// Construct one pinned graph and its exact interval feeds. Header outlets are
/// consumer, surplus and unused source. Every unused molecule remains on an
/// explicit product; rated capacity and a consumer request create no hydrogen.
pub fn with_prepared_case<R>(
    case: Case,
    execute: impl FnOnce(
        &Materials,
        &FlowsheetGraph,
        &BTreeMap<Port, ProcessStream>,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        &ReformerKernel<'_>,
        FlowsheetState,
    ) -> R,
) -> Result<R, RunError<ExampleError>> {
    if !case.ron_target.is_finite()
        || !(95.0..=105.0).contains(&case.ron_target)
        || case.available_heat_j < 0
    {
        return Err(RunError::Kernel {
            unit: id("REF"),
            source: ExampleError::InvalidOperation,
        });
    }
    let m = Materials::new();
    let reformer = MapError::new(m.reformer(case.ron_target), ExampleError::Reformer);
    let hydrotreater = MapError::new(m.hydrotreater(), ExampleError::Hydrotreater);
    let header_card = HydrogenHeaderCard::new(
        &m.layout,
        HydrogenHeaderSpecification {
            hydrogen: H2,
            admitted_species: BTreeSet::from([H2, N2]),
            pressure_pa: PRESSURE_PA,
            split_denominator: 1_000_000,
            availability_passport: passport("hydrogen-available"),
            sources: vec![HydrogenSource {
                unit: id("REF"),
                maximum_hydrogen_nmol: 4_000_000_000,
                pressure_pa: PRESSURE_PA,
                capacity_passport: passport("hydrogen-capacity"),
                pressure_passport: passport("hydrogen-pressure"),
            }],
            consumers: vec![HydrogenConsumer {
                unit: id("HT"),
                minimum_purity: HydrogenPurity {
                    numerator: 99,
                    denominator: 100,
                },
                minimum_pressure_pa: PRESSURE_PA,
                purity_passport: passport("hds-purity"),
                pressure_passport: passport("hds-pressure"),
            }],
        },
    )
    .unwrap();
    let header = MapError::new(
        HydrogenHeaderKernel::new(
            &m.layout,
            m.energy_card("card:header:l1:reformer-hydrogen@0.1.0"),
            header_card,
            vec![2_000_000_000],
        )
        .unwrap(),
        ExampleError::Header,
    );
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (
            id("REF"),
            &reformer as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("HEADER"),
            &header as &dyn UnitKernel<Error = ExampleError>,
        ),
        (
            id("HT"),
            &hydrotreater as &dyn UnitKernel<Error = ExampleError>,
        ),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .energy_card("card:header:l0:reformer-site@0.1.0")
            .unit_card()
            .clone(),
        units: kernels
            .iter()
            .map(|(unit, kernel)| UnitNode {
                id: unit.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links: vec![
            Link {
                outlet: port("REF", 1),
                inlet: port("HEADER", 0),
                tear: false,
            },
            Link {
                outlet: port("HEADER", 0),
                inlet: port("HT", 1),
                tear: false,
            },
        ],
        feeds: vec![port("REF", 0), port("REF", 1), port("HT", 0)],
        products: vec![
            port("REF", 0),
            port("REF", 2),
            port("HEADER", 1),
            port("HEADER", 2),
            port("HT", 0),
        ],
    })
    .unwrap()
    .with_utility_capacities(vec![UtilityCapacity {
        passport: passport("reactor-heat"),
        kind: UtilityKind::Heating,
        units: vec![id("REF"), id("HT")],
        maximum_j: case.available_heat_j,
    }])
    .unwrap();
    let feeds = BTreeMap::from([
        (
            port("REF", 0),
            m.inlet(m.naphtha(), 300.0, CaloricPhase::Liquid),
        ),
        (
            port("REF", 1),
            m.inlet(material::empty(&m.layout), 300.0, CaloricPhase::Vapor),
        ),
        (port("HT", 0), m.inlet(m.oil(), 300.0, CaloricPhase::Liquid)),
    ]);
    let initial = FlowsheetState {
        holdups: BTreeMap::from([(
            id("REF"),
            vec![m.coke_state(material::empty(&m.layout), 300.0)],
        )]),
        ..FlowsheetState::default()
    };
    Ok(execute(
        &m,
        &graph,
        &feeds,
        &kernels,
        reformer.inner(),
        initial,
    ))
}

pub fn advance_interval(
    sequence: &mut FlowsheetSequence,
    graph: &FlowsheetGraph,
    m: &Materials,
    feeds: &BTreeMap<Port, ProcessStream>,
    kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
    end: SimTimeNs,
) -> Result<SequenceStep, AdvanceError<ExampleError>> {
    let start = sequence.end();
    let mut meter = Meter(3);
    sequence.advance(
        graph,
        end,
        StepContext {
            step: start,
            layout: &m.layout,
            weights: &m.weights,
            feeds,
            max_passes: 1,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        kernels,
    )
}

pub fn run_case(case: Case, intervals: u32) -> Result<CaseResult, AdvanceError<ExampleError>> {
    if !(1..=3).contains(&intervals) {
        return Err(AdvanceError::Run(RunError::Kernel {
            unit: id("REF"),
            source: ExampleError::InvalidOperation,
        }));
    }
    with_prepared_case(case, |m, graph, feeds, kernels, reformer, initial| {
        let mut sequence =
            FlowsheetSequence::new(graph, &m.layout, &m.weights, SimTimeNs(0), initial, 0)
                .map_err(AdvanceError::Sequence)?;
        let mut accepted = Vec::new();
        for index in 0..intervals {
            let diagnostic = reformer
                .evaluate_with_report(
                    &m.layout,
                    &[
                        feeds[&port("REF", 0)].clone(),
                        feeds[&port("REF", 1)].clone(),
                    ],
                    &sequence.state().holdups[&id("REF")],
                )
                .map_err(|source| {
                    AdvanceError::Run(RunError::Kernel {
                        unit: id("REF"),
                        source: ExampleError::Reformer(source),
                    })
                })?;
            let step = advance_interval(
                &mut sequence,
                graph,
                m,
                feeds,
                kernels,
                SimTimeNs(i64::from(index + 1) * INTERVAL_NS),
            )?;
            debug_assert_eq!(diagnostic.output, step.result.units[&id("REF")]);
            accepted.push(IntervalResult {
                step,
                reformer: diagnostic.products.report,
            });
        }
        Ok(CaseResult {
            sequence,
            intervals: accepted,
        })
    })
    .map_err(AdvanceError::Run)?
}

pub fn oil_sulfur_umol(result: &SequenceStep) -> i64 {
    material::component_atoms(&result.result.products[&port("HT", 0)].inventory, OIL)[2]
}

fn main() -> Result<(), String> {
    println!("lane=synthetic gate_eligible=false");
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 3 {
        return Err("expected ron_target shared_heat_j intervals".into());
    }
    let mut case = Case::default();
    let mut intervals = 2;
    if let Some(value) = args.first() {
        case.ron_target = value.parse::<f64>().map_err(|error| error.to_string())?;
    }
    if let Some(value) = args.get(1) {
        case.available_heat_j = value.parse::<i128>().map_err(|error| error.to_string())?;
    }
    if let Some(value) = args.get(2) {
        intervals = value.parse::<u32>().map_err(|error| error.to_string())?;
    }
    let result = run_case(case, intervals).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code),
        )
    })?;
    println!("circulation_constraint=not_modeled");
    println!(
        "interval,ron,net_H2_umol,H2_delivered_nmol,sulfur_remaining_umol,coke_fg,activity,WAIT_K,reformer_heat_J,shared_heat_J"
    );
    for (index, interval) in result.intervals.iter().enumerate() {
        let flow = &interval.step.result;
        println!(
            "{},{},{},{},{},{},{:.9},{:.6},{},{}",
            index + 1,
            interval.reformer.ron_target,
            interval.reformer.net_hydrogen_umol,
            material::species_nmol(&flow.units[&id("HEADER")].outlets[0].inventory, H2),
            oil_sulfur_umol(&interval.step),
            interval.reformer.closing_coke_mass_fg,
            interval.reformer.closing_activity,
            interval.reformer.closing_wait_k,
            flow.units[&id("REF")].heat_into_unit_j,
            flow.receipt.utilities[0].used_j,
        );
    }
    eprintln!(
        "accepted_intervals={} plant_energy_residual_J={} history={:?}",
        result.sequence.steps(),
        result.sequence.totals().energy.residual_j,
        result.sequence.digest()
    );
    Ok(())
}
