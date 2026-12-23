//! The catalytic cracker at a second plant: a UOP unit in the Asia-Pacific region (Pashikanti, Virginia Tech 2011).
//!
//! The rule was written on RC-33.17 before anything was calculated. The plant prints no riser size, so the activity is set to
//! its conversion and nothing else is. The extra coke stays the first plant's factor. Foretold are the regenerator's bed,
//! gasoline, gas and coke. The rival copies the first plant's averages. The factors carry over if the bed is missed by less
//! than half of the rival's miss, and gasoline and coke by no more than the plant's own days differ from their average.
//!
//! They do not. `scripts/plant/cracker_second_reference.py` solves the same equations with SciPy.
mod plant;

#[path = "support/fcc.rs"]
mod fcc_support;

use forl_unitops::fcc::*;

const CONTACT_S: f64 = 3.0;

fn at(quantity: &str) -> f64 {
    plant::plant("cracker/pashikanti", quantity)
}

fn kelvin(quantity: &str) -> f64 {
    at(quantity) + 273.15
}

/// The average of the first plant's four points.
fn first(quantity: &str) -> f64 {
    let of = |p: usize| plant::plant(&format!("cracker/ali-rohani-{p}"), quantity);
    (1..=4).map(of).sum::<f64>() / 4.0
}

/// The average of the second plant's six other days, and how far the furthest of them is from it.
fn days(quantity: &str) -> [f64; 2] {
    let all =
        [1, 2, 3, 4, 5, 6].map(|d| plant::plant(&format!("cracker/pashikanti-day-{d}"), quantity));
    let mean = all.iter().sum::<f64>() / 6.0;
    [
        mean,
        all.iter().map(|v| (v - mean).abs()).fold(0.0, f64::max),
    ]
}

/// Nitrogen, carbon monoxide and carbon dioxide in the dry and the sour gas, kmol/h: what the catalyst carried over.
fn carried() -> [f64; 3] {
    const MOLAR: [(&str, f64); 15] = [
        ("n2", 28.014),
        ("co", 28.010),
        ("co2", 44.009),
        ("h2s", 34.08),
        ("h2", 2.016),
        ("c1", 16.043),
        ("c2", 30.07),
        ("c2=", 28.054),
        ("c3", 44.097),
        ("c3=", 42.081),
        ("nc4", 58.123),
        ("ic4", 58.123),
        ("ic4=", 56.108),
        ("c2-c5=", 70.134),
        ("t2-c5=", 70.134),
    ];
    let printed = |stream: &str, gas: &str| {
        plant::figures()
            .into_iter()
            .find(|f| f.case == "cracker/pashikanti" && f.quantity == format!("{stream}_{gas}"))
            .map_or(0.0, |f| f.value())
    };
    ["n2", "co", "co2"].map(|gas| {
        ["dry_gas", "sour_gas"]
            .map(|stream| {
                let mean: f64 = MOLAR.iter().map(|(g, m)| printed(stream, g) * m).sum();
                at(&format!("{stream}_flow")) / mean * printed(stream, gas)
            })
            .iter()
            .sum()
    })
}

/// Percent of the feed that is neither light cycle oil nor bottoms.
fn conversion() -> f64 {
    100.0 - 100.0 * (at("light_cycle_oil_flow") + at("bottoms_flow")) / at("feed_flow")
}

/// All gas that the plant weighed, less the flue gas that came over with the catalyst, in percent of the feed.
fn gas() -> f64 {
    let [n2, co, co2] = carried();
    let flue = n2 * 28.014 + co * 28.010 + co2 * 44.009;
    100.0 * (at("dry_gas_flow") + at("sour_gas_flow") + at("lpg_flow") - flue) / at("feed_flow")
}

/// One row of the second calculation.
struct Row {
    burn: &'static str,
    held: bool,
    co_to_co2: f64,
    dry_o2: f64,
    bed_k: f64,
    cat_to_oil: f64,
    activity_seconds: f64,
    /// Gasoline, gas and coke, percent of the feed.
    made: [f64; 3],
    needed_coke: f64,
    cooler_kw: f64,
}

fn rows() -> Vec<Row> {
    let text = include_str!("../../../tests/fixtures/plant/cracker_second_reference.tsv");
    let read = |line: &'static str| {
        let cells: Vec<&str> = line.split('\t').collect();
        let v = |i: usize| cells[i].parse::<f64>().unwrap();
        Row {
            burn: cells[0],
            held: cells[1] == "held",
            co_to_co2: v(2),
            dry_o2: v(3),
            bed_k: v(4),
            cat_to_oil: v(5),
            activity_seconds: v(6),
            made: [100.0 * v(7), 100.0 * v(8), 100.0 * v(9)],
            needed_coke: 100.0 * v(10),
            cooler_kw: v(11),
        }
    };
    text.lines().skip(1).map(read).collect()
}

