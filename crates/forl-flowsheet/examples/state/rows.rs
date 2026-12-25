//! The rows of a plant state for the units behind the reformer's and the hydrotreater's feed: `plant_state.rs` writes them for the refinery that buys
//! both, `crude_state.rs` for the one that makes them from crude. The format is described in `plant_state.rs`.
//!
//! The file that includes this one has the refinery as `refinery` and the length of a step as `STEP_S`.

use super::STEP_S;
use super::refinery::{
    Basis, FEEDS, H2, LINKS, Outcome, PRODUCTS, REFORMING, Units, absorber_operation,
    bed_operation, furnace_operation, hds_kinetics, id, kmol, plant::plant, reformer_drums,
    reforming_tubes, regenerator_operation, shift_beds,
};
use forl_flowsheet::Port;
use forl_flowsheet::heaters::{
    AIR_K, APPROACH_K, CHARGE_STACK, FUEL, INTERHEATERS_STACK, Stack, WALLS, exchange, fire,
};
use forl_flowsheet::hydrogen_plant::STACK_PA;
use forl_flowsheet::light_column::kernel::{ColumnRun, Duty};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::GasData;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{
    ComponentIx, ComponentKind, FlowEnthalpyPort, MaterialAmount, ProcessStream,
};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_unitops::amine::stripper::RichSolvent;
use forl_unitops::hydrotreater::HydrotreaterConditions;
use forl_unitops::hydrotreater::bed::AdiabaticBed;
use forl_unitops::reformer::train::Flows;
use std::fmt::{Display, Write};
use std::sync::LazyLock;

/// The units, their level in `docs/twin.md` and what computes them.
pub const UNITS: [(&str, u8, &str); 22] = [
    ("NAPHTHA", 0, "invented:joints"),
    ("REFORMER", 3, "model:forl_unitops::reformer::train"),
    ("REFSEP", 1, "model:forl_flowsheet::drum"),
    ("REFSPLIT", 0, "invented:joints"),
    ("RECONTACT1", 1, "model:forl_flowsheet::drum"),
    ("RECONTACT2", 1, "model:forl_flowsheet::drum"),
    ("REFOIL", 0, "invented:joints"),
    ("STABILIZER", 2, "model:forl_flowsheet::light_column"),
    ("SPLITTER", 2, "model:forl_flowsheet::light_column"),
    ("SMR", 3, "model:forl_unitops::smr::tube"),
    ("SHIFT", 2, "model:forl_flowsheet::hydrogen_plant"),
    ("KNOCKOUT", 0, "invented:joints"),
    ("PURIFIER", 0, "invented:joints"),
    ("FURNACE", 3, "model:forl_flowsheet::hydrogen_plant"),
    ("PSA", 0, "invented:joints"),
    ("HEADER", 0, "invented:joints"),
    ("HTGAS", 0, "invented:joints"),
    ("HYDROTREATER", 3, "model:forl_unitops::hydrotreater::bed"),
    ("HTSEP", 0, "invented:joints"),
    ("ABSORBER", 3, "model:forl_unitops::amine::contactor"),
    ("PURGE", 0, "invented:joints"),
    ("REGENERATOR", 3, "model:forl_unitops::amine::stripper"),
];

/// Where a number comes from: a level and a source. No level: a source prints the number.
pub type Origin<'a> = (Option<u8>, &'a str);

