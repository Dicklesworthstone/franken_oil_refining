//! What the refinery from crude does with its own gas: washes it, burns it in eleven heaters, raises steam with the rest, and sends that steam through a
//! turbine before it heats (RC-33.70, RC-33.72, RC-33.73).
//!
//! ```text
//! gas plant's dry gas ─► oil vapor set aside ─► absorber ─► clean gas ─┐
//!                                  │              ▲  │                 │      ┌─► eleven heaters ─► flue gas
//!                                  │      lean ───┘  └─► regenerator   ├─► gas ┤
//!                                  └───────────────────────────────────┤      └─► boilers ─► flue gas
//!                     stabilizer's vapor, hydrogen purifier's tail gas ─┘
//! ```
//!
//! What both regenerators drive out goes to the sulfur plant, whose burner is one more fire and whose boiler makes steam: `sulfur.rs` (RC-60). A unit behind it
//! cleans its tail gas: `tail_gas.rs` (RC-68).
//!
//! - **It runs behind the refinery**, as the hydrogen plant's furnace does. Nothing of it goes back into the oil.
//! - **The wash** is FORL's first amine circuit once more, at the gas plant's pressure, with as many circuits side by side as give the solvent the same
//!   load of hydrogen sulfide. The vapor of cracked gasoline and cycle oil has no molecules here. It passes by the column and is mixed in again behind it.
//! - **The chimneys** are those of the refinery in Detroit, each on its own service or the nearest one: `forl_flowsheet::own_gas`.
//! - **The hydrotreater's feed** is warmed by its own outlet like the reformer's. Naphtha dissolved in the diesel counts as vapor from the start.
//! - **The coker's heater** gives what the vapors and the coke hold as they leave the drum, and the heat that the books ask for the coking. For the drum's
//!   vapors the Bureau of Standards' law is used at 714 K, and it ends at 672 K.
//! - **The naphtha's hydrotreater** has two heaters, one before its bed and one under its stripper: `naphtha_treater.rs`.
//! - **The hydrogen plant's furnace** keeps its own waste gases and its natural gas. What leaves its tubes warms its own feed first and raises steam with the rest.
//! - **Steam is counted, not piped.** Its water is no stream of the network, but it goes round: `deaerator.rs` says who brings it back, who makes it up and
//!   what warms it (RC-33.89). What the coolers of the cracker's products could raise does not count.
//! - **Nobody is warmed for nothing** (RC-33.89). Hot products warm the feeds of two columns and one gas, and steam helps where they cannot: `warmth.rs`. Steam
//!   that a unit takes hotter than its main has a coil in the crude heater or in the furnace: `coils.rs`.
//! - **The turbine** stands between three mains, with a condenser behind it. The steam reformer takes steam from the high main, what strips takes it from the
//!   low one, and a reboiler from the lowest one that is warm enough: `forl_flowsheet::steam_turbine`. The deaerator takes its steam before the last part.
//!
//! numbers: published (tests/fixtures/plant)

use super::coils::{self, Before, Coil};
use super::cold::{self, Cold, Head};
use super::condensing::Condensed;
use super::deaerator::{Deaerated, Water};
use super::desalter::Washed;
use super::gas_machines::{self, Pushed};
use super::naphtha_treater::{self, Treated};
use super::preheat::{self, Leaves, ORDER, Preheat, preheat};
use super::refinery::{self, ExampleError, Kernels, id, joints, port, reformer_drums, settle};
use super::sulfur::{self, Plant};
use super::tail_gas;
use super::warmth::{self, TAKERS, Warmth};
use super::{Basis, WATER_KG, Whole, ZERO_K, coked, gravity, pumps, tonnes};
use forl_flowsheet::coker::GRAVITY;
use forl_flowsheet::cracker::heat::GRAVITY as OIL_GRAVITY;
use forl_flowsheet::gas_plant::kernel::GasPlantRun;
use forl_flowsheet::heaters::{
    APPROACH_K, CHARGE_STACK, CRUDE_STACK, Exchanged, Fired, HeaterError, INTERHEATERS_STACK,
    Stack, WALLS, exchange,
};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::published::amine::{
    AbsorberKernel, AbsorberOperation, RegeneratorKernel,
};
use forl_flowsheet::network::water::steam_j_kg;
use forl_flowsheet::network::{
    ComponentIx, ExactSplitter, FlowEnthalpyPort, MapError, Mixer, ProcessStream, StreamInventory,
};
use forl_flowsheet::own_gas::{
    BOILER_STACK, Burning, COKER_STACK, COOLED_FLUE_K, CRACKER_STACK, FireKernel,
    HYDROTREATER_STACK, NAPHTHA_STACK, STEAM_K, STEAM_PA, STRIPPER_STACK, SetAside, Smoke,
    WARMER_K, air, burning, portions, steam_takes,
};
use forl_flowsheet::steam_turbine::{Asked, Mains, mains};
use forl_flowsheet::{FlowsheetResult, FlowsheetState, Port, RunError};
use forl_thermo_bridge::records::graphite;
use forl_unitops::crude::cuts;
use refinery::{CO2, Case, N2, O2, SO2, WATER, Wiring, kmol, plant::plant};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Amine circuits side by side. In the usual hour they give each mole of amine as much hydrogen sulfide as the two of the first circuit.
pub const TRAINS: f64 = 5.02;
/// The oil comes to the coker's heater with this temperature, the middle of the 300 to 315 °C of a patent (US 11,168,260 B2).
pub const COKER_INLET_K: f64 = 307.5 + 273.15;
/// By so many °F the oil cools between the coker's heater and its drum, as the University of Tulsa's report has it.
const COOLS_F: f64 = 100.0;

