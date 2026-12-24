//! The state of a refinery, hour by hour, in one file that a 3D scene can draw (RC-33.7).
//!
//! The refinery is the one in `published_refinery.rs`. This example runs it for a day and prints every stream and unit. One
//! input changes: each hour a little less diesel comes than in the hour before.
//!
//! The file is text with tabs. Lines that start with `#` come first, each with a key, so that a reader can skip those it does
//! not know:
//!
//! ```text
//! # format      forl.plant-state   1
//! # start       2026-01-01T00:00:00Z          what time_s counts from
//! # step_s      3600                          how long a row holds, from its time_s on
//! # hour        3600       feed.diesel  0.998 the share of its usual flow that this stream has in this hour
//! # place       @          what follows it in an object's name: the share of the length from the inlet
//! # component   CH4        C:1 H:4            the atoms in one molecule
//! # connect     SMR.0      SMR      KNOCKOUT  a stream, where it leaves and where it enters; `-` is outside the site
//! ```
//!
//! Then one row per time, object and quantity, under the names `time_s object quantity value unit level source`. Every hour has
//! the same rows in the same order.
//!
//! - **Amounts are totals of one step**: `amount.*` and `oil.*` in mol, `enthalpy`, `heat` and `work` in J. Divide by `step_s`
//!   for a rate. Moles and joules are the ledger's own and are printed without rounding, so they balance exactly. `amount.*`
//!   counts molecules; the diesel is no molecule, and `oil.*` gives its elements.
//! - **`gas_amount`** is all the gas in mol that crosses a place in the reformer's beds or the furnace tubes in one step, through
//!   the whole ring or all tubes together. Its speed follows with the pressure, the temperature and the open cross-section.
//! - **An object with `@`** is a place inside a unit: `SMR/tube@0.3` lies three tenths of the way from the inlet. The reformer's
//!   gas crosses its beds from the side, and there the length is `depth`.
//! - **`gas_share`** is the gas in a stream by mass: 1 for a gas, 0 for a liquid. It is empty where nobody has worked out how
//!   much boils. The models take the diesel for a liquid that dissolves nothing. The separators part gas and liquid completely.
//! - **An empty value** was not computed. Zero is a computed zero. A size that no source prints has no row.
//! - **`source`** starts with `model:` and a module, with `figure:` and a row of `tests/fixtures/plant/figures.tsv`, or with
//!   `invented:`. For an empty value it is `none`.
//! - **`level`** is that of the model behind the number, as in `docs/twin.md`: 0 for an invented number, `printed` for a figure
//!   from a source, and empty for an empty value. The plants print what enters and leaves a unit or a bed. No plant has checked
//!   the places between.
//! - **A reformer bed is a ring.** Its thickness is `depth`, and its `inner_radius` is invented. Its height follows from its mass:
//!   `catalyst / (catalyst_density * pi * depth * (2 * inner_radius + depth))`, which is 8 to 10 m.
//! - **The reformer's catalyst density** is a default of the simulator that its source used. The source does not say whether it
//!   is that of the pellets or of the bed. If it is the pellets', the beds are 2.5 times as high.
//! - **The reformer's `catalyst_void`**, the share of a bed between the pellets, is a default of the same simulator.
//! - **The first heater of the reformer** also warms and boils the cold naphtha. A plant takes most of that heat from the hot
//!   product, in an exchanger that this refinery lacks.
//! - **The shift beds** come in the order of the gas: `SHIFT/cooler.1`, `SHIFT/bed.1` and so on. The model knows their ends only, `@0`
//!   and `@1`, and no size of a bed, because its gas comes to rest in each.
//! - **The furnace** burns three gases. Each has a row `net_heat`, its heat of combustion with the water as vapor. `FURNACE/tubes` gives the
//!   steam reformer's tubes their heat, and `FURNACE/steam-and-walls` is what neither they nor the flue gas took. No source prints the size of
//!   the stack, so its gas has a flow and no speed.
//! - **Each hour is a steady state of its own.** Nothing between two hours is computed.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv, through `published_refinery.rs`; the hourly flow of diesel is invented)

#[allow(dead_code)]
#[path = "published_refinery.rs"]
pub mod refinery;

use forl_flowsheet::Port;
use forl_flowsheet::hydrogen_plant::STACK_PA;
use forl_flowsheet::light_column::kernel::ColumnRun;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{
    ComponentIx, ComponentKind, FlowEnthalpyPort, MaterialAmount, ProcessStream,
};
use forl_thermo_bridge::naphtha::{LUMPS, Lump};
use forl_unitops::amine::stripper::RichSolvent;
use forl_unitops::hydrotreater::HydrotreaterConditions;
use forl_unitops::hydrotreater::bed::AdiabaticBed;
use forl_unitops::reformer::train::Flows;
use refinery::{
    Basis, Case, DIESEL, ExampleError, FEEDS, H2, LINKS, Outcome, PRODUCTS, REFORMING, Units,
    absorber_operation, bed_operation, furnace_operation, hds_kinetics, id, kmol, plant::plant,
    reformer_drums, reformer_train, reforming_tubes, regenerator_operation, run, shift_beds,
};
use std::fmt::{Display, Write};

