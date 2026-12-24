//! What a crude or vacuum tower holds at each of its places and what flows between them, for the files that a 3D scene draws:
//! `crude_tower_state.rs` writes the tower of one paper with it, `crude_state.rs` of `forl-flowsheet` the two towers of a refinery.

use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::water::Saturation;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3, heat, hot_density};
use forl_unitops::crude::tower::{Fractionated, Tower};

const GAS_J_MOL_K: f64 = 8.314_462_618;
const WATER_KG_KMOL: f64 = 18.015;

/// Where a number comes from: a level and a source. No level: a source prints the number.
pub type Origin = (Option<u8>, &'static str);

/// What the places and the streams of a tower are called, and where each number comes from that the tower was given.
pub struct Names {
    /// Of the unit. Its places follow behind a slash.
    pub unit: &'static str,
    /// What the oil that it parts is called.
    pub oil: &'static str,
    /// What comes before the name of a stream from outside, and before that of any other.
    pub before: [&'static str; 2],
    /// What the tower computes.
    pub found: Origin,
    /// The density of the hot liquid.
    pub hot: Origin,
    /// The pressures of the trays.
    pub pressure: Origin,
    /// The temperatures of the condenser, the steam and the feed.
    pub warmth: [Origin; 3],
    /// The flows of the crude, the steam at the bottom, and the naphtha.
    pub flows: [Origin; 3],
    /// Each side product, where its flow comes from, and where its steam does.
    pub sides: &'static [(&'static str, [Origin; 2])],
    /// Each pumparound, and where its heat comes from.
    pub pumps: &'static [(&'static str, Origin)],
}

/// A stream with both its ends: outside the site or the unit, and the place inside.
pub struct Stream {
    pub name: String,
    /// Not for a stream that stays inside the unit.
    pub outside: Option<[&'static str; 2]>,
    pub inside: [String; 2],
    /// kg/h of each cut.
    pub oil: Vec<f64>,
    pub water: f64,
    pub joule: f64,
    pub gas_share: f64,
    pub kelvin: f64,
    pub pascal: Option<f64>,
    pub flow: Origin,
    pub warmth: Origin,
}

/// Heat contents above the liquids at 0 °C.
pub struct Heats<'a> {
    cuts: &'a Cuts,
    gas: GasData,
    /// Steam that boils at the condenser's temperature, J/kg, and what the gas data say of steam as hot as that.
    boiled: [f64; 2],
    /// Water at the condenser's temperature, J/kg.
    water: f64,
}

impl<'a> Heats<'a> {
    pub fn new(cuts: &'a Cuts, condenser_k: f64) -> Self {
        let gas = GasData::gri30().expect("gas data");
        let at = Saturation::at_temperature(condenser_k).expect("a condenser");
        let bare = steam(&gas, condenser_k);
        Self {
            cuts,
            gas,
            boiled: [at.vapor_j_kg, bare],
            water: at.liquid_j_kg,
        }
    }

    pub fn oil(&self, kg: &[f64], kelvin: f64, vapor: bool) -> f64 {
        let one = |(m, &g): (&f64, &f64)| {
            let at = heat(kelvin, g);
            m * if vapor { at.vapor } else { at.liquid }
        };
        kg.iter().zip(&self.cuts.gravity).map(one).sum()
    }

    pub fn steam(&self, kelvin: f64) -> f64 {
        self.boiled[0] + steam(&self.gas, kelvin) - self.boiled[1]
    }
}

fn steam(gas: &GasData, kelvin: f64) -> f64 {
    let kmol = gas.enthalpy_j(kelvin, &[("H2O", 1_000.0)]).expect("steam");
    kmol / WATER_KG_KMOL
}

pub fn total(kg: &[f64]) -> f64 {
    kg.iter().sum()
}

/// The unit's name for stage `i` of the solver, which counts the condenser, the trays, and then the strippers' trays.
pub fn places(names: &Names, tower: &Tower) -> Vec<String> {
    let unit = names.unit;
    let mut places = vec![format!("{unit}/condenser")];
    places.extend((1..=tower.trays).map(|k| format!("{unit}/tray.{k}")));
    for (side, (name, _)) in tower.sides.iter().zip(names.sides) {
        if side.steam_kg_h > 0.0 {
            places.extend((1..=side.stripper_trays).map(|k| format!("{unit}/stripper.{name}.{k}")));
        }
    }
    places
}

