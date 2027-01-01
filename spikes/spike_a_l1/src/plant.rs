//! A plant of the speed gate's size (plan §66.3, G-SP-03a): 180 components, 6 units at L1, 14 at L0, a hydrogen header, 60 tanks.
//!
//! Every unit is a kernel of `forl-unitops` in a graph of `forl-flowsheet`. The chemistry is the synthetic one of
//! `crates/forl-flowsheet/examples/l0_conversion`, so nothing here speaks for a real refinery.
//! numbers: invented (sizes and temperatures of a made-up plant; only its size is the plan's)
#[path = "../../../crates/forl-flowsheet/examples/l0_conversion/material.rs"]
#[allow(dead_code, reason = "the spike uses a part of the example's materials")]
mod material;

use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::cdu::{CduKernel, CduOperation, CutOutletState};
use forl_flowsheet::network::hydrogen::HydrogenHeaderKernel;
use forl_flowsheet::network::l0::{L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::recycle_drum::{Allowance, RecycleDrum};
use forl_flowsheet::network::thermal::{PtFlashSettings, ThermalFlashKernel, ThermalFlashModel};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    CapacityRate, FlowsheetGraph, GraphSpec, Link, Port, RateEnvelopes, UnitNode,
    UtilityCapacityRate, UtilityKind,
};
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_unitops::cdu::{CutCard, Draw, FeedAccount};
use forl_unitops::hydrogen_header::{
    HydrogenConsumer, HydrogenHeaderCard, HydrogenHeaderSpecification, HydrogenPurity,
    HydrogenSource,
};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
pub use material::{DISTILLATE, H2, HEAVY, Materials, N2, NAPHTHA, PRESSURE_PA};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

pub const HOUR_NS: i64 = 3_600_000_000_000;
pub const COMPONENTS: usize = 180;
/// The vapour of the high-pressure separator goes back to the crude tower.
pub const RECYCLE: (&str, usize) = ("DRUM", 4);
/// The drum in which the recycle ends. Its contents may stand a mole of each element of each cut above or below its 20 t, which is 12 g of carbon.
/// The reactor makes whole molecules, so without such a drum there are hours in which no recycle repeats itself to the last micromole.
pub const SURGE: (&str, usize) = ("SURGE", 1);
pub const SURGE_T: f64 = 20.0;
pub const SURGE_MAY_BE_OFF: Allowance = Allowance {
    each: 1_000_000,
    joules: 1_000_000,
};

/// What the plan wants wired in (BD-094). A run without one of them is no measurement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stages {
    pub flash: bool,
    pub tears: bool,
    pub allocation: bool,
    pub observation: bool,
    pub logs: bool,
}

impl Stages {
    pub const NAMES: [&str; 5] = ["flash", "tears", "allocation", "observation", "logs"];
    pub const ALL: Self = Self {
        flash: true,
        tears: true,
        allocation: true,
        observation: true,
        logs: true,
    };

    /// All of them but one.
    pub fn without(name: &str) -> Option<Self> {
        let mut stages = Self::ALL;
        let stage = match name {
            "flash" => &mut stages.flash,
            "tears" => &mut stages.tears,
            "allocation" => &mut stages.allocation,
            "observation" => &mut stages.observation,
            "logs" => &mut stages.logs,
            _ => return None,
        };
        *stage = false;
        Some(stages)
    }

    pub fn complete(self) -> bool {
        self == Self::ALL
    }
}

/// What a kernel said when it refused.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fault(pub String);

pub type Kernel<'a> = Box<dyn UnitKernel<Error = Fault> + 'a>;

fn fault(error: impl Debug) -> Fault {
    Fault(format!("{error:?}"))
}

fn boxed<'a, K: UnitKernel + 'a>(kernel: K) -> Kernel<'a>
where
    K::Error: Debug,
{
    Box::new(MapError::new(kernel, |error: K::Error| fault(error)))
}

pub fn unit(kind: &str, n: usize) -> UnitId {
    UnitId::parse(&format!("spike-a/{kind}-{n}")).unwrap()
}

