//! A refinery that starts from crude: Leona through the crude tower, the vacuum tower, a catalytic cracker, a coker and a gas plant, and what the crude
//! tower makes of it through the units of `site/refinery` (RC-33.51, RC-33.54, RC-33.57, RC-33.60, RC-33.68).
//!
//! ```text
//!                 ┌─► gas ──────┐
//!                 │             ├─► drum ─► gas
//! crude, steam ─► tower ─► naphtha ─┘ └─► dehexanizer ─► light naphtha
//!                 │                             └─► reformer and all behind it ─► LPG, reformates, hydrogen
//!                 ├─► kerosene
//!                 ├─► light diesel, diesel, gas oil ─► hydrotreater and all behind it ─► clean diesel
//!                 └─► residue, steam ─► vacuum tower ─► light and heavy vacuum gas oil
//!                                             │              └─► with air and steam ─► cracker ─► flue gas
//!                                             │                                           └─► gas, gasoline, cycle oils ─┐
//!                                             └─► vacuum residue ─► coker ─► coke, naphtha, gas oil                      │
//!                                                                     └─► gas ─► gas plant ◄─────────────────────────────┘
//!                                                                                   ├─► LPG, gasoline, cycle oils
//!                                                                                   └─► dry gas ─► washed, burned: `own_gas.rs`
//! ```
//!
//! `site/refinery` buys the naphtha and the diesel that two plants printed, and its units are held against those plants. Here the same units get what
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
//! - **The naphtha's hydrotreater** has nothing to do here but to take heat and hydrogen. Leona's naphthas hold up to 0.06% sulfur, which the network's
//!   lumps do not know. It runs behind the network, in `naphtha_treater.rs` (RC-33.72), and the reformer gets the naphtha as it was.
//! - **The vacuum tower** is Luján de Cuyo's (Hanson and Martin 2002) with its flash zone, its steam and its cut points: `forl_flowsheet::crude_tower` once
//!   more, with what the crude tower leaves in each slice of its residue. Leona's assay ends below its last cut point. How the residue is divided stands in
//!   `crudes`. Oil that would leave with the gas goes to the light gas oil, and no oil cracks.
//! - **The coker** runs like the first of the refineries that the University of Tulsa prints: 925 °F at the furnace's outlet and 20 psig in the drums. Its
//!   yields, its coke and its gas are what the university measured, and its liquids get what is left: `forl_flowsheet::coker`.
//! - **The cracker** stands at the middle of 35 dated runs of the one in Burgas (Stratiev and others 2023): preheat, riser, flue gas, gas and the gasoline's
//!   part of the liquids. How much coke it burns on Leona's oils follows from its own heat: `forl_flowsheet::cracker`. Its air leaves as much oxygen as in
//!   another plant's flue gas, 2.8%, and steam and air come as hot as there (Pashikanti 2011).
//! - **The gas plant** has the towers of a refinery in China whose products FORL was held against (Sun and others 2023), and its oils boil like those of an
//!   American cracker (Pashikanti 2011): `gas_plant.rs`.
//! - **The preheat train** warms the crude with what leaves both towers: `preheat.rs`. It works inside the towers' heat, so the books of the network know
//!   nothing of it: they take in every product at 38 °C. The network's `heat_mw` of a tower is the same with and without it.
//! - **Its own gas** goes to its heaters and boilers since RC-33.70, washed: the dry gas, the stabilizer's vapor and the tail gas of the hydrogen purifier.
//!   That runs behind the network, in `own_gas.rs`, so the network still lists the three among what leaves it.
//! - **Eight machines** give the gas its pressure since RC-33.74 and fourteen pumps lift the liquids since RC-33.75. None of its streams
//!   changes by that: `gas_machines.rs`, `pumps.rs`.
//! - **What is too warm** gives its heat to water since RC-33.78, and a tower with fans cools that: `cooling.rs`. Two places are too cold for water. A loop
//!   of propane cools them since RC-33.83: `cold.rs`. The fans of heaters and boilers are not here.
//! - The ejectors are not here, nor any unit for the coker's liquids. The LPG keeps its hydrogen sulfide, because no amine unit stands behind it.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv; the assumptions in this file and in `joints` are invented)

pub mod alkylation;
pub mod border;
pub mod coils;
pub mod cold;
pub mod condensing;
pub mod cooling;
pub mod crude;
pub mod crudes;
pub mod deaerator;
pub mod desalter;
pub mod gas_machines;
pub mod gas_plant;
pub mod isomerization;
pub mod naphtha_treater;
pub mod own_gas;
pub mod polymerization;
pub mod preheat;
pub mod pumps;
pub mod refinery;
pub mod sulfur;
pub mod tail_gas;
pub mod vacuum;
pub mod vectors;
pub mod warmth;
pub mod weeping;

