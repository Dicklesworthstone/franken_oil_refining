//! Actual L0 cracking/saturation followed by separately characterized routing.
//!
//! Two modes change the competing, admitted reaction extents. Hydrogen is a
//! physical inlet and its exact molecular consumption changes product H/C.
//! Every final product, carry, trace and joule remains on the plant boundary.
//! All stoichiometric proxies, response coefficients, recoveries and caloric
//! data are synthetic. This is a decision-only L0 development composition,
//! not calibrated hydrocracking, equilibrium separation or rung admission.
//!
//! numbers: invented
#[path = "l0_conversion/material.rs"]
mod material;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::{CaloricError, CaloricPhase};
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode, UtilityCapacity, UtilityKind,
};
use forl_unitops::cdu::{CutCard, CutError, Draw, FeedAccount};
use forl_unitops::l0::L0ConversionProducts;
pub use material::{
    DISTILLATE, H2, HEAVY, HYDROGEN_CARRY_NMOL, Materials, N2, NAPHTHA, NITROGEN_CARRY_NMOL,
    NITROGEN_UMOL, PRESSURE_PA, TEMPERATURE_K,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Naphtha,
    Distillate,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Naphtha => "naphtha",
            Self::Distillate => "distillate",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub mode: Mode,
    /// Characterized delta-base input, admitted only on [0, 1].
    pub severity: f64,
    pub hydrogen_umol: i64,
    pub feed_equivalents_umol: i64,
    pub available_heat_j: i128,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            mode: Mode::Naphtha,
            severity: 0.0,
            hydrogen_umol: 2_500_000,
            feed_equivalents_umol: 1_000_000,
            available_heat_j: 300_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidOperation,
    Overflow,
    Reactor(L0KernelError),
    Routing(CutError),
    Caloric(CaloricError),
    Network(NetworkKernelError),
    Reference(EnergyReferenceMismatch),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::Overflow => Some(102),
            Self::Reactor(error) => error.refusal_code(),
            Self::Routing(_) => None,
            Self::Caloric(error) => error.refusal_code(),
            Self::Network(error) => error.refusal_code(),
            Self::Reference(_) => Some(924),
        }
    }
}

fn routing_error(error: CutError) -> ExampleError {
    match error {
        CutError::Split(error) => ExampleError::Network(NetworkKernelError::Split(error)),
        CutError::Inventory(error) => ExampleError::Network(NetworkKernelError::Inventory(error)),
        other => ExampleError::Routing(other),
    }
}

#[derive(Debug)]
pub struct CaseResult {
    pub flowsheet: FlowsheetResult,
    pub conversion: L0ConversionProducts,
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("l0-conversion/{kind}-1")).unwrap()
}

pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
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

fn failure(unit: &str, source: ExampleError) -> RunError<ExampleError> {
    RunError::Kernel {
        unit: id(unit),
        source,
    }
}

