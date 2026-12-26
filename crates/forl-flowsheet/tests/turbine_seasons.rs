//! What warm water costs a turbine: a January and a July of a real power plant, foretold hour by hour (RC-33.81).
//!
//! The plant's hours stand in the charts of a paper (Laskowski and others, American Journal of Energy Research 2015). A program reads them from the
//! paper's own file into one table, and `FORL_SEASONS` names that table. The tests that need it are ignored without it.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::condenser::{Condenser, CondenserError, CondenserOutlet, IN_SERVICE};
use forl_flowsheet::network::det;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::moist_air::root;
use forl_flowsheet::network::tube::{LiquidWater, Tube, bundle};
use forl_flowsheet::network::water::{Saturation, Steam};
use forl_flowsheet::steam_turbine::{End, Fall, Part, Size};
use plant::plant;
use std::collections::BTreeMap;
use std::f64::consts::PI;

const ZERO_C: f64 = 273.15;
const FOOT_M: f64 = 0.3048;
const POUND_KG: f64 = 0.453_592_37;
/// Pressures between which the steam before the low-pressure part is looked for, Pa.
const BEFORE_PA: [f64; 2] = [1e4, 3e6];

/// What the plant's meters said of one hour.
#[derive(Clone, Copy, Debug)]
struct Seen {
    steam_k: f64,
    drop_j_kg: f64,
    efficiency: f64,
    dry: f64,
    effectiveness: f64,
    heat_w: f64,
    watt: f64,
}

#[derive(Clone, Debug)]
struct Hour {
    month: String,
    mark: u32,
    cold_k: f64,
    kg_s: f64,
    /// Nothing while the month is covered.
    seen: Option<Seen>,
}

struct Table {
    /// The design state, and each month's flow of water once it is known.
    settings: BTreeMap<String, f64>,
    hours: Vec<Hour>,
}

impl Table {
    fn read(text: &str) -> Self {
        let mut settings = BTreeMap::new();
        let mut hours = Vec::new();
        for line in text.lines() {
            if let Some(setting) = line.strip_prefix("# set ") {
                let (name, value) = setting.split_once(' ').unwrap();
                settings.insert(name.to_owned(), value.parse().unwrap());
            } else if !line.starts_with("month\t") && !line.starts_with('#') {
                let cells: Vec<&str> = line.split('\t').collect();
                assert_eq!(cells.len(), 11, "{line}");
                let at = |n: usize| cells[n].parse::<f64>().unwrap();
                let open = cells[4..].iter().all(|cell| !cell.is_empty());
                assert!(open || cells[4..].iter().all(|cell| cell.is_empty()));
                hours.push(Hour {
                    month: cells[0].to_owned(),
                    mark: cells[1].parse().unwrap(),
                    cold_k: at(2) + ZERO_C,
                    kg_s: at(3) / 3.6,
                    seen: open.then(|| Seen {
                        steam_k: at(4) + ZERO_C,
                        drop_j_kg: at(5) * 1e3,
                        efficiency: at(6),
                        dry: at(7),
                        effectiveness: at(8),
                        heat_w: at(9) * 1e6,
                        watt: at(10) * 1e6,
                    }),
                });
            }
        }
        Self { settings, hours }
    }

    fn set(&self, name: &str) -> f64 {
        self.settings[name]
    }

    fn month<'a>(&'a self, month: &'a str) -> impl Iterator<Item = &'a Hour> {
        self.hours.iter().filter(move |hour| hour.month == month)
    }

    /// A month whose meters are open.
    fn open<'a>(&'a self, month: &'a str) -> Vec<(&'a Hour, Seen)> {
        let hours = self.month(month).map(|hour| (hour, hour.seen.unwrap()));
        hours.collect()
    }
}

fn whole_table() -> Table {
    let path = std::env::var("FORL_SEASONS").expect("FORL_SEASONS names the table of all hours");
    Table::read(&std::fs::read_to_string(path).unwrap())
}

/// One answer for each item, worked out on eight threads.
fn each<I: Sync, T: Send>(items: &[I], one: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let part = items.len().div_ceil(8).max(1);
    let one = &one;
    std::thread::scope(|scope| {
        let parts: Vec<_> = items
            .chunks(part)
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Vec<T>>()))
            .collect();
        let ended = parts.into_iter().flat_map(|part| part.join().unwrap());
        ended.collect()
    })
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut sum, mut count) = (0.0, 0.0);
    for value in values {
        sum += value;
        count += 1.0;
    }
    sum / count
}

fn median(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut all: Vec<f64> = values.into_iter().collect();
    all.sort_by(f64::total_cmp);
    f64::midpoint(all[(all.len() - 1) / 2], all[all.len() / 2])
}

