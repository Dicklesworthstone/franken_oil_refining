//! Where the time of a settled hour goes. The time of each unit is taken inside the hour itself. For the other causes the same work is done once
//! more on the same stocks, through the functions that the world calls, and it must give the same result.
use super::scaling::native::{ExampleError, HOUR_NS, Kernel, Materials, Meter, StandingPlant, charge_heat, feed_spec, tank};
use super::scaling::{hour, hourly_draw};
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_flowsheet::network::{
    ComponentLayout, Digest32, FlowEnthalpyPort, KernelEvaluation, KernelOutput, KernelSpec, MolecularModel, ProcessHoldup, ProcessStream,
    SimTimeNs, StoredEnergyPort, StreamInventory, UnitId, UnitKernel,
};
use forl_flowsheet::{FlowsheetGraph, Port, StepContext};
use forl_flowsheet::settlement::{IntegerApportioner, InventoryBoundary, PlantEnergyBudget};
use forl_tankage::{ReceiptInput, ReferenceKind, TankContents};
use forl_world::OperationalState;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// A kernel under a stopwatch. `delay` makes it slower than it is, to see that the stopwatch works.
struct Watched<'a> {
    kernel: Kernel<'a>,
    spent_ns: Arc<AtomicU64>,
    delay: Duration,
}

impl Watched<'_> {
    fn time<T>(&self, work: impl FnOnce(&Kernel<'_>) -> T) -> T {
        let start = Instant::now();
        let result = work(&self.kernel);
        let done = start.elapsed() + self.delay;
        while start.elapsed() < done {
            std::hint::spin_loop();
        }
        self.spent_ns.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
        result
    }
}

