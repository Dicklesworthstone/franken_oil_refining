//! A cooling tower's cold water from the weather, held twice against measured points that were foretold before they were read: 114 of the same record as
//! the fit, where the forecast held (RC-33.34), and 22 of a later campaign, where it failed (RC-33.35).
//!
//! The points come from a pilot tower at the Plataforma Solar de Almería (Palenzuela, Roca and Serrano, Zenodo 10806201). Two numbers of its fill are
//! fitted to sixteen points of the first campaign. The forecast of the other campaigns stood on the bead at 18:39:43 UTC on 2026-12-23, by its
//! digest, and the answers were read at 18:39:54.
//!
//! The cold water is missed by 0.65 K, where 1.0 K was allowed. The best rival, fitted to the same sixteen points, misses it by 1.95 K, and a constant
//! approach, which is what `forl_unitops::cooling_water` asks of its caller, by 8.9 K. The consumed water is 5.8% too little in sum.
//!
//! The later campaign is of the same tower (the same authors, Zenodo 17312546). With nothing fitted again, the forecast of 19:04:50 misses the cold
//! water by 1.33 K, where 1.0 K was allowed. The answers were read at 19:05:01. The misses sit where less water comes than the fit had, and there the
//! fill refuses now.
//!
//! `scripts/plant/cooling_tower_reference.py` does the sums a second time. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_cooling_tower.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::cooling_tower::{ALMERIA, CoolingTower, TowerError, TowerInlet, TowerOutlet};
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::{Fill, MoistAir, lewis_factor};
use forl_thermo_bridge::water::Saturation;
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
const FOOT_M: f64 = 0.3048;
const RIVALS: [&str; 4] = [
    "constant approach",
    "constant effectiveness",
    "power of the flow ratio",
    "straight line",
];
const VARIANTS: [&str; 5] = [
    "Merkel",
    "Lewis factor one",
    "curve in percent",
    "sea level",
    "two exponents",
];
/// A law without a range. The forecasts were made before the fill had one.
const ANYWHERE: Fill = Fill {
    number: 1.0,
    exponent: 0.0,
    water_kg_s: [0.0, f64::INFINITY],
    dry_air_kg_s: [0.0, f64::INFINITY],
};
const LAW: Fill = Fill {
    number: ALMERIA.number,
    exponent: ALMERIA.exponent,
    ..ANYWHERE
};
/// K, the largest root mean square miss for level 3.
const ALLOWED_K: f64 = 1.0;

/// One measured point.
struct Point {
    campaign: &'static str,
    number: &'static str,
    /// The same numbers stand elsewhere too.
    doubled: bool,
    inlet: TowerInlet,
    cold_c: f64,
    consumed_l_h: f64,
}

impl Point {
    /// Of the fit, of the first judgment, known before that forecast, or of the second judgment.
    fn fits(&self) -> bool {
        self.campaign == "Exp1" && !self.doubled
    }

    fn judged(&self) -> bool {
        self.campaign == "Exp2" && !self.doubled
    }

    fn known(&self) -> bool {
        self.campaign == "Exp3"
    }

    fn later(&self) -> bool {
        self.campaign == "CC-val" && !self.doubled
    }
}

static AIR: LazyLock<MoistAir> = LazyLock::new(|| {
    let nws = |quantity| plant("air/nws", quantity);
    let feet = plant("tower/almeria", "elevation") / FOOT_M;
    let share = (1.0 - feet / nws("pressure_altitude")).powf(1.0 / nws("pressure_exponent"));
    let pascal = 100.0 * nws("sea_level_pressure") * share;
    MoistAir::new(&GasData::gri30().unwrap(), pascal).unwrap()
});