/// The columns of trays among the places, and how many each has.
pub fn columns(names: &Names, tower: &Tower) -> Vec<(String, usize)> {
    let unit = names.unit;
    let mut columns = vec![(format!("{unit}/tray"), tower.trays)];
    for (side, (name, _)) in tower.sides.iter().zip(names.sides) {
        if side.steam_kg_h > 0.0 {
            columns.push((format!("{unit}/stripper.{name}"), side.stripper_trays));
        }
    }
    columns
}

/// Every flow but those from one tray to the next.
#[allow(clippy::too_many_lines)]
pub fn streams(
    names: &Names,
    heats: &Heats<'_>,
    tower: &Tower,
    found: &Fractionated,
) -> Vec<Stream> {
    let places = places(names, tower);
    let stage = |i: usize| &found.stages[i];
    let away = || "-".to_owned();
    let [feed, own] = names.before;
    let [condenser_k, steam_k, feed_k] = names.warmth;
    let [crude_kg_h, steam_kg_h, naphtha_kg_h] = names.flows;
    let liquid = |name: String, from: usize, to: String, oil: Vec<f64>| Stream {
        name,
        outside: None,
        inside: [places[from].clone(), to],
        joule: heats.oil(&oil, stage(from).kelvin, false),
        oil,
        water: 0.0,
        gas_share: 0.0,
        kelvin: stage(from).kelvin,
        pascal: Some(stage(from).pascal),
        flow: names.found,
        warmth: if from == 0 { condenser_k } else { names.found },
    };
    let vapor = |name: String, from: usize, to: String| {
        let s = stage(from);
        Stream {
            joule: heats.oil(&s.vapor, s.kelvin, true) + s.steam_kg_h * heats.steam(s.kelvin),
            water: s.steam_kg_h,
            gas_share: 1.0,
            ..liquid(name, from, to, s.vapor.clone())
        }
    };
    let part = |of: &[f64], kg: f64| -> Vec<f64> {
        let share = kg / total(of);
        of.iter().map(|m| share * m).collect()
    };
    let none = vec![0.0; heats.cuts.kg_h.len()];
    let steamed = |name: String, to: usize, kg: f64, flow: Origin| Stream {
        name,
        outside: Some(["-", names.unit]),
        inside: [away(), places[to].clone()],
        oil: none.clone(),
        water: kg,
        joule: kg * heats.steam(tower.steam_k),
        gas_share: 1.0,
        kelvin: tower.steam_k,
        pascal: None,
        flow,
        warmth: steam_k,
    };
    let leaves = |stream: Stream, flow: Origin| Stream {
        outside: Some([names.unit, "-"]),
        flow,
        ..stream
    };

    // Some towers get steam with the oil.
    let with = tower.feed_steam_kg_h;
    let carried = if with > 0.0 {
        with * heats.steam(tower.feed_k)
    } else {
        0.0
    };
    let mut all = vec![Stream {
        name: format!("{feed}{}", names.oil),
        outside: Some(["-", names.unit]),
        inside: [away(), places[tower.feed_tray].clone()],
        oil: heats.cuts.kg_h.clone(),
        water: with,
        joule: found.feed_j_h + carried,
        gas_share: (found.flashed_kg_h + with) / (total(&heats.cuts.kg_h) + with),
        kelvin: tower.feed_k,
        pascal: Some(stage(tower.feed_tray).pascal),
        flow: crude_kg_h,
        warmth: feed_k,
    }];
    if tower.steam_kg_h > 0.0 {
        let name = format!("{feed}steam");
        all.push(steamed(name, tower.trays, tower.steam_kg_h, steam_kg_h));
    }

    let top = vapor(format!("{own}overhead"), 1, places[0].clone());
    let gas = vapor(format!("{own}gas"), 0, away());
    let kg = top.water - gas.water;
    let water = Stream {
        water: kg,
        joule: kg * heats.water,
        ..liquid(format!("{own}water"), 0, away(), none.clone())
    };
    all.extend([top, leaves(gas, names.found), leaves(water, names.found)]);
    if tower.distillate_kg_h > 0.0 {
        let naphtha = found.distillate.cuts.clone();
        all.push(leaves(
            liquid(format!("{own}naphtha"), 0, away(), naphtha),
            naphtha_kg_h,
        ));
    }
    let reflux = part(&stage(0).liquid, found.reflux_kg_h);
    all.push(liquid(format!("{own}reflux"), 0, places[1].clone(), reflux));

    let mut first = tower.trays + 1;
    for (i, (side, (name, [flow, stripping]))) in tower.sides.iter().zip(names.sides).enumerate() {
        let product = &found.sides[i].cuts;
        let mut from = side.tray;
        if side.steam_kg_h > 0.0 {
            from = first + side.stripper_trays - 1;
            let risen = vapor(
                format!("{own}vapors.{name}"),
                first,
                places[side.vapor_to].clone(),
            );
            let drawn = part(
                &stage(side.tray).liquid,
                total(product) + total(&stage(first).vapor),
            );
            all.extend([
                steamed(
                    format!("{feed}steam.{name}"),
                    from,
                    side.steam_kg_h,
                    *stripping,
                ),
                liquid(
                    format!("{own}draw.{name}"),
                    side.tray,
                    places[first].clone(),
                    drawn,
                ),
                risen,
            ]);
            first = from + 1;
        }
        all.push(leaves(
            liquid(format!("{own}{name}"), from, away(), product.clone()),
            *flow,
        ));
    }
    for (i, (pump, (name, _))) in tower.pumparounds.iter().zip(names.pumps).enumerate() {
        let cooler = format!("{}/cooler.{name}", names.unit);
        let oil = part(&stage(pump.tray).liquid, found.pumped_kg_h[i]);
        let hot = liquid(
            format!("{own}pump.{name}.hot"),
            pump.tray,
            cooler.clone(),
            oil.clone(),
        );
        let kelvin = hot.kelvin - pump.cooling_k;
        all.extend([
            Stream {
                name: format!("{own}pump.{name}.cold"),
                inside: [cooler, places[pump.back_to].clone()],
                joule: heats.oil(&oil, kelvin, false),
                oil,
                kelvin,
                pascal: None,
                ..liquid(String::new(), pump.tray, String::new(), Vec::new())
            },
            hot,
        ]);
    }
    all.push(leaves(
        liquid(
            format!("{own}residue"),
            tower.trays,
            away(),
            found.residue.cuts.clone(),
        ),
        names.found,
    ));
    all
}

