//! Where the water stands in a boiler's drum: at rest, when the fire, the feed water or the valve moves, and what is refused.
use forl_thermo_bridge::boiling::{Boiling, Flows};
use forl_thermo_bridge::drum::{Drum, Pool, Sizes, Standing};
use forl_thermo_bridge::gas::GasError;

/// An invented boiler of 50 kg/s at 60 bar.
const SIZES: Sizes = Sizes {
    drum_m3: 20.0,
    risers_m3: 20.0,
    downcomers_m3: 8.0,
    surface_m2: 12.0,
    riser_steel_j_k: 40e3 * 500.0,
    drum_steel_j_k: 10e3 * 500.0,
    other_steel_j_k: 50e3 * 500.0,
    round_kg_s2: 200.0,
};
const POOL: Pool = Pool {
    rest_m3: 4.0,
    surge: 0.3,
};
const PASCAL: f64 = 6e6;
const FEED_KG_S: f64 = 50.0;
const FEED_J_KG: f64 = 8e5;

fn at_rest() -> (Drum, Standing, f64) {
    let drum = Drum::new(SIZES, POOL).unwrap();
    let (now, heat_w) = drum.at_rest(PASCAL, FEED_KG_S, FEED_J_KG).unwrap();
    (drum, now, heat_w)
}

/// Fire, feed water and valve beside those at rest.
#[derive(Clone, Copy)]
struct Beside {
    fire: f64,
    feed: f64,
    valve: f64,
}
const STILL: Beside = Beside {
    fire: 1.0,
    feed: 1.0,
    valve: 1.0,
};

fn moved(seconds: f64, steps: usize, beside: Beside) -> Result<Vec<Standing>, GasError> {
    let (drum, mut now, heat_w) = at_rest();
    let flows = |b: &Boiling| Flows {
        heat_w: heat_w * beside.fire,
        feed_kg_s: FEED_KG_S * beside.feed,
        feed_j_kg: FEED_J_KG,
        steam_kg_s: FEED_KG_S * beside.valve * b.water.pressure_pa / PASCAL,
    };
    let mut told = vec![now];
    for _ in 0..steps {
        now = drum.after(&now, seconds, flows)?;
        told.push(now);
    }
    Ok(told)
}

/// By how many meters the weight of the water alone would have moved the level since the start.
fn water_alone(told: &[Standing], step: usize) -> f64 {
    let at = &told[step];
    (at.held.kg - told[0].held.kg) / at.now.water.liquid_kg_m3 / SIZES.surface_m2
}

fn refused<T>(result: Result<T, GasError>) -> &'static str {
    match result {
        Err(GasError::OutsideDomain { variable, .. }) => variable,
        Err(other) => panic!("not refused by name: {other:?}"),
        Ok(_) => panic!("not refused"),
    }
}

#[test]
fn a_boiler_at_rest_keeps_its_level() {
    let told = moved(1.0, 1_800, STILL).unwrap();
    let most = told.iter().map(|at| at.level_m.abs()).fold(0.0, f64::max);
    assert!(most < 1e-6, "{most}");
}

#[test]
fn at_rest_the_tubes_give_off_what_the_fire_makes() {
    let (drum, now, heat_w) = at_rest();
    let (water, inside) = (now.now.water, now.inside);
    // Steam in a kilogram at the head. The share is added up over the height, ten thousand slices.
    let head = heat_w / water.latent_j_kg() / drum.round_kg_s(inside.tubes, &water);
    let slices = 10_000;
    let share = |steam: f64| {
        let (vapor, liquid) = (
            steam / water.vapor_kg_m3,
            (1.0 - steam) / water.liquid_kg_m3,
        );
        vapor / (vapor + liquid)
    };
    let mean = (0..slices)
        .map(|i| share(head * (f64::from(i) + 0.5) / f64::from(slices)))
        .sum::<f64>()
        / f64::from(slices);
    assert!(
        (mean / inside.tubes - 1.0).abs() < 1e-6,
        "{mean} {inside:?}"
    );
}

#[test]
fn more_fire_lifts_the_water_and_less_lets_it_fall_though_none_came_or_went() {
    let [more, less] = [1.1, 0.9].map(|fire| moved(1.0, 60, Beside { fire, ..STILL }).unwrap());
    assert!(more[10].level_m > 0.0, "{}", more[10].level_m);
    assert!(less[10].level_m < 0.0, "{}", less[10].level_m);
    for told in [&more, &less] {
        assert!(water_alone(told, 10).abs() < 0.1 * told[10].level_m.abs());
    }
}