pub fn run_case(case: Case) -> Result<CaseResult, RunError<ExampleError>> {
    if !(0..=10_000_000).contains(&case.hydrogen_umol)
        || !(0..=10_000_000).contains(&case.feed_equivalents_umol)
        || case.available_heat_j < 0
    {
        return Err(failure("HCU", ExampleError::InvalidOperation));
    }
    let m = Materials::new();
    let source = m.card("card:hcu:l0:synthetic-conversion@0.1.0");
    let reactor = L0VectorKernel::new(
        &m.layout,
        source.clone(),
        m.reactor(source.unit_card().clone()),
        &m.weights,
        &m.caloric,
        2,
        L0PhaseAssignment {
            vapor_components: vec![H2, N2],
            vapor_traces: vec![],
        },
        L0Operation {
            mode: case.mode.name().to_owned(),
            attributes: BTreeMap::from([("severity".to_owned(), case.severity)]),
            temperature_k: TEMPERATURE_K,
            pressure_pa: PRESSURE_PA,
            heat_duty_j: [-10_000_000, 10_000_000],
        },
    )
    .map_err(|e| failure("HCU", ExampleError::Reactor(e)))?;
    let inputs = [
        m.inlet(m.oil(case.feed_equivalents_umol), CaloricPhase::Liquid),
        m.inlet(m.gas(case.hydrogen_umol), CaloricPhase::Vapor),
    ];
    // A pure report from the exact same pinned kernel and inputs. The graph
    // separately evaluates and audits the physical step before it is returned.
    let conversion = reactor
        .evaluate_with_report(&m.layout, &inputs, &[])
        .map_err(|e| failure("HCU", ExampleError::Reactor(e)))?
        .products;
    let reactor = MapError::new(reactor, ExampleError::Reactor);

    // These supplied recoveries route already-created products; they do not
    // turn the original feed into products or change any molecular account.
    let routes = [
        (FeedAccount::Component(H2), Draw::OffGas.exclusive()),
        (FeedAccount::Component(N2), Draw::OffGas.exclusive()),
        (
            FeedAccount::Component(HEAVY),
            Draw::AtmosphericResidue.exclusive(),
        ),
        (FeedAccount::Component(NAPHTHA), Draw::Naphtha.exclusive()),
        (FeedAccount::Component(DISTILLATE), Draw::Diesel.exclusive()),
        (
            FeedAccount::FreeTrace(TraceAccount::SodiumChloride),
            Draw::AtmosphericResidue.exclusive(),
        ),
        (
            FeedAccount::FreeTrace(TraceAccount::Mercury),
            Draw::AtmosphericResidue.exclusive(),
        ),
    ];
    let cut = CutCard::new(&m.layout, routes).map_err(|e| failure("CUT", routing_error(e)))?;
    let mut binding = Encoder::new();
    binding.field(m.layout.digest().as_bytes());
    binding.field(m.weights.digest().as_bytes());
    binding.field(&m.caloric.identity_bytes());
    binding.field(&TEMPERATURE_K.to_bits().to_le_bytes());
    binding.field(&PRESSURE_PA.to_bits().to_le_bytes());
    for (account, weights) in routes {
        match account {
            FeedAccount::Component(component) => {
                binding.field(&[0]);
                binding.field(&component.0.to_le_bytes());
            }
            FeedAccount::FreeTrace(trace) => {
                binding.field(&[1]);
                // Canonical trace-key encoding, solely for card configuration.
                let marker = StreamInventory::new(&m.layout, [], [(trace, 1)]).unwrap();
                binding.field(marker.digest().as_bytes());
            }
        }
        for weight in weights {
            binding.field(&weight.to_le_bytes());
        }
    }
    let separator_card = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:separator:l0:synthetic-conversion@0.1.0").unwrap(),
            digest: Digest32::of("forl.l0-conversion.product-routing", &binding.into_bytes()),
        },
        m.reference,
        0,
    )
    .unwrap();
    let separator = FnKernel::new(
        KernelSpec {
            card: separator_card,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 7,
            holdup_count: 0,
            sink_count: 0,
        },
        |layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup]| {
            if inputs.len() != 1 || !opening.is_empty() {
                return Err(ExampleError::InvalidOperation);
            }
            let cuts = cut
                .run(layout, &inputs[0].inventory)
                .map_err(routing_error)?;
            let mut output = KernelOutput::transfer(Vec::with_capacity(7));
            output.apportionment_receipts = cuts.receipts;
            let mut outlet_j = 0i128;
            for (index, inventory) in cuts.streams.into_iter().enumerate() {
                let phase = if index == Draw::OffGas as usize {
                    CaloricPhase::Vapor
                } else {
                    CaloricPhase::Liquid
                };
                let enthalpy = m
                    .caloric
                    .evaluate(
                        layout,
                        &inventory,
                        &m.weights,
                        TEMPERATURE_K,
                        PRESSURE_PA,
                        phase,
                    )
                    .map_err(ExampleError::Caloric)?
                    .enthalpy;
                outlet_j += i128::from(
                    enthalpy
                        .flow_enthalpy_on(m.reference)
                        .map_err(ExampleError::Reference)?,
                );
                output.outlets.push(ProcessStream {
                    inventory,
                    enthalpy,
                });
            }
            let inlet_j = i128::from(
                inputs[0]
                    .flow_enthalpy_on(m.reference)
                    .map_err(ExampleError::Reference)?,
            );
            // Isothermal routing uses actual stream enthalpies. A changed
            // integer energy partition remains an explicit signed duty.
            output.heat_into_unit_j =
                i64::try_from(outlet_j - inlet_j).map_err(|_| ExampleError::Overflow)?;
            Ok(output)
        },
    )
    .map_err(|e| failure("CUT", ExampleError::Network(e)))?;
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::from([
        (id("HCU"), &reactor as &dyn UnitKernel<Error = ExampleError>),
        (
            id("CUT"),
            &separator as &dyn UnitKernel<Error = ExampleError>,
        ),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .card("card:site:l0:synthetic-conversion@0.1.0")
            .unit_card()
            .clone(),
        units: kernels
            .iter()
            .map(|(id, kernel)| UnitNode {
                id: id.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links: vec![Link {
            outlet: port("HCU", 0),
            inlet: port("CUT", 0),
            tear: false,
        }],
        feeds: vec![port("HCU", 0), port("HCU", 1)],
        products: (0..7).map(|index| port("CUT", index)).collect(),
    })
    .unwrap()
    .with_utility_capacities(vec![UtilityCapacity {
        passport: PassportId::parse("PP-SITE-000001-HCU-1-heat").unwrap(),
        kind: UtilityKind::Heating,
        units: vec![id("HCU"), id("CUT")],
        maximum_j: case.available_heat_j,
    }])
    .unwrap();
    let feeds = BTreeMap::from([
        (port("HCU", 0), inputs[0].clone()),
        (port("HCU", 1), inputs[1].clone()),
    ]);
    let mut meter = Meter(2);
    let flowsheet = graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &m.layout,
            weights: &m.weights,
            feeds: &feeds,
            max_passes: 1,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        &FlowsheetState::default(),
        &kernels,
    )?;
    Ok(CaseResult {
        flowsheet,
        conversion,
    })
}