/// The condenser of the Polish 200 MW unit, with a factor for its bundle.
fn condenser(factor: f64) -> Condenser {
    let own = |quantity: &str| plant("condenser/poland-200", quantity);
    let brass = plant("condenser/admiralty", "conductivity") * 4_186.8 * POUND_KG;
    let passes = own("passes") as u32;
    Condenser {
        tube: Tube {
            outer_m: own("outer_diameter") / 1e3,
            inner_m: own("inner_diameter") / 1e3,
            metal_w_m_k: brass / FOOT_M / 3_600.0,
            fouling_m2_k_w: 0.0,
        },
        tubes_a_pass: own("tubes") as u32 / passes,
        passes,
        length_m: own("length") / 1e3,
        factor,
    }
}

fn water_pa() -> f64 {
    plant("condenser/poland-200", "water_pressure") * 1e5
}

fn water_j_kg(kelvin: f64) -> f64 {
    LiquidWater::at(kelvin, water_pa()).unwrap().j_kg
}

/// What each kilogram of steam brings in the rated state, J.
fn rated_j_kg() -> f64 {
    let own = |quantity: &str| plant("condenser/poland-200", quantity);
    let rise = water_j_kg(own("rated_outlet") + ZERO_C) - water_j_kg(own("rated_inlet") + ZERO_C);
    own("rated_water_flow") * rise / own("rated_steam_flow")
}

/// The water behind a condenser where each kilogram took up so much heat.
fn warmed_k(cold_k: f64, j_kg: f64) -> f64 {
    let goal = water_j_kg(cold_k) + j_kg;
    let mut warm_k = cold_k + j_kg / 4_190.0;
    for _ in 0..8 {
        let water = LiquidWater::at(warm_k, water_pa()).unwrap();
        warm_k += (goal - water.j_kg) / water.j_kg_k;
    }
    warm_k
}

/// The first forecast: a condenser alone, with a fixed heat for each kilogram of steam.
fn alone(factor: f64, hour: &Hour, water_kg_s: f64) -> Result<CondenserOutlet, CondenserError> {
    let brings_w = hour.kg_s * rated_j_kg();
    condenser(factor).under(hour.cold_k, water_kg_s, water_pa(), |_| brings_w)
}

/// The factor for the bundle at which the steam is this warm. `mean_k` says how warm it is for a factor.
fn bundle_for(
    steam_k: f64,
    mean_k: impl Fn(f64) -> Result<f64, CondenserError>,
) -> Result<f64, CondenserError> {
    let mut refused = None;
    let found = root([0.05, 5.0], |bundle| match mean_k(bundle) {
        Ok(kelvin) => Ok(steam_k - kelvin),
        // A bundle so weak that one hour's steam would be hotter than this. The search needs only the direction.
        Err(CondenserError::TooMuchSteam {
            steam_k: hottest_k, ..
        }) => Ok(steam_k - hottest_k),
        Err(error) => {
            refused = Some(error);
            Err(GasError::NoConvergence { iterations: 0 })
        }
    });
    match refused {
        Some(error) => Err(error),
        None => Ok(found?),
    }
}

/// What January says of the plant.
#[derive(Clone, Copy, Debug)]
struct January {
    /// The pressure before the low-pressure part for each kg/s of steam, and the temperature there.
    pa_s_kg: f64,
    before_k: f64,
    /// For the bundle of the condenser, and for the power of the turbine.
    bundle: f64,
    power: f64,
    full_kg_s: f64,
}

/// An hour in which turbine and condenser agree.
#[derive(Clone, Copy, Debug)]
struct Together {
    leaves: CondenserOutlet,
    watt: f64,
    /// The same steam without friction, to the same pressure.
    ideal_w: f64,
    /// How far the heat of the steam, the power, the water and the condensate are from adding up.
    book: f64,
}

impl January {
    /// The numbers that the second forecast printed.
    fn learned(table: &Table) -> Self {
        Self {
            pa_s_kg: table.set("before_pa_s_kg"),
            before_k: table.set("before_k"),
            bundle: table.set("bundle"),
            power: table.set("power"),
            full_kg_s: table.set("design_steam"),
        }
    }

    fn fall(&self, before: &Steam, kg_s: f64, pascal: f64) -> Result<Fall, GasError> {
        let part = Part {
            pascal,
            end: End::Condenser,
            size: Size::Flow(self.full_kg_s),
        };
        part.turns(before, kg_s)
    }

    fn together(&self, hour: &Hour, water_kg_s: f64) -> Result<Together, CondenserError> {
        let kg_s = hour.kg_s;
        let before = Steam::at(self.before_k, self.pa_s_kg * kg_s)?;
        let power_w = |pascal: f64| {
            if pascal < before.pascal {
                self.fall(&before, kg_s, pascal).map(|fall| fall.watt)
            } else {
                Ok(0.0)
            }
        };
        let brings_w = |steam: &Saturation| {
            let watt = power_w(steam.pressure_pa).map_or(f64::NAN, |watt| watt * self.power);
            kg_s * (before.j_kg - steam.liquid_j_kg) - watt
        };
        let leaves = condenser(self.bundle).under(hour.cold_k, water_kg_s, water_pa(), brings_w)?;
        let steam = Saturation::at_temperature(leaves.steam_k)?;
        let fall = self.fall(&before, kg_s, steam.pressure_pa)?;
        let watt = fall.watt * self.power;
        let comes = kg_s * before.j_kg;
        let water_w = water_kg_s * (water_j_kg(leaves.warm_k) - water_j_kg(hour.cold_k));
        Ok(Together {
            leaves,
            watt,
            ideal_w: fall.ideal_w,
            book: ((watt + water_w + kg_s * steam.liquid_j_kg) / comes - 1.0).abs(),
        })
    }

