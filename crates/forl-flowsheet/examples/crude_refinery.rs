//! A refinery that starts from crude: Leona through the crude tower, the vacuum tower and a coker, and what the towers make of it through the units of
//! `published_refinery.rs` (RC-33.51, RC-33.54, RC-33.57).
//!
//! ```text
//!                 ┌─► gas ──────┐
//!                 │             ├─► drum ─► gas
//! crude, steam ─► tower ─► naphtha ─┘ └─► dehexanizer ─► light naphtha
//!                 │                             └─► reformer and all behind it ─► LPG, reformates, hydrogen
//!                 ├─► kerosene
//!                 ├─► light diesel, diesel, gas oil ─► hydrotreater and all behind it ─► clean diesel
//!                 └─► residue, steam ─► vacuum tower ─► light and heavy vacuum gas oil
//!                                             └─► vacuum residue ─► coker ─► coke, gas, naphtha, gas oil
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
//! - **The vacuum tower** is Luján de Cuyo's (Hanson and Martin 2002) with its flash zone, its steam and its cut points: `forl_flowsheet::crude_tower` once
//!   more, with what the crude tower leaves in each slice of its residue. Leona's assay ends below its last cut point. How the residue is divided stands in
//!   `leona`. Oil that would leave with the gas goes to the light gas oil, and no oil cracks.
//! - **The coker** runs like the first of the refineries that the University of Tulsa prints: 925 °F at the furnace's outlet and 20 psig in the drums. Its
//!   yields, its coke and its gas are what the university measured, and its liquids get what is left: `forl_flowsheet::coker`.
//! - The furnaces of both towers, the desalter, a preheat train and the ejectors are not here, nor any unit for the vacuum gas oils and for what the coker
//!   makes.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv; the assumptions in this file and in `joints` are invented)

#[path = "../../forl-unitops/tests/crude/mod.rs"]
mod crude;
#[path = "../tests/leona/mod.rs"]
pub mod leona;
#[allow(dead_code)]
#[path = "published_refinery.rs"]
pub mod refinery;
#[path = "../../forl-unitops/tests/vacuum/mod.rs"]
pub mod vacuum;

use forl_flowsheet::coker::GRAVITY;
use forl_flowsheet::coker::kernel::{CokerKernel, CokerOperation, CokerRun, Makes};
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
use forl_thermo_bridge::records::{HeatRecord, graphite, propylene};
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3};
use forl_unitops::crude::tower::Tower;
use refinery::{
    Basis, Case, DIESEL, ExampleError, H2, H2S, HOUR, Kernels, More, Outcome, SULFUR_PPMW, Site,
    Units, WATER, Wiring, bed_operation, id, joints, kmol, plant, port, run_on, settle,
};
use std::collections::BTreeMap;
use std::time::Instant;

/// Amine circuits side by side. Less sulfur comes than in the other refinery.
const AMINE_TRAINS: f64 = 2.0;
/// The crude comes at 30 °C.
const CRUDE_K: f64 = 303.15;

/// As in `published_refinery.rs`: outlet, inlet, and whether the solver guesses it. The last two lead into the loops.
pub const LINKS: [(&str, usize, &str, usize, bool); 10] = [
    ("TOWER", 0, "OVERHEAD", 0, false),
    ("TOWER", 1, "OVERHEAD", 1, false),
    ("OVERHEAD", 0, "DEHEXANIZER", 0, false),
    ("TOWER", 3, "DIESELS", 0, false),
    ("TOWER", 4, "DIESELS", 1, false),
    ("TOWER", 5, "DIESELS", 2, false),
    ("TOWER", 6, "VACUUM", 0, false),
    ("VACUUM", 4, "COKER", 0, false),
    ("DEHEXANIZER", 0, "NAPHTHA", 0, false),
    ("DIESELS", 0, "HYDROTREATER", 0, false),
];

pub const FEEDS: [(&str, &str, usize); 3] = [
    ("crude", "TOWER", 0),
    ("tower steam", "TOWER", 1),
    ("vacuum steam", "VACUUM", 1),
];