/// A hydrogen header whose requests are rates, so that it may run for an hour or for a day.
struct Header<'a> {
    m: &'a Materials,
    spec: KernelSpec,
}

/// Nanomoles an hour: what the hydrocracker asks for, and what is sold after it.
const WANTED_NMOL_H: [u128; 2] = [40_000_000_000_000, 300_000_000_000_000];
/// What the pipeline may bring, nanomoles an hour.
const PIPELINE_NMOL_H: u128 = 400_000_000_000_000;

fn header_over(m: &Materials, hours_ns: i64) -> Result<HydrogenHeaderKernel, Fault> {
    let scaled = |rate: u128| rate * hours_ns as u128 / HOUR_NS as u128;
    let passport = |name: &str| PassportId::parse(&format!("PP-SITE-000001-H2-1-{name}")).unwrap();
    let consumer = |name: &str, place: usize| HydrogenConsumer {
        unit: unit(name, place),
        minimum_purity: HydrogenPurity {
            numerator: 9,
            denominator: 10,
        },
        minimum_pressure_pa: 2_000_000,
        purity_passport: passport(&format!("{}-purity", name.to_lowercase())),
        pressure_passport: passport(&format!("{}-pressure", name.to_lowercase())),
    };
    let card = HydrogenHeaderCard::new(
        &m.layout,
        HydrogenHeaderSpecification {
            hydrogen: H2,
            admitted_species: BTreeSet::from([H2, N2]),
            pressure_pa: 2_000_000,
            split_denominator: 1_000_000,
            availability_passport: passport("available"),
            sources: vec![HydrogenSource {
                unit: unit("PIPELINE", 1),
                maximum_hydrogen_nmol: scaled(PIPELINE_NMOL_H),
                pressure_pa: 3_000_000,
                capacity_passport: passport("pipeline-capacity"),
                pressure_passport: passport("pipeline-pressure"),
            }],
            consumers: vec![consumer("HCU", 1), consumer("SALES", 1)],
        },
    )
    .map_err(fault)?;
    HydrogenHeaderKernel::new(
        &m.layout,
        m.card("card:header:l1:spike-a-hydrogen@0.1.0"),
        card,
        WANTED_NMOL_H.map(scaled).to_vec(),
    )
    .map_err(fault)
}

impl UnitKernel for Header<'_> {
    type Error = Fault;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        _: &ComponentLayout,
        _: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelOutput, Fault> {
        Err(Fault("a header of rates needs an interval".into()))
    }

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Fault> {
        header_over(self.m, end.0 - start.0)?
            .evaluate(layout, inputs, opening)
            .map_err(fault)
    }
}

/// The oil cuts from the lightest to the heaviest: the component, its boiling point, K, and its place between 0 and 1.
fn cuts(m: &Materials) -> Vec<(ComponentIx, f64, f64)> {
    let mut cuts: Vec<_> = m.extra_cuts().collect();
    let third = cuts.len() / 3;
    for (place, cut) in [(2 * third, HEAVY), (third, DISTILLATE), (0, NAPHTHA)] {
        cuts.insert(place, cut);
    }
    let along = |k| k as f64 / cuts.len() as f64;
    cuts.iter()
        .enumerate()
        .map(|(k, &cut)| (cut, 450.0 + 230.0 * along(k), along(k)))
        .collect()
}

fn molar_mass(along: f64) -> u64 {
    120_000_000 + (480_000_000.0 * along) as u64
}

/// The tower shares the cuts evenly among these, from the lightest to the heaviest.
const DRAWS: [Draw; 5] = [
    Draw::Naphtha,
    Draw::Kerosene,
    Draw::Diesel,
    Draw::AtmosphericGasOil,
    Draw::AtmosphericResidue,
];

fn draw_of(place: usize, cuts: usize) -> usize {
    place * DRAWS.len() / cuts
}

