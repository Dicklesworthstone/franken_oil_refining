//! A refinery that starts from crude: Leona through the crude tower, and what the tower makes of it through the units of `published_refinery.rs` (RC-33.51).
//!
//! ```text
//!                 ┌─► gas ──────┐
//!                 │             ├─► drum ─► gas
//! crude, steam ─► tower ─► naphtha ─┘ └─► dehexanizer ─► light naphtha
//!                 │                             └─► reformer and all behind it ─► LPG, reformates, hydrogen
//!                 ├─► kerosene
//!                 ├─► light diesel, diesel, gas oil ─► hydrotreater and all behind it ─► clean diesel
//!                 └─► residue
//! ```
//!
//! `published_refinery.rs` buys the naphtha and the diesel that two plants printed, and its units are held against those plants. Here the same units get what
//! one crude gives, so every molecule of the products comes from one printed assay. No plant was found that prints a crude's analysis and what each of its
//! units made of it: nothing has checked the whole.
//!
//! - **The tower** is that of Radu and others (2022) at its own cut points, and the crude is Leona (Corpoven 1997): `forl_flowsheet::crude_tower`.
//! - **The drum** stands at the pressure of the tower's top.
//! - **The dehexanizer** is Porvoo's (Jakobsson and others 2002): its trays, pressures and reflux ratio. It leaves as much pentane in its bottoms as the
//!   reformer's own plant had in its feed.
//! - **The reformer** has its plant's space velocity, and so less catalyst. Ring sizes play no part in its model.
//! - **The hydrotreater's bed** is as large as its plant's space velocity asks for. Its law was set on an oil with 1.34% sulfur, and Leona's holds less:
//!   the law is used down to what was left at the end of that plant's bed. There the easy sulfur was gone already, so FORL probably leaves too much here.
//! - **The naphtha is not hydrotreated.** Leona's naphthas hold up to 0.06% sulfur, which the network's lumps do not know.
//! - The crude's furnace, its desalter and a preheat train are not here, nor any unit for the residue.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv; the assumptions in this file and in `joints` are invented)

#[path = "../../forl-unitops/tests/crude/mod.rs"]
mod crude;
#[path = "../tests/leona/mod.rs"]
pub mod leona;
#[allow(dead_code)]
#[path = "published_refinery.rs"]
pub mod refinery;

use forl_flowsheet::crude_tower::{CrudeOperation, CrudeRun, CrudeTowerKernel, Known};
use forl_flowsheet::drum::Drum;
use forl_flowsheet::drum::kernel::DrumKernel;
use forl_flowsheet::light_column::kernel::{ColumnKernel, Cut, Duty, Feed};
use forl_flowsheet::light_column::{Efficiency, Trays};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::hydrocarbons::Hydrocarbons;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::published::hydrotreater::{BedOperation, NORMAL_M3_MOL};
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, MapError, Mixer, ProcessStream, StreamInventory,
};
use forl_flowsheet::oils::{Books, Oils};
use forl_flowsheet::{FlowsheetResult, Port, RunError};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3};
use refinery::{
    Basis, Case, DIESEL, ExampleError, H2, HOUR, Kernels, Outcome, SULFUR_PPMW, Site, Units, WATER,
    Wiring, bed_operation, id, joints, kmol, plant, port, run_on, settle,
};
use std::collections::BTreeMap;
use std::time::Instant;

/// Amine circuits side by side. Less sulfur comes than in the other refinery.
const AMINE_TRAINS: f64 = 2.0;
/// The crude comes at 30 °C.
const CRUDE_K: f64 = 303.15;

/// As in `published_refinery.rs`: outlet, inlet, and whether the solver guesses it. The last two lead into the loops.
pub const LINKS: [(&str, usize, &str, usize, bool); 8] = [
    ("TOWER", 0, "OVERHEAD", 0, false),
    ("TOWER", 1, "OVERHEAD", 1, false),
    ("OVERHEAD", 0, "DEHEXANIZER", 0, false),
    ("TOWER", 3, "DIESELS", 0, false),
    ("TOWER", 4, "DIESELS", 1, false),
    ("TOWER", 5, "DIESELS", 2, false),
    ("DEHEXANIZER", 0, "NAPHTHA", 0, false),
    ("DIESELS", 0, "HYDROTREATER", 0, false),
];