/// The place of the boilers in [`FIRES`]. They take what the others leave.
pub const BOILERS: usize = 9;
/// What burns the gas: the unit on the ledger, its name in the state of a day, and its chimney.
pub const FIRES: [(&str, &str, Stack); 13] = [
    ("TOWERFIRE", "TOWER/heater", CRUDE_STACK),
    ("VACUUMFIRE", "VACUUM/heater", CRUDE_STACK),
    ("REFORMERFIRE1", "REFORMER/heater.1", CHARGE_STACK),
    ("REFORMERFIRE2", "REFORMER/heater.2", INTERHEATERS_STACK),
    ("REFORMERFIRE3", "REFORMER/heater.3", INTERHEATERS_STACK),
    ("REFORMERFIRE4", "REFORMER/heater.4", INTERHEATERS_STACK),
    ("TREATERFIRE", "HYDROTREATER/heater", HYDROTREATER_STACK),
    ("COKERFIRE", "COKER/heater", COKER_STACK),
    ("CRACKERFIRE", "CRACKER/heater", CRACKER_STACK),
    ("BOILERS", "BOILERS/tubes", BOILER_STACK),
    ("NAPHTHAFIRE", "NAPHTHATREATER/heater", NAPHTHA_STACK),
    ("STRIPPERFIRE", "NAPHTHATREATER/reboiler", STRIPPER_STACK),
    (sulfur::UNIT, "SULFUR/burner", sulfur::STACK),
];
/// The place of the sulfur plant's burner there. Its unit is the whole plant.
pub const SULFUR: usize = 12;

/// As in `site/refinery`: outlet, inlet, and whether the solver guesses it.
pub const LINKS: [(&str, usize, &str, usize, bool); 20] = [
    ("OILVAPOR", 0, "GASABSORBER", 0, false),
    ("GASREGENERATOR", 0, "GASABSORBER", 1, true),
    ("GASABSORBER", 1, "GASREGENERATOR", 0, false),
    ("GASABSORBER", 0, "FUELGAS", 0, false),
    ("OILVAPOR", 1, "FUELGAS", 1, false),
    ("FUELGAS", 0, "BURNERS", 0, false),
    ("BURNERS", 0, FIRES[0].0, 0, false),
    ("BURNERS", 1, FIRES[1].0, 0, false),
    ("BURNERS", 2, FIRES[2].0, 0, false),
    ("BURNERS", 3, FIRES[3].0, 0, false),
    ("BURNERS", 4, FIRES[4].0, 0, false),
    ("BURNERS", 5, FIRES[5].0, 0, false),
    ("BURNERS", 6, FIRES[6].0, 0, false),
    ("BURNERS", 7, FIRES[7].0, 0, false),
    ("BURNERS", 8, FIRES[8].0, 0, false),
    ("BURNERS", 9, FIRES[9].0, 0, false),
    ("BURNERS", 10, FIRES[10].0, 0, false),
    ("BURNERS", 11, FIRES[11].0, 0, false),
    ("BURNERS", 12, FIRES[12].0, 0, false),
    ("GASREGENERATOR", 1, sulfur::UNIT, 3, false),
];