    /// Every hour side by side. The first refusal ends it.
    fn all(&self, hours: &[&Hour], water_kg_s: f64) -> Result<Vec<Together>, CondenserError> {
        let ended = each(hours, |hour| self.together(hour, water_kg_s));
        ended.into_iter().collect()
    }

    /// The steam before the low-pressure part of an hour: its temperature, and its pressure for each kg/s.
    fn before(hour: &Hour, seen: &Seen, ideal: bool) -> Result<[f64; 2], GasError> {
        let behind = Saturation::at_temperature(seen.steam_k)?;
        let j_kg = behind.liquid_j_kg + seen.dry * behind.latent_j_kg();
        let (ideal_j_kg, real_j_kg) = if ideal {
            (seen.drop_j_kg, seen.drop_j_kg * seen.efficiency)
        } else {
            (seen.drop_j_kg / seen.efficiency, seen.drop_j_kg)
        };
        let before_j_kg = j_kg + real_j_kg;
        let lossless = Steam::with_heat(before_j_kg - ideal_j_kg, behind.pressure_pa)?;
        // At the same heat steam of a higher pressure has less entropy.
        let ends = BEFORE_PA.map(det::ln);
        let ln_pa = root(ends, |ln_pa| {
            let steam = Steam::with_heat(before_j_kg, det::exp(ln_pa))?;
            Ok(lossless.j_kg_k - steam.j_kg_k)
        })?;
        let before = Steam::with_heat(before_j_kg, det::exp(ln_pa))?;
        Ok([before.kelvin, before.pascal / hour.kg_s])
    }

    /// Five numbers of January. The water's flow stands in the table; the other four are found here.
    fn learn(table: &Table) -> Result<Self, CondenserError> {
        let hours = table.open("january");
        let water_kg_s = table.set("january_water");
        let ideal = drop_is_ideal(&hours);
        let mut states = Vec::new();
        for (hour, seen) in &hours {
            states.push(Self::before(hour, seen, ideal)?);
        }
        let mut found = Self {
            before_k: median(states.iter().map(|state| state[0])),
            pa_s_kg: median(states.iter().map(|state| state[1])),
            bundle: IN_SERVICE,
            power: 1.0,
            full_kg_s: table.set("design_steam"),
        };
        let steam_k = mean(hours.iter().map(|(_, seen)| seen.steam_k));
        let watt = mean(hours.iter().map(|(_, seen)| seen.watt));
        let alone: Vec<&Hour> = hours.iter().map(|(hour, _)| *hour).collect();
        for _ in 0..20 {
            found.bundle = bundle_for(steam_k, |bundle| {
                let states = Self { bundle, ..found }.all(&alone, water_kg_s)?;
                Ok(mean(states.iter().map(|state| state.leaves.steam_k)))
            })?;
            let states = found.all(&alone, water_kg_s)?;
            let more = watt / mean(states.iter().map(|state| state.watt));
            found.power *= more;
            if (more - 1.0).abs() < 1e-11 {
                return Ok(found);
            }
        }
        Err(CondenserError::Gas(GasError::NoConvergence {
            iterations: 20,
        }))
    }
}

/// The flow of water that takes a month's heat with the month's rise, kg/s: the median of its hours.
fn metered_water(hours: &[(&Hour, Seen)]) -> f64 {
    median(hours.iter().map(|(hour, seen)| {
        let warm_k = hour.cold_k + seen.effectiveness * (seen.steam_k - hour.cold_k);
        seen.heat_w / (water_j_kg(warm_k) - water_j_kg(hour.cold_k))
    }))
}

/// Is the drop of figure 10 the one without friction? Then the power is steam × drop × efficiency.
fn drop_is_ideal(hours: &[(&Hour, Seen)]) -> bool {
    let off = |share: fn(&Seen) -> f64| {
        let miss =
            |(hour, seen): &(&Hour, Seen)| hour.kg_s * seen.drop_j_kg * share(seen) - seen.watt;
        mean(hours.iter().map(|hour| miss(hour) * miss(hour)))
    };
    off(|seen| seen.efficiency) <= off(|_| 1.0)
}

/// A condenser with one coefficient: W/K of its whole surface.
#[derive(Clone, Copy, Debug)]
struct Constant {
    w_k: f64,
}

impl Constant {
    fn steam_k(&self, cold_k: f64, water_kg_s: f64, heat_w: f64) -> f64 {
        let rise_k = warmed_k(cold_k, heat_w / water_kg_s) - cold_k;
        cold_k + self.above_k(rise_k, heat_w)
    }