pub const JOINTS: Origin<'static> = (Some(0), "invented:joints");
/// Where the feeds' flows and temperatures come from, in the order of `FEEDS`.
const FEED_ORIGINS: [[Origin<'static>; 2]; 5] = [
    [(None, "figure:reformer/pashikanti/feed_rate"), JOINTS],
    [
        (Some(0), "invented:a tenth of smr/petrokemija/feed_flow"),
        (None, "figure:smr/petrokemija/inlet_temperature"),
    ],
    [
        (
            Some(0),
            "invented:the hour's share of hydrotreater/bandar-abbas/lhsv",
        ),
        JOINTS,
    ],
    // As much as the furnace asks for.
    [(Some(3), "model:forl_flowsheet::hydrogen_plant"), JOINTS],
    [(Some(3), "model:forl_flowsheet::hydrogen_plant"), JOINTS],
];

/// The bed's pressure. Neither the plant's paper nor the model has a pressure drop, and the absorber runs at the same pressure.
const HYDROTREATING: Origin<'static> = (None, "figure:hydrotreater/bandar-abbas/pressure");
/// The components of a crude stand for the cuts of its assay.
const ASSAYED: Origin<'static> = (Some(1), "model:forl_flowsheet::crude_tower");
const REBOILER: Origin<'static> = (None, "figure:amine-circuit/signalta-a/reboiler_pressure");
/// The model has no pressure drop, so the gas leaves the beds at the pressure of their inlet.
const SHIFTING: Origin<'static> = (None, "figure:hydrogen-plant/netl/shift_inlet_pressure");
const AS_THE_FIRST: Origin<'static> = (Some(0), "invented:as before the first bed");
const OUTDOORS: Origin<'static> = (Some(0), "invented:one atmosphere");
const STACK: Origin<'static> = (None, "figure:hydrogen-plant/netl/stack_temperature");
/// The drums behind the reformer, in the order of `reformer_drums`, and where their temperatures and pressures come from.
const DRUMS: [(&str, [Origin<'static>; 2]); 3] = [
    (
        "REFSEP",
        [
            (None, "figure:reformer/pashikanti/separator_temperature"),
            (None, "figure:reformer/pashikanti/separator_pressure"),
        ],
    ),
    (
        "RECONTACT1",
        [
            (
                None,
                "figure:reformer/pashikanti/first_recontactor_temperature",
            ),
            (
                None,
                "figure:reformer/pashikanti/first_recontactor_pressure",
            ),
        ],
    ),
    (
        "RECONTACT2",
        [
            (
                None,
                "figure:reformer/pashikanti/second_recontactor_temperature",
            ),
            (
                None,
                "figure:reformer/pashikanti/second_recontactor_pressure",
            ),
        ],
    ),
];
/// The columns behind the drums, in the order of `reformer_columns`, and where the pressures of their condensers and reboilers and the stage of their feed
/// come from.
const TOWERS: [(&str, [Origin<'static>; 3]); 2] = [
    (
        "STABILIZER",
        [
            (None, "figure:reformer/pashikanti-da301/condenser_pressure"),
            (None, "figure:reformer/pashikanti-da301/reboiler_pressure"),
            (None, "figure:reformer/pashikanti-da301/feed_stage"),
        ],
    ),
    (
        "SPLITTER",
        [
            (None, "figure:reformer/pashikanti-da302/condenser_pressure"),
            (None, "figure:reformer/pashikanti-da302/reboiler_pressure"),
            (None, "figure:reformer/pashikanti-da302/feed_stage"),
        ],
    ),
];
const EVEN: Origin<'static> = (
    Some(0),
    "invented:an even rise from the highest tray to the reboiler",
);
const TOP: Origin<'static> = (Some(0), "invented:25 kPa from the reboiler to the top");
/// The pipe in the middle of each reformer bed, in meters. The source prints neither a radius nor a height.
const INNER_RADIUS: f64 = 0.55;
const RING: Origin<'static> = (Some(0), "invented:one inner radius for all four beds");
/// What the heaters burn, and the exchanger between the reformer's outlet and its feed.
const FIRES: Origin<'static> = (Some(1), "model:forl_flowsheet::heaters");
const THROUGH_THE_WALLS: Origin<'static> = (Some(0), "invented:2 in 100 of what the fuel holds");
/// Above this temperature the network's own records speak for what flows between the reactors, K. All of it has boiled by then.
pub const BOILED_K: f64 = 500.0;
/// A unit of another size than its plant's.
const AS_AT_THE_PLANT: Origin<'static> = (
    Some(0),
    "invented:as much catalyst for each tonne of oil as at its plant",
);

pub fn unit(name: &str) -> Origin<'static> {
    let row = UNITS.iter().find(|row| row.0 == name).unwrap();
    (Some(row.1), row.2)
}

/// How to find a stream's temperature from its enthalpy.
#[derive(Clone, Copy)]
pub enum Phases {
    Gas,
    Liquid,
    /// Liquid oil in gas.
    Trickle,
    /// A liquid at its unit's own temperature. The amine has no heat record, and the heat of a drum comes from an equation of state.
    Known(f64),
    /// A gas at its drum's own temperature.
    KnownGas(f64),
    /// Cold naphtha and gas in one pipe, or two liquids that left drums of different pressure. How much of it boils was not computed.
    Unknown,
}

/// A component of the refinery's streams.
pub struct Part {
    pub ix: ComponentIx,
    pub name: String,
}

impl Part {
    fn fg(&self, basis: &Basis, stream: &ProcessStream) -> i128 {
        let masses = stream
            .inventory
            .cut_masses_fg(&basis.layout, &basis.weights);
        masses.unwrap().get(&self.ix).copied().unwrap_or(0)
    }
}

/// The molecules, and the oils of which only the elements are known.
pub struct Parts {
    pub molecules: Vec<Part>,
    /// The atoms in one molecule of each.
    pub atoms: Vec<String>,
    pub oils: Vec<Part>,
}

impl Parts {
    fn is_oil(&self, ix: ComponentIx) -> bool {
        self.oils.iter().any(|oil| oil.ix == ix)
    }

    pub fn molecule(&self, ix: ComponentIx) -> &str {
        let part = self.molecules.iter().find(|part| part.ix == ix);
        &part.expect("a molecule").name
    }

    fn oil_fg(&self, basis: &Basis, stream: &ProcessStream) -> i128 {
        self.oils.iter().map(|oil| oil.fg(basis, stream)).sum()
    }
}

/// One hour's rows.
pub struct Rows<'a> {
    pub basis: &'a Basis,
    pub parts: &'a Parts,
    pub time_s: usize,
    pub text: String,
}

/// Billionths of a mole, as moles.
fn moles(nmol: i128) -> String {
    let sign = if nmol < 0 { "-" } else { "" };
    let grains = nmol.unsigned_abs();
    let one = 1_000_000_000;
    format!("{sign}{}.{:09}", grains / one, grains % one)
}

/// Molecules of one kind in a stream, in billionths of a mole.
fn amount(stream: &ProcessStream, ix: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&ix) {
        None => 0,
        Some(&MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(umol) * 1_000 + i128::from(carry_nmol)
        }
        Some(other) => panic!("not in molecules: {other:?}"),
    }
}

