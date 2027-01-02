//! The heat that crosses the border of FORL's refinery (`crates/forl-archetype/src/site/border.rs`, RC-33.89), and those who warm what nobody warmed until then: the
//! deaerator, two coils in flue gas, and four exchangers.
//!
//! A balance that closes proves that each heat has a giver and a taker. It cannot see when both have the same wrong amount, and so
//! `scripts/plant/site_balance_reference.py` works out every line and every exchanger a second time, for all hours of a day. Here the usual hour is looked at,
//! and the day's first hour against that script's table.
//!
//! No plant judges any of this. Lines that begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_site_balance.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::border::{self, Border};
use crude_state::site::deaerator::{MAKE_UP_K, Water, asks_kg_s};
use crude_state::site::own_gas::{self, HOUR_S, LOW, OwnGas};
use crude_state::site::pumps::{self, Lifted, tower_k};
use crude_state::site::refinery::{Basis, joints::COOLED_K, plant::plant, reformer_drums};
use crude_state::site::warmth::{self, APPROACH_K, EXCHANGERS};
use crude_state::site::{self, Whole, ZERO_K, cold, cooling, preheat};
use crude_state::{COLUMNS, state};
use forl_flowsheet::light_column::kernel::ColumnRun;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::{Saturation, Steam};
use forl_flowsheet::own_gas::{FEED_WATER_K, LET_OUT};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/site_balance_reference.tsv");
/// As the rule has it, of what all fires burn: how far the sum may be open, how far a line may be from the second calculation, and how much the two records of
/// steam may differ.
const OPEN: f64 = 1e-7;
const LINE: f64 = 1e-6;
const RECORDS: f64 = 1e-3;
/// Of the heat that the gas before the pressure-swing unit takes, and K.
const HEAT: f64 = 1e-6;
const KELVIN: f64 = 1e-4;
/// The sum has to answer to a planted fault as exactly as this, W.
const ANSWERS_W: f64 = 5.0;

fn refinery() -> (&'static Basis, &'static Whole<'static>) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static WHOLE: OnceLock<Whole<'static>> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let whole = WHOLE.get_or_init(|| site::run(basis).expect("the refinery settles"));
    (basis, whole)
}

/// A new one each time, so that a test may spoil it.
fn own_gas() -> OwnGas {
    let (basis, whole) = refinery();
    own_gas::run(basis, whole, &site::parted(basis, whole)).expect("it burns")
}

/// Pumps and tower of this steam and these exchangers.
fn water(own: &OwnGas) -> (Vec<Lifted>, cooling::Cooled) {
    let (basis, whole) = refinery();
    let others = cooling::others_w(whole, own).unwrap();
    let lifted = pumps::run(basis, whole, own, others.iter().sum()).unwrap();
    let cooled = cooling::run(whole, own, &lifted, 0).unwrap();
    (lifted, cooled)
}

fn balance(own: &OwnGas) -> Border {
    let (basis, whole) = refinery();
    let (lifted, cooled) = water(own);
    border::run(basis, whole, own, &lifted, &cooled).unwrap()
}

/// The deaerator and what stands behind it once more, for other water.
fn again(own: &mut OwnGas, water: Water) {
    let (deaerated, shell) = water.run(tower_k()[0]).unwrap();
    own.steam.mains.parts[2] = shell.fall;
    own.steam.deaerated = deaerated;
    own.steam.shell = shell;
}