/// The mean boiling point of the molecules of a draw, K.
fn mean_boiling_k(m: &Materials, draw: usize) -> f64 {
    let all = cuts(m);
    let count = all.len();
    let [moles, sum] = all
        .iter()
        .enumerate()
        .filter(|(k, _)| draw_of(*k, count) == draw)
        .fold([0.0; 2], |[moles, sum], (_, &(_, boils, along))| {
            let share = 1.0 / molar_mass(along) as f64;
            [moles + share, sum + share * boils]
        });
    sum / moles
}

fn drum(m: &Materials, temperature_k: f64) -> Result<ThermalFlashKernel<'_>, Fault> {
    let mut bindings: BTreeMap<_, _> = cuts(m)
        .into_iter()
        .map(|(cut, boils_k, along)| {
            let pressure = LeeKeslerCard::from_normal_boiling_point(
                1.35 * boils_k,
                2_500_000.0,
                boils_k,
                440.0,
                1.34 * boils_k,
            )
            .unwrap();
            (
                cut,
                FlashBinding::Attributed {
                    pressure,
                    molar_mass_fg_per_nmol: molar_mass(along),
                },
            )
        })
        .collect();
    bindings.extend([H2, N2].map(|gas| (gas, FlashBinding::Bypass(PhaseOutlet::Vapor))));
    let model = ThermalFlashModel {
        weights: &m.weights,
        caloric: &m.caloric,
        bindings,
        free_traces: [TraceAccount::SodiumChloride, TraceAccount::Mercury]
            .map(|trace| (trace, PhaseOutlet::Liquid))
            .into(),
    };
    let conditions = FlashConditions {
        temperature_k,
        pressure_pa: 100_000.0,
        beta_tolerance: 1e-12,
        iterations: 48,
        // Parts per million would move 40 mol at a time in a whole day's recycle.
        recovery_denominator: 1_000_000_000_000,
    };
    let heat = i64::MAX / 4;
    let settings = PtFlashSettings {
        conditions,
        minimum_heat_into_unit_j: -heat,
        maximum_heat_into_unit_j: heat,
    };
    ThermalFlashKernel::pt(
        m.card("card:drum:l1:spike-a@0.1.0"),
        &m.layout,
        model,
        settings,
    )
    .map_err(fault)
}

pub struct Plant<'a> {
    pub m: &'a Materials,
    pub stages: Stages,
    pub graph: FlowsheetGraph,
    kernels: BTreeMap<UnitId, Kernel<'a>>,
    /// The products that run down into tanks.
    pub rundowns: Vec<Port>,
    /// The products that leave the site at once.
    pub exports: Vec<Port>,
    pub crude: Port,
    pub hydrogen: Port,
    /// The stream that goes round, if one does.
    pub tear: Option<Port>,
    /// What the surge drum is full of when the plant starts.
    pub stock: BTreeMap<UnitId, Vec<ProcessHoldup>>,
    pub charge_model: Digest32,
}

struct Building<'a> {
    m: &'a Materials,
    flash: bool,
    kernels: BTreeMap<UnitId, Kernel<'a>>,
    links: Vec<Link>,
    rundowns: Vec<Port>,
    exports: Vec<Port>,
    splitters: usize,
    drums: usize,
}

impl<'a> Building<'a> {
    fn link(&mut self, outlet: Port, inlet: Port, tear: bool) {
        self.links.push(Link {
            outlet,
            inlet,
            tear,
        });
    }