impl Rows<'_> {
    pub fn row(
        &mut self,
        object: &str,
        quantity: &str,
        value: impl Display,
        unit: &str,
        (level, source): Origin<'_>,
    ) {
        let time_s = self.time_s;
        let level = match level {
            Some(level) => level.to_string(),
            None if source == "none" => String::new(),
            None => "printed".to_string(),
        };
        let text = &mut self.text;
        writeln!(
            text,
            "{time_s}\t{object}\t{quantity}\t{value}\t{unit}\t{level}\t{source}"
        )
        .unwrap();
    }

    pub fn figure(&mut self, object: &str, quantity: &str, value: f64, unit: &str, figure: &str) {
        let source = format!("figure:{figure}");
        self.row(object, quantity, value, unit, (None, &source));
    }

    /// An empty value where nothing was computed.
    pub fn known(
        &mut self,
        object: &str,
        quantity: &str,
        value: Option<f64>,
        unit: &str,
        from: Origin<'_>,
    ) {
        match value {
            Some(value) => self.row(object, quantity, value, unit, from),
            None => self.row(object, quantity, "", unit, (None, "none")),
        }
    }

    /// All the gas that crosses a place in one step, from its flows in kmol/h.
    fn gas_amount(&mut self, place: &str, kmol_h: &[f64], from: Origin<'_>) {
        let amount = kmol_h.iter().sum::<f64>() * 1e3 * STEP_S as f64 / 3_600.0;
        self.row(place, "gas_amount", amount, "mol", from);
    }

    pub fn joules(&self, stream: &ProcessStream) -> i64 {
        let reference = self.basis.caloric.reference();
        stream.enthalpy.flow_enthalpy_on(reference).unwrap()
    }

    /// A feed of the units behind the reformer's and the hydrotreater's.
    pub fn feed(&mut self, outcome: &Outcome, which: usize) {
        let (name, to, inlet) = FEEDS[which];
        let phases = match to {
            "SMR" | "FURNACE" => Phases::Gas,
            _ => Phases::Liquid,
        };
        let [flow, warmth] = FEED_ORIGINS[which];
        let mut feeds = outcome.feeds.iter();
        let here = |port: &Port| port.unit == id(to) && port.index == inlet;
        let (_, stream) = feeds.find(|(port, _)| here(port)).unwrap();
        let printed = (None, "figure:smr/petrokemija/inlet_pressure");
        let pressure = (to == "SMR").then(|| (reforming_tubes().inlet_pa, printed));
        self.stream(&feed_name(name), stream, phases, warmth, pressure, flow);
    }

    pub fn stream(
        &mut self,
        name: &str,
        stream: &ProcessStream,
        phases: Phases,
        warmth: Origin<'_>,
        pressure: Option<(f64, Origin<'_>)>,
        from: Origin<'_>,
    ) {
        let basis = self.basis;
        let elements = stream.inventory.elements(&basis.layout).unwrap();
        let femtograms = basis.weights.mass_fg(&elements).unwrap();
        let joules = self.joules(stream);
        let ledger = |hottest: f64, phase: &dyn Fn(Option<ComponentIx>) -> CaloricPhase| {
            let found = basis.caloric.temperature(
                &basis.layout,
                &stream.inventory,
                &basis.weights,
                joules as f64,
                1e6,
                [300.0, hottest],
                phase,
            );
            Some(found.unwrap())
        };
        let kelvin = match phases {
            _ if femtograms == 0 => None,
            // The heavier lumps have records up to 1,000 K. The steam reformer makes none of them.
            Phases::Gas => ledger(if name == "SMR.0" { 1_400.0 } else { 1_000.0 }, &|_| {
                CaloricPhase::Vapor
            }),
            Phases::Liquid => ledger(380.0, &|_| CaloricPhase::Liquid),
            Phases::Trickle => ledger(700.0, &|ix| match ix {
                Some(ix) if self.parts.is_oil(ix) => CaloricPhase::Liquid,
                _ => CaloricPhase::Vapor,
            }),
            Phases::Known(kelvin) | Phases::KnownGas(kelvin) => Some(kelvin),
            Phases::Unknown => None,
        };
        let oil_fg = self.parts.oil_fg(basis, stream);
        let gas_share = match phases {
            _ if femtograms == 0 => None,
            Phases::Gas | Phases::KnownGas(_) => Some(1.0),
            Phases::Liquid | Phases::Known(_) => Some(0.0),
            Phases::Trickle => Some(1.0 - oil_fg as f64 / femtograms as f64),
            Phases::Unknown => None,
        };
        let flow = femtograms as f64 / 1e18 / STEP_S as f64;
        self.row(name, "mass_flow", flow, "kg/s", from);
        // A feed's phase is this refinery's choice, also where its flow is printed.
        let phase = if from.0.is_none() { JOINTS } else { from };
        self.known(name, "gas_share", gas_share, "kg/kg", phase);
        self.known(name, "temperature", kelvin, "K", warmth);
        let (pascal, of) = pressure.map_or((None, from), |(pascal, of)| (Some(pascal), of));
        self.known(name, "pressure", pascal, "Pa", of);
        self.row(name, "enthalpy", joules, "J", from);
        for molecule in &self.parts.molecules {
            let amount = moles(amount(stream, molecule.ix));
            let quantity = format!("amount.{}", molecule.name);
            self.row(name, &quantity, amount, "mol", from);
        }
        let many = self.parts.oils.len() > 1;
        let mut oil = [0_i64; 7];
        for part in &self.parts.oils {
            let holds = match stream.inventory.rows().get(&part.ix) {
                None => [0; 7],
                Some(&MaterialAmount::Attributed {
                    bulk_umol,
                    ash_ug: 0,
                }) => bulk_umol,
                Some(other) => panic!("an oil in molecules or with ash: {other:?}"),
            };
            for (all, umol) in oil.iter_mut().zip(holds) {
                *all += umol;
            }
            if many {
                let quantity = format!("oil_mass.{}", part.name);
                let kilograms = part.fg(basis, stream) as f64 / 1e18;
                // A printed flow is that of the whole crude.
                let of = if from.0.is_none() { ASSAYED } else { from };
                self.row(name, &quantity, kilograms, "kg", of);
            }
        }
        // One diesel without metals, or a crude that has them.
        let symbols = if many { 7 } else { 5 };
        assert!(many || oil[5..] == [0, 0], "nickel and vanadium");
        for (symbol, umol) in ELEMENTS.into_iter().zip(oil).take(symbols) {
            let amount = moles(i128::from(umol) * 1_000);
            self.row(name, &format!("oil.{symbol}"), amount, "mol", from);
        }
    }

    /// What a heater burns for the heat that it gives, and where that heat goes.
    pub fn burns(&mut self, heater: &str, stack: Stack, given_j: f64) {
        static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());
        let fired = fire(&GAS, &FUEL, stack, WALLS, AIR_K, given_j).unwrap();
        self.row(heater, "gross_heat", fired.gross_j, "J", FIRES);
        self.row(heater, "stack_loss", fired.stack_j, "J", FIRES);
        self.row(heater, "wall_loss", fired.walls_j, "J", THROUGH_THE_WALLS);
        self.row(heater, "stack_temperature", stack.kelvin, "K", FIRES);
        self.row(heater, "air", fired.flue.air, "mol", FIRES);
        for (gas, amount) in [
            ("CO2", fired.flue.carbon_dioxide),
            ("H2O", fired.flue.water),
            ("N2", fired.flue.nitrogen),
            ("O2", fired.flue.oxygen),
        ] {
            self.row(heater, &format!("flue_gas.{gas}"), amount, "mol", FIRES);
        }
    }

    /// The exchanger in which the last bed's outlet warms the feed before its first heater. Gives the joules that it passes.
    fn feed_and_outlet(&mut self, units: &Units<'_>, outcome: &Outcome, outlet: [f64; 2]) -> i64 {
        let basis = self.basis;
        let books = units.drums[0].inner().books();
        let feed = &outcome.inlets("REFORMER")[0];
        let heat = |stream: &ProcessStream, pascal: f64| {
            let inventory = stream.inventory.clone();
            move |kelvin: f64| -> Result<f64, ModelError> {
                if kelvin <= BOILED_K {
                    return books.at_rest(&basis.layout, &inventory, kelvin, pascal);
                }
                let gas = basis.stream(inventory.clone(), kelvin, 1e6, CaloricPhase::Vapor);
                let joules = gas.enthalpy.flow_enthalpy_on(basis.caloric.reference());
                Ok(joules.unwrap() as f64)
            }
        };
        let [outlet_k, outlet_pa] = outlet;
        let feed_pa = 1e3 * units.site.train().beds[0].pressure_kpa;
        let passed = exchange(
            &heat(feed, feed_pa),
            self.joules(feed) as f64,
            &heat(outcome.outlet("REFORMER", 0), outlet_pa),
            outlet_k,
            APPROACH_K,
        )
        .unwrap();
        let place = "REFORMER/exchanger";
        self.row(place, "heat_passed", passed.joule, "J", FIRES);
        for (quantity, kelvin) in [
            ("feed_in_temperature", passed.feed_in_k),
            ("feed_out_temperature", passed.feed_out_k),
            ("outlet_in_temperature", passed.outlet_in_k),
            ("outlet_out_temperature", passed.outlet_out_k),
            ("closest_approach", passed.closest_k),
        ] {
            self.row(place, quantity, kelvin, "K", FIRES);
        }
        // The drum's heat is that of all the coolers before it.
        let cooled = outcome.unit("REFSEP").heat_into_unit_j + passed.joule as i64;
        self.row("REFSEP/cooler", "heat", cooled, "J", FIRES);
        passed.joule as i64
    }

    fn reformer(&mut self, units: &Units<'_>, outcome: &Outcome, outlet_pa: f64) {
        const PARTS: usize = 5;
        let from = unit("REFORMER");
        let feed = &outcome.inlets("REFORMER")[0];
        let first: Flows = std::array::from_fn(|i| kmol(feed, ComponentIx(i as u32)));
        // What leaves this share of a bed, with all the beds before it. A bed cannot be run by itself: the rates go by the
        // oil that entered the first one.
        let after = |bed: usize, share: f64| {
            let mut train = units.site.train();
            train.beds.truncate(bed + 1);
            train.beds[bed].catalyst_kg *= share;
            train.beds(&first).unwrap().pop().unwrap()
        };
        let basis = self.basis;
        let heat_in = |flows: Flows, kelvin: f64| {
            let gas = basis.molecules((0..).map(ComponentIx).zip(flows));
            basis.stream(gas, kelvin, 1e6, CaloricPhase::Vapor)
        };
        // By kind of molecule. The lumps are the reformer's, in the ledger's order.
        let kinds = |flows: &Flows| {
            let all: f64 = flows.iter().sum();
            let of = |kind: &dyn Fn(Lump) -> bool| {
                let these = LUMPS.into_iter().zip(flows).filter(|&(lump, _)| kind(lump));
                these.map(|(_, flow)| flow).sum::<f64>() / all
            };
            [
                ("H2", of(&|lump| lump == Lump::Hydrogen)),
                ("paraffins", of(&|lump| matches!(lump, Lump::Paraffin(_)))),
                ("naphthenes", of(&|lump| matches!(lump, Lump::Naphthene(_)))),
                ("aromatics", of(&|lump| matches!(lump, Lump::Aromatic(_)))),
            ]
        };
        let last = units.site.train().beds(&first).unwrap().pop().unwrap();
        let passed = self.feed_and_outlet(units, outcome, [last.kelvin, outlet_pa]);
        let (mut flows, mut arriving) = (first, self.joules(feed) + passed);
        for (i, bed) in units.site.train().beds.into_iter().enumerate() {
            let number = i + 1;
            let printed = |quantity: &str| format!("reformer/pashikanti/{quantity}_{number}");
            let heated = self.joules(&heat_in(flows, bed.inlet_k));
            let object = format!("REFORMER/heater.{number}");
            let given = heated - arriving;
            // What the first heater still has to give hangs on the exchanger before it.
            let (origin, stack) = if i == 0 {
                (FIRES, CHARGE_STACK)
            } else {
                (from, INTERHEATERS_STACK)
            };
            self.row(&object, "heat", given, "J", origin);
            self.burns(&object, stack, given as f64);
            let object = format!("REFORMER/bed.{number}");
            let mass = bed.catalyst_kg;
            if units.site.catalyst == 1.0 {
                self.figure(&object, "catalyst", mass, "kg", &printed("catalyst"));
            } else {
                self.row(&object, "catalyst", mass, "kg", AS_AT_THE_PLANT);
            }
            let depth = plant("reformer/pashikanti", &format!("bed_length_{number}"));
            self.figure(&object, "depth", depth, "m", &printed("bed_length"));
            self.row(&object, "inner_radius", INNER_RADIUS, "m", RING);
            let pascal = 1e3 * bed.pressure_kpa;
            self.figure(&object, "pressure", pascal, "Pa", &printed("pressure"));
            let top = format!("{object}@0");
            self.figure(&top, "temperature", bed.inlet_k, "K", &printed("inlet"));
            self.gas_amount(&top, &flows, from);
            for (kind, share) in kinds(&flows) {
                self.row(&top, &format!("mole_fraction.{kind}"), share, "1", from);
            }
            for part in 1..=PARTS {
                let share = part as f64 / PARTS as f64;
                let outlet = after(i, share);
                let place = format!("{object}@{share}");
                self.row(&place, "temperature", outlet.kelvin, "K", from);
                self.gas_amount(&place, &outlet.flows, from);
                for (kind, share) in kinds(&outlet.flows) {
                    self.row(&place, &format!("mole_fraction.{kind}"), share, "1", from);
                }
                if part == PARTS {
                    flows = outlet.flows;
                    arriving = self.joules(&heat_in(flows, outlet.kelvin));
                }
            }
        }
        let density = plant("reformer/pashikanti", "catalyst_density");
        let figure = "reformer/pashikanti/catalyst_density";
        self.figure("REFORMER", "catalyst_density", density, "kg/m3", figure);
        let void = plant("reformer/pashikanti", "void_fraction");
        let figure = "reformer/pashikanti/void_fraction";
        self.figure("REFORMER", "catalyst_void", void, "1", figure);
        let made = amount(outcome.outlet("REFORMER", 0), H2) - amount(feed, H2);
        self.row("REFORMER", "hydrogen_made", moles(made), "mol", from);
    }

    fn steam_reformer(&mut self, outcome: &Outcome) {
        const PARTS: usize = 20;
        let from = unit("SMR");
        let furnace = reforming_tubes();
        let tubes = furnace.tubes;
        let printed = |quantity: &str| format!("smr/petrokemija/{quantity}");
        let share = "invented:a tenth of smr/petrokemija/tubes";
        self.row("SMR", "tubes", tubes.count, "1", (Some(0), share));
        for (quantity, value, figure) in [
            ("tube_length", tubes.length_m, "tube_heated_length"),
            ("tube_inner_diameter", tubes.inner_m, "tube_inside_diameter"),
            (
                "tube_outer_diameter",
                tubes.outer_m,
                "tube_outside_diameter",
            ),
        ] {
            self.figure("SMR", quantity, value, "m", &printed(figure));
        }
        let density = plant("smr/petrokemija", "catalyst_bulk_density");
        let figure = printed("catalyst_bulk_density");
        self.figure("SMR", "catalyst_bulk_density", density, "kg/m3", &figure);
        let wall = printed("skin_temperature");
        self.figure("SMR", "outer_wall_temperature", furnace.wall_k, "K", &wall);
        let feed = &outcome.inlets("SMR")[0];
        let stations = furnace
            .stations(REFORMING.map(|ix| kmol(feed, ix)))
            .unwrap();
        for part in 0..=PARTS {
            // The solver's stations stand closer at the top. This is the one nearest to the place, and `depth` is its own.
            let share = part as f64 / PARTS as f64;
            let gap = |i: usize| (stations[i].depth_m - share * tubes.length_m).abs();
            let nearest = (0..stations.len()).min_by(|&a, &b| gap(a).total_cmp(&gap(b)));
            let station = stations[nearest.unwrap()];
            let gas = station.stream;
            let place = format!("SMR/tube@{share}");
            self.row(&place, "depth", station.depth_m, "m", from);
            self.row(&place, "temperature", gas.kelvin, "K", from);
            let inner = gas.kelvin + station.flux / station.film;
            self.row(&place, "inner_wall_temperature", inner, "K", from);
            self.row(&place, "pressure", gas.pascal, "Pa", from);
            // Of one tube.
            let per_metre = station.flux * std::f64::consts::PI * tubes.inner_m;
            self.row(&place, "heat_per_length", per_metre, "W/m", from);
            self.gas_amount(&place, &gas.kmol_h, from);
            let all: f64 = gas.kmol_h.iter().sum();
            for (ix, flow) in REFORMING.into_iter().zip(gas.kmol_h) {
                let quantity = format!("mole_fraction.{}", self.parts.molecule(ix));
                self.row(&place, &quantity, flow / all, "1", from);
            }
        }
        let made = amount(outcome.outlet("SMR", 0), H2) - amount(feed, H2);
        self.row("SMR", "hydrogen_made", moles(made), "mol", from);
    }

    /// What stands behind the tubes: the shift beds with a cooler before each, and the furnace.
    fn hydrogen_plant(&mut self, outcome: &Outcome) {
        let from = unit("SHIFT");
        let feed = &outcome.inlets("SHIFT")[0];
        let mut gas = REFORMING.map(|ix| kmol(feed, ix));
        let mut arriving = self.joules(feed);
        let basis = self.basis;
        let shift = shift_beds();
        for (i, (left, kelvin)) in (1..).zip(shift.beds(gas).unwrap()) {
            let ends = [(0, gas, shift.inlets_k[i - 1]), (1, left, kelvin)];
            for (end, flows, kelvin) in ends {
                let parts = REFORMING.into_iter().zip(flows);
                let here = basis.stream(basis.molecules(parts), kelvin, 1e6, CaloricPhase::Vapor);
                let joules = self.joules(&here);
                if end == 0 {
                    let object = format!("SHIFT/cooler.{i}");
                    self.row(&object, "heat", joules - arriving, "J", from);
                }
                arriving = joules;
                let place = format!("SHIFT/bed.{i}@{end}");
                let printed = "hydrogen-plant/netl/shift_inlet_temperature";
                match (i, end) {
                    (1, 0) => self.figure(&place, "temperature", kelvin, "K", printed),
                    (_, 0) => self.row(&place, "temperature", kelvin, "K", AS_THE_FIRST),
                    _ => self.row(&place, "temperature", kelvin, "K", from),
                }
                self.gas_amount(&place, &flows, from);
                let all: f64 = flows.iter().sum();
                for (ix, flow) in REFORMING.into_iter().zip(flows) {
                    let quantity = format!("mole_fraction.{}", self.parts.molecule(ix));
                    self.row(&place, &quantity, flow / all, "1", from);
                }
            }
            gas = left;
        }
        let made = amount(outcome.outlet("SHIFT", 0), H2) - amount(feed, H2);
        self.row("SHIFT", "hydrogen_made", moles(made), "mol", from);

        let from = unit("FURNACE");
        let (kernel, report) = outcome.furnace(basis);
        let gases = ["PURIFIER.1", "PURGE.1", "feed.furnace-gas"];
        for (stream, gas) in gases.into_iter().zip(outcome.inlets("FURNACE")) {
            let heat = kernel.net_heat(&basis.layout, &gas.inventory).unwrap();
            self.row(stream, "net_heat", heat, "J", from);
        }
        let share = furnace_operation(report.tubes_j).tubes_share;
        self.row("FURNACE", "tubes_share", share, "1", from);
        for (part, joules) in [
            ("tubes", report.tubes_j),
            ("steam-and-walls", report.steam_and_walls_j),
        ] {
            let object = format!("FURNACE/{part}");
            self.row(&object, "heat", -i128::from(joules), "J", from);
        }
    }

    fn hydrotreater(&mut self, units: &Units<'_>, outcome: &Outcome) {
        const PARTS: usize = 10;
        let from = unit("HYDROTREATER");
        let layout = &self.basis.layout;
        let o = &units.site.bed;
        let inlets = outcome.inlets("HYDROTREATER");
        let kernel = units.hydrotreater.inner();
        let solved = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let oil = &inlets[0].inventory;
        let kilograms = self.parts.oil_fg(self.basis, &inlets[0]) as f64 / 1e18;
        let sulfur = oil.elements(layout).unwrap().atoms_nmol[16] as f64 / 1e9 * 0.032_06;
        let bed = AdiabaticBed {
            kinetics: hds_kinetics(units.site.sulfur_ppmw),
            warming_k: solved.warming_k,
        };
        let conditions = HydrotreaterConditions {
            temperature_k: o.inlet_k,
            hydrogen_partial_pressure_pa: o.pressure_pa,
            lhsv_per_hour: solved.lhsv_per_hour,
            activity: o.activity,
        };
        let stations = bed
            .run(1e6 * sulfur / kilograms, conditions, o.steps)
            .unwrap();
        let name = "HYDROTREATER";
        let printed = |quantity: &str| format!("hydrotreater/bandar-abbas/{quantity}");
        let catalyst = 1e3 * plant("hydrotreater/bandar-abbas", "catalyst");
        let usual = bed_operation().bed_m3;
        if o.bed_m3 == usual {
            self.figure(name, "catalyst", catalyst, "kg", &printed("catalyst"));
        } else {
            let catalyst = catalyst * o.bed_m3 / usual;
            self.row(name, "catalyst", catalyst, "kg", AS_AT_THE_PLANT);
        }
        let density = 1e3 * plant("hydrotreater/bandar-abbas", "catalyst_bulk_density");
        let figure = printed("catalyst_bulk_density");
        self.figure(name, "catalyst_bulk_density", density, "kg/m3", &figure);
        self.row(name, "pressure", o.pressure_pa, "Pa", HYDROTREATING);
        for part in 0..=PARTS {
            let station = stations[(stations.len() - 1) * part / PARTS];
            let place = format!("{name}/bed@{}", part as f64 / PARTS as f64);
            self.row(&place, "temperature", station.temperature_k, "K", from);
            let sulfur = 1e-6 * station.sulfur_ppmw;
            self.row(&place, "sulfur_in_oil", sulfur, "kg/kg", from);
        }
        let used = amount(&inlets[1], H2) - amount(outcome.outlet(name, 0), H2);
        self.row(name, "hydrogen_used", moles(used), "mol", from);
    }

    /// Every stage of the two columns behind the drums, from the top down: what rises from it and what falls from it in one step.
    fn towers(&mut self, units: &Units<'_>, runs: &[ColumnRun; 2]) {
        for (((name, given), kernel), run) in TOWERS.into_iter().zip(&units.columns).zip(runs) {
            self.column(name, unit(name), given, kernel.inner().duty(), run);
        }
    }

    /// Every stage of a column for light hydrocarbons. `given`: where the pressures of its condenser and reboiler and the place of its feed come from.
    pub fn column(
        &mut self,
        name: &str,
        from: Origin<'_>,
        [cold, hot, fed]: [Origin<'_>; 3],
        duty: &Duty,
        run: &ColumnRun,
    ) {
        let settled = &run.settled;
        let place = format!("{name}/condenser");
        let over = &settled.overhead;
        let pascal = duty.trays.condenser_pa.unwrap_or(duty.trays.top_pa);
        self.row(&place, "temperature", over.kelvin, "K", from);
        self.row(&place, "pressure", pascal, "Pa", cold);
        self.row(&place, "heat", -settled.condenser_w, "J", from);
        self.row(&place, "liquid_amount", settled.reflux_mol_s, "mol", from);
        // As the other rows, it counts from the top.
        let place = format!("{name}/feed");
        let stage = duty.trays.count - duty.trays.feed + 1;
        self.row(&place, "stage", stage, "1", fed);
        self.row(&place, "temperature", settled.feed.kelvin, "K", from);
        self.row(&place, "heat", run.warming_j, "J", from);
        let last = settled.kelvin.len() - 1;
        for (i, kelvin) in settled.kelvin.iter().enumerate() {
            let (place, of) = if i == last {
                (format!("{name}/reboiler"), hot)
            } else {
                (format!("{name}/stage.{}", i + 1), EVEN)
            };
            self.row(&place, "temperature", kelvin, "K", from);
            self.row(&place, "pressure", settled.pascal[i], "Pa", of);
            let [gas, liquid] = [settled.vapor_mol_s[i], settled.liquid_mol_s[i]];
            self.row(&place, "gas_amount", gas, "mol", from);
            self.row(&place, "liquid_amount", liquid, "mol", from);
        }
        let place = format!("{name}/reboiler");
        self.row(&place, "heat", settled.reboiler_w, "J", from);
    }

    /// The units behind the reformer's and the hydrotreater's feed: what leaves each, its heat and work, and the places inside.
    pub fn behind(&mut self, units: &Units<'_>, outcome: &Outcome) {
        let layout = &self.basis.layout;
        // What only the models know of their outlets.
        let kernel = units.reformer.inner();
        let reformed = kernel.evaluate_with_report(layout, &outcome.inlets("REFORMER"), &[]);
        let reformed_pa = reformed.unwrap().outlet.pascal;
        let kernel = units.steam_reformer.inner();
        let steamed = kernel.evaluate_with_report(layout, &outcome.inlets("SMR"), &[]);
        let steamed_pa = steamed.unwrap().outlet.pascal;
        let kernel = units.absorber.inner();
        let absorbed = kernel.evaluate_with_report(layout, &outcome.inlets("ABSORBER"), &[]);
        let rich_k = absorbed.unwrap().absorption.rich_k;
        let (bed_pa, absorber_pa) = (
            bed_operation().pressure_pa,
            absorber_operation().pressure_pa,
        );
        let column = regenerator_operation().stripper;
        let drums = reformer_drums();
        let towers: [ColumnRun; 2] = std::array::from_fn(|i| {
            let inlets = outcome.inlets(TOWERS[i].0);
            let kernel = units.columns[i].inner();
            kernel.evaluate_with_report(layout, &inlets, &[]).unwrap()
        });
        for (from, index, _, phases) in outlets() {
            let of = unit(from);
            let last_bed = (None, "figure:reformer/pashikanti/pressure_4");
            let condenser = (
                None,
                "figure:amine-circuit/signalta-a/condenser_temperature",
            );
            let (phases, warmth, pressure) = match (from, index) {
                ("REFORMER", _) => (phases, of, Some((reformed_pa, last_bed))),
                ("SMR", _) => (phases, of, Some((steamed_pa, of))),
                ("SHIFT", _) => (phases, of, Some((shift_beds().pascal, SHIFTING))),
                ("FURNACE", _) => (phases, STACK, Some((STACK_PA, OUTDOORS))),
                ("HYDROTREATER", _) => (phases, of, Some((bed_pa, HYDROTREATING))),
                ("ABSORBER", 0) => (phases, of, Some((absorber_pa, HYDROTREATING))),
                ("ABSORBER", _) => (
                    Phases::Known(rich_k),
                    of,
                    Some((absorber_pa, HYDROTREATING)),
                ),
                ("REGENERATOR", 0) => {
                    let lean = Phases::Known(regenerator_operation().lean_k);
                    (lean, JOINTS, Some((column.reboiler_pa, REBOILER)))
                }
                ("REGENERATOR", _) => (phases, condenser, Some((column.top_pa, TOP))),
                // The splitter's gas is as warm as the drum that it comes from. What pressure the compressor finds, nobody has computed.
                ("REFSPLIT", _) => (Phases::KnownGas(drums[0].kelvin), DRUMS[0].1[0], None),
                ("STABILIZER" | "SPLITTER", _) => {
                    let i = TOWERS.iter().position(|tower| tower.0 == from).unwrap();
                    let ([cold, hot, _], settled) = (TOWERS[i].1, &towers[i].settled);
                    let trays = units.columns[i].inner().duty().trays;
                    let last = settled.kelvin.len() - 1;
                    let over = settled.overhead.kelvin;
                    let (phases, pressure) = match index {
                        0 => (Phases::Known(settled.kelvin[last]), (trays.bottom_pa, hot)),
                        1 => (Phases::Known(over), (trays.condenser_pa.unwrap(), cold)),
                        _ => (Phases::KnownGas(over), (trays.condenser_pa.unwrap(), cold)),
                    };
                    (phases, of, Some(pressure))
                }
                _ => match DRUMS.iter().position(|drum| drum.0 == from) {
                    Some(i) => {
                        let ([warmth, pressure], drum) = (DRUMS[i].1, drums[i]);
                        let phases = match index {
                            0 => Phases::Known(drum.kelvin),
                            _ => Phases::KnownGas(drum.kelvin),
                        };
                        (phases, warmth, Some((drum.pascal, pressure)))
                    }
                    None => (phases, of, None),
                },
            };
            let stream = outcome.outlet(from, index);
            let name = format!("{from}.{index}");
            self.stream(&name, stream, phases, warmth, pressure, of);
        }
        for (name, _, _) in UNITS {
            let found = outcome.unit(name);
            self.row(name, "heat", found.heat_into_unit_j, "J", unit(name));
            self.row(name, "work", found.shaft_work_by_unit_j, "J", unit(name));
        }
        self.reformer(units, outcome, reformed_pa);
        self.steam_reformer(outcome);
        self.hydrogen_plant(outcome);
        self.hydrotreater(units, outcome);
        self.columns(units, outcome);
        self.towers(units, &towers);
    }

    /// Both amine columns. Gas and solvent leave a stage at one temperature.
    fn columns(&mut self, units: &Units<'_>, outcome: &Outcome) {
        let from = unit("ABSORBER");
        let layout = &self.basis.layout;
        let o = absorber_operation();
        self.row("ABSORBER", "pressure", o.pressure_pa, "Pa", HYDROTREATING);
        let kernel = units.absorber.inner();
        let inlets = outcome.inlets("ABSORBER");
        let solved = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let stages = o
            .contactor
            .absorb_by_stage(&solved.gas, &solved.lean)
            .unwrap();
        for (i, stage) in (1..).zip(&stages) {
            let place = format!("ABSORBER/stage.{i}");
            self.row(&place, "temperature", stage.kelvin, "K", from);
            self.row(&place, "mole_fraction.H2S", stage.h2s, "1", from);
            self.row(&place, "loading.H2S", stage.loading.h2s, "mol/mol", from);
        }

        let from = unit("REGENERATOR");
        let kernel = units.regenerator.inner();
        let inlets = outcome.inlets("REGENERATOR");
        let solved = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let o = regenerator_operation();
        let rich = RichSolvent {
            solvent: solved.rich.solvent,
            loading: solved.rich.loading,
            temperature_k: o.feed_k,
        };
        let stages = o.stripper.regenerate_by_stage(&rich, o.heat_j_kg).unwrap();
        // The solver counts from the reboiler up. Here the first stage is the top one, as in the absorber.
        for (i, stage) in stages.iter().enumerate().rev() {
            let place = match i {
                0 => "REGENERATOR/reboiler".to_string(),
                i => format!("REGENERATOR/stage.{}", stages.len() - i),
            };
            self.row(&place, "temperature", stage.kelvin, "K", from);
            let of = if i == 0 { REBOILER } else { TOP };
            self.row(&place, "pressure", stage.pascal, "Pa", of);
            self.row(&place, "mole_fraction.H2S", stage.h2s, "1", from);
            self.row(&place, "loading.H2S", stage.loading.h2s, "mol/mol", from);
        }
        let heats = solved.evaluation.utilities;
        self.row("REGENERATOR/reboiler", "heat", heats.heating_j, "J", from);
        // The condenser and the cooler of the lean solvent together.
        self.row(
            "REGENERATOR/coolers",
            "heat",
            -i128::from(heats.cooling_j),
            "J",
            from,
        );
        let reflux = solved.regeneration.reflux_kg_kg;
        self.row("REGENERATOR", "reflux", reflux, "kg/kg", from);
    }
}