    /// How far the steam is above the water that comes.
    fn above_k(&self, rise_k: f64, heat_w: f64) -> f64 {
        -rise_k / det::expm1(-self.w_k * rise_k / heat_w)
    }

    /// From the design state that the paper prints.
    fn design(table: &Table) -> Self {
        let (cold_k, steam_k) = (
            table.set("design_cold") + ZERO_C,
            table.set("design_steam_temperature") + ZERO_C,
        );
        let heat_w = table.set("design_steam") * rated_j_kg();
        let warm_k = warmed_k(cold_k, heat_w / table.set("design_water"));
        let carries = heat_w / (warm_k - cold_k);
        Self {
            w_k: carries * det::ln((steam_k - cold_k) / (steam_k - warm_k)),
        }
    }
}

/// The copies of January, each with one number that makes January's mean come out right.
struct Copies {
    coefficient: Constant,
    /// Power at no steam, and for each kg/s.
    line: [f64; 2],
    efficiency: f64,
}

impl Copies {
    fn learned(table: &Table) -> Self {
        Self {
            coefficient: Constant {
                w_k: table.set("copy_w_k"),
            },
            line: [table.set("line_w"), table.set("line_j_kg")],
            efficiency: table.set("efficiency"),
        }
    }

    fn learn(table: &Table, january: &January) -> Result<Self, CondenserError> {
        let hours = table.open("january");
        let water_kg_s = table.set("january_water");
        let alone: Vec<&Hour> = hours.iter().map(|(hour, _)| *hour).collect();
        let states = january.all(&alone, water_kg_s)?;
        let steam_k = mean(hours.iter().map(|(_, seen)| seen.steam_k));
        let gap_k = steam_k - mean(hours.iter().map(|(hour, _)| hour.cold_k));
        let rises = hours.iter().zip(&states).map(|((hour, _), state)| {
            let heat_w = state.leaves.heat_w;
            (
                warmed_k(hour.cold_k, heat_w / water_kg_s) - hour.cold_k,
                heat_w,
            )
        });
        let rises: Vec<(f64, f64)> = rises.collect();
        // The more the condenser carries, the nearer the steam comes to the water.
        let ln_w_k = root([1e6, 1e9].map(det::ln), |ln_w_k| {
            let copy = Constant {
                w_k: det::exp(ln_w_k),
            };
            Ok(gap_k
                - mean(
                    rises
                        .iter()
                        .map(|&(rise_k, heat_w)| copy.above_k(rise_k, heat_w)),
                ))
        })?;
        let seen_w = |(_, seen): &(&Hour, Seen)| seen.watt;
        Ok(Self {
            coefficient: Constant {
                w_k: det::exp(ln_w_k),
            },
            line: line(hours.iter().map(|hour| (hour.0.kg_s, seen_w(hour)))),
            efficiency: mean(hours.iter().map(seen_w))
                / mean(states.iter().map(|state| state.ideal_w)),
        })
    }
}

/// The straight line of least squares: its height at nothing, and its slope.
fn line(points: impl Iterator<Item = (f64, f64)> + Clone) -> [f64; 2] {
    let (x, y) = (
        mean(points.clone().map(|(x, _)| x)),
        mean(points.clone().map(|(_, y)| y)),
    );
    let both = mean(points.clone().map(|(a, b)| (a - x) * (b - y)));
    let slope = both / mean(points.map(|(a, _)| (a - x) * (a - x)));
    [y - slope * x, slope]
}

/// The books of an hour close to this part.
const CLOSED: f64 = 1e-9;

/// With nothing set: the steam's temperature by FORL and by the design's coefficient, and how far the condenser's book is open.
fn nothing_set(table: &Table) -> Vec<Result<([f64; 2], f64), CondenserError>> {
    let (water_kg_s, design) = (table.set("design_water"), Constant::design(table));
    let hours: Vec<&Hour> = table.hours.iter().collect();
    each(&hours, |hour| {
        let brings_w = hour.kg_s * rated_j_kg();
        let leaves = alone(IN_SERVICE, hour, water_kg_s)?;
        let copy_k = design.steam_k(hour.cold_k, water_kg_s, brings_w);
        let open = (leaves.heat_w / brings_w - 1.0).abs();
        Ok(([leaves.steam_k, copy_k], open))
    })
}

/// With January's numbers: steam by FORL and by January's coefficient, the water that leaves, and the power by FORL, by the line and by the efficiency.
fn with_january(
    table: &Table,
    january: &January,
    copies: &Copies,
) -> Vec<Result<([f64; 6], f64), CondenserError>> {
    let hours: Vec<&Hour> = table.hours.iter().collect();
    each(&hours, |hour| {
        let water_kg_s = table.set(&format!("{}_water", hour.month));
        let state = january.together(hour, water_kg_s)?;
        let copy = copies.coefficient;
        let row = [
            state.leaves.steam_k,
            copy.steam_k(hour.cold_k, water_kg_s, state.leaves.heat_w),
            state.leaves.warm_k,
            state.watt,
            copies.line[0] + copies.line[1] * hour.kg_s,
            copies.efficiency * state.ideal_w,
        ];
        Ok((row, state.book))
    })
}