use crudes::Assay;
use forl_assay::viscosity::{self, Between};
use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_flowsheet::coker::GRAVITY;
use forl_flowsheet::coker::kernel::{CokerKernel, CokerOperation, CokerRun, Makes};
use forl_flowsheet::cracker;
use forl_flowsheet::cracker::heat::{Air, Cracking, GRAVITY as CRACKED, MORE_J_KG, molecules};
use forl_flowsheet::cracker::kernel::{CrackerKernel, CrackerOperation, CrackerRun};
use forl_flowsheet::cracker::regenerator::OXYGEN_IN_AIR;
use forl_flowsheet::crude_tower::{CrudeOperation, CrudeRun, CrudeTowerKernel, Known};
use forl_flowsheet::drum::Drum;
use forl_flowsheet::drum::kernel::DrumKernel;
use forl_flowsheet::gas_plant::kernel::{GasPlantKernel, GasPlantRun};
use forl_flowsheet::light_column::kernel::{ColumnKernel, Cut, Duty, Feed};
use forl_flowsheet::light_column::{Efficiency, Trays};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::GasData;
use forl_flowsheet::network::hydrocarbons::Hydrocarbons;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::published::hydrotreater::{BedOperation, NORMAL_M3_MOL};
use forl_flowsheet::network::{
    ComponentIx, ComponentKind, FlowEnthalpyPort, MapError, Mixer, PassportId, ProcessStream,
    StreamInventory,
};
use forl_flowsheet::oils::{Books, Oils};
use forl_flowsheet::staged::Settled;
use forl_flowsheet::{FeedFloor, FlowsheetResult, Port, RunError};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_thermo_bridge::records::{
    GAS_CONSTANT, HeatRecord, cis_2_butene, graphite, isobutane, isobutene, pentene, propylene,
    trans_2_butene,
};
use forl_thermo_bridge::sulfur::liquid_record;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{self, Cuts, WATER_KG_M3};
use forl_unitops::crude::tower::Tower;
use forl_unitops::hydrotreater::HdsKinetics;
use forl_unitops::l0::{
    ConversionChannel, L0ConversionCard, L0ConversionError, L0Mode, L0Variable,
};
use refinery::{
    Basis, CO2, Case, DIESEL, ExampleError, H2, H2S, HOUR, Kernels, More, N2, O2,
    OIL_OVER_CATALYST, Outcome, SO2, SULFUR_PPMW, Site, Units, WATER, Wiring, bed_operation, id,
    joints, kmol, plant, port, run_on, settle_above,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

/// Amine circuits side by side. Less sulfur comes than in the other refinery.
const AMINE_TRAINS: f64 = 2.0;
/// The crude comes at 30 °C.
pub const CRUDE_K: f64 = 303.15;
pub const ZERO_K: f64 = 273.15;
/// The cracker in Burgas.
const CRACKER_RUNS: &str = include_str!("../../../../tests/fixtures/plant/cracker_runs.tsv");

/// As in `site/refinery`: outlet, inlet, and whether the solver guesses it. The last two lead into the loops.
pub const LINKS: [(&str, usize, &str, usize, bool); 17] = [
    ("TOWER", 0, "OVERHEAD", 0, false),
    ("TOWER", 1, "OVERHEAD", 1, false),
    ("OVERHEAD", 0, "DEHEXANIZER", 0, false),
    ("TOWER", 3, "DIESELS", 0, false),
    ("TOWER", 4, "DIESELS", 1, false),
    ("TOWER", 5, "DIESELS", 2, false),
    ("TOWER", 6, "VACUUM", 0, false),
    ("VACUUM", 4, "COKER", 0, false),
    ("VACUUM", 2, "GASOILS", 0, false),
    ("VACUUM", 3, "GASOILS", 1, false),
    ("GASOILS", 0, "CRACKER", 0, false),
    ("CRACKER", 0, "GASPLANT", 0, false),
    ("COKER", 1, "GASPLANT", 1, false),
    ("CRACKER", 1, "GASPLANT", 2, false),
    ("CRACKER", 2, "GASPLANT", 3, false),
    ("DEHEXANIZER", 0, "NAPHTHA", 0, false),
    ("DIESELS", 0, "HYDROTREATER", 0, false),
];

pub const FEEDS: [(&str, &str, usize); 6] = [
    ("crude", "TOWER", 0),
    ("tower steam", "TOWER", 1),
    ("crude water", "TOWER", 2),
    ("vacuum steam", "VACUUM", 1),
    ("cracker air", "CRACKER", 1),
    ("cracker steam", "CRACKER", 2),
];

/// The network knows no gas as heavy as the vacuum tower's oils, so its first two stay empty.
pub const PRODUCTS: [(&str, &str, usize); 17] = [
    ("crude unit gas", "OVERHEAD", 1),
    ("light naphtha", "DEHEXANIZER", 1),
    ("kerosene", "TOWER", 2),
    ("tower water", "TOWER", 7),
    ("vacuum gas", "VACUUM", 0),
    ("vacuum naphtha", "VACUUM", 1),
    ("vacuum water", "VACUUM", 5),
    ("coke", "COKER", 0),
    ("coker naphtha", "COKER", 2),
    ("coker gas oil", "COKER", 3),
    ("dry gas", "GASPLANT", 0),
    ("cracked LPG", "GASPLANT", 1),
    ("cracked gasoline", "GASPLANT", 2),
    ("cycle oils", "GASPLANT", 3),
    ("cracker flue gas", "CRACKER", 3),
    ("cracker water", "CRACKER", 4),
    ("metals on the catalyst", "CRACKER", 5),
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
    ComponentIx(DIESEL.0 + (number - crudes::HEAVY.start()) as u32)
}

/// What stands behind Leona's cuts: coke, coker naphtha and coker gas oil, gasoline, cycle oils and metals of the cracker, of which only the elements are
/// known, and then the gases of [`gases`].
fn behind(number: u32) -> ComponentIx {
    ComponentIx(heavy(crudes::HEAVY.end() + 1).0 + number)
}

/// How many of them come before the gases.
const OILS_BEHIND: u32 = 6;

/// The gases that the loops do not have.
fn gases() -> Vec<refinery::Gas> {
    let gas = |name: &str, carbon, hydrogen, record| {
        let atoms = vec![(1, hydrogen), (6, carbon)];
        (name.to_owned(), atoms, record)
    };
    let ethylene = GasData::gri30().unwrap().record("C2H4").unwrap();
    vec![
        gas("propylene", 3, 6, propylene()),
        gas("ethylene", 2, 4, ethylene),
        gas("isobutane", 4, 10, isobutane()),
        gas("isobutene", 4, 8, isobutene()),
        gas("cis-2-butene", 4, 8, cis_2_butene()),
        gas("trans-2-butene", 4, 8, trans_2_butene()),
        gas("1-pentene", 5, 10, pentene()),
    ]
}

/// A unit's card of level 0 by its row in `registries/unit_cards.toml`. Of what a reaction takes, `drives` picks the one that decides how far it goes.
pub(crate) fn conversion_card(
    basis: &refinery::Basis,
    id: &str,
    component: impl Fn(&str) -> ComponentIx,
    drives: impl Fn(&str) -> bool,
    variables: Vec<L0Variable>,
    mode: L0Mode,
    parts: u64,
) -> Result<L0ConversionCard, L0ConversionError> {
    let card = refinery::cards().get(id).expect("a row of the table");
    let matrix = card.reactions().expect("a row with reactions");
    let accounts = matrix.species().iter().enumerate();
    let mut accounts: Vec<_> = accounts
        .map(|(at, one)| (component(one.species.as_str()), at))
        .collect();
    accounts.sort();
    let columns = matrix.reactions().iter().map(|reaction| ReactionColumn {
        index: reaction.index,
        coefficients: accounts
            .iter()
            .map(|account| reaction.coefficients[account.1])
            .collect(),
    });
    let columns = columns.collect();
    let channels = (0..).zip(&card.row().reactions).map(|(reaction, row)| {
        let taken = row.coefficients.iter().filter(|one| *one.1 < 0);
        let mut driver = taken.map(|one| one.0.as_str()).filter(|&one| drives(one));
        let driver = driver.next().expect("a driver in each reaction");
        ConversionChannel {
            reaction,
            driver: ReactionCoordinate::Species(component(driver)),
        }
    });
    let channels = channels.collect();
    let accounts = accounts
        .iter()
        .map(|account| ReactionCoordinate::Species(account.0));
    let accounts = accounts.collect();
    let reactions = AttributedReactionCard::admit_in_layout(
        card.card().clone(),
        &basis.layout,
        accounts,
        columns,
    );
    L0ConversionCard::new(
        &basis.layout,
        reactions.expect("reactions that balance"),
        variables,
        vec![mode],
        channels,
        Vec::new(),
        parts,
    )
}

/// Liquid sulfur, S8, behind all gases.
pub fn sulfur_ix() -> ComponentIx {
    behind(OILS_BEHIND + gases().len() as u32)
}

/// What the coker makes. Propylene stands for all its olefins.
pub fn makes() -> Makes {
    let [coke, naphtha, gas_oil, propylene] = [0, 1, 2, OILS_BEHIND].map(behind);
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

/// What the cracker takes and makes.
pub fn cracked() -> cracker::kernel::Makes {
    let [methane, ethane, propane, butane] = [1, 2, 3, 4].map(|n| lump(Lump::Paraffin(n)));
    let others: [ComponentIx; 7] = std::array::from_fn(|n| behind(OILS_BEHIND + n as u32));
    let [
        propylene,
        ethylene,
        isobutane,
        isobutene,
        cis,
        trans,
        pentene,
    ] = others;
    cracker::kernel::Makes {
        gasoline: behind(3),
        cycle_oils: behind(4),
        metals: behind(5),
        gases: [
            H2, methane, ethane, ethylene, propane, propylene, butane, isobutane, isobutene, cis,
            trans, pentene,
        ],
        hydrogen_sulfide: H2S,
        oxygen: O2,
        nitrogen: N2,
        water: WATER,
        carbon_dioxide: CO2,
        sulfur_dioxide: SO2,
    }
}

/// A cracked oil as the cracker's balance counts it: warmed by the Bureau's law, and with what it holds beyond the law for its elements. Per 8.314 kg.
fn cracked_oil(gravity: f64) -> HeatRecord {
    let [low, high] = [300.0, 700.0];
    let [first, last] = [low, high].map(|kelvin| cuts::heat(kelvin, gravity).liquid_slope);
    let slope = (last - first) / (high - low);
    let line = HeatRecord::line(first - slope * low, slope, [low, high]).unwrap();
    line.raised(MORE_J_KG * GAS_CONSTANT)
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

/// The site on Leona, the crude that it was built for.
pub fn basis() -> Basis {
    basis_of(crudes::leona().clone())
}

/// The site on any crude or mixture of [`crudes`].
pub fn basis_of(crude: Arc<Assay>) -> Basis {
    let name = crude.name().to_owned();
    let oils = crudes::HEAVY.map(|number| {
        let cut = crude.cuts()[number];
        let boils_c = (cut.from_c + cut.to_c) / 2.0;
        (
            format!("{name}-{number}"),
            crudes::heat_record(cut.gravity, boils_c),
        )
    });
    let [naphtha, gas_oil] = [0, 1].map(|i| crudes::heat_record(GRAVITY[i], COKER_LIQUIDS_C[i]));
    let [gasoline, cycle_oils] = cracker::heat::GRAVITY.map(cracked_oil);
    // The metals are as warm as the catalyst that they lie on.
    let catalyst = 1e3 * plant::plant("cracker/ali-rohani", "catalyst_heat_capacity");
    let catalyst = HeatRecord::line(catalyst, 0.0, [300.0, 700.0]).unwrap();
    let oils_behind = vec![
        ("coke".into(), coke_heat()),
        ("coker-naphtha".into(), naphtha),
        ("coker-gas-oil".into(), gas_oil),
        ("cracked-gasoline".into(), gasoline),
        ("cycle-oils".into(), cycle_oils),
        ("catalyst-metals".into(), catalyst),
    ];
    assert_eq!(oils_behind.len(), OILS_BEHIND as usize);
    let more = More {
        oils: oils_behind,
        gases: gases(),
        liquids: vec![("S8".into(), vec![(16, 8)], liquid_record(8.0))],
    };
    let revision = format!("{name}-v3");
    let oils = oils.collect();
    let mut basis = Basis::with_more("crude-refinery", revision.as_bytes(), oils, more);
    basis.crude = Some(crude);
    basis
}

/// What the site distils.
pub fn assay(basis: &Basis) -> &Assay {
    basis.crude.as_ref().expect("a site with a crude")
}

/// Kilograms in a kilomole of water.
const WATER_KG: f64 = 2.0 * 1.008 + 15.999;

/// An hour of all steam that a tower and its strippers take.
fn steam(basis: &Basis, tower: &CrudeOperation) -> ProcessStream {
    basis.stream(
        basis.molecules([(WATER, tower.steam_kg_h() / WATER_KG)]),
        tower.tower.steam_k,
        tower.pascal,
        CaloricPhase::Vapor,
    )
}

/// An hour of the water that the desalter leaves in the crude. It comes as warm as the crude does in these books, which know no train.
fn crude_water(basis: &Basis, tower: &CrudeOperation) -> ProcessStream {
    let water = basis.molecules([(WATER, tower.water_kg_h() / WATER_KG)]);
    basis.stream(water, CRUDE_K, tower.pascal, CaloricPhase::Liquid)
}

/// An hour of the crude, at a share of its usual flow.
fn crude_oil(basis: &Basis, pascal: f64, share: f64) -> ProcessStream {
    let rows = crudes::amounts(assay(basis), share, lump, heavy);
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

fn operation(tower: Tower, feed_water: bool) -> CrudeOperation {
    CrudeOperation {
        tower,
        cooled_k: joints::COOLED_K,
        pascal: 1e5,
        water: WATER,
        feed_water,
        interval: HOUR,
    }
}

/// The crude tower and the vacuum tower behind it, what comes to them from outside, and what each did. Then the coker, which gets the last residue, and the
/// cracker, which gets both gas oils together.
pub struct Towers<'a> {
    pub kernels: [CrudeTowerKernel<'a>; 2],
    /// Also the cracker's air and steam.
    pub feeds: BTreeMap<Port, ProcessStream>,
    pub runs: [CrudeRun; 2],
    pub coker: CokerKernel<'a>,
    pub cracker: CrackerKernel<'a>,
}

/// Kilograms of each of the crude's heavy cuts in a stream.
fn heavy_kg<'a>(basis: &'a Basis, stream: &StreamInventory) -> Vec<(&'a crudes::Cut, f64)> {
    let masses = stream.cut_masses_fg(&basis.layout, &basis.weights).unwrap();
    let kilograms = |number| masses.get(&heavy(number)).copied().unwrap_or(0) as f64 / 1e18;
    let cuts = assay(basis).cuts().iter().enumerate();
    let there = cuts.filter(|(number, _)| crudes::HEAVY.contains(number));
    there
        .map(|(number, cut)| (cut, kilograms(number)))
        .collect()
}

/// Carbon residue of a stream of the crude's cuts, wt%. It adds up by weight, and no stream tells it.
pub fn carbon_residue(basis: &Basis, stream: &ProcessStream) -> f64 {
    let cuts = heavy_kg(basis, &stream.inventory).into_iter();
    let there: f64 = cuts.map(|(cut, kg)| kg * cut.holds[4]).sum();
    there / 1e3 / tonnes(basis, stream)
}

/// Specific gravity of a stream of the crude's cuts. Their volumes add up, and what boils below them is left out: a few hundredths of a percent.
pub fn gravity(basis: &Basis, stream: &StreamInventory) -> f64 {
    let cuts = heavy_kg(basis, stream);
    let volume: f64 = cuts.iter().map(|(cut, kg)| kg / cut.gravity).sum();
    cuts.iter().map(|(_, kg)| kg).sum::<f64>() / volume
}

/// What an hour changes. The default changes nothing: that is the refinery of `docs/twin.md`.
#[derive(Clone, Copy, Debug)]
pub struct Hour {
    /// The crude's flow over its usual one. Every other flow of the two towers goes with it, and so does the natural gas of the steam reformer.
    pub crude: f64,
    /// The kerosene's flow over its usual one. What is not drawn of it goes to the vacuum tower with the residue.
    pub kerosene: f64,
    /// The diesel's flow over its usual one.
    pub diesel: f64,
    /// The flow of the tower's gas oil, its lowest side product, over its usual one.
    pub gas_oil: f64,
    /// Which run of the cracker in Burgas, from 0. None: how it mostly ran.
    pub run: Option<usize>,
}

impl Default for Hour {
    fn default() -> Self {
        Self {
            crude: 1.0,
            kerosene: 1.0,
            diesel: 1.0,
            gas_oil: 1.0,
            run: None,
        }
    }
}

/// A quantity in each run of the cracker in Burgas, in the order of their dates.
pub fn each_run(of: impl Fn(&dyn Fn(&str) -> f64) -> f64) -> Vec<f64> {
    let mut lines = CRACKER_RUNS.lines().map(|line| line.split('\t'));
    let names: Vec<&str> = lines.next().unwrap().collect();
    let each = lines.map(|cells| {
        let cells: Vec<&str> = cells.collect();
        let at = |name: &str| {
            let column = names.iter().position(|n| *n == name).unwrap();
            cells[column].parse().unwrap()
        };
        of(&at)
    });
    each.collect()
}

/// The dates of the runs in Burgas.
pub fn run_dates() -> Vec<&'static str> {
    let lines = CRACKER_RUNS.lines().skip(1);
    lines.map(|line| line.split('\t').nth(1).unwrap()).collect()
}

/// One run in Burgas, or the middle one of all for each quantity by itself.
pub fn of_run(run: Option<usize>, of: impl Fn(&dyn Fn(&str) -> f64) -> f64) -> f64 {
    match run {
        Some(run) => each_run(of)[run],
        None => middle_run(of),
    }
}

/// The middle one of the runs in Burgas, for each quantity by itself.
pub fn middle_run(of: impl Fn(&dyn Fn(&str) -> f64) -> f64) -> f64 {
    let mut all = each_run(of);
    assert!(all.len() % 2 == 1);
    all.sort_by(f64::total_cmp);
    all[all.len() / 2]
}

/// How the cracker of Burgas ran, on an oil of this gravity.
pub fn cracker_operation(feed_gravity: f64, run: Option<usize>) -> CrackerOperation {
    let middle = |quantity: &str| of_run(run, |run| run(quantity));
    let naphtha = middle("naphtha");
    let behind = ["light_cycle_oil", "heavy_cycle_oil", "slurry"].map(middle);
    CrackerOperation {
        feed_gravity,
        preheat_k: middle("feed_c") + ZERO_K,
        outlet_k: middle("outlet_c") + ZERO_K,
        flue_k: middle("dilute_c") + ZERO_K,
        gas: ["dry_gas", "c3", "c4"].map(middle),
        gasoline: naphtha / (naphtha + behind.iter().sum::<f64>()),
        cooled_k: joints::COOLED_K,
        pascal: 1e5,
    }
}

/// A cracker for an oil of the crude, with an hour of its air and its steam.
pub fn cracker<'a>(
    basis: &'a Basis,
    oil: &StreamInventory,
    run: Option<usize>,
) -> Result<(CrackerKernel<'a>, [ProcessStream; 2]), ModelError> {
    let kernel = CrackerKernel::new(
        &basis.unit("card:fcc:l1:coke-from-its-own-heat@1.0.0"),
        &basis.layout,
        cracked(),
        cracker_operation(gravity(basis, oil), run),
        &basis.weights,
        &basis.caloric,
        &GasData::gri30()?,
    )?;
    let of = |quantity: &str| plant::plant("cracker/pashikanti", quantity);
    let [air_k, steam_k] = ["air_temperature", "steam_temperature"].map(|q| of(q) + ZERO_K);
    let per_kg = of_run(run, |run| {
        let steam = run("stripping_steam_kg_h") + run("lift_steam_kg_h");
        steam / 1e3 / run("feed_t_h")
    });
    let elements = oil.elements(&basis.layout).unwrap();
    let kilograms = basis.weights.mass_fg(&elements).unwrap() as f64 / 1e18;
    let steam = per_kg * kilograms / WATER_KG;
    let left = of("flue_gas_o2") / 100.0;
    let air = kernel.air_kmol(&basis.layout, oil, steam, [air_k, steam_k], left)?;
    let air = [(O2, OXYGEN_IN_AIR * air), (N2, (1.0 - OXYGEN_IN_AIR) * air)];
    let stream = |rows: &[(ComponentIx, f64)], kelvin| {
        let inventory = basis.molecules(rows.iter().copied());
        basis.stream(inventory, kelvin, 1e5, CaloricPhase::Vapor)
    };
    let streams = [stream(&air, air_k), stream(&[(WATER, steam)], steam_k)];
    Ok((kernel, streams))
}

/// A delayed coker for a residue of the crude, run like refinery 1 of the University of Tulsa's report.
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
        &basis.unit("card:coker:l1:tulsa-yields@1.0.0"),
        &basis.layout,
        makes(),
        operation,
        weights,
        caloric,
    )
}

