//! The catalyst that the cracker in Trecate moves, foretold from its coke (RC-33.40; Sarpom, impact study of 2012, page 34).
//!
//! The rule was written on the bead before any digit of the page was read, and the forecast was posted before circulation and steam
//! were. It failed: 28.6 t/min where the sheet prints 22, and 50 t/h of steam where it prints 70. The forecast came from
//! `scripts/plant/cracker_catalyst_reference.py`, which shares no code with FORL. Here FORL's card does the same sums.
//!
//! The regenerator gets its coke and both temperatures from the sheet. Hydrogen and oxygen are Burgas's. The riser only serves to
//! bring the coke: its extra coke and its heat are set until the bed is as hot as the sheet says, and the oil's flow drops out.
mod plant;

#[path = "support/burgas.rs"]
mod burgas;
#[path = "support/fcc.rs"]
mod fcc_support;

use burgas::*;
use forl_unitops::fcc::*;
use forl_unitops::network::gas::GasData;
use forl_unitops::network::water::{Saturation, steam_j_kg};

const POSTED: &str = include_str!("../../../tests/fixtures/plant/cracker_catalyst_forecast.tsv");
const QUANTITIES: [&str; 4] = [
    "catalyst_circulation",
    "steam",
    "flue_gas_wet",
    "flue_gas_dry",
];
const ZERO: f64 = 273.15;
const M3_PER_MOL: f64 = 0.022_414;
/// Nitrogen for each mol of oxygen in the card's air, which is 23.2% oxygen by weight.
const NITROGEN: f64 = 31.998 * (1.0 / 0.232 - 1.0) / 28.014;

fn sheet(quantity: &str) -> f64 {
    plant::plant("cracker/trecate", quantity)
}

fn posted(role: &str, quantity: &str) -> f64 {
    let rows = table(POSTED);
    let row = rows
        .iter()
        .find(|row| row["role"] == role && row["quantity"] == quantity);
    row.unwrap()["forecast"].parse().unwrap()
}

fn median(values: impl Iterator<Item = f64>) -> f64 {
    let mut values: Vec<f64> = values.collect();
    values.sort_by(f64::total_cmp);
    assert_eq!(values.len() % 2, 1);
    values[values.len() / 2]
}

/// What the rule leaves open: the coke's hydrogen, monoxide per dioxide in the bed, oxygen in its dry gas, and the heat lost in kW.
#[derive(Clone, Copy)]
struct Bed {
    hydrogen: f64,
    co_to_co2: f64,
    dry_o2: f64,
    loss_kw: f64,
}

/// The medians of Burgas, and the card's own heat loss and trace of monoxide.
fn usual() -> Bed {
    let runs = runs();
    assert_eq!(runs.len(), 35);
    Bed {
        hydrogen: median(runs.iter().map(|run| run.at("coke_hydrogen") / 100.0)),
        co_to_co2: CO_TO_CO2,
        dry_o2: median(runs.iter().map(Run::oxygen_left)),
        loss_kw: FccL1Card::default().regen_heat_loss_kw,
    }
}

/// FORL's card with the sheet's coke and both of its temperatures. A riser of Burgas's typical run brings the coke.
fn regenerator(bed: Bed) -> FccStepOutput {
    let runs = runs();
    let run = runs.iter().find(|run| run.at("run") == 34.0).unwrap();
    let mut input = run.input();
    input.rot_k = sheet("spent_catalyst_temperature") + ZERO;
    let oil_kg_s = run.feed().oil_kg_s;
    let coke = sheet("coke_burned") / 3.6 / oil_kg_s;
    let hot = sheet("regenerated_catalyst_temperature") + ZERO;
    let solve = |[extra_coke, heat]: [f64; 2]| {
        let mut card = card([0.35, 1.0, extra_coke, heat], run, bed.dry_o2);
        if bed.co_to_co2 > CO_TO_CO2 {
            card.mode = RegeneratorMode::PartialBurn {
                co_to_co2_ratio: bed.co_to_co2,
            };
        }
        card.coke_h_mass_frac = bed.hydrogen;
        card.regen_heat_loss_kw = bed.loss_kw;
        card.solve(&input, &fcc_support::atomic_weights())
    };
    let off = |out: &FccStepOutput| {
        [
            out.yields.coke / coke - 1.0,
            (out.regen_temp_k - hot) / 100.0,
        ]
    };
    // A coarse search finds a riser that runs at all. Newton's steps then find the coke and the bed.
    let mut best: Option<([f64; 2], f64)> = None;
    for i in 0..24 {
        for j in 0..24 {
            let x = [0.5 + 0.25 * f64::from(i), 0.5 + 0.15 * f64::from(j)];
            if let Ok(out) = solve(x) {
                let miss = off(&out).iter().map(|v| v * v).sum::<f64>();
                if best.is_none_or(|(_, least)| miss < least) {
                    best = Some((x, miss));
                }
            }
        }
    }
    let mut x = best.expect("no riser runs").0;
    for _ in 0..60 {
        let out = solve(x).unwrap();
        let r = off(&out);
        if r.iter().all(|v| v.abs() < 1e-6) {
            assert!((out.oil_feed_kg_s / oil_kg_s - 1.0).abs() < 1e-6);
            return out;
        }
        let mut slopes = [[0.0; 2]; 2];
        for k in 0..2 {
            let mut moved = x;
            moved[k] *= 1.0 + 1e-4;
            let there = off(&solve(moved).unwrap());
            for (row, (a, b)) in slopes.iter_mut().zip(there.into_iter().zip(r)) {
                row[k] = (a - b) / (moved[k] - x[k]);
            }
        }
        let [[a, b], [c, d]] = slopes;
        let whole = a * d - b * c;
        let step = [(b * r[1] - d * r[0]) / whole, (c * r[0] - a * r[1]) / whole];
        let mut share = 1.0;
        while solve([x[0] + share * step[0], x[1] + share * step[1]]).is_err() {
            share /= 2.0;
            assert!(share > 1e-6, "no way on from {x:?}");
        }
        x = [x[0] + share * step[0], x[1] + share * step[1]];
    }
    panic!("the riser does not settle at {x:?}");
}