/// Prints a line for each hour, and says how many books closed. An hour without an answer gets no number and is named.
fn print<const N: usize>(
    word: &str,
    table: &Table,
    rows: &[Result<([f64; N], f64), CondenserError>],
) {
    let (mut closed, mut refused, mut widest) = (0, 0, 0.0_f64);
    for (hour, row) in table.hours.iter().zip(rows) {
        let cells = match row {
            Ok((cells, open)) => {
                closed += usize::from(*open <= CLOSED);
                widest = widest.max(*open);
                *cells
            }
            Err(error) => {
                refused += 1;
                println!("refused {} {} {error}", hour.month, hour.mark);
                [f64::NAN; N]
            }
        };
        let cells = cells.map(|cell| format!("{cell:.4}")).join("\t");
        println!("{word}\t{}\t{}\t{cells}", hour.month, hour.mark);
    }
    println!("number {word}_books_closed {closed}");
    println!("number {word}_books_widest {widest:.1e}");
    println!("number {word}_refused {refused}");
    assert_eq!(closed + refused, table.hours.len());
}

#[test]
#[ignore = "needs the hours of the paper: FORL_SEASONS names their table"]
fn first_forecast() {
    let table = whole_table();
    println!("\nnumber design_w_k {:.9e}", Constant::design(&table).w_k);
    print("first", &table, &nothing_set(&table));
}

#[test]
#[ignore = "needs the hours of the paper: FORL_SEASONS names their table"]
fn second_forecast() {
    let table = whole_table();
    let january = January::learn(&table).unwrap();
    let copies = Copies::learn(&table, &january).unwrap();
    let ideal = drop_is_ideal(&table.open("january"));
    println!("\nnumber drop_is_ideal {ideal}");
    let flow = metered_water(&table.open("january"));
    println!("number january_water_again {flow:.9e}");
    assert!((flow / table.set("january_water") - 1.0).abs() < 1e-3);
    for (name, value) in [
        ("january_water", table.set("january_water")),
        ("july_water", table.set("july_water")),
        ("before_k", january.before_k),
        ("before_pa_s_kg", january.pa_s_kg),
        ("bundle", january.bundle),
        ("power", january.power),
        ("copy_w_k", copies.coefficient.w_k),
        ("line_w", copies.line[0]),
        ("line_j_kg", copies.line[1]),
        ("efficiency", copies.efficiency),
    ] {
        println!("number {name} {value:.9e}");
    }
    print("second", &table, &with_january(&table, &january, &copies));
}

/// How far a list of misses is from nothing: the root of its mean square, and its mean.
fn spread(misses: impl Iterator<Item = f64> + Clone) -> [f64; 2] {
    let square = mean(misses.clone().map(|miss| miss * miss));
    [square.sqrt(), mean(misses)]
}

fn say(name: &str, values: &[f64]) {
    let values: Vec<String> = values.iter().map(|value| format!("{value:.4}")).collect();
    println!("told {name} {}", values.join(" "));
}

/// The middle nine tenths of a list, and its median.
fn middle(values: impl Iterator<Item = f64>) -> [f64; 3] {
    let mut all: Vec<f64> = values.collect();
    all.sort_by(f64::total_cmp);
    [0.05, 0.5, 0.95].map(|share| all[(share * (all.len() - 1) as f64).round() as usize])
}

/// July by one set of numbers: miss of the steam, K, miss of the power, in parts of the measured one, and the cost of the warm water, W.
fn july(table: &Table, winter: &January, summer: &January, water_kg_s: f64) -> [f64; 5] {
    let (cold, warm) = (table.open("january"), table.open("july"));
    let hours = |month: &[(&Hour, Seen)]| month.iter().map(|(hour, _)| (*hour).clone()).collect();
    let (cold_hours, warm_hours): (Vec<Hour>, Vec<Hour>) = (hours(&cold), hours(&warm));
    let run = |law: &January, hours: &[Hour], water_kg_s: f64| -> Vec<Together> {
        each(hours, |hour| law.together(hour, water_kg_s).unwrap())
    };
    let january = run(winter, &cold_hours, table.set("january_water"));
    let states = run(summer, &warm_hours, water_kg_s);
    let [height, slope] = line(
        cold_hours
            .iter()
            .zip(&january)
            .map(|(hour, state)| (hour.kg_s, state.watt)),
    );
    let steam = spread(
        warm.iter()
            .zip(&states)
            .map(|((_, seen), state)| state.leaves.steam_k - seen.steam_k),
    );
    let power = spread(
        warm.iter()
            .zip(&states)
            .map(|((_, seen), state)| state.watt / seen.watt - 1.0),
    );
    let cost = mean(
        warm_hours
            .iter()
            .zip(&states)
            .map(|(hour, state)| height + slope * hour.kg_s - state.watt),
    );
    [steam[0], steam[1], power[0], power[1], cost]
}

