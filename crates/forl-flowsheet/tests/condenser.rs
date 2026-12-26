//! A steam condenser with nothing fitted, held against 54 measured points that were foretold before they were read. The forecast failed (RC-33.36).
//!
//! The points come from a pilot condenser at the Plataforma Solar de Almería (Palenzuela, Roca and Serrano Rodríguez, Zenodo 17312530 and 17312546). The
//! forecast stood on the bead at 19:35:25 UTC on 2026-12-23, and the answers were read at 19:35:44.
//!
//! The water's outlet is missed by 2.56 K, where 0.5 K was allowed. It is too warm at every point. A handbook's number does a little better, 2.43 K, and
//! one coefficient fitted to sixteen of the points much better, 0.95 K on the others. The real condenser passes about half the heat for each kelvin
//! that the clean, airless one of the law would pass.
//!
//! `scripts/plant/condenser_reference.py` does the sums a second time, and a program inside FrankenSim's tree gives its own film and tube laws. Lines that
//! begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_condenser.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::condenser::{Condenser, CondenserError, CondenserInlet, CondenserOutlet};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::tube::{LiquidWater, Tube, bundle};
use forl_flowsheet::network::water::Saturation;
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
/// K, the largest root mean square miss for level 3.
const ALLOWED_K: f64 = 0.5;
const VARIANTS: [&str; 5] = [
    "no_bundle",
    "nusselt_bundle",
    "no_fouling",
    "96_a_pass",
    "entrance",
];

struct Point {
    campaign: &'static str,
    row: &'static str,
    inlet: CondenserInlet,
    warm_c: f64,
    steam_kg_h: f64,
}

impl Point {
    /// Row 15 of the last campaign has the inputs of row 7.
    fn judged(&self) -> bool {
        (self.campaign, self.row) != ("CC-val", "15")
    }

    fn steam_c(&self) -> f64 {
        self.inlet.steam_k - ZERO_C
    }
}

static PLANT: LazyLock<Condenser> = LazyLock::new(|| {
    let own = |quantity| plant("condenser/almeria", quantity);
    let whole = |quantity| own(quantity) as u32;
    let outer_m = own("outer_diameter") / 1000.0;
    let tubes = own("tubes");
    Condenser {
        tube: Tube {
            outer_m,
            inner_m: outer_m - 2.0 * own("wall") / 1000.0,
            metal_w_m_k: own("conductivity"),
            fouling_m2_k_w: own("fouling") * 1e-5,
        },
        tubes_a_pass: whole("tubes") / whole("passes"),
        passes: whole("passes"),
        length_m: own("length"),
        // The mean of a round bundle on a square pitch. How the tubes stand is not printed.
        factor: bundle(tubes / (4.0 * tubes / std::f64::consts::PI).sqrt()),
    }
});

static POINTS: LazyLock<Vec<Point>> = LazyLock::new(|| {
    let water_pa = plant("condenser/almeria", "water_pressure") * 1e5;
    let rows = include_str!("../../../tests/fixtures/plant/condenser_runs.tsv").lines();
    rows.skip(1)
        .map(|line| {
            let cells: Vec<&'static str> = line.split('\t').collect();
            let [steam_c, m3_h, cold_c, warm_c, steam_kg_h, _] =
                std::array::from_fn(|i| cells[2 + i].parse::<f64>().unwrap());
            let cold_k = cold_c + ZERO_C;
            let kg_m3 = LiquidWater::at(cold_k, water_pa).unwrap().kg_m3;
            Point {
                campaign: cells[0],
                row: cells[1],
                inlet: CondenserInlet {
                    steam_k: steam_c + ZERO_C,
                    cold_k,
                    water_kg_s: m3_h / 3600.0 * kg_m3,
                    water_pa,
                },
                warm_c,
                steam_kg_h,
            }
        })
        .collect()
});

type Row = BTreeMap<&'static str, f64>;

/// A table of numbers behind campaign and row, in the order of the points.
fn table(text: &'static str) -> Vec<Row> {
    let mut lines = text.lines().map(|line| line.split('\t'));
    let names: Vec<_> = lines.next().unwrap().skip(2).collect();
    let rows: Vec<Row> = lines
        .zip(POINTS.iter())
        .map(|(mut cells, point)| {
            let place = (cells.next().unwrap(), cells.next().unwrap());
            assert_eq!(place, (point.campaign, point.row));
            let numbers = cells.map(|cell| cell.parse::<f64>().unwrap());
            names.iter().copied().zip(numbers).collect()
        })
        .collect();
    assert_eq!(rows.len(), POINTS.len());
    rows
}