pub const FEEDS: [(&str, &str, usize); 2] = [("crude", "TOWER", 0), ("tower steam", "TOWER", 1)];

pub const PRODUCTS: [(&str, &str, usize); 5] = [
    ("crude unit gas", "OVERHEAD", 1),
    ("light naphtha", "DEHEXANIZER", 1),
    ("kerosene", "TOWER", 2),
    ("residue", "TOWER", 6),
    ("tower water", "TOWER", 7),
];

const WIRING: Wiring = Wiring {
    links: &LINKS,
    products: &PRODUCTS,
};

pub fn lump(which: Lump) -> ComponentIx {
    ComponentIx(LUMPS.iter().position(|l| *l == which).unwrap() as u32)
}

/// Leona's heavy cuts stand where the other refinery has its diesel, and behind it.
pub fn heavy(number: usize) -> ComponentIx {
    ComponentIx(DIESEL.0 + (number - leona::HEAVY.start()) as u32)
}

pub fn basis() -> Basis {
    let cuts = leona::cuts();
    let oils = leona::HEAVY.map(|number| {
        let cut = cuts[number];
        let boils_c = (cut.from_c + cut.to_c) / 2.0;
        (
            format!("leona-{number}"),
            leona::heat_record(cut.gravity, boils_c),
        )
    });
    Basis::with_oils("crude-refinery", b"leona-v1", oils.collect())
}

/// An hour of the crude, and of the steam that the tower and its strippers take.
fn feeds(basis: &Basis, tower: &CrudeOperation) -> BTreeMap<Port, ProcessStream> {
    let rows = leona::amounts(lump, heavy);
    let inventory = StreamInventory::new(&basis.layout, rows, []).unwrap();
    // The network knows no liquid butane.
    let phase = |ix: Option<ComponentIx>| match ix {
        Some(ix) if ix == lump(Lump::Paraffin(4)) => CaloricPhase::Vapor,
        _ => CaloricPhase::Liquid,
    };
    let (layout, weights) = (&basis.layout, &basis.weights);
    let priced =
        basis
            .caloric
            .evaluate_mixed(layout, &inventory, weights, CRUDE_K, tower.pascal, phase);
    let crude = ProcessStream {
        enthalpy: priced.unwrap().enthalpy,
        inventory,
    };
    // Kilograms in a kilomole of water.
    let molar = 2.0 * 1.008 + 15.999;
    let steam = basis.molecules([(WATER, tower.steam_kg_h() / molar)]);
    let steam = basis.stream(
        steam,
        tower.tower.steam_k,
        tower.pascal,
        CaloricPhase::Vapor,
    );
    BTreeMap::from([(port("TOWER", 0), crude), (port("TOWER", 1), steam)])
}

fn tower_operation() -> CrudeOperation {
    CrudeOperation {
        tower: leona::tower(),
        cooled_k: joints::COOLED_K,
        pascal: 1e5,
        water: WATER,
        interval: HOUR,
    }
}

/// The substances that stand for a lump of the straight-run naphtha, with their shares: Porvoo's, wherever its feed names some of that formula.
pub fn straight_run(which: Lump) -> Vec<(&'static str, f64)> {
    let named = plant::figures()
        .into_iter()
        .filter(|f| f.case == "dehexanizer/porvoo" && f.unit == "w%");
    let named = named.filter_map(|f| Some((f.quantity.strip_prefix("feed_")?, f.value())));
    let [carbon, hydrogen] = which.atoms();
    let same = |name: &str| {
        let alone = Hydrocarbons::new(&[name]).unwrap();
        let atoms = alone.atoms().next().unwrap().map(f64::from);
        atoms == [f64::from(carbon), f64::from(hydrogen)]
    };
    // Isomers weigh the same, so their shares by weight are those of their molecules.
    let found: Vec<_> = named.filter(|(name, _)| same(name)).collect();
    if found.is_empty() {
        refinery::substances(which)
    } else {
        found
    }
}

