//! When does washing a heat exchanger pay, by its own thermometers? (RC-51)
//!
//! `wash_day` answers for three campaigns of a real refinery at four pairs of prices.
//! `wash_day READINGS [WASH] [FUEL] [SHARE] [OUT]` answers for one exchanger, with one line for each reading. READINGS is the name of one of
//! those campaigns or a file. WASH is what a wash costs in dollars (55300), FUEL the price of a gigajoule of gas (4), SHARE the part of the
//! lost heat that a furnace has to make up (1), and OUT the days for which a wash takes the exchanger out (5).
//!
//! A file has tab-separated columns under this header, a row for each reading and the oldest first:
//! `day hot_in_c hot_out_c cold_in_c cold_out_c hot_kg_s cold_kg_s hot_gravity cold_gravity`. Both streams are oils that stay liquid, and the
//! gravities are those at 60/60 °F. The first row has to be from the first days after a wash.
//!
//! - **What the deposit costs.** The first reading says how well the exchanger passes heat when it is clean. FORL's exchanger works out
//!   what it would pass clean at the temperatures and flows of each later day. What is missing has to be burnt.
//! - **The rule needs no forecast.** A campaign costs a wash, the heat of the days without the exchanger, and the heat lost so far. Spread over its
//!   days that is an average. While today's loss is below the average, another day makes the average smaller; from the first day on which it is
//!   above, each further day costs more than it saves. That is right for a deposit whose cost grows, and for campaigns that are alike.
//! - **`right_for_usd`** needs no price of a wash: the wash would have to cost that much for this day to be the right one.
//!
//! What it leaves out: whether hands and crane are there, what a stop of the unit would cost, a deposit that narrows the tubes, and danger. It
//! judges money, not wear that can break something.
//!
//! numbers: published (tests/fixtures/plant/preheat_fouling.tsv; the wash: 0.94 million dollars for 17, Coletti, Lozano, Diaz-Bejarano and
//! Macchietto 2018, table 1) and chosen (the price of gas, the days out, the furnace's yield, which is that of FORL's crude heater)
use forl_unitops::fouling::preheat::{OilFlow, PreheatError, PreheatExchanger, oil_heat};
use forl_unitops::network::det;
use std::f64::consts::PI;
use std::process::ExitCode;

const PLANT: &str = include_str!("../../../tests/fixtures/plant/preheat_fouling.tsv");
/// The three campaigns in it that began with a clean exchanger.
pub const CAMPAIGNS: [&str; 3] = ["E05-P1", "E05-P3", "E02-P2"];
const HEAD: &str = "day\thot_in_c\thot_out_c\tcold_in_c\tcold_out_c\thot_kg_s\tcold_kg_s\thot_gravity\tcold_gravity";
/// Of a gas's higher heating value a furnace gives so much to its oil.
const FURNACE: f64 = 0.85;
/// The two sides of an exchanger have to give the same heat. If they lie further apart than this, a thermometer or a flow is wrong.
const SIDES: f64 = 0.3;
const ZERO_C: f64 = 273.15;

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub day: f64,
    pub hot: OilFlow,
    pub hot_out_k: f64,
    pub cold: OilFlow,
    pub cold_out_k: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Money {
    pub wash_usd: f64,
    pub fuel_usd_gj: f64,
    pub share: f64,
    pub days_out: f64,
}

impl Default for Money {
    fn default() -> Self {
        Self {
            wash_usd: 55_300.0,
            fuel_usd_gj: 4.0,
            share: 1.0,
            days_out: 5.0,
        }
    }
}