    fn splitter(&self, weights: [u64; 2]) -> Kernel<'a> {
        boxed(
            ExactSplitter::new(
                self.m.card("card:splitter:l0:spike-a@0.1.0"),
                weights.to_vec(),
            )
            .unwrap(),
        )
    }

    /// A drum behind `from`, so many kelvins from the mean boiling point of the draw. Its liquid and its vapour.
    fn drum(&mut self, from: Port, draw: usize, beside_k: f64) -> Result<[Port; 2], Fault> {
        let id = unit("DRUM", self.drums);
        self.drums += 1;
        let kernel = if self.flash {
            boxed(drum(self.m, mean_boiling_k(self.m, draw) + beside_k)?)
        } else {
            self.splitter([4, 1])
        };
        self.kernels.insert(id.clone(), kernel);
        self.link(from, Port::new(id.clone(), 0), false);
        Ok([0, 1].map(|outlet| Port::new(id.clone(), outlet)))
    }

    /// Shares a stream between two blends. `tanks`: whether they run down into tanks or leave at once.
    fn share(&mut self, from: Port, tanks: bool) {
        let id = unit("SPLIT", self.splitters);
        self.splitters += 1;
        let kernel = self.splitter([4, 1]);
        self.kernels.insert(id.clone(), kernel);
        self.link(from, Port::new(id.clone(), 0), false);
        let to = if tanks {
            &mut self.rundowns
        } else {
            &mut self.exports
        };
        to.extend([0, 1].map(|outlet| Port::new(id.clone(), outlet)));
    }
}