/// Every outlet, where it goes, and what is in it, in the order of the units.
pub fn outlets() -> Vec<(&'static str, usize, &'static str, Phases)> {
    let links = LINKS.iter().map(|link| (link.0, link.1, link.2));
    let products = PRODUCTS.iter().map(|product| (product.1, product.2, "-"));
    let place = |name: &str| UNITS.iter().position(|row| row.0 == name);
    let mut all: Vec<_> = links
        .chain(products)
        .map(|(from, index, to)| {
            let phases = match (from, index) {
                ("NAPHTHA" | "REFOIL", 0) => Phases::Unknown,
                ("HYDROTREATER", 0) => Phases::Trickle,
                ("KNOCKOUT" | "HTSEP", 0) => Phases::Liquid,
                _ => Phases::Gas,
            };
            (from, index, to, phases)
        })
        .collect();
    all.sort_by_key(|outlet| (place(outlet.0), outlet.1));
    all
}

pub fn feed_name(name: &str) -> String {
    format!("feed.{}", name.replace(' ', "-"))
}

const ELEMENTS: [&str; 7] = ["C", "H", "S", "N", "O", "Ni", "V"];

/// What the refinery's streams are made of.
pub fn parts(basis: &Basis) -> Parts {
    let mut parts = Parts {
        molecules: Vec::new(),
        atoms: Vec::new(),
        oils: Vec::new(),
    };
    for (ix, kind) in basis.layout.slots() {
        let ix = *ix;
        match kind {
            ComponentKind::DefinedSpecies { species, .. } => {
                // One mole of it, taken apart by the ledger.
                let one = basis.molecules([(ix, 1e-3)]);
                let atoms = one.elements(&basis.layout).unwrap().atoms_nmol;
                let counts = [(6, "C"), (1, "H"), (7, "N"), (8, "O"), (16, "S")]
                    .map(|(z, symbol): (usize, _)| (symbol, atoms[z] / 1_000_000_000));
                let present = counts.into_iter().filter(|&(_, n)| n > 0);
                let atoms: Vec<_> = present.map(|(s, n)| format!("{s}:{n}")).collect();
                let name = species.as_str().to_string();
                parts.molecules.push(Part { ix, name });
                parts.atoms.push(atoms.join(" "));
            }
            ComponentKind::Pseudocomponent { cut, .. } => {
                let name = cut.as_str().to_string();
                parts.oils.push(Part { ix, name });
            }
            other => panic!("neither a molecule nor an oil: {other:?}"),
        }
    }
    parts
}
