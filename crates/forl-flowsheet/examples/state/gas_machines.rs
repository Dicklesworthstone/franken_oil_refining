//! The machines that move the refinery's gas in the rows of `crude_state.rs` (RC-33.74).
//!
//! - **`MACHINES/rich-gas.2`** is the second step of the machine for the rich gas. A machine with pistons has a cylinder for each step, a turbo machine one
//!   casing. `power` is what the gas takes up, `ideal_power` what it would take without losses, and `cooled` what the cooler behind the step takes out.
//! - **`specific_enthalpy_before` and `_behind`** count from the ideal gas at 25 °C.
//! - **The gas** is a stream of the refinery that the header's `# pushes` names. The machines change no stream: the refinery's books know no pressure.
//! - **`drained`** is what becomes liquid in the drum between the two casings of the rich gas. The gas plant still gets all of it as a gas.
//! - **`air-blower`** has no cooler. Its air comes to the cracker as hot as it is, and `feed.cracker-air` has the temperature that another plant prints.
//! - **`MACHINES power`** is the sum. `TURBINE power_left` is what the steam's turbine gives beyond it, less than nothing if the machines need more.

use super::rows::{Origin, Rows};
use super::site::gas_machines::Pushed;
use forl_flowsheet::network::hydrocarbons::Vapor;

const PUSHED: Origin<'static> = (Some(1), "model:forl_flowsheet::gas_machines");
const TURNED: Origin<'static> = (Some(1), "model:forl_flowsheet::steam_turbine");
const ATMOSPHERE: Origin<'static> = (Some(0), "invented:one atmosphere");
const HEADER: Origin<'static> = (Some(0), "invented:the hydrogen header's pressure");
const COPIED: Origin<'static> = (
    Some(0),
    "invented:the ratio of compressor/oklahoma-730, a machine whose unit nobody names",
);
const OUTDOORS: Origin<'static> = (Some(0), "invented:20 °C");
const COLD: Origin<'static> = (Some(0), "invented:joints");

const fn figure(source: &'static str) -> Origin<'static> {
    (None, source)
}

const SEPARATOR: Origin<'static> = figure("figure:reformer/pashikanti/separator_pressure");
const FIRST: Origin<'static> = figure("figure:reformer/pashikanti/first_recontactor_pressure");
const LOOP: Origin<'static> = figure("figure:hydrotreater/bandar-abbas/pressure");
const SEPARATED: Origin<'static> = figure("figure:reformer/pashikanti/separator_temperature");

/// The streams that each machine pushes, and who prints its temperature and the pressures at its ends.
const MACHINES: [(&str, &[&str], [Origin<'static>; 3]); 8] = [
    (
        "air-blower",
        &["feed.cracker-air"],
        [
            OUTDOORS,
            ATMOSPHERE,
            figure("figure:cracker/trecate/flue_gas_pressure"),
        ],
    ),
    (
        "rich-gas",
        &["CRACKER.0", "COKER.1"],
        [
            COLD,
            figure("figure:compressor/sun-2023/suction_pressure"),
            figure("figure:gas-plant/sun-2023/absorber_pressure"),
        ],
    ),
    (
        "reformer-recycle",
        &["REFSPLIT.0"],
        [
            SEPARATED,
            SEPARATOR,
            figure("figure:reformer/pashikanti/pressure_1"),
        ],
    ),
    ("net-gas-1", &["REFSPLIT.1"], [SEPARATED, SEPARATOR, FIRST]),
    (
        "net-gas-2",
        &["RECONTACT1.1"],
        [
            figure("figure:reformer/pashikanti/first_recontactor_temperature"),
            FIRST,
            figure("figure:reformer/pashikanti/second_recontactor_pressure"),
        ],
    ),
    ("gas-oil-recycle", &["PURGE.0"], [COLD, COPIED, LOOP]),
    ("gas-oil-hydrogen", &["HEADER.0"], [COLD, HEADER, LOOP]),
    (
        "naphtha-hydrogen",
        &["HEADER.1"],
        [
            COLD,
            HEADER,
            figure("figure:naphtha-treater/kaduna/pressure"),
        ],
    ),
];

/// Which streams each machine pushes, for the header.
pub fn pushes() -> Vec<(String, &'static str)> {
    let each = MACHINES.iter();
    let each = each.flat_map(|(name, streams, _)| streams.iter().map(move |s| (*name, *s)));
    each.map(|(name, stream)| (format!("MACHINES/{name}"), stream))
        .collect()
}

/// `turned_w` is the power of the steam's turbine.
pub fn write(rows: &mut Rows<'_>, machines: &[Pushed], turned_w: f64) {
    for (one, (name, _, [warmth, low, high])) in machines.iter().zip(MACHINES) {
        assert_eq!(one.name, name);
        let last = one.steps.len() - 1;
        for (i, step) in one.steps.iter().enumerate() {
            let place = format!("MACHINES/{name}.{}", i + 1);
            let (low, warmth) = if i == 0 {
                (low, warmth)
            } else {
                (PUSHED, warmth)
            };
            let high = if i == last { high } else { PUSHED };
            let held = |gas: &Vapor| gas.j_mol * step.mol_s / step.kg_s;
            for (quantity, value, unit, origin) in [
                ("mass_flow", step.kg_s, "kg/s", PUSHED),
                ("pressure_before", step.before.pascal, "Pa", low),
                ("pressure_behind", step.behind.pascal, "Pa", high),
                ("temperature_before", step.before.kelvin, "K", warmth),
                ("temperature_behind", step.behind.kelvin, "K", PUSHED),
                (
                    "specific_enthalpy_before",
                    held(&step.before),
                    "J/kg",
                    PUSHED,
                ),
                (
                    "specific_enthalpy_behind",
                    held(&step.behind),
                    "J/kg",
                    PUSHED,
                ),
                ("power", step.watt, "W", PUSHED),
                ("ideal_power", step.ideal_w, "W", PUSHED),
            ] {
                rows.row(&place, quantity, value, unit, origin);
            }
            if name != "air-blower" {
                rows.row(&place, "cooled", step.cooled_w, "W", PUSHED);
            }
            if one.machine.drum_k.is_some() && i < last {
                rows.row(&place, "drained", step.drained_kg_s, "kg/s", PUSHED);
            }
        }
    }
    let all: f64 = machines.iter().map(Pushed::watt).sum();
    rows.row("MACHINES", "power", all, "W", PUSHED);
    rows.row("TURBINE", "power_left", turned_w - all, "W", TURNED);
}
