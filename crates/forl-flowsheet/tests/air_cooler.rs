//! An air cooler with two fitted numbers, held against two later campaigns that were foretold before they were read. The forecast holds (RC-33.37).
//!
//! The points come from a pilot cooler at the Plataforma Solar de Almería (Palenzuela, Roca and Serrano Rodríguez, Zenodo 17312369 and 17312546). The
//! two numbers were fitted to the 27 points of campaign DC-cal. The forecast stood on the bead at 20:10:20 UTC on 2026-12-23, and the answers were read
//! at 20:10:41.
//!
//! The water's outlet is missed by 0.34 K at 22 points and by 0.29 K at 14, where 1.0 K was allowed. The best rival, a rule of thumb with three
//! numbers, misses by 0.34 and 0.37 K, so the lead over it is thin.
//!
//! `scripts/plant/air_cooler_reference.py` does the sums a second time. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_air_cooler.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::air_cooler::{ALMERIA, AirCooler, CoolerError, CoolerInlet, CoolerOutlet};
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::MoistAir;
use forl_flowsheet::network::tube::LiquidWater;
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
/// K, the largest root mean square miss for level 3, in each campaign by itself.
const ALLOWED_K: f64 = 1.0;
/// The posted forecast has a column for each of these.
const RIVALS: [&str; 5] = [
    "share_of_flows",
    "straight_line",
    "constant_share",
    "constant_approach",
    "handbook",
];
const VARIANTS: [&str; 4] = ["with_the_air", "20_a_pass", "air_by_volume", "third_number"];

struct Point {
    campaign: &'static str,
    row: &'static str,
    inlet: CoolerInlet,
    cold_c: f64,
}

/// The cooler as it is printed, with the two fitted numbers.
static PLANT: LazyLock<AirCooler> = LazyLock::new(|| {
    let own = |quantity| plant("air_cooler/almeria", quantity);
    AirCooler {
        air: MoistAir::new(&GasData::gri30().unwrap(), 101_325.0).unwrap(),
        inner_m: own("inner_diameter") / 1000.0,
        tubes: own("tubes") as u32,
        rows: own("passes") as u32,
        length_m: own("length"),
        fins: ALMERIA,
    }
});

