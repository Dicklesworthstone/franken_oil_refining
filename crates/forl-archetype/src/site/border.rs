//! The heat that comes into the refinery of `site` and the heat that leaves it, line by line (RC-33.89).
//!
//! The border runs around the whole site. Everything counts from the elements, as in the network's ledger, so what burns inside needs no line. Steam,
//! condensate and the deaerator stay inside and have none either: a mistake there shows as a gap between both sides.
//!
//! - **Each line comes from its own streams or its own law,** and none from what the others leave over.
//! - **In:** the crude, natural gas from its pipe, air from outside, and make-up water for the boilers.
//! - **Out:** every product, every chimney's smoke, water that condensed in a unit, what the boilers let out, the heat that the cooling tower takes, what
//!   the desalter's brine holds beyond what its water brought along (no unit of the network sees that water), what walls and motors lose, the work of the tower's fans, and the power that is left. In an hour in which power has to be bought that line is below zero.
//! - **Beside them** stand the places where FORL still gives or loses heat, and each has its name: two records of steam that differ, air that comes warmer into
//!   two units than it is outside, and the warmth of the fuel, which the law of the fires leaves out. They have different signs, so nobody may read their sum alone.
//!
//! numbers: none (they stand in the modules that this one adds up)

use super::cooling::Cooled;
use super::own_gas::{self, HIGH, HOUR_S, OwnGas};
use super::pumps::Lifted;
use super::refinery::{WATER, joints};
use super::{Basis, WATER_KG, Whole};
use forl_flowsheet::heaters::{AIR_K, WALLS};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::reference::{Datum, EnthalpyTransform, Heat};
use forl_flowsheet::network::water::{Saturation, steam_j_kg};
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, MaterialAmount, ProcessStream, StreamInventory,
};
use forl_flowsheet::own_gas::{COOLED_FLUE_K, STEAM_PA};

/// Where the network's records of heat begin, K.
const START_K: f64 = 300.0;

/// A line and its heat, W.
pub type Line = (String, f64);

#[derive(Clone, Debug, PartialEq)]
pub struct Border {
    pub into: Vec<Line>,
    pub out: Vec<Line>,
    /// More than nothing: heat from nowhere.
    pub named: Vec<Line>,
    /// What all fires burn, W.
    pub gross_w: f64,
}

fn sum(lines: &[Line]) -> f64 {
    lines.iter().map(|line| line.1).sum()
}

impl Border {
    /// What is missing between both sides when everything with a name is counted, W.
    pub fn gap_w(&self) -> f64 {
        sum(&self.out) - sum(&self.into) - sum(&self.named)
    }
}

fn joules(basis: &Basis, stream: &ProcessStream) -> f64 {
    let reference = basis.caloric.reference();
    stream.flow_enthalpy_on(reference).unwrap() as f64
}

/// The heat of a gas, J. Below the records' first temperature it follows their first kelvin, as the air of every heater here does.
fn holds(basis: &Basis, gas: &StreamInventory, kelvin: f64) -> f64 {
    let at = |kelvin| {
        let stream = basis.stream(gas.clone(), kelvin, 1e5, CaloricPhase::Vapor);
        joules(basis, &stream)
    };
    if kelvin >= START_K {
        return at(kelvin);
    }
    let first = at(START_K);
    first - (at(START_K + 1.0) - first) * (START_K - kelvin)
}

fn dry(basis: &Basis, stream: &ProcessStream) -> StreamInventory {
    let rows = stream.inventory.rows().iter();
    let rows = rows.filter(|row| *row.0 != WATER);
    let rows: Vec<_> = rows.map(|(ix, amount)| (*ix, *amount)).collect();
    StreamInventory::new(&basis.layout, rows, []).unwrap()
}

/// From the boilers' law to the network's ledger, by liquid water that both know. The constant cancels between the lines.
fn from_the_law(basis: &Basis) -> Result<EnthalpyTransform, GasError> {
    let kilomole = basis.molecules([(WATER, 1.0)]);
    let liquid = basis.stream(kilomole, START_K, 1e5, CaloricPhase::Liquid);
    let here_j_kg = joules(basis, &liquid) / WATER_KG;
    let there_j_kg = Saturation::at_temperature(START_K)?.liquid_j_kg;
    let reference = basis.caloric.reference();
    Ok(EnthalpyTransform::between(
        Datum::If97,
        there_j_kg,
        reference,
        here_j_kg,
    ))
}