impl Money {
    /// Dollars a day for each watt that is missing.
    fn usd_a_day(&self) -> f64 {
        self.share / FURNACE * 86_400.0 / 1e9 * self.fuel_usd_gj
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub day: f64,
    pub duty_w: f64,
    /// What the exchanger would pass today if it had just been washed.
    pub clean_w: f64,
    /// How far the heats of the two sides lie apart, as a part of their mean.
    pub apart: f64,
    pub loss_usd_day: f64,
    /// What the campaign costs a day if it ends today.
    pub average_usd_day: f64,
    /// The price of a wash for which today is the right day.
    pub right_for_usd: f64,
    pub wash: bool,
}

#[derive(Debug, PartialEq)]
pub enum Unread {
    /// Fewer than two readings, or a cell that is no number.
    Table(String),
    /// Costs that are negative or not finite, or a wash that takes no time and costs nothing.
    Money,
    /// The day does not come after the one before it.
    Order(f64),
    /// A stream that takes heat where it should give it, or an outlet beyond the other stream's inlet.
    Crossed(f64),
    /// The two sides' heats are further apart than [`SIDES`].
    Sides(f64, f64),
    Exchanger(f64, PreheatError),
}

/// Heat that the hot side lost and that the cold side gained, W.
fn sides_w(r: &Reading) -> [f64; 2] {
    let side = |flow: OilFlow, out_k: f64| {
        let mean_k = 0.5 * (flow.kelvin + out_k);
        flow.kg_s * oil_heat(flow.gravity, mean_k) * (flow.kelvin - out_k).abs()
    };
    [side(r.hot, r.hot_out_k), side(r.cold, r.cold_out_k)]
}

fn duty_w(r: &Reading) -> f64 {
    let [hot, cold] = sides_w(r);
    0.5 * (hot + cold)
}

/// Heat that passes for each kelvin of the mean difference, W/K.
fn passes_w_k(r: &Reading) -> f64 {
    let (a, b) = (r.hot.kelvin - r.cold_out_k, r.hot_out_k - r.cold.kelvin);
    let mean = if (a - b).abs() < 1e-9 * a {
        a
    } else {
        (a - b) / det::ln(a / b)
    };
    duty_w(r) / mean
}

/// What an exchanger that passes so much heat for each kelvin would do at the inlets of a reading.
fn at_inlets_of(r: &Reading, w_k: f64) -> Result<f64, Unread> {
    // The duty hangs on the product of area and coefficient alone. The tubes matter only to the film, which nobody asks for here: so many
    // of a common size that the oil runs at 2 m/s.
    let (inner_m, density_kg_m3) = (0.02, 700.0);
    let exchanger = PreheatExchanger {
        area_m2: w_k,
        clean_w_m2_k: 1.0,
        tubes_per_pass: r.cold.kg_s / (density_kg_m3 * 2.0 * PI / 4.0 * inner_m * inner_m),
        inner_m,
        outer_m: 0.0254,
        density_kg_m3,
        viscosity_m2_s: 0.7e-6,
    };
    let run = exchanger.exchange(r.hot, r.cold, 0.0);
    run.map(|run| run.duty_w)
        .map_err(|error| Unread::Exchanger(r.day, error))
}

fn sound(readings: &[Reading], money: &Money) -> Result<(), Unread> {
    let costs = [
        money.wash_usd,
        money.fuel_usd_gj,
        money.share,
        money.days_out,
    ];
    if !costs.iter().all(|x| x.is_finite() && *x >= 0.0) || money.wash_usd + money.days_out == 0.0 {
        return Err(Unread::Money);
    }
    if readings.len() < 2 {
        return Err(Unread::Table("fewer than two readings".into()));
    }
    let mut before = -1.0;
    for r in readings {
        // Written so that a number that is none is refused too.
        if !(r.day.is_finite() && r.day > before && r.day >= 0.0) {
            return Err(Unread::Order(r.day));
        }
        before = r.day;
        let falls = [
            r.hot.kelvin - r.hot_out_k,
            r.cold_out_k - r.cold.kelvin,
            r.hot.kelvin - r.cold_out_k,
            r.hot_out_k - r.cold.kelvin,
        ];
        if !falls.iter().all(|x| x.is_finite() && *x > 0.0) {
            return Err(Unread::Crossed(r.day));
        }
        let [hot, cold] = sides_w(r);
        let apart = (hot - cold).abs() / duty_w(r);
        if !apart.is_finite() || apart > SIDES {
            return Err(Unread::Sides(r.day, apart));
        }
    }
    Ok(())
}

/// One line for each reading. A reading holds until the next one. Later ones never change what was said of an earlier day.
pub fn judge(readings: &[Reading], money: &Money) -> Result<Vec<Told>, Unread> {
    sound(readings, money)?;
    let first = passes_w_k(&readings[0]);
    let usd = money.usd_a_day();
    let mut told: Vec<Told> = Vec::with_capacity(readings.len());
    let (mut gone_usd, mut out_usd) = (0.0, 0.0);
    for r in readings {
        let clean_w = at_inlets_of(r, first)?;
        let duty_w = duty_w(r);
        match told.last() {
            Some(before) => gone_usd += before.loss_usd_day * (r.day - before.day),
            None => out_usd = clean_w * usd * money.days_out,
        }
        let [hot, cold] = sides_w(r);
        let (loss, days) = ((clean_w - duty_w) * usd, r.day + money.days_out);
        let average = (money.wash_usd + out_usd + gone_usd) / days;
        told.push(Told {
            day: r.day,
            duty_w,
            clean_w,
            apart: (hot - cold).abs() / duty_w,
            loss_usd_day: loss,
            average_usd_day: average,
            right_for_usd: loss * days - gone_usd - out_usd,
            wash: loss >= average,
        });
    }
    Ok(told)
}

/// What the campaign would have cost a day if it had ended on `day`, dollars. The last reading holds from its day on.
pub fn average_on(told: &[Told], money: &Money, day: f64) -> f64 {
    let ends = told.iter().skip(1).map(|t| t.day).chain([f64::INFINITY]);
    let gone: f64 = told
        .iter()
        .zip(ends)
        .map(|(t, end)| t.loss_usd_day * (day.min(end) - t.day).max(0.0))
        .sum();
    let out = told[0].clean_w * money.usd_a_day() * money.days_out;
    (money.wash_usd + out + gone) / (day + money.days_out)
}

/// What ending on `day` costs beyond campaigns that all end on the day on which the rule said "wash", over the same time.
pub fn put_off_usd(told: &[Told], money: &Money, day: f64) -> f64 {
    let said = told.iter().find(|t| t.wash && t.day < day);
    said.map_or(0.0, |said| {
        let more = average_on(told, money, day) - average_on(told, money, said.day);
        more * (day + money.days_out)
    })
}

/// The day that would have been the cheapest, known when all is over: a whole day up to `last`.
pub fn hindsight(told: &[Told], money: &Money, last: u32) -> u32 {
    let cost = |day: &u32| average_on(told, money, f64::from(*day));
    (1..=last)
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        .unwrap()
}

/// A campaign of the plant, and the day on which its records end: its last reading is a mean of 25 days.
pub fn campaign(name: &str) -> Option<(Vec<Reading>, u32)> {
    // The oils' gravities stand in the paper as 18.4 and 35 °API; the flows are in m³/h at 60 °F.
    let api = |degrees: f64| 141.5 / (131.5 + degrees);
    let (residue, crude) = (api(18.4), api(35.0));
    let kg_s = |m3_h: f64, gravity: f64| m3_h * 999.016 * gravity / 3_600.0;
    let rows = PLANT.lines().skip(1).map(|line| line.split('\t'));
    let rows = rows.filter_map(|mut cells| {
        (cells.next() == Some(name)).then(|| cells.map(|cell| cell.parse().unwrap()).collect())
    });
    let readings: Vec<Reading> = rows
        .map(|c: Vec<f64>| Reading {
            day: (c[1] - c[0]).max(0.0),
            hot: OilFlow {
                kelvin: c[2] + ZERO_C,
                kg_s: kg_s(c[6], residue),
                gravity: residue,
            },
            hot_out_k: c[3] + ZERO_C,
            cold: OilFlow {
                kelvin: c[4] + ZERO_C,
                kg_s: kg_s(c[7], crude),
                gravity: crude,
            },
            cold_out_k: c[5] + ZERO_C,
        })
        .collect();
    let last = readings.last()?.day as u32 + 25;
    Some((readings, last))
}

pub fn read(text: &str) -> Result<Vec<Reading>, Unread> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    if lines.next().map(str::trim_end) != Some(HEAD) {
        return Err(Unread::Table(format!("the first line has to be: {HEAD}")));
    }
    lines
        .map(|line| {
            let cells: Result<Vec<f64>, _> = line.split('\t').map(|c| c.trim().parse()).collect();
            let cells = cells.ok().filter(|cells| cells.len() == 9);
            let c = cells.ok_or_else(|| Unread::Table(format!("not nine numbers: {line}")))?;
            let flow = |celsius: f64, kg_s: f64, gravity: f64| OilFlow {
                kelvin: celsius + ZERO_C,
                kg_s,
                gravity,
            };
            Ok(Reading {
                day: c[0],
                hot: flow(c[1], c[5], c[7]),
                hot_out_k: c[2] + ZERO_C,
                cold: flow(c[3], c[6], c[8]),
                cold_out_k: c[4] + ZERO_C,
            })
        })
        .collect()
}