/// Porvoo's column on the reformer's plant's limit for pentanes.
pub fn dehexanizer() -> Duty {
    let of = |quantity: &str| plant::plant("dehexanizer/porvoo", quantity);
    // Cyclopentane counts as a pentane.
    let pentanes = ["feed_p5", "feed_n5"].map(|q| plant::plant("reformer/pashikanti", q));
    Duty {
        trays: Trays {
            count: of("trays") as usize,
            feed: of("feed_tray") as usize,
            top_pa: 1e3 * of("top_pressure"),
            bottom_pa: 1e3 * of("bottom_pressure"),
            condenser_pa: None,
        },
        efficiency: Efficiency::OConnell,
        feed: Feed::Boiling(Vec::new()),
        cut: Cut::Leaves(
            vec![lump(Lump::Paraffin(5))],
            pentanes.iter().sum::<f64>() / 100.0,
        ),
        reflux: of("reflux") / of("distillate"),
        vapor: 0.0,
    }
}

type Published<K> = MapError<K, fn(ModelError) -> ExampleError>;

/// The units in front of the loops.
pub struct Front<'a> {
    pub tower: Published<CrudeTowerKernel<'a>>,
    pub overhead: Published<DrumKernel<'a>>,
    pub dehexanizer: Published<ColumnKernel<'a>>,
    diesels: MapError<Mixer, fn(forl_flowsheet::network::NetworkKernelError) -> ExampleError>,
}

impl<'a> Front<'a> {
    pub fn new(basis: &'a Basis) -> Self {
        let (weights, caloric) = (&basis.weights, &basis.caloric);
        let model = ExampleError::Model as fn(ModelError) -> ExampleError;
        let operation = tower_operation();
        let top_pa = operation.tower.top_pa;
        let crude = leona::crude(lump, heavy, Known::AsHeavy);
        let card = basis.card("crude-tower:l1");
        let tower = CrudeTowerKernel::new(&card, crude, operation, weights, caloric).unwrap();
        let known = tower.crude().parts().iter();
        let known = known.filter(|part| part.component < DIESEL);
        let parts: Vec<_> = known
            .map(|part| {
                let which = LUMPS[part.component.0 as usize];
                (part.component, straight_run(which))
            })
            .collect();
        let oils = Oils::new(&basis.layout, &parts).unwrap();
        let books = Books::new(oils, joints::COOLED_K, weights, caloric);
        let state = Drum {
            kelvin: joints::COOLED_K,
            pascal: top_pa,
        };
        let drum = DrumKernel::new(&basis.card("overhead:l1"), 2, state, books.clone());
        let card = basis.card("dehexanizer:l2");
        let column = ColumnKernel::new(&card, dehexanizer(), books);
        let mixer = Mixer::new(basis.card("diesels:l0"), 3);
        Self {
            tower: MapError::new(tower, model),
            overhead: MapError::new(drum.unwrap(), model),
            dehexanizer: MapError::new(column.unwrap(), model),
            diesels: MapError::new(mixer.unwrap(), ExampleError::Network),
        }
    }

    fn kernels(&self) -> Kernels<'_> {
        BTreeMap::from([
            (id("TOWER"), &self.tower as _),
            (id("OVERHEAD"), &self.overhead as _),
            (id("DEHEXANIZER"), &self.dehexanizer as _),
            (id("DIESELS"), &self.diesels as _),
        ])
    }
}

pub fn tonnes(basis: &Basis, stream: &ProcessStream) -> f64 {
    let elements = stream.inventory.elements(&basis.layout).unwrap();
    basis.weights.mass_fg(&elements).unwrap() as f64 / 1e21
}