impl<'a> Plant<'a> {
    pub fn new(m: &'a Materials, stages: Stages) -> Result<Self, Fault> {
        let mut b = Building {
            m,
            flash: stages.flash,
            kernels: BTreeMap::new(),
            links: Vec::new(),
            rundowns: Vec::new(),
            exports: Vec::new(),
            splitters: 0,
            drums: 0,
        };
        let [mix, cdu, hcu, header] = ["MIX", "CDU", "HCU", "HEADER"].map(|kind| unit(kind, 1));
        let wide = i64::MAX / 4;

        let inlets = 1 + usize::from(stages.tears);
        b.kernels.insert(
            mix.clone(),
            boxed(Mixer::new(m.card("card:header:l0:spike-a-crude@0.1.0"), inlets).map_err(fault)?),
        );
        b.link(Port::new(mix.clone(), 0), Port::new(cdu.clone(), 0), false);

        let all = cuts(m);
        let mut routes = vec![
            (FeedAccount::Component(H2), Draw::OffGas.exclusive()),
            (FeedAccount::Component(N2), Draw::OffGas.exclusive()),
            (
                FeedAccount::FreeTrace(TraceAccount::SodiumChloride),
                Draw::AtmosphericResidue.exclusive(),
            ),
            (
                FeedAccount::FreeTrace(TraceAccount::Mercury),
                Draw::AtmosphericResidue.exclusive(),
            ),
        ];
        routes.extend(all.iter().enumerate().map(|(k, &(cut, ..))| {
            (
                FeedAccount::Component(cut),
                DRAWS[draw_of(k, all.len())].exclusive(),
            )
        }));
        let cut = CutCard::new(&m.layout, routes).map_err(fault)?;
        let outlets = Draw::ALL.map(|draw| CutOutletState {
            temperature_k: 500.0,
            pressure_pa: 100_000.0,
            phase: if draw == Draw::OffGas {
                CaloricPhase::Vapor
            } else {
                CaloricPhase::Liquid
            },
        });
        let operation = CduOperation {
            outlets,
            heat_duty_j: [-wide, wide],
        };
        let tower = CduKernel::new(
            &m.layout,
            m.card("card:cdu:l0:spike-a@0.1.0"),
            cut,
            1,
            &m.weights,
            &m.caloric,
            operation,
        )
        .map_err(fault)?;
        b.kernels.insert(cdu.clone(), boxed(tower));

        let source = m.card("card:hcu:l0:spike-a@0.1.0");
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
                mode: "distillate".into(),
                attributes: BTreeMap::from([("severity".into(), 0.5)]),
                temperature_k: material::TEMPERATURE_K,
                pressure_pa: PRESSURE_PA,
                heat_duty_j: [-wide, wide],
            },
        )
        .map_err(fault)?;
        b.kernels.insert(hcu.clone(), boxed(reactor));

        let draw = |draw: Draw| Port::new(cdu.clone(), draw as usize);
        b.exports.push(draw(Draw::OffGas));
        for (place, one) in DRAWS.into_iter().enumerate().take(3) {
            let [liquid, vapour] = b.drum(draw(one), place, 0.0)?;
            b.share(liquid, true);
            b.share(vapour, true);
        }
        // Drum 3 takes the light end off the residue, drum 5 stands behind it and is hotter. Between them stands the separator, drum 4.
        let [liquid, vapour] = b.drum(draw(Draw::AtmosphericResidue), 4, -1.0)?;
        b.share(vapour, true);
        b.link(
            draw(Draw::AtmosphericGasOil),
            Port::new(hcu.clone(), 0),
            false,
        );
        let [separated, back] = b.drum(Port::new(hcu.clone(), 0), 3, -8.0)?;
        b.share(separated, true);
        let [bottom, vapour] = b.drum(liquid, 4, 0.5)?;
        b.share(vapour, true);
        b.share(bottom, true);
        b.exports.push(draw(Draw::SourWater));
        assert_eq!(back, Port::new(unit(RECYCLE.0, RECYCLE.1), 1));
        let mut stock = BTreeMap::new();
        let tear = if stages.tears {
            let full = surge_stock(m)?;
            let surge = unit(SURGE.0, SURGE.1);
            let card = m.card("card:tank:l0:spike-a-surge@0.1.0");
            let drum = RecycleDrum::new(card, full.clone(), SURGE_MAY_BE_OFF).map_err(fault)?;
            b.kernels.insert(surge.clone(), boxed(drum));
            b.link(back, Port::new(surge.clone(), 0), false);
            stock.insert(surge.clone(), vec![full]);
            let back = Port::new(surge, 0);
            b.link(back.clone(), Port::new(mix.clone(), 1), true);
            Some(back)
        } else {
            b.exports.push(back);
            None
        };

        let hydrogen = if stages.allocation {
            let spec = header_over(m, HOUR_NS)?.spec().clone();
            b.kernels
                .insert(header.clone(), Box::new(Header { m, spec }));
            b.link(
                Port::new(header.clone(), 0),
                Port::new(hcu.clone(), 1),
                false,
            );
            b.exports
                .extend([1, 2, 3].map(|outlet| Port::new(header.clone(), outlet)));
            Port::new(header, 0)
        } else {
            Port::new(hcu, 1)
        };
        let crude = Port::new(mix, 0);
        let graph = FlowsheetGraph::new(GraphSpec {
            site: unit("SITE", 1),
            reference: m.reference,
            closure_card: m.card("card:site:l0:spike-a@0.1.0").unit_card().clone(),
            units: b
                .kernels
                .iter()
                .map(|(id, kernel)| UnitNode {
                    id: id.clone(),
                    spec: kernel.spec().clone(),
                    max_feed_mass_fg: None,
                })
                .collect(),
            links: b.links,
            feeds: vec![crude.clone(), hydrogen.clone()],
            products: b.rundowns.iter().chain(&b.exports).cloned().collect(),
        })
        .map_err(fault)?;
        // One heat supply for all units, as a rate: a short interval has a small share of it.
        let heating = UtilityCapacityRate {
            passport: PassportId::parse("PP-SITE-000001-CDU-1-heat").unwrap(),
            kind: UtilityKind::Heating,
            units: b.kernels.keys().cloned().collect(),
            maximum_energy: CapacityRate::new(5_000_000_000_000, HOUR_NS, SimTimeNs(0))
                .map_err(fault)?,
        };
        let graph = graph
            .with_rate_envelopes(RateEnvelopes {
                utility_capacities: vec![heating],
                ..RateEnvelopes::default()
            })
            .map_err(fault)?;
        Ok(Self {
            m,
            stages,
            graph,
            kernels: b.kernels,
            rundowns: b.rundowns,
            exports: b.exports,
            crude,
            hydrogen,
            tear,
            stock,
            charge_model: Digest32::of(
                "forl.spike-a.charge-enthalpy-at300K",
                &m.caloric.identity_bytes(),
            ),
        })
    }

    pub fn kernels(&self) -> BTreeMap<UnitId, &dyn UnitKernel<Error = Fault>> {
        self.kernels
            .iter()
            .map(|(id, kernel)| (id.clone(), &**kernel as &dyn UnitKernel<Error = Fault>))
            .collect()
    }

    /// Units at L0 and at L1, the header apart.
    pub fn units(&self) -> [usize; 2] {
        let header = unit("HEADER", 1);
        let of = |rung| {
            self.kernels
                .iter()
                .filter(|(id, kernel)| **id != header && kernel.spec().rung == rung)
                .count()
        };
        [of(Rung::L0), of(Rung::L1)]
    }

    /// The heat that a charge brings at 300 K.
    pub fn charge_heat(
        &self,
        feed: &Port,
        inventory: &StreamInventory,
    ) -> Result<TotalEnthalpy, Fault> {
        let phase = if *feed == self.hydrogen {
            CaloricPhase::Vapor
        } else {
            CaloricPhase::Liquid
        };
        let state = self.m.caloric.evaluate(
            &self.m.layout,
            inventory,
            &self.m.weights,
            300.0,
            PRESSURE_PA,
            phase,
        );
        state.map(|result| result.enthalpy).map_err(fault)
    }
}