/// The points of both records. In one row of the later one the tower is off, and that row is left out.
static POINTS: LazyLock<Vec<Point>> = LazyLock::new(|| {
    let curve = ["air_constant", "air_linear", "air_square"].map(|q| plant("tower/almeria", q));
    let point = |names: [&'static str; 2], doubled: bool, cells: [&str; 7]| {
        let [air_c, humidity, warm_c, flow, fan, cold_c, consumed_l_h] =
            cells.map(|cell| cell.parse::<f64>().unwrap());
        let warm_k = warm_c + ZERO_C;
        // At 100% the fan runs at 50 Hz.
        let hertz = fan / 2.0;
        Point {
            campaign: names[0],
            number: names[1],
            doubled,
            inlet: TowerInlet {
                warm_k,
                water_kg_s: flow / 3600.0 * density(warm_k),
                air_k: air_c + ZERO_C,
                relative_humidity: humidity / 100.0,
                dry_air_kg_s: curve[0] + hertz * (curve[1] + hertz * curve[2]),
            },
            cold_c,
            consumed_l_h,
        }
    };
    let cells = |line: &'static str| line.split('\t').collect::<Vec<_>>();
    let rows = include_str!("../../../tests/fixtures/plant/cooling_tower_runs.tsv").lines();
    let first = rows.skip(1).map(cells).map(|c| {
        let numbers = std::array::from_fn(|i| c[3 + i]);
        point([c[0], c[1]], c[2] != "-", numbers)
    });
    let rows = include_str!("../../../tests/fixtures/plant/cooling_tower_later.tsv").lines();
    let runs = rows.skip(1).map(cells).filter(|c| c[6] != "0.0");
    let later = runs.map(|c| {
        let numbers = [c[2], c[3], c[4], c[5], c[6], c[12], c[13]];
        point(["CC-val", c[1]], c[1] == "15", numbers)
    });
    first.chain(later).collect()
});

type Laws = BTreeMap<&'static str, f64>;

/// Both posted tables: what each law says, by campaign and point.
static POSTED: LazyLock<BTreeMap<(&str, &str), Laws>> = LazyLock::new(|| {
    let mut posted = BTreeMap::new();
    for text in [
        include_str!("../../../tests/fixtures/plant/cooling_tower_forecast.tsv"),
        include_str!("../../../tests/fixtures/plant/cooling_tower_later_forecast.tsv"),
    ] {
        let mut lines = text
            .lines()
            .map(|line| line.split('\t').collect::<Vec<_>>());
        let head = lines.next().unwrap();
        for cells in lines {
            let laws = head.iter().zip(&cells).skip(2);
            let laws = laws.map(|(law, cell)| (*law, cell.parse().unwrap()));
            posted.insert((cells[0], cells[1]), laws.collect());
        }
    }
    posted
});

static SOLVED: LazyLock<Vec<TowerOutlet>> =
    LazyLock::new(|| POINTS.iter().map(|p| run(&LAW, p)).collect());

fn density(kelvin: f64) -> f64 {
    Saturation::at_temperature(kelvin).unwrap().liquid_kg_m3
}

fn run(fill: &Fill, point: &Point) -> TowerOutlet {
    let tower = CoolingTower {
        air: *AIR,
        fill: *fill,
    };
    let found = tower.run(&point.inlet);
    found.unwrap_or_else(|e| panic!("{} {}: {e}", point.campaign, point.number))
}

fn liters_h(outlet: &TowerOutlet) -> f64 {
    outlet.evaporated_kg_s * 3.6e6 / density(outlet.cold_k)
}