/// The vacuum tower is built from the crude tower's run, which knows where each component of the residue still boils.
pub fn towers(basis: &Basis) -> Result<Towers<'_>, ModelError> {
    towers_at(basis, Hour::default())
}

/// Side products of the crude tower, from its top. What more of one is drawn, the residue lacks.
const KEROSENE_SIDE: usize = 0;
const DIESEL_SIDE: usize = 2;
const GAS_OIL_SIDE: usize = 3;

pub fn towers_at(basis: &Basis, hour: Hour) -> Result<Towers<'_>, ModelError> {
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let kernel = |card, crude, operation| {
        CrudeTowerKernel::new(&basis.unit(card), crude, operation, weights, caloric)
    };
    let oil = assay(basis);
    crudes::known(oil).map_err(|error| match error {
        CrudeError::OutsideDomain {
            variable,
            value,
            supported,
        } => ModelError::OutsideRange {
            variable,
            value,
            supported,
        },
        _ => ModelError::InvalidOperation,
    })?;
    let heavy = crudes::crude(oil, lump, heavy, Known::AsHeavy);
    let mut tower = crudes::tower(oil);
    // What the desalter leaves in the crude boils in the heater.
    tower.feed_steam_kg_h = desalter::Waters::of(crudes::slices(oil).m3_h()).carried;
    let mut tower = crudes::at_load(tower, hour.crude);
    tower.sides[KEROSENE_SIDE].product_kg_h *= hour.kerosene;
    tower.sides[DIESEL_SIDE].product_kg_h *= hour.diesel;
    tower.sides[GAS_OIL_SIDE].product_kg_h *= hour.gas_oil;
    let first = kernel(
        "card:cdu:l1:trays-from-a-boiling-curve@1.0.0",
        heavy,
        operation(tower, true),
    )?;
    let inlets = [
        crude_oil(basis, first.operation().pascal, hour.crude),
        steam(basis, first.operation()),
        crude_water(basis, first.operation()),
    ];
    let run = first.evaluate_with_report(layout, &inlets, &[])?;
    let residue = first.residue(&run, Known::AsHeavy)?;
    let tower = crudes::vacuum_tower(oil, residue.slices(), hour.crude);
    let second = kernel(
        "card:vdu:l1:trays-from-a-boiling-curve@1.0.0",
        residue,
        operation(tower, false),
    )?;
    let below = [
        run.output.outlets[6].clone(),
        steam(basis, second.operation()),
    ];
    let vacuum = second.evaluate_with_report(layout, &below, &[])?;
    let coker = coker(basis, &vacuum.output.outlets[4])?;
    let gas_oils = [2, 3].map(|i: usize| vacuum.output.outlets[i].inventory.clone());
    let gas_oils = StreamInventory::mix(layout, &gas_oils)?;
    let (cracker, [air, cracker_steam]) = cracker(basis, &gas_oils, hour.run)?;
    let [crude, tower_steam, tower_water] = inlets;
    let [_, vacuum_steam] = below;
    Ok(Towers {
        kernels: [first, second],
        feeds: BTreeMap::from([
            (port("TOWER", 0), crude),
            (port("TOWER", 1), tower_steam),
            (port("TOWER", 2), tower_water),
            (port("VACUUM", 1), vacuum_steam),
            (port("CRACKER", 1), air),
            (port("CRACKER", 2), cracker_steam),
        ]),
        runs: [run, vacuum],
        coker,
        cracker,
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
        alone.atoms().next() == Some(Some([carbon as u16, hydrogen as u16, 0, 0, 0]))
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
type Mixes = MapError<Mixer, fn(forl_flowsheet::network::NetworkKernelError) -> ExampleError>;

/// The units in front of the loops.
pub struct Front<'a> {
    pub tower: Published<CrudeTowerKernel<'a>>,
    pub vacuum: Published<CrudeTowerKernel<'a>>,
    pub coker: Published<CokerKernel<'a>>,
    pub cracker: Published<CrackerKernel<'a>>,
    pub gas_plant: Published<GasPlantKernel<'a>>,
    pub overhead: Published<DrumKernel<'a>>,
    pub dehexanizer: Published<ColumnKernel<'a>>,
    diesels: Mixes,
    gas_oils: Mixes,
}

impl<'a> Front<'a> {
    pub fn new(
        basis: &'a Basis,
        [tower, vacuum]: [CrudeTowerKernel<'a>; 2],
        coker: CokerKernel<'a>,
        cracker: CrackerKernel<'a>,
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
        let card = basis.unit("card:gasplant:l2:light-column@1.0.0");
        let column = ColumnKernel::new(&card, dehexanizer(), books);
        let mixer = |card, inlets| -> Mixes {
            let mixer = Mixer::new(basis.card(card), inlets).unwrap();
            MapError::new(mixer, ExampleError::Network)
        };
        Self {
            tower: MapError::new(tower, model),
            vacuum: MapError::new(vacuum, model),
            coker: MapError::new(coker, model),
            cracker: MapError::new(cracker, model),
            gas_plant: MapError::new(gas_plant::kernel(basis).unwrap(), model),
            overhead: MapError::new(drum.unwrap(), model),
            dehexanizer: MapError::new(column.unwrap(), model),
            diesels: mixer("diesels:l0", 3),
            gas_oils: mixer("gas-oils:l0", 2),
        }
    }

    fn kernels(&self) -> Kernels<'_> {
        BTreeMap::from([
            (id("TOWER"), &self.tower as _),
            (id("VACUUM"), &self.vacuum as _),
            (id("COKER"), &self.coker as _),
            (id("GASOILS"), &self.gas_oils as _),
            (id("CRACKER"), &self.cracker as _),
            (id("GASPLANT"), &self.gas_plant as _),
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

/// An oil gets a viscosity if both of its ends lie this near, as a share of it. Chosen.
pub const SPREAD: f64 = 0.05;
/// The thickest that a part can be which boils above everything that was measured, mm²/s. Chosen.
const THICKEST: f64 = 1e12;

/// Molecules with up to so many carbon atoms count as thin as the mixing rule allows.
const SMALL: u16 = 8;
/// Molecules with at most so many carbon atoms can be thinner than that, at each of [`crudes::RUNS_C`].
const THINNER: [u16; 2] = [5, 6];
/// An oil that holds more of them, as a share of its weight, gets no viscosity. Chosen.
const TOO_THIN: f64 = 1e-3;

/// The thinnest that a molecule with nine carbon atoms or more can be, mm²/s: normal decane as if it were as dense as water. Nonane is thinner than decane, but
/// so much lighter than water that it lies above that too.
fn thinnest(kelvin: f64) -> f64 {
    let decane = Hydrocarbons::new(&["n-decane"]).expect("decane");
    1e6 * decane.viscosity(kelvin, &[1.0]).expect("liquid decane") / WATER_KG_M3
}

/// How thick an oil from the crude's towers runs at each of [`crudes::RUNS_C`]. Water in it does not count. A part that nobody measured at that temperature is
/// thicker than what boils below it and thinner than what boils above it. Molecules boil below every part that was measured. Nothing if that leaves too much
/// open.
pub fn runs(basis: &Basis, stream: &ProcessStream) -> [Option<Between>; 2] {
    let (cuts, layout) = (assay(basis).cuts(), &basis.layout);
    let weights = &basis.weights;
    let masses = stream.inventory.cut_masses_fg(layout, weights).unwrap();
    let heavy: Vec<_> = crudes::HEAVY
        .filter_map(|number| Some((number, *masses.get(&heavy(number))? as f64 / 1e18)))
        .collect();
    let oil = 1e3 * tonnes(basis, stream) - WATER_KG * kmol(stream, WATER);
    if oil <= 0.0 {
        return [None; 2];
    }
    let light = |carbons: u16| {
        let kilograms = layout.slots().iter().map(|(ix, kind)| match kind {
            ComponentKind::DefinedSpecies { atoms, .. } if *ix != WATER => {
                let carbon = atoms.iter().find(|atom| atom.0 == 6);
                let few = carbon.is_none_or(|atom| atom.1 <= carbons);
                f64::from(few) * kmol(stream, *ix) * refinery::grams(atoms)
            }
            _ => 0.0,
        });
        kilograms.sum::<f64>()
    };
    let small = light(SMALL);
    let cuts_kg: f64 = heavy.iter().map(|(_, kg)| kg).sum();
    let larger = (oil - cuts_kg - small).max(0.0);
    let (lightest, heaviest) = (*crudes::HEAVY.start(), *crudes::HEAVY.end());
    std::array::from_fn(|at| {
        if light(THINNER[at]) > TOO_THIN * oil {
            return None;
        }
        let known = |number: usize| cuts[number].runs[at];
        let floor = thinnest(crudes::RUNS_C[at] + 273.15);
        let below = |number| (lightest..=number).rev().find_map(known).unwrap_or(floor);
        let above = |number| (number..=heaviest).find_map(known).unwrap_or(THICKEST);
        let top = above(lightest);
        let mut parts = vec![[small, viscosity::THINNEST_PART, top], [larger, floor, top]];
        for &(number, kilograms) in &heavy {
            let (one, other) = (below(number), above(number));
            parts.push([kilograms, one.min(other), one.max(other)]);
        }
        let between = viscosity::mixed_between(&parts).expect("parts of an oil");
        (between.spread() <= SPREAD).then_some(between)
    })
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

/// How large the loops' units are for these two feeds. In a refinery that stands already, what was built or set stays: both beds of catalyst, the
/// activity and the inlet of the hydrotreater's, and the amine trains. Both recycles follow their oil.
fn site(
    basis: &Basis,
    [naphtha, oil]: [&ProcessStream; 2],
    m3_h: f64,
    stands: Option<&Site>,
    oil_over_catalyst: [f64; 2],
) -> Result<Site, RunError<ExampleError>> {
    let plant = |case: &str, quantity: &str| plant::plant(case, quantity);
    let bandar = |quantity: &str| plant("hydrotreater/bandar-abbas", quantity);
    let kg_h = 1e3 * tonnes(basis, oil);
    let lowest = 1e4 * bandar("sulfur_in") * bandar("sulfur_end") / bandar("sulfur_start");
    let gas = bandar("gas_to_oil") * m3_h / NORMAL_M3_MOL / 1e3;
    let lumps = oil.inventory.rows().keys().copied();
    let mut site = Site {
        naphtha: std::array::from_fn(|i| kmol(naphtha, ComponentIx(i as u32))),
        catalyst: stands.map_or(
            tonnes(basis, naphtha) / plant("reformer/pashikanti", "feed_rate"),
            |site| site.catalyst,
        ),
        cooler_k: stands.map_or(0.0, |site| site.cooler_k),
        beside: stands.map_or(0, |site| site.beside),
        bed: BedOperation {
            oil_kg_m3: kg_h / m3_h,
            ..stands.map_or_else(
                || BedOperation {
                    bed_m3: m3_h / bandar("lhsv"),
                    ..bed_operation()
                },
                |site| site.bed,
            )
        },
        with_oil: lumps
            .filter(|ix| *ix < DIESEL && *ix > lump(Lump::Paraffin(4)))
            .collect(),
        oil_over_catalyst,
        sulfur_ppmw: [lowest, SULFUR_PPMW[1]],
        hydrotreater_gas: [gas, 0.0],
        amine_trains: stands.map_or(AMINE_TRAINS, |site| site.amine_trains),
    };
    // Nobody prints what this oil takes, so the bed is asked once, with hydrogen alone.
    let gas = basis.molecules([(H2, gas)]);
    let pressure_pa = site.bed.pressure_pa;
    let gas = basis.stream(gas, joints::COOLED_K, pressure_pa, CaloricPhase::Vapor);
    let kernel = refinery::hydrotreater(basis, &site);
    let alone = kernel.evaluate_with_report(&basis.layout, &[oil.clone(), gas], &[]);
    let alone = alone.map_err(|error| RunError::Kernel {
        unit: id("HYDROTREATER"),
        source: ExampleError::Model(error),
    })?;
    site.hydrotreater_gas[1] = alone.products.hydrogen_consumed_umol as f64 / 1e9;
    Ok(site)
}

/// The whole refinery in one hour.
pub struct Whole<'a> {
    pub front: Front<'a>,
    /// Both towers, coker, cracker, gas plant, drum, dehexanizer and mixers.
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

    /// Atoms by atomic number, nmol, and heat, J, of all that comes and of all that leaves.
    pub fn books(&self, basis: &Basis) -> [([i128; 119], i128); 2] {
        [self.comes(), self.leaves()].map(|streams| {
            let mut atoms = [0; 119];
            let mut joules = 0;
            for (_, stream) in streams {
                let found = stream.inventory.elements(&basis.layout).unwrap();
                for (sum, found) in atoms.iter_mut().zip(found.atoms_nmol) {
                    *sum += found;
                }
                let priced = stream.flow_enthalpy_on(basis.caloric.reference());
                joules += i128::from(priced.unwrap());
            }
            (atoms, joules)
        })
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
    run_at(basis, Hour::default())
}

pub fn run_at(basis: &Basis, hour: Hour) -> Result<Whole<'_>, RunError<ExampleError>> {
    let ahead = ahead(basis, hour)?;
    let site = built_for(basis, &ahead, None, OIL_OVER_CATALYST)?;
    behind_it(basis, ahead, site, hour)
}

/// The units behind the towers in the size that the usual hour asks for.
pub fn usual_size(basis: &Basis) -> Result<Site, RunError<ExampleError>> {
    let ahead = ahead(basis, Hour::default())?;
    built_for(basis, &ahead, None, OIL_OVER_CATALYST)
}

/// An hour of the refinery whose reactors and circuits stand already, whatever comes to them. Both gas recycles and the make-up hydrogen follow the hour's
/// oils at the plants' ratios, as controllers would hold them.
pub fn run_in<'a>(
    basis: &'a Basis,
    hour: Hour,
    built: &Site,
) -> Result<Whole<'a>, RunError<ExampleError>> {
    let ahead = ahead(basis, hour)?;
    let mut range = OIL_OVER_CATALYST;
    if hour.crude < 1.0 {
        [range[0], _] = HdsKinetics::pilot_gas_oil().domain().lhsv_per_hour;
    }
    let site = built_for(basis, &ahead, Some(built), range)?;
    behind_it(basis, ahead, site, hour)
}

/// Aromatics in 100 of what leaves the reformer with five carbon atoms and more.
pub fn aromatics(whole: &Whole<'_>) -> f64 {
    let stream = whole.rest.outlet("REFORMER", 0);
    let [mut rings, mut all] = [0.0; 2];
    for (i, which) in LUMPS.into_iter().enumerate() {
        let [carbon, hydrogen] = which.atoms().map(f64::from);
        if carbon < 5.0 {
            continue;
        }
        let weight = kmol(stream, ComponentIx(i as u32));
        let weight = weight * (12.011 * carbon + 1.008 * hydrogen);
        all += weight;
        if matches!(which, Lump::Aromatic(_)) {
            rings += weight;
        }
    }
    100.0 * rings / all
}

/// How near the aromatics have to come to what was asked, in 100 of the liquid, and in how many runs.
const AROMATICS_APART: f64 = 0.01;
const RUNS: usize = 12;
/// A colder reformer holds about 0.65 points of aromatics less for each kelvin. The search takes a little more, so that the answer soon lies between two
/// runs, and this many kelvin where the law refuses a bed as too hot.
const KELVIN_A_POINT: f64 = 1.7;
const TOO_HOT_K: f64 = 2.0;

/// The refinery that stands, set for another crude. Its beds and catalyst stay, the recycles follow the oil (`run_in`), and the reformer's inlets go so far
/// down that its liquid holds as much aromatics as asked. Pashikanti, whose plant the reformer is, holds an octane number with the inlets when the feed
/// changes (Virginia Tech 2011). FORL has no octane number, so the aromatics stand in for it. A crude with less naphtha leaves
/// the oil longer on the catalyst, and at the old inlets the last bed would run away from its law. Where the law refuses a bed as too hot, the search goes
/// on below. Any other refusal ends it. The setting is found in the usual hour and holds for all, because none of them changes the naphtha.
pub fn suited(basis: &Basis, built: &Site, asked: f64) -> Result<Site, RunError<ExampleError>> {
    run_suited(basis, built, asked, Hour::default()).map(|whole| whole.units.site)
}

/// The hour for which [`suited`] finds the inlets, settled, with them in `units.site`. Less crude brings less naphtha too, which leaves it longer on the
/// catalyst.
pub fn run_suited<'a>(
    basis: &'a Basis,
    built: &Site,
    asked: f64,
    hour: Hour,
) -> Result<Whole<'a>, RunError<ExampleError>> {
    let mut warm: Option<[f64; 2]> = None;
    let mut cold: Option<[f64; 2]> = None;
    let mut at = built.cooler_k;
    let mut last = None;
    for _ in 0..RUNS {
        let site = Site {
            cooler_k: at,
            ..built.clone()
        };
        let run = run_in(basis, hour, &site);
        match run.map(|whole| (aromatics(&whole) - asked, whole)) {
            Ok((over, whole)) if over.abs() <= AROMATICS_APART => return Ok(whole),
            Ok((over, _)) if over > 0.0 => warm = Some([at, over]),
            Ok((over, _)) => cold = Some([at, over]),
            Err(error) => {
                let reformer = |source: &ExampleError| {
                    matches!(source, ExampleError::Model(ModelError::Reformer(_)))
                };
                let hot = matches!(&error, RunError::Kernel { source, .. } if reformer(source));
                if !hot || warm.is_some_and(|[_, over]| over.is_finite()) {
                    return Err(error);
                }
                last = Some(error);
                warm = Some([at, f64::NAN]);
            }
        }
        at = match (warm, cold) {
            (Some([a, x]), Some([b, y])) if x.is_finite() => a + (b - a) * x / (x - y),
            (Some([a, _]), Some([b, _])) => (a + b) / 2.0,
            (Some([a, x]), None) if x.is_finite() => a + KELVIN_A_POINT * x,
            (Some([a, _]), None) => a + TOO_HOT_K,
            (None, Some([b, y])) => b + KELVIN_A_POINT * y,
            (None, None) => unreachable!("one of them was just set"),
        };
    }
    Err(last.unwrap_or(RunError::Kernel {
        unit: id("REFORMER"),
        source: ExampleError::Model(ModelError::NoConvergence),
    }))
}

/// What stands before the loops, in one hour.
struct Ahead<'a> {
    front: Front<'a>,
    first: FlowsheetResult,
    tower: CrudeRun,
    vacuum: CrudeRun,
    feeds: BTreeMap<Port, ProcessStream>,
}