/// The points at which the cooler runs. At six of the last campaign its fan stands still.
static POINTS: LazyLock<Vec<Point>> = LazyLock::new(|| {
    let air = ["air_a_percent", "air_less"].map(|q| plant("air_cooler/almeria", q));
    // The same pump sends this water through the condenser. Its pressure hardly matters.
    let water_pa = plant("condenser/almeria", "water_pressure") * 1e5;
    let rows = include_str!("../../../tests/fixtures/plant/air_cooler_runs.tsv").lines();
    rows.skip(1)
        .map(|line| line.split('\t').collect())
        .filter(|cells: &Vec<&'static str>| cells[4].parse::<f64>().unwrap() > 0.0)
        .map(|cells| {
            let [air_c, warm_c, fan, m3_h, cold_c] =
                std::array::from_fn(|i| cells[2 + i].parse::<f64>().unwrap());
            let warm_k = warm_c + ZERO_C;
            Point {
                campaign: cells[0],
                row: cells[1],
                inlet: CoolerInlet {
                    warm_k,
                    water_kg_s: m3_h / 3600.0 * LiquidWater::at(warm_k, water_pa).unwrap().kg_m3,
                    water_pa,
                    air_k: air_c + ZERO_C,
                    air_kg_s: air[0] * fan - air[1],
                },
                cold_c,
            }
        })
        .collect()
});

struct Posted {
    refused: bool,
    outlets_c: BTreeMap<&'static str, f64>,
}

/// The posted forecast, in the order of the points behind DC-cal.
static POSTED: LazyLock<Vec<Posted>> = LazyLock::new(|| {
    let text = include_str!("../../../tests/fixtures/plant/air_cooler_forecast.tsv");
    let mut lines = text.lines().map(|line| line.split('\t'));
    let names: Vec<_> = lines.next().unwrap().skip(3).collect();
    let rows: Vec<Posted> = lines
        .zip(&POINTS[27..])
        .map(|(mut cells, point)| {
            let place = (cells.next().unwrap(), cells.next().unwrap());
            assert_eq!(place, (point.campaign, point.row));
            let refused = cells.next().unwrap() == "yes";
            let numbers = cells.map(|cell| cell.parse::<f64>().unwrap());
            Posted {
                refused,
                outlets_c: names.iter().copied().zip(numbers).collect(),
            }
        })
        .collect();
    assert_eq!(rows.len(), POINTS.len() - 27);
    rows
});

/// The same cooler without the limits of its fit, for the points that it refuses.
fn unlimited() -> AirCooler {
    let mut cooler = *PLANT;
    cooler.fins.water_kg_s = [1e-3, 1e3];
    cooler.fins.air_kg_s = [1e-3, 1e3];
    cooler
}

static LAW: LazyLock<Vec<CoolerOutlet>> = LazyLock::new(|| {
    let cooler = unlimited();
    let run = |point: &Point| cooler.run(&point.inlet).unwrap();
    POINTS.iter().map(run).collect()
});

fn near(found: f64, wanted: f64, share: f64) -> bool {
    (found - wanted).abs() <= share * wanted.abs()
}

fn enthalpy(kelvin: f64, inlet: &CoolerInlet) -> f64 {
    LiquidWater::at(kelvin, inlet.water_pa).unwrap().j_kg
}

#[test]
fn forl_gives_the_posted_forecast_and_its_heat_balances() {
    assert_eq!((POINTS.len(), POSTED.len()), (72, 45));
    let mut apart = 0.0_f64;
    for ((point, posted), law) in POINTS[27..].iter().zip(&*POSTED).zip(&LAW[27..]) {
        let place = format!("{}:{}", point.campaign, point.row);
        let (cold_c, second) = (law.cold_k - ZERO_C, posted.outlets_c["law"]);
        println!("number {place} cold {} {cold_c:.4} {second}", point.cold_c);
        apart = apart.max((cold_c - second).abs());
        // What the fit does not cover is refused, and nothing else.
        match PLANT.run(&point.inlet) {
            Ok(outlet) => assert!(!posted.refused && outlet == *law, "{place}"),
            Err(error) => assert!(
                posted.refused && error.refusal_code() == Some(106),
                "{place}"
            ),
        }
    }
    println!("second calculation apart by at most {apart:.4} K");
    assert!(apart < 0.005, "{apart}");

    for (point, law) in POINTS.iter().zip(&*LAW) {
        let inlet = &point.inlet;
        let carries = |kelvin| PLANT.air.dry(kelvin).unwrap();
        let gained = inlet.air_kg_s * (carries(law.air_k) - carries(inlet.air_k));
        let lost = inlet.water_kg_s * (enthalpy(inlet.warm_k, inlet) - enthalpy(law.cold_k, inlet));
        assert!(near(gained, law.heat_w, 1e-3), "{gained} {}", law.heat_w);
        assert!(near(lost, law.heat_w, 1e-3), "{lost} {}", law.heat_w);
        assert!(law.cold_k > inlet.air_k && law.cold_k < inlet.warm_k);
        assert!(law.air_k > inlet.air_k && law.air_k < inlet.warm_k);
    }
}

/// The root mean square miss over the points that are not refused, and over those that are.
fn score(campaign: &str, outlet_c: impl Fn(usize) -> f64) -> [f64; 2] {
    [false, true].map(|refused| {
        let own = |i: &usize| POINTS[27 + i].campaign == campaign && POSTED[*i].refused == refused;
        let off: Vec<f64> = (0..POSTED.len())
            .filter(own)
            .map(|i| outlet_c(i) - POINTS[27 + i].cold_c)
            .collect();
        (off.iter().map(|x| x * x).sum::<f64>() / off.len() as f64).sqrt()
    })
}

#[test]
#[allow(clippy::approx_constant, reason = "0.318 K is a miss and not 1/π")]
fn the_forecast_holds_as_the_documents_say() {
    let count = |campaign: &str, refused: bool| {
        let own = |(p, f): &(&Point, &Posted)| p.campaign == campaign && f.refused == refused;
        POINTS[27..].iter().zip(&*POSTED).filter(own).count()
    };
    let counts = ["DC-val", "CC-val"].map(|c| [count(c, false), count(c, true)]);
    assert_eq!(counts, [[22, 5], [14, 4]]);

    let mut fit = 0.0;
    for (point, law) in POINTS[..27].iter().zip(&*LAW) {
        assert_eq!(point.campaign, "DC-cal");
        fit += (law.cold_k - ZERO_C - point.cold_c).powi(2) / 27.0;
    }
    println!("verdict fit {:.3}", fit.sqrt());
    assert!((fit.sqrt() - 0.297).abs() < 0.001);

    let both = |name: &str| {
        ["DC-val", "CC-val"].map(|c| match name {
            "law" => score(c, |i| LAW[27 + i].cold_k - ZERO_C),
            _ => score(c, |i| POSTED[i].outlets_c[name]),
        })
    };
    let stated = [
        ("law", [0.335, 0.287, 0.453, 0.667]),
        (RIVALS[0], [0.344, 0.370, 0.883, 0.675]),
        (RIVALS[1], [0.985, 1.557, 2.987, 4.328]),
        (RIVALS[2], [2.075, 2.815, 2.521, 2.623]),
        (RIVALS[3], [4.724, 6.019, 6.920, 10.275]),
        (RIVALS[4], [1.798, 1.854, 0.247, 0.594]),
        (VARIANTS[0], [0.409, 0.375, 0.318, 0.809]),
        (VARIANTS[1], [0.336, 0.285, 0.438, 0.668]),
        (VARIANTS[2], [0.362, 0.265, 0.412, 0.668]),
        (VARIANTS[3], [0.340, 0.351, 0.583, 0.637]),
    ];
    for (name, stated) in stated {
        let [[first, first_refused], [second, second_refused]] = both(name);
        let found = [first, second, first_refused, second_refused];
        println!(
            "verdict {name} {:.3} {:.3} {:.3} {:.3}",
            found[0], found[1], found[2], found[3]
        );
        for (found, stated) in found.iter().zip(stated) {
            assert!((found - stated).abs() < 0.003, "{name}: {found} {stated}");
        }
    }
    // The rule of the bead: level 3 asks for it in each campaign.
    let law = both("law").map(|[judged, _]| judged);
    for rival in RIVALS {
        for (law, [rival, _]) in law.iter().zip(both(rival)) {
            assert!(*law <= ALLOWED_K && *law < rival);
        }
    }
}

#[test]
fn a_cooler_answers_as_physics_asks() {
    let base = POINTS[2].inlet;
    let here = PLANT.run(&base).unwrap();
    let with = |change: &dyn Fn(&mut AirCooler, &mut CoolerInlet)| {
        let (mut cooler, mut inlet) = (unlimited(), base);
        change(&mut cooler, &mut inlet);
        cooler.run(&inlet).unwrap()
    };
    let windy = with(&|_, inlet| inlet.air_kg_s *= 1.3);
    assert!(windy.cold_k < here.cold_k && windy.air_k < here.air_k);
    let more_water = with(&|_, inlet| inlet.water_kg_s *= 0.7);
    assert!(more_water.cold_k < here.cold_k && more_water.heat_w < here.heat_w);
    assert!(with(&|_, inlet| inlet.air_k -= 10.0).cold_k < here.cold_k);
    assert!(with(&|cooler, _| cooler.length_m *= 2.0).cold_k < here.cold_k);
    assert!(with(&|cooler, _| cooler.rows = 1).cold_k > here.cold_k);
    // The same surface in one row or in three: only the second lets the coldest water meet the freshest air.
    let flat = with(&|cooler, _| (cooler.rows, cooler.length_m) = (1, 3.0 * cooler.length_m));
    assert!(flat.cold_k > here.cold_k);
    // An endless cooler brings the water to the air's temperature and no further, because the air could carry more than the water.
    let endless = with(&|cooler, inlet| {
        cooler.rows = 40;
        inlet.water_kg_s = 2.0;
        inlet.air_kg_s = 24.0;
    });
    assert!(endless.cold_k >= base.air_k && endless.cold_k - base.air_k < 0.01);
}

#[test]
fn what_the_fit_does_not_cover_is_refused() {
    let base = POINTS[2].inlet;
    let with = |change: &dyn Fn(&mut AirCooler, &mut CoolerInlet)| {
        let (mut cooler, mut inlet) = (*PLANT, base);
        change(&mut cooler, &mut inlet);
        cooler.run(&inlet).unwrap_err()
    };
    for impossible in [
        with(&|_, inlet| inlet.water_kg_s = 0.0),
        with(&|_, inlet| inlet.air_kg_s = f64::NAN),
        with(&|cooler, _| cooler.tubes = 0),
        with(&|cooler, _| cooler.rows = 0),
        with(&|cooler, _| cooler.length_m = -1.0),
        with(&|cooler, _| cooler.inner_m = 0.0),
        with(&|cooler, _| cooler.fins.w_m_k = 0.0),
        with(&|cooler, _| cooler.fins.full_kg_s = 0.0),
        with(&|cooler, _| cooler.fins.exponent = f64::INFINITY),
    ] {
        assert_eq!(impossible, CoolerError::InvalidOperation);
        assert_eq!(impossible.refusal_code(), Some(110));
    }
    let colder = with(&|_, inlet| inlet.warm_k = inlet.air_k);
    assert!(matches!(colder, CoolerError::NothingToCool { .. }));
    assert_eq!(colder.refusal_code(), Some(106));
    let outside = |error: CoolerError| {
        assert_eq!(error.refusal_code(), Some(106));
        match error {
            CoolerError::Gas(GasError::OutsideDomain { variable, .. }) => variable,
            other => panic!("{other:?}"),
        }
    };
    // Flows for which the two numbers were never held against a measurement.
    let [slow, fast] = PLANT.fins.water_kg_s;
    let [calm, storm] = PLANT.fins.air_kg_s;
    for flow in [slow * 0.99, fast * 1.01] {
        assert_eq!(
            outside(with(&|_, inlet| inlet.water_kg_s = flow)),
            "water_kg_s"
        );
    }
    for flow in [calm * 0.99, storm * 1.01] {
        assert_eq!(outside(with(&|_, inlet| inlet.air_kg_s = flow)), "air_kg_s");
    }
    // Laminar water in a cooler whose numbers would allow it, and water that boils.
    let laminar = |cooler: &mut AirCooler, inlet: &mut CoolerInlet| {
        cooler.fins.water_kg_s = [0.1, 10.0];
        inlet.water_kg_s = 0.5;
    };
    assert_eq!(outside(with(&laminar)), "reynolds");
    let boils = |_: &mut AirCooler, inlet: &mut CoolerInlet| inlet.water_pa = 1_000.0;
    assert_eq!(outside(with(&boils)), "water_pressure_pa");
    // Frost does no harm while the water leaves above 0 °C.
    let mut inlet = CoolerInlet {
        air_k: 253.15,
        ..base
    };
    let winter = PLANT.run(&inlet).unwrap();
    assert!(winter.cold_k > ZERO_C && winter.air_k > inlet.air_k);
    // More air makes ice of it, and little water grows so thick on its way that the law ends before.
    inlet.air_k = 243.15;
    inlet.air_kg_s = storm;
    for (water_kg_s, refusal) in [
        (3.0, CoolerError::Freezes),
        (slow, CoolerError::TurnsLaminar),
    ] {
        inlet.water_kg_s = water_kg_s;
        let found = PLANT.run(&inlet).unwrap_err();
        assert_eq!((found.refusal_code(), found), (Some(106), refusal));
    }
}