fn posted(point: &Point, law: &str) -> f64 {
    POSTED[&(point.campaign, point.number)][law]
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn rms(values: &[f64]) -> f64 {
    mean(&values.iter().map(|v| v * v).collect::<Vec<_>>()).sqrt()
}

/// Chosen points with what the kernel says of them.
fn chosen(keep: fn(&Point) -> bool) -> Vec<(&'static Point, &'static TowerOutlet)> {
    let all = POINTS.iter().zip(&*SOLVED);
    all.filter(|(point, _)| keep(point)).collect()
}

/// Foretold minus measured cold water, K.
fn misses(points: &[(&Point, &TowerOutlet)]) -> Vec<f64> {
    let miss = |(p, s): &(&Point, &TowerOutlet)| s.cold_k - ZERO_C - p.cold_c;
    points.iter().map(miss).collect()
}

/// The root mean square miss of a posted law, K.
fn missed(points: &[(&Point, &TowerOutlet)], law: &str) -> f64 {
    let each = points.iter().map(|(p, _)| posted(p, law) - p.cold_c);
    rms(&each.collect::<Vec<_>>())
}

fn verdict(name: &str, value: f64) {
    println!("verdict {} {value:.4}", name.replace(' ', "-"));
}

/// The first file holds all points of the third campaign too, and the second file one of them. The later record says one of its points twice.
#[test]
fn the_files_repeat_nineteen_points() {
    let count = |keep: fn(&Point) -> bool| POINTS.iter().filter(|p| keep(p)).count();
    assert_eq!((POINTS.len(), POSTED.len()), (165 + 23, 132 + 23));
    assert_eq!(count(|p| p.doubled), 18 + 1);
    let parts = [Point::fits, Point::judged, Point::known, Point::later].map(count);
    assert_eq!(parts, [16, 114, 17, 22]);
    let of = |number| {
        let mut points = POINTS.iter();
        let same = |p: &&Point| (p.campaign, p.number) == ("CC-val", number);
        let point = points.find(same).unwrap();
        (point.inlet, point.cold_c, point.consumed_l_h)
    };
    assert_eq!(of("7"), of("15"));
}

#[test]
fn the_kernel_gives_the_posted_forecast() {
    let mut largest = [0.0_f64; 3];
    for (point, solved) in chosen(|p| p.campaign != "Exp1") {
        let cold = [solved.cold_k - ZERO_C, posted(point, "tower")];
        let consumed = [liters_h(solved), posted(point, "tower/litres_h")];
        let approach = solved.wet_bulb_k - ZERO_C + 9.6138;
        let bulb = [approach, posted(point, "constant approach")];
        for (largest, [a, b]) in largest.iter_mut().zip([cold, consumed, bulb]) {
            *largest = largest.max((a - b).abs());
        }
        let numbers = [
            ("cold", point.cold_c, cold),
            ("consumed", point.consumed_l_h, consumed),
        ];
        for (quantity, plant, [forecast, second]) in numbers {
            let (campaign, number) = (point.campaign, point.number);
            println!("number {campaign} {number} {quantity} {plant} {forecast:.4} {second}");
        }
    }
    println!("largest differences {largest:?}: K, l/h, K of the wet bulb");
    // The two take the heat of vapor from different records, which moves the wet bulb most.
    assert!(largest[0] < 0.005 && largest[1] < 0.1 && largest[2] < 0.01);
}

/// The two numbers of the fill are the best for the sixteen points: a step to any side is worse.
#[test]
fn the_fill_is_fitted_to_sixteen_points() {
    let own = chosen(Point::fits);
    let miss = |fill: Fill| {
        let each = own
            .iter()
            .map(|(p, _)| run(&fill, p).cold_k - ZERO_C - p.cold_c);
        rms(&each.collect::<Vec<_>>())
    };
    let best = miss(LAW);
    verdict("fit", best);
    assert!((best - 0.248).abs() < 0.001, "{best}");
    for (number, exponent) in [(1.01, 1.0), (0.99, 1.0), (1.0, 1.02), (1.0, 0.98)] {
        let other = Fill {
            number: LAW.number * number,
            exponent: LAW.exponent * exponent,
            ..ANYWHERE
        };
        assert!(miss(other) > best, "{other:?}");
    }
}

/// The rule of the bead: at most 1.0 K, and nearer than all four rivals.
#[test]
fn the_cold_water_of_unseen_points_is_foretold() {
    let judged = chosen(Point::judged);
    let own = misses(&judged);
    let law = rms(&own);
    verdict("tower", law);
    verdict("tower:mean", mean(&own));
    assert!((law - 0.652).abs() < 0.001 && law <= ALLOWED_K, "{law}");
    assert_eq!(own.iter().filter(|m| m.abs() <= 1.0).count(), 97);
    for rival in RIVALS {
        let other = missed(&judged, rival);
        verdict(rival, other);
        assert!(other > 2.9 * law, "{rival} {other}");
    }
    for variant in VARIANTS {
        verdict(variant, missed(&judged, variant));
    }
    // One power law of the flow ratio does not follow the fill from the least water to the most.
    let part = |low: f64, high: f64| {
        let flow = |p: &Point| p.inlet.water_kg_s * 3600.0 / density(p.inlet.warm_k);
        let some = judged
            .iter()
            .filter(|(p, _)| (low..high).contains(&flow(p)));
        let some = misses(&some.copied().collect::<Vec<_>>());
        (some.len(), mean(&some))
    };
    let [little, middle, much] = [part(0.0, 8.0), part(8.0, 16.0), part(20.0, 30.0)];
    println!("mean miss below 8 m3/h {little:?}, from 8 to 16 {middle:?}, above 20 {much:?}");
    assert_eq!([little.0, middle.0, much.0], [14, 27, 41]);
    assert!(little.1 < -1.0 && middle.1 > 0.6 && much.1.abs() < 0.1);
    verdict("known", rms(&misses(&chosen(Point::known))));
}

/// The same rule and the same numbers for the later campaign. The miss is larger than allowed, and so the tower is not at level 3.
#[test]
fn the_cold_water_of_a_later_campaign_is_missed() {
    let later = chosen(Point::later);
    let own = misses(&later);
    let law = rms(&own);
    verdict("later:tower", law);
    verdict("later:tower:mean", mean(&own));
    assert!((law - 1.334).abs() < 0.002 && law > ALLOWED_K, "{law}");
    assert_eq!(own.iter().filter(|m| m.abs() <= 1.0).count(), 18);
    for rival in RIVALS {
        let other = missed(&later, rival);
        verdict(&format!("later:{rival}"), other);
        assert!(other > 1.4 * law, "{rival} {other}");
    }
    for variant in VARIANTS {
        verdict(&format!("later:{variant}"), missed(&later, variant));
    }
}

/// Found after both answers were known: from the least water of its fit upwards the law holds in both campaigns, and below it does not. The fill
/// refuses there, and changes nothing elsewhere.
#[test]
fn the_fill_refuses_less_water_than_it_was_fitted_on() {
    let tower = CoolingTower {
        air: *AIR,
        fill: ALMERIA,
    };
    let refused = |inlet: &TowerInlet, variable: &str| {
        let error = tower.run(inlet).unwrap_err();
        assert!(error.to_string().contains(variable), "{error}");
        assert_eq!(error.refusal_code(), Some(106));
    };
    let first: fn(&Point) -> bool = Point::judged;
    for (name, keep, counts, holds, fails) in [
        ("first", first, [100, 14], 0.51, 1.3),
        ("later", Point::later, [19, 3], 0.52, 3.37),
    ] {
        let points = chosen(keep).into_iter();
        let enough = |p: &Point| p.inlet.water_kg_s >= ALMERIA.water_kg_s[0];
        let (inside, outside): (Vec<_>, Vec<_>) = points.partition(|(p, _)| enough(p));
        assert_eq!([inside.len(), outside.len()], counts);
        for (point, solved) in &inside {
            assert_eq!(tower.run(&point.inlet).as_ref(), Ok(*solved));
        }
        for (point, _) in &outside {
            refused(&point.inlet, "water_kg_s");
        }
        let [held, failed] = [inside, outside].map(|points| rms(&misses(&points)));
        verdict(&format!("{name}:in-range"), held);
        verdict(&format!("{name}:below-range"), failed);
        assert!((held - holds).abs() < 0.01 && (failed - fails).abs() < 0.05);
    }
    let mut still = chosen(Point::fits)[0].0.inlet;
    still.dry_air_kg_s = 0.9;
    refused(&still, "dry_air_kg_s");
}

/// Judged by itself: within 10% in sum, and nearer than the rule that all heat evaporates water. Nothing is fitted to it.
#[test]
fn the_consumed_water_is_foretold_by_a_small_margin() {
    let shares = |keep: fn(&Point) -> bool| {
        let points = chosen(keep);
        let foretold: f64 = points.iter().map(|(_, s)| liters_h(s)).sum();
        let measured: f64 = points.iter().map(|(p, _)| p.consumed_l_h).sum();
        let law = points
            .iter()
            .map(|(p, s)| liters_h(s) / p.consumed_l_h - 1.0);
        let simple = |p: &Point| posted(p, "all heat evaporates/litres_h") / p.consumed_l_h - 1.0;
        let rule = points.iter().map(|(p, _)| simple(p));
        let [law, rule] = [
            rms(&law.collect::<Vec<_>>()),
            rms(&rule.collect::<Vec<_>>()),
        ];
        [foretold / measured - 1.0, law, rule].map(|share| 100.0 * share)
    };
    let [sum, law, rule] = shares(Point::judged);
    verdict("consumed:sum", sum);
    verdict("consumed", law);
    verdict("consumed:all-heat-evaporates", rule);
    assert!((sum + 5.8).abs() < 0.1 && law < rule, "{sum} {law} {rule}");
    let [sum, law, rule] = shares(Point::later);
    verdict("later:consumed:sum", sum);
    verdict("later:consumed", law);
    verdict("later:consumed:all-heat-evaporates", rule);
    assert!((sum + 1.1).abs() < 0.1 && law < rule, "{sum} {law} {rule}");
    // At the points that were known before, the simple rule is nearer.
    let [sum, law, rule] = shares(Point::known);
    verdict("known:consumed:sum", sum);
    verdict("known:consumed", law);
    verdict("known:consumed:all-heat-evaporates", rule);
    assert!(sum.abs() < 10.0 && law > rule, "{sum} {law} {rule}");
}

/// What the water loses, the air has: water and heat, at every point.
#[test]
fn water_and_heat_balance() {
    let mut driest = f64::MAX;
    for (point, out) in chosen(|_| true) {
        let inlet = &point.inlet;
        let came = AIR.humidity(inlet.air_k, inlet.relative_humidity).unwrap();
        let gained = inlet.dry_air_kg_s * (out.water - came);
        assert!((gained / out.evaporated_kg_s - 1.0).abs() < 1e-12);
        let liquid = |kelvin| AIR.liquid(kelvin).unwrap();
        let left = inlet.water_kg_s - out.evaporated_kg_s;
        let lost = inlet.water_kg_s * liquid(inlet.warm_k) - left * liquid(out.cold_k);
        let air = |kelvin, water| AIR.enthalpy(kelvin, water).unwrap();
        let had = inlet.dry_air_kg_s * (air(out.air_k, out.water) - air(inlet.air_k, came));
        assert!((lost / out.heat_w - 1.0).abs() < 1e-9, "{lost} {out:?}");
        assert!((had / out.heat_w - 1.0).abs() < 1e-7, "{had} {out:?}");
        // No air leaves warmer than the warmer of water and air came.
        assert!(out.air_k < inlet.warm_k.max(inlet.air_k) && out.mist >= 0.0);
        driest = driest.min(out.water / AIR.full(out.air_k).unwrap());
    }
    let foggy = SOLVED.iter().filter(|out| out.mist > 0.0).count();
    println!(
        "{foggy} of {} points leave mist, the driest air leaves {driest:.2} full",
        SOLVED.len()
    );
}

const USUAL: TowerInlet = TowerInlet {
    warm_k: 310.0,
    water_kg_s: 1.0,
    air_k: 298.0,
    relative_humidity: 0.4,
    dry_air_kg_s: 3.0,
};

fn with(change: impl Fn(&mut TowerInlet)) -> TowerInlet {
    let mut inlet = USUAL;
    change(&mut inlet);
    inlet
}

#[test]
fn the_limits_are_those_of_the_physics() {
    let solve = |number: f64, inlet: TowerInlet| {
        let fill = Fill { number, ..ANYWHERE };
        CoolingTower { air: *AIR, fill }.run(&inlet).unwrap()
    };
    // Without fill nothing happens. With much fill and air the water comes to the wet bulb, or a little below it: the Lewis factor is less than one.
    let none = solve(1e-5, USUAL);
    assert!(USUAL.warm_k - none.cold_k < 1e-3, "{none:?}");
    // The second calculation gives these distances from the wet bulb too. Its search does not end at much more fill.
    for (number, gap) in [(1.0, 9.01620), (2.0, 4.78625), (4.0, 1.62514)] {
        let found = solve(number, USUAL);
        let found = found.cold_k - found.wet_bulb_k;
        println!("Me {number}: {found} K from the wet bulb");
        assert!((found - gap).abs() < 0.01, "{found} {gap}");
    }
    let endless = solve(30.0, USUAL);
    let gap = endless.cold_k - endless.wet_bulb_k;
    println!("much fill: {gap} K from the wet bulb");
    assert!((-0.8..0.05).contains(&gap), "{gap}");
    // With little air the air leaves as warm as the water came.
    let stifled = solve(4.0, with(|i| i.dry_air_kg_s = 0.1));
    assert!(USUAL.warm_k - stifled.air_k < 0.1, "{stifled:?}");
    // More fill, more air and drier air cool more, and more water cools less.
    let usual = solve(1.0, USUAL).cold_k;
    assert!(solve(1.5, USUAL).cold_k < usual);
    assert!(solve(1.0, with(|i| i.dry_air_kg_s = 4.0)).cold_k < usual);
    assert!(solve(1.0, with(|i| i.relative_humidity = 0.2)).cold_k < usual);
    assert!(solve(1.0, with(|i| i.water_kg_s = 1.5)).cold_k > usual);
    // Damp cold air over warm water makes mist.
    let winter = with(|i| (i.air_k, i.relative_humidity) = (278.0, 1.0));
    let winter = solve(1.0, winter);
    assert!(winter.mist > 0.0, "{winter:?}");
    // The Lewis factor as printed, and its limit where the air is full.
    let [base, humidity] = ["lewis_base", "lewis_humidity"].map(|q| plant("air/bosnjakovic", q));
    let still = base.powf(2.0 / 3.0);
    assert!((lewis_factor(0.02, 0.02) - still).abs() < 1e-12);
    let ratio: f64 = (humidity + 0.04) / (humidity + 0.01);
    let factor = still * (ratio - 1.0) / ratio.ln();
    assert!((lewis_factor(0.04, 0.01) - factor).abs() < 1e-12);
}

#[test]
fn what_the_tower_cannot_do_is_refused() {
    let refuse = |fill: Fill, inlet: TowerInlet| {
        let tower = CoolingTower { air: *AIR, fill };
        let error = tower.run(&inlet).unwrap_err();
        let code = error.refusal_code();
        (error, code)
    };
    let nothing = Fill {
        number: 0.0,
        ..ANYWHERE
    };
    for (fill, inlet) in [
        (ALMERIA, with(|i| i.water_kg_s = 0.0)),
        (ALMERIA, with(|i| i.dry_air_kg_s = -1.0)),
        (ALMERIA, with(|i| i.water_kg_s = f64::NAN)),
        (nothing, USUAL),
    ] {
        assert_eq!(
            refuse(fill, inlet),
            (TowerError::InvalidOperation, Some(110))
        );
    }
    let (cool, code) = refuse(ALMERIA, with(|i| i.warm_k = 285.0));
    assert!(matches!(cool, TowerError::NothingToCool { .. }), "{cool}");
    assert_eq!(code, Some(106));
    for (variable, inlet) in [
        ("relative_humidity", with(|i| i.relative_humidity = 1.01)),
        ("temperature_k", with(|i| i.air_k = 270.0)),
        ("temperature_k", with(|i| i.warm_k = 380.0)),
        // Water boils at 98 °C at this height.
        ("vapor_pressure_pa", with(|i| i.warm_k = 373.0)),
        // Water in dry air just above 0 °C freezes.
        (
            "air_enthalpy_j_kg",
            with(|i| (i.air_k, i.relative_humidity) = (275.0, 0.1)),
        ),
    ] {
        let (error, code) = refuse(ALMERIA, inlet);
        assert_eq!(code, Some(106), "{error}");
        let TowerError::Gas(GasError::OutsideDomain {
            variable: found, ..
        }) = error
        else {
            panic!("{variable}: {error}");
        };
        assert_eq!(found, variable);
    }
    let thin = MoistAir::new(&GasData::gri30().unwrap(), 40_000.0).unwrap_err();
    assert_eq!(thin.refusal_code(), Some(106));
}
