//! A boiler behind a gas turbine, held against two flow sheets that were foretold before they were read. The forecasts fail (RC-33.41).
//!
//! The refinery of San Martino di Trecate prints its turbine and the boiler behind it in two states: the greatest power, reached in frost, and the
//! power of winter operation (technical report of 2012, page 85). The rule stood on the bead at 22:15:57 UTC on 2026-12-23. The winter's steam
//! was foretold at 22:17:59 and read at 22:18:04. The frost's chimney was foretold at 22:19:12 and read at 22:19:20, its steam foretold after that.
//!
//! The first law gives 17.8% more steam in the winter than the sheet, where 5% was allowed. The pinch that would fit is 71.7 K, more than the 60 K that
//! the rule allows, so that the boiler law refuses. In the frost the first law gives 25.4% too much. The sheets' water and gas add up, and their fuel has
//! the heat that they print. But 8 of 141 MW and 12 of 153 MW have no place on them.
//!
//! The posted forecast was calculated by `scripts/plant/exhaust_boiler_reference.py` with FORL's gas records. Lines that begin with `number` or
//! `verdict` go into the log of `scripts/e2e/rc_33_exhaust_boiler.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::exhaust_boiler::{
    BoilerError, ExhaustBoiler, Fired, GENERATOR, LOST_BY_BOTH, LOST_BY_TURBINE, PINCH_K, Stream,
    Water, exhaust, from_chimney,
};
use forl_flowsheet::network::expansion::HotGas;
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::water::{Saturation, steam_j_kg};
use plant::plant;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
const ATMOSPHERE: f64 = 101_325.0;
const HOUR_T: f64 = 3.6;
/// The largest misses that the rule allows: steam by the first law, steam and chimney by the boiler law.
const ALLOWED: [f64; 3] = [0.05, 0.03, 5.0];

static HOT: LazyLock<HotGas> = LazyLock::new(|| HotGas::new(&GasData::gri30().unwrap()).unwrap());

/// One state of the sheet.
struct Sheet {
    case: &'static str,
    fired: Fired,
    water: Water,
    /// Steam for the burner, kg/s. It leaves the boiler with the rest.
    drawn: f64,
}

impl Sheet {
    fn new(state: &str) -> Self {
        let case: &'static str = match state {
            "winter" => "cogeneration/trecate-winter",
            _ => "cogeneration/trecate-frost",
        };
        let read = |name| plant(case, name);
        let barg = |name| read(name) * 1e5 + ATMOSPHERE;
        let kcal =
            read("fuel_gas") * read("fuel_gas_lhv") + read("kerosene") * read("kerosene_lhv");
        let fuel_w = kcal / HOUR_T * 4_186.8;
        let drawn = read("nox_steam") / HOUR_T;
        let nox_k = read("nox_steam_temperature") + ZERO_C;
        let fired = Fired {
            air_kg_s: read("air") / HOUR_T,
            air_water: 0.0,
            air_k: read("air_temperature") + ZERO_C,
            fuel_w,
            fuel_kg_s: (read("fuel_gas") + read("kerosene")) / HOUR_T,
            injected_kg_s: drawn,
            injected_j_kg: steam_j_kg(nox_k, barg("nox_steam_pressure")).unwrap(),
            shaft_w: read("electricity_net") * 1e6 / GENERATOR,
            lost_w: LOST_BY_TURBINE * fuel_w,
        };
        let water = Water {
            feed_k: read("feed_water_temperature") + ZERO_C,
            drum_pa: barg("blowdown_pressure"),
            steam_pa: barg("steam_pressure"),
            steam_k: read("steam_temperature") + ZERO_C,
            blowdown_kg_s: read("blowdown") / HOUR_T,
            lost_w: (LOST_BY_BOTH - LOST_BY_TURBINE) * fuel_w,
        };
        Self {
            case,
            fired,
            water,
            drawn,
        }
    }

    fn exhaust(&self) -> Stream {
        exhaust(&HOT, &self.fired).unwrap()
    }

    /// Net steam in t/h if the gas leaves with the printed temperature.
    fn first_law(&self) -> f64 {
        let chimney = plant(self.case, "chimney_temperature") + ZERO_C;
        let all = from_chimney(&HOT, &self.exhaust(), chimney, &self.water).unwrap();
        (all - self.drawn) * HOUR_T
    }

    /// The pinch that gives the printed net steam, found from where the gas would have to be, and the chimney behind it, °C.
    fn pinch(&self) -> (f64, f64) {
        let from = self.exhaust();
        let steam = plant(self.case, "steam_net") / HOUR_T + self.drawn;
        let boiling = Saturation::at_pressure(self.water.drum_pa).unwrap();
        let feed = Saturation::at_temperature(self.water.feed_k).unwrap();
        let leaves = steam_j_kg(self.water.steam_k, self.water.steam_pa).unwrap();
        let comes = HOT.enthalpy(&from.mol_s, from.kelvin).unwrap() - self.water.lost_w;
        let begins = comes - steam * (leaves - boiling.liquid_j_kg);
        let warmed = (steam + self.water.blowdown_kg_s) * (boiling.liquid_j_kg - feed.liquid_j_kg);
        let pinch = HOT.temperature(&from.mol_s, begins).unwrap() - boiling.temperature_k;
        let chimney = HOT.temperature(&from.mol_s, begins - warmed).unwrap();
        (pinch, chimney - ZERO_C)
    }

    fn gas_t_h(&self) -> f64 {
        (self.fired.air_kg_s + self.fired.fuel_kg_s + self.fired.injected_kg_s) * HOUR_T
    }
}