static POSTED: LazyLock<Vec<Row>> = LazyLock::new(|| {
    table(include_str!(
        "../../../tests/fixtures/plant/condenser_forecast.tsv"
    ))
});

static LAW: LazyLock<Vec<CondenserOutlet>> = LazyLock::new(|| {
    let run = |point: &Point| PLANT.run(&point.inlet).unwrap();
    POINTS.iter().map(run).collect()
});

fn near(found: f64, wanted: f64, share: f64) -> bool {
    (found - wanted).abs() <= share * wanted.abs()
}

/// The coefficient that an outlet means, and the outlet that a coefficient means.
fn seen(point: &Point, warm_k: f64) -> f64 {
    let inlet = &point.inlet;
    let left = (inlet.steam_k - warm_k) / (inlet.steam_k - inlet.cold_k);
    let middle = LiquidWater::at((inlet.cold_k + warm_k) / 2.0, inlet.water_pa).unwrap();
    -left.ln() * inlet.water_kg_s * middle.j_kg_k / PLANT.surface_m2()
}

fn one_number(point: &Point, w_m2_k: f64) -> f64 {
    let inlet = &point.inlet;
    let cold = LiquidWater::at(inlet.cold_k, inlet.water_pa).unwrap();
    let units = w_m2_k * PLANT.surface_m2() / (inlet.water_kg_s * cold.j_kg_k);
    inlet.steam_k - (inlet.steam_k - inlet.cold_k) * (-units).exp() - ZERO_C
}

#[test]
fn forl_gives_the_posted_forecast_and_its_heat_balances() {
    assert_eq!((POINTS.len(), POSTED.len()), (55, 55));
    let mut apart = [0.0_f64; 2];
    for ((point, posted), law) in POINTS.iter().zip(&*POSTED).zip(&*LAW) {
        let place = format!("{}:{}", point.campaign, point.row);
        assert_eq!(posted["steam_c"], (point.steam_c() * 1e3).round() / 1e3);
        let warm_c = law.warm_k - ZERO_C;
        let steam_kg_h = 3600.0 * law.condensed_kg_s;
        for (quantity, measured, found, second) in [
            ("warm", point.warm_c, warm_c, posted["warm_c"]),
            ("steam", point.steam_kg_h, steam_kg_h, posted["steam_kg_h"]),
        ] {
            println!("number {place} {quantity} {measured} {found:.4} {second}");
        }
        apart[0] = apart[0].max((warm_c - posted["warm_c"]).abs());
        apart[1] = apart[1].max((law.w_m2_k / posted["coefficient"] - 1.0).abs());
        assert!(
            near(law.heat_w / 1000.0, posted["heat_kw"], 2e-3),
            "{place}"
        );
        assert!(near(steam_kg_h, posted["steam_kg_h"], 2e-3), "{place}");

        // The steam's latent heat, the water's enthalpy and the surface's coefficient are three ways to the same heat.
        let latent = Saturation::at_temperature(point.inlet.steam_k).unwrap();
        assert!(near(
            law.condensed_kg_s * latent.latent_j_kg(),
            law.heat_w,
            1e-12
        ));
        assert!(near(law.w_m2_k, seen(point, law.warm_k), 1e-3), "{place}");
        assert!(law.warm_k > point.inlet.cold_k && law.warm_k < point.inlet.steam_k);
    }
    println!(
        "second calculation apart by at most {:.4} K and {:.2}% of the coefficient",
        apart[0],
        100.0 * apart[1]
    );
    assert!(apart[0] < 0.005 && apart[1] < 5e-3, "{apart:?}");
}