/// Sulfur in the heavy cuts of a stream, ppm of their weight.
pub fn sulfur_ppmw(basis: &Basis, stream: &ProcessStream) -> f64 {
    let elements = stream.inventory.elements(&basis.layout).unwrap();
    let masses = stream
        .inventory
        .cut_masses_fg(&basis.layout, &basis.weights)
        .unwrap();
    let oil = masses.iter().filter(|(ix, _)| **ix >= DIESEL);
    let kilograms = oil.map(|(_, fg)| *fg as f64).sum::<f64>() / 1e18;
    1e6 * elements.atoms_nmol[16] as f64 / 1e12 * 32.06 / kilograms
}

/// The three oils that go to the hydrotreater together, m³/h at 60 °F.
fn diesel_m3_h(slices: &Cuts, tower: &CrudeRun) -> f64 {
    let products = &tower.tower.sides[1..=3];
    let each = products
        .iter()
        .flat_map(|side| side.cuts.iter().zip(&slices.gravity));
    each.map(|(kg, gravity)| kg / gravity).sum::<f64>() / WATER_KG_M3
}

/// How large the loops' units are for these two feeds.
fn site(basis: &Basis, naphtha: &ProcessStream, oil: &ProcessStream, m3_h: f64) -> Site {
    let plant = |case: &str, quantity: &str| plant::plant(case, quantity);
    let bandar = |quantity: &str| plant("hydrotreater/bandar-abbas", quantity);
    let kg_h = 1e3 * tonnes(basis, oil);
    let lowest = 1e4 * bandar("sulfur_in") * bandar("sulfur_end") / bandar("sulfur_start");
    let gas = bandar("gas_to_oil") * m3_h / NORMAL_M3_MOL / 1e3;
    let lumps = oil.inventory.rows().keys().copied();
    let mut site = Site {
        naphtha: std::array::from_fn(|i| kmol(naphtha, ComponentIx(i as u32))),
        catalyst: tonnes(basis, naphtha) / plant("reformer/pashikanti", "feed_rate"),
        bed: BedOperation {
            bed_m3: m3_h / bandar("lhsv"),
            oil_kg_m3: kg_h / m3_h,
            ..bed_operation()
        },
        with_oil: lumps
            .filter(|ix| *ix < DIESEL && *ix > lump(Lump::Paraffin(4)))
            .collect(),
        sulfur_ppmw: [lowest, SULFUR_PPMW[1]],
        hydrotreater_gas: [gas, 0.0],
        amine_trains: AMINE_TRAINS,
    };
    // Nobody prints what this oil takes, so the bed is asked once, with hydrogen alone.
    let gas = basis.molecules([(H2, gas)]);
    let pressure_pa = site.bed.pressure_pa;
    let gas = basis.stream(gas, joints::COOLED_K, pressure_pa, CaloricPhase::Vapor);
    let kernel = refinery::hydrotreater(basis, &site);
    let alone = kernel.evaluate_with_report(&basis.layout, &[oil.clone(), gas], &[]);
    let taken = alone.unwrap().products.hydrogen_consumed_umol;
    site.hydrotreater_gas[1] = taken as f64 / 1e9;
    site
}

/// The whole refinery in one hour.
pub struct Whole<'a> {
    pub front: Front<'a>,
    /// Tower, drum, dehexanizer and mixer.
    pub first: FlowsheetResult,
    /// The tower once more, with what its products hold.
    pub tower: CrudeRun,
    pub feeds: BTreeMap<Port, ProcessStream>,
    pub units: Units<'a>,
    /// Everything behind them.
    pub rest: Outcome,
}