/// What was posted: step, state, who, quantity, number.
fn posted(step: &str, state: &str, who: &str, quantity: &str) -> f64 {
    let text = include_str!("../../../tests/fixtures/plant/exhaust_boiler_forecast.tsv");
    let key = [step, state, who, quantity];
    let found: Vec<&str> = text
        .lines()
        .filter(|line| line.split('\t').take(4).eq(key))
        .collect();
    assert_eq!(found.len(), 1, "{key:?}");
    found[0].split('\t').nth(4).unwrap().parse().unwrap()
}

fn same(step: &str, state: &str, who: &str, quantity: &str, forl: f64) -> f64 {
    let before = posted(step, state, who, quantity);
    println!("number {step}/{state}/{who} {quantity} {before:.4} {forl:.4}");
    assert!(
        (forl / before - 1.0).abs() < 1e-4,
        "{state} {who} {quantity}: {forl} and {before}"
    );
    (forl / before - 1.0).abs() * 100.0
}

#[test]
fn forl_gives_the_posted_forecasts() {
    let [winter, frost] = ["winter", "frost"].map(Sheet::new);
    let (pinch, chimney) = winter.pinch();
    let copy = plant(winter.case, "steam_net") * frost.fired.fuel_w / winter.fired.fuel_w;
    let hot = |sheet: &Sheet| sheet.exhaust().kelvin - ZERO_C;
    let apart = [
        same("1", "winter", "first_law", "steam_net", winter.first_law()),
        same("1", "winter", "beside", "gas_to_chimney", winter.gas_t_h()),
        same("1", "winter", "beside", "exhaust", hot(&winter)),
        same("2", "winter", "fitted", "pinch", pinch),
        same("2", "winter", "beside", "chimney_temperature", chimney),
        same("2", "frost", "copy", "steam_net", copy),
        same("2", "frost", "beside", "gas_to_chimney", frost.gas_t_h()),
        same("2", "frost", "beside", "exhaust", hot(&frost)),
        same("3", "frost", "first_law", "steam_net", frost.first_law()),
    ];
    let most = apart.into_iter().fold(0.0, f64::max);
    println!("verdict most_apart_percent {most:.4}");
}