/// `lifted` and `cooled` are the pumps and the tower of the same hour.
pub fn run(
    basis: &Basis,
    whole: &Whole<'_>,
    own: &OwnGas,
    lifted: &[Lifted],
    cooled: &Cooled,
) -> Result<Border, GasError> {
    let transform = from_the_law(basis)?;
    let counted = |law_j_kg: f64| {
        let heat = transform.apply(&Heat::of_steam_tables(law_j_kg));
        heat.map(|heat| heat.j_kg)
            .map_err(|error| GasError::Refused(error.to_string()))
    };
    let steam = &own.steam;
    let line = |name: &str, joule: f64| (name.to_owned(), joule / HOUR_S);
    let mut into = Vec::new();
    let mut named = Vec::new();

    // The steam that units take is made inside. What the ledger counts for it differs from the boilers' law by a hair.
    let mut apart = |unit: &str, ledger_j: f64| -> Result<(), GasError> {
        let one = steam.fed.iter().find(|one| one.unit == unit).unwrap();
        let pascal = match one.main {
            HIGH => STEAM_PA,
            main => steam.mains.steam[main].pascal,
        };
        let law = one.kilograms * counted(steam_j_kg(one.kelvin, pascal)?)?;
        named.push(line(&format!("steam records {unit}"), ledger_j - law));
        Ok(())
    };
    let mut warmer = Vec::new();
    for (name, stream) in whole.comes() {
        let ledger_j = joules(basis, stream);
        match name {
            "tower steam" => apart("TOWER", ledger_j)?,
            "vacuum steam" => apart("VACUUM", ledger_j)?,
            "cracker steam" => apart("CRACKER", ledger_j)?,
            "natural gas and steam" => {
                let gas = dry(basis, stream);
                let fed = steam.fed.iter().find(|one| one.unit == "SMR").unwrap();
                apart("SMR", ledger_j - holds(basis, &gas, fed.kelvin))?;
                into.push(line("natural gas", holds(basis, &gas, joints::FIRED_K)));
            }
            "cracker air" | "air" => {
                let outside = holds(basis, &stream.inventory, AIR_K);
                let place = if name == "air" { "furnace" } else { "cracker" };
                into.push(line(&format!("air {place}"), outside));
                warmer.push((place, ledger_j - outside));
            }
            _ => into.push(line(name, ledger_j)),
        }
    }
    for (place, joule) in warmer {
        // The blower's work is all that warms the cracker's air.
        let blower = own.pushed.iter().find(|one| one.name == "air-blower");
        let work_j = match place {
            "cracker" => blower.unwrap().watt() * HOUR_S,
            _ => 0.0,
        };
        named.push(line(&format!("warmer air {place}"), joule - work_j));
    }
    let treated = &own.naphtha;
    for (name, stream) in own.comes() {
        into.push(line(&format!("air {name}"), joules(basis, stream)));
    }
    for (name, stream) in treated.comes() {
        into.push(line(name, joules(basis, stream)));
    }
    let water = &steam.deaerated.water;
    let make_up_j_kg = Saturation::at_temperature(super::deaerator::MAKE_UP_K)?.liquid_j_kg;
    let make_up_w = water.make_up_kg_s() * counted(make_up_j_kg)?;
    into.push(("make-up water".to_owned(), make_up_w));

    let mut out = Vec::new();
    // The refinery burns its own gases, and the naphtha's hydrotreater takes its part of the hydrogen first.
    let burnt = |name: &str| own_gas::GASES.iter().any(|gas| gas.1 == name) || name == "hydrogen";
    for (name, stream) in whole.leaves() {
        match name {
            _ if burnt(name) => {}
            // Its boiler stands behind the regenerator.
            "cracker flue gas" => {
                let smoke = holds(basis, &stream.inventory, COOLED_FLUE_K);
                out.push(line(name, smoke));
            }
            _ => out.push(line(name, joules(basis, stream))),
        }
    }
    for (name, stream) in own.leaves() {
        out.push(line(name, joules(basis, stream)));
    }
    for (name, stream) in treated.leaves() {
        out.push(line(name, joules(basis, stream)));
    }
    let let_out_j_kg = Saturation::at_pressure(STEAM_PA)?.liquid_j_kg;
    let let_out_w = water.let_out_kg_s * counted(let_out_j_kg)?;
    let fires_j: f64 = own.fired.iter().map(|one| one.walls_j).sum();
    let furnace_j = own_gas::furnace_gross_j(basis, whole)
        .map_err(|error| GasError::Refused(format!("{error:?}")))?;
    let [wires_w, shafts_w] =
        [Lifted::wire_w, Lifted::shaft_w].map(|of| lifted.iter().map(of).sum::<f64>());
    let machines_w: f64 = own
        .pushed
        .iter()
        .map(super::gas_machines::Pushed::watt)
        .sum();
    let left_w = steam.mains.watt() - machines_w - wires_w - cooled.fans_w - steam.cold.watt;
    for (name, watt) in [
        ("water let out", let_out_w),
        ("walls of the fires", fires_j / HOUR_S),
        ("walls of the furnace", WALLS * furnace_j / HOUR_S),
        ("cooling tower", cooled.heat_w()),
        ("brine", own.desalter.lost_j_h() / HOUR_S),
        ("motors", wires_w - shafts_w),
        ("fans", cooled.fans_w),
        ("power left", left_w),
    ] {
        out.push((name.to_owned(), watt));
    }

    // The law of the fires counts its gas at 300 K and an oil in it as a liquid. What the gas brings beyond that is lost.
    let gas = own.mixed();
    let phase = |ix: Option<ComponentIx>| match ix.and_then(|ix| gas.inventory.rows().get(&ix)) {
        Some(MaterialAmount::Attributed { .. }) => CaloricPhase::Liquid,
        _ => CaloricPhase::Vapor,
    };
    let (layout, weights) = (&basis.layout, &basis.weights);
    let counted =
        basis
            .caloric
            .evaluate_mixed(layout, &gas.inventory, weights, START_K, 1e5, phase);
    let counted = counted.map_err(|error| GasError::Refused(format!("{error:?}")))?;
    let warmth_j = joules(basis, gas) - counted.unrounded_j;
    named.push(line("warmth of the fuel", -warmth_j));
    let gross: f64 = own.fired.iter().map(|one| one.gross_j).sum();
    Ok(Border {
        into,
        out,
        named,
        gross_w: (gross + furnace_j) / HOUR_S,
    })
}