#[test]
fn what_comes_in_goes_out() {
    let found = balance(&own_gas());
    let lines = found.into.iter().chain(&found.out).chain(&found.named);
    assert!(lines.clone().count() > 70, "{}", lines.count());
    for (name, watt) in lines {
        assert!(watt.is_finite(), "{name}: {watt}");
        println!("number {name} {:.6} MW", watt / 1e6);
    }
    let share = found.gap_w() / found.gross_w;
    println!(
        "verdict open {:.2} W, {share:.1e} of what burns ({OPEN:.0e})",
        found.gap_w()
    );
    assert!(share.abs() <= OPEN, "{share:.3e}");

    // The coolers of the crude tower take what nobody else does. So the brine's heat needs a number of its own: what its water warmed up, by the train's law.
    let brine = found.out.iter().find(|line| line.0 == "brine").unwrap().1;
    let washed = own_gas().desalter;
    let [own_kg, wash_kg] = [
        washed.waters.own - washed.waters.carried,
        washed.waters.wash[0] + washed.waters.wash[1],
    ];
    assert!((washed.waters.brine() / (own_kg + wash_kg) - 1.0).abs() < 1e-12);
    let warmer = own_kg * (washed.brine_k - site::CRUDE_K) + wash_kg * (washed.brine_k - MAKE_UP_K);
    assert!((brine * HOUR_S / (4_200.0 * warmer) - 1.0).abs() < 1e-9);
    assert!(brine > 3e6 && brine < 7e6, "{brine}");

    // Two of the three named kinds are heat from nowhere, and the third is heat thrown away. Their sum would hide them.
    let named = |start: &str| -> f64 {
        let each = found.named.iter().filter(|line| line.0.starts_with(start));
        each.map(|line| line.1).sum()
    };
    let [records, air, fuel] = ["steam records", "warmer air", "warmth of the fuel"].map(named);
    assert!(
        records > 0.0 && records <= RECORDS * found.gross_w,
        "{records}"
    );
    assert!(air > 0.0 && fuel < 0.0, "{air} {fuel}");
    assert_eq!(found.named.len(), 7);
}

#[test]
fn a_kilowatt_too_much_shows() {
    let (basis, whole) = refinery();
    let mut own = own_gas();
    let (mut lifted, mut cooled) = water(&own);
    let gap = |own: &OwnGas, lifted: &[Lifted], cooled: &cooling::Cooled| {
        border::run(basis, whole, own, lifted, cooled)
            .unwrap()
            .gap_w()
    };
    let start = gap(&own, &lifted, &cooled);
    let shows = |name: &str, now: f64, wanted: f64| {
        println!(
            "number a kilowatt more in {name} moves the sum by {:.3} W",
            now - start
        );
        assert!(
            (now - start - wanted).abs() < 1.0,
            "{name}: {}",
            now - start
        );
    };
    const MORE: f64 = 1e3;

    own.steam.mains.parts[0].watt += MORE;
    shows("the turbine", gap(&own, &lifted, &cooled), MORE);
    own.steam.mains.parts[0].watt -= MORE;

    own.pushed[1].steps[0].watt += MORE;
    shows("a machine for gas", gap(&own, &lifted, &cooled), -MORE);
    own.pushed[1].steps[0].watt -= MORE;

    own.steam.cold.watt += MORE;
    shows("the propane's machine", gap(&own, &lifted, &cooled), -MORE);
    own.steam.cold.watt -= MORE;

    own.fired[3].walls_j += MORE * HOUR_S;
    shows("the walls of a fire", gap(&own, &lifted, &cooled), MORE);
    own.fired[3].walls_j -= MORE * HOUR_S;

    for place in 0..cooled.heats_w.len() {
        cooled.heats_w[place] += MORE;
        shows(cooling::TAKEN[place], gap(&own, &lifted, &cooled), MORE);
        cooled.heats_w[place] -= MORE;
    }

    let pump = lifted[0].driven.as_mut().unwrap();
    pump.shaft_w += MORE;
    shows("a pump's shaft", gap(&own, &lifted, &cooled), -MORE);
    lifted[0].driven.as_mut().unwrap().shaft_w -= MORE;

    // What the fans take from the wires leaves with the air. Both ends move, and the balance cannot see it.
    cooled.fans_w += MORE;
    shows("the fans, at both ends", gap(&own, &lifted, &cooled), 0.0);
}

