//! The condenser of Qinshan's third plant, foretold before its tests were read (RC-33.82): sea water in titanium tubes, a design and two tests (Zhao and
//! others, Energy and Power Engineering 2013). It judges the law that also stands behind the refinery's own turbine (`crates/forl-archetype/src/site/condensing.rs`).
//!
//! FORL gets the tubes, the heat, both temperatures and the speed of the water, and as much area as the design's own coefficient asks for. It passes 5.7 and
//! 15.4 in 100 too much: 11.6 as a root mean square, where 15 were allowed. The steam's pressure is 0.205 kPa too low, where 0.2 were allowed, and the
//! design's own coefficient, corrected with the paper's equations for speed and temperature, does better (0.136).
//!
//! Beside it, judging nothing, stand seven December days of a coal plant in Indonesia. Its steam is about 7 K warmer than FORL's.
//!
//! The stamped forecast is `tests/fixtures/plant/condensing_forecast.tsv`, made by the second calculation. Here FORL's library has to give the same. Lines that
//! begin with `number`, `verdict` or `told` go into the log of `scripts/e2e/rc_33_condensing.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::condenser::{Condenser, IN_SERVICE};
use forl_flowsheet::network::det;
use forl_flowsheet::network::tube::{LiquidWater, Tube};
use forl_flowsheet::network::water::Saturation;
use plant::plant;
use std::f64::consts::PI;

const FORECAST: &str = include_str!("../../../tests/fixtures/plant/condensing_forecast.tsv");
const ZERO_C: f64 = 273.15;
const STATES: [&str; 3] = ["design", "first", "second"];

fn forecast(place: &str, quantity: &str) -> f64 {
    let row = FORECAST
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|cells| cells[0] == place && cells[1] == quantity);
    row.unwrap_or_else(|| panic!("{place} {quantity}"))[2]
        .parse()
        .unwrap()
}

/// Neither paper prints the water's pressure, so the Polish unit's stands in.
fn water(kelvin: f64) -> LiquidWater {
    LiquidWater::at(kelvin, water_pa()).unwrap()
}

fn water_pa() -> f64 {
    plant("condenser/poland-200", "water_pressure") * 1e5
}

fn pressure_kpa(steam_k: f64) -> f64 {
    Saturation::at_temperature(steam_k).unwrap().pressure_pa / 1e3
}

/// What passes the heat: W/(m²·K) of outer surface for the logarithmic mean difference.
fn coefficient(heat_w: f64, steam_k: f64, [cold_k, warm_k]: [f64; 2], surface_m2: f64) -> f64 {
    let share = det::ln((steam_k - cold_k) / (steam_k - warm_k));
    heat_w * share / (warm_k - cold_k) / surface_m2
}

/// The steam's temperature at which this coefficient passes the heat.
fn steam_k(w_m2_k: f64, heat_w: f64, [cold_k, warm_k]: [f64; 2], surface_m2: f64) -> f64 {
    let share = det::exp(w_m2_k * surface_m2 * (warm_k - cold_k) / heat_w);
    (warm_k * share - cold_k) / (share - 1.0)
}

fn titanium(outer_m: f64, wall_m: f64) -> Tube {
    Tube {
        outer_m,
        inner_m: outer_m - 2.0 * wall_m,
        metal_w_m_k: plant("condenser/titanium-grade-2", "conductivity"),
        fouling_m2_k_w: 0.0,
    }
}

/// How warm FORL's steam has to be, for pure water that takes the heat between the two temperatures.
fn under(condenser: &Condenser, heat_w: f64, [cold_k, warm_k]: [f64; 2]) -> f64 {
    let water_kg_s = heat_w / (water(warm_k).j_kg - water(cold_k).j_kg);
    let leaves = condenser.under(cold_k, water_kg_s, water_pa(), |_| heat_w);
    leaves.unwrap().steam_k
}

/// One state of Qinshan's condenser.
struct State {
    heat_w: f64,
    ends_k: [f64; 2],
    speed_m_s: f64,
    printed: [f64; 2],
}

fn state(name: &str) -> State {
    let own = |quantity: &str| plant(&format!("condenser/qinshan-{name}"), quantity);
    State {
        heat_w: 1e3 * own("heat"),
        ends_k: ["inlet", "outlet"].map(|end| own(end) + ZERO_C),
        speed_m_s: own("speed"),
        printed: ["coefficient", "pressure"].map(own),
    }
}