/// The condenser alone, without the turbine: a heat for each hour that the meters give, and each month's flow of water from that heat or from another.
/// FORL's factor and one constant coefficient are set so that January's mean temperature comes out right, and July is foretold.
fn condenser_alone(
    table: &Table,
    name: &str,
    heat_w: fn(&Seen, f64) -> f64,
    flow_w: fn(&Seen, f64) -> f64,
) {
    let months = ["january", "july"].map(|month| {
        let hours = table.open(month);
        let flow = median(hours.iter().map(|(hour, seen)| {
            let warm_k = hour.cold_k + seen.effectiveness * (seen.steam_k - hour.cold_k);
            flow_w(seen, hour.kg_s) / (water_j_kg(warm_k) - water_j_kg(hour.cold_k))
        }));
        let rows: Vec<[f64; 3]> = hours
            .iter()
            .map(|(hour, seen)| [hour.cold_k, heat_w(seen, hour.kg_s), seen.steam_k])
            .collect();
        (flow, rows)
    });
    let law =
        |(flow, rows): &(f64, Vec<[f64; 3]>), factor: f64| -> Result<Vec<f64>, CondenserError> {
            let states = each(rows, |&[cold_k, heat_w, _]| {
                condenser(factor).under(cold_k, *flow, water_pa(), |_| heat_w)
            });
            states.into_iter().map(|state| Ok(state?.steam_k)).collect()
        };
    let one = |(flow, rows): &(f64, Vec<[f64; 3]>), w_k: f64| -> Vec<f64> {
        rows.iter()
            .map(|&[cold_k, heat_w, _]| Constant { w_k }.steam_k(cold_k, *flow, heat_w))
            .collect()
    };
    let target = mean(months[0].1.iter().map(|row| row[2]));
    let factor = bundle_for(target, |factor| Ok(mean(law(&months[0], factor)?))).unwrap();
    let ln_w_k = root([1e6, 1e9].map(det::ln), |ln_w_k| {
        Ok(target - mean(one(&months[0], det::exp(ln_w_k))))
    })
    .unwrap();
    let misses = |steam_k: Vec<f64>, rows: &[[f64; 3]]| {
        spread(steam_k.into_iter().zip(rows).map(|(k, row)| k - row[2]))
    };
    let (forl, copy) = (
        law(&months[1], factor).unwrap(),
        one(&months[1], det::exp(ln_w_k)),
    );
    let own = bundle_for(mean(months[1].1.iter().map(|row| row[2])), |factor| {
        Ok(mean(law(&months[1], factor)?))
    })
    .unwrap();
    let (forl, copy) = (misses(forl, &months[1].1), misses(copy, &months[1].1));
    say(
        &format!("condenser_alone_{name}"),
        &[
            months[0].0,
            months[1].0,
            factor,
            own,
            det::exp(ln_w_k) / 1e6,
            forl[0],
            forl[1],
            copy[0],
            copy[1],
        ],
    );
}

/// What the steam still holds behind the turbine by its dryness, above water of the same temperature, W.
fn left_w(seen: &Seen, kg_s: f64) -> f64 {
    kg_s * seen.dry
        * Saturation::at_temperature(seen.steam_k)
            .unwrap()
            .latent_j_kg()
}