/// The rule of the bead, step by step. None of the three steps holds.
#[test]
fn the_forecasts_fail() {
    let [winter, frost] = ["winter", "frost"].map(Sheet::new);
    let steam = |sheet: &Sheet| plant(sheet.case, "steam_net");
    let first = 100.0 * (posted("1", "winter", "first_law", "steam_net") / steam(&winter) - 1.0);
    let third = 100.0 * (posted("3", "frost", "first_law", "steam_net") / steam(&frost) - 1.0);
    let copied = posted("2", "frost", "copy", "steam_net");
    let copy = 100.0 * (copied / steam(&frost) - 1.0);
    let copy_k = posted("2", "frost", "copy", "chimney_temperature")
        - plant(frost.case, "chimney_temperature");
    let (pinch, _) = winter.pinch();
    let held = [
        first.abs() <= 100.0 * ALLOWED[0],
        (PINCH_K[0]..=PINCH_K[1]).contains(&pinch),
        third.abs() <= 100.0 * ALLOWED[0],
    ];
    println!("verdict step1_steam_miss_percent {first:.2}");
    println!("verdict step2_pinch_k {pinch:.2}");
    println!("verdict step2_copy_steam_miss_percent {copy:.2}");
    println!("verdict step2_copy_chimney_miss_k {copy_k:.2}");
    println!("verdict step3_steam_miss_percent {third:.2}");
    println!("verdict steps_held {}", held.iter().filter(|h| **h).count());
    assert_eq!(held, [false; 3]);
    assert!((first - 17.83).abs() < 0.01 && (third - 25.40).abs() < 0.01);
    // The copy, too, would have missed what was allowed for the steam, but not the chimney.
    assert!(copy.abs() > 100.0 * ALLOWED[1] && copy_k.abs() <= ALLOWED[2]);
}

/// Water and fuel of the sheets add up, but part of the fuel's heat has no place on them.
#[test]
fn heat_without_a_place() {
    for (state, share) in [("winter", 5.75), ("frost", 7.70)] {
        let sheet = Sheet::new(state);
        let printed = |name| plant(sheet.case, name);
        let water = printed("feed_water")
            - printed("steam_net")
            - printed("nox_steam")
            - printed("blowdown");
        assert!(water.abs() < 0.05, "{state}: {water} t/h of water");
        assert!((sheet.fired.fuel_w / 1e6 - printed("heat_total")).abs() < 0.5);
        assert!((sheet.gas_t_h() - printed("gas_to_chimney")).abs() < 0.15);
        let lacks = (sheet.first_law() - printed("steam_net")) / HOUR_T;
        let feed = Saturation::at_temperature(sheet.water.feed_k).unwrap();
        let takes = steam_j_kg(sheet.water.steam_k, sheet.water.steam_pa).unwrap();
        let left = lacks * (takes - feed.liquid_j_kg);
        let percent = 100.0 * left / sheet.fired.fuel_w;
        println!("verdict {state}_without_place_mw {:.2}", left / 1e6);
        println!("verdict {state}_without_place_percent {percent:.2}");
        assert!((percent - share).abs() < 0.01, "{state}: {percent}");
    }
}

/// The refinery's study of the air prints the same chimney by its diameter, speed and temperature. It agrees with the sheets, so the heat that has no
/// place is not in hotter or more gas. The two may come from one drawing.
#[test]
fn another_study_prints_the_same_chimney() {
    let read = |name| plant("cogeneration/trecate-chimney", name);
    let winter = Sheet::new("winter");
    let area = std::f64::consts::FRAC_PI_4 * read("diameter").powi(2);
    let mol_s = ATMOSPHERE * area * read("speed") / (8.314_462_618 * read("temperature"));
    let kg_mol = winter.gas_t_h() / HOUR_T / winter.exhaust().mol_s.iter().sum::<f64>();
    let gas = mol_s * kg_mol * HOUR_T;
    println!("verdict other_study_gas_t_h {gas:.2}");
    let hotter = read("temperature") - ZERO_C - plant(winter.case, "chimney_temperature");
    assert!((gas / winter.gas_t_h() - 1.0).abs() < 0.01, "{gas}");
    assert!((hotter - 4.85).abs() < 0.01, "{hotter}");
}