fn card(row: &Row) -> FccL1Card {
    let (co_to_co2_ratio, excess_o2_frac) = (row.co_to_co2, row.dry_o2);
    FccL1Card {
        kinetics: FourLumpKinetics {
            activity: row.activity_seconds / CONTACT_S,
            ..FourLumpKinetics::default()
        },
        mode: if row.dry_o2 > 0.0 {
            RegeneratorMode::FullBurn {
                co_to_co2_ratio,
                excess_o2_frac,
            }
        } else {
            RegeneratorMode::PartialBurn { co_to_co2_ratio }
        },
        t_rg_min_k: 850.0,
        t_rg_max_k: 1_250.0,
        ..FccL1Card::default()
    }
}

fn input(cooler_kw: f64) -> FccStepInput {
    let oil = at("feed_flow") / 3600.0;
    let umol =
        |mass_fraction: f64, kg_per_kmol: f64| (oil * mass_fraction / kg_per_kmol * 1e9) as i128;
    // The stripper's steam cools the catalyst on its way to the regenerator.
    let stripping = at("stripping_steam") / 3600.0
        * FccL1Card::default().cp_steam_kj_kg_k
        * (at("outlet_temperature") - at("steam_temperature"));
    FccStepInput {
        steam_kg_s: at("riser_steam") / 3600.0,
        steam_inlet_k: kelvin("steam_temperature"),
        rot_k: kelvin("outlet_temperature"),
        oil_inlet_k: kelvin("feed_temperature"),
        contact: RiserContact::Seconds(CONTACT_S),
        air_inlet_k: kelvin("air_temperature"),
        cat_cooler_kw: stripping + cooler_kw,
        step_seconds: 1.0,
        // Carbon and hydrogen are not printed. They set only the feed's weight here.
        feed_c_umol: umol(0.88, 12.011),
        feed_h_umol: umol(0.12, 1.008),
        feed_s_umol: 0,
        feed_n_umol: 0,
        s_to_coke_frac: 0.0,
        n_to_coke_frac: 0.0,
    }
}

/// What the plant's own numbers say before any model is asked.
#[test]
fn the_plants_weights_leave_more_than_its_coke() {
    let liquids = ["naphtha_flow", "light_cycle_oil_flow", "bottoms_flow"];
    let weighed = liquids.iter().map(|q| at(q)).sum::<f64>() / at("feed_flow") * 100.0 + gas();
    let [n2, co, co2] = carried();
    let [coke, spread] = days("coke");
    println!(
        "converted {:.2} wt%, weighed {weighed:.2} wt%; coke on six other days {coke:.2}, at most {spread:.2} off",
        conversion()
    );
    println!(
        "carried over: {n2:.1} kmol/h of nitrogen, {co:.2} CO, {co2:.2} CO2; {:.1}% of this carbon is CO",
        100.0 * co / (co + co2)
    );
    // The products leave 9.4 wt% for a coke that was 4.8 to 6.3 on other days, so coke by difference means nothing here.
    assert!((100.0 - weighed - 9.45).abs() < 0.01);
    assert!(100.0 - weighed > coke + 3.0 * spread);
    for d in 1..=6 {
        let of = |q: &str| plant::plant(&format!("cracker/pashikanti-day-{d}"), q);
        let sum: f64 = ["gasoline", "diesel", "lpg", "dry_gas", "slurry", "coke"]
            .iter()
            .map(|q| of(q))
            .sum();
        assert!((sum - 100.0).abs() < 0.15, "day {d}: {sum}");
    }
}

/// Gasoline, gas and coke, percent of the feed. The coke is the average of six other days, since the plant's weights give none.
fn truth() -> [f64; 3] {
    [
        100.0 * at("naphtha_flow") / at("feed_flow"),
        gas(),
        days("coke")[0],
    ]
}

/// The same three, copied from the first plant. It prints no gas, so gas is the rest of the second plant's conversion.
fn copy() -> [f64; 3] {
    let (gasoline, coke) = (first("gasoline"), first("coke"));
    [gasoline, conversion() - gasoline - coke, coke]
}

fn percent(y: FourLumpYields) -> [f64; 3] {
    [y.gasoline, y.gas, y.coke].map(|v| 100.0 * v)
}