/// What the stamped rule wants told beside its judgments, once both months are open. `FORL_SEASONS` then names a table with the numbers of the second
/// forecast above its hours.
#[test]
#[ignore = "needs the hours of the paper: FORL_SEASONS names their table"]
fn told() {
    let table = whole_table();
    let (winter, summer) = (table.open("january"), table.open("july"));
    let january = January::learned(&table);
    println!();
    let seen_line = line(winter.iter().map(|(hour, seen)| (hour.kg_s, seen.watt)));
    let cost = mean(
        summer
            .iter()
            .map(|(hour, seen)| seen_line[0] + seen_line[1] * hour.kg_s - seen.watt),
    );
    say("cost_measured_mw", &[cost / 1e6]);
    let flow = table.set("july_water");
    say("july_as_forecast", &july(&table, &january, &january, flow));
    say(
        "july_with_january_water",
        &july(&table, &january, &january, table.set("january_water")),
    );
    // July's own steam before the part.
    let ideal = drop_is_ideal(&winter);
    let states = |month: &[(&Hour, Seen)]| -> Vec<[f64; 2]> {
        let states = month
            .iter()
            .map(|(hour, seen)| January::before(hour, seen, ideal).unwrap());
        states.collect()
    };
    let (cold, warm) = (states(&winter), states(&summer));
    let own = January {
        before_k: median(warm.iter().map(|state| state[0])),
        pa_s_kg: median(warm.iter().map(|state| state[1])),
        ..january
    };
    say("july_own_steam", &[own.before_k - ZERO_C, own.pa_s_kg]);
    say(
        "july_with_its_own_steam",
        &july(&table, &january, &own, flow),
    );
    say(
        "january_before_c",
        &middle(cold.iter().map(|state| state[0] - ZERO_C)),
    );
    say(
        "january_before_pa_s_kg",
        &middle(cold.iter().map(|state| state[1])),
    );
    say(
        "july_before_c",
        &middle(warm.iter().map(|state| state[0] - ZERO_C)),
    );
    say(
        "july_before_pa_s_kg",
        &middle(warm.iter().map(|state| state[1])),
    );
    // The first forecast again with the laboratory's factor.
    let tubes = plant("condenser/poland-200", "tubes") / 2.0;
    let laboratory = bundle(tubes / (4.0 * tubes / PI).sqrt());
    for (name, factor) in [("in_service", IN_SERVICE), ("laboratory", laboratory)] {
        for (month, hours) in [("january", &winter), ("july", &summer)] {
            let states = each(hours, |(hour, _)| {
                alone(factor, hour, table.set("design_water")).unwrap()
            });
            let misses = spread(
                states
                    .iter()
                    .zip(hours)
                    .map(|(state, (_, seen))| state.steam_k - seen.steam_k),
            );
            say(&format!("{name}_{month}"), &[factor, misses[0], misses[1]]);
        }
    }
    // The factor that the five loads of RC-33.80 ask for.
    let loads = [1, 2, 3, 4, 5].map(|number| {
        let own = |quantity: &str| plant(&format!("condenser/poland-200-{number}"), quantity);
        let steam = Saturation::at_pressure(own("pressure") * 1e3).unwrap();
        [
            own("inlet") + ZERO_C,
            own("water_flow"),
            own("steam_flow") * rated_j_kg(),
            steam.temperature_k,
        ]
    });
    let asked = bundle_for(mean(loads.iter().map(|load| load[3])), |factor| {
        let states = loads.map(|[cold_k, flow, heat_w, _]| {
            condenser(factor).under(cold_k, flow, water_pa(), |_| heat_w)
        });
        let steam_k: Result<Vec<f64>, _> = states
            .into_iter()
            .map(|state| Ok::<_, CondenserError>(state?.steam_k))
            .collect();
        Ok(mean(steam_k?))
    });
    say(
        "bundle_for_five_loads",
        &[asked.unwrap(), IN_SERVICE, january.bundle],
    );
    // The part's power at its greatest flow and the design's pressure behind it.
    let full = january.full_kg_s;
    let before = Steam::at(january.before_k, january.pa_s_kg * full).unwrap();
    let behind =
        Saturation::at_temperature(table.set("design_steam_temperature") + ZERO_C).unwrap();
    let fall = january.fall(&before, full, behind.pressure_pa).unwrap();
    say(
        "nominal_mw",
        &[fall.watt / 1e6, fall.watt * january.power / 1e6],
    );
    // Do the meters agree? What the water takes, over what the steam still holds.
    for (month, hours) in [("january", &winter), ("july", &summer)] {
        say(
            &format!("water_over_steam_{month}"),
            &middle(
                hours
                    .iter()
                    .map(|(hour, seen)| seen.heat_w / left_w(seen, hour.kg_s)),
            ),
        );
        say(
            &format!("efficiency_{month}"),
            &middle(hours.iter().map(|(_, seen)| seen.efficiency)),
        );
    }
    condenser_alone(
        &table,
        "meter",
        |seen, _| seen.heat_w,
        |seen, _| seen.heat_w,
    );
    condenser_alone(&table, "steam", left_w, left_w);
    condenser_alone(&table, "crossed", left_w, |seen, _| seen.heat_w);
}

/// The first hour of every twelve, as read from the paper's charts, and the stamped forecasts for them.
fn excerpt() -> (Table, Vec<(String, u32, Vec<f64>)>) {
    let hours = include_str!("../../../tests/fixtures/plant/turbine_seasons_hours.tsv");
    let forecast = include_str!("../../../tests/fixtures/plant/turbine_seasons_forecast.tsv");
    let mut table = Table::read(hours);
    let mut rows = Vec::new();
    for line in forecast.lines().filter(|line| !line.starts_with("month\t")) {
        if let Some(setting) = line.strip_prefix("# set ") {
            let (name, value) = setting.split_once(' ').unwrap();
            table
                .settings
                .insert(name.to_owned(), value.parse().unwrap());
        } else if !line.starts_with('#') {
            let cells: Vec<&str> = line.split('\t').collect();
            let numbers = cells[2..].iter().map(|cell| cell.parse().unwrap());
            rows.push((
                cells[0].to_owned(),
                cells[1].parse().unwrap(),
                numbers.collect(),
            ));
        }
    }
    (table, rows)
}