pub fn species_nmol(inventory: &StreamInventory, component: ComponentIx) -> i128 {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("a defined species was requested"),
    }
}

fn main() -> Result<(), String> {
    println!("lane=synthetic gate_eligible=false");
    let mut case = Case::default();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 5 {
        return Err("expected naphtha|distillate severity hydrogen_umol heating_capacity_j [feed_equivalents_umol]".into());
    }
    if let Some(value) = args.first() {
        case.mode = match value.as_str() {
            "naphtha" => Mode::Naphtha,
            "distillate" => Mode::Distillate,
            _ => return Err("mode must be naphtha or distillate".into()),
        };
    }
    if let Some(value) = args.get(1) {
        case.severity = value.parse::<f64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.get(2) {
        case.hydrogen_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.get(3) {
        case.available_heat_j = value.parse::<i128>().map_err(|e| e.to_string())?;
    }
    if let Some(value) = args.get(4) {
        case.feed_equivalents_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    let result = run_case(case).map_err(|error| {
        format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code),
        )
    })?;
    let m = Materials::new();
    println!("rung=L0 credit=decision_only");
    println!("mode={},severity={}", case.mode.name(), case.severity);
    println!("product,mass_fg");
    for (name, draw) in [
        ("gas", Draw::OffGas),
        ("naphtha", Draw::Naphtha),
        ("distillate", Draw::Diesel),
        ("unconverted", Draw::AtmosphericResidue),
    ] {
        let inventory = &result.flowsheet.products[&port("CUT", draw as usize)].inventory;
        println!(
            "{name},{}",
            m.weights
                .mass_fg(
                    &inventory
                        .elements(&m.layout)
                        .map_err(|e| format!("{e:?}"))?
                )
                .map_err(|e| format!("{e:?}"))?
        );
    }
    let residual_h2 = species_nmol(
        &result.flowsheet.products[&port("CUT", Draw::OffGas as usize)].inventory,
        H2,
    );
    let supplied_h2 = species_nmol(&m.gas(case.hydrogen_umol), H2);
    eprintln!(
        "hydrogen_consumed_nmol={} shared_heat_j={} plant_energy_residual_j={} receipt={:?}",
        supplied_h2 - residual_h2,
        result.flowsheet.receipt.utilities[0].used_j,
        result.flowsheet.receipt.energy.residual_j,
        result.flowsheet.receipt.digest()
    );
    Ok(())
}
