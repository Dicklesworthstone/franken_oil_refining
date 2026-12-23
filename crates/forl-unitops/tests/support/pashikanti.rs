//! The cracker in the Asia-Pacific region (Pashikanti, Virginia Tech 2011): what its figures give before any model is asked.
use crate::plant;
use forl_unitops::fcc::*;

/// The riser's size is not printed. Any time will do, since the activity is set to the plant's conversion.
pub const CONTACT_S: f64 = 3.0;

pub fn at(quantity: &str) -> f64 {
    plant::plant("cracker/pashikanti", quantity)
}

pub fn kelvin(quantity: &str) -> f64 {
    at(quantity) + 273.15
}

/// One of the plant's six other days.
pub fn on_day(day: usize, quantity: &str) -> f64 {
    plant::plant(&format!("cracker/pashikanti-day-{day}"), quantity)
}

/// The average of the six other days, and how far the furthest of them is from it.
pub fn days(quantity: &str) -> [f64; 2] {
    let all = [1, 2, 3, 4, 5, 6].map(|d| on_day(d, quantity));
    let mean = all.iter().sum::<f64>() / 6.0;
    [
        mean,
        all.iter().map(|v| (v - mean).abs()).fold(0.0, f64::max),
    ]
}

/// Nitrogen, carbon monoxide and carbon dioxide in the dry and the sour gas, kmol/h: what the catalyst carried over.
pub fn carried() -> [f64; 3] {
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
pub fn conversion() -> f64 {
    100.0 - 100.0 * (at("light_cycle_oil_flow") + at("bottoms_flow")) / at("feed_flow")
}

/// All gas that the plant weighed, less the flue gas that came over with the catalyst, in percent of the feed.
pub fn gas() -> f64 {
    let [n2, co, co2] = carried();
    let flue = n2 * 28.014 + co * 28.010 + co2 * 44.009;
    100.0 * (at("dry_gas_flow") + at("sour_gas_flow") + at("lpg_flow") - flue) / at("feed_flow")
}

/// Gasoline, gas and coke, percent of the feed. The coke is the average of six other days, since the plant's weights give none.
pub fn truth() -> [f64; 3] {
    [
        100.0 * at("naphtha_flow") / at("feed_flow"),
        gas(),
        days("coke")[0],
    ]
}

pub fn percent(y: FourLumpYields) -> [f64; 3] {
    [y.gasoline, y.gas, y.coke].map(|v| 100.0 * v)
}

pub fn feed() -> RiserFeed {
    RiserFeed {
        oil_kg_s: at("feed_flow") / 3600.0,
        oil_k: kelvin("feed_temperature"),
        steam_kg_s: at("riser_steam") / 3600.0,
        steam_k: kelvin("steam_temperature"),
        contact: RiserContact::Seconds(CONTACT_S),
    }
}

/// The card with this riser and this flue gas. It can hold carbon monoxide or free oxygen, and not much of both.
pub fn card(kinetics: FourLumpKinetics, co_to_co2_ratio: f64, dry_o2: f64) -> FccL1Card {
    FccL1Card {
        kinetics,
        mode: if dry_o2 > 0.0 {
            RegeneratorMode::FullBurn {
                co_to_co2_ratio,
                excess_o2_frac: dry_o2,
            }
        } else {
            RegeneratorMode::PartialBurn { co_to_co2_ratio }
        },
        t_rg_min_k: 850.0,
        t_rg_max_k: 1_250.0,
        ..FccL1Card::default()
    }
}

pub fn input(cooler_kw: f64) -> FccStepInput {
    let feed = feed();
    let umol = |mass_fraction: f64, kg_per_kmol: f64| {
        (feed.oil_kg_s * mass_fraction / kg_per_kmol * 1e9) as i128
    };
    // The stripper's steam cools the catalyst on its way to the regenerator.
    let stripping = at("stripping_steam") / 3600.0
        * FccL1Card::default().cp_steam_kj_kg_k
        * (at("outlet_temperature") - at("steam_temperature"));
    FccStepInput {
        steam_kg_s: feed.steam_kg_s,
        steam_inlet_k: feed.steam_k,
        rot_k: kelvin("outlet_temperature"),
        oil_inlet_k: feed.oil_k,
        contact: feed.contact,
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