/// The steam's temperature at the design's pressure.
fn boils(kpa: f64) -> f64 {
    Saturation::at_pressure(kpa * 1e3).unwrap().temperature_k
}

fn surface_m2() -> f64 {
    let design = state("design");
    let steam_k = boils(design.printed[1]);
    // The area goes as the coefficient that a single square metre would need.
    coefficient(design.heat_w, steam_k, design.ends_k, 1.0) / design.printed[0]
}

/// FORL's steam and coefficient. As many tubes stand side by side as carry the water at the printed speed, and together they are as large as the design.
fn foretold(state: &State, surface_m2: f64) -> [f64; 2] {
    let own = |quantity: &str| plant("condenser/qinshan-design", quantity) / 1e3;
    let tube = titanium(own("outer_diameter"), own("wall"));
    let [cold, warm] = state.ends_k.map(water);
    let m3_s = state.heat_w / (warm.j_kg - cold.j_kg) / cold.kg_m3;
    let tubes = m3_s / (state.speed_m_s * PI / 4.0 * tube.inner_m * tube.inner_m);
    let condenser = Condenser {
        tube,
        tubes_a_pass: tubes.round() as u32,
        passes: 1,
        length_m: surface_m2 / (PI * tube.outer_m * tubes.round()),
        factor: IN_SERVICE,
    };
    let steam_k = under(&condenser, state.heat_w, state.ends_k);
    let w_m2_k = coefficient(state.heat_w, steam_k, state.ends_k, surface_m2);
    [w_m2_k, pressure_kpa(steam_k)]
}

fn mean_square(misses: [f64; 2]) -> f64 {
    ((misses[0] * misses[0] + misses[1] * misses[1]) / 2.0).sqrt()
}

/// What the paper's equations for the standard of the Heat Exchange Institute say of speed, inlet and wall. The design's coefficient is measured against it.
fn standard(name: &str) -> f64 {
    let of = |law: &str, x: f64| {
        let [a, b, c] =
            ["a", "b", "c"].map(|k| plant("condenser/qinshan-equations", &format!("{law}_{k}")));
        // The table prints no signs: of the last two terms one is taken away.
        if law == "wall" {
            a - b * x + c * x * x
        } else {
            a + b * x - c * x * x
        }
    };
    let own = |quantity: &str| plant(&format!("condenser/qinshan-{name}"), quantity);
    of("speed", own("speed"))
        * of("inlet", own("inlet"))
        * of("wall", plant("condenser/qinshan-design", "wall"))
}

#[test]
fn qinshan_is_judged_as_it_was_foretold() {
    let area = surface_m2();
    assert!((area / forecast("design", "area") - 1.0).abs() < 1e-4);
    let mut widest = [0.0_f64; 2];
    let mut missed = [[0.0; 2]; 2];
    for (i, name) in STATES.into_iter().enumerate() {
        let state = state(name);
        let own = foretold(&state, area);
        for (k, quantity) in ["coefficient", "pressure"].into_iter().enumerate() {
            let there = forecast(&format!("{name}/forl"), quantity);
            widest[k] = widest[k].max((own[k] / there - 1.0).abs());
        }
        assert!(own.iter().all(|x| x.is_finite()), "{name}");
        println!(
            "\nnumber qinshan {name}: {:.1} W/(m2 K) and {:.4} kPa, printed {} and {}",
            own[0], own[1], state.printed[0], state.printed[1]
        );
        if i > 0 {
            missed[0][i - 1] = own[0] / state.printed[0] - 1.0;
            missed[1][i - 1] = own[1] - state.printed[1];
        }
    }
    println!(
        "number library against the stamped forecast: coefficient {:.1e}, pressure {:.1e}",
        widest[0], widest[1]
    );
    assert!(widest[0] < 2e-3 && widest[1] < 2e-3, "{widest:?}");

    // Both rivals begin at the design's coefficient.
    let rival = |follows: bool| {
        ["first", "second"].map(|name| {
            let own = state(name);
            let share = if follows {
                standard(name) / standard("design")
            } else {
                1.0
            };
            let w_m2_k = state("design").printed[0] * share;
            pressure_kpa(steam_k(w_m2_k, own.heat_w, own.ends_k, area)) - own.printed[1]
        })
    };
    let [by_coefficient, by_pressure] = missed.map(mean_square);
    let [kept, informed] = [false, true].map(|follows| mean_square(rival(follows)));
    let word = |good: bool| if good { "holds" } else { "FAILS" };
    println!(
        "verdict 1 coefficient {:.2} in 100, 15 allowed: {}\nverdict 2 pressure {by_pressure:.4} kPa, 0.2 allowed: {}\nverdict 3 against {kept:.4} and {informed:.4} kPa: {}",
        100.0 * by_coefficient,
        word(by_coefficient <= 0.15),
        word(by_pressure <= 0.2),
        word(by_pressure < kept.min(informed))
    );
    // What came out, pinned. FORL lies too high in both tests, and an informed guess beats it.
    assert!((100.0 * by_coefficient - 11.62).abs() < 0.05 && by_coefficient <= 0.15);
    assert!((by_pressure - 0.2053).abs() < 1e-3 && by_pressure > 0.2);
    assert!((kept - 0.1995).abs() < 1e-3 && (informed - 0.1360).abs() < 1e-3);
    assert!(missed[0].iter().all(|miss| *miss > 0.0) && missed[1].iter().all(|miss| *miss < 0.0));
}