#[test]
fn colder_water_holds_the_level_back() {
    let told = moved(1.0, 60, Beside { feed: 1.1, ..STILL }).unwrap();
    let (level, water) = (told[30].level_m, water_alone(&told, 30));
    assert!(level < 0.8 * water, "{level} {water}");
}

#[test]
fn an_opened_valve_lifts_the_level_at_first_though_water_goes() {
    let wide = Beside {
        valve: 1.1,
        ..STILL
    };
    let told = moved(1.0, 300, wide).unwrap();
    assert!(told[300].now.water.pressure_pa < PASCAL);
    assert!(water_alone(&told, 10) < 0.0);
    assert!(told[10].level_m > 0.0, "{}", told[10].level_m);
    // Then less water, and colder water that takes less room, win.
    assert!(told[300].level_m < told[10].level_m);
}

/// A step by its middle: half of it leaves a quarter of the error.
#[test]
fn shorter_steps_come_nearer_to_one_curve() {
    let more = Beside { fire: 1.1, ..STILL };
    let [rough, middle, fine] =
        [1, 2, 4].map(|n| moved(1.0 / f64::from(n), 300 * n as usize, more).unwrap());
    let apart = |a: &[Standing], many: usize, b: &[Standing]| {
        a.iter()
            .enumerate()
            .map(|(i, at)| (at.level_m - b[many * i].level_m).abs())
            .fold(0.0, f64::max)
    };
    let most = fine.iter().map(|at| at.level_m.abs()).fold(0.0, f64::max);
    let [first, second] = [apart(&rough, 2, &middle), apart(&middle, 2, &fine)];
    assert!(first < 0.01 * most, "{first} of {most}");
    assert!(second < 0.35 * first, "{second} after {first}");
}

/// When the fire goes out the bubbles go, and the level falls by more than the water that leaves.
#[test]
fn without_fire_the_level_falls_faster_than_the_water_goes() {
    let told = moved(1.0, 30, Beside { fire: 0.0, ..STILL }).unwrap();
    let (level, water) = (told[20].level_m, water_alone(&told, 20));
    assert!(level < -0.05 && level < water, "{level} {water}");
}

#[test]
fn what_the_law_cannot_say_it_refuses_by_name() {
    assert_eq!(
        refused(moved(7.0, 10, STILL)),
        "part_of_the_way_back_in_a_step"
    );
    let little = Beside { feed: 0.5, ..STILL };
    assert_eq!(refused(moved(1.0, 1_200, little)), "water_in_the_drum_m3");
    let much = Beside {
        feed: 1.5,
        fire: 1.2,
        valve: 1.2,
    };
    assert_eq!(
        refused(moved(1.0, 1_200, much)),
        "water_and_steam_in_the_drum_m3"
    );
    // At 160 bar water at 25 °C condenses more steam than its own weight, so none would be left under the surface.
    let (drum, _, _) = at_rest();
    assert_eq!(
        refused(drum.at_rest(16e6, FEED_KG_S, 1e5)),
        "steam_under_the_surface_kg"
    );
}

#[test]
fn a_drum_that_cannot_be_is_refused() {
    let sizes = [
        (
            "drum_m3",
            Sizes {
                drum_m3: 0.0,
                ..SIZES
            },
        ),
        (
            "surface_m2",
            Sizes {
                surface_m2: -1.0,
                ..SIZES
            },
        ),
        (
            "round_kg_s2",
            Sizes {
                round_kg_s2: f64::NAN,
                ..SIZES
            },
        ),
        (
            "drum_steel_j_k",
            Sizes {
                drum_steel_j_k: -1.0,
                ..SIZES
            },
        ),
    ];
    for (name, sizes) in sizes {
        assert_eq!(refused(Drum::new(sizes, POOL)), name);
    }
    let pool = Pool {
        rest_m3: 0.0,
        ..POOL
    };
    assert_eq!(refused(Drum::new(SIZES, pool)), "rest_m3");
    let (drum, still, _) = at_rest();
    assert_eq!(
        refused(drum.at_rest(PASCAL, 0.0, FEED_J_KG).map(|_| ())),
        "feed_kg_s"
    );
    let nothing = |_: &Boiling| Flows {
        heat_w: 0.0,
        feed_kg_s: 0.0,
        feed_j_kg: 0.0,
        steam_kg_s: 0.0,
    };
    assert_eq!(refused(drum.after(&still, 0.0, nothing)), "seconds");
}