/// The crude tower's own limit: with less than this it weeps (`weeping.rs`), and the hour is refused.
fn least_crude(run: &CrudeRun) -> FeedFloor {
    let least = weeping::least_crude(run) * crudes::kg_h();
    FeedFloor {
        unit: id("TOWER"),
        passport: PassportId::parse("PP-SITE-000001-TOWER-1-least-feed").expect("an id"),
        inlets: vec![0],
        // Femtograms.
        minimum_mass_fg: (least * 1e18) as i128,
    }
}

fn ahead(basis: &Basis, hour: Hour) -> Result<Ahead<'_>, RunError<ExampleError>> {
    let case = Case::default();
    let towers = towers_at(basis, hour).map_err(|error| RunError::Kernel {
        unit: id("TOWER"),
        source: ExampleError::Model(error),
    })?;
    let (feeds, [tower, vacuum]) = (towers.feeds, towers.runs);
    let front = Front::new(basis, towers.kernels, towers.coker, towers.cracker);
    let nothing = refinery::nothing();
    let floors = vec![least_crude(&tower)];
    let first = settle_above(
        basis,
        WIRING,
        &front.kernels(),
        &feeds,
        &nothing,
        &case,
        floors,
    )?;
    Ok(Ahead {
        front,
        first,
        tower,
        vacuum,
        feeds,
    })
}