/// Film and tube at all 55 points from `fs-multiphase` and `fs-convection`. The program that wrote the table is in `evidence/RC-33.36/referee`.
#[test]
fn frankensims_own_laws_for_film_and_tube_agree() {
    let theirs = table(include_str!(
        "../../../tests/fixtures/plant/condenser_reference.tsv"
    ));
    let mut apart = [0.0_f64; 2];
    for (point, row) in POINTS.iter().zip(&theirs) {
        let inlet = &point.inlet;
        let steam = Saturation::at_temperature(inlet.steam_k).unwrap();
        let film = PLANT.tube.film(&steam, row["wall_k"]).unwrap();
        let water = LiquidWater::at(inlet.cold_k, inlet.water_pa).unwrap();
        let each = inlet.water_kg_s / f64::from(PLANT.tubes_a_pass);
        let inside = PLANT.tube.inside(&water, each).unwrap();
        assert!(near(
            PLANT.tube.reynolds(&water, each),
            row["reynolds"],
            1e-5
        ));
        assert!(near(water.prandtl(), row["prandtl"], 1e-5));
        apart[0] = apart[0].max((film / row["film_w_m2_k"] - 1.0).abs());
        apart[1] = apart[1].max((inside / row["inside_w_m2_k"] - 1.0).abs());
    }
    println!(
        "FrankenSim's laws apart by at most {:.1e} for the film and {:.1e} for the tube",
        apart[0], apart[1]
    );
    assert!(apart[0] < 1e-4 && apart[1] < 1e-5, "{apart:?}");
}

/// The root mean square miss over all judged points, each campaign, and the two campaigns that no rival has seen.
fn score(outlet_c: impl Fn(usize) -> f64) -> [f64; 5] {
    let over = |chosen: &dyn Fn(&Point) -> bool| {
        let (mut sum, mut points) = (0.0, 0.0);
        for (i, point) in POINTS.iter().enumerate() {
            if point.judged() && chosen(point) {
                sum += (outlet_c(i) - point.warm_c).powi(2);
                points += 1.0;
            }
        }
        (sum / points).sqrt()
    };
    [
        over(&|_| true),
        over(&|p| p.campaign == "SC-cal"),
        over(&|p| p.campaign == "SC-val"),
        over(&|p| p.campaign == "CC-val"),
        over(&|p| p.campaign != "SC-cal"),
    ]
}

#[test]
fn the_forecast_fails_as_the_documents_say() {
    let judged: Vec<usize> = (0..POINTS.len()).filter(|i| POINTS[*i].judged()).collect();
    assert_eq!(judged.len(), 54);
    let handbook = ["least", "most"].map(|q| plant("condenser/handbook", q));
    let handbook = (handbook[0] + handbook[1]) / 2.0;

    // One coefficient for the whole surface, set on the first campaign. The miss has one valley.
    let mut range = [100.0_f64, 20_000.0];
    for _ in 0..80 {
        let third = (range[1] - range[0]) / 3.0;
        let ends = [range[0] + third, range[1] - third];
        let miss = ends.map(|u| score(|i| one_number(&POINTS[i], u))[1]);
        range = if miss[0] < miss[1] {
            [range[0], ends[1]]
        } else {
            [ends[0], range[1]]
        };
    }
    let fitted = range[0];
    assert_eq!(fitted.round(), 1297.0);

    let laws = [
        (
            "law",
            score(|i| LAW[i].warm_k - ZERO_C),
            [2.555, 2.046, 3.475, 2.130, 2.741],
        ),
        (
            "perfect",
            score(|i| POINTS[i].steam_c()),
            [3.463, 2.842, 4.442, 3.110, 3.694],
        ),
        (
            "handbook",
            score(|i| one_number(&POINTS[i], handbook)),
            [2.428, 2.219, 3.296, 1.825, 2.511],
        ),
        (
            "fitted",
            score(|i| one_number(&POINTS[i], fitted)),
            [0.910, 0.813, 1.247, 0.687, 0.948],
        ),
    ];
    for (name, found, stated) in &laws {
        println!(
            "verdict {name} {:.3} {:.3} {:.3} {:.3} {:.3}",
            found[0], found[1], found[2], found[3], found[4]
        );
        for (found, stated) in found.iter().zip(stated) {
            assert!((found - stated).abs() < 0.0025, "{name}: {found} {stated}");
        }
    }
    for (name, stated) in VARIANTS.iter().zip([2.624, 2.333, 2.689, 3.229, 2.598]) {
        let found = score(|i| POSTED[i][name])[0];
        println!("verdict {name} {found:.3}");
        assert!((found - stated).abs() < 0.0006, "{name}: {found}");
    }

    // The rule of the bead: level 3 asks for all three, level 2 for the first two.
    let [law, perfect, handbook, fitted] = laws.map(|(_, found, _)| found);
    assert!(law[0] > ALLOWED_K && law[0] < perfect[0] && law[0] > handbook[0]);
    assert!(law[4] > fitted[4]);

    // Too warm everywhere, because the plant passes less heat than the law.
    let mut share = [f64::INFINITY, 0.0_f64];
    for i in judged {
        assert!(LAW[i].warm_k - ZERO_C > POINTS[i].warm_c + 1.0);
        let part = seen(&POINTS[i], POINTS[i].warm_c + ZERO_C) / LAW[i].w_m2_k;
        share = [share[0].min(part), share[1].max(part)];
    }
    println!("verdict plant_over_law {:.2} {:.2}", share[0], share[1]);
    assert!(share[0] > 0.25 && share[1] < 0.67, "{share:?}");
}