fn lines(told: &[Told], money: &Money, last: u32) {
    let said = told.iter().find(|t| t.wash).map(|t| t.day);
    for t in told {
        let late = put_off_usd(told, money, t.day);
        println!(
            "{{\"day\":{},\"passes_mw\":{:.3},\"clean_mw\":{:.3},\"sides_apart\":{:.3},\"loss_usd_a_day\":{:.0},\"average_usd_a_day\":{:.0},\"right_for_usd\":{:.0},\"say\":\"{}\",\"put_off_usd\":{late:.0}}}",
            t.day,
            t.duty_w / 1e6,
            t.clean_w / 1e6,
            t.apart,
            t.loss_usd_day,
            t.average_usd_day,
            t.right_for_usd,
            if t.wash { "wash" } else { "wait" }
        );
    }
    let best = hindsight(told, money, last);
    let cost = |day: f64| average_on(told, money, day);
    let said_day = said.map_or("null".into(), |day| day.to_string());
    let said_cost = said.map_or("null".into(), |day| format!("{:.0}", cost(day)));
    println!(
        "{{\"wash_on\":{said_day},\"wash_on_usd_a_day\":{said_cost},\"best_known_afterwards\":{best},\"best_usd_a_day\":{:.0},\"records_end\":{last},\"end_usd_a_day\":{:.0}}}",
        cost(f64::from(best)),
        cost(f64::from(last))
    );
}