impl Ahead<'_> {
    /// The naphtha for the reformer and the oil for the hydrotreater.
    fn hands_on(&self) -> [&ProcessStream; 2] {
        ["DEHEXANIZER", "DIESELS"].map(|unit| &self.first.units[&id(unit)].outlets[0])
    }
}

fn built_for(
    basis: &Basis,
    ahead: &Ahead<'_>,
    stands: Option<&Site>,
    oil_over_catalyst: [f64; 2],
) -> Result<Site, RunError<ExampleError>> {
    let volume = diesel_m3_h(&ahead.tower.slices, &ahead.tower);
    site(basis, ahead.hands_on(), volume, stands, oil_over_catalyst)
}

/// How often the splitter may move before a loop counts as not settled.
const BESIDE: u64 = 3;

/// The recycles count whole micromoles, and an answer has to repeat itself exactly. Close to it the two gas recycles can go round in a circle that no step
/// aside leaves. Then the reformer's splitter moves by one millionth, which is finer than any valve.
fn behind_it<'a>(
    basis: &'a Basis,
    ahead: Ahead<'a>,
    mut site: Site,
    hour: Hour,
) -> Result<Whole<'a>, RunError<ExampleError>> {
    let case = Case {
        natural_gas: hour.crude,
        ..Case::default()
    };
    let [naphtha, oil] = ahead.hands_on();
    let loops = BTreeMap::from([
        (port("NAPHTHA", 0), naphtha.clone()),
        (port("HYDROTREATER", 0), oil.clone()),
        (
            port("SMR", 0),
            refinery::natural_gas_and_steam(basis, &case),
        ),
    ]);
    let last = site.beside + BESIDE;
    let (units, rest) = loop {
        let units = Units::at(basis, site.clone()).map_err(|error| RunError::Kernel {
            unit: id("REFORMER"),
            source: ExampleError::Model(error),
        })?;
        match run_on(basis, &units, loops.clone(), &case) {
            Err(RunError::Nonconverged { .. }) if site.beside < last => site.beside += 1,
            rest => break (units, rest?),
        }
    };
    let Ahead {
        front,
        first,
        tower,
        vacuum,
        feeds,
    } = ahead;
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