impl UnitKernel for Watched<'_> {
    type Error = ExampleError;

    fn spec(&self) -> &KernelSpec {
        self.kernel.spec()
    }

    fn next_interval_boundary(&self, after: SimTimeNs) -> Option<SimTimeNs> {
        self.kernel.next_interval_boundary(after)
    }

    fn evaluate(&self, layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup]) -> Result<KernelOutput, ExampleError> {
        self.time(|kernel| kernel.evaluate(layout, inputs, opening))
    }

    fn evaluate_interval(
        &self, start: SimTimeNs, end: SimTimeNs, layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, ExampleError> {
        self.time(|kernel| kernel.evaluate_interval(start, end, layout, inputs, opening))
    }

    fn evaluate_with_utilities(
        &self, layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, ExampleError> {
        self.time(|kernel| kernel.evaluate_with_utilities(layout, inputs, opening))
    }

    fn evaluate_interval_with_utilities(
        &self, start: SimTimeNs, end: SimTimeNs, layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, ExampleError> {
        self.time(|kernel| kernel.evaluate_interval_with_utilities(start, end, layout, inputs, opening))
    }

    fn molecular_model<'k>(&'k self, output: &'k KernelOutput) -> MolecularModel<'k> {
        self.kernel.molecular_model(output)
    }
}

/// One hour, in microseconds.
pub struct Causes {
    pub whole: f64,
    pub parts: BTreeMap<String, f64>,
}

/// A plant whose units have stopwatches.
pub struct WatchedPlant<'a> {
    plant: StandingPlant<'a>,
    clocks: BTreeMap<UnitId, Arc<AtomicU64>>,
}

impl<'a> WatchedPlant<'a> {
    /// The unit named in `slow`, if any, takes that much longer each time.
    pub fn new(plant: &StandingPlant<'a>, slow: Option<(&str, Duration)>) -> Self {
        let mut clocks = BTreeMap::new();
        let plant = plant.wrapping(|id, kernel| {
            let spent_ns = Arc::new(AtomicU64::new(0));
            clocks.insert(id.clone(), Arc::clone(&spent_ns));
            let delay = slow.filter(|(name, _)| id.as_str().ends_with(name)).map_or(Duration::ZERO, |(_, delay)| delay);
            Box::new(Watched { kernel, spent_ns, delay })
        });
        Self { plant, clocks }
    }

    fn spent(&self) -> BTreeMap<String, f64> {
        let name = |id: &UnitId| format!("unit {}", id.as_str().rsplit('/').next().unwrap());
        self.clocks.iter().map(|(id, clock)| (name(id), clock.swap(0, Relaxed) as f64 / 1e3)).collect()
    }

    /// Settle the next hour, then do its parts again one by one.
    pub fn hour(&self, state: &mut OperationalState<'a>) -> Causes {
        let plant = &self.plant;
        let m = plant.materials();
        let (start, end) = (state.now(), SimTimeNs(state.now().0 + HOUR_NS));
        let before = state.clone();
        self.spent();
        let (whole, settled) = timed(|| hour(state, plant).unwrap());
        let mut parts = self.spent();

        let (us, (mut farm, charges)) = timed(|| {
            let mut farm = before.farm().clone();
            let draw = |charge: &forl_world::ChargeReceipt| {
                if charge.tank == tank(1) {
                    farm.withdraw_covered(&charge.tank, start, hourly_draw(), feed_spec(), &IntegerApportioner).unwrap()
                } else {
                    farm.withdraw(&charge.tank, start, hourly_draw(), &IntegerApportioner).unwrap()
                }
            };
            let charges: Vec<_> = settled.charges.iter().map(draw).collect();
            (farm, charges)
        });
        parts.insert("draws from tanks".into(), us);

        let (us, feeds) = timed(|| {
            let feed = |(charge, drawn): (&forl_world::ChargeReceipt, &forl_tankage::Withdrawal<_>)| {
                let inventory = drawn.contents.inventory().clone();
                let enthalpy = charge_heat(m, &charge.feed, &inventory).unwrap();
                (charge.feed.clone(), ProcessStream { inventory, enthalpy })
            };
            settled.charges.iter().zip(&charges).map(feed).collect()
        });
        parts.insert("heat of the charges".into(), us);

        let (process, step) = {
            let mut process = before.process_sequence().clone();
            let step = plant.with(|graph, kernels| {
                let context = StepContext {
                    step: start,
                    layout: &m.layout,
                    weights: &m.weights,
                    feeds: &feeds,
                    max_passes: 1,
                    meter: &mut Meter(plant.controls().budget),
                    energy_budget: PlantEnergyBudget { max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0 },
                };
                Ok(process.advance(graph, end, context, kernels).unwrap())
            });
            (process, step.unwrap())
        };
        self.spent();
        // The flowsheet's own work, one part after the other. What is left of its time has no name and is not counted.
        let units = &step.result.units;
        let (us, ()) = timed(|| {
            for receipt in units.values().flat_map(|unit| &unit.apportionment_receipts) {
                black_box(receipt.digest());
            }
        });
        parts.insert("receipts of the units' splits".into(), us);
        // A stream keeps its digest once it has been asked for, so copies without one are timed.
        let copies: Vec<_> = streams(units)
            .map(|stream| {
                let traces = stream.traces().iter().map(|(&account, &amount)| (account, amount));
                StreamInventory::new(&m.layout, stream.rows().iter().map(|(&ix, &row)| (ix, row)), traces).unwrap()
            })
            .collect();
        let (us, again) = timed(|| copies.iter().map(StreamInventory::digest).collect::<Vec<_>>());
        assert!(streams(units).map(StreamInventory::digest).eq(again), "a copy of a stream has another digest");
        parts.insert("digests of the units' streams".into(), us);
        let (us, ()) = timed(|| {
            for stream in streams(units) {
                black_box(stream.elements(&m.layout).unwrap());
            }
        });
        parts.insert("elements of the units' streams".into(), us);
        let receipt = &step.result.receipt;
        let (us, audited) = timed(|| {
            plant.with(|graph, kernels| {
                let audit = |id| audit_unit(graph, kernels[id], id, start, m, &feeds, &before, units);
                Ok(graph.units().keys().map(audit).collect())
            })
        });
        let audited: Vec<Digest32> = audited.unwrap();
        assert!(receipt.units.values().map(|unit| unit.digest()).eq(audited), "the audits of the units, done again");
        parts.insert("audits of the units".into(), us);
        let (us, closed) = timed(|| {
            let stocks = |holdups: &mut dyn Iterator<Item = &ProcessHoldup>| holdups.map(|holdup| holdup.inventory.clone()).collect::<Vec<_>>();
            let opening = stocks(&mut before.process().holdups.values().flatten());
            let closing = stocks(&mut units.values().flat_map(|unit| &unit.closing_holdup));
            let flows = |streams: &mut dyn Iterator<Item = &ProcessStream>| streams.map(|stream| stream.inventory.clone()).collect::<Vec<_>>();
            let (inflows, outflows) = (flows(&mut feeds.values()), flows(&mut step.result.products.values()));
            let sinks = flows(&mut units.values().flat_map(|unit| &unit.sinks));
            let boundary = InventoryBoundary { opening: &opening, closing: &closing, inflows: &inflows, outflows: &outflows, sinks: &sinks };
            plant.with(|graph, _| Ok(graph.audit_inventory_boundary(start, &m.layout, &m.weights, &boundary).unwrap())).unwrap()
        });
        assert_eq!(closed.digest, receipt.material.digest, "the balance of the process, done again");
        parts.insert("balance of the process".into(), us);

        let (us, movements) = timed(|| {
            let mut movements = Vec::new();
            for rundown in &settled.rundowns {
                let input = |(n, product)| ReceiptInput {
                    id: ReferenceKind::parse(&format!("rundown-{n}")).unwrap(),
                    segregation: farm.tank(&rundown.tank).unwrap().spec().segregation.clone(),
                    contents: TankContents::plain(settled.flowsheet.products[product].inventory.clone()),
                };
                let inputs = rundown.products.iter().enumerate().map(input).collect();
                movements.push(farm.receive(&rundown.tank, end, inputs).unwrap());
            }
            movements
        });
        parts.insert("receipts into tanks".into(), us);

        let (us, boundary) = timed(|| {
            let held = |state: &OperationalState<'_>| {
                let tanks = state.farm().tanks().values().map(|tank| tank.inventory().clone());
                tanks.chain(state.process().holdups.values().flatten().map(|holdup| holdup.inventory.clone())).collect::<Vec<_>>()
            };
            let (opening, closing) = (held(&before), held(state));
            let outflows: Vec<_> = settled.exports.values().map(|stream| stream.inventory.clone()).collect();
            let sinks: Vec<_> = settled.flowsheet.units.values().flat_map(|unit| &unit.sinks).map(|stream| stream.inventory.clone()).collect();
            let boundary = InventoryBoundary { opening: &opening, closing: &closing, inflows: &[], outflows: &outflows, sinks: &sinks };
            plant.with(|graph, _| Ok(graph.audit_inventory_boundary(end, &m.layout, &m.weights, &boundary).unwrap())).unwrap()
        });
        assert_eq!(boundary.digest, settled.boundary.digest, "the balance of the site, done again");
        parts.insert("balance of the whole site".into(), us);

        let (us, again) = timed(|| {
            for proof in charges.iter().flat_map(|drawn| drawn.material_receipts.iter().chain(&drawn.origin_receipts)) {
                black_box(proof.digest());
            }
            for drawn in &charges {
                black_box((drawn.receipt.digest(), drawn.contents.digest()));
            }
            for movement in &movements {
                black_box(movement.digest());
            }
            (process.digest(), farm.digest(), step.result.receipt.digest())
        });
        assert_eq!(again, (state.process_sequence().digest(), state.farm().digest(), settled.flowsheet.receipt.digest()), "the hour, done again");
        parts.insert("records of the hour".into(), us);
        Causes { whole, parts }
    }
}