impl Whole<'_> {
    /// Of a unit in front.
    pub fn outlet(&self, unit: &str, index: usize) -> &ProcessStream {
        &self.first.units[&id(unit)].outlets[index]
    }

    /// What came to a unit in front.
    pub fn inlets(&self, unit: &str) -> Vec<ProcessStream> {
        let inlet = |index| {
            let source = LINKS.iter().find(|l| (l.2, l.3) == (unit, index));
            match source {
                Some(l) => Some(self.outlet(l.0, l.1).clone()),
                None => self.feeds.get(&port(unit, index)).cloned(),
            }
        };
        (0..).map_while(inlet).collect()
    }

    /// Everything that comes to the site, by name.
    pub fn comes(&self) -> Vec<(&'static str, &ProcessStream)> {
        let front = FEEDS.iter().map(|f| (f.0, &self.feeds[&port(f.1, f.2)]));
        let inner = |unit: &str, index: usize| {
            let mut handed = LINKS.iter();
            handed.any(|link| (link.2, link.3) == (unit, index))
        };
        let rest = refinery::FEEDS.iter().filter(|f| !inner(f.1, f.2));
        let rest = rest.map(|f| (f.0, &self.rest.feeds[&port(f.1, f.2)]));
        front.chain(rest).collect()
    }

    /// Everything that leaves it.
    pub fn leaves(&self) -> Vec<(&'static str, &ProcessStream)> {
        let front = PRODUCTS.iter().map(|p| (p.0, self.outlet(p.1, p.2)));
        let rest = refinery::PRODUCTS.iter();
        let rest = rest.map(|p| (p.0, self.rest.outlet(p.1, p.2)));
        front.chain(rest).collect()
    }

    /// Heat and work into every unit of the site, J.
    pub fn heat_j(&self) -> i128 {
        let rest = &self.rest;
        let parts = [&self.first, &rest.result, &*rest.columns, &rest.fire];
        let units = parts.iter().flat_map(|part| part.units.values());
        units.map(|unit| i128::from(unit.heat_into_unit_j)).sum()
    }
}

pub fn run(basis: &Basis) -> Result<Whole<'_>, RunError<ExampleError>> {
    let case = Case::default();
    let front = Front::new(basis);
    let feeds = feeds(basis, front.tower.inner().operation());
    let nothing = refinery::nothing();
    let first = settle(basis, WIRING, &front.kernels(), &feeds, &nothing, &case)?;
    let inlets = FEEDS.map(|feed| feeds[&port(feed.1, feed.2)].clone());
    let tower = front.tower.inner();
    let tower = tower.evaluate_with_report(&basis.layout, &inlets, &[]);
    let tower = tower.map_err(|error| RunError::Kernel {
        unit: id("TOWER"),
        source: ExampleError::Model(error),
    })?;
    let naphtha = &first.units[&id("DEHEXANIZER")].outlets[0];
    let oil = &first.units[&id("DIESELS")].outlets[0];
    let site = site(basis, naphtha, oil, diesel_m3_h(&tower.slices, &tower));
    let units = Units::at(basis, site);
    let loops = BTreeMap::from([
        (port("NAPHTHA", 0), naphtha.clone()),
        (port("HYDROTREATER", 0), oil.clone()),
        (
            port("SMR", 0),
            refinery::natural_gas_and_steam(basis, &case),
        ),
    ]);
    let rest = run_on(basis, &units, loops, &case)?;
    Ok(Whole {
        front,
        first,
        tower,
        feeds,
        units,
        rest,
    })
}