type Gases = Vec<(&'static str, f64)>;

/// The bed's flue gas in mol/s, that gas burned to the end with the usual oxygen left, and the air that this takes in the boiler.
fn gases(out: &FccStepOutput, bed: Bed) -> [Gases; 3] {
    let mol = |umol: i128| umol as f64 * 1e-6;
    let flue = out.flue_gas;
    let [co2, co, water, left, oxygen] =
        [flue.co2, flue.co, flue.h2o, flue.o2_excess, flue.air_o2_in].map(mol);
    let hot = vec![
        ("CO2", co2),
        ("CO", co),
        ("H2O", water),
        ("O2", left),
        ("N2", NITROGEN * oxygen),
    ];
    if bed.co_to_co2 <= CO_TO_CO2 {
        return [hot.clone(), hot, Vec::new()];
    }
    let carbon = co2 + co;
    let burned = carbon + water / 2.0;
    let dry = usual().dry_o2;
    let left = dry * (carbon + NITROGEN * burned) / (1.0 - dry * (1.0 + NITROGEN));
    let all = burned + left;
    let behind = vec![
        ("CO2", carbon),
        ("H2O", water),
        ("O2", left),
        ("N2", NITROGEN * all),
    ];
    let more = all - oxygen;
    [hot, behind, vec![("O2", more), ("N2", NITROGEN * more)]]
}

/// What a kilogram of the sheet's steam takes up from the feed water, in J.
fn to_steam() -> f64 {
    let pascal = sheet("steam_pressure") * 1e5 + 101_325.0;
    let water = Saturation::at_temperature(sheet("feed_water_temperature") + ZERO).unwrap();
    steam_j_kg(sheet("steam_temperature") + ZERO, pascal).unwrap() - water.liquid_j_kg
}

fn air_k() -> f64 {
    plant::plant("cracker/pashikanti", "air_temperature") + ZERO
}

/// The four quantities in the order of `QUANTITIES`.
fn cracker(bed: Bed) -> [f64; 4] {
    let data = GasData::gri30().unwrap();
    let out = regenerator(bed);
    let [hot, behind, air] = gases(&out, bed);
    let warm = |quantity: &str, gas: &Gases| data.enthalpy_j(sheet(quantity) + ZERO, gas).unwrap();
    let mut given = warm("flue_gas_temperature", &hot) - warm("boiler_outlet_temperature", &behind);
    if !air.is_empty() {
        given += data.enthalpy_j(air_k(), &air).unwrap();
    }
    let wet: f64 = behind.iter().map(|(_, mol)| mol).sum();
    let water: f64 = behind.iter().find(|(gas, _)| *gas == "H2O").unwrap().1;
    [
        out.cat_circulation_kg_s * 0.06,
        given / to_steam() * 3.6,
        wet * M3_PER_MOL * 3.6,
        (wet - water) * M3_PER_MOL * 3.6,
    ]
}

/// Law and variants, with FORL's card, against the numbers that were posted.
#[test]
fn forls_card_gives_the_posted_forecast() {
    let usual = usual();
    let runs = runs();
    let hydrogen = |pick: fn(f64, f64) -> f64| {
        let all = runs.iter().map(|run| run.at("coke_hydrogen") / 100.0);
        all.reduce(pick).unwrap()
    };
    let changed = [
        ("law", usual),
        (
            "least_hydrogen",
            Bed {
                hydrogen: hydrogen(f64::min),
                ..usual
            },
        ),
        (
            "most_hydrogen",
            Bed {
                hydrogen: hydrogen(f64::max),
                ..usual
            },
        ),
        (
            "half_monoxide",
            Bed {
                co_to_co2: 1.0,
                dry_o2: 0.0,
                ..usual
            },
        ),
        (
            "no_loss",
            Bed {
                loss_kw: 0.0,
                ..usual
            },
        ),
    ];
    let mut most = 0.0_f64;
    for (role, bed) in changed {
        for (quantity, found) in QUANTITIES.into_iter().zip(cracker(bed)) {
            let there = posted(role, quantity);
            println!("number {role} {quantity} {there:.4} {found:.4}");
            most = most.max((found / there - 1.0).abs());
        }
    }
    println!("verdict most_apart_percent {:.4}", 100.0 * most);
    assert!(most < 2e-3, "{most}");
}

/// The rule allowed 10% for each. Both fail, in opposite directions, and both rivals miss by more.
#[test]
fn the_forecast_fails_for_catalyst_and_steam() {
    let miss = |role, quantity| 100.0 * (posted(role, quantity) / sheet(quantity) - 1.0);
    let catalyst = miss("law", "catalyst_circulation");
    let steam = miss("law", "steam");
    let coke = sheet("coke_burned") / 60.0;
    let runs = runs();
    let on_catalyst = median(runs.iter().map(|run| run.at("delta_coke"))) / 100.0;
    let apart = median(runs.iter().map(|run| run.at("bed_c") - run.at("outlet_c")));
    let here = sheet("regenerated_catalyst_temperature") - sheet("spent_catalyst_temperature");
    let rivals = [
        ("rival_burgas", coke / on_catalyst),
        ("rival_scaled", coke / (on_catalyst * here / apart)),
    ];
    println!("verdict catalyst_miss_percent {catalyst:.2}");
    println!("verdict steam_miss_percent {steam:.2}");
    for (role, t_min) in rivals {
        assert!((t_min - posted(role, "catalyst_circulation")).abs() < 1e-3);
        let rival = miss(role, "catalyst_circulation");
        println!("verdict {role}_miss_percent {rival:.2}");
        assert!(rival > catalyst);
    }
    assert!((catalyst - 30.0).abs() < 0.1 && (steam + 28.6).abs() < 0.1);
    let flue = 100.0 * (posted("law", "flue_gas_wet") / sheet("flue_gas_to_chimney") - 1.0);
    println!("verdict flue_gas_miss_percent {flue:.2}");
    assert!(flue.abs() < 2.0);
    // Both circulations are printed alike, and catalyst and reactor equally hot.
    assert_eq!(sheet("catalyst_circulation"), sheet("catalyst_with_coke"));
    assert_eq!(
        sheet("spent_catalyst_temperature"),
        sheet("reactor_temperature")
    );
    assert_eq!(
        sheet("regenerated_catalyst_temperature"),
        sheet("flue_gas_temperature")
    );
}

/// Found once the answers were known, so no forecast. A bed that leaves monoxide can move the printed catalyst, but then the boiler makes
/// too much steam. Bed and boiler together leave a twelfth of the coke's heat without a place.
#[test]
fn monoxide_explains_the_direction_and_not_the_amount() {
    let partial = |co_to_co2| Bed {
        co_to_co2,
        dry_o2: 0.0,
        ..usual()
    };
    let (mut low, mut high) = (0.5, 0.9);
    let mut found = [0.0; 4];
    for _ in 0..20 {
        let middle = (low + high) / 2.0;
        found = cracker(partial(middle));
        if found[0] > sheet("catalyst_circulation") {
            low = middle;
        } else {
            high = middle;
        }
    }
    let steam = 100.0 * (found[1] / sheet("steam") - 1.0);
    println!("verdict monoxide_per_dioxide {low:.4}");
    println!("verdict steam_with_it {:.3}", found[1]);
    println!("verdict steam_with_it_miss_percent {steam:.2}");
    assert!((low - 0.677).abs() < 0.01 && (steam - 26.8).abs() < 0.5);

    let data = GasData::gri30().unwrap();
    let out = regenerator(usual());
    let [flue, ..] = gases(&out, usual());
    let oxygen = out.flue_gas.air_o2_in as f64 * 1e-6;
    let above = |kelvin: f64, gas: &Gases| {
        (data.enthalpy_j(kelvin, gas).unwrap() - data.enthalpy_j(300.0, gas).unwrap()) / 1000.0
    };
    let card = FccL1Card::default();
    let monoxide = flue[1].1;
    let released = out.heat_generated_kw + monoxide * 282.98;
    let spent = sheet("spent_catalyst_temperature");
    let brought = out.coke_burn_kg_s * card.cp_coke_kj_kg_k * (spent + ZERO - 300.0)
        + above(air_k(), &vec![("O2", oxygen), ("N2", NITROGEN * oxygen)]);
    let catalyst = sheet("catalyst_circulation") / 0.06
        * card.cp_cat_kj_kg_k
        * (sheet("regenerated_catalyst_temperature") - spent);
    let steam = sheet("steam") / 3.6 * to_steam() / 1000.0;
    let lost = above(sheet("boiler_outlet_temperature") + ZERO, &flue) + card.regen_heat_loss_kw;
    let left = 100.0 * (released + brought - catalyst - steam - lost) / released;
    println!("verdict heat_without_a_place_percent {left:.2}");
    assert!((left - 8.5).abs() < 0.3, "{left}");
}