/// The network knows no gas as heavy as the vacuum tower's oils, so its first two stay empty.
pub const PRODUCTS: [(&str, &str, usize); 13] = [
    ("crude unit gas", "OVERHEAD", 1),
    ("light naphtha", "DEHEXANIZER", 1),
    ("kerosene", "TOWER", 2),
    ("tower water", "TOWER", 7),
    ("vacuum gas", "VACUUM", 0),
    ("vacuum naphtha", "VACUUM", 1),
    ("light vacuum gas oil", "VACUUM", 2),
    ("heavy vacuum gas oil", "VACUUM", 3),
    ("vacuum water", "VACUUM", 5),
    ("coke", "COKER", 0),
    ("coker gas", "COKER", 1),
    ("coker naphtha", "COKER", 2),
    ("coker gas oil", "COKER", 3),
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

/// What the coker makes stands behind Leona's cuts: three that only their elements describe, and propylene for all olefins.
pub fn makes() -> Makes {
    let behind = heavy(leona::HEAVY.end() + 1).0;
    let [coke, naphtha, gas_oil, propylene] = [0, 1, 2, 3].map(|n| ComponentIx(behind + n));
    let paraffin = |n| lump(Lump::Paraffin(n));
    let [methane, ethane, propane] = [1, 2, 3].map(paraffin);
    let [butane, pentane, hexane] = [4, 5, 6].map(paraffin);
    Makes {
        coke,
        naphtha,
        gas_oil,
        gases: [
            H2, methane, ethane, propane, butane, pentane, hexane, propylene,
        ],
        hydrogen_sulfide: H2S,
    }
}

/// Graphite's heat capacity as a line between 300 and 700 K, per 8.314 kg like the oils'.
fn coke_heat() -> HeatRecord {
    let [low, high] = [300.0, 700.0];
    let per_kg = |kelvin| graphite().heat_capacity(kelvin).unwrap() / 0.012_011;
    let slope = (per_kg(high) - per_kg(low)) / (high - low);
    HeatRecord::line(per_kg(low) - slope * low, slope, [low, high]).unwrap()
}

/// Where the middle of the coker's naphtha boils, between the 113 and 400 °F of the University of Tulsa's cut, and that of the oil behind it, at 700 °F.
const COKER_LIQUIDS_C: [f64; 2] = [125.0, 371.0];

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
    let [naphtha, gas_oil] = [0, 1].map(|i| leona::heat_record(GRAVITY[i], COKER_LIQUIDS_C[i]));
    let more = More {
        oils: vec![
            ("coke".into(), coke_heat()),
            ("coker-naphtha".into(), naphtha),
            ("coker-gas-oil".into(), gas_oil),
        ],
        gases: vec![("C3H6".into(), vec![(1, 6), (6, 3)], propylene())],
    };
    Basis::with_more("crude-refinery", b"leona-v2", oils.collect(), more)
}

/// An hour of all steam that a tower and its strippers take.
fn steam(basis: &Basis, tower: &CrudeOperation) -> ProcessStream {
    // Kilograms in a kilomole of water.
    let molar = 2.0 * 1.008 + 15.999;
    basis.stream(
        basis.molecules([(WATER, tower.steam_kg_h() / molar)]),
        tower.tower.steam_k,
        tower.pascal,
        CaloricPhase::Vapor,
    )
}

/// An hour of the crude.
fn crude_oil(basis: &Basis, pascal: f64) -> ProcessStream {
    let rows = leona::amounts(lump, heavy);
    let inventory = StreamInventory::new(&basis.layout, rows, []).unwrap();
    // The network knows no liquid butane.
    let phase = |ix: Option<ComponentIx>| match ix {
        Some(ix) if ix == lump(Lump::Paraffin(4)) => CaloricPhase::Vapor,
        _ => CaloricPhase::Liquid,
    };
    let (layout, weights) = (&basis.layout, &basis.weights);
    let priced = basis
        .caloric
        .evaluate_mixed(layout, &inventory, weights, CRUDE_K, pascal, phase);
    ProcessStream {
        enthalpy: priced.unwrap().enthalpy,
        inventory,
    }
}

fn operation(tower: Tower) -> CrudeOperation {
    CrudeOperation {
        tower,
        cooled_k: joints::COOLED_K,
        pascal: 1e5,
        water: WATER,
        interval: HOUR,
    }
}

/// The crude tower and the vacuum tower behind it, what comes to them from outside, and what each did. Then the coker, which gets the last residue.
pub struct Towers<'a> {
    pub kernels: [CrudeTowerKernel<'a>; 2],
    pub feeds: BTreeMap<Port, ProcessStream>,
    pub runs: [CrudeRun; 2],
    pub coker: CokerKernel<'a>,
}

/// Carbon residue of a stream of Leona's cuts, wt%. It adds up by weight, and no stream tells it.
pub fn carbon_residue(basis: &Basis, stream: &ProcessStream) -> f64 {
    let masses = stream
        .inventory
        .cut_masses_fg(&basis.layout, &basis.weights)
        .unwrap();
    let cuts = leona::cuts();
    let there = leona::HEAVY.map(|number| {
        let femtograms = masses.get(&heavy(number)).copied().unwrap_or(0);
        femtograms as f64 * cuts[number].holds[4]
    });
    there.sum::<f64>() / masses.values().sum::<i128>() as f64
}