/// The riser is the same at all six beds. The coupled card gives the same bed and circulation where its search reaches, up to 1250 K,
/// and refuses where it does not. Prints a line for each number: burn, row, quantity, plant, FORL, copy of the first plant, SciPy.
#[test]
fn an_independent_solver_gives_the_same_cracker() {
    let weights = fcc_support::atomic_weights();
    let feed = RiserFeed {
        oil_kg_s: at("feed_flow") / 3600.0,
        oil_k: kelvin("feed_temperature"),
        steam_kg_s: at("riser_steam") / 3600.0,
        steam_k: kelvin("steam_temperature"),
        contact: RiserContact::Seconds(CONTACT_S),
    };
    let (mut solved, mut refused) = (0, 0);
    for row in rows() {
        let card = card(&row);
        let riser = card.riser(&feed, row.cat_to_oil, row.bed_k).unwrap();
        let mut made = percent(riser.yields);
        let mut bed = "-".to_string();
        assert!((riser.temperature_k - kelvin("outlet_temperature")).abs() < 0.1);

        // The card can hold carbon monoxide or free oxygen in the flue gas, and not much of both.
        if row.co_to_co2 < 0.02 || row.dry_o2 == 0.0 {
            let answer = card.solve(&input(row.cooler_kw.max(0.0)), &weights);
            if row.held {
                let out = answer.unwrap();
                assert!((out.regen_temp_k - row.bed_k).abs() < 0.1);
                assert!((out.cat_to_oil / row.cat_to_oil - 1.0).abs() < 1e-3);
                made = percent(out.yields);
                bed = format!("{:.2}", out.regen_temp_k);
                solved += 1;
            } else {
                assert!(row.bed_k > 1_250.0);
                let error = answer.unwrap_err();
                println!("{}: the card says {error}", row.burn);
                // Not "too hot": the search begins with a bed 50 K above the outlet. There the oil needs more than 15 kg of
                // catalyst for each kilogram, and the riser's 20 steps cannot follow so much of so active a catalyst.
                assert_eq!(error.refusal_code(), Some(107), "{error:?}");
                let cool = kelvin("outlet_temperature") + 50.0;
                let reached = card.riser(&feed, 15.0, cool).unwrap().temperature_k;
                assert!(reached < kelvin("outlet_temperature"), "{reached}");
                let more = card.riser(&feed, 30.0, cool).unwrap_err();
                assert_eq!(more.refusal_code(), Some(107));
                refused += 1;
            }
        }
        let name = if row.held { "held" } else { "foretold" };
        println!(
            "number {} {name} bed_k {:.2} {bed} {:.2} {:.2}",
            row.burn,
            kelvin("bed_temperature"),
            first("catalyst_temperature"),
            row.bed_k
        );
        for (i, quantity) in ["gasoline", "gas", "coke"].iter().enumerate() {
            println!(
                "number {} {name} {quantity} {:.2} {:.2} {:.2} {:.2}",
                row.burn,
                truth()[i],
                made[i],
                copy()[i],
                row.made[i]
            );
            assert!((made[i] - row.made[i]).abs() < 0.02, "{quantity}");
        }
    }
    assert_eq!((solved, refused), (2, 2));
}

/// The rule of RC-33.17. The conversion was given, the other four were not.
#[test]
fn the_first_plants_factors_do_not_carry_over() {
    let rival_bed = first("catalyst_temperature") - kelvin("bed_temperature");
    let allowed = [days("gasoline")[1], days("coke")[1]];
    let off = |made: [f64; 3]| [0, 1, 2].map(|i| made[i] - truth()[i]);
    println!("model minus plant: bed K, gasoline, gas and coke in wt% (coke against the six days)");
    println!("the rival: {rival_bed:+.1} {:+.2?}", off(copy()));
    println!(
        "allowed: {:.1} K, gasoline {:.2}, coke {:.2}",
        rival_bed.abs() / 2.0,
        allowed[0],
        allowed[1]
    );
    for row in rows().iter().filter(|row| !row.held) {
        let bed = row.bed_k - kelvin("bed_temperature");
        let [gasoline, gas, coke] = off(row.made);
        println!("{}: {bed:+.1} {:+.2?}", row.burn, [gasoline, gas, coke]);
        // It fails on every count, and the copy passes on both yields.
        assert!(bed > 4.0 * rival_bed.abs());
        assert!(gasoline > 3.0 * allowed[0] && gas < -7.0 && coke > allowed[1]);
    }
    assert!(off(copy())[0].abs() < allowed[0] && off(copy())[2].abs() < allowed[1]);
}

/// Looked at after the rule had failed. With the bed at the plant's temperature, the regenerator's heat asks for as much coke
/// as the plant made on its other days. So the riser's coke is wrong and not the regenerator's heat. Less coke would not mend
/// the gasoline: the riser turns too little oil into gas.
#[test]
fn the_fault_is_in_the_riser() {
    let [coke, spread] = days("coke");
    for row in rows().iter().filter(|row| row.held) {
        println!(
            "{}: the heat asks for {:.2} wt% coke, the riser makes {:.2}; other days {coke:.2}, at most {spread:.2} off",
            row.burn, row.needed_coke, row.made[2]
        );
        assert!((row.needed_coke - coke).abs() < spread);
        assert!(row.made[2] - coke > 1.5 * spread);
        let of_the_cracked = row.made[1] / (row.made[0] + row.made[1]);
        let plants = gas() / (gas() + 100.0 * at("naphtha_flow") / at("feed_flow"));
        println!("gas in gas and gasoline: {of_the_cracked:.3}, plant {plants:.3}");
        assert!(plants > 1.5 * of_the_cracked);
    }
}