/// The heat over the flow of sea water has to fit its rise, or two meters stand against each other.
#[test]
fn the_two_meters_of_qinshan_agree() {
    let salt = |quantity: &str| plant("condenser/humboldt", quantity);
    let foot = 0.3048;
    let pound = 0.453_592_37;
    let j_m3_k = salt("salt_water_density") * pound / (foot * foot * foot)
        * salt("salt_water_heat")
        * 4_186.8;
    for name in STATES {
        let own = state(name);
        let flow = plant(&format!("condenser/qinshan-{name}"), "sea_water");
        let share = own.heat_w / (flow * j_m3_k * (own.ends_k[1] - own.ends_k[0]));
        println!("\nnumber meters {name} {share:.4}");
        assert!((share - 1.0).abs() < 0.05, "{name} {share}");
    }
}

/// Unit 8 judges nothing. Its steam is far warmer than FORL's, with a pressure above its design's in water that is colder than the design's.
#[test]
fn a_coal_plant_in_december_runs_far_warmer_than_foretold() {
    let own = |quantity: &str| plant("condenser/indonesia-8", quantity);
    let wall = 0.5e-3;
    let inlet = water(own("inlet") + ZERO_C);
    let m3_s = own("water_flow") / 3.6 / inlet.kg_m3;
    let passes = 2.0;
    // Area, length, flow and speed leave one width: the root of d² = c (d + 2 walls).
    let c = 4.0 * passes * m3_s * own("length") / (own("speed") * own("surface"));
    let inner = (c + (c * c + 8.0 * wall * c).sqrt()) / 2.0;
    let tubes = m3_s / (own("speed") * PI / 4.0 * inner * inner);
    let condenser = Condenser {
        tube: titanium(inner + 2.0 * wall, wall),
        tubes_a_pass: tubes.round() as u32,
        passes: passes as u32,
        length_m: own("length"),
        factor: IN_SERVICE,
    };
    let mut above = Vec::new();
    for day in (1..=28).step_by(4) {
        let case = format!("condenser/indonesia-8-day-{day}");
        let ends_k = ["inlet", "outlet"].map(|end| plant(&case, end) + ZERO_C);
        let steam_k = under(&condenser, 1e6 * plant(&case, "heat"), ends_k);
        let there = forecast(&format!("unit8/{day}"), "steam_temperature");
        assert!((steam_k - there).abs() < 0.01, "{day}: {steam_k} {there}");
        above.push(plant(&case, "steam_temperature") + ZERO_C - steam_k);
    }
    let mean = above.iter().sum::<f64>() / above.len() as f64;
    println!(
        "\ntold unit 8: tubes {:.2} mm wide, its steam {mean:.2} K above FORL's on {} days, {above:.2?}",
        1e3 * condenser.tube.outer_m,
        above.len()
    );
    assert!(above.iter().all(|gap| *gap > 4.0));
}
