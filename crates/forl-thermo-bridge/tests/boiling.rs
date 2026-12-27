//! The vessel in which water boils: its balances, its direction, and what it refuses.
use forl_thermo_bridge::boiling::{Boiling, Flows, Held, Vessel};
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::water::Saturation;

/// An invented boiler: 50 m³ and 100 t of steel at 60 bar, 25 t of water, 50 kg/s of steam.
const VOLUME_M3: f64 = 50.0;
const STEEL_J_K: f64 = 100e3 * 500.0;
const PASCAL: f64 = 6e6;
const WATER_KG: f64 = 25e3;
const STEAM_KG_S: f64 = 50.0;
const FEED_J_KG: f64 = 1e6;

fn boiler() -> Vessel {
    Vessel::new(VOLUME_M3, STEEL_J_K).unwrap()
}

/// At rest: as much feed water as steam, and the heat that turns one into the other.
fn at_rest() -> Flows {
    let water = Saturation::at_pressure(PASCAL).unwrap();
    Flows {
        heat_w: STEAM_KG_S * (water.vapor_j_kg - FEED_J_KG),
        feed_kg_s: STEAM_KG_S,
        feed_j_kg: FEED_J_KG,
        steam_kg_s: STEAM_KG_S,
    }
}

/// The vessel after so many steps with flows that may follow the pressure.
fn run(
    vessel: &Vessel,
    seconds: f64,
    steps: usize,
    flows: impl Fn(&Boiling) -> Flows,
) -> (Held, Boiling) {
    let (mut held, mut now) = vessel.filled(PASCAL, WATER_KG).unwrap();
    for _ in 0..steps {
        let moved = vessel.after(held, &now, seconds, &flows).unwrap();
        (held, now) = (moved.held, moved.end);
    }
    (held, now)
}

/// Steam behind a valve that stands still.
fn behind_a_valve(flows: Flows, now: &Boiling) -> Flows {
    Flows {
        steam_kg_s: flows.steam_kg_s * now.water.pressure_pa / PASCAL,
        ..flows
    }
}

#[test]
fn a_boiler_at_rest_stays_at_rest() {
    let flows = at_rest();
    let (_, end) = run(&boiler(), 10.0, 360, |now| behind_a_valve(flows, now));
    assert!(
        (end.water.pressure_pa / PASCAL - 1.0).abs() < 1e-9,
        "{end:?}"
    );
}

#[test]
fn what_is_held_is_what_came_less_what_went() {
    let vessel = boiler();
    let more = Flows {
        heat_w: 1.1 * at_rest().heat_w,
        ..at_rest()
    };
    let (mut held, mut now) = vessel.filled(PASCAL, WATER_KG).unwrap();
    let first = held;
    let (mut kg, mut joules) = (0.0, 0.0);
    for _ in 0..60 {
        let moved = vessel
            .after(held, &now, 5.0, |b| behind_a_valve(more, b))
            .unwrap();
        let flows = behind_a_valve(more, &moved.middle);
        kg += 5.0 * (flows.feed_kg_s - flows.steam_kg_s);
        joules += 5.0
            * (flows.heat_w + flows.feed_kg_s * flows.feed_j_kg
                - flows.steam_kg_s * moved.middle.water.vapor_j_kg);
        (held, now) = (moved.held, moved.end);
    }
    assert!((held.kg - first.kg - kg).abs() < 1e-12 * first.kg);
    assert!((held.joules - first.joules - joules).abs() < 1e-12 * first.joules);
    // The state holds what the books say: water, steam and steel added up again here.
    let w = now.water;
    let steam_m3 = VOLUME_M3 - now.water_m3;
    let mass = w.liquid_kg_m3 * now.water_m3 + w.vapor_kg_m3 * steam_m3;
    let heat = w.liquid_kg_m3 * now.water_m3 * w.liquid_j_kg
        + w.vapor_kg_m3 * steam_m3 * w.vapor_j_kg
        - w.pressure_pa * VOLUME_M3
        + STEEL_J_K * (w.temperature_k - 273.16);
    assert!((mass / held.kg - 1.0).abs() < 1e-12, "{mass} {held:?}");
    assert!((heat / held.joules - 1.0).abs() < 1e-11, "{heat} {held:?}");
}

#[test]
fn fire_raises_the_pressure_and_steam_and_cold_water_lower_it() {
    let vessel = boiler();
    let after = |flows: Flows| run(&vessel, 5.0, 60, |_| flows).1.water.pressure_pa;
    let rest = at_rest();
    let fire = Flows {
        heat_w: 1.1 * rest.heat_w,
        ..rest
    };
    let steam = Flows {
        steam_kg_s: 1.1 * rest.steam_kg_s,
        ..rest
    };
    let feed = Flows {
        feed_kg_s: 1.1 * rest.feed_kg_s,
        ..rest
    };
    assert!(after(fire) > PASCAL && after(steam) < PASCAL && after(feed) < PASCAL);
    // Water that comes in already boiling takes no heat, and the little it squeezes the steam raises the pressure.
    let boiling = Flows {
        feed_kg_s: rest.feed_kg_s + 5.0,
        heat_w: rest.heat_w
            - 5.0 * (FEED_J_KG - Saturation::at_pressure(PASCAL).unwrap().liquid_j_kg),
        ..rest
    };
    assert!(after(boiling) > PASCAL);
}