/// A delayed coker for a residue of Leona, run like refinery 1 of the University of Tulsa's report.
pub fn coker<'a>(basis: &'a Basis, feed: &ProcessStream) -> Result<CokerKernel<'a>, ModelError> {
    let of = |quantity: &str| plant::plant("coker/tulsa-refinery-1", quantity);
    let operation = CokerOperation {
        carbon_residue: carbon_residue(basis, feed),
        outlet_k: (of("drum_temperature_100F_below_feed") + 100.0 - 32.0) / 1.8 + 273.15,
        // 20 psig in bar.
        drum_barg: 20.0 * 0.068_947_572_931_683_6,
        cooled_k: joints::COOLED_K,
        pascal: 1e5,
    };
    let (weights, caloric) = (&basis.weights, &basis.caloric);
    CokerKernel::new(
        &basis.card("coker:l1"),
        &basis.layout,
        makes(),
        operation,
        weights,
        caloric,
    )
}

/// The vacuum tower is built from the crude tower's run, which knows where each component of the residue still boils.
pub fn towers(basis: &Basis) -> Result<Towers<'_>, ModelError> {
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let kernel = |card, crude, tower| {
        CrudeTowerKernel::new(&basis.card(card), crude, operation(tower), weights, caloric)
    };
    let heavy = leona::crude(lump, heavy, Known::AsHeavy);
    let first = kernel("crude-tower:l1", heavy, leona::tower())?;
    let inlets = [
        crude_oil(basis, first.operation().pascal),
        steam(basis, first.operation()),
    ];
    let run = first.evaluate_with_report(layout, &inlets, &[])?;
    let residue = first.residue(&run, Known::AsHeavy)?;
    let tower = leona::vacuum_tower(residue.slices());
    let second = kernel("vacuum-tower:l1", residue, tower)?;
    let below = [
        run.output.outlets[6].clone(),
        steam(basis, second.operation()),
    ];
    let vacuum = second.evaluate_with_report(layout, &below, &[])?;
    let coker = coker(basis, &vacuum.output.outlets[4])?;
    let [crude, tower_steam] = inlets;
    let [_, vacuum_steam] = below;
    Ok(Towers {
        kernels: [first, second],
        feeds: BTreeMap::from([
            (port("TOWER", 0), crude),
            (port("TOWER", 1), tower_steam),
            (port("VACUUM", 1), vacuum_steam),
        ]),
        runs: [run, vacuum],
        coker,
    })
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
    pub vacuum: Published<CrudeTowerKernel<'a>>,
    pub coker: Published<CokerKernel<'a>>,
    pub overhead: Published<DrumKernel<'a>>,
    pub dehexanizer: Published<ColumnKernel<'a>>,
    diesels: MapError<Mixer, fn(forl_flowsheet::network::NetworkKernelError) -> ExampleError>,
}

impl<'a> Front<'a> {
    pub fn new(
        basis: &'a Basis,
        [tower, vacuum]: [CrudeTowerKernel<'a>; 2],
        coker: CokerKernel<'a>,
    ) -> Self {
        let (weights, caloric) = (&basis.weights, &basis.caloric);
        let model = ExampleError::Model as fn(ModelError) -> ExampleError;
        let top_pa = tower.operation().tower.top_pa;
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
            vacuum: MapError::new(vacuum, model),
            coker: MapError::new(coker, model),
            overhead: MapError::new(drum.unwrap(), model),
            dehexanizer: MapError::new(column.unwrap(), model),
            diesels: MapError::new(mixer.unwrap(), ExampleError::Network),
        }
    }