/// What the units in front did, in the form of `site/refinery`.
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
    lines.push(preheat::line(whole).expect("a train between towers that have been solved"));
    lines.push(desalter::line(basis, whole));
    lines.push(vacuum_line(basis, whole));
    lines.push(coker_line(basis, whole));
    lines.push(cracker_line(basis, whole));
    lines.push(gas_plant_line(basis, whole));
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

/// The heat that a riser takes up, J, and what brings it.
pub struct Riser {
    pub cracking_j: f64,
    /// Also what warms and boils the oil and warms the steam.
    pub all_j: f64,
    /// Of the catalyst, which comes as hot as the regenerator's bed.
    pub catalyst_kg: f64,
    /// What the regenerator burns.
    pub coke_kg: f64,
}

/// What the catalyst brings to the riser in an hour, as `tests/cracker_unit.rs` counts it. `bed_k`: how hot the regenerator's bed is.
pub fn riser(basis: &Basis, whole: &Whole<'_>, bed_k: f64) -> Riser {
    let kernel = whole.front.cracker.inner();
    let inlets = whole.inlets("CRACKER");
    let run = kernel
        .evaluate_with_report(&basis.layout, &inlets, &[])
        .unwrap();
    let (o, balance) = (kernel.operation(), kernel.balance());
    let feed_kg = 1e3 * tonnes(basis, &inlets[0]);
    let steam = kmol(&inlets[2], WATER);
    let brought = |stream: &ProcessStream, kilomoles: f64| {
        stream.flow_enthalpy_on(basis.caloric.reference()).unwrap() as f64 / kilomoles
    };
    let air = kmol(&inlets[1], O2) + kmol(&inlets[1], N2);
    let gases = o.gas.map(|percent| percent / 100.0 * feed_kg);
    let hydrogen_sulfide = kmol(&run.output.outlets[0], H2S);
    let liquids = [1, 2].map(|i: usize| 1e3 * tonnes(basis, &run.output.outlets[i]));
    let liquids = [(liquids[0], CRACKED[0]), (liquids[1], CRACKED[1])];
    let steam_j_kmol = brought(&inlets[2], steam);
    let cracking = Cracking {
        feed_kg,
        feed_gravity: o.feed_gravity,
        feed_k: o.preheat_k,
        outlet_k: o.outlet_k,
        flue_k: o.flue_k,
        gases: molecules(gases, cracker_grams()),
        hydrogen_sulfide,
        liquids: &liquids,
        more_j_kg: MORE_J_KG,
        steam,
        steam_j_kmol,
        air: Air::Kilomoles(air),
        air_j_kmol: brought(&inlets[1], air),
        coke_hydrogen: cracker::COKE_HYDROGEN,
        coke_sulfur: run.coke[2],
        coke_nitrogen: run.coke[3],
        lost_j: 0.0,
    };
    let heat = |of: &str| 1e3 * plant::plant("cracker/ali-rohani", of);
    let coke_kg = run.coke[0] + run.coke[1];
    let cracking_j = balance
        .cracking_j(&cracking, coke_kg, heat("coke_heat_capacity"))
        .unwrap();
    let boiled = cuts::heat(o.outlet_k, o.feed_gravity).vapor
        - cuts::heat(o.preheat_k, o.feed_gravity).liquid;
    let warmed = steam * (balance.steam_j_kmol(o.outlet_k).unwrap() - steam_j_kmol);
    let all_j = cracking_j + feed_kg * boiled + warmed;
    Riser {
        cracking_j,
        all_j,
        catalyst_kg: all_j / heat("catalyst_heat_capacity") / (bed_k - o.outlet_k),
        coke_kg: run.coke.iter().sum(),
    }
}