fn table() -> Result<(), Unread> {
    println!(
        "campaign\twash_usd\tfuel_usd_gj\twash_on\tbest_known_afterwards\trecords_end\trule_dearer_in_100\tend_dearer_in_100"
    );
    for (wash_usd, fuel_usd_gj) in [
        (55_300.0, 4.0),
        (55_300.0, 8.0),
        (150_000.0, 4.0),
        (150_000.0, 8.0),
    ] {
        for name in CAMPAIGNS {
            let (readings, last) = campaign(name).unwrap();
            let money = Money {
                wash_usd,
                fuel_usd_gj,
                ..Money::default()
            };
            let told = judge(&readings, &money)?;
            let best = hindsight(&told, &money, last);
            let least = average_on(&told, &money, f64::from(best));
            let dearer = |day: f64| 100.0 * (average_on(&told, &money, day) / least - 1.0);
            // A rule that never says "wash" lets the exchanger run to the end of the records.
            let said = told.iter().find(|t| t.wash).map(|t| t.day);
            println!(
                "{name}\t{wash_usd}\t{fuel_usd_gj}\t{}\t{best}\t{last}\t{:.1}\t{:.1}",
                said.map_or("-".into(), |day| day.to_string()),
                dearer(said.unwrap_or(f64::from(last))),
                dearer(f64::from(last))
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let run = || -> Result<(), Unread> {
        let Some((name, prices)) = words.split_first() else {
            return table();
        };
        let mut money = Money::default();
        let places = [
            &mut money.wash_usd,
            &mut money.fuel_usd_gj,
            &mut money.share,
            &mut money.days_out,
        ];
        if prices.len() > places.len() {
            return Err(Unread::Money);
        }
        for (place, word) in places.into_iter().zip(prices) {
            *place = word.parse().map_err(|_| Unread::Money)?;
        }
        let (readings, last) = match campaign(name) {
            Some(known) => known,
            None => {
                let text = std::fs::read_to_string(name);
                let text = text.map_err(|error| Unread::Table(format!("{name}: {error}")))?;
                let readings = read(&text)?;
                let last = readings.last().map_or(0, |r| r.day.ceil() as u32);
                (readings, last)
            }
        };
        lines(&judge(&readings, &money)?, &money, last.max(1));
        Ok(())
    };
    let done = run();
    println!("lane=synthetic gate_eligible=false");
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("wash_day: {error:?}");
            ExitCode::from(2)
        }
    }
}