/// So many tonnes of crude. `tilt` above 0 makes it heavier: the last cut has `1 + tilt / 2` of the mean, the first `1 - tilt / 2`. By mass it
/// has 0.5% of sulfur, 0.2% each of nitrogen and oxygen, and metals in its heaviest third.
pub fn crude(m: &Materials, tonnes: f64, tilt: f64) -> StreamInventory {
    let all = cuts(m);
    let count = all.len() as f64;
    let rows = all.iter().map(|&(cut, _, along)| {
        let e = (tonnes * 1e12 / 341.1 / count * (1.0 + tilt * (along - 0.5))) as i64;
        let metal = if along >= 2.0 / 3.0 { e / 1_000 } else { 0 };
        (
            cut,
            MaterialAmount::Attributed {
                bulk_umol: [24 * e, 50 * e, e / 20, e / 20, e / 20, metal, metal],
                ash_ug: metal,
            },
        )
    });
    StreamInventory::new(&m.layout, rows, []).unwrap()
}

/// Crude with a little hydrogen in it: every component that can go round is there.
fn surge_stock(m: &Materials) -> Result<ProcessHoldup, Fault> {
    let parts = [crude(m, SURGE_T, 0.0), m.gas(1_000_000_000)];
    let inventory = StreamInventory::mix(&m.layout, &parts).map_err(fault)?;
    let held = m
        .caloric
        .evaluate(
            &m.layout,
            &inventory,
            &m.weights,
            300.0,
            PRESSURE_PA,
            CaloricPhase::Liquid,
        )
        .map_err(fault)?;
    let energy = StoredInternalEnergy::from_total_enthalpy(held.enthalpy, 0).map_err(fault)?;
    Ok(ProcessHoldup { inventory, energy })
}

/// The same stock so many times.
pub fn times(m: &Materials, stock: &StreamInventory, n: i64) -> StreamInventory {
    let rows = stock.rows().iter().map(|(&ix, row)| {
        let row = match *row {
            MaterialAmount::Attributed { bulk_umol, ash_ug } => MaterialAmount::Attributed {
                bulk_umol: bulk_umol.map(|x| x * n),
                ash_ug: ash_ug * n,
            },
            MaterialAmount::Species { umol, .. } => MaterialAmount::Species {
                umol: umol * n,
                carry_nmol: 0,
            },
        };
        (ix, row)
    });
    StreamInventory::new(&m.layout, rows.collect::<Vec<_>>(), []).unwrap()
}

pub fn mass_fg(m: &Materials, stock: &StreamInventory) -> u128 {
    u128::try_from(
        m.weights
            .mass_fg(&stock.elements(&m.layout).unwrap())
            .unwrap(),
    )
    .unwrap()
}