#[test]
fn no_transfer_can_lose_an_end() {
    let (_, whole) = refinery();
    let own = own_gas();
    let start = balance(&own).gap_w();
    let opens = |name: &str, own: &OwnGas, wanted: f64| {
        let now = balance(own).gap_w() - start;
        println!(
            "number {name}: the sum opens by {:.4} kW of {:.4}",
            now / 1e3,
            wanted / 1e3
        );
        assert!(
            wanted.abs() > 5e4,
            "{name}: {wanted} W are too little to see"
        );
        assert!(
            (now - wanted).abs() < ANSWERS_W,
            "{name}: {now} and {wanted}"
        );
    };

    // The reboilers' condensate has cooled down by a megawatt, and nobody was warmed by it.
    let mut other = own_gas();
    let mut colder = other.steam.deaerated.water;
    colder.back_w -= 1e6;
    again(&mut other, colder);
    opens("condensate that lost heat on its way", &other, -1e6);

    // Steam that units take as hot as before, and that left its main no hotter than that is.
    let mut other = own_gas();
    let superheat_w = other.steam.superheat_j() / HOUR_S;
    let main_k = other.steam.mains.steam[LOW].kelvin;
    for one in other.steam.fed.iter_mut().filter(|one| one.main == LOW) {
        one.kelvin = main_k;
    }
    opens("superheat that nobody gave", &other, -superheat_w);

    // A crude heater that warmed the steam and still gave all of its heat to the crude.
    let mut other = own_gas();
    for one in other.steam.fed.iter_mut().filter(|one| one.main == LOW) {
        one.superheat_j = 0.0;
    }
    opens(
        "a coil that takes nothing from its fire",
        &other,
        superheat_w,
    );
    assert!((own.coils.0.coil.heat_w / superheat_w - 1.0).abs() < 1e-12);

    // Feeds that hot products warmed, while their coolers still took the same heat.
    for (place, names) in EXCHANGERS.iter().enumerate() {
        let mut other = own_gas();
        let heat_w = other.warmth.passed[place].heat_w;
        other.warmth.passed[place].heat_w = 0.0;
        opens(&format!("{} for {}", names[0], names[1]), &other, heat_w);
    }

    // The propane without the work that came to the second drum, as it was until this bead.
    let mut other = own_gas();
    let books_w = -(whole.rest.unit("RECONTACT2").heat_into_unit_j as f64) / HOUR_S;
    let missing_w = other.steam.cold.drum_w - books_w;
    let drum = [books_w, reformer_drums()[2].kelvin];
    other.steam.cold = cold::run(other.steam.cold.head.clone(), drum, 0.0).unwrap();
    opens("work into the second drum", &other, -missing_w);
}

/// The Idaho National Laboratory drew the steam of a refinery beside a reactor, with the state of each stream (OSTI 2480855, Figure 9). It calculated them, so
/// this says that FORL asks the same of the same water, and nothing about a plant. The deaerator's steam has no number there, but what reaches the low main and
/// does not go to the other two takers does.
#[test]
fn a_drawing_asks_for_the_same_steam() {
    let printed = |quantity: &str| plant("steam-system/idaho", quantity);
    let [feed, back, low] = ["feed_flow", "reboilers_flow", "low_steam_flow"].map(printed);
    let steam = low - printed("injected_flow") - back;
    let boils = Saturation::at_temperature(printed("deaerator_temperature") + ZERO_K).unwrap();
    let wanted_w = feed * boils.liquid_j_kg - back * printed("reboilers_enthalpy") * 1e3;
    let [cold, hot] = ["condensate_enthalpy", "low_steam_enthalpy"].map(|it| printed(it) * 1e3);
    let found = asks_kg_s(wanted_w, feed - back, cold, 0.0, hot);
    let own = own_gas().steam.deaerated;
    println!(
        "verdict drawing {found:.4} kg/s where {steam:.3} are drawn; of the feed {:.2} in 100, FORL's {:.2}",
        100.0 * found / feed,
        100.0 * own.steam_kg_s / own.water.feed_kg_s()
    );
    // Three flows with three decimals each make the drawn one uncertain by a thousandth of itself.
    assert!((found / steam - 1.0).abs() < 2e-3, "{found} {steam}");
    // The condensate that is drawn follows as well.
    let condensate = feed - back - found;
    assert!((condensate - printed("condensate_flow")).abs() < 2e-3);
}

/// Numbers from 0 to 1 that are the same in every run.
fn chance(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 11) as f64 / (1_u64 << 53) as f64
}