#[test]
fn the_stamped_forecasts_come_again_for_the_hours_of_the_excerpt() {
    let (table, told) = excerpt();
    assert_eq!((table.hours.len(), told.len()), (116, 116));
    for name in [
        "design_water",
        "design_cold",
        "design_steam_temperature",
        "design_steam",
    ] {
        assert_eq!(
            table.set(name),
            plant("turbine/seasons-2015", name),
            "{name}"
        );
    }
    let (january, copies) = (January::learned(&table), Copies::learned(&table));
    let (first, second) = (nothing_set(&table), with_january(&table, &january, &copies));
    let (mut kelvin, mut watt, mut closed) = (0, 0, 0);
    for ((hour, (month, mark, numbers)), (first, second)) in
        table.hours.iter().zip(&told).zip(first.iter().zip(&second))
    {
        assert_eq!((&hour.month, hour.mark), (month, *mark));
        let ((ahead, open), (both, book)) = (first.as_ref().unwrap(), second.as_ref().unwrap());
        closed += usize::from(*open <= CLOSED) + usize::from(*book <= CLOSED);
        let again: Vec<f64> = ahead.iter().chain(both).copied().collect();
        assert_eq!(again.len(), numbers.len());
        // Two and three temperatures, printed to 0.0001 K, then three powers.
        kelvin += (0..5)
            .filter(|&n| (again[n] - numbers[n]).abs() <= 1e-3)
            .count();
        watt += (5..8)
            .filter(|&n| (again[n] / numbers[n] - 1.0).abs() <= 1e-7)
            .count();
    }
    println!("\nnumber excerpt_temperatures {kelvin}");
    println!("number excerpt_powers {watt}");
    println!("number excerpt_books {closed}");
    assert_eq!((kelvin, watt, closed), (5 * 116, 3 * 116, 2 * 116));
}

#[test]
fn the_excerpt_says_what_the_judgment_said() {
    let (table, _) = excerpt();
    let (january, copies) = (January::learned(&table), Copies::learned(&table));
    let summer = table.open("july");
    let states = each(&summer, |(hour, _)| {
        january.together(hour, table.set("july_water")).unwrap()
    });
    let both = || summer.iter().zip(&states);
    let steam = spread(both().map(|((_, seen), state)| state.leaves.steam_k - seen.steam_k));
    let coefficient = spread(both().map(|((hour, seen), state)| {
        let copy_k =
            copies
                .coefficient
                .steam_k(hour.cold_k, table.set("july_water"), state.leaves.heat_w);
        copy_k - seen.steam_k
    }));
    let power = spread(both().map(|((_, seen), state)| state.watt / seen.watt - 1.0));
    let straight = spread(
        summer
            .iter()
            .map(|(hour, seen)| (copies.line[0] + copies.line[1] * hour.kg_s) / seen.watt - 1.0),
    );
    let share = spread(
        both().map(|((_, seen), state)| copies.efficiency * state.ideal_w / seen.watt - 1.0),
    );
    for (name, value) in [
        ("steam", steam),
        ("coefficient", coefficient),
        ("power", power),
        ("line", straight),
        ("efficiency", share),
    ] {
        println!(
            "\nnumber excerpt_july_{name} {:.4} {:+.4}",
            value[0], value[1]
        );
    }
    // FORL's steam is too cold in July and January's coefficient comes nearer, as over the whole month. FORL's power comes nearer than both copies.
    assert!(steam[0] > 0.8 && steam[1] < 0.0 && coefficient[0] < steam[0]);
    assert!(power[0] > 0.03 && power[0] < share[0] && share[0] < straight[0]);
}

#[test]
fn warm_water_costs_power() {
    let (table, _) = excerpt();
    let january = January::learned(&table);
    for kg_s in [75.0, 100.0, 125.0] {
        let watt = [5.0, 12.0, 19.0, 26.0, 33.0].map(|cold_c| {
            let hour = Hour {
                month: "july".to_owned(),
                mark: 0,
                cold_k: cold_c + ZERO_C,
                kg_s,
                seen: None,
            };
            let state = january.together(&hour, table.set("july_water")).unwrap();
            assert!(state.book <= CLOSED);
            state.watt
        });
        assert!(
            watt.windows(2).all(|pair| pair[1] < pair[0]),
            "{kg_s} kg/s: {watt:?}"
        );
    }
}

#[test]
fn hours_outside_the_laws_are_refused_by_name() {
    let (table, _) = excerpt();
    let january = January::learned(&table);
    let hour = |cold_c: f64, kg_s: f64| Hour {
        month: "january".to_owned(),
        mark: 0,
        cold_k: cold_c + ZERO_C,
        kg_s,
        seen: None,
    };
    let run = |law: &January, hour: &Hour| {
        law.together(hour, table.set("january_water"))
            .map(|state| state.leaves.steam_k)
    };
    // Ice in the river, and steam that is wet before the part.
    let ice = run(&january, &hour(-1.0, 100.0)).unwrap_err();
    assert_eq!(ice.refusal_code(), Some(106), "{ice}");
    let wet = January {
        before_k: 350.0,
        ..january
    };
    let wet = run(&wet, &hour(12.0, 100.0)).unwrap_err();
    assert_eq!(wet.refusal_code(), Some(106), "{wet}");
    // A bundle too weak for the steam.
    let weak = January {
        bundle: 0.01,
        ..january
    };
    let weak = run(&weak, &hour(12.0, 100.0)).unwrap_err();
    assert!(
        matches!(weak, CondenserError::TooMuchSteam { .. }),
        "{weak}"
    );
}