/// What the units give away and keep.
fn streams(units: &BTreeMap<UnitId, KernelOutput>) -> impl Iterator<Item = &StreamInventory> {
    units.values().flat_map(|KernelOutput { outlets, closing_holdup, sinks, .. }| {
        outlets.iter().chain(sinks).map(|stream| &stream.inventory).chain(closing_holdup.iter().map(|holdup| &holdup.inventory))
    })
}

/// The audit of one unit, as the flowsheet does it.
#[allow(clippy::too_many_arguments)]
fn audit_unit(
    graph: &FlowsheetGraph, kernel: &dyn UnitKernel<Error = ExampleError>, id: &UnitId, step: SimTimeNs, m: &Materials,
    feeds: &BTreeMap<Port, ProcessStream>, before: &OperationalState<'_>, units: &BTreeMap<UnitId, KernelOutput>,
) -> Digest32 {
    let output = &units[id];
    let inputs: Vec<ProcessStream> = (0..kernel.spec().inlet_count)
        .map(|index| {
            let inlet = Port::new(id.clone(), index);
            let from = graph.links().iter().find(|link| link.inlet == inlet).map(|link| &link.outlet);
            from.map_or_else(|| feeds[&inlet].clone(), |port| units[&port.unit].outlets[port.index].clone())
        })
        .collect();
    let opening: &[ProcessHoldup] = before.process().holdups.get(id).map_or(&[], Vec::as_slice);
    let flows = |streams: &[ProcessStream]| streams.iter().map(|stream| stream.inventory.clone()).collect::<Vec<_>>();
    let stocks = |holdups: &[ProcessHoldup]| holdups.iter().map(|holdup| holdup.inventory.clone()).collect::<Vec<_>>();
    let [inflows, outflows, sinks] = [&inputs, &output.outlets, &output.sinks].map(|streams| flows(streams));
    let [holdup_before, holdup_after] = [opening, &output.closing_holdup].map(stocks);
    fn heat(streams: &[ProcessStream]) -> Vec<&dyn FlowEnthalpyPort> {
        streams.iter().map(|stream| &stream.enthalpy as &dyn FlowEnthalpyPort).collect()
    }
    fn stored(holdups: &[ProcessHoldup]) -> Vec<&dyn StoredEnergyPort> {
        holdups.iter().map(|holdup| &holdup.energy as &dyn StoredEnergyPort).collect()
    }
    audit_unit_step(UnitStep {
        key: &ScheduledStep { unit: id.clone(), step },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &m.layout,
        weights: &m.weights,
        materials: StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
            holdup_before: &holdup_before,
            holdup_after: &holdup_after,
            sinks: &sinks,
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &heat(&inputs),
            outlets: &heat(&output.outlets),
            sinks: &heat(&output.sinks),
            opening_holdup: &stored(opening),
            closing_holdup: &stored(&output.closing_holdup),
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
        },
    })
    .unwrap()
    .digest()
}

fn timed<T>(work: impl FnOnce() -> T) -> (f64, T) {
    let start = Instant::now();
    let result = work();
    (start.elapsed().as_secs_f64() * 1e6, result)
}