#[test]
fn the_deaerator_keeps_heat_and_water() {
    let usual = own_gas().steam.deaerated.water;
    let liquid = |kelvin: f64| Saturation::at_temperature(kelvin).unwrap().liquid_j_kg;
    let mut seed = 20_261_227;
    let mut run = 0;
    for _ in 0..200 {
        let mut between = |low: f64, high: f64| low + (high - low) * chance(&mut seed);
        let made_kg_s = between(35.0, 70.0);
        let used_kg_s = made_kg_s * between(0.05, 0.3);
        let back_kg_s = made_kg_s * between(0.1, 0.5);
        let back_k = between(380.0, 460.0);
        let low = Steam::at(between(430.0, 520.0), usual.low.pascal).unwrap();
        let water = Water::new(made_kg_s, used_kg_s, [(back_kg_s, back_k)], low).unwrap();
        assert!((water.let_out_kg_s / water.feed_kg_s() / LET_OUT - 1.0).abs() < 1e-12);
        let (found, shell) = match water.run(tower_k()[0]) {
            Ok(found) => found,
            // The condenser has the size of the usual hour, and so there is a most that it takes.
            Err(GasError::OutsideDomain { .. }) => continue,
            Err(other) => panic!("{other:?}"),
        };
        run += 1;
        let steam_kg_s = found.steam_kg_s;
        assert!(steam_kg_s > 0.0 && steam_kg_s < water.left_kg_s());
        let mass = found.turned_kg_s + steam_kg_s + back_kg_s + water.make_up_kg_s();
        assert!((mass / water.feed_kg_s() - 1.0).abs() < 1e-10, "{mass}");
        let condensate = pumps::condensate_j_kg(shell.fall.behind.pascal).unwrap();
        let comes = found.turned_kg_s * condensate
            + found.pumps_w[0]
            + steam_kg_s * low.j_kg
            + back_kg_s * liquid(back_k)
            + water.make_up_kg_s() * liquid(MAKE_UP_K);
        let leaves = water.feed_kg_s() * liquid(found.kelvin);
        assert!((comes / leaves - 1.0).abs() < 1e-9, "{comes} {leaves}");
        // Behind its pump the water is as warm as the boilers were promised.
        let fed = liquid(found.kelvin) + found.pumps_w[1] / water.feed_kg_s();
        assert!((fed / liquid(FEED_WATER_K) - 1.0).abs() < 1e-8, "{fed}");
    }
    println!("verdict deaerator {run} of 200 waters ran and kept heat and mass");
    assert!(run > 100, "{run}");

    // So much hot condensate that the water would boil by itself: steam below nothing is refused and not hidden.
    let hot = [(0.7 * usual.made_kg_s, 470.0)];
    let water = Water::new(usual.made_kg_s, usual.used_kg_s, hot, usual.low).unwrap();
    let refused = water.run(tower_k()[0]).unwrap_err();
    let named = matches!(refused, GasError::OutsideDomain { value, .. } if value < 0.0);
    assert!(named, "{refused:?}");
}

fn columns() -> [ColumnRun; 3] {
    let (basis, whole) = refinery();
    let layout = &basis.layout;
    let first = whole.front.dehexanizer.inner();
    let first = first.evaluate_with_report(layout, &whole.inlets("DEHEXANIZER"), &[]);
    let [stabilizer, splitter] = &whole.units.columns;
    [
        first.unwrap(),
        stabilizer
            .inner()
            .evaluate_with_report(layout, &whole.rest.inlets("STABILIZER"), &[])
            .unwrap(),
        splitter
            .inner()
            .evaluate_with_report(layout, &whole.rest.inlets("SPLITTER"), &[])
            .unwrap(),
    ]
}