/// Heat that comes to each place from outside in an hour, J. Below zero: the condenser and the coolers.
pub fn heats_in(names: &Names, tower: &Tower, found: &Fractionated) -> Vec<(String, f64, Origin)> {
    let unit = names.unit;
    let condenser = (
        format!("{unit}/condenser"),
        -found.condenser_j_h,
        names.found,
    );
    let coolers = tower.pumparounds.iter().zip(names.pumps);
    let coolers = coolers
        .map(|(pump, (name, from))| (format!("{unit}/cooler.{name}"), -pump.heat_j_h, *from));
    std::iter::once(condenser).chain(coolers).collect()
}

/// What stage `i` holds, and what falls and rises from it in a step of `seconds`: quantity, value, unit and origin.
pub fn stage(
    names: &Names,
    heats: &Heats<'_>,
    found: &Fractionated,
    i: usize,
    seconds: f64,
) -> [(&'static str, f64, &'static str, Origin); 10] {
    let (s, cuts, from) = (&found.stages[i], heats.cuts, names.found);
    let (falls, rises) = (total(&s.liquid), total(&s.vapor));
    let oil: f64 = s.vapor.iter().zip(&cuts.kg_kmol).map(|(m, w)| m / w).sum();
    let mol = 1e3 * (oil + s.steam_kg_h / WATER_KG_KMOL);
    let volume = mol * GAS_J_MOL_K * s.kelvin / s.pascal;
    let cold: f64 = s
        .liquid
        .iter()
        .zip(&cuts.gravity)
        .map(|(m, g)| m / (g * WATER_KG_M3))
        .sum();
    let warmth = if i == 0 { names.warmth[0] } else { from };
    let light = (rises + s.steam_kg_h) / volume;
    let dense = hot_density(s.kelvin, falls / cold);
    let below = heats.oil(&s.liquid, s.kelvin, false);
    let above = heats.oil(&s.vapor, s.kelvin, true) + s.steam_kg_h * heats.steam(s.kelvin);
    [
        ("temperature", s.kelvin, "K", warmth),
        ("pressure", s.pascal, "Pa", names.pressure),
        ("liquid_flow", falls / seconds, "kg/s", from),
        ("vapor_flow", rises / seconds, "kg/s", from),
        ("steam_flow", s.steam_kg_h / seconds, "kg/s", from),
        ("gas_amount", mol, "mol", from),
        ("vapor_density", light, "kg/m3", from),
        ("liquid_density", dense, "kg/m3", names.hot),
        ("liquid_enthalpy", below, "J", from),
        ("vapor_enthalpy", above, "J", from),
    ]
}