/// Nothing comes in and nothing leaves but heat.
fn heated(vessel: &Vessel, joules: f64) -> Boiling {
    let (held, now) = vessel.filled(PASCAL, WATER_KG).unwrap();
    let flows = Flows {
        heat_w: joules / 10.0,
        feed_kg_s: 0.0,
        feed_j_kg: 0.0,
        steam_kg_s: 0.0,
    };
    vessel.after(held, &now, 10.0, |_| flows).unwrap().end
}

#[test]
fn steel_takes_its_own_heat_and_no_more() {
    let before = Saturation::at_pressure(PASCAL).unwrap().temperature_k;
    let bare = Vessel::new(VOLUME_M3, 0.0).unwrap();
    let (with, without) = (heated(&boiler(), 4e8), heated(&bare, 4e8));
    let rise = with.water.temperature_k - before;
    assert!(rise > 0.0 && without.water.temperature_k - before > rise);
    // Less the heat that went into the steel, the bare vessel gets just as hot.
    let same = heated(&bare, 4e8 - STEEL_J_K * rise);
    let gap = same.water.temperature_k - with.water.temperature_k;
    assert!(gap.abs() < 1e-8, "{gap} K of {rise}");
}

#[test]
fn half_the_step_gives_the_same_pressure() {
    let flows = Flows {
        heat_w: 1.1 * at_rest().heat_w,
        ..at_rest()
    };
    let end = |seconds: f64, steps| {
        run(&boiler(), seconds, steps, |now| behind_a_valve(flows, now))
            .1
            .water
            .pressure_pa
    };
    let (whole, half, quarter) = (end(10.0, 60), end(5.0, 120), end(2.5, 240));
    assert!((half / whole - 1.0).abs() < 1e-5, "{whole} {half}");
    // The method is of second order: half the step, a quarter of the error.
    let ratio = (whole - half) / (half - quarter);
    assert!((3.0..5.0).contains(&ratio), "{ratio}");
}

/// Whether a refusal names this quantity.
fn names<T: std::fmt::Debug>(result: Result<T, GasError>, asked: &str) {
    match result {
        Err(GasError::OutsideDomain { variable, .. }) => assert_eq!(variable, asked),
        other => panic!("{asked}: {other:?}"),
    }
}

#[test]
fn what_cannot_be_is_refused_by_name() {
    let vessel = boiler();
    let (held, now) = vessel.filled(PASCAL, WATER_KG).unwrap();
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        names(Vessel::new(bad, STEEL_J_K), "volume_m3");
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        names(Vessel::new(VOLUME_M3, bad), "steel_j_k");
        names(vessel.after(held, &now, bad, |_| at_rest()), "seconds");
        let flows = |f: Flows| move |_: &Boiling| f;
        let feed = Flows {
            feed_kg_s: bad,
            ..at_rest()
        };
        let steam = Flows {
            steam_kg_s: bad,
            ..at_rest()
        };
        names(vessel.after(held, &now, 1.0, flows(feed)), "feed_kg_s");
        names(vessel.after(held, &now, 1.0, flows(steam)), "steam_kg_s");
    }
    for bad in [f64::NAN, f64::INFINITY] {
        let heat = Flows {
            heat_w: bad,
            ..at_rest()
        };
        let warm = Flows {
            feed_j_kg: bad,
            ..at_rest()
        };
        names(vessel.after(held, &now, 1.0, |_| heat), "heat_w");
        names(vessel.after(held, &now, 1.0, |_| warm), "feed_j_kg");
        let stored = Held {
            joules: bad,
            ..held
        };
        names(vessel.stands(stored, now.water.temperature_k), "joules");
    }
    // Too much water for the vessel, and a pressure beyond the critical one.
    names(vessel.filled(PASCAL, 60e3), "water_m3");
    names(vessel.filled(23e6, WATER_KG), "pressure_pa");
    // Eight times the steam for 20 s: too long a step.
    let blown = Flows {
        steam_kg_s: 400.0,
        ..at_rest()
    };
    names(
        vessel.after(held, &now, 20.0, |_| blown),
        "pressure_change_in_half_a_step",
    );
}

#[test]
fn a_boiler_that_runs_dry_or_full_says_so() {
    let vessel = boiler();
    let until_refused = |flows: Flows| {
        let (mut held, mut now) = vessel.filled(PASCAL, WATER_KG).unwrap();
        for _ in 0..10_000 {
            match vessel.after(held, &now, 1.0, |b| behind_a_valve(flows, b)) {
                Ok(moved) => (held, now) = (moved.held, moved.end),
                Err(refusal) => return Err(refusal),
            }
        }
        Ok(now)
    };
    let dry = Flows {
        feed_kg_s: 0.0,
        ..at_rest()
    };
    names(until_refused(dry), "water_m3");
    // Boiling water comes in and none leaves.
    let full = Flows {
        heat_w: 0.0,
        feed_j_kg: Saturation::at_pressure(PASCAL).unwrap().liquid_j_kg,
        steam_kg_s: 0.0,
        ..at_rest()
    };
    assert!(until_refused(full).is_err());
}