#[test]
fn hot_products_warm_two_feeds_and_a_gas() {
    let (_, whole) = refinery();
    let train = preheat::preheat(whole).unwrap();
    let columns = columns();
    let warmth = warmth::run(whole, &train, columns.each_ref()).unwrap();
    assert_eq!(warmth, own_gas().warmth);
    for (names, one) in EXCHANGERS.iter().zip(&warmth.passed) {
        let ends_k = [one.hot_k[0] - one.cold_k[1], one.hot_k[1] - one.cold_k[0]];
        let end_k = ends_k[0].min(ends_k[1]);
        println!(
            "number {} for {}: {:.4} MW, {:.2} K at its nearer end, {:.2} K where they come nearest",
            names[0],
            names[1],
            one.heat_w / 1e6,
            end_k,
            one.closest_k
        );
        assert!(one.heat_w > 1e5);
        assert!(one.closest_k >= APPROACH_K - 1e-6 && one.closest_k <= end_k + 1e-9);
        assert!(one.hot_k[1] >= COOLED_K - 1e-6 && one.hot_k[1] < one.hot_k[0]);
        assert!(one.cold_k[1] > one.cold_k[0]);
    }
    // A feed that boils on its way comes nearer inside than at both ends. Who looks at the ends alone would promise too much heat.
    let inside = |one: &warmth::Passed| {
        let ends_k = [one.hot_k[0] - one.cold_k[1], one.hot_k[1] - one.cold_k[0]];
        one.closest_k < ends_k[0].min(ends_k[1]) - 0.1
    };
    assert!(warmth.passed.iter().any(inside), "{:?}", warmth.passed);

    // What all of them take, and what the three takers need, stays the same when the givers are colder. Then steam gives the rest.
    let needs = |warmth: &warmth::Warmth, taker: &str, rest: usize| -> f64 {
        let each = EXCHANGERS.iter().zip(&warmth.passed);
        let each = each.filter(|(names, _)| names[1] == taker);
        each.map(|(_, one)| one.heat_w).sum::<f64>() + warmth.rest[rest].0
    };
    let mut colder = train;
    for one in &mut colder.warmed.exchangers {
        one.hot_out_k = one.hot_out_k.min(345.0);
    }
    let little = warmth::run(whole, &colder, columns.each_ref()).unwrap();
    for (place, taker) in warmth::TAKERS.into_iter().enumerate() {
        let [usual, now] = [&warmth, &little].map(|one| needs(one, taker, place));
        assert!((now / usual - 1.0).abs() < 1e-9, "{taker}: {now} {usual}");
        assert!(little.rest[place].0 >= warmth.rest[place].0 - 1e-3);
    }
    assert!(
        little.rest[1].0 > 3.0 * warmth.rest[1].0.max(1e4),
        "{:?}",
        little.rest
    );
    for one in &little.passed {
        assert!(one.heat_w >= 0.0 && (one.heat_w == 0.0 || one.closest_k >= APPROACH_K - 1e-6));
    }
}

type Rows = BTreeMap<(String, String), f64>;

/// `role` is `came` for what the second calculation read in the day's file, `found` for what it worked out.
fn table(role: &str) -> Rows {
    let rows = SECOND.lines().skip(1).map(|line| line.split('\t'));
    let rows = rows.map(|cells| cells.collect::<Vec<_>>());
    let rows = rows.filter(|cells| cells[0] == role);
    rows.map(|cells| {
        let value = cells[3].parse().unwrap();
        ((cells[1].to_owned(), cells[2].to_owned()), value)
    })
    .collect()
}

#[test]
fn a_second_calculation_finds_the_same() {
    let text = state(&[0]).unwrap();
    let below = text.split_once(COLUMNS).unwrap().1.trim();
    let mut there = Rows::new();
    for line in below.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        if let Ok(value) = cells[3].parse() {
            there.insert((cells[1].to_owned(), cells[2].to_owned()), value);
        }
    }
    let came = table("came");
    assert!(came.len() > 350, "{}", came.len());
    for (name, value) in &came {
        let same = (there[name] - value).abs() <= 1e-9 * value.abs();
        let again = "run site_balance_reference.py --write on a new day";
        assert!(same, "{name:?} is {} and was {value}: {again}", there[name]);
    }

    let found = table("found");
    let burnt = there[&("BORDER".to_owned(), "burnt".to_owned())];
    let lines = there
        .keys()
        .filter(|name| name.0.starts_with("BORDER/"))
        .count();
    let mut counted = 0;
    let mut worst = [0.0_f64; 3];
    for ((place, quantity), second) in &found {
        // A line of the balance stands there under the name of its stream.
        let border = place.starts_with("BORDER/");
        counted += usize::from(border);
        let quantity = if border { "heat" } else { quantity };
        let forl = there[&(place.clone(), quantity.to_owned())];
        let apart = (forl - second).abs();
        let kelvin = quantity.contains("temperature") || quantity == "closest_approach";
        let (kind, gap, allowed) = if place.starts_with("BORDER") {
            (0, apart / burnt, LINE)
        } else if kelvin {
            (1, apart, KELVIN)
        } else {
            (
                2,
                apart / there[&("PSA".to_owned(), "heat".to_owned())],
                HEAT,
            )
        };
        assert!(
            gap <= allowed,
            "{place} {quantity}: {forl} and {second}, {gap:.1e} apart"
        );
        worst[kind] = worst[kind].max(gap);
    }
    assert_eq!(counted, lines);
    println!(
        "verdict second {} numbers: lines at most {:.1e} of what burns ({LINE:.0e}), exchangers {:.1e} K ({KELVIN}) and {:.1e} of a heat ({HEAT:.0e})",
        found.len(),
        worst[0],
        worst[1],
        worst[2]
    );
}