#[test]
fn a_condenser_answers_as_physics_asks() {
    let base = POINTS[0].inlet;
    let here = PLANT.run(&base).unwrap();
    let with = |change: &dyn Fn(&mut Condenser, &mut CondenserInlet)| {
        let (mut plant, mut inlet) = (*PLANT, base);
        change(&mut plant, &mut inlet);
        plant.run(&inlet).unwrap()
    };
    let more_water = with(&|_, inlet| inlet.water_kg_s *= 1.5);
    assert!(more_water.warm_k < here.warm_k && more_water.heat_w > here.heat_w);
    assert!(with(&|_, inlet| inlet.steam_k += 5.0).warm_k > here.warm_k);
    assert!(with(&|plant, _| plant.length_m *= 2.0).warm_k > here.warm_k);
    assert!(with(&|plant, _| plant.tube.fouling_m2_k_w *= 10.0).warm_k < here.warm_k);
    assert!(with(&|plant, _| plant.factor = 1.0).warm_k > here.warm_k);
    // An endless tube brings the water to the steam's temperature and no further.
    let endless = with(&|plant, _| plant.length_m = 60.0);
    assert!(endless.warm_k <= base.steam_k && base.steam_k - endless.warm_k < 1e-6);
}

#[test]
fn what_the_laws_do_not_cover_is_refused() {
    let base = POINTS[0].inlet;
    let with = |change: &dyn Fn(&mut Condenser, &mut CondenserInlet)| {
        let (mut plant, mut inlet) = (*PLANT, base);
        change(&mut plant, &mut inlet);
        plant.run(&inlet).unwrap_err()
    };
    for impossible in [
        with(&|_, inlet| inlet.water_kg_s = 0.0),
        with(&|_, inlet| inlet.water_kg_s = f64::NAN),
        with(&|plant, _| plant.tubes_a_pass = 0),
        with(&|plant, _| plant.passes = 0),
        with(&|plant, _| plant.length_m = -1.0),
        with(&|plant, _| plant.factor = 0.0),
        with(&|plant, _| plant.tube.inner_m = plant.tube.outer_m),
        with(&|plant, _| plant.tube.fouling_m2_k_w = -1e-5),
    ] {
        assert_eq!(impossible, CondenserError::InvalidOperation);
        assert_eq!(impossible.refusal_code(), Some(110));
    }
    let warmer = with(&|_, inlet| inlet.cold_k = inlet.steam_k);
    assert!(matches!(warmer, CondenserError::NothingCondenses { .. }));
    assert_eq!(warmer.refusal_code(), Some(106));
    let outside = |error: CondenserError| {
        assert_eq!(error.refusal_code(), Some(106));
        match error {
            CondenserError::Gas(GasError::OutsideDomain { variable, .. }) => variable,
            other => panic!("{other:?}"),
        }
    };
    // Laminar water, water that boils or freezes, and steam above the critical point.
    assert_eq!(
        outside(with(&|_, inlet| inlet.water_kg_s /= 5.0)),
        "reynolds"
    );
    let boils = |_: &mut Condenser, inlet: &mut CondenserInlet| inlet.water_pa = 1_000.0;
    assert_eq!(outside(with(&boils)), "water_pressure_pa");
    assert_eq!(
        outside(with(&|_, inlet| inlet.cold_k = 272.0)),
        "water_temperature_k"
    );
    assert_eq!(
        outside(with(&|_, inlet| inlet.steam_k = 700.0)),
        "temperature_k"
    );
    // The wall must be colder than the steam.
    let steam = Saturation::at_temperature(base.steam_k).unwrap();
    let warm = PLANT.tube.film(&steam, base.steam_k);
    assert!(matches!(
        warm,
        Err(GasError::OutsideDomain {
            variable: "steam_above_wall_k",
            ..
        })
    ));
}