/// What the units in front did, in the form of `published_refinery.rs`.
pub fn report(basis: &Basis, whole: &Whole<'_>) -> Vec<refinery::Line> {
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let layout = &basis.layout;
    let tower = &whole.tower;
    let liquid: f64 = tower.tower.distillate.cuts.iter().sum();
    let mut lines = vec![refinery::Line {
        unit: "TOWER",
        model: "the crude tower of docs/twin.md in the network's components",
        level: 1,
        values: vec![
            ("top_c", tower.tower.stages[1].kelvin - 273.15),
            ("reflux_kg_kg", tower.tower.reflux_kg_h / liquid),
            ("condenser_mw", megawatts(tower.tower.condenser_j_h)),
            ("butane_moved_to_the_gas_kg_h", tower.moved_kg[0]),
            ("heavy_moved_to_the_kerosene_kg_h", tower.moved_kg[2]),
            ("heat_mw", megawatts(tower.output.heat_into_unit_j as f64)),
        ],
        seconds: 0.0,
    }];
    let start = Instant::now();
    let inlets = whole.inlets("OVERHEAD");
    let drum = whole.front.overhead.inner();
    let run = drum.evaluate_with_report(layout, &inlets, &[]).unwrap();
    lines.push(refinery::Line {
        unit: "OVERHEAD",
        model: "FrankenSim's equation of state, nothing fitted",
        level: 1,
        values: vec![
            ("pressure_bar", drum.drum().pascal / 1e5),
            ("liquid_t_h", tonnes(basis, &run.output.outlets[0])),
            ("gas_t_h", tonnes(basis, &run.output.outlets[1])),
            (
                "heat_and_work_mw",
                megawatts(run.output.heat_into_unit_j as f64),
            ),
        ],
        seconds: start.elapsed().as_secs_f64(),
    });
    let start = Instant::now();
    let inlets = whole.inlets("DEHEXANIZER");
    let column = whole.front.dehexanizer.inner();
    let run = column.evaluate_with_report(layout, &inlets, &[]).unwrap();
    let settled = &run.settled;
    let last = settled.kelvin.len() - 1;
    lines.push(refinery::Line {
        unit: "DEHEXANIZER",
        model: "FrankenSim's equation of state, tray by tray, nothing fitted",
        level: 2,
        values: vec![
            ("bottoms_t_h", tonnes(basis, &run.output.outlets[0])),
            ("distillate_t_h", tonnes(basis, &run.output.outlets[1])),
            ("efficiency", settled.part),
            ("top_c", settled.kelvin[0] - 273.15),
            ("reboiler_c", settled.kelvin[last] - 273.15),
            ("condenser_mw", megawatts(settled.condenser_w)),
            ("reboiler_mw", megawatts(settled.reboiler_w)),
            ("warming_mw", megawatts(run.warming_j)),
        ],
        seconds: start.elapsed().as_secs_f64(),
    });
    let bed = &whole.units.site.bed;
    let oil = whole.outlet("DIESELS", 0);
    lines.push(refinery::Line {
        unit: "SIZES",
        model: "the plants' own space velocities",
        level: 1,
        values: vec![
            (
                "reformer_catalyst_share_of_its_plant",
                whole.units.site.catalyst,
            ),
            ("hydrotreater_bed_m3", bed.bed_m3),
            ("hydrotreater_oil_kg_m3", bed.oil_kg_m3),
            ("hydrotreater_sulfur_ppmw", sulfur_ppmw(basis, oil)),
        ],
        seconds: 0.0,
    });
    lines
}

/// The answer goes to standard output, the same bytes each time. How long it took goes to standard error.
#[allow(dead_code)]
fn main() -> Result<(), String> {
    let start = Instant::now();
    let basis = basis();
    let whole = run(&basis).map_err(|error| {
        let code = error.refusal_code_with(ExampleError::refusal_code);
        format!("refusal {code:?}: {error:?}")
    })?;
    let settled = start.elapsed().as_secs_f64();
    let lines = report(&basis, &whole).into_iter().chain(refinery::report(
        &basis,
        &whole.units,
        &whole.rest,
    ));
    for line in lines {
        for (quantity, value) in &line.values {
            println!(
                r#"{{"unit":"{}","model":"{}","level":{},"quantity":"{quantity}","value":{value}}}"#,
                line.unit, line.model, line.level
            );
        }
        eprintln!(r#"{{"unit":"{}","seconds":{}}}"#, line.unit, line.seconds);
    }
    let mut joules = -whole.heat_j();
    let sides = [("feed", -1, whole.comes()), ("product", 1, whole.leaves())];
    for (side, sign, streams) in sides {
        for (name, stream) in streams {
            let priced = stream.flow_enthalpy_on(basis.caloric.reference()).unwrap();
            joules += sign * i128::from(priced);
            println!(
                r#"{{"{side}":"{name}","t_h":{},"hydrogen_kmol_h":{}}}"#,
                tonnes(&basis, stream),
                kmol(stream, H2)
            );
        }
    }
    println!(r#"{{"unit":"SITE","level":1,"energy_residual_j":{joules}}}"#);
    println!("lane=synthetic gate_eligible=false");
    eprintln!(r#"{{"unit":"SITE","seconds":{settled}}}"#);
    Ok(())
}