/// Grams in a mole of carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium.
fn cracker_grams() -> forl_flowsheet::coker::Elements {
    [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942]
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

/// The cracker once more, with what it says of its coke.
pub fn cracker_run(basis: &Basis, whole: &Whole<'_>) -> CrackerRun {
    let kernel = whole.front.cracker.inner();
    let inlets = whole.inlets("CRACKER");
    let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    run.unwrap()
}

fn cracker_line(basis: &Basis, whole: &Whole<'_>) -> refinery::Line {
    let run = cracker_run(basis, whole);
    let [gas, gasoline, cycle_oils, flue_gas, _, metals] = &run.output.outlets[..] else {
        unreachable!("a cracker has six outlets");
    };
    let hydrogen = |stream| percent(basis, stream, 1, 1.008);
    let sulfur = |stream| percent(basis, stream, 16, 32.06);
    let sulfur_dioxide = kmol(flue_gas, SO2) * (32.06 + 2.0 * 15.999);
    refinery::Line {
        unit: "CRACKER",
        model: "the catalytic cracker of docs/twin.md in the network's components",
        level: 2,
        values: vec![
            ("coke_wt_percent", run.coke_percent),
            ("coke_t_h", run.coke.iter().sum::<f64>() / 1e3),
            ("air_t_h", tonnes(basis, &whole.inlets("CRACKER")[1])),
            ("gas_t_h", tonnes(basis, gas)),
            ("gasoline_t_h", tonnes(basis, gasoline)),
            ("cycle_oils_t_h", tonnes(basis, cycle_oils)),
            ("metals_kg_h", 1e3 * tonnes(basis, metals)),
            ("sulfur_dioxide_kg_h", sulfur_dioxide),
            ("oxygen_in_dry_flue_gas_percent", 100.0 * run.oxygen_left),
            ("gasoline_hydrogen_wt_percent", hydrogen(gasoline)),
            ("gasoline_sulfur_wt_percent", sulfur(gasoline)),
            ("cycle_oils_hydrogen_wt_percent", hydrogen(cycle_oils)),
            ("cycle_oils_sulfur_wt_percent", sulfur(cycle_oils)),
            (
                "hydrogen_beyond_oils_of_their_density_wt_percent",
                run.shift,
            ),
            ("heat_mw", run.output.heat_into_unit_j as f64 / 3600.0 / 1e6),
        ],
        seconds: 0.0,
    }
}

/// The gas plant once more, with what its towers hold.
pub fn parted(basis: &Basis, whole: &Whole<'_>) -> GasPlantRun {
    let kernel = whole.front.gas_plant.inner();
    let inlets = whole.inlets("GASPLANT");
    let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    run.unwrap()
}

fn gas_plant_line(basis: &Basis, whole: &Whole<'_>) -> refinery::Line {
    let start = Instant::now();
    let done = parted(basis, whole);
    let seconds = start.elapsed().as_secs_f64();
    let (run, kernel) = (&done.run, whole.front.gas_plant.inner());
    let [dry, lpg, gasoline, _] = &done.output.outlets[..] else {
        unreachable!("a gas plant has four outlets");
    };
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let ends = |tower: &Settled| [0, tower.kelvin.len() - 1].map(|i| tower.kelvin[i] - ZERO_K);
    let [absorber, reabsorber, desorber, stabilizer] =
        [&run.absorber, &done.washed, &run.desorber, &run.stabilizer].map(ends);
    let last = |tower: &Settled| tower.given_w[tower.given_w.len() - 1];
    let weighs = |moles: &[f64]| -> f64 {
        let each = moles.iter().zip(kernel.oils().kg_mol());
        each.map(|(n, kg)| n * kg).sum::<f64>() / 1e3
    };
    // Of three and of four carbon atoms, and what of them leaves with the LPG.
    let paraffin = |n| lump(Lump::Paraffin(n));
    let light = [paraffin(3), behind(OILS_BEHIND)];
    let four = [2, 3, 4, 5].map(|n| behind(OILS_BEHIND + n));
    let heavy = [&[paraffin(4)][..], &four[..]].concat();
    let kept = |of: &[ComponentIx]| {
        let [up, down, out] =
            [dry, lpg, gasoline].map(|s| of.iter().map(|ix| kmol(s, *ix)).sum::<f64>());
        100.0 * down / (up + down + out)
    };
    let sulfide = |stream| kmol(stream, H2S) * (32.06 + 2.0 * 1.008);
    let oil_in = |stream: &ProcessStream| {
        let masses = stream
            .inventory
            .cut_masses_fg(&basis.layout, &basis.weights);
        masses.unwrap()[&behind(3)] as f64 / 1e21
    };
    refinery::Line {
        unit: "GASPLANT",
        model: "the gas plant of docs/twin.md in the network's components",
        level: 1,
        values: vec![
            ("dry_gas_t_h", tonnes(basis, dry)),
            ("lpg_t_h", tonnes(basis, lpg)),
            ("gasoline_t_h", tonnes(basis, gasoline)),
            ("gasoline_in_the_dry_gas_t_h", oil_in(dry)),
            ("c3_kept_in_the_lpg_percent", kept(&light)),
            ("c4_kept_in_the_lpg_percent", kept(&heavy)),
            ("dry_gas_hydrogen_sulfide_kg_h", sulfide(dry)),
            ("lpg_hydrogen_sulfide_kg_h", sulfide(lpg)),
            ("gasoline_that_goes_round_t_h", weighs(&run.returns_mol_s)),
            ("oil_that_washes_t_h", weighs(&done.oil_mol)),
            ("reflux_kg_kg", run.stabilizer.open[0]),
            ("absorber_top_c", absorber[0]),
            ("absorber_bottom_c", absorber[1]),
            ("reabsorber_top_c", reabsorber[0]),
            ("reabsorber_bottom_c", reabsorber[1]),
            ("desorber_top_c", desorber[0]),
            ("desorber_bottom_c", desorber[1]),
            ("stabilizer_top_c", stabilizer[0]),
            ("stabilizer_bottom_c", stabilizer[1]),
            ("desorber_reboiler_mw", megawatts(last(&run.desorber))),
            ("stabilizer_reboiler_mw", megawatts(last(&run.stabilizer))),
            ("condenser_mw", megawatts(-run.stabilizer.given_w[0])),
            (
                "side_coolers_mw",
                megawatts(run.absorber.cooled_w.iter().sum()),
            ),
            ("heat_mw", megawatts(done.output.heat_into_unit_j as f64)),
        ],
        seconds,
    }
}

/// What one hour gives, unit by unit, and how long each took.
pub struct Told {
    /// JSON, one object to a line: the same bytes each time.
    pub lines: String,
    pub seconds: String,
}

/// One hour of the refinery as it is built for that hour: the quantities of every unit, what comes, what leaves, and what is left over of the heat.
pub fn told(basis: &Basis, hour: Hour) -> Result<Told, RunError<ExampleError>> {
    let start = Instant::now();
    let whole = run_at(basis, hour)?;
    let own = own_gas::run(basis, &whole, &parted(basis, &whole))?;
    let settled = start.elapsed().as_secs_f64();
    let [mut told, mut seconds] = [const { String::new() }; 2];
    let lines =
        report(basis, &whole)
            .into_iter()
            .chain(refinery::report(basis, &whole.units, &whole.rest));
    let lines = lines.chain(own_gas::report(basis, &own));
    let treated = &own.naphtha;
    for line in lines.chain([naphtha_treater::report(basis, treated)]) {
        for (quantity, value) in &line.values {
            told += &format!(
                r#"{{"unit":"{}","model":"{}","level":{},"quantity":"{quantity}","value":{value}}}"#,
                line.unit, line.model, line.level
            );
            told.push('\n');
        }
        seconds += &format!(r#"{{"unit":"{}","seconds":{}}}"#, line.unit, line.seconds);
        seconds.push('\n');
    }
    let mut joules = -whole.heat_j() - own.heat_j() - treated.heat_j();
    let (mut comes, mut leaves) = (whole.comes(), whole.leaves());
    // The refinery burns these itself.
    leaves.retain(|product| own_gas::GASES.iter().all(|gas| gas.1 != product.0));
    // The naphtha's hydrotreater takes its part of this one first.
    leaves.retain(|product| product.0 != "hydrogen");
    comes.extend(own.comes());
    comes.extend(treated.comes());
    leaves.extend(own.leaves());
    leaves.extend(treated.leaves());
    let sides = [("feed", -1, comes), ("product", 1, leaves)];
    for (side, sign, streams) in sides {
        for (name, stream) in streams {
            let priced = stream.flow_enthalpy_on(basis.caloric.reference()).unwrap();
            joules += sign * i128::from(priced);
            told += &format!(
                r#"{{"{side}":"{name}","t_h":{},"hydrogen_kmol_h":{}}}"#,
                tonnes(basis, stream),
                kmol(stream, H2)
            );
            told.push('\n');
        }
    }
    told += &format!(r#"{{"unit":"SITE","level":1,"energy_residual_j":{joules}}}"#);
    told += "\nlane=synthetic gate_eligible=false\n";
    seconds += &format!(r#"{{"unit":"SITE","seconds":{settled}}}"#);
    seconds.push('\n');
    Ok(Told {
        lines: told,
        seconds,
    })
}