/// Turbine and boiler together: what comes in goes out, whichever way it is counted.
#[test]
fn heat_and_mass_come_out_again() {
    let sheet = Sheet::new("winter");
    let from = sheet.exhaust();
    // Nitrogen, oxygen, argon, carbon dioxide and water, kg/mol (NASA CEA).
    let weights = [
        28.013_4e-3,
        31.998_8e-3,
        39.948e-3,
        44.009_5e-3,
        18.015_28e-3,
    ];
    let kg: f64 = from.mol_s.iter().zip(weights).map(|(n, w)| n * w).sum();
    assert!((kg * HOUR_T / sheet.gas_t_h() - 1.0).abs() < 1e-6, "{kg}");
    for pinch_k in [PINCH_K[0], 15.0, PINCH_K[1]] {
        let boiler = ExhaustBoiler { gas: *HOT, pinch_k };
        let out = boiler.run(&from, &sheet.water).unwrap();
        let given = HOT.enthalpy(&from.mol_s, from.kelvin).unwrap()
            - HOT.enthalpy(&from.mol_s, out.chimney_k).unwrap()
            - sheet.water.lost_w;
        assert!((given / out.heat_w - 1.0).abs() < 1e-9);
        // The first law with that chimney gives the same steam.
        let all = from_chimney(&HOT, &from, out.chimney_k, &sheet.water).unwrap();
        assert!((all / out.steam_kg_s - 1.0).abs() < 1e-9);
        // And the gas is just as much hotter than the boiling water where the boiling begins as was asked for.
        let boiling = Saturation::at_pressure(sheet.water.drum_pa).unwrap();
        assert_eq!(out.boils_k, boiling.temperature_k);
        let leaves = steam_j_kg(sheet.water.steam_k, sheet.water.steam_pa).unwrap();
        let begins = HOT.enthalpy(&from.mol_s, from.kelvin).unwrap()
            - sheet.water.lost_w
            - out.steam_kg_s * (leaves - boiling.liquid_j_kg);
        let hotter = HOT.temperature(&from.mol_s, begins).unwrap() - out.boils_k;
        assert!((hotter - pinch_k).abs() < 1e-6, "{hotter}");
    }
}

/// A tighter boiler makes more steam and leaves a colder chimney, and so does a turbine with a hotter exhaust.
#[test]
fn it_moves_the_right_way() {
    let sheet = Sheet::new("winter");
    let from = sheet.exhaust();
    let run = |pinch_k, from: &Stream| {
        let boiler = ExhaustBoiler { gas: *HOT, pinch_k };
        boiler.run(from, &sheet.water).unwrap()
    };
    let [tight, wide] = [10.0, 30.0].map(|pinch| run(pinch, &from));
    assert!(tight.steam_kg_s > wide.steam_kg_s && tight.chimney_k < wide.chimney_k);
    let hotter = run(
        10.0,
        &Stream {
            kelvin: from.kelvin + 20.0,
            ..from
        },
    );
    assert!(hotter.steam_kg_s > tight.steam_kg_s && hotter.chimney_k < tight.chimney_k);
}

#[test]
fn it_refuses() {
    let sheet = Sheet::new("winter");
    let (from, water) = (sheet.exhaust(), sheet.water);
    let run = |pinch_k, from: &Stream, water: &Water| {
        let boiler = ExhaustBoiler { gas: *HOT, pinch_k };
        boiler.run(from, water).unwrap_err()
    };
    let (pinch, _) = sheet.pinch();
    let refused = run(pinch, &from, &water);
    assert!(
        matches!(
            &refused,
            BoilerError::Gas(GasError::OutsideDomain {
                variable: "pinch_k",
                ..
            })
        ),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), Some(106));
    let cold = Stream {
        kelvin: water.steam_k - 1.0,
        ..from
    };
    assert_eq!(run(15.0, &cold, &water), BoilerError::NoSteam);
    // Gas far hotter than any turbine's makes so much steam that its feed water would freeze the chimney.
    let fire = Stream {
        kelvin: 1_800.0,
        ..from
    };
    assert_eq!(run(15.0, &fire, &water), BoilerError::ChimneyTooCold);
    assert_eq!(BoilerError::ChimneyTooCold.refusal_code(), Some(106));
    let boiled = Water {
        feed_k: 600.0,
        ..water
    };
    assert_eq!(run(15.0, &from, &boiled), BoilerError::InvalidOperation);
    let wet = Water {
        steam_k: 500.0,
        ..water
    };
    assert_eq!(run(15.0, &from, &wet).refusal_code(), Some(106));
    let hot = from_chimney(&HOT, &from, from.kelvin, &water).unwrap_err();
    assert_eq!(hot, BoilerError::NoSteam);
    let light = Fired {
        fuel_kg_s: 0.1,
        ..sheet.fired
    };
    let thin = Fired {
        air_kg_s: 1.0,
        ..sheet.fired
    };
    let odd = Fired {
        shaft_w: f64::NAN,
        ..sheet.fired
    };
    for fired in [light, thin, odd] {
        let error = exhaust(&HOT, &fired).unwrap_err();
        assert_eq!(error, BoilerError::InvalidOperation);
        assert_eq!(error.refusal_code(), Some(110));
    }
}