/// A date for the scene's clock. The plants' papers give none.
pub const START: &str = "2026-01-01T00:00:00Z";
pub const STEP_S: usize = 3_600;
pub const HOURS: usize = 24;
pub const COLUMNS: &str = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";

/// The diesel's flow over its usual one. At 6% less, the hydrotreater would have more gas per oil than its plant ever had.
pub fn diesel_share(hour: usize) -> f64 {
    1.0 - 0.002 * hour as f64
}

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
type Origin<'a> = (Option<u8>, &'a str);

const JOINTS: Origin<'static> = (Some(0), "invented:joints");
/// The bed's pressure. Neither the plant's paper nor the model has a pressure drop, and the absorber runs at the same pressure.
const HYDROTREATING: Origin<'static> = (None, "figure:hydrotreater/bandar-abbas/pressure");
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

fn unit(name: &str) -> Origin<'static> {
    let row = UNITS.iter().find(|row| row.0 == name).unwrap();
    (Some(row.1), row.2)
}

/// How to find a stream's temperature from its enthalpy.
#[derive(Clone, Copy)]
enum Phases {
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

/// One hour's rows.
struct Rows<'a> {
    basis: &'a Basis,
    names: &'a [String],
    time_s: usize,
    text: String,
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
    fn row(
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

    fn figure(&mut self, object: &str, quantity: &str, value: f64, unit: &str, figure: &str) {
        let source = format!("figure:{figure}");
        self.row(object, quantity, value, unit, (None, &source));
    }

    /// An empty value where nothing was computed.
    fn known(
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

    fn joules(&self, stream: &ProcessStream) -> i64 {
        let reference = self.basis.caloric.reference();
        stream.enthalpy.flow_enthalpy_on(reference).unwrap()
    }

    fn stream(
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
                Some(DIESEL) => CaloricPhase::Liquid,
                _ => CaloricPhase::Vapor,
            }),
            Phases::Known(kelvin) | Phases::KnownGas(kelvin) => Some(kelvin),
            Phases::Unknown => None,
        };
        let oil_fg = stream
            .inventory
            .cut_masses_fg(&basis.layout, &basis.weights);
        let oil_fg = oil_fg.unwrap().get(&DIESEL).copied().unwrap_or(0);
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
        for (i, component) in (0..).zip(self.names) {
            let amount = moles(amount(stream, ComponentIx(i)));
            self.row(name, &format!("amount.{component}"), amount, "mol", from);
        }
        let oil = match stream.inventory.rows().get(&DIESEL) {
            None => [0; 7],
            Some(&MaterialAmount::Attributed {
                bulk_umol,
                ash_ug: 0,
            }) => bulk_umol,
            Some(other) => panic!("an oil in molecules or with ash: {other:?}"),
        };
        assert_eq!(oil[5..], [0, 0], "nickel and vanadium");
        for (symbol, umol) in ["C", "H", "S", "N", "O"].into_iter().zip(oil) {
            let amount = moles(i128::from(umol) * 1_000);
            self.row(name, &format!("oil.{symbol}"), amount, "mol", from);
        }
    }

    fn reformer(&mut self, outcome: &Outcome) {
        const PARTS: usize = 5;
        let from = unit("REFORMER");
        let feed = &outcome.inlets("REFORMER")[0];
        let first: Flows = std::array::from_fn(|i| kmol(feed, ComponentIx(i as u32)));
        // What leaves this share of a bed, with all the beds before it. A bed cannot be run by itself: the rates go by the
        // oil that entered the first one.
        let after = |bed: usize, share: f64| {
            let mut train = reformer_train();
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
        let (mut flows, mut arriving) = (first, self.joules(feed));
        for (i, bed) in reformer_train().beds.into_iter().enumerate() {
            let number = i + 1;
            let printed = |quantity: &str| format!("reformer/pashikanti/{quantity}_{number}");
            let heated = self.joules(&heat_in(flows, bed.inlet_k));
            let object = format!("REFORMER/heater.{number}");
            self.row(&object, "heat", heated - arriving, "J", from);
            let object = format!("REFORMER/bed.{number}");
            let mass = bed.catalyst_kg;
            self.figure(&object, "catalyst", mass, "kg", &printed("catalyst"));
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
                let quantity = format!("mole_fraction.{}", self.names[ix.0 as usize]);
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
                    let quantity = format!("mole_fraction.{}", self.names[ix.0 as usize]);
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
        let o = bed_operation();
        let inlets = outcome.inlets("HYDROTREATER");
        let kernel = units.hydrotreater.inner();
        let solved = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let oil = &inlets[0].inventory;
        let masses = oil.cut_masses_fg(layout, &self.basis.weights).unwrap();
        let kilograms = masses[&DIESEL] as f64 / 1e18;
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
        self.figure(name, "catalyst", catalyst, "kg", &printed("catalyst"));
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
        for (((name, [cold, hot, fed]), kernel), run) in
            TOWERS.into_iter().zip(&units.columns).zip(runs)
        {
            let from = unit(name);
            let (duty, settled) = (kernel.inner().duty(), &run.settled);
            let place = format!("{name}/condenser");
            let over = &settled.overhead;
            let pascal = duty.trays.condenser_pa.unwrap();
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
fn outlets() -> Vec<(&'static str, usize, &'static str, Phases)> {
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

fn feed_name(name: &str) -> String {
    format!("feed.{}", name.replace(' ', "-"))
}

/// The atoms in one molecule of each component, and its name.
fn components(basis: &Basis) -> Vec<(String, String)> {
    (0..DIESEL.0)
        .map(|i| {
            // One mole of it, taken apart by the ledger.
            let one = basis.molecules([(ComponentIx(i), 1e-3)]);
            let atoms = one.elements(&basis.layout).unwrap().atoms_nmol;
            let counts = [(6, "C"), (1, "H"), (7, "N"), (8, "O"), (16, "S")]
                .map(|(z, symbol): (usize, _)| (symbol, atoms[z] / 1_000_000_000));
            let present = counts.into_iter().filter(|&(_, n)| n > 0);
            let atoms: Vec<_> = present.map(|(s, n)| format!("{s}:{n}")).collect();
            let ComponentKind::DefinedSpecies { species, .. } = &basis.layout.slots()[i as usize].1
            else {
                panic!("component {i} is no molecule")
            };
            (species.as_str().to_string(), atoms.join(" "))
        })
        .collect()
}

fn hour(basis: &Basis, units: &Units<'_>, names: &[String], hour: usize) -> Result<String, String> {
    let case = Case {
        diesel: diesel_share(hour),
        ..Case::default()
    };
    let outcome = run(basis, units, &case).map_err(|error| {
        let code = error.refusal_code_with(ExampleError::refusal_code);
        format!("hour {hour}: refusal {code:?}: {error:?}")
    })?;
    let layout = &basis.layout;
    let mut rows = Rows {
        basis,
        names,
        time_s: hour * STEP_S,
        text: String::new(),
    };
    let phases = [
        Phases::Liquid,
        Phases::Gas,
        Phases::Liquid,
        Phases::Gas,
        Phases::Gas,
    ];
    for (((name, to, inlet), phases), [flow, warmth]) in
        FEEDS.into_iter().zip(phases).zip(FEED_ORIGINS)
    {
        let mut feeds = outcome.feeds.iter();
        let here = |port: &Port| port.unit == id(to) && port.index == inlet;
        let (_, stream) = feeds.find(|(port, _)| here(port)).unwrap();
        let printed = (None, "figure:smr/petrokemija/inlet_pressure");
        let pressure = (to == "SMR").then(|| (reforming_tubes().inlet_pa, printed));
        rows.stream(&feed_name(name), stream, phases, warmth, pressure, flow);
    }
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
        rows.stream(&name, stream, phases, warmth, pressure, of);
    }
    for (name, _, _) in UNITS {
        let found = outcome.unit(name);
        rows.row(name, "heat", found.heat_into_unit_j, "J", unit(name));
        rows.row(name, "work", found.shaft_work_by_unit_j, "J", unit(name));
    }
    rows.reformer(&outcome);
    rows.steam_reformer(&outcome);
    rows.hydrogen_plant(&outcome);
    rows.hydrotreater(units, &outcome);
    rows.columns(units, &outcome);
    rows.towers(units, &towers);
    Ok(rows.text)
}

/// The file with these hours of the day. The hours are independent, and each has a thread of its own.
pub fn state(hours: &[usize]) -> Result<String, String> {
    let basis = Basis::new();
    let units = Units::new(&basis);
    let components = components(&basis);
    let mut text = format!("# format\tforl.plant-state\t1\n# start\t{START}\n# step_s\t{STEP_S}\n");
    text.push_str("# place\t@\tshare of the length from the inlet\n");
    for &hour in hours {
        let time_s = hour * STEP_S;
        writeln!(
            text,
            "# hour\t{time_s}\tfeed.diesel\t{:.3}",
            diesel_share(hour)
        )
        .unwrap();
    }
    for (name, atoms) in &components {
        writeln!(text, "# component\t{name}\t{atoms}").unwrap();
    }
    for (name, to, _) in FEEDS {
        writeln!(text, "# connect\t{}\t-\t{to}", feed_name(name)).unwrap();
    }
    for (from, index, to, _) in outlets() {
        writeln!(text, "# connect\t{from}.{index}\t{from}\t{to}").unwrap();
    }
    writeln!(text, "{COLUMNS}").unwrap();

    let names: Vec<_> = components
        .into_iter()
        .map(|component| component.0)
        .collect();
    let (basis, units, names) = (&basis, &units, &names[..]);
    let solved: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = hours
            .iter()
            .map(|&i| scope.spawn(move || hour(basis, units, names, i)))
            .collect();
        let answers = threads.into_iter().map(|thread| thread.join().unwrap());
        answers.collect()
    });
    for rows in solved {
        text.push_str(&rows?);
    }
    Ok(text)
}

fn main() -> Result<(), String> {
    let day: Vec<_> = (0..HOURS).collect();
    print!("{}", state(&day)?);
    Ok(())
}