    fn kernels(&self) -> Kernels<'_> {
        BTreeMap::from([
            (id("TOWER"), &self.tower as _),
            (id("VACUUM"), &self.vacuum as _),
            (id("COKER"), &self.coker as _),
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
    /// Both towers, coker, drum, dehexanizer and mixer.
    pub first: FlowsheetResult,
    /// The two towers once more, with what their stages and products hold.
    pub tower: CrudeRun,
    pub vacuum: CrudeRun,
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
    let towers = towers(basis).map_err(|error| RunError::Kernel {
        unit: id("TOWER"),
        source: ExampleError::Model(error),
    })?;
    let (feeds, [tower, vacuum]) = (towers.feeds, towers.runs);
    let front = Front::new(basis, towers.kernels, towers.coker);
    let nothing = refinery::nothing();
    let first = settle(basis, WIRING, &front.kernels(), &feeds, &nothing, &case)?;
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
        vacuum,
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
    lines.push(vacuum_line(basis, whole));
    lines.push(coker_line(basis, whole));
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

/// The vacuum tower, and what its heavy gas oil holds.
fn vacuum_line(basis: &Basis, whole: &Whole<'_>) -> refinery::Line {
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let run = &whole.vacuum;
    let operation = whole.front.vacuum.inner().operation();
    let celsius = |stage: usize| run.tower.stages[stage].kelvin - 273.15;
    let volume = |kg_h: &[f64]| -> f64 {
        let each = kg_h.iter().zip(&run.slices.gravity);
        each.map(|(kg, gravity)| kg / gravity).sum()
    };
    let falls = &run.tower.stages[operation.tower.trays - 1].liquid;
    let oil = &run.output.outlets[3];
    let elements = oil.inventory.elements(&basis.layout).unwrap();
    // Grams per mole of what is counted in nanomoles, over the oil's weight in tonnes.
    let part =
        |z: usize, grams: f64| elements.atoms_nmol[z] as f64 / 1e15 * grams / tonnes(basis, oil);
    refinery::Line {
        unit: "VACUUM",
        model: "the vacuum tower of docs/twin.md in the network's components",
        level: 1,
        values: vec![
            ("light_gas_oil_c", celsius(vacuum::LIGHT)),
            ("heavy_gas_oil_c", celsius(vacuum::HEAVY)),
            ("flash_zone_c", celsius(vacuum::TRAYS)),
            (
                "overflash_vol_percent_of_the_feed",
                100.0 * volume(falls) / volume(&run.slices.kg_h),
            ),
            ("oil_that_would_leave_with_the_gas_kg_h", run.moved_kg[2]),
            ("top_mw", megawatts(run.tower.condenser_j_h)),
            (
                "heavy_pumparound_mw",
                megawatts(operation.tower.pumparounds[0].heat_j_h),
            ),
            ("heat_mw", megawatts(run.output.heat_into_unit_j as f64)),
            ("heavy_gas_oil_sulfur_wt_percent", 100.0 * part(16, 32.06)),
            ("heavy_gas_oil_nitrogen_ppmw", 1e6 * part(7, 14.007)),
            ("heavy_gas_oil_vanadium_ppmw", 1e6 * part(23, 50.942)),
            ("heavy_gas_oil_nickel_ppmw", 1e6 * part(28, 58.693)),
        ],
        seconds: 0.0,
    }
}

/// The coker once more, with what it makes of each element.
pub fn coked(basis: &Basis, whole: &Whole<'_>) -> CokerRun {
    let kernel = whole.front.coker.inner();
    let feed = whole.inlets("COKER");
    kernel
        .evaluate_with_report(&basis.layout, &feed, &[])
        .unwrap()
}

/// Wt% of an element in a stream. `grams` in a mole of it.
pub fn percent(basis: &Basis, stream: &ProcessStream, z: usize, grams: f64) -> f64 {
    let elements = stream.inventory.elements(&basis.layout).unwrap();
    // Nanomoles to tonnes.
    100.0 * elements.atoms_nmol[z] as f64 / 1e15 * grams / tonnes(basis, stream)
}

fn coker_line(basis: &Basis, whole: &Whole<'_>) -> refinery::Line {
    let run = coked(basis, whole);
    let [coke, gas, naphtha, gas_oil] = &run.output.outlets[..] else {
        unreachable!("a coker makes four products");
    };
    let operation = whole.front.coker.inner().operation();
    let hydrogen = |stream| percent(basis, stream, 1, 1.008);
    let sulfur = |stream| percent(basis, stream, 16, 32.06);
    refinery::Line {
        unit: "COKER",
        model: "the delayed coker of docs/twin.md in the network's components",
        level: 1,
        values: vec![
            ("feed_carbon_residue_wt_percent", operation.carbon_residue),
            ("coke_t_h", tonnes(basis, coke)),
            ("gas_t_h", tonnes(basis, gas)),
            ("naphtha_t_h", tonnes(basis, naphtha)),
            ("gas_oil_t_h", tonnes(basis, gas_oil)),
            ("coke_sulfur_wt_percent", sulfur(coke)),
            ("coke_vanadium_ppmw", 1e4 * percent(basis, coke, 23, 50.942)),
            ("naphtha_hydrogen_wt_percent", hydrogen(naphtha)),
            ("naphtha_sulfur_wt_percent", sulfur(naphtha)),
            ("gas_oil_hydrogen_wt_percent", hydrogen(gas_oil)),
            ("gas_oil_sulfur_wt_percent", sulfur(gas_oil)),
            (
                "hydrogen_beyond_oils_of_their_density_wt_percent",
                run.products.shift,
            ),
            ("heat_mw", run.output.heat_into_unit_j as f64 / 3600.0 / 1e6),
        ],
        seconds: 0.0,
    }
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