/// A unit and which of its streams.
type Place = (&'static str, usize);

/// The refinery's gases that come here: which unit gives them, their name there, and where they come in.
pub const GASES: [(Place, &str, Place); 4] = [
    (("GASPLANT", 0), "dry gas", ("OILVAPOR", 0)),
    (("STABILIZER", 2), "fuel gas", ("FUELGAS", 2)),
    (("PSA", 1), "tail gas", ("FUELGAS", 3)),
    (("REGENERATOR", 1), "acid gas", (sulfur::UNIT, 2)),
];

pub const PRODUCTS: [(&str, &str, usize); 15] = [
    ("sulfur", sulfur::UNIT, 1),
    ("sour water of the tail gas unit", sulfur::UNIT, 2),
    ("flue gas of the crude heater", FIRES[0].0, 0),
    ("flue gas of the vacuum heater", FIRES[1].0, 0),
    ("flue gas of the reformer's heater 1", FIRES[2].0, 0),
    ("flue gas of the reformer's heater 2", FIRES[3].0, 0),
    ("flue gas of the reformer's heater 3", FIRES[4].0, 0),
    ("flue gas of the reformer's heater 4", FIRES[5].0, 0),
    ("flue gas of the hydrotreater's heater", FIRES[6].0, 0),
    ("flue gas of the coker's heater", FIRES[7].0, 0),
    (
        "flue gas of the heater of the cracker's feed",
        FIRES[8].0,
        0,
    ),
    ("flue gas of the boilers", FIRES[9].0, 0),
    ("flue gas of the naphtha's heater", FIRES[10].0, 0),
    ("flue gas of the heater of its stripper", FIRES[11].0, 0),
    ("flue gas of the sulfur plant", FIRES[12].0, 0),
];

const WIRING: Wiring = Wiring {
    links: &LINKS,
    products: &PRODUCTS,
};

/// What no plant of FORL's has settled. The default is the rule of RC-33.70, and tests try others.
#[derive(Clone, Copy, Debug)]
pub struct Choices {
    /// In the hydrotreater's exchanger, K.
    pub approach_k: f64,
    /// Heavy oil that the coker's drums send back to its heater, for each kilogram of fresh oil.
    pub recycle: f64,
    pub coker_inlet_k: f64,
    /// Steam condenses this much above the reboiler that it warms, K.
    pub warmer_k: f64,
}

impl Default for Choices {
    fn default() -> Self {
        let atyrau = |quantity: &str| plant("coker/atyrau-21-10-6", quantity);
        Self {
            approach_k: APPROACH_K,
            recycle: atyrau("secondary_feed") / atyrau("primary_feed"),
            coker_inlet_k: COKER_INLET_K,
            warmer_k: WARMER_K,
        }
    }
}

/// Kilograms of steam in the hour.
#[derive(Clone, Debug)]
pub struct Steam {
    /// By the cracker's flue gas, the hydrogen plant's furnace, the boilers and the sulfur plant, in this order.
    pub made: [(&'static str, f64); 4],
    pub fed: Vec<Fed>,
    /// Condensed in a reboiler: its heat, J, its temperature, K, and the steam.
    pub condensed: Vec<(&'static str, f64, f64, f64)>,
    /// What the condensers of the dehexanizer, the stabilizer and the splitter take away, J.
    pub condensers: [f64; 3],
    /// The mains and the turbine, in kg/s and W. Its reboilers have the order of `condensed`.
    /// Its last part runs against the pressure of `shell`.
    pub mains: Mains,
    /// The condenser behind the turbine, with water as the tower's fans hold it.
    pub shell: Condensed,
    /// What takes the heat that this water cannot take.
    pub cold: Cold,
    /// The water on its way back to the boilers.
    pub deaerated: Deaerated,
}

impl Steam {
    /// What neither a unit nor the deaerator takes from any main. It ends in the condenser.
    pub fn left(&self) -> f64 {
        self.deaerated.turned_kg_s * HOUR_S
    }

    /// What the coil in the crude heater gives to the steam of the low main, J.
    pub fn superheat_j(&self) -> f64 {
        superheat_j(&self.fed)
    }
}

/// Steam that a unit blows into its oil or feeds to a reaction.
#[derive(Clone, Debug)]
pub struct Fed {
    pub unit: &'static str,
    /// [`HIGH`] or [`LOW`].
    pub main: usize,
    pub kilograms: f64,
    /// How hot the unit takes it, K.
    pub kelvin: f64,
    /// What it takes from the main's temperature to that of the feed, J.
    pub superheat_j: f64,
}

fn superheat_j(fed: &[Fed]) -> f64 {
    let low = fed.iter().filter(|one| one.main == LOW);
    low.map(|one| one.superheat_j).sum()
}

/// The first and the last of the three mains.
pub const HIGH: usize = 0;
pub const LOW: usize = 2;

/// The most steam that each part of the turbine swallows, kg/s: what came to it in the usual hour until RC-33.89, when nobody paid for the boilers' water and
/// for superheat. A new size would hide a part of what these cost, so the turbine keeps this one and runs at part load.
pub const FULL_KG_S: [f64; 3] = [52.115_226, 40.839_945, 20.625_008];

pub const HOUR_S: f64 = 3600.0;

/// Two turns of the steam's circle may differ by this share, and it may take so many.
/// numbers: solver
const STILL: f64 = 1e-12;
const TURNS: usize = 60;
/// Where the search for the temperature of the furnace's flue gas ends, K.
/// numbers: solver
const HOTTEST_FLUE_K: f64 = 2_000.0;

pub struct OwnGas {
    /// The wash and the header.
    pub washed: FlowsheetResult,
    /// The crude's desalter and its water.
    pub desalter: Washed,
    /// The eleven heaters, the boilers and the burner under the sulfur plant's tail gas.
    pub burnt: FlowsheetResult,
    /// Everything that came to both, the refinery's own gases too.
    pub feeds: BTreeMap<Port, ProcessStream>,
    pub gas: Burning,
    /// In the order of [`FIRES`].
    pub fired: Vec<Fired>,
    /// Between the diesel's hydrotreater's outlet and its feed.
    pub exchanged: Exchanged,
    /// The hydrotreater of the naphtha, which asks for the last two fires.
    pub naphtha: Treated,
    /// The machines for gas.
    pub pushed: Vec<Pushed>,
    /// Who warms two feeds and a gas.
    pub warmth: Warmth,
    pub sulfur: Plant,
    pub steam: Steam,
    /// The coil for steam in the crude heater, and the one for steam and natural gas in the hydrogen plant's furnace.
    pub coils: (Before, Coil),
}

type Refused = RunError<ExampleError>;

fn refused(unit: &str, source: ExampleError) -> Refused {
    let unit = id(unit);
    RunError::Kernel { unit, source }
}

fn heater(error: HeaterError) -> Refused {
    refused("BURNERS", ExampleError::Heater(error))
}

fn model(error: impl Into<ModelError>) -> Refused {
    refused("FUELGAS", ExampleError::Model(error.into()))
}

pub fn smoke() -> Smoke {
    Smoke {
        oxygen: O2,
        nitrogen: N2,
        water: WATER,
        carbon_dioxide: CO2,
        sulfur_dioxide: SO2,
        // Cracked gasoline.
        rest: super::behind(3),
    }
}

pub(super) fn joules(basis: &Basis, stream: &ProcessStream) -> f64 {
    let reference = basis.caloric.reference();
    stream.enthalpy.flow_enthalpy_on(reference).unwrap() as f64
}

/// The heat of a gas at a temperature, J.
pub(super) fn warm(basis: &Basis, gas: &StreamInventory, kelvin: f64) -> f64 {
    let vapor = CaloricPhase::Vapor;
    joules(basis, &basis.stream(gas.clone(), kelvin, 1e5, vapor))
}

/// The exchanger between the hydrotreater's outlet and its feed, and what its heater still gives, J.
fn hydrotreater(
    basis: &Basis,
    whole: &Whole<'_>,
    approach_k: f64,
) -> Result<(Exchanged, f64), HeaterError> {
    let inlets = whole.rest.inlets("HYDROTREATER");
    let kernel = whole.units.hydrotreater.inner();
    let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[])?;
    let o = &whole.units.site.bed;
    let phase = |ix: Option<ComponentIx>| match ix {
        Some(ix) if basis.oils.contains(&ix) => CaloricPhase::Liquid,
        _ => CaloricPhase::Vapor,
    };
    let heat = |inventory: StreamInventory| {
        move |kelvin: f64| -> Result<f64, ModelError> {
            let (layout, weights) = (&basis.layout, &basis.weights);
            let priced = basis.caloric.evaluate_mixed(
                layout,
                &inventory,
                weights,
                kelvin,
                o.pressure_pa,
                phase,
            )?;
            Ok(priced.unrounded_j)
        }
    };
    let both = [inlets[0].inventory.clone(), inlets[1].inventory.clone()];
    let feed = heat(StreamInventory::mix(&basis.layout, &both).map_err(ModelError::from)?);
    let outlet = heat(run.output.outlets[0].inventory.clone());
    let comes: f64 = inlets.iter().map(|inlet| joules(basis, inlet)).sum();
    let passed = exchange(&feed, comes, &outlet, run.outlet_k, approach_k)?;
    Ok((passed, feed(o.inlet_k)? - comes - passed.joule))
}

/// What the coker's heater gives, J. Everything is counted from the temperature at which the network's books take the products in.
fn coker(basis: &Basis, whole: &Whole<'_>, choices: &Choices) -> f64 {
    let run = coked(basis, whole);
    let drum_k = whole.front.coker.inner().operation().outlet_k - COOLS_F / 1.8;
    let cold = joints::COOLED_K;
    let feed = &whole.inlets("COKER")[0];
    let oil = gravity(basis, &feed.inventory);
    let kg = |stream: &ProcessStream| 1e3 * tonnes(basis, stream);
    let [coke, gas, naphtha, gas_oil] = &run.output.outlets[..] else {
        unreachable!("a coker has four outlets")
    };
    let carbon = |kelvin| graphite().enthalpy(kelvin).unwrap() / 0.012_011;
    let liquid = |kelvin, gravity| cuts::heat(kelvin, gravity).liquid;
    let vapor = |gravity| cuts::heat(drum_k, gravity).vapor;
    let inlet = choices.coker_inlet_k;
    let liquids = [(naphtha, GRAVITY[0]), (gas_oil, GRAVITY[1])];
    let boiled = liquids.map(|(stream, g)| kg(stream) * (vapor(g) - liquid(cold, g)));
    let fresh = kg(feed);
    run.output.heat_into_unit_j as f64
        + kg(coke) * (carbon(drum_k) - carbon(cold))
        + warm(basis, &gas.inventory, drum_k)
        - warm(basis, &gas.inventory, cold)
        + boiled.iter().sum::<f64>()
        + choices.recycle * fresh * (vapor(GRAVITY[1]) - liquid(inlet, GRAVITY[1]))
        - fresh * (liquid(inlet, oil) - liquid(cold, oil))
}

/// What the heater before the cracker gives to both vacuum gas oils, J, from where the preheat train leaves them.
fn cracker(whole: &Whole<'_>, train: &Preheat) -> f64 {
    let wanted = whole.front.cracker.inner().operation().preheat_k;
    let oils = [("light_gas_oil", 0), ("heavy_gas_oil", 1)];
    let each = oils.map(|(name, side)| {
        let place = ORDER
            .iter()
            .position(|one| (one.0, one.1) == ("VACUUM", name));
        let from = train.warmed.exchangers[place.unwrap()].hot_out_k;
        let (stream, _, _) = preheat::hot(whole, "VACUUM", Leaves::Side(side));
        stream.joule_h(wanted) - stream.joule_h(from)
    });
    each.iter().sum()
}

/// The heat that every heater of [`FIRES`] gives, J, in their order and without the boilers, and the exchanger before the diesel's hydrotreater.
pub fn duties(
    basis: &Basis,
    whole: &Whole<'_>,
    train: &Preheat,
    naphtha: &Treated,
    choices: &Choices,
) -> Result<([f64; 11], Exchanged), HeaterError> {
    let inlets = whole.rest.inlets("REFORMER");
    let kernel = whole.units.reformer.inner();
    let reformed = kernel.evaluate_with_report(&basis.layout, &inlets, &[])?;
    let outlet_pa = reformed.outlet.pascal;
    let (_, given) = refinery::reformer_fires(basis, &whole.units, &whole.rest, outlet_pa)?;
    let (exchanged, treated) = hydrotreater(basis, whole, choices.approach_k)?;
    let [[crude, _], [residue, _]] = train.heaters;
    let duties = [
        crude,
        residue,
        given[0] as f64,
        given[1] as f64,
        given[2] as f64,
        given[3] as f64,
        treated,
        coker(basis, whole, choices),
        cracker(whole, train),
        naphtha.run.charge_j,
        naphtha.run.settled.reboiler_w,
    ];
    Ok((duties, exchanged))
}

/// The chimneys of the heaters, in the order of [`duties`].
pub fn stacks() -> impl Iterator<Item = Stack> {
    let heaters = FIRES.iter().enumerate().filter(|(i, _)| *i != BOILERS);
    heaters.map(|(_, fire)| fire.2)
}

/// The absorber at this pressure and the regenerator of its solvent.
pub fn circuit(
    basis: &Basis,
    pascal: f64,
) -> Result<(AbsorberKernel<'_>, RegeneratorKernel<'_>), ModelError> {
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let system = refinery::amine_system;
    let operation = AbsorberOperation {
        trains: TRAINS,
        pressure_pa: pascal,
        ..refinery::absorber_operation()
    };
    let card = basis.unit("card:amine:l1:mdea-contactor@1.0.0");
    let absorber = AbsorberKernel::new(layout, card, system(), weights, caloric, operation)?;
    let operation = refinery::regenerator_operation();
    let card = basis.unit("card:amine:l1:mdea-stripper@1.0.0");
    let regenerator = RegeneratorKernel::new(layout, card, system(), weights, caloric, operation)?;
    Ok((absorber, regenerator))
}

/// How warm the mixed gas is, K. The vapor of the oils came with `dry_k`, and the Bureau of Standards' law says what it takes to warm it.
pub fn mixed_k(basis: &Basis, own: &OwnGas, dry_k: f64) -> Result<f64, ModelError> {
    let (mixed, oils) = (own.mixed(), own.outlet("OILVAPOR", 1));
    let masses = oils
        .inventory
        .cut_masses_fg(&basis.layout, &basis.weights)?;
    let vapor = |kelvin: f64| -> f64 {
        let each = masses.iter().map(|(ix, fg)| {
            let which = usize::from(*ix != super::behind(3));
            *fg as f64 / 1e18 * cuts::heat(kelvin, OIL_GRAVITY[which]).vapor
        });
        each.sum()
    };
    let rows = mixed.inventory.rows().iter();
    let molecules = rows.filter(|row| !oils.inventory.rows().contains_key(row.0));
    let molecules: Vec<_> = molecules.map(|(ix, amount)| (*ix, *amount)).collect();
    let molecules = StreamInventory::new(&basis.layout, molecules, [])?;
    let brought = joules(basis, mixed) - joules(basis, oils);
    // Both parts take more heat the warmer they get.
    let [mut low, mut high] = [300.0, 400.0];
    while high - low > 1e-9 {
        let kelvin = f64::midpoint(low, high);
        let taken = warm(basis, &molecules, kelvin) + vapor(kelvin) - vapor(dry_k);
        if taken < brought {
            low = kelvin;
        } else {
            high = kelvin;
        }
    }
    Ok(f64::midpoint(low, high))
}

/// Washes the refinery's gases and mixes them.
fn wash(
    basis: &Basis,
    feeds: &BTreeMap<Port, ProcessStream>,
    dry: &GasPlantRun,
    pascal: f64,
) -> Result<FlowsheetResult, Refused> {
    let case = Case::default();
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let map: fn(ModelError) -> ExampleError = ExampleError::Model;
    let aside = basis.card("oilvapor:l0");
    let aside = SetAside::new(
        layout,
        &aside,
        weights,
        caloric,
        dry.washed.kelvin[0],
        pascal,
    );
    let (absorber, regenerator) = circuit(basis, pascal).map_err(model)?;
    let absorber = MapError::new(absorber, map);
    let guess = refinery::lean_guess(basis, absorber.inner(), TRAINS, &case);
    let aside = MapError::new(aside.map_err(model)?, map);
    let regenerator = MapError::new(regenerator, map);
    let mixer = MapError::new(
        Mixer::new(basis.card("fuelgas:l0"), 4).unwrap(),
        ExampleError::Network,
    );
    let kernels: Kernels<'_> = BTreeMap::from([
        (id("OILVAPOR"), &aside as _),
        (id("GASABSORBER"), &absorber as _),
        (id("GASREGENERATOR"), &regenerator as _),
        (id("FUELGAS"), &mixer as _),
    ]);
    let opening = FlowsheetState {
        holdups: BTreeMap::new(),
        tears: BTreeMap::from([(port("GASREGENERATOR", 0), guess)]),
    };
    settle(basis, WIRING, &kernels, feeds, &opening, &case)
}

/// Burns the mixed gas, each heater its part, and one of them under what is left of the tail gas of the sulfur plant, which has the `acid` gases.
fn burn(
    basis: &Basis,
    gas: &ProcessStream,
    fired: &[Fired],
    plant: &Plant,
    acid: [&ProcessStream; 2],
) -> Result<(BTreeMap<Port, ProcessStream>, FlowsheetResult), Refused> {
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let map: fn(ModelError) -> ExampleError = ExampleError::Model;
    // Whole joules an hour are fine enough to share a gas by.
    let parts = fired.iter().map(|one| one.gross_j.round() as u64).collect();
    let splitter = ExactSplitter::new(basis.card("burners:l0"), parts);
    let splitter = splitter.map_err(|error| refused("BURNERS", ExampleError::Network(error)))?;
    let splitter = MapError::new(splitter, ExampleError::Network);
    let mut feeds = BTreeMap::from([(port("BURNERS", 0), gas.clone())]);
    let mut fires = Vec::new();
    for ((name, _, stack), one) in FIRES.iter().zip(fired) {
        let (card, kept, more) = match *name {
            sulfur::UNIT => {
                let card = basis.unit("card:sru:l1:claus-at-equilibrium@1.1.0");
                (card, &plant.kept[..], plant.air.iter().sum())
            }
            _ => {
                let card = basis.card(&format!("{}:l1", name.to_lowercase()));
                (card, &[][..], 0.0)
            }
        };
        let kelvin = stack.kelvin;
        let fire = FireKernel::keeping(layout, card, smoke(), weights, caloric, kelvin, kept);
        fires.push((*name, MapError::new(fire.map_err(model)?, map)));
        let blown = air(layout, weights, caloric, &smoke(), one.flue.air + more);
        feeds.insert(port(name, 1), blown.map_err(model)?);
    }
    for (inlet, gas) in (2..).zip(acid) {
        feeds.insert(port(sulfur::UNIT, inlet), gas.clone());
    }
    let mut kernels: Kernels<'_> = BTreeMap::from([(id("BURNERS"), &splitter as _)]);
    kernels.extend(fires.iter().map(|(name, fire)| (id(name), fire as _)));
    let nothing = refinery::nothing();
    let burnt = settle(basis, WIRING, &kernels, &feeds, &nothing, &Case::default())?;
    Ok((feeds, burnt))
}

/// All that the steam's circle needs to know and does not change.
struct Needs {
    /// What the cracker's flue gas, the hydrogen plant's furnace and the sulfur plant give to boilers, J.
    given_j: [f64; 3],
    furnace: Coil,
    /// Unit, main, kilograms, and how hot the unit takes it, K.
    fed: [(&'static str, usize, f64, f64); 4],
    /// Heat, J, and temperature, K.
    reboilers: Vec<(&'static str, f64, f64)>,
    condensers: [f64; 3],
    cold: Cold,
    warmth: Warmth,
}

/// The gross heat of all that burns in the hydrogen plant's furnace, J.
pub fn furnace_gross_j(basis: &Basis, whole: &Whole<'_>) -> Result<f64, ModelError> {
    let layout = &basis.layout;
    let burned = whole.rest.inlets("FURNACE");
    let burned: Vec<_> = burned[..3].iter().map(|s| s.inventory.clone()).collect();
    let burned = StreamInventory::mix(layout, &burned)?;
    let burned = burning(layout, &basis.weights, &basis.caloric, &smoke(), &burned)?;
    Ok(burned.gross_j)
}

/// The heat of the furnace's flue gas, and what it warms before it raises steam: how much that leaves for the steam, J, and the coil.
fn furnace(
    basis: &Basis,
    whole: &Whole<'_>,
    [steam_kg, steam_k]: [f64; 2],
) -> Result<(f64, Coil), ModelError> {
    let layout = &basis.layout;
    // The furnace's walls lose as much of its gross heat as those of every heater here.
    let walls_j = WALLS * furnace_gross_j(basis, whole)?;
    let (_, report) = whole.rest.furnace(basis);
    let brings_j = report.steam_and_walls_j as f64 - walls_j;

    let high = steam_j_kg(STEAM_K, STEAM_PA)?;
    let superheat_j = steam_kg * (steam_j_kg(steam_k, STEAM_PA)? - high);
    let feed = &whole.rest.inlets("SMR")[0].inventory;
    let rows = feed.rows().iter().filter(|row| *row.0 != WATER);
    let rows: Vec<_> = rows.map(|(ix, amount)| (*ix, *amount)).collect();
    let gas = StreamInventory::new(layout, rows, [])?;
    let warmed_j = warm(basis, &gas, steam_k) - warm(basis, &gas, joints::FIRED_K);
    let heat_j = superheat_j + warmed_j;

    // A micromole of butane comes through the burners. It holds no heat worth a name, and its record ends at 1000 K.
    let of = smoke();
    let burnt = [
        of.oxygen,
        of.nitrogen,
        of.water,
        of.carbon_dioxide,
        of.sulfur_dioxide,
    ];
    let flue = whole.rest.outlet("FURNACE", 0).inventory.rows().iter();
    let flue = flue.filter(|row| burnt.contains(row.0));
    let flue: Vec<_> = flue.map(|(ix, amount)| (*ix, *amount)).collect();
    let flue = &StreamInventory::new(layout, flue, [])?;
    let chimney_k = refinery::furnace_operation(0).stack_k;
    let chimney_j = warm(basis, flue, chimney_k);
    let coil = coils::in_the_furnace(
        |kelvin| Ok((warm(basis, flue, kelvin) - chimney_j) / HOUR_S),
        brings_j / HOUR_S,
        heat_j / HOUR_S,
        [STEAM_K, steam_k],
        [chimney_k, HOTTEST_FLUE_K],
    )?;
    Ok((brings_j - heat_j, coil))
}

fn needs(
    basis: &Basis,
    whole: &Whole<'_>,
    dry: &GasPlantRun,
    train: &Preheat,
    pushed: &[Pushed],
    washed: &FlowsheetResult,
    plant_of_sulfur: &Plant,
) -> Result<Needs, ModelError> {
    let layout = &basis.layout;
    let flue = &whole.outlet("CRACKER", 3).inventory;
    let hot = whole.front.cracker.inner().operation().flue_k;
    let cracker_j = warm(basis, flue, hot) - warm(basis, flue, COOLED_FLUE_K);

    let water = |stream: &ProcessStream| kmol(stream, WATER) * WATER_KG;
    let front = &whole.front;
    let towers = [&front.tower, &front.vacuum].map(|tower| tower.inner().operation().tower.steam_k);
    let cracker_k = plant("cracker/pashikanti", "steam_temperature") + ZERO_K;
    let reformer_k = plant("smr/petrokemija", "inlet_temperature");
    let low = |unit, index: usize, kelvin| (unit, LOW, water(&whole.inlets(unit)[index]), kelvin);
    let reformed = water(&whole.rest.inlets("SMR")[0]);
    let fed = [
        low("TOWER", 1, towers[0]),
        low("VACUUM", 1, towers[1]),
        low("CRACKER", 2, cracker_k),
        ("SMR", HIGH, reformed, reformer_k),
    ];
    let (furnace_j, coil) = furnace(basis, whole, [reformed, reformer_k])?;

    let last = |of: &[f64]| of[of.len() - 1];
    let column = whole.front.dehexanizer.inner();
    let first = column.evaluate_with_report(layout, &whole.inlets("DEHEXANIZER"), &[])?;
    let run = |i: usize, name: &str| {
        let inlets = whole.rest.inlets(name);
        whole.units.columns[i]
            .inner()
            .evaluate_with_report(layout, &inlets, &[])
    };
    let columns = [first, run(0, "STABILIZER")?, run(1, "SPLITTER")?];
    let names = ["DEHEXANIZER", "STABILIZER", "SPLITTER"];
    let reboiled = names.into_iter().zip(&columns);
    let reboiled =
        reboiled.map(|(name, run)| (name, run.settled.reboiler_w, last(&run.settled.kelvin)));
    let mut reboilers: Vec<_> = reboiled.collect();
    let condensers = columns.each_ref().map(|run| run.settled.condenser_w);

    let trays = whole.units.columns[0].inner().duty().trays;
    let head = Head::of(&columns[1], trays.condenser_pa.unwrap_or(trays.top_pa));
    let drum_w = pumps::propane_w(basis, whole, pushed)?;
    let cold = cold::run(head, [drum_w, reformer_drums()[2].kelvin], 0.0);
    let cold = cold.map_err(gas_machines::refused)?;
    for (name, settled) in [
        ("GASPLANT/desorber", &dry.run.desorber),
        ("GASPLANT/stabilizer", &dry.run.stabilizer),
    ] {
        reboilers.push((name, last(&settled.given_w), last(&settled.kelvin)));
    }
    let first = &whole.rest.inlets("REGENERATOR")[0];
    let second = &washed.units[&id("GASABSORBER")].outlets[1];
    for (name, rich) in [("REGENERATOR", first), ("GASREGENERATOR", second)] {
        let kernel = whole.units.regenerator.inner();
        let run = kernel.evaluate_with_report(layout, std::slice::from_ref(rich), &[])?;
        let heat = run.evaluation.utilities.heating_j as f64;
        reboilers.push((name, heat, run.regeneration.reboiler_k));
    }
    let [first, second] = plant_of_sulfur.train.warmed_j;
    let cleaned = &plant_of_sulfur.cleaned;
    reboilers.extend([
        ("SULFUR/heater.1", first, sulfur::BEDS_K[0]),
        ("SULFUR/heater.2", second, sulfur::BEDS_K[1]),
        ("SULFUR/heater.3", cleaned.warmed_j, tail_gas::BED_K),
        (
            "SULFUR/regenerator",
            cleaned.reboiled_j,
            cleaned.regenerated.reboiler_k,
        ),
    ]);
    // Where hot products are not enough. An hour in which they are asks for no steam here.
    let warmth = warmth::run(whole, train, columns.each_ref())?;
    let helped = TAKERS.into_iter().zip(warmth.rest);
    reboilers.extend(helped.map(|(name, (watt, kelvin))| (name, watt * HOUR_S, kelvin)));
    Ok(Needs {
        given_j: [cracker_j, furnace_j, plant_of_sulfur.gives_j],
        furnace: coil,
        fed,
        reboilers,
        condensers,
        cold,
        warmth,
    })
}

/// Who makes steam, who uses it, and what it does on its way. The superheat of the low main's steam comes from the crude heater, what that burns is missing under
/// the boilers, and how warm the low main is hangs on their steam. So the fires and the mains are found in turns.
fn circle(
    gas: &GasData,
    burning: &Burning,
    duties: [f64; 12],
    needs: &Needs,
    warmer_k: f64,
) -> Result<(Vec<Fired>, Steam), Refused> {
    let gone = |error: GasError| model(error);
    let takes = steam_takes().map_err(gone)?;
    let ask: Vec<_> = needs
        .reboilers
        .iter()
        .map(|r| (r.1 / HOUR_S, r.2))
        .collect();
    let mut fed_kg_s = [0.0; 3];
    for (_, main, kilograms, _) in needs.fed {
        fed_kg_s[main] += kilograms / HOUR_S;
    }
    let mut hotter_j = 0.0;
    for _ in 0..TURNS {
        let mut asks: Vec<_> = duties.into_iter().zip(stacks()).collect();
        asks[0].0 += hotter_j;
        let mut fired = portions(gas, burning, &asks, BOILER_STACK).map_err(heater)?;
        // It names the boilers last.
        fired[BOILERS..].rotate_right(1);
        let [cracker_j, furnace_j, sulfur_j] = needs.given_j;
        let made = [
            ("cracker", cracker_j / takes),
            ("furnace", furnace_j / takes),
            ("boilers", fired[BOILERS].given_j / takes),
            ("sulfur-plant", sulfur_j / takes),
        ];
        let asked = Asked {
            made_kg_s: made.iter().map(|one| one.1).sum::<f64>() / HOUR_S,
            fed_kg_s,
            reboilers: &ask,
            warmer_k,
        };
        let mut mains = mains(&asked, FULL_KG_S).map_err(gone)?;
        let fed = needs.fed.map(|(unit, main, kilograms, kelvin)| {
            let from = &mains.steam[main];
            let hotter = steam_j_kg(kelvin, from.pascal)? - from.j_kg;
            Ok(Fed {
                unit,
                main,
                kilograms,
                kelvin,
                superheat_j: kilograms * hotter,
            })
        });
        let fed: Vec<Fed> = fed.into_iter().collect::<Result<_, _>>().map_err(gone)?;
        let next = superheat_j(&fed);
        if (next - hotter_j).abs() > STILL * next.abs() {
            hotter_j = next;
            continue;
        }
        // The mains take the condenser's design pressure for granted. What it really is follows from its steam and its water.
        let back = mains.reboilers.iter().zip(&needs.reboilers);
        let back = back.map(|(one, asks)| (one.1, asks.2 + warmer_k));
        let water = Water::new(
            asked.made_kg_s,
            fed_kg_s.iter().sum(),
            back,
            mains.steam[LOW],
        );
        let run = water.and_then(|water| water.run(pumps::tower_k()[0]));
        let (deaerated, shell) = run.map_err(gone)?;
        mains.parts[2] = shell.fall;
        let taken = needs.reboilers.iter().zip(&mains.reboilers);
        let condensed = taken
            .map(|(&(name, joule, kelvin), one)| (name, joule, kelvin, one.1 * HOUR_S))
            .collect();
        let steam = Steam {
            made,
            fed,
            condensed,
            condensers: needs.condensers,
            mains,
            shell,
            cold: needs.cold.clone(),
            deaerated,
        };
        return Ok((fired, steam));
    }
    Err(gone(GasError::NoConvergence { iterations: TURNS }))
}

/// What the refinery does with its own gas in one hour. `dry` is the gas plant's run in that hour.
pub fn run(basis: &Basis, whole: &Whole<'_>, dry: &GasPlantRun) -> Result<OwnGas, Refused> {
    run_with(basis, whole, dry, &Choices::default())
}

pub fn run_with(
    basis: &Basis,
    whole: &Whole<'_>,
    dry: &GasPlantRun,
    choices: &Choices,
) -> Result<OwnGas, Refused> {
    static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());
    let given = |unit: &str, index: usize| match unit {
        "GASPLANT" => whole.outlet(unit, index).clone(),
        _ => whole.rest.outlet(unit, index).clone(),
    };
    let feeds = GASES.map(|(from, _, to)| (port(to.0, to.1), given(from.0, from.1)));
    let mut feeds = BTreeMap::from(feeds);
    let acid = feeds.remove(&port(sulfur::UNIT, 2)).unwrap();
    let pascal = whole.front.gas_plant.inner().duty().wash.pascal;
    let washed = wash(basis, &feeds, dry, pascal)?;
    let mixed = &washed.units[&id("FUELGAS")].outlets[0];
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let gas = burning(layout, weights, caloric, &smoke(), &mixed.inventory).map_err(model)?;
    let naphtha = naphtha_treater::run(basis, whole)?;
    let train = preheat(whole).expect("a train between towers that have been solved");
    let found = duties(basis, whole, &train, &naphtha, choices);
    let (duties, exchanged) = found.map_err(heater)?;
    let acid = [&acid, &washed.units[&id("GASREGENERATOR")].outlets[1]];
    let plant = sulfur::run(basis, acid);
    let plant = plant.map_err(|error| refused(sulfur::UNIT, ExampleError::Model(error)))?;
    let duties = std::array::from_fn(|i| duties.get(i).copied().unwrap_or(plant.asks_j));
    let pushed = gas_machines::run(basis, whole).map_err(|error| refused("FUELGAS", error))?;
    let needs = needs(basis, whole, dry, &train, &pushed, &washed, &plant).map_err(model)?;
    let (fired, steam) = circle(&GAS, &gas, duties, &needs, choices.warmer_k)?;
    let hottest = steam.fed.iter().filter(|one| one.main == LOW);
    let hottest = hottest.map(|one| one.kelvin).fold(0.0, f64::max);
    let before = coils::in_the_crude_heater(
        &GAS,
        &fired[0],
        steam.superheat_j() / HOUR_S,
        [steam.mains.steam[LOW].kelvin, hottest],
        train.crude[1],
        train.warmed.kelvin,
    );
    let before = before.map_err(model)?;
    let (blown, burnt) = burn(basis, mixed, &fired, &plant, acid)?;
    feeds.extend(blown);
    Ok(OwnGas {
        washed,
        desalter: train.washed,
        burnt,
        feeds,
        gas,
        fired,
        exchanged,
        naphtha,
        pushed,
        warmth: needs.warmth,
        sulfur: plant,
        steam,
        coils: (before, needs.furnace),
    })
}

impl OwnGas {
    pub fn outlet(&self, unit: &str, index: usize) -> &ProcessStream {
        let unit = id(unit);
        let mut parts = [&self.washed, &self.burnt].into_iter();
        let found = parts.find_map(|part| part.units.get(&unit));
        &found.unwrap().outlets[index]
    }

    /// The gas that all burners share.
    pub fn mixed(&self) -> &ProcessStream {
        self.outlet("FUELGAS", 0)
    }

    /// The air for the burners, by the name of the unit that draws it.
    pub fn comes(&self) -> Vec<(&'static str, &ProcessStream)> {
        let blown = FIRES.iter();
        let blown = blown.map(|fire| (fire.0, &self.feeds[&port(fire.0, 1)]));
        blown.collect()
    }

    pub fn leaves(&self) -> Vec<(&'static str, &ProcessStream)> {
        let products = PRODUCTS.iter();
        let products = products.map(|p| (p.0, self.outlet(p.1, p.2)));
        products.collect()
    }

    /// What a fire of [`FIRES`] gives to anything but its walls, J: a heater to its tubes, and the sulfur plant to the boilers' water and the cooling water,
    /// less what it takes from steam.
    pub fn given_j(&self, fire: usize) -> f64 {
        match fire {
            SULFUR => {
                let (plant, cleaned) = (&self.sulfur, &self.sulfur.cleaned);
                let warmed_j = plant.train.warmed_j.iter().sum::<f64>() + cleaned.warmed_j;
                plant.gives_j + cleaned.cooled_j - warmed_j - cleaned.reboiled_j
            }
            _ => self.fired[fire].given_j,
        }
    }

    /// Heat into every unit here, J.
    pub fn heat_j(&self) -> i128 {
        let parts = [&self.washed, &self.burnt];
        let units = parts.iter().flat_map(|part| part.units.values());
        units.map(|unit| i128::from(unit.heat_into_unit_j)).sum()
    }
}

/// Millionths of hydrogen sulfide among the molecules of the gas that burns.
pub fn sulfide_ppm(own: &OwnGas) -> f64 {
    let rows = own.mixed().inventory.rows().keys();
    let all: f64 = rows.map(|ix| kmol(own.mixed(), *ix)).sum();
    1e6 * kmol(own.mixed(), refinery::H2S) / all
}

/// The report's lines of this part.
pub fn report(basis: &Basis, own: &OwnGas) -> Vec<refinery::Line> {
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let line = |unit, model, level, values| refinery::Line {
        unit,
        model,
        level,
        values,
        seconds: 0.0,
    };
    let (gas, steam) = (own.mixed(), &own.steam);
    let gross: f64 = own.fired.iter().map(|one| one.gross_j).sum();
    let mut lines = vec![line(
        "FUELGAS",
        "FORL's amine circuit once more, and the refinery's gases mixed",
        1,
        vec![
            ("t_h", tonnes(basis, gas)),
            ("gross_mw", megawatts(own.gas.gross_j)),
            ("hydrogen_sulfide_ppm", sulfide_ppm(own)),
            (
                "hydrogen_sulfide_washed_out_kg_h",
                kmol(own.outlet("GASREGENERATOR", 1), refinery::H2S) * 34.076,
            ),
        ],
    )];
    for ((unit, _, _), one) in FIRES.iter().zip(&own.fired) {
        let flue = own.outlet(unit, 0);
        lines.push(line(
            unit,
            "heat given, a measured chimney and the refinery's own gas",
            1,
            vec![
                ("given_mw", megawatts(one.given_j)),
                ("gross_mw", megawatts(one.gross_j)),
                ("fuel_t_h", tonnes(basis, gas) * one.gross_j / gross),
                ("carbon_dioxide_t_h", kmol(flue, CO2) * 44.009 / 1e3),
                ("sulfur_dioxide_kg_h", kmol(flue, SO2) * 64.058),
            ],
        ));
    }
    let made = |i: usize| steam.made[i].1 / 1e3;
    lines.push(line(
        "STEAM",
        "an account by heat and by main, no pipes",
        1,
        vec![
            ("made_by_the_cracker_t_h", made(0)),
            ("made_by_the_furnace_t_h", made(1)),
            ("made_by_the_boilers_t_h", made(2)),
            ("made_by_the_sulfur_plant_t_h", made(3)),
            (
                "fed_t_h",
                steam.fed.iter().map(|one| one.kilograms).sum::<f64>() / 1e3,
            ),
            (
                "condensed_t_h",
                steam.condensed.iter().map(|one| one.3).sum::<f64>() / 1e3,
            ),
            ("to_the_condenser_t_h", steam.left() / 1e3),
        ],
    ));
    let behind = |i: usize| steam.mains.parts[i].behind.kelvin - ZERO_K;
    let watt = |i: usize| steam.mains.parts[i].watt / 1e6;
    lines.push(line(
        "TURBINE",
        "a published line of power over flow, FrankenSim's steam",
        1,
        vec![
            ("power_mw", steam.mains.watt() / 1e6),
            ("to_the_middle_main_mw", watt(0)),
            ("to_the_low_main_mw", watt(1)),
            ("to_the_condenser_mw", watt(2)),
            ("middle_main_c", behind(0)),
            ("low_main_c", behind(1)),
            ("dry_at_the_condenser", steam.mains.parts[2].behind.dry),
        ],
    ));
    let train = &own.sulfur.train;
    let left = own.outlet(sulfur::UNIT, 0);
    lines.push(line(
        "SULFURPLANT",
        "chemical equilibrium in a furnace and two beds, NASA's records",
        2,
        vec![
            ("sulfur_t_h", sulfur::tonnes(&own.sulfur)),
            ("recovered", own.sulfur.recovered()),
            ("recovered_by_the_beds", train.recovered()),
            ("made_in_the_furnace", sulfur::made_in_the_furnace(train)),
            ("furnace_c", train.furnace_k - ZERO_K),
            ("first_bed_c", train.beds_k[0] - ZERO_K),
            ("second_bed_c", train.beds_k[1] - ZERO_K),
            ("steam_mw", megawatts(own.sulfur.gives_j)),
            ("sulfur_dioxide_kg_h", kmol(left, SO2) * 64.058),
        ],
    ));
    let cleaned = &own.sulfur.cleaned;
    lines.push(line(
        "TAILGASUNIT",
        "chemical equilibrium in a bed, and a closed circuit of amine",
        1,
        vec![
            ("bed_c", cleaned.bed_k - ZERO_K),
            ("hydrogen_sulfide_before_ppm", 1e6 * cleaned.sour()),
            ("hydrogen_sulfide_behind_ppm", 1e6 * cleaned.absorbed.h2s),
            ("steam_mw", megawatts(cleaned.warmed_j + cleaned.reboiled_j)),
            ("cooling_water_mw", megawatts(cleaned.cooled_j)),
            ("sour_water_t_h", cleaned.water * 18.015e-6),
        ],
    ));
    let e = &own.exchanged;
    lines.push(line(
        "TREATEREXCHANGER",
        "the hydrotreater's outlet warms its feed",
        1,
        vec![
            ("passed_mw", megawatts(e.joule)),
            ("closest_k", e.closest_k),
            ("feed_out_k", e.feed_out_k),
        ],
    ));
    lines
}
